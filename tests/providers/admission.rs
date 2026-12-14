//! Offline placement proof. The caller supplies verified inventory and approvals,
//! holds exclusive access during admission, and runs only the admitted image pin.

use cells_core::compute::{Launch, label};
use cells_core::{CellSpec, Host, Isolation, Resources, plan};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    launch: Launch,
    #[serde(default = "microvm")]
    isolation: Isolation,
}

fn microvm() -> Isolation {
    Isolation::Microvm
}

/// One verified implementation and image binding per isolation on a worker.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Provider {
    pub id: String,
    pub version: String,
    pub isolation: Isolation,
    /// Exact logical name from Launch, bound to the digest by trusted inventory.
    pub image: String,
    /// Immutable local image ID, sha256 followed by a colon and 64 lowercase hex digits.
    pub digest: String,
    pub network_none: bool,
    /// Maximum enforceable guest limits. Zero in any dimension denies placement.
    pub max: Resources,
    pub overhead_mib: u32,
}

impl Provider {
    pub(crate) fn valid(&self) -> bool {
        let Some(hex) = self.digest.strip_prefix("sha256:") else {
            return false;
        };
        label(&self.id)
            && self
                .version
                .starts_with(|c: char| c.is_ascii_alphanumeric())
            && self.version.len() <= 64
            && self
                .version
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b".-_+".contains(&b))
            && hex.len() == 64
            && hex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Worker {
    pub id: String,
    pub accepting: bool,
    /// Remaining host budget shared by all providers on this worker.
    pub available: Resources,
    pub providers: Vec<Provider>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Quote {
    pub worker: String,
    pub provider: Provider,
    /// Effective workload limits are launch.resources. Charge includes host overhead.
    pub launch: Launch,
    pub charge: Resources,
}

/// Only preview can issue this single-use handle. Inspect or serialize its quote.
#[derive(Debug)]
pub struct Preview(Quote);

/// Choose the first eligible worker in core planner order without reserving capacity.
/// Supply the caller's approved isolations separately from the untrusted JSON.
pub fn preview(
    json: &str,
    approved: &[Isolation],
    workers: &[Worker],
) -> Result<Preview, &'static str> {
    // Serde also accepts positional structs and externally tagged unit variants.
    // Guard JSON shapes, then decode the original text to retain duplicate-key checks.
    let raw: serde_json::Value = serde_json::from_str(json).map_err(|_| "invalid JSON")?;
    if !raw["launch"]["resources"].is_object()
        || raw.get("isolation").is_some_and(|v| !v.is_string())
    {
        return Err("invalid request shape");
    }
    let req: Request = serde_json::from_str(json).map_err(|_| "invalid request")?;
    let (_, quote) = select(&req.launch, req.isolation, approved, workers, None)?;
    Ok(Preview(quote))
}

fn select(
    launch: &Launch,
    isolation: Isolation,
    approved: &[Isolation],
    workers: &[Worker],
    target: Option<&str>,
) -> Result<(usize, Quote), &'static str> {
    launch.validate()?;
    if launch.network != "none" {
        return Err("only offline launches are supported");
    }
    if !approved.contains(&isolation) {
        return Err("isolation not approved");
    }

    // Keep even ineligible hosts in the plan for global ID and duplicate checks.
    // Express each host's headroom in guest units so one plan can compare unlike costs.
    let mut hosts = Vec::with_capacity(workers.len());
    let mut offers = BTreeMap::new();
    for (index, worker) in workers.iter().enumerate() {
        let mut host = Host {
            id: worker.id.clone(),
            accepting: worker.accepting && target.is_none_or(|id| id == worker.id),
            available: worker.available,
            supports: Vec::new(),
        };
        let mut ids = BTreeSet::new();
        for p in &worker.providers {
            if !p.valid() || !ids.insert(&p.id) || host.supports.contains(&p.isolation) {
                return Err("invalid or duplicate provider");
            }
            host.supports.push(p.isolation);
            if p.isolation != isolation {
                continue;
            }
            host.accepting &= p.network_none && p.image == launch.image;
            let free = worker.available;
            let Some(memory) = free.memory_mib.checked_sub(p.overhead_mib) else {
                host.accepting = false;
                continue;
            };
            host.available = Resources {
                vcpu: free.vcpu.min(p.max.vcpu),
                memory_mib: memory.min(p.max.memory_mib),
                scratch_gib: free.scratch_gib.min(p.max.scratch_gib),
            };
            offers.insert(worker.id.as_str(), (index, p));
        }
        hosts.push(host);
    }
    let cell = CellSpec {
        name: launch.name.clone(),
        isolation,
        resources: launch.resources,
        lease_seconds: launch.lease_seconds,
    };
    let id = plan(&cell, &hosts)
        .map_err(|_| "invalid or duplicate worker")?
        .proposed_host
        .ok_or("no eligible worker")?;
    let &(index, provider) = offers.get(id).ok_or("missing provider")?;
    let mut charge = launch.resources;
    charge.memory_mib = charge
        .memory_mib
        .checked_add(provider.overhead_mib)
        .ok_or("charge overflow")?;
    let quote = Quote {
        worker: id.to_owned(),
        provider: provider.clone(),
        launch: launch.clone(),
        charge,
    };
    Ok((index, quote))
}

impl Preview {
    pub fn quote(&self) -> &Quote {
        &self.0
    }

    /// Recheck current policy and the exact worker, then commit all dimensions together.
    pub fn admit(
        self,
        approved: &[Isolation],
        workers: &mut [Worker],
    ) -> Result<Quote, &'static str> {
        let q = self.0;
        let (index, current) = select(
            &q.launch,
            q.provider.isolation,
            approved,
            workers,
            Some(&q.worker),
        )?;
        if current != q {
            return Err("provider quote changed");
        }
        let free = workers[index].available;
        let debit = |n: u32, cost| n.checked_sub(cost).ok_or("capacity changed");
        workers[index].available = Resources {
            vcpu: debit(free.vcpu, q.charge.vcpu)?,
            memory_mib: debit(free.memory_mib, q.charge.memory_mib)?,
            scratch_gib: debit(free.scratch_gib, q.charge.scratch_gib)?,
        };
        Ok(q)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cells_core::Isolation::{Container, Microvm};
    use serde_json::json;

    const BOTH: &[Isolation] = &[Microvm, Container];

    fn launch() -> Launch {
        Launch::parse("demo", &["--class", "nano"]).unwrap()
    }

    fn request(isolation: Isolation) -> String {
        json!({"launch": launch(), "isolation": isolation}).to_string()
    }

    fn provider(isolation: Isolation) -> Provider {
        let (id, overhead_mib) = match isolation {
            Microvm => ("vmm", 256),
            Container => ("oci", 64),
        };
        Provider {
            id: id.into(),
            version: "1.0".into(),
            isolation,
            image: "busybox".into(),
            digest: format!("sha256:{}", "a".repeat(64)),
            network_none: true,
            max: launch().resources,
            overhead_mib,
        }
    }

    fn worker(id: &str, kinds: &[Isolation]) -> Worker {
        Worker {
            id: id.into(),
            accepting: true,
            available: Resources {
                vcpu: 2,
                memory_mib: 1280,
                scratch_gib: 2,
            },
            providers: kinds.iter().copied().map(provider).collect(),
        }
    }

    #[test]
    fn only_omission_defaults_to_microvm() {
        let workers = [worker("dual", BOTH)];
        let omitted = json!({"launch": launch()}).to_string();
        let vm = preview(&omitted, BOTH, &workers).unwrap();
        assert_eq!(vm.quote().provider.isolation, Microvm);
        let explicit = preview(&request(Microvm), BOTH, &workers).unwrap();
        assert_eq!(vm.quote(), explicit.quote());
        assert!(preview(&omitted, BOTH, &[worker("oci", &[Container])]).is_err());
        for value in [
            json!(null),
            json!("docker"),
            json!({"container": null}),
            json!(1),
        ] {
            let input = json!({"launch": launch(), "isolation": value});
            assert!(preview(&input.to_string(), BOTH, &workers).is_err());
        }
    }

    #[test]
    fn requires_strict_objects_unique_keys_and_valid_launch() {
        let workers = [worker("dual", BOTH)];
        let input = request(Container);
        for bad in [
            json!([launch(), "container"]).to_string(),
            json!({"launch": launch(), "approved": true}).to_string(),
            input.replace(r#""demo""#, r#""demo","extra":0"#),
            input.replace(r#""vcpu":1"#, r#""vcpu":1,"vcpu":1"#),
            input.replace(r#""isolation":"#, r#""isolation":"microvm","isolation":"#),
            input.replace("demo", "../demo"),
            input.replace("512", "513"),
        ] {
            assert!(preview(&bad, BOTH, &workers).is_err(), "{bad}");
        }
        let mut positional = json!({"launch": launch()});
        positional["launch"]["resources"] = json!([1, 512, 1]);
        assert!(preview(&positional.to_string(), BOTH, &workers).is_err());
    }

    #[test]
    fn requires_approval_exact_image_and_offline_capability() {
        let mut workers = [worker("dual", BOTH)];
        let input = request(Container);
        assert!(preview(&input, &[Microvm], &workers).is_err());
        assert!(preview(&input, BOTH, &[worker("vm", &[Microvm])]).is_err());
        let pending = preview(&input, &[Container], &workers).unwrap();
        let before = workers.clone();
        assert!(pending.admit(&[], &mut workers).is_err());
        assert_eq!(workers, before);

        workers[0].providers[1].image = "ubuntu:24.04".into();
        assert!(preview(&input, BOTH, &workers).is_err());
        let ubuntu = input.replace("busybox", "ubuntu:24.04");
        assert!(preview(&ubuntu, BOTH, &workers).is_ok());
        for mode in ["packages", "private", "project", "internet"] {
            assert!(preview(&ubuntu.replace("none", mode), BOTH, &workers).is_err());
        }
        workers[0].providers[1].network_none = false;
        assert!(preview(&ubuntu, BOTH, &workers).is_err());
    }

    #[test]
    fn rejects_invalid_or_ambiguous_inventory_even_on_other_workers() {
        let input = request(Container);
        let good = worker("a", &[Container]);
        let corruptions: &[fn(&mut Worker)] = &[
            |w| w.id = "a".into(),
            |w| w.id = "../b".into(),
            |w| w.providers[0].id.clear(),
            |w| w.providers[0].version = " ".into(),
            |w| w.providers[0].digest = "busybox:latest".into(),
            |w| w.providers[0].digest = format!("sha256:{}", "G".repeat(64)),
            |w| w.providers[0].isolation = Container,
            |w| w.providers[0].id = "oci".into(),
        ];
        for corrupt in corruptions {
            let mut other = worker("b", BOTH);
            other.accepting = false;
            corrupt(&mut other);
            assert!(preview(&input, BOTH, &[good.clone(), other]).is_err());
        }
    }

    #[test]
    fn mixed_inventory_uses_the_selected_workers_own_cost_and_limits() {
        let mut workers = [
            worker("z", BOTH),
            worker("b", &[Container]),
            worker("a", &[Microvm]),
            worker("c", &[Container]),
        ];
        workers[1].providers[0].overhead_mib = 769;
        workers[3].available = Resources {
            memory_mib: 576,
            ..launch().resources
        };
        let before = workers.clone();
        let input = request(Container);
        let pending = preview(&input, BOTH, &workers).unwrap();
        assert_eq!(workers, before);
        assert_eq!(pending.quote().worker, "c");
        assert_eq!(pending.quote().launch.resources.memory_mib, 512);
        assert_eq!(pending.quote().charge, workers[3].available);

        // A newly eligible earlier worker must neither replace nor invalidate c.
        workers[1].providers[0].overhead_mib = 32;
        workers.reverse();
        assert_eq!(preview(&input, BOTH, &workers).unwrap().quote().worker, "b");
        let mut expected = workers.clone();
        expected[0].available = Resources::default();
        let admitted = pending.admit(BOTH, &mut workers).unwrap();
        assert_eq!(admitted.worker, "c");
        assert_eq!(admitted.provider, provider(Container));
        assert_eq!(workers, expected);
    }

    #[test]
    fn outstanding_previews_compete_for_one_pool_without_migration() {
        let mut workers = [worker("a", BOTH), worker("b", BOTH)];
        let vm = preview(&request(Microvm), BOTH, &workers).unwrap();
        let container = preview(&request(Container), BOTH, &workers).unwrap();
        assert_eq!(vm.admit(BOTH, &mut workers).unwrap().charge.memory_mib, 768);
        // Enough for the guest alone remains on a. Worker b still fits both kinds.
        assert_eq!(workers[0].available, launch().resources);
        let before = workers.clone();
        assert!(container.admit(BOTH, &mut workers).is_err());
        assert_eq!(workers, before);
        let retry = preview(&request(Container), BOTH, &workers).unwrap();
        assert_eq!(retry.quote().worker, "b");
    }

    #[test]
    fn changed_identity_cost_capability_or_capacity_never_partially_charges() {
        let changes: &[fn(&mut Worker)] = &[
            |w| w.id = "new".into(),
            |w| w.accepting = false,
            |w| w.available.vcpu = 0,
            |w| w.available.scratch_gib = 0,
            |w| w.providers.clear(),
            |w| w.providers[0].id = "replacement".into(),
            |w| w.providers[0].version = "2".into(),
            |w| w.providers[0].digest = format!("sha256:{}", "b".repeat(64)),
            |w| w.providers[0].overhead_mib += 1,
            |w| w.providers[0].max.scratch_gib = 0,
            |w| w.providers[0].network_none = false,
        ];
        for change in changes {
            let mut workers = [worker("a", &[Container]), worker("b", BOTH)];
            let pending = preview(&request(Container), BOTH, &workers).unwrap();
            change(&mut workers[0]);
            let before = workers.clone();
            assert!(pending.admit(BOTH, &mut workers).is_err());
            assert_eq!(workers, before);
        }
    }

    #[test]
    fn limits_are_per_isolation_and_overhead_cannot_wrap() {
        let mut w = worker("a", BOTH);
        let input = request(Container);
        let disable: &[fn(&mut Resources)] = &[
            |r| r.vcpu = 0,
            |r| r.memory_mib = 511,
            |r| r.scratch_gib = 0,
        ];
        for change in disable {
            let mut limited = w.clone();
            change(&mut limited.providers[1].max);
            assert!(preview(&input, BOTH, &[limited]).is_err());
        }
        w.available.memory_mib = u32::MAX;
        w.providers[1].overhead_mib = u32::MAX;
        assert!(preview(&input, BOTH, &[w]).is_err());
    }
}
