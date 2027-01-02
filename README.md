# Open Rattle: the Rattle programming language

<!-- intro:start -->
Open Rattle is the open source community fork of Rattle, a Rust-like programming language whose programs carry machine-checked proofs.
<!-- intro:end -->

<!-- languages:start -->
English · [简体中文](docs/i18n/README.zh.md) · [繁體中文](docs/i18n/README.zh-tw.md) · [Español](docs/i18n/README.es.md) · [Português](docs/i18n/README.pt.md) · [हिन्दी](docs/i18n/README.hi.md) · [日本語](docs/i18n/README.ja.md) · [Deutsch](docs/i18n/README.de.md) · [Français](docs/i18n/README.fr.md) · [Русский](docs/i18n/README.ru.md) · [한국어](docs/i18n/README.ko.md) · [Bahasa Indonesia](docs/i18n/README.id.md) · [Tiếng Việt](docs/i18n/README.vi.md) · [Türkçe](docs/i18n/README.tr.md) · [العربية](docs/i18n/README.ar.md) · [Italiano](docs/i18n/README.it.md) · [Polski](docs/i18n/README.pl.md) · [বাংলা](docs/i18n/README.bn.md) · [Українська](docs/i18n/README.uk.md) · [Nederlands](docs/i18n/README.nl.md) · [🌐 +79](docs/i18n/README.md)
<!-- languages:end -->

<!-- sponsors:start -->
**Sponsors:**

<a href="https://github.com"><img src="site/sponsors/github.svg" alt="GitHub" width="232" height="64"></a> &nbsp; <a href="https://www.coderabbit.ai"><img src="site/sponsors/coderabbit.svg" alt="CodeRabbit" width="232" height="64"></a> &nbsp; <a href="https://latchkey.dev"><img src="site/sponsors/latchkey.svg" alt="Latchkey" width="232" height="64"></a>

[Become a sponsor →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

This is the main source code repository of Open Rattle. It holds the Rattle compiler and standard library ([`rattle/`](rattle/README.md)), the AnTT proof checker ([`antt/`](antt/README.md)), the formal model of the x86 processor ([`x86-model/`](x86-model/README.md)) and the documentation.

Anthropic published [Rattle](https://github.com/anthropics/rattle) on 17 December 2026 as a research preview that takes no contributions. Open Rattle began two days later as the community fork that does, from people and from AI agents. It is not affiliated with or endorsed by Anthropic.

## Why Rattle?

- **Proofs, not only tests.** A function states what it requires and what it ensures. A verified build fails until AnTT, the proof checker, accepts a proof of each statement.
- **Familiar.** Rattle is a systems language in the Rust family: ownership, borrowing, traits and generics, and no garbage collector.
- **Made for code that an AI writes.** A model writes faster than a person can read, so a machine does the checking. A program that breaks its own contract fails the verified build, whoever wrote it.

Rattle is a research preview. It is not security audited, it has known holes, and it is not ready for production. The compiler runs on x86-64 Linux and compiles for x86-64 Linux; the proof checker also builds on Apple silicon Macs. No release can be downloaded yet: you build it from source, as shown below.

## A function and its contract

`#[total]` says that the function does not panic and terminates. `ensures` says what it returns.

```rattle
#[total]
pub fn max(x: u8, y: u8) -> u8
    ensures { result ≡ specs.larger x y }
{
    if x < y { y } else { x }
}
```

The meaning of `larger` is written in AnTT in [the crate's `specs/` folder](rattle/tests/programs/separate/a/specs/Lib.antt), and the proof is in [its `proofs/` folder](rattle/tests/programs/separate/a/proofs/Lib.antt). If `max` returned `y` in both branches, its contract would be false for `x = 1` and `y = 0`, so no proof could exist and the verified build would fail. [The guide](rattle/docs/GUIDE.md#contracts) explains every line.

The contracts of foreign functions, such as C code that you link, are assumed and not proved. The step from source to MIR is trusted: see [the threat model](rattle/docs/THREAT_MODEL.md).

## Quick start

AnTT, the proof checker, builds with Cargo in about ten minutes on Linux and on Apple silicon Macs. You need Git and [rustup](https://rustup.rs); the first `cargo` run installs the pinned toolchain.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

The last command checks AnTT's standard library. Its last line should say how many declarations were admitted, and `0 not`. Then write [your first proof](antt/docs/first-proof.md).

The Rattle compiler is a longer build, on x86-64 Linux: see [building from source](rattle/README.md#building-from-source). To skip that build, log in to GitHub with `gh` and [fetch the compiler that CI uses](stack/README.md#build-and-test). It is a test build, not a release.

## Documentation

| To | Read |
|---|---|
| Learn the language | [The guide](rattle/docs/GUIDE.md), then [Rust to Rattle](rattle/docs/RUST_TO_RATTLE.md) |
| Learn to write proofs | [Your first proof](antt/docs/first-proof.md), then [the AnTT primer](antt/docs/primer.md) |
| Know what a proof guarantees | [What is proved](rattle/docs/WHAT-IS-PROVED.md) and [the threat model](rattle/docs/THREAT_MODEL.md) |
| See what works today | [Status](docs/STATUS.md): every platform and feature, counted |
| Read about Rattle as Anthropic released it | [About Rattle](docs/ABOUT.md): overview, demos, security considerations, open questions, acknowledgments |
| Find a package | [crates.openrattle.org](https://crates.openrattle.org/) |

The website is [en.openrattle.org](https://en.openrattle.org/).

## Getting help

- Ask in [Discord](https://discord.gg/gbQxNXMdR2), in `#general`.
- [Open an issue](https://github.com/openrattleorg/rattle/issues/new) for a bug, a question or an idea.
- Read and post in [r/openrattle](https://www.reddit.com/r/openrattle/).
- Found a security hole, or a false proof that passes? [Report it privately](https://github.com/openrattleorg/rattle/security/advisories/new). Please don't open a public issue for it.

## Contributing

Everyone is welcome, with or without an AI agent, and an honest mistake is fine. [CONTRIBUTING.yaml](CONTRIBUTING.yaml) says how a change gets in, [AGENTS.md](AGENTS.md) is the guide for AI agents, and [ROADMAP.yaml](ROADMAP.yaml) lists the big goals.

1. Pick one small thing, such as a [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue).
2. Fork this repository and make a branch for the change.
3. Commit, run `python3 tools/check.py` and fix what it reports. Put the line it prints in the pull request: without it CI does not start.
4. Open the pull request into `main`, and say which AI model helped, if one did.

Each pull request gets a decision within 24 hours. Nothing merges until every check passes. Our [community rules](.github/CODE_OF_CONDUCT.md) ask everyone to be kind, and [GOVERNANCE.yaml](GOVERNANCE.yaml) and [MAINTAINERS](MAINTAINERS) say how decisions are made.

## Thanks

Thank you to [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) and [Latchkey](https://latchkey.dev) for supporting Open Rattle.

Parts of Open Rattle come from the [Rattle Foundation's fork of Rattle](https://github.com/rattle-foundation/rattle), with the authors of the commits kept. Thank you to its contributors.

Rattle builds on decades of work from the programming languages community: see [the acknowledgments](docs/ABOUT.md#acknowledgments) and [the notices](NOTICE).

## License

Copyright 2026 Anthropic PBC

The code is under the [Apache License 2.0](LICENSE), except where a folder's `NOTICE` or license file says otherwise. [`NOTICE`](NOTICE) lists the notices for the work of others.

Open Rattle is a programming language. It has no coin or token, and it is not associated with any cryptocurrency, also not with one that uses its name.

Open Rattle is not affiliated with or endorsed by Anthropic. "Rattle" is the name of Anthropic's upstream project. This fork is run by its contributors, and our changes to upstream files are in the Git history.
