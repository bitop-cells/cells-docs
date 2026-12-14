# Documentation

Start at `DIRECTION.md` for product priorities. Use current APIs and tests to verify claims. Distinguish deployed, local, simulated and proposed behavior.

See `VERIFICATION.md` for prerequisites. Run `./check` here or `./check all` for the code checkouts. `./check release` also verifies sibling revisions and both sites.

`PLAN.md` records the original proposal. Mark illustrative records and never substitute them for fleet observations.

For public documentation, follow [site/AGENTS.md](site/AGENTS.md) and run `./site/check`. The site is a standalone build. Keep private engineering notes and deployment records outside its build context.

When a milestone starts, changes status or ships, update `progress/roadmap.json` alongside the roadmap and verification record. The laptop tracker reads these notes directly. Keep them free of credentials and private infrastructure details.
