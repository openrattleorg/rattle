// Copyright 2026 Open Rattle contributors. Apache-2.0.
// Reads the numbers the web page shows from the public GitHub API and builds
// stats.json. Everything here is plain logic with the network passed in, so
// the tests run it in node against made-up GitHub answers.
//
// One run is one round of publish.sh, which does up to four a timer tick
// until every fork has been looked at. It may make at most
// LIMITS.withToken GitHub calls (LIMITS.withoutToken with no token: an
// address without a token gets 60 calls an hour, and twelve runs share
// them), plus one search call, which GitHub counts apart. Twelve runs an
// hour stay inside the 1000 calls an hour an Actions token gets.
// What does not fit in one run waits for the next: the forks are checked
// oldest first, and the sweep over every fork of upstream takes a page or
// two a run.
//
// Any GitHub failure (no answer, a rate limit, a 5xx, an answer in another
// shape) stops the run with nothing written, so the last good file stays.

export const OURS = "openrattleorg/rattle";
export const UPSTREAM = "anthropics/rattle";
export const VERSION = 1;
export const LIMITS = {
  withToken: 38, // GitHub calls a run with a token
  withoutToken: 4, // and without one
  tracked: 15, // forks measured again every run: the ten shown and five behind them
  shown: 10, // rows in the table
  perPage: 50, // forks per sweep page
  sweepPages: 2, // sweep pages a run
  queue: 100, // forks waiting for their first measure
  people: 10, // pages of 100 contributors read for one fork
};

const API = "https://api.github.com";
const NAME = /^[A-Za-z0-9](?:[A-Za-z0-9-]{0,38})\/[A-Za-z0-9._-]{1,100}$/;
const LOGIN = /^[A-Za-z0-9](?:[A-Za-z0-9-]{0,38})(?:\[bot\])?$/;
const BRANCH = /^[A-Za-z0-9._\/-]{1,200}$/;
const STAMP = /^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ$/;

// A GitHub failure: the run stops and nothing is written.
export class Stop extends Error {}

const isCount = (v) => typeof v === "number" && Number.isSafeInteger(v) && v >= 0;
const isStamp = (v) => typeof v === "string" && STAMP.test(v) && !Number.isNaN(Date.parse(v));
const isName = (v) => typeof v === "string" && NAME.test(v);
const isBranch = (v) => typeof v === "string" && BRANCH.test(v) && !v.includes("..");
const isObject = (v) => typeof v === "object" && v !== null && !Array.isArray(v);
const need = (ok, what) => {
  if (!ok) throw new Stop(`${what}: not the expected shape`);
};
const stamp = (date) => date.toISOString().replace(/\.\d+Z$/, "Z");

// Most commits ahead first, then most contributors, then most stars, then
// by name: the order .github/scripts/fork_table.py builds the page with.
export const before = (a, b) =>
  b.ahead - a.ahead || b.contributors - a.contributors || b.stars - a.stars || (a.name < b.name ? -1 : a.name > b.name ? 1 : 0);

const freshState = () => ({
  turn: 0,
  upstream: null, // {pushed_at, branch, logins, anon}
  tracked: {}, // name -> {branch, pushed_at, stars, ahead, contributors, measured, base, checked}
  queue: [], // [{name, branch, pushed_at, stars}]
  sweep: { page: 1, started: null, since: null, sweeps: 0, complete: false },
  counts: null, // {forks, merged_prs, checked}
});

const validEntry = (e) =>
  isObject(e) && isBranch(e.branch) && isStamp(e.pushed_at) && isCount(e.stars) &&
  (e.ahead === null || isCount(e.ahead)) && (e.contributors === null || isCount(e.contributors)) &&
  (e.measured === null || isStamp(e.measured)) && (e.base === null || isStamp(e.base)) &&
  (e.checked === null || isStamp(e.checked));

const validState = (s) =>
  isObject(s) && isCount(s.turn) &&
  (s.upstream === null || (isObject(s.upstream) && isStamp(s.upstream.pushed_at) && isBranch(s.upstream.branch) &&
    Array.isArray(s.upstream.logins) && s.upstream.logins.length <= 1000 &&
    s.upstream.logins.every((l) => typeof l === "string" && LOGIN.test(l)) && isCount(s.upstream.anon))) &&
  isObject(s.tracked) && Object.keys(s.tracked).length <= LIMITS.tracked + 1 &&
  Object.entries(s.tracked).every(([name, e]) => isName(name) && validEntry(e)) &&
  Array.isArray(s.queue) && s.queue.length <= LIMITS.queue &&
  s.queue.every((q) => isObject(q) && isName(q.name) && isBranch(q.branch) && isStamp(q.pushed_at) && isCount(q.stars)) &&
  isObject(s.sweep) && isCount(s.sweep.page) && s.sweep.page >= 1 && isCount(s.sweep.sweeps) &&
  (s.sweep.started === null || isStamp(s.sweep.started)) && (s.sweep.since === null || isStamp(s.sweep.since)) &&
  typeof s.sweep.complete === "boolean" &&
  (s.counts === null || (isObject(s.counts) && isCount(s.counts.forks) && isCount(s.counts.merged_prs) &&
    isStamp(s.counts.checked)));

const validRow = (r) => isObject(r) && isName(r.name) && isCount(r.ahead) && r.ahead > 0 && isCount(r.contributors) && isCount(r.stars);

// True when a document is one this code would write: every number a plain
// count, the rows in rank order with no fork twice, the dates real.
export const valid = (doc) => {
  if (!isObject(doc) || doc.version !== VERSION || !isStamp(doc.updated) || !validState(doc.state)) return false;
  if (doc.as_of !== null && !(isStamp(doc.as_of) && doc.as_of <= doc.updated)) return false;
  if (doc.repo !== null) {
    const r = doc.repo;
    if (!isObject(r) || r.name !== OURS || doc.as_of === null) return false;
    if (![r.stars, r.forks, r.ahead, r.contributors, r.merged_prs].every(isCount)) return false;
  }
  const f = doc.forks;
  if (!isObject(f) || typeof f.complete !== "boolean" || !Array.isArray(f.rows) || f.rows.length > LIMITS.shown) return false;
  if (!f.rows.every(validRow) || new Set(f.rows.map((r) => r.name)).size !== f.rows.length) return false;
  for (let i = 1; i < f.rows.length; i += 1) if (before(f.rows[i - 1], f.rows[i]) >= 0) return false;
  if (f.complete && (doc.repo === null || !f.rows.some((r) => r.name === OURS))) return false;
  return true;
};

// GitHub, with the calls counted. `core` is what this run may still spend.
const client = (fetch, token, budget, tally) => {
  const headers = { Accept: "application/vnd.github+json", "X-GitHub-Api-Version": "2022-11-28", "User-Agent": "openrattle-stats" };
  if (token) headers.Authorization = `Bearer ${token}`;
  const gh = {
    core: budget,
    // The parsed answer; undefined for a 404 when the caller allows one.
    async get(path, { search = false, gone = false } = {}) {
      if (!search) {
        if (gh.core < 1) throw new Error(`no call left for ${path}`); // a bug here, not GitHub's doing
        gh.core -= 1;
      }
      tally.calls += 1;
      let answer;
      try {
        answer = await fetch(API + path, { headers, redirect: "follow", signal: AbortSignal.timeout(10000) });
      } catch {
        throw new Stop(`${path}: no answer`);
      }
      if (answer.status !== 200) {
        try {
          await answer.body?.cancel();
        } catch {
          // nothing to free
        }
        if (gone && answer.status === 404) return undefined;
        throw new Stop(`${path}: HTTP ${answer.status}`);
      }
      try {
        return await answer.json();
      } catch {
        throw new Stop(`${path}: not JSON`);
      }
    },
  };
  return gh;
};

// The people with commits on a repository's default branch, bots left out:
// {logins, anon}, undefined when the repository is gone, null when the run
// has no call left for the next page.
const people = async (gh, name) => {
  const logins = [];
  let anon = 0;
  for (let page = 1; page <= LIMITS.people; page += 1) {
    if (gh.core < 1) return null;
    const path = `/repos/${name}/contributors?per_page=100&anon=1&page=${page}`;
    const list = await gh.get(path, { gone: true });
    if (list === undefined) return undefined;
    need(Array.isArray(list) && list.length <= 100, path);
    for (const p of list) {
      need(isObject(p), path);
      if (p.type === "Bot" || (typeof p.login === "string" && p.login.endsWith("[bot]"))) continue;
      if (typeof p.login === "string") {
        need(LOGIN.test(p.login), path);
        logins.push(p.login);
      } else {
        anon += 1; // a commit email with no account; the address is never kept
      }
    }
    if (list.length < 100) break;
  }
  return { logins, anon };
};

// The people who wrote a page of compare commits, bots left out: logins,
// and for a commit with no linked account its author email, as
// fork_table.py counts them (held only for the count, never written out).
const writers = (commits, logins, names, path) => {
  for (const c of commits) {
    need(isObject(c), path);
    const user = isObject(c.author) ? c.author : null;
    if (user && (user.type === "Bot" || (typeof user.login === "string" && user.login.endsWith("[bot]")))) continue;
    if (user && typeof user.login === "string") {
      need(LOGIN.test(user.login), path);
      logins.add(user.login);
    } else {
      const who = isObject(c.commit) && isObject(c.commit.author) ? c.commit.author : {};
      if (typeof who.name === "string" && who.name.endsWith("[bot]")) continue;
      names.add(typeof who.email === "string" ? who.email.toLowerCase() : "?");
    }
  }
};

// Commits ahead and the people who wrote them. Ours is measured against
// upstream, with upstream's own authors taken off. Every other fork is
// measured against our main: one that merged our work would otherwise be
// credited with our commits and our contributors, and ours holds every
// upstream commit, so what is left is the fork's own work. Returns "gone"
// when the fork or its branch no longer exists, false when there was no
// room to finish, true when the entry is now measured.
const measure = async (gh, state, name, entry) => {
  const up = state.upstream;
  if (!up || gh.core < 2) return false;
  const [owner, repo] = name.split("/");
  if (name === OURS) {
    const path = `/repos/${UPSTREAM}/compare/${up.branch}...${owner}:${repo}:${entry.branch}?per_page=1&page=2`;
    const cmp = await gh.get(path, { gone: true });
    if (cmp === undefined) return "gone";
    need(isObject(cmp) && isCount(cmp.ahead_by), path);
    let contributors = 0;
    if (cmp.ahead_by > 0) {
      const them = await people(gh, name);
      if (them === undefined) return "gone";
      if (them === null) return false;
      const upstream = new Set(up.logins);
      contributors = them.logins.filter((l) => !upstream.has(l)).length + Math.max(0, them.anon - up.anon);
    }
    entry.ahead = cmp.ahead_by;
    entry.contributors = contributors;
    entry.measured = entry.pushed_at;
    entry.base = up.pushed_at;
    return true;
  }
  const mine = state.tracked[OURS];
  if (!mine || !mine.pushed_at) return false;
  const logins = new Set();
  const names = new Set();
  let ahead = 0;
  for (let page = 1; page <= LIMITS.people; page += 1) {
    if (gh.core < 1) return false;
    const path = `/repos/${OURS}/compare/${mine.branch}...${owner}:${repo}:${entry.branch}?per_page=100&page=${page}`;
    const cmp = await gh.get(path, { gone: true });
    if (cmp === undefined) return "gone";
    need(isObject(cmp) && isCount(cmp.ahead_by) && Array.isArray(cmp.commits) && cmp.commits.length <= 100, path);
    ahead = cmp.ahead_by;
    writers(cmp.commits, logins, names, path);
    if (cmp.commits.length < 100 || page * 100 >= ahead) break;
  }
  entry.ahead = ahead;
  entry.contributors = ahead > 0 ? logins.size + names.size : 0;
  entry.measured = entry.pushed_at;
  entry.base = mine.pushed_at;
  return true;
};

// Measured since it, and what it is measured against, last moved.
const clean = (state, entry, name) =>
  entry.ahead !== null && entry.measured === entry.pushed_at && state.upstream !== null &&
  entry.base === (name === OURS ? state.upstream.pushed_at : state.tracked[OURS]?.pushed_at);

// Keeps ours and the best LIMITS.tracked - 1 others.
const trim = (state) => {
  const others = Object.entries(state.tracked).filter(([name]) => name !== OURS)
    .map(([name, e]) => ({ name, ahead: e.ahead ?? 0, contributors: e.contributors ?? 0, stars: e.stars }))
    .sort(before);
  for (const { name } of others.slice(LIMITS.tracked - 1)) delete state.tracked[name];
};

const worst = (state) => {
  const others = Object.entries(state.tracked).filter(([name]) => name !== OURS);
  if (others.length < LIMITS.tracked - 1) return -1;
  return Math.min(...others.map(([, e]) => e.ahead ?? 0));
};

// One tracked fork other than ours: its stars and last push, and a new
// measure when it or upstream has moved.
const refresh = async (gh, state, name, now) => {
  const entry = state.tracked[name];
  const path = `/repos/${name}`;
  const repo = await gh.get(path, { gone: true });
  if (repo === undefined || (isObject(repo) && repo.fork !== true)) {
    delete state.tracked[name];
    return;
  }
  need(isObject(repo) && isName(repo.full_name) && isCount(repo.stargazers_count) && isStamp(repo.pushed_at) &&
    isBranch(repo.default_branch), path);
  if (repo.full_name !== name) {
    // renamed or moved: keep it under the name it has now
    delete state.tracked[name];
    if (repo.full_name === OURS || state.tracked[repo.full_name]) return;
    state.tracked[repo.full_name] = entry;
    name = repo.full_name;
  }
  if (entry.branch !== repo.default_branch) entry.measured = null;
  entry.branch = repo.default_branch;
  entry.stars = repo.stargazers_count;
  entry.pushed_at = repo.pushed_at;
  if (!clean(state, entry, name)) {
    const done = await measure(gh, state, name, entry);
    if (done === "gone" || (done === true && entry.ahead === 0)) {
      delete state.tracked[name];
      return;
    }
    if (done !== true) return; // not checked this run: its old date stands
  }
  entry.checked = now;
};

const refreshTracked = async (gh, state, now) => {
  const names = Object.keys(state.tracked).filter((n) => n !== OURS)
    .sort((a, b) => (state.tracked[a].checked ?? "").localeCompare(state.tracked[b].checked ?? "") || a.localeCompare(b));
  for (const name of names) {
    if (gh.core < 1) return;
    await refresh(gh, state, name, now);
  }
};

// Forks waiting for a first measure: one that beats the last tracked fork
// takes its place.
const drain = async (gh, state, now) => {
  while (state.queue.length && gh.core >= 2) {
    const { name, branch, pushed_at, stars } = state.queue[0];
    if (name !== OURS && !state.tracked[name]) {
      const entry = { branch, pushed_at, stars, ahead: null, contributors: null, measured: null, base: null, checked: null };
      const done = await measure(gh, state, name, entry);
      if (done === false) return; // no room left: it stays first in the queue
      if (done === true && entry.ahead > 0 && entry.ahead > worst(state)) {
        entry.checked = now;
        state.tracked[name] = entry;
        trim(state);
      }
    }
    state.queue.shift();
  }
};

// The sweep over every fork of upstream, oldest first so the pages do not
// shift as new forks arrive. A fork joins the queue when it was pushed
// after the last sweep began (the first sweep: after upstream's last push,
// as fork_table.py does).
const sweep = async (gh, state, now) => {
  const s = state.sweep;
  for (let n = 0; n < LIMITS.sweepPages; n += 1) {
    if (gh.core < 1 || state.queue.length > LIMITS.queue - LIMITS.perPage) return;
    if (s.started === null) s.started = now;
    const since = s.since ?? state.upstream.pushed_at;
    const path = `/repos/${UPSTREAM}/forks?sort=oldest&per_page=${LIMITS.perPage}&page=${s.page}`;
    const list = await gh.get(path);
    need(Array.isArray(list) && list.length <= LIMITS.perPage, path);
    const queued = new Set(state.queue.map((q) => q.name));
    for (const f of list) {
      need(isObject(f), path);
      // A fork with a name or branch outside the usual letters is skipped, not an error.
      if (!isName(f.full_name) || !isBranch(f.default_branch) || !isStamp(f.pushed_at) || !isCount(f.stargazers_count)) continue;
      if (f.full_name === OURS || state.tracked[f.full_name] || queued.has(f.full_name)) continue;
      if (f.pushed_at > since) state.queue.push({ name: f.full_name, branch: f.default_branch, pushed_at: f.pushed_at, stars: f.stargazers_count });
    }
    if (list.length < LIMITS.perPage) {
      s.since = s.started;
      s.started = null;
      s.page = 1;
      s.sweeps = Math.min(s.sweeps + 1, 1000000);
      return;
    }
    s.page += 1;
  }
};

const total = async (gh, query) => {
  const path = `/search/issues?per_page=1&q=${encodeURIComponent(query)}`;
  const found = await gh.get(path, { search: true });
  need(isObject(found) && isCount(found.total_count) && found.incomplete_results === false, path);
  return found.total_count;
};

// One run. Returns the new document; throws Stop on a GitHub failure.
// `tally.calls` counts every GitHub call made, search included.
export const collect = async ({ fetch, token, previous, now, tally = { calls: 0 } }) => {
  const at = stamp(now);
  const state = valid(previous) ? structuredClone(previous.state) : freshState();
  const gh = client(fetch, token, token ? LIMITS.withToken : LIMITS.withoutToken, tally);
  state.turn = (state.turn + 1) % 1000000;

  // 1. Our repository: stars, forks, last push, and upstream's last push.
  const ours = await gh.get(`/repos/${OURS}`);
  need(isObject(ours) && ours.full_name === OURS && isCount(ours.stargazers_count) && isCount(ours.forks_count) &&
    isStamp(ours.pushed_at) && isBranch(ours.default_branch) && isObject(ours.parent) && ours.parent.full_name === UPSTREAM &&
    isStamp(ours.parent.pushed_at) && isBranch(ours.parent.default_branch), `/repos/${OURS}`);
  const mine = state.tracked[OURS] ??= { branch: ours.default_branch, pushed_at: ours.pushed_at, stars: 0,
    ahead: null, contributors: null, measured: null, base: null, checked: null };
  if (mine.branch !== ours.default_branch) mine.measured = null;
  Object.assign(mine, { branch: ours.default_branch, pushed_at: ours.pushed_at, stars: ours.stargazers_count });

  // 2. Upstream's own authors, read again only when upstream has moved, so
  // a fork is not credited with the people it inherited.
  const up = state.upstream;
  if (!up || up.pushed_at !== ours.parent.pushed_at || up.branch !== ours.parent.default_branch) {
    const them = await people(gh, UPSTREAM);
    need(them !== undefined, `/repos/${UPSTREAM}/contributors`);
    if (them !== null) {
      state.upstream = { pushed_at: ours.parent.pushed_at, branch: ours.parent.default_branch,
        logins: them.logins.slice(0, 1000), anon: them.anon };
    }
  }

  // 3. Our commits ahead and contributors, when we or upstream have moved.
  if (state.upstream && state.upstream.pushed_at === ours.parent.pushed_at) {
    let done = clean(state, mine, OURS);
    if (!done) {
      done = await measure(gh, state, OURS, mine);
      need(done !== "gone", `compare for ${OURS}`);
    }
    if (done === true) mine.checked = at;
  }

  // 4. Merged pull requests (GitHub counts search calls apart).
  const merged = await total(gh, `repo:${OURS} is:pr is:merged`);
  state.counts = { forks: ours.forks_count, merged_prs: merged, checked: at };

  // 5. The other forks: the tracked ones again, the queue, the sweep. Runs
  // take turns at which goes first, so a short budget starves neither.
  if (state.upstream && state.upstream.pushed_at === ours.parent.pushed_at) {
    const steps = [() => refreshTracked(gh, state, at), async () => {
      await drain(gh, state, at);
      await sweep(gh, state, at);
      await drain(gh, state, at);
    }];
    if (state.turn % 2 === 0) steps.reverse();
    for (const step of steps) await step();
  }

  // A later sweep can still have pages to read or forks to measure.
  const s = state.sweep;
  s.complete = s.sweeps > 0 && s.started === null && state.queue.length === 0;

  // The document.
  const measured = mine.ahead !== null && mine.checked !== null;
  const repo = measured ? { name: OURS, stars: mine.stars, forks: state.counts.forks, ahead: mine.ahead,
    contributors: mine.contributors, merged_prs: state.counts.merged_prs } : null;
  const ranked = Object.entries(state.tracked)
    .filter(([, e]) => e.ahead !== null && e.ahead > 0 && e.contributors !== null && e.checked !== null)
    .map(([name, e]) => ({ name, ahead: e.ahead, contributors: e.contributors, stars: e.stars, checked: e.checked }))
    .sort(before).slice(0, LIMITS.shown);
  const complete = state.sweep.complete && measured && ranked.some((r) => r.name === OURS);
  // The oldest check behind any number the page may show.
  const dates = measured ? [mine.checked, state.counts.checked, ...(complete ? ranked.map((r) => r.checked) : [])] : [];
  const doc = {
    version: VERSION,
    updated: at,
    as_of: dates.length ? dates.reduce((a, b) => (a < b ? a : b)) : null,
    repo,
    forks: { complete, rows: ranked.map(({ name, ahead, contributors, stars }) => ({ name, ahead, contributors, stars })) },
    state,
  };
  if (!valid(doc)) throw new Error("built a document that does not pass its own check");
  return doc;
};

// collect, with a GitHub failure turned into "keep the last file".
export const run = async (job) => {
  const tally = { calls: 0 };
  try {
    const doc = await collect({ ...job, tally });
    return { ok: true, doc, calls: tally.calls };
  } catch (e) {
    if (e instanceof Stop) return { ok: false, reason: e.message, calls: tally.calls };
    throw e;
  }
};
