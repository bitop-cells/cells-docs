"use strict";
const $ = (id) => document.getElementById(id);
const esc = (x) =>
  String(x ?? "—").replace(
    /[&<>"']/g,
    (c) =>
      ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[
        c
      ],
  );
const org = "https://github.com/bitop-cells/";
const link = (url, label) =>
  url?.startsWith(org)
    ? '<a href="' +
      esc(url) +
      '" target="_blank" rel="noopener">' +
      esc(label) +
      " ↗</a>"
    : esc(label);
const short = (sha) => esc(sha?.slice(0, 7));
const time = (stamp) =>
  stamp
    ? new Date(stamp).toLocaleTimeString([], {
        hour: "numeric",
        minute: "2-digit",
      })
    : "—";
const age = (stamp) => (Date.now() - Date.parse(stamp)) / 1000;
function ago(stamp) {
  const d = age(stamp);
  return !isFinite(d)
    ? "—"
    : d < 60
      ? "just now"
      : d < 3600
        ? Math.floor(d / 60) + "m ago"
        : d < 86400
          ? Math.floor(d / 3600) + "h ago"
          : Math.floor(d / 86400) + "d ago";
}
const pill = (c, label) =>
  '<span class="pill ' + c + '">' + esc(label) + "</span>";
let data,
  filter = "All",
  opened = null;
const labels = {
  pass: "Passing",
  fail: "Failing",
  wait: "Running",
  none: "No current run",
  error: "Unavailable",
  old: "Stale",
};
const failed = ["failure", "timed_out", "startup_failure", "action_required"];
const why = (w) =>
  w.failure?.private_access
    ? "Private dependency access · tests skipped"
    : w.failure?.step
      ? "Failed at " + w.failure.step
      : "";
const reasons = (g) => [
  ...new Set(
    (g?.runs ?? [])
      .filter((w) => w.sha === g.sha && failed.includes(w.conclusion))
      .map(why)
      .filter(Boolean),
  ),
];
function ci(g) {
  if (!g || g.error || !g.sha || !g.runs) return "error";
  if (age(g.checked) > 630) return "old";
  const runs = g.runs.filter((x) => x.sha === g.sha);
  if (runs.some((x) => failed.includes(x.conclusion))) return "fail";
  if (runs.some((x) => x.status !== "completed")) return "wait";
  return runs.length && runs.every((x) => x.conclusion === "success")
    ? "pass"
    : "none";
}
function state(l, g) {
  if (l.missing) return "No checkout";
  if (l.error) return "Git unavailable";
  let s = [];
  if (l.dirty) s.push(l.dirty + " changed");
  if (l.ahead) s.push(l.ahead + " ahead");
  if (l.behind) s.push(l.behind + " behind");
  if (g?.sha && g.sha !== l.sha && !l.ahead && !l.behind)
    s.push("Different HEAD");
  return s.join(" · ") || "Clean";
}
function details(r) {
  const g = r.github,
    l = r.local,
    base = org + r.name;
  const workflows = (g?.runs ?? [])
    .map(
      (w) =>
        '<div class="tags">' +
        link(w.url, w.name) +
        "<span>" +
        esc(w.conclusion || w.status) +
        " · " +
        short(w.sha) +
        (w.sha !== g.sha ? " (older commit)" : "") +
        " · " +
        ago(w.updated_at) +
        "</span>" +
        (w.sha === g.sha && failed.includes(w.conclusion) && why(w)
          ? '<span class="why">' + esc(why(w)) + "</span>"
          : "") +
        "</div>",
    )
    .join("");
  return (
    '<div class="detail">' +
    (g?.error ? "<p>" + esc(g.error) + "</p>" : "") +
    "<p>Local checkout · " +
    esc(l.error || l.branch) +
    " · " +
    short(l.sha) +
    " · " +
    esc(state(l, g)) +
    "</p><p>GitHub · " +
    esc(g?.default_branch) +
    " · " +
    short(g?.sha) +
    " · " +
    esc(g?.subject) +
    "</p>" +
    workflows +
    '<div class="tags">' +
    link(base, "Repository") +
    link(base + "/actions", "All checks") +
    link(base + "/pulls", "PRs (" + (g?.prs ?? "—") + ")") +
    link(base + "/issues", "Issues (" + (g?.issues ?? "—") + ")") +
    link(base + "/releases", "Releases") +
    "</div></div>"
  );
}
function list() {
  const active = (r, f) =>
    f === "All" ||
    (f === "Changed locally"
      ? r.local.dirty || r.local.ahead
      : labels[ci(r.github)] === f);
  $("filters").innerHTML = [
    "All",
    "Failing",
    "Passing",
    "Running",
    "Changed locally",
  ]
    .map(
      (f) =>
        '<button aria-pressed="' +
        (f === filter) +
        '" data-filter="' +
        f +
        '">' +
        f +
        " " +
        data.repos.filter((r) => active(r, f)).length +
        "</button>",
    )
    .join("");
  const items = data.repos.filter(
    (r) =>
      active(r, filter) &&
      r.name.includes($("search").value.toLowerCase().trim()),
  );
  $("results").innerHTML =
    '<div class="line labels"><span>Repository</span><span>Actions</span><span>Latest on GitHub</span><span>PRs</span><span>Issues</span><span>Release</span><span></span></div>' +
    (items
      .map((r) => {
        const g = r.github,
          s = ci(g),
          show = opened === r.name;
        return (
          '<button class="line repo" data-name="' +
          r.name +
          '" aria-expanded="' +
          show +
          '"><span><b>' +
          esc(r.name) +
          "</b><small>" +
          esc(state(r.local, g)) +
          "</small></span><span>" +
          pill(s, g ? labels[s] : "Loading") +
          (s === "fail"
            ? reasons(g)
                .map((x) => '<small class="why">' + esc(x) + "</small>")
                .join("")
            : "") +
          '</span><span class="trunc">' +
          esc(g?.subject) +
          "<small>" +
          short(g?.sha) +
          " · " +
          ago(g?.committed_at) +
          "</small></span><span>" +
          esc(g?.prs) +
          "</span><span>" +
          esc(g?.issues) +
          '</span><span class="trunc mono">' +
          esc(g?.release) +
          '</span><span class="arrow">' +
          (show ? "−" : "+") +
          "</span></button>" +
          (show ? details(r) : "")
        );
      })
      .join("") || '<p class="empty">No matching repositories.</p>');
}
const dot = (i, c) =>
  '<span class="node">' +
  (c === "done" ? "✓" : String(i + 1).padStart(2, "0")) +
  "</span>";
const tone = (s) =>
  ({
    "Verified in pilot": "done",
    "Verified in lab": "done",
    "In progress": "active",
    Partial: "partial",
  })[s] || "";
const icon =
  '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7"><path d="M1 12h6m10 0h6"/><circle cx="12" cy="12" r="5"/></svg>';
function meter(items, title, unit = "milestones") {
  const done = items.filter(([state]) => state === "done").length;
  const total = items.length;
  const percent = Math.round((100 * done) / total);
  return `<span class="meter${done === total ? " complete" : ""}">
    <span class="values"><strong>${percent}%</strong><span>${done} / ${total} <span class="unit">${unit}</span></span></span>
    <progress aria-label="${esc(title)} · ${unit} completed" value="${done}" max="${total}"></progress>
  </span>`;
}

function labVerified(ref) {
  return data.plan.lab?.some((work) => work.release === ref);
}
function workByRelease(ref) {
  const p = data.plan;
  return [p.current, ...(p.queued || []), ...(p.lab || [])].find(
    (work) => work.release === ref,
  );
}
function stepStatus(state, ref) {
  if (state === "done" && labVerified(ref)) return pill("", "Verified in lab");
  if (state === "done") return pill("pass", "Verified");
  if (state === "active") return pill("live", "In progress");
  return pill("", state === "partial" ? "Partial" : "Planned");
}
function workDetails(work) {
  modal(
    work.title,
    "<p>" + esc(work.summary) + "</p>" +
      meter(work.steps, work.title, "checks") +
      work.steps.map(([state, label]) =>
        "<p>" + stepStatus(state) + " " + esc(label) + "</p>"
      ).join("") +
      "<p>" + work.repos.map((n) => link(org + n, n)).join(" · ") +
      "</p><p>Roadmap review · " + esc(data.plan.reviewed) + "</p>",
  );
}
function reference(ref) {
  if (!ref) return "";
  const work = workByRelease(ref);
  if (!work) return `<small>${esc(ref)}</small>`;
  const done = work.steps.filter(([state]) => state === "done").length;
  return `<button class="checks" data-checks="${esc(ref)}" aria-haspopup="dialog"
    aria-label="${esc(work.title)} · ${done} of ${work.steps.length} checks verified">
    ${esc(ref)} · ${done}/${work.steps.length} checks →</button>`;
}
function checklist(items, index, open) {
  return `<details class="milestones" ${open ? "open" : ""}>
    <summary data-stage="${index}">Milestones</summary>
    <ul>${items
      .map(
        ([state, label, ref]) => `<li>
    <span>${esc(label)}</span>
    ${reference(ref)}
    ${stepStatus(state, ref)}
    </li>`,
      )
      .join("")}</ul>
  </details>`;
}
function paint() {
  const p = data.plan,
    work = p.current,
    tab = location.hash.slice(1).split("/")[0];
  const view = ["github", "roadmap"].includes(tab) ? tab : "overview";
  document
    .querySelectorAll("nav a")
    .forEach((a) => a.classList.toggle("current", a.hash === "#" + view));
  $("overview").hidden = view !== "overview";
  $("roadmap").hidden = view !== "roadmap";
  $("github").hidden = view === "roadmap";
  const modified = data.repos
    .filter((r) => r.local.dirty || r.local.ahead)
    .map((r) => r.name);
  const heading = {
    overview: "Platform progress",
    roadmap: "Delivery roadmap",
    github: "GitHub status",
  }[view];
  const milestones = p.stages.flatMap((stage) => stage[5]);
  const verified = milestones.filter(([state]) => state === "done").length;
  const labCount = milestones.filter(([, , ref]) => labVerified(ref)).length;
  const status = {
    overview: modified.length
      ? "Local work in " + modified.join(", ")
      : "No pending local changes detected.",
    roadmap:
      `${verified} of ${milestones.length} milestones verified. ` +
      (labCount ? `${labCount} verified in the lab only. ` : "") +
      "Each milestone counts equally. Reviewed " +
      p.reviewed,
    github:
      "Default branch checks, open pull requests and issues. Select a row to see each workflow.",
  };
  $("intro").innerHTML =
    "<h1>" + heading + "</h1><p>" + esc(status[view]) + "</p>";
  $("focus").innerHTML =
    '<div class="eyebrow">' +
    esc(work.release) +
    " &nbsp;·&nbsp; " +
    (work.steps.every((s) => s[0] === "done") ? "Delivered" : "In progress") +
    "</div><h2>" +
    esc(work.title) +
    "</h2><p>" +
    esc(work.summary) +
    "</p>" +
    meter(work.steps, work.title, "steps") +
    '<button id="showWork">View work details &nbsp; →</button>';
  $("showWork").onclick = () => workDetails(work);
  $("roadmap").onclick = (event) => {
    const target = event.target.closest("button[data-checks]");
    if (target) workDetails(workByRelease(target.dataset.checks));
  };
  $("commits").innerHTML =
    data.repos
      .filter((r) => r.local.sha)
      .sort((a, b) => b.local.committed_at.localeCompare(a.local.committed_at))
      .slice(0, 3)
      .map((r) => {
        const l = r.local;
        return (
          '<a class="commit" href="#github/' +
          r.name +
          '">' +
          icon +
          "<div><small>" +
          ago(l.committed_at) +
          "</small><b>" +
          esc(r.name) +
          "</b><p>" +
          esc(l.subject) +
          "</p></div></a>"
        );
      })
      .join("") || '<p class="empty">No local checkouts found.</p>';
  const expanded = new Set(
    [...document.querySelectorAll(".milestones[open] summary")].map(
      (x) => x.dataset.stage,
    ),
  );
  $("rail").innerHTML = p.stages
    .map(
      ([title, s, , , , items], i) =>
        `<a class="stage ${tone(s)}" href="#roadmap/${i}">
      ${dot(i, tone(s))}<span class="stage-name">${esc(title)}</span>${meter(items, title)}
    </a>`,
    )
    .join("");
  $("roadmap").innerHTML =
    '<div class="panel">' +
    p.stages
      .map(
        ([title, s, progress, next, rc, items], i) =>
          `<article id="step${i}" class="tile plan ${tone(s)}">
          ${dot(i, tone(s))}
          <div class="stage-body">
            <div class="tags"><h3>${esc(title)}</h3>${rc ? `<small>${esc(rc)}</small>` : ""}
              ${pill(s === "Verified in pilot" ? "pass" : s === "In progress" ? "live" : "", s)}
            </div>
            ${meter(items, title)}
            <div class="stage-copy"><p>${esc(progress)}</p><p><b>Next</b> · ${esc(next)}</p></div>
            ${checklist(items, i, expanded.has(String(i)))}
          </div>
        </article>`,
      )
      .join("") +
    '</div><div class="heading sub"><h2>Release history</h2></div><div class="panel">' +
    p.releases
      .map(
        ([rc, title, msg, repo, n]) =>
          '<article class="tile"><b class="sha">' +
          esc(rc) +
          "</b><div>" +
          link(org + repo + "/releases/tag/v0.2.0-rc." + n, title) +
          "<p>" +
          esc(msg) +
          "</p></div></article>",
      )
      .join("") +
    "</div>";
  list();
  clock();
}
function clock() {
  const fresh = data.watch && age(data.at) < 90;
  $("clock").className = fresh ? "fresh" : "";
  $("clock").textContent =
    (fresh ? "Updated " : data.watch ? "Paused · " : "Snapshot · ") +
    time(data.at);
  const last = data.repos
    .map((r) => r.github?.checked)
    .filter(Boolean)
    .sort()[0];
  $("last").textContent = data.syncing
    ? "Checking GitHub…"
    : last
      ? "GitHub checked " + ago(last)
      : "GitHub unavailable";
}
function modal(title, body) {
  document.querySelector("dialog h2").textContent = title;
  $("about").innerHTML = body;
  document.querySelector("dialog").showModal();
}
$("info").onclick = () =>
  modal(
    "About these updates",
    "<p>Roadmap and release notes are maintained by hand. Last reviewed " +
      esc(data.plan.reviewed) +
      ".</p><p>Local Git · " +
      esc(new Date(data.at).toLocaleString()) +
      ". Ahead and behind use the last fetched upstream. Recent commits show the latest local commit per repository.</p><p>GitHub · The tracker checks the default branch every five minutes. Only runs for the current commit count. Release tags include prereleases.</p><p>The laptop tracker refreshes local changes every 20 seconds. Milestone counts come from the reviewed roadmap. Reopen the dashboard with Progress.command in cells-docs.</p>",
  );
$("close").onclick = () => document.querySelector("dialog").close();
$("search").oninput = list;
$("filters").onclick = (e) => {
  if (e.target.dataset.filter) {
    filter = e.target.dataset.filter;
    list();
    document.querySelector("[aria-pressed=true]").focus();
  }
};
$("results").onclick = (e) => {
  const n = e.target.closest("button")?.dataset.name;
  if (n) {
    opened = opened === n ? null : n;
    list();
    document
      .querySelector('[data-name="' + n + '"]')
      .focus({ preventScroll: true });
  }
};
function navigate() {
  const [tab, key] = location.hash.slice(1).split("/");
  opened = data.repos.find((r) => r.name === key)?.name;
  filter = "All";
  $("search").value = "";
  paint();
  const anchor =
    tab === "roadmap"
      ? $("step" + key)
      : opened
        ? document.querySelector('[data-name="' + opened + '"]')
        : null;
  if (anchor && tab === "roadmap") anchor.querySelector("details").open = true;
  if (anchor) anchor.scrollIntoView({ block: "center" });
  else window.scrollTo(0, 0);
}
window.updateCells = (next) => {
  if (data && data.at >= next.at) return;
  const focused = document.activeElement?.dataset;
  // One release can verify a milestone in more than one stage.
  const stage = document.activeElement?.closest("article.plan")?.id;
  data = next;
  paint();
  if (focused?.checks && stage)
    $(stage)
      ?.querySelector(`button[data-checks="${CSS.escape(focused.checks)}"]`)
      ?.focus({ preventScroll: true });
  if (focused?.stage)
    document
      .querySelector(`summary[data-stage="${focused.stage}"]`)
      ?.focus({ preventScroll: true });
  if (focused?.name)
    document
      .querySelector('[data-name="' + focused.name + '"]')
      ?.focus({ preventScroll: true });
};
data = CELLS_INITIAL_SNAPSHOT;
window.onhashchange = navigate;
navigate();
if (location.protocol === "file:") {
  setInterval(() => {
    clock();
    const script = document.createElement("script");
    script.src = "./status.js?at=" + Date.now();
    script.onload = script.onerror = () => script.remove();
    document.head.append(script);
    if (age(data.at) > 630) list();
  }, 10000);
}
