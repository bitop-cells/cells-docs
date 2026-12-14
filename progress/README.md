# Private progress tracker

On macOS, double-click [Progress.command](../Progress.command) in Finder.
From the docs checkout on macOS or Linux, run the following command.

```sh
python3 -B progress/track.py --watch --open
```

Use Python 3, Git and the GitHub CLI. Check your access with `gh auth status`.
The tracker reads the nine sibling checkouts and queries GitHub with your existing
account. It starts no server. Missing repositories and unavailable results are
marked in the page. The private files in `~/.local/state/bitop-cells/progress/`
include repository names, branches and commit subjects. Keep that directory local.

- Local status and [milestone notes](roadmap.json) refresh every 20 seconds between GitHub checks. The open page checks for changes every 10 seconds.
- GitHub is checked roughly every five minutes. Workflow results are the latest for each workflow in the last 100 default-branch runs. Compare the run commit with the branch tip. Releases can include prereleases.
- Ahead and behind counts use the last locally fetched upstream. The tracker never fetches or changes a branch.
- The roadmap reflects maintained notes. A green build alone cannot confirm a deployment.

## Reading progress

Select any stage in Overview to open its milestones. The percentage is the
number of verified milestones divided by the number listed for that stage,
rounded to the nearest whole percent. Each item counts once. A step in
progress earns credit when its acceptance check passes. The release card
uses its own checklist. Neither measure predicts delivery dates.

When updating [the roadmap data](roadmap.json), keep each stage's summary,
next action and milestone list together. A milestone contains its state
(`pending`, `partial`, `active` or `done`), a unique label within the stage, and an
optional release reference. Check the evidence before marking it done.
Use `active` for the first unfinished milestone in build order. Use `partial`
for later work that has evidence but still needs verification. A release
reference matching `current`, `queued` or `lab` opens its checklist.
Move a fully verified experiment into `lab` while it remains unavailable
to the pilot. Its checks count toward engineering progress. The dashboard
marks it **Verified in lab** and reports the lab-only count separately.
Remove the lab entry when a rollout has been verified and recorded.
Only complete milestones count toward the stage percentage.
If an edit leaves a list empty or malformed, the watcher keeps the last
valid snapshot until the data is corrected.

## Stopping the tracker

Press Ctrl-C to stop a foreground watcher. Launching again opens the existing
page if a watcher is running. Omit `--watch` for a snapshot. The tracker is
outside the public site build.
