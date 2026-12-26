// Copyright 2026 Open Rattle contributors. Apache-2.0.
// Draws the ranked fork table as an SVG, for the front page of rattle's own
// README. A README cannot read a file, so a picture is the only table there
// that keeps its counts current without a commit to rattle every few minutes.
// It shrinks with the page, so it never scrolls sideways. README.md of
// openrattleorg/stats is the same table as text, and the picture links to it.
// A document in, an SVG out: nothing here asks the network, and the SVG holds
// no link, no script and nothing that loads.
import { day } from "./readme.js";

const OURS = "openrattleorg/rattle";
const WIDTH = 560;
const ROW = 36;
// Where each column ends, in order. The fork's name starts its cell; numbers end theirs.
const COLUMNS = [["#", 44], ["Fork", 300], ["Commits", 392], ["People", 476], ["Stars", WIDTH - 1]];
export const THEMES = {
  light: { page: "#ffffff", head: "#f6f8fa", ours: "#fff1e5", line: "#d0d7de", text: "#1f2328", soft: "#59636e" },
  dark: { page: "#0d1117", head: "#151b23", ours: "#3d1f0a", line: "#3d444d", text: "#f0f6fc", soft: "#9198a1" },
};

const esc = (text) => String(text).replace(/[^A-Za-z0-9 .,:\/_-]/gu, (c) => `&#${c.codePointAt(0)};`);
const clip = (text, most) => (text.length > most ? `${text.slice(0, most - 1)}…` : text);

// Keep the previous drawing while a sweep or its measurements are unfinished.
export const table = (doc, theme) => {
  const rows = doc && doc.as_of && doc.forks && doc.forks.complete === true ? doc.forks.rows : [];
  if (!rows.length) return null;
  const c = THEMES[theme];
  const bottom = 1 + ROW * (rows.length + 1);
  const height = bottom + 34;
  const line = (n, cells, bold) => cells.map((cell, i) => {
    const end = i !== 1;
    const x = end ? COLUMNS[i][1] - 12 : COLUMNS[0][1] + 12;
    return `<text x="${x}" y="${1 + ROW * n + 24}"${end ? ' text-anchor="end"' : ""}${bold ? ' font-weight="600"' : ""}>${esc(cell)}</text>`;
  }).join("");
  const out = [
    `<svg xmlns="http://www.w3.org/2000/svg" width="${WIDTH}" height="${height}" viewBox="0 0 ${WIDTH} ${height}" role="img" font-family="-apple-system,BlinkMacSystemFont,'Segoe UI','Noto Sans',Helvetica,Arial,sans-serif" font-size="16" fill="${c.text}">`,
    `<title>Every fork of Rattle, ranked by its own commits</title>`,
    `<rect width="${WIDTH}" height="${height}" fill="${c.page}"/>`,
    `<rect x="1" y="1" width="${WIDTH - 2}" height="${ROW}" fill="${c.head}"/>`,
  ];
  rows.forEach((r, i) => {
    if (r.name === OURS) out.push(`<rect x="1" y="${1 + ROW * (i + 1)}" width="${WIDTH - 2}" height="${ROW}" fill="${c.ours}"/>`);
  });
  const down = [1, ...COLUMNS.map(([, x]) => x)].map((x) => `M${x} 1V${bottom}`).join("");
  const across = Array.from({ length: rows.length + 2 }, (_, i) => `M1 ${1 + ROW * i}H${WIDTH - 1}`).join("");
  out.push(`<path d="${down}${across}" stroke="${c.line}" fill="none"/>`);
  out.push(line(0, COLUMNS.map(([name]) => name), true));
  rows.forEach((r, i) => out.push(line(i + 1, [i + 1, clip(String(r.name), 27), Number(r.ahead), Number(r.contributors), Number(r.stars)], r.name === OURS)));
  out.push(`<text x="1" y="${bottom + 23}" font-size="13" fill="${c.soft}">${esc(`Counted ${day(doc.as_of)}. Redrawn by itself every few minutes.`)}</text>`, "</svg>", "");
  return out.join("\n");
};
