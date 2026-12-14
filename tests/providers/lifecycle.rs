//! Single-allocation simulation. The controller supplies authenticated identities,
//! a trusted clock and fresh host observations. Only its own saved state is restored.

use crate::admission::Provider;
use cells_core::{Cell, Resources, State, compute::label};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Binding {
    pub owner: String,
    pub cell_id: String,
    pub allocation_id: String,
    pub provider: Provider,
    pub host: String,
    pub generation: u64,
}

/// Each flag means the host observed that resource present. An unavailable
/// observation is `None`, never an inventory with all flags cleared.
#[derive(Debug, Clone)]
pub struct Proof {
    pub binding: Binding,
    pub storage: bool,
    pub mounts: bool,
    pub processes: bool,
    pub attachments: bool,
}

#[derive(Debug)]
pub enum Action<'a> {
    Stop(Option<&'a Proof>),
    /// Recheck retained scratch on the stopped generation. Available capacity
    /// is headroom on the bound host, net of the existing reservation.
    Start {
        stopped: Option<&'a Proof>,
        available: Resources,
    },
    Delete,
    VerifyAbsent(Option<&'a Proof>),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lifecycle {
    owner: String,
    allocation_id: String,
    provider: Provider,
    cell: Cell,
    running_charge: Resources,
}

impl Lifecycle {
    /// Begin after placement, with provider overhead already included in reserved.
    pub fn charged(
        cell: Cell,
        owner: &str,
        allocation_id: &str,
        provider: &Provider,
    ) -> Result<Self, &'static str> {
        let need = cell.spec.resources;
        if !label(owner)
            || owner == "operator"
            || !provider.valid()
            || provider.isolation != cell.spec.isolation
            || !label(&cell.host)
            || allocation_id.trim().is_empty()
            || cell.id.trim().is_empty()
            || cell.generation == 0
            || cell.expires_at <= 0
            || cell.spec.lease_seconds == 0
            || cell.state != State::Running
            || need.vcpu == 0
            || need.memory_mib == 0
            || need.scratch_gib == 0
            || cell.reserved.checked_sub(need).is_none()
        {
            return Err("expected a bound, fully charged running Cell");
        }
        Ok(Self {
            owner: owner.into(),
            provider: provider.clone(),
            allocation_id: allocation_id.into(),
            running_charge: cell.reserved,
            cell,
        })
    }

    pub fn cell(&self) -> &Cell {
        &self.cell
    }

    pub fn binding(&self) -> Binding {
        Binding {
            owner: self.owner.clone(),
            cell_id: self.cell.id.clone(),
            allocation_id: self.allocation_id.clone(),
            provider: self.provider.clone(),
            host: self.cell.host.clone(),
            generation: self.cell.generation,
        }
    }

    pub fn can_execute(&self, request: &Binding, now: i64) -> bool {
        self.cell.state == State::Running
            && now < self.cell.expires_at
            && *request == self.binding()
    }

    /// Run on recovery even when the host cannot be reached.
    pub fn expire(&mut self, now: i64) {
        if now >= self.cell.expires_at && self.cell.state != State::Deleted {
            self.cell.state = State::Deleting;
        }
    }

    /// Expiry takes effect before processing an authenticated request, even
    /// when the requested action (for example a late start) is then denied.
    pub fn apply(
        &mut self,
        request: &Binding,
        now: i64,
        action: Action<'_>,
    ) -> Result<(), &'static str> {
        if *request != self.binding() {
            return Err("wrong allocation or generation");
        }
        self.expire(now);
        match (self.cell.state, action) {
            (State::Running | State::Stopped, Action::Stop(proof)) => {
                verify_quiescent(request, proof, true)?;
                self.cell.reserved = Resources {
                    scratch_gib: self.running_charge.scratch_gib,
                    ..Resources::default()
                };
                self.cell.state = State::Stopped;
            }
            (State::Stopped, Action::Start { stopped, available }) => {
                verify_quiescent(request, stopped, true)?;
                let additional = self
                    .running_charge
                    .checked_sub(self.cell.reserved)
                    .ok_or("inconsistent reservation")?;
                available
                    .checked_sub(additional)
                    .ok_or("insufficient capacity")?;
                self.cell.generation = self
                    .cell
                    .generation
                    .checked_add(1)
                    .ok_or("generation exhausted")?;
                self.cell.reserved = self.running_charge;
                self.cell.state = State::Running;
            }
            (State::Deleted, Action::Delete) => {}
            (_, Action::Delete) => self.cell.state = State::Deleting,
            (State::Deleting | State::Deleted, Action::VerifyAbsent(proof)) => {
                verify_quiescent(request, proof, false)?;
                self.cell.reserved = Resources::default();
                self.cell.state = State::Deleted;
            }
            _ => return Err("invalid lifecycle transition"),
        }
        Ok(())
    }
}

fn verify_quiescent(
    request: &Binding,
    proof: Option<&Proof>,
    retain_storage: bool,
) -> Result<(), &'static str> {
    let proof = proof.ok_or("missing host observation")?;
    if proof.binding != *request
        || proof.storage != retain_storage
        || proof.mounts
        || proof.processes
        || proof.attachments
    {
        return Err("host observation does not confirm the requested state");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use cells_core::{CellSpec, Isolation, compute::Launch};

    const BOTH: [Isolation; 2] = [Isolation::Microvm, Isolation::Container];

    fn fixture(isolation: Isolation) -> Lifecycle {
        let launch = Launch::parse("dev", &["--ttl", "60"]).unwrap();
        let cell = Cell {
            id: "cell-1".into(),
            generation: 7,
            host: "worker-1".into(),
            expires_at: i64::from(launch.lease_seconds),
            state: State::Running,
            reserved: launch.cost(),
            spec: CellSpec {
                name: launch.name,
                isolation,
                resources: launch.resources,
                lease_seconds: launch.lease_seconds,
            },
        };
        let provider = Provider {
            id: "local".into(),
            version: "1".into(),
            isolation,
            image: launch.image,
            digest: format!("sha256:{}", "0".repeat(64)),
            network_none: true,
            max: launch.resources,
            overhead_mib: 0,
        };
        Lifecycle::charged(cell, "runner-1", "runtime-1", &provider).unwrap()
    }

    fn quiet(key: &Binding, storage: bool) -> Proof {
        Proof {
            binding: key.clone(),
            storage,
            mounts: false,
            processes: false,
            attachments: false,
        }
    }

    fn restart(model: &Lifecycle) -> Lifecycle {
        let saved = serde_json::to_vec(model).unwrap();
        let restored: Lifecycle = serde_json::from_slice(&saved).unwrap();
        assert_eq!(&restored, model);
        restored
    }

    fn incomplete(expected: &Proof) -> [Proof; 4] {
        let mut wrong: [Proof; 4] = std::array::from_fn(|_| expected.clone());
        wrong[0].storage = !expected.storage;
        wrong[1].mounts = true;
        wrong[2].processes = true;
        wrong[3].attachments = true;
        wrong
    }

    fn start(stopped: Option<&Proof>, available: Resources) -> Action<'_> {
        Action::Start { stopped, available }
    }

    #[track_caller]
    fn denied(model: &mut Lifecycle, key: &Binding, now: i64, action: Action<'_>) {
        let before = model.clone();
        assert!(model.apply(key, now, action).is_err());
        assert_eq!(*model, before);
    }

    #[test]
    fn unbound_or_unbooted_cells_cannot_become_running_allocations() {
        for isolation in BOTH {
            let model = fixture(isolation);
            let provider = &model.provider;
            let cell = model.cell().clone();
            let mut wrong = vec![cell.clone(); 6];
            wrong[0].generation = 0;
            wrong[1].expires_at = 0;
            wrong[2].spec.lease_seconds = 0;
            wrong[3].host = "../west".into();
            wrong[4].state = State::Deleting;
            wrong[5].reserved.scratch_gib = 0;
            for value in wrong {
                assert!(Lifecycle::charged(value, "runner", "allocation", provider).is_err());
            }
            assert!(Lifecycle::charged(cell.clone(), "operator", "allocation", provider).is_err());
            assert!(Lifecycle::charged(cell, "runner", " ", provider).is_err());
        }
    }

    #[test]
    fn stop_keeps_scratch_and_start_reacquires_compute_under_the_same_lease() {
        for isolation in BOTH {
            let mut model = fixture(isolation);
            let key = model.binding();
            let original = model.cell().clone();
            let stopped = quiet(&key, true);
            assert!(model.can_execute(&key, 1));
            denied(&mut model, &key, 1, Action::Stop(None));
            for bad in incomplete(&stopped) {
                denied(&mut model, &key, 1, Action::Stop(Some(&bad)));
            }
            for _ in 0..2 {
                model.apply(&key, 1, Action::Stop(Some(&stopped))).unwrap();
                model = restart(&model);
                assert!(!model.can_execute(&key, 1));
                assert_eq!(model.cell().state, State::Stopped);
                assert_eq!(
                    model.cell().reserved,
                    Resources {
                        scratch_gib: original.reserved.scratch_gib,
                        ..Resources::default()
                    }
                );
            }

            let available = Resources {
                scratch_gib: 0,
                ..original.reserved
            };
            denied(&mut model, &key, 2, start(None, available));
            for bad in incomplete(&stopped) {
                denied(&mut model, &key, 2, start(Some(&bad), available));
            }
            let mut short = available;
            short.vcpu -= 1;
            denied(&mut model, &key, 2, start(Some(&stopped), short));
            short = available;
            short.memory_mib = original.spec.resources.memory_mib;
            denied(&mut model, &key, 2, start(Some(&stopped), short));

            let last = original.expires_at - 1;
            model
                .apply(&key, last, start(Some(&stopped), available))
                .unwrap();
            model = restart(&model);
            let mut next = key.clone();
            next.generation += 1;
            assert_eq!(model.binding(), next);
            assert_eq!(model.cell().reserved, original.reserved);
            assert_eq!(model.cell().expires_at, original.expires_at);
            assert!(model.can_execute(&next, last));
            assert!(!model.can_execute(&next, original.expires_at));
            assert!(!model.can_execute(&key, last));
            denied(&mut model, &key, last, start(Some(&stopped), available));
            denied(&mut model, &key, last, Action::Delete);
            denied(&mut model, &next, last, Action::Stop(Some(&stopped)));
        }
    }

    #[test]
    fn start_cannot_wrap_the_generation_or_race_expiry() {
        for isolation in BOTH {
            let mut late = fixture(isolation);
            let available = late.cell().reserved;
            let mut exhausted = late.clone();
            exhausted.cell.generation = u64::MAX;
            let key = exhausted.binding();
            let disk = quiet(&key, true);
            exhausted.apply(&key, 1, Action::Stop(Some(&disk))).unwrap();
            denied(&mut exhausted, &key, 2, start(Some(&disk), available));

            let key = late.binding();
            let disk = quiet(&key, true);
            late.apply(&key, 1, Action::Stop(Some(&disk))).unwrap();
            let held = late.cell().reserved;
            let deadline = late.cell().expires_at;
            let result = late.apply(&key, deadline, start(Some(&disk), available));
            assert!(result.is_err());
            assert_eq!(late.cell().state, State::Deleting);
            assert_eq!(late.cell().reserved, held);
            assert_eq!(late.binding(), key);
        }
    }

    #[test]
    fn request_and_host_proof_must_each_match_every_identity_field() {
        for isolation in BOTH {
            let initial = fixture(isolation);
            let key = initial.binding();
            let mut wrong: [Binding; 10] = std::array::from_fn(|_| key.clone());
            wrong[0].owner.push('x');
            wrong[1].cell_id.push('x');
            wrong[2].allocation_id.push('x');
            wrong[3].host.push('x');
            wrong[4].generation += 1;
            wrong[5].provider.isolation = match isolation {
                Isolation::Microvm => Isolation::Container,
                Isolation::Container => Isolation::Microvm,
            };

            wrong[6].provider.id.push('x');
            wrong[7].provider.version.push('2');
            wrong[8].provider.digest = format!("sha256:{}", "1".repeat(64));
            wrong[9].provider.image.push('x');
            for other in wrong {
                let mut model = initial.clone();
                let stopped = quiet(&key, true);
                let foreign = quiet(&other, true);
                assert!(!model.can_execute(&other, 1));
                denied(&mut model, &other, 1, Action::Delete);
                denied(&mut model, &other, 1, Action::Stop(Some(&foreign)));
                denied(&mut model, &key, 1, Action::Stop(Some(&foreign)));
                model.apply(&key, 1, Action::Stop(Some(&stopped))).unwrap();
                let available = initial.cell().reserved;
                denied(&mut model, &other, 2, start(Some(&stopped), available));
                denied(&mut model, &key, 2, start(Some(&foreign), available));
                model.apply(&key, 3, Action::Delete).unwrap();
                let absent = quiet(&other, false);
                denied(&mut model, &key, 3, Action::VerifyAbsent(Some(&absent)));
            }
        }
    }

    fn check_recovery(mut model: Lifecycle, now: i64) {
        let key = model.binding();
        let disk = quiet(&key, true);
        let held = model.cell().reserved;
        let available = model.running_charge;
        let absent = quiet(&key, false);
        let deadline = model.cell().expires_at;
        model.expire(deadline - 1);
        denied(
            &mut model,
            &key,
            deadline - 1,
            Action::VerifyAbsent(Some(&absent)),
        );

        for _ in 0..2 {
            model = restart(&model);
            if now >= deadline {
                model.expire(now);
            } else {
                model.apply(&key, now, Action::Delete).unwrap();
            }
            assert_eq!(model.cell().state, State::Deleting);
            assert_eq!(model.cell().reserved, held);
            assert!(!model.can_execute(&key, now));
            denied(&mut model, &key, now, Action::Stop(Some(&disk)));
            denied(&mut model, &key, now, start(Some(&disk), available));
            denied(&mut model, &key, now, Action::VerifyAbsent(None));
            for partial in incomplete(&absent) {
                denied(&mut model, &key, now, Action::VerifyAbsent(Some(&partial)));
            }
        }
        for _ in 0..2 {
            model = restart(&model);
            model
                .apply(&key, now, Action::VerifyAbsent(Some(&absent)))
                .unwrap();
            model.apply(&key, now, Action::Delete).unwrap();
            model.expire(now);
            assert_eq!(model.cell().state, State::Deleted);
            assert_eq!(model.cell().reserved, Resources::default());
        }
    }

    #[test]
    fn recovery_keeps_the_remaining_charge_until_every_resource_is_gone() {
        for isolation in BOTH {
            let running = fixture(isolation);
            let key = running.binding();
            let deadline = running.cell().expires_at;
            let disk = quiet(&key, true);
            let mut stopped = running.clone();
            stopped.apply(&key, 1, Action::Stop(Some(&disk))).unwrap();
            for model in [running, stopped] {
                check_recovery(model.clone(), deadline - 1);
                check_recovery(model, deadline);
            }
        }
    }
}
