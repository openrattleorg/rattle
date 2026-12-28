// Copyright 2026 Open Rattle contributors. Apache-2.0.
// Writes README.md of openrattleorg/stats from a stats.json document: our
// numbers, and the ranked fork table once every fork has been looked at.
// It is text, never a picture: a reader can select it, search it and hear
// it, and a program can read it. Rattle's own README shows the fork table as
// the picture table.js draws, which links here, so no count is typed into
// that README and none there goes stale.
// Which numbers it shows, their words and their format come from
// numbers.json. Plain text in, text out: nothing here asks the network.

const OURS = "openrattleorg/rattle";
const MONTHS = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October",
  "November", "December"];
// A GitHub "owner/repo". Only such a name becomes a link.
const NAME = /^[A-Za-z0-9](?:[A-Za-z0-9-]{0,38})\/[A-Za-z0-9._-]{1,100}$/;

// The same two formats, under the same names, as site/live-stats.js and fork_table.py.
export const FORMATS = {
  plain: (n) => String(n),
  grouped: (n) => String(n).replace(/\B(?=(\d{3})+$)/g, ","),
};

// Any text as Markdown that shows exactly that text: every character that
// could mean something to Markdown or HTML is written as a character
// reference, which a renderer shows and never reads as markup.
const esc = (text) => String(text).replace(/[^A-Za-z0-9 .,\/-]/gu, (c) => `&#${c.codePointAt(0)};`);
const clip = (text, most) => (text.length > most ? `${text.slice(0, most - 1)}…` : text);

// "21 December 2026, 20:04 UTC" from "2026-12-21T20:04:18Z".
export const day = (stamp) => {
  const [, y, m, d, hh, mm] = /^(\d{4})-(\d\d)-(\d\d)T(\d\d):(\d\d)/.exec(stamp);
  return `${Number(d)} ${MONTHS[Number(m) - 1]} ${y}, ${hh}:${mm} UTC`;
};

// "35 people", kept on one line. Three number columns beside a fork's name
// are wider than GitHub's phone page (324px), and a table that scrolls
// sideways there is what the pictures were once drawn to avoid; one cell of
// counts with their words wraps instead, and reads aloud as a sentence.
const count = (n, one, many) => `${Number(n)}&nbsp;${Number(n) === 1 ? one : many}`;

const fork = (name) => {
  if (!NAME.test(name)) return esc(clip(String(name), 60));
  const link = `[${name}](https://github.com/${name})`;
  return name === OURS ? `**${link}**` : link;
};

// The page as Markdown, or null while the document has no numbers yet.
export const readme = (doc, numbers) => {
  if (!doc || !doc.repo || !doc.as_of) return null;
  const shown = numbers.filter((n) => n.shown.includes("readme") && Number.isSafeInteger(doc.repo[n.key]));
  if (!shown.length) return null;
  const rows = doc.forks && doc.forks.complete === true ? doc.forks.rows : [];
  const out = [
    "# Open Rattle in numbers",
    "",
    `Counted ${day(doc.as_of)}. A job counts again about every six minutes and rewrites this page; nothing here is typed by hand.`,
    "",
    "| Open Rattle | Count |",
    "|---|--:|",
    ...shown.map((n) => `| ${esc(n.label)} | ${FORMATS[n.format](doc.repo[n.key])} |`),
    "",
  ];
  if (rows.length) {
    out.push(
      "## Every fork of Rattle, ranked by its own commits",
      "",
      "| Fork | Its own work |",
      "|---|---|",
      ...rows.map((r, i) => `| ${i + 1}. ${fork(r.name)} | ${[count(r.ahead, "commit", "commits"), count(r.contributors, "person", "people"), count(r.stars, "star", "stars")].join(" · ")} |`),
      "",
      "Commits: for Open Rattle, the commits upstream does not have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out.",
      "",
    );
  }
  out.push(
    "## About this repository",
    "",
    "It holds the numbers [openrattle.org](https://openrattle.org/#forks) shows: [`stats.json`](stats.json) for programs, and this page for people. A GitHub Action rewrites both from the public GitHub API, so an edit made here by hand is overwritten. The code and its tests are reviewed in [openrattleorg/rattle](https://github.com/openrattleorg/rattle/tree/main/tools/site-stats). Apache-2.0.",
    "",
  );
  return out.join("\n");
};
