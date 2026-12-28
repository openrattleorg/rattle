// SPDX-License-Identifier: Apache-2.0

import { expect, test } from "bun:test";
import fs from "fs";
import os from "os";
import path from "path";
import { STREAMS } from "./codecs.js";

test("saved assembly timings can be reported without probing the local CPU", () => {
  const cwd = fs.mkdtempSync(path.join(os.tmpdir(), "zlib-report-"));
  try {
    const results = path.join(cwd, "results");
    fs.mkdirSync(results);
    fs.writeFileSync(path.join(results, "machine.txt"), "Model name: Recorded CPU\n");
    const rows = ["repeat,core,process,format,action,codec,build,setting,file,size,coded,nanoseconds"];
    for (let level = 1; level <= 10; level++) {
      rows.push(`1,0,warm,zlib,compress,rattle-assembly,,${level},data/silesia/sample,1000,${500 - level},1000`);
    }
    for (const stream of STREAMS) {
      rows.push(`1,0,warm,zlib,decompress,rattle-assembly,,${stream},data/silesia/sample,1000,500,500`);
    }
    fs.writeFileSync(path.join(results, "timings.csv"), rows.join("\n"));

    const run = Bun.spawnSync([process.execPath, path.join(import.meta.dir, "report.js")], { cwd });
    expect(run.exitCode).toBe(0);
    const read = name => fs.readFileSync(path.join(results, name), "utf8");
    expect(read("report.md")).toContain("Results on Recorded CPU");
    for (const action of ["compress", "decompress"]) {
      const plot = read(`${action}-warm-zlib-silesia.svg`);
      expect(plot).toContain("Recorded CPU");
      expect(plot).toContain("rattle-assembly");
    }
  } finally {
    fs.rmSync(cwd, { recursive: true, force: true });
  }
});
