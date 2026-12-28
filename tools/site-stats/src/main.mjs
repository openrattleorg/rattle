// Copyright 2026 Open Rattle contributors. Apache-2.0.
// One run of the stats job: `node main.mjs FILE`. Reads the last FILE, if
// any, asks GitHub, and writes FILE again only when the run succeeded, so a
// failed run leaves the last good file in place. Beside FILE it writes
// README.md, the same numbers as a text table for people to read, and
// forks.svg and forks-dark.svg, the fork table that rattle's README shows. The
// GitHub token, if set, comes from GITHUB_TOKEN and is never printed.
import { existsSync } from "node:fs";
import { readFile, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { readme } from "./readme.js";
import { run } from "./stats.js";
import { table } from "./table.js";

const file = process.argv[2];
if (!file) {
  console.error("usage: node main.mjs FILE");
  process.exit(2);
}
let previous = null;
try {
  previous = JSON.parse(await readFile(file, "utf8"));
} catch {
  previous = null; // no file yet, or an unreadable one: the next good run replaces it
}
const got = await run({
  fetch: (url, init) => fetch(url, init),
  token: process.env.GITHUB_TOKEN || "",
  previous,
  now: new Date(),
});
if (!got.ok) {
  console.log(`stats: kept the last file (${got.reason}); ${got.calls} GitHub calls`);
  process.exit(0);
}
await writeFile(file, JSON.stringify(got.doc, null, 1) + "\n");
const { numbers } = JSON.parse(await readFile(new URL("../numbers.json", import.meta.url), "utf8"));
// The drawing links to the same table as text. Keep both dated copies
// during a later sweep, while stats.json still gets the latest counts.
const keepTable = !got.doc.forks.complete && existsSync(join(dirname(file), "forks.svg"));
const page = keepTable ? null : readme(got.doc, numbers);
if (page) await writeFile(join(dirname(file), "README.md"), page);
for (const [theme, name] of [["light", "forks.svg"], ["dark", "forks-dark.svg"]]) {
  const drawn = table(got.doc, theme);
  if (drawn) await writeFile(join(dirname(file), name), drawn);
}
console.log(`stats: wrote ${file}; ${got.calls} GitHub calls`);
