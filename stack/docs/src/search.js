// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0
//
// The search box of the pages that stack/docs writes. docsIndex is in
// search-index.js: [kind, path, address, summary] for each module and item.
"use strict";

const DOCS_MOST = 50;

// The entries whose path has every word of the query, the best first: the
// name is the last word, starts with it, has it, or only the path does.
// Shorter paths come first among equals.
function docsFind(index, query) {
  const words = query.toLowerCase().split(/[\s:]+/).filter(Boolean);
  if (words.length === 0) return [];
  const last = words[words.length - 1];
  const found = [];
  for (const entry of index) {
    const path = entry[1].toLowerCase();
    if (!words.every((word) => path.includes(word))) continue;
    const name = path.slice(path.lastIndexOf("::") + 1).replace(/^:/, "");
    const rank = name === last ? 0 : name.startsWith(last) ? 1 : name.includes(last) ? 2 : 3;
    found.push([rank, entry]);
  }
  found.sort((a, b) => a[0] - b[0] || a[1][1].length - b[1][1].length || (a[1][1] < b[1][1] ? -1 : 1));
  return found.map((it) => it[1]);
}

if (typeof document !== "undefined") {
  const nav = document.querySelector("nav");
  const box = document.createElement("input");
  box.type = "search";
  box.placeholder = "Search (press /)";
  box.setAttribute("aria-label", "Search this crate");
  const status = document.createElement("p");
  status.setAttribute("role", "status");
  const list = document.createElement("ul");
  list.id = "results";
  nav.append(box);
  nav.after(status, list);

  const show = () => {
    const found = docsFind(docsIndex, box.value);
    list.replaceChildren();
    // Text only: a doc comment never becomes markup here.
    for (const [kind, path, address, summary] of found.slice(0, DOCS_MOST)) {
      const row = document.createElement("li");
      const link = document.createElement("a");
      link.href = address;
      link.textContent = path;
      row.append(`${kind} `, link, summary && ` ${summary}`);
      list.append(row);
    }
    const most = found.length > DOCS_MOST ? `, the first ${DOCS_MOST} shown` : "";
    status.textContent = box.value.trim() === "" ? "" : `${found.length} found${most}`;
  };
  const clear = () => {
    box.value = "";
    show();
  };
  box.addEventListener("input", show);
  // A result on this same page only moves to it, so the list has to close.
  list.addEventListener("click", (event) => {
    if (event.target.closest("a") && !event.ctrlKey && !event.metaKey && !event.shiftKey) clear();
  });
  document.addEventListener("keydown", (event) => {
    if (event.key === "Escape" && document.activeElement === box) {
      clear();
    } else if (event.key === "/" && document.activeElement !== box && !event.ctrlKey && !event.metaKey && !event.altKey) {
      event.preventDefault();
      box.focus();
    }
  });
  show();
}
