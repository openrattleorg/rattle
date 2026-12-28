// SPDX-License-Identifier: Apache-2.0

import { expect, spyOn, test } from "bun:test";
import fs from "fs";

test("only selecting assembly builds needs the local CPU flags", async () => {
  const read = fs.readFileSync;
  const flags = ["avx512vl", "avx512vbmi", "avx512_vbmi2", "avx512_vnni", "avx512_vpopcntdq"];
  let available = flags;
  let probes = 0;
  const spy = spyOn(fs, "readFileSync").mockImplementation((file, ...args) => {
    if (file !== "/proc/cpuinfo") return read(file, ...args);
    probes++;
    return Buffer.from(available.join(" "));
  });
  try {
    const { CODECS } = await import("./codecs.js");
    // report.js only needs the level ranges, even for assembly timings.
    for (const { first, last } of Object.values(CODECS)) expect(first).toBeLessThanOrEqual(last);
    expect(probes).toBe(0);

    expect(CODECS["rattle-assembly"].builds).toEqual([""]);
    for (const missing of flags) {
      available = flags.filter(flag => flag !== missing);
      expect(CODECS["rattle-assembly"].builds).toEqual([]);
    }
  } finally {
    spy.mockRestore();
  }
});
