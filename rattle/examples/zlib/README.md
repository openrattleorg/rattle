# A Verified zlib in Rattle

This example performs the [lean-zip experiment](https://leodemoura.github.io/static/etaps2026/#/1) in Rattle, implementing a compressor and decompressor for the `zlib` format (RFC 1950 and 1951) and proving them correct down to the x86 executable. The goal is not to release a better `zlib`, but to show that Rattle can enable verification of an implementation against a small specification, as well as that the implementation can be aggressively optimized to achieve high performance. We provide three implementations of the compressor and decompressor that all prove the same theorem: a translation of lean-zip's algorithm, a faster algorithm, and the faster algorithm with hand-written, inline AVX-512 assembly.

```sh
bazel build //examples/zlib:programs --define=variant=faster  # or lean-zip, or assembly
echo hello | bazel-bin/examples/zlib/compress/compress | bazel-bin/examples/zlib/decompress/decompress
```

## The Top-Level Theorem

We define the correctness of the encoder and decoder by implementing a compact and slow reference decoder, which is about 500 lines of ordinary Rattle code that follows the RFCs. Contracts refer to it through `twin`, a copy in AnTT that we discuss at the end. The decoder starts in [`format/src/zlib.rt`](format/src/zlib.rt).

```rattle
pub fn decode(stream: &[u8]) -> Option<Vec<u8>>
    ensures { result ≡ twin.decode stream.now }
{
    let &[cmf, flg, ..] = stream else { return None };
    require(is_header(cmf, flg))?;
    let mut rest = &stream[2..];
    let out = inflate(&mut rest)?;
    require(rest == adler32(&out).to_be_bytes().as_slice())?;
    Some(out)
}
```

The core of the format is the loop in [`format/src/deflate.rt`](format/src/deflate.rt), where each symbol is a byte, the end of a block, or a copy of earlier output.

```rattle
fn symbols(literals: &Code, distances: &Code, mut out: Vec<u8>, input: &mut Bits) -> Option<Vec<u8>>
    ensures { result leaving input.new ≡ twin.symbols literals.now distances.now out input.old }
{
    loop {
        let s = literals.symbol(input)?;
        if s < 256 {
            out.push(s as u8);
        } else if s == 256 {
            return Some(out);
        } else {
            let len = match_length(s, input)?;
            let distance = match_distance(distances.symbol(input)?, input)?;
            require(distance <= out.len())?;
            copy_back(len, distance, &mut out);
        }
    }
}
```

The correctness theorem is then the contracts of `compress` and `decompress` in [`zip/src/lib.rt`](zip/src/lib.rt). As in zlib, both write into a buffer provided by the caller. `compress` writes a stream that the reference decodes to the input. `decompress` writes what the reference returns whenever that fits in the buffer, and returns an error otherwise: `TooSmall` if the buffer filled up before the stream ended, or `Invalid` if the stream is malformed. The contract also allows `TooSmall` for any malformed stream. The crate is marked `#![total]`, so both functions are additionally proven to terminate and to never panic. The only way for them to fail is to run out of heap or stack memory.

```rattle
pub fn compress(data: &[u8], level: u8, out: &mut [u8]) -> usize
    requires { twin.stored_size (length data.now) ≤ length out.old }
    ensures decodes { twin.decode (take result out.new) ≡ Some data.now }
    ensures short { result ≤ twin.stored_size (length data.now) }
    ensures window { take 1 (take result out.new) ≡ [ 0x78 ] }

pub fn decompress(stream: &[u8], out: &mut [u8]) -> Result<usize, Error>
    ensures {
        elim result [
          | Ok n ↦ (n ≤ length out.new) × (twin.decode stream.now ≡ Some (take n out.new))
          | Err Error.Invalid ↦ twin.decode stream.now ≡ None
          | Err Error.TooSmall ↦ (all : List ℕ) → twin.decode stream.now ≡ Some all → length out.new < length all
        ]
    }
```

The round-trip theorem in [`round_trip/src/main.rt`](round_trip/src/main.rt) follows from these two contracts, and needs no hand-written proof.

```rattle
fn round_trip(data: &[u8], level: u8) -> Option<Vec<u8>>
    ensures { result ≡ Some data.now }
{
    let mut stream = Vec::zeroed(compress_bound(data.len()));
    let len = compress(data, level, &mut stream);
    let mut back = Vec::zeroed(data.len());
    let len = decompress(&stream[..len], &mut back).ok()?;
    back.truncate(len);
    Some(back)
}
```

## Three Implementations

Having defined the top-level theorem, we provide three implementations that all satisfy it, ordered below from the most direct to the most optimized. `compress` and `decompress` only handle the header and the checksum, so the implementations differ in `deflate` and `inflate`, whose contracts are defined once in [`common/specs/Claims.antt`](common/specs/Claims.antt).

```antt
-- `stream` is a deflate stream for `content`, whatever follows it.
abbrev pub Deflates : (content stream : List ℕ) → Type 0
Deflates content stream = (rest : List ℕ) → inflate (stream ++ rest) ≡ some (content, rest)

-- Stored blocks for n bytes take no more bytes than this.
abbrev pub deflate_bound : ℕ → ℕ
deflate_bound n = n + 5 * (n / 65535 + 1)

-- The first n bytes of `out` are such a stream, which is no longer than stored blocks.
abbrev pub Deflated : (content out : List ℕ) (n : ℕ) → Type 0
Deflated content out n = Deflates content (take n out) × (n ≤ deflate_bound (length content))

-- An answer for the deflate stream at the start of `input`: the counts of bytes written and read.
abbrev pub Inflates : (input out : List ℕ) → Result (ℕ × ℕ) Error → Type 0
Inflates input out (Ok n) =
    (inflate input ≡ some (take n.0 out, drop n.1 input)) × n.0 ≤ length out × n.1 ≤ length input
Inflates input out (Err Error.Invalid) = inflate input ≡ none
Inflates input out (Err Error.TooSmall) =
    (all : List ℕ × List ℕ) → inflate input ≡ some all → length out < length all.0
```

Each implementation declares these two functions with the same contracts.

**1. lean-zip's algorithm.** [`variants/lean_zip`](variants/lean_zip/src/lib.rt) calls our Rattle version of lean-zip's [encoder](../../third_party/lean-zip/lean_deflate/src/lib.rt) ([proof](../../third_party/lean-zip/lean_deflate/proofs/Lib.antt)) and [decoder](../../third_party/lean-zip/lean_inflate/src/lib.rt) ([proof](../../third_party/lean-zip/lean_inflate/proofs/Blocks.antt)).

```rattle
pub fn deflate(data: &[u8], level: u8, out: &mut [u8]) -> usize
    requires { deflate_bound (length data.now) ≤ length out.old }
    ensures { Deflated data.now out.new result }
{
    lean_deflate::deflate(data, level, out)
}

pub fn inflate(input: &[u8], out: &mut [u8]) -> Result<(usize, usize), Error>
    ensures { Inflates input.now out.new result }
{
    lean_inflate::inflate(input, out)
}
```

**2. A faster algorithm.** [`variants/faster`](variants/faster/src/lib.rt) calls the faster [encoder](deflate/src/lib.rt) ([proof](deflate/proofs/Lib.antt)) and [decoder](inflate/src/lib.rt) ([proof](inflate/proofs/Blocks.antt)) that use a different algorithm than lean-zip, tuned mainly on lean-zip's benchmark set (Silesia and Canterbury).

```rattle
pub fn deflate(data: &[u8], level: u8, out: &mut [u8]) -> usize
    requires { deflate_bound (length data.now) ≤ length out.old }
    ensures { Deflated data.now out.new result }
{
    deflate::deflate(data, level, Kernels::None, out)
}

pub fn inflate(input: &[u8], out: &mut [u8]) -> Result<(usize, usize), Error>
    ensures { Inflates input.now out.new result }
{
    inflate::inflate(input, out)
}
```

**3. Inline assembly.** [`variants/assembly`](variants/assembly/src/lib.rt) calls the same two, but uses inline assembly for certain components of the implementation, which yields a moderate speedup in some cases. Importantly, the inline x86 assembly is *still verified against the specification*!

```rattle
pub fn deflate(data: &[u8], level: u8, out: &mut [u8]) -> usize
    requires { deflate_bound (length data.now) ≤ length out.old }
    ensures { Deflated data.now out.new result }
{
    deflate::deflate(data, level, Kernels::Avx512, out)
}

pub fn inflate(input: &[u8], out: &mut [u8]) -> Result<(usize, usize), Error>
    ensures { Inflates input.now out.new result }
{
    inflate::inflate(input, out)
}
```

A caller only sees these contracts, so swapping implementations is a choice in [`BUILD.bazel`](BUILD.bazel), and no proof above them changes.

## The Algorithms

**Compression.** Most of a compressor is heuristics for finding repeated data, and these need no functional specification. The search can only emit output through [`Blocks`](blocks/src/lib.rt), whose contracts require each token to describe the next bytes of the input. A poor heuristic can then produce a larger stream, but never a wrong one.

```rattle
pub fn repeat(&mut self, distance: usize, len: usize)
    requires room { 0 < self.old.room }
    requires next { specs.IsMatch self.old.input self.old.at distance len }
    ensures kept { specs.Keeps self.old self.new }
    ensures moves { (self.new.at ≡ self.old.at + len) × (self.new.room + 1 ≡ self.old.room) }
```

lean-zip follows zlib at its middle levels: it [walks a chain](../../third_party/lean-zip/lean_matches/src/chains.rt) of earlier positions with the same hash, and [takes a match](../../third_party/lean-zip/lean_matches/src/lazy.rt) unless a better one starts just after it. From level 6 on, the faster algorithm instead works on 4 KiB of input at a time. It [links](deflate/src/links.rt) each position to an earlier candidate, and [`plan`](deflate/src/planned.rt) then walks backward, choosing at each position the step that makes the rest cheapest under [estimated prices](deflate/src/prices.rt). `plan` has no `ensures` clause at all. A final pass follows the plan and compares each match against the input, which is what the contract of `repeat` requires.

```rattle
'steps: while at < stop {
    let step = steps[at - from];
    let (len, distance) = ((step & 0x1ff) as usize, (step >> 16 & 0x7fff) as usize + 1);
    if len >= 3 && distance <= at {
        let len = checked(data, at, data.len() - at, distance, len);
        if len >= 3 {
            blocks.repeat(distance, len);
            at += len;
            continue;
        }
    }
    blocks.literal(data[at]);
    at += 1;
}
```

**Decompression.** The reference decoder reads one symbol at a time. The faster decoder builds [tables](inflate/src/tables.rt) in which one entry can hold two literals or an entire match, and [its inner loop](inflate/src/symbols.rt) applies either kind without branching on which it is. Here nothing can be checked after the fact, so the proof is a simulation: [every entry](inflate/specs/Entries.antt) is shown to advance the reference decoder by the same bits and to produce the same bytes.

## Inline Assembly

The `assembly` variant adds six kernels written as [`asm fn`s](../../logic/assembly/README.md). It also restructures the search at levels 1, 2, 6 and 7 to suit them. Each kernel has a contract, machine code and a Rattle body, and both the machine code and the body are proven equal to [a twin](deflate/specs/Passes.antt). Callers only see the contract, so the theorems above cover the executable with the assembly linked in. The shortest kernel (abridged) hashes eight positions of the input per iteration, and its proof is in [`HashPass.antt`](deflate/proofs/HashPass.antt).

```rattle
asm fn hash_pass(data: &[u8], from: usize, key: u64, hashes: &mut [u64; STRETCH])
    requires { from + types.STRETCH + 56 ≤ length data.now }
    ensures { hashes.new ≡ specs.hash_pass data.now from key }
    for "x86-64-v4+vbmi2+vnni+vpopcntdq" {
        machine_code [
            -- … setup …
          label turn,
            vpermb zmm0 zmm2 (indexed rdi rax 1 0),
            vpmullq zmm0 zmm0 zmm3,
            vpaddq zmm0 zmm0 zmm1,
            vmovdqu64 (indexed r8 rax 8 0) zmm0,
            vpaddq zmm1 zmm1 zmm4,
            add rax (imm 8),
            cmp rax (imm 1024),
            jb turn,
            vzeroupper,
            ret
        ]
    }
{
    let mut i = 0;
    'places: while i < STRETCH {
        hashes[i] = hash(data, from + i, key);
        i += 1;
    }
}
```

The kernels are in [`deflate/src/passes.rt`](deflate/src/passes.rt), [`deflate/src/wide_plan.rt`](deflate/src/wide_plan.rt), [`blocks/src/wide.rt`](blocks/src/wide.rt) and [`checksum/src/lib.rt`](../../third_party/adler2/checksum/src/lib.rt).

## Performance (preliminary)

Our evaluation follows lean-zip's: we run every compression level of each library, and plot compression speed against compressed size. We compare against lean-zip and six unverified libraries: zlib, zlib-ng, zlib-rs, miniz_oxide, libdeflate and Intel's ISA-L. As in lean-zip's benchmark, the graphs time raw deflate, since lean-zip's checksum is not tuned. We show lean-zip both as it ships and rebuilt with profile-guided optimization like the others (`lean-zip-pgo`). Unlike lean-zip's benchmark, no process sees the same file twice. The provided benchmarking scripts in [`benchmark`](benchmark/README.md) fetch the libraries and data and reproduce these results on an AMD EPYC 9R45 (Zen 5) processor. As stated above, these results are meant to demonstrate what is possible in Rattle, not to claim that this is the best zlib implementation. It was tuned on a single processor (AMD Zen 5), and lacks some features for a full zlib implementation (streaming and preset dictionaries).

Since we tuned our faster implementations on lean-zip's benchmark set, we report results on a held-out set of 42 public files that we did not tune on. 

![Compression on the held-out set](plots/compression.svg)

![Decompression on the held-out set](plots/decompression.svg)

## Connecting Rattle to AnTT

As in the [compiler example](../exprc/README.md), contracts cannot yet call Rattle functions directly, so each function of the reference decoder has a *twin* in AnTT, such as this one in [`format/specs/Zlib.antt`](format/specs/Zlib.antt).

```antt
abbrev pub stream : ByteParser (List ℕ)
stream = do
  cmf ← next
  flg ← next
  require (is_header cmf flg)
  out ← inflate
  expect (trailer out)
  pure out

unfoldable pub decode : List ℕ → Option (List ℕ)
decode = all_of stream
```

The twins do not need to be trusted. The contract of `decode` states that it returns `twin.decode`, so a twin that disagreed with the reference on any stream would fail to prove.

## From Functions to Executables

Finally, the command-line programs state their contracts over the system calls they make, and the Rattle compiler carries the contract of `main` down to the executable running on our x86 model. This is [`compress/src/main.rt`](compress/src/main.rt), where [`Compresses`](compress/specs/Lib.antt) is the contract of `compress` above. [`decompress/src/main.rt`](decompress/src/main.rt) is similar. It retries with a larger buffer until the data fits, and exits with status 2 on an invalid stream.

```rattle
fn main() -> u8
    always io { Own (OnCourse specs.Compresses) io.log }
    ensures io { Exits (λ input stream. (result ≡ 0) × specs.Compresses input stream) (all_calls io.log) result }
{
    let Some(input) = cli::read_input() else {
        return cli::CALL_FAILED
    };
    cli::write_output(&encode(&input, level()))
}
```

[`cli/specs/Filter.antt`](cli/specs/Filter.antt) defines both predicates. `OnCourse` holds at every point of an execution, even one that fails or aborts, and `Exits` holds when the program returns. We do not claim that the programs terminate, since a read or write may block forever.

## What is Trusted

To believe the theorem, a reader needs to read [`zip/src/lib.rt`](zip/src/lib.rt) and the reference decoder in [`format/src`](format/src/lib.rt). For the programs, they also need each `main`, [`compress/specs`](compress/specs/Lib.antt), [`Filter.antt`](cli/specs/Filter.antt) and the standard library's [`Io.antt`](../../library/std/specs/System/Io.antt). That the reference matches the format used in practice cannot be proven, so we [test it against zlib](tests/against_zlib.js) (this needs Bun and `libz.so.1`). It follows zlib where zlib differs from the RFCs, except that it refuses preset dictionaries and bytes after the stream.

## Origin

The specification of deflate, the decoder, the block writer, the checksum and many lemmas began from earlier crates of ours, and [`third_party`](../../third_party) keeps their notices. The search follows zlib, libdeflate and zstd in outline, and so does Adler-32's kernel. The checksum's was a port of the crate `adler2`. `third_party/lean-zip` follows the source of lean-zip (Apache 2.0), rewritten in Rattle. The other crates take only the outline of their theorems from it.
