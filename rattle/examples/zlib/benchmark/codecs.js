// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

// The codecs, and how to run one.
import { ok } from "assert";
import fs from "fs";

// Each codec's builds in programs, and all the levels at which it compresses.
export const CODECS = {
  "rattle-assembly": {
    // Reporting saved timings only needs the levels, not the local CPU.
    get builds() {
      const processor = fs.readFileSync("/proc/cpuinfo");
      const features = ["vl", "vbmi", "_vbmi2", "_vnni", "_vpopcntdq"];
      return features.every(feature => processor.includes("avx512" + feature)) ? [""] : [];
    },
    first: 1,
    last: 10,
  },
  "rattle-faster": { builds: [""], first: 1, last: 10 },
  "rattle-lean-zip": { builds: [""], first: 1, last: 10 },
  "lean-zip-pgo": { builds: ["-gcc", "-clang"], first: 1, last: 10 },
  "lean-zip": { builds: [""], first: 1, last: 10 },
  "libdeflate": { builds: ["-gcc", "-clang"], first: 1, last: 12 },
  "isa-l": { builds: ["-gcc", "-clang"], first: 0, last: 3 },
  "zlib-ng": { builds: ["-gcc", "-clang", "-gcc-no-lto"], first: 1, last: 9 },
  // Timed once and kept for the saved results: nothing builds them here any more.
  "zlib-rs": { builds: [], first: 1, last: 9 },
  "miniz_oxide": { builds: [], first: 1, last: 10 },
  "zlib": { builds: ["-gcc", "-clang"], first: 1, last: 9 },
};

// The kind of process, and the format.
export const EXPERIMENTS = [
  ["warm", "zlib"],
  ["warm", "raw"],
  ["fresh", "zlib"],
];

// Every decoder is timed on the output of these encoders and levels.
export const STREAMS = [
  "isa-l:1",
  "lean-zip:6",
  "libdeflate:1",
  "libdeflate:6",
  "libdeflate:12",
  "rattle-faster:6",
  "zlib:6",
  "zlib:9",
  "zlib-ng:1",
  "zlib-ng:6",
];

export const size = file => fs.statSync(file).size;
export const streamOf = (file, stream, format) => `streams/${stream}/${format}/${file}`;
export const shuffled = (list, seed) => list.toSorted((a, b) => Number(Bun.hash(seed + a) - Bun.hash(seed + b)));

// Runs a driver once, and gives the file, the nanoseconds and the output of each call.
export function run(program, task, level, files, inputOf) {
  const command = ["programs/" + program, task, level];
  for (const file of files) command.push(size(file), inputOf(file));

  // Lean's allocator is told to keep freed memory.
  const env = { MIMALLOC_PURGE_DELAY: "-1" };
  const scratch = "streams/output." + process.pid;
  const done = Bun.spawnSync(command.map(String), { env, stdout: Bun.file(scratch) });
  const outputs = fs.readFileSync(scratch);
  fs.rmSync(scratch);
  ok(done.success, `${program} ${task} ${level} failed: ${done.stderr}`);

  const calls = [];
  let start = 0;
  for (const line of String(done.stderr).trimEnd().split("\n")) {
    const [time, length] = line.split(" ").map(Number);
    calls.push({ file: files[calls.length], time, output: outputs.subarray(start, start + length) });
    start += length;
  }
  ok(calls.length == files.length && start == outputs.length);
  return calls;
}
