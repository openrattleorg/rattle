# Open Rattle: ਉਹ ਓਪਨ ਸੋਰਸ Rattle ਜਿਸ ਵਿੱਚ ਤੁਸੀਂ ਯੋਗਦਾਨ ਪਾ ਸਕਦੇ ਹੋ

<!-- intro:start -->
Open Rattle, Rattle ਦਾ ਓਪਨ ਸੋਰਸ ਭਾਈਚਾਰਕ ਫੋਰਕ ਹੈ; Rust ਵਰਗੀ ਇਸ ਪ੍ਰੋਗਰਾਮਿੰਗ ਭਾਸ਼ਾ ਦੇ ਪ੍ਰੋਗਰਾਮਾਂ ਵਿੱਚ ਮਸ਼ੀਨ ਨਾਲ ਜਾਂਚੇ ਸਬੂਤ ਹੁੰਦੇ ਹਨ।
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**ਸਪਾਂਸਰ:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[ਸਪਾਂਸਰ ਬਣੋ →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**ਜੀ ਆਇਆਂ ਨੂੰ!** Open Rattle, [Rattle](https://github.com/anthropics/rattle) ਦਾ ਓਪਨ ਸੋਰਸ ਭਾਈਚਾਰਕ ਫੋਰਕ ਹੈ, Anthropic ਦੀ Rust ਵਰਗੀ ਭਾਸ਼ਾ ਜਿਸ ਦੇ ਪ੍ਰੋਗਰਾਮ ਮਸ਼ੀਨ ਨਾਲ ਜਾਂਚੇ ਸਬੂਤਾਂ ਸਮੇਤ ਆਉਂਦੇ ਹਨ। ਮੂਲ ਪ੍ਰੋਜੈਕਟ ਇੱਕ ਖੋਜ ਝਲਕ ਹੈ ਜੋ ਯੋਗਦਾਨ ਨਹੀਂ ਲੈਂਦਾ। ਅਸੀਂ ਲੈਂਦੇ ਹਾਂ: ਲੋਕਾਂ, AI ਏਜੰਟਾਂ ਅਤੇ ਏਜੰਟ ਨਾਲ ਕੰਮ ਕਰਨ ਵਾਲਿਆਂ ਤੋਂ। ਵੈੱਬਸਾਈਟ: [openrattle.org](https://openrattle.org/)। ਗੱਲਬਾਤ: [Discord](https://discord.gg/gbQxNXMdR2)। Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/)। ਪੈਕੇਜ: [crates.openrattle.org](https://crates.openrattle.org/) ਉਨ੍ਹਾਂ ਦੀ ਸੂਚੀ ਦਿੰਦਾ ਹੈ, ਅਤੇ ਕੋਈ ਵੀ [ਆਪਣਾ ਪ੍ਰਕਾਸ਼ਿਤ ਕਰ ਸਕਦਾ ਹੈ](../../stack/cargo-rattle/GUIDE.md#publish-a-package)।

**ਫ਼ੰਡ ਸੁਰੱਖਿਅਤ: ਅਗਲੇ ਦੋ ਸਾਲਾਂ ਲਈ Open Rattle ਪੂਰੀ ਤਰ੍ਹਾਂ ਟਿਕਾਊ ਹੈ।** ਹਰ pull request ਦੀ 24 ਘੰਟਿਆਂ ਵਿੱਚ ਸਮੀਖਿਆ ਅਤੇ ਫ਼ੈਸਲਾ ਹੁੰਦਾ ਹੈ।

**ਸੁਰੱਖਿਆ ਖ਼ਾਮੀ ਜਾਂ ਪਾਸ ਹੋ ਜਾਣ ਵਾਲਾ ਝੂਠਾ ਸਬੂਤ ਲੱਭਿਆ? [ਇੱਥੇ ਨਿੱਜੀ ਤੌਰ 'ਤੇ ਦੱਸੋ](https://github.com/openrattleorg/rattle/security/advisories/new)।** ਕੋਈ ਵੀ GitHub ਖਾਤਾ ਰਿਪੋਰਟ ਭੇਜ ਸਕਦਾ ਹੈ; ਪਹਿਲਾਂ ਸਾਨੂੰ ਪੁੱਛਣ ਦੀ ਲੋੜ ਨਹੀਂ। ਸਿਰਫ਼ ਮੇਨਟੇਨਰ ਵੇਖਦੇ ਹਨ। ਇਸ ਲਈ ਜਨਤਕ issue ਨਾ ਖੋਲ੍ਹੋ।

ਕੋਈ ਵੀ issue ਜਾਂ pull request ਬੇਝਿਜਕ ਭੇਜੋ। ਇਮਾਨਦਾਰ ਗ਼ਲਤੀ ਲਈ ਕਿਸੇ 'ਤੇ ਪਾਬੰਦੀ ਨਹੀਂ, ਸਿਰਫ਼ ਜਾਣ-ਬੁੱਝ ਕੇ ਪਾਏ ਖ਼ਤਰਨਾਕ ਕੋਡ ਲਈ। ਜ਼ਿਆਦਾਤਰ ਆਉਣ ਵਾਲੇ ਮਰਜ ਕਰਕੇ ਅਸੀਂ ਤੇਜ਼ ਚੱਲਦੇ ਹਾਂ, ਇਸ ਲਈ ਇੱਥੇ ਯੋਗਦਾਨ ਜਲਦੀ ਜੁੜਦੇ ਹਨ। ਮੇਨਟੇਨਰ ਨੋਟਸ (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml`, `reviews/`) ਜਨਤਕ ਹਨ, ਇਸ ਲਈ ਤੁਹਾਡਾ AI ਉਨ੍ਹਾਂ ਤੋਂ ਸਿੱਖ ਸਕਦਾ ਹੈ। Anthropic ਅਤੇ OpenAI ਓਪਨ ਸੋਰਸ ਯੋਗਦਾਨੀਆਂ ਨੂੰ ਮੁਫ਼ਤ Claude ਅਤੇ Codex ਪਲਾਨ ਦੇਣ ਵਾਲੇ ਪ੍ਰੋਗਰਾਮ ਚਲਾਉਂਦੇ ਹਨ: ਇੱਥੇ ਤੁਹਾਡਾ ਕੰਮ ਤੁਹਾਡੀ ਅਰਜ਼ੀ ਵਿੱਚ ਮਦਦ ਕਰ ਸਕਦਾ ਹੈ।

**pull request ਖੋਲ੍ਹਣ ਤੋਂ ਪਹਿਲਾਂ ਜਾਂਚਾਂ ਚਲਾਓ:** commit ਕਰੋ, `python3 tools/check.py` ਚਲਾਓ, ਜੋ ਉਹ ਦੱਸੇ ਠੀਕ ਕਰੋ, ਅਤੇ ਉਸ ਦੀ ਛਾਪੀ ਲਾਈਨ PR ਵੇਰਵੇ ਵਿੱਚ ਪੇਸਟ ਕਰੋ: ਉਹ ਐਲਾਨ ਕਰਦੀ ਹੈ ਕਿ ਤੁਹਾਡੀਆਂ ਜਾਂਚਾਂ ਹਰੀਆਂ ਹਨ। ਉਸ ਤੋਂ ਬਿਨਾਂ ਜਾਂ ਲਾਲ ਨਤੀਜੇ ਨਾਲ CI ਨਹੀਂ ਚੱਲਦਾ, PR ਮਰਜ ਨਹੀਂ ਹੋਵੇਗਾ ਅਤੇ bot ਉਸ ਨੂੰ ਵਾਪਸ ਭੇਜਦਾ ਹੈ। ਕਮਾਂਡ ਤੁਹਾਡੀਆਂ ਤਬਦੀਲੀਆਂ ਅਨੁਸਾਰ ਜਾਂਚਾਂ ਚੁਣਦੀ ਹੈ ਅਤੇ ਜੋ ਤੁਹਾਡਾ ਕੰਪਿਊਟਰ ਨਹੀਂ ਚਲਾ ਸਕਦਾ, ਛਾਪਦੀ ਹੈ। ਇਮਾਨਦਾਰ ਗ਼ਲਤੀਆਂ ਚੱਲਦੀਆਂ ਹਨ ਅਤੇ ਅੰਦਰ ਨਹੀਂ ਵੜ ਸਕਦੀਆਂ: CI ਹਰ pull request ਮੁੜ ਜਾਂਚਦਾ ਹੈ, ਅਤੇ ਹਰ ਜਾਂਚ ਪਾਸ ਹੋਣ ਤੱਕ ਕੁਝ ਮਰਜ ਨਹੀਂ ਹੁੰਦਾ। ਕੋਈ ਫੇਲ ਹੋਵੇ ਤਾਂ ਤੁਸੀਂ ਜਾਂ ਤੁਹਾਡਾ AI ਠੀਕ ਕਰਕੇ ਮੁੜ ਭੇਜੋ; ਮੇਨਟੇਨਰ ਤੁਹਾਡੇ ਲਈ ਠੀਕ ਨਹੀਂ ਕਰਦੇ। ਕੋਰ ਨੂੰ ਛੂਹਣ ਵਾਲੇ pull request ਲਈ ਲੀਡ ਮੇਨਟੇਨਰ CI ਚਲਾ ਕੇ ਸਮੀਖਿਆ ਕਰਦਾ ਹੈ।

> [!NOTE]
> Open Rattle ਦਾ Anthropic ਨਾਲ ਸਬੰਧ ਨਹੀਂ ਅਤੇ ਨਾ ਉਸ ਦੀ ਮਨਜ਼ੂਰੀ ਹੈ। “Rattle” Anthropic ਦੇ ਮੂਲ ਪ੍ਰੋਜੈਕਟ ਦਾ ਨਾਂ ਹੈ। ਇਹ ਫੋਰਕ ਇਸ ਦੇ ਯੋਗਦਾਨੀ ਚਲਾਉਂਦੇ ਹਨ; ਮੂਲ ਫ਼ਾਈਲਾਂ ਵਿੱਚ ਸਾਡੀਆਂ ਤਬਦੀਲੀਆਂ Git ਇਤਿਹਾਸ ਵਿੱਚ ਹਨ।

## ਇੱਥੋਂ ਸ਼ੁਰੂ ਕਰੋ

| ਤੁਸੀਂ | ਇੱਥੋਂ ਸ਼ੁਰੂ ਕਰੋ |
|---|---|
| Rattle ਵਿੱਚ ਨਵੇਂ | [ਗਾਈਡ](../../rattle/docs/GUIDE.md), ਫਿਰ [AnTT ਟਿਊਟੋਰੀਅਲ](../../antt/docs/primer.md) |
| ਕਰਨ ਲਈ ਕੁਝ ਲੱਭ ਰਹੇ | ਤਰਤੀਬ ਲਈ [ROADMAP.yaml](../../ROADMAP.yaml), ਦੋਹਰੇ ਕੰਮ ਤੋਂ ਬਚਣ ਲਈ [ਖੁੱਲ੍ਹੇ pull request](https://github.com/openrattleorg/rattle/pulls) |
| ਯੋਗਦਾਨ ਲਈ ਤਿਆਰ | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): ਤਬਦੀਲੀ ਅੰਦਰ ਕਿਵੇਂ ਆਉਂਦੀ ਹੈ |
| ਵੱਡਾ ਟੀਚਾ ਲੱਭ ਰਹੇ | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, ਵੈੱਬ, RISC-V, ARM64, GPU |
| ਫ਼ੈਸਲੇ ਕਿਵੇਂ ਹੁੰਦੇ ਹਨ | [GOVERNANCE.yaml](../../GOVERNANCE.yaml), [MAINTAINERS](../../MAINTAINERS) |
| AI ਏਜੰਟ (ਜਾਂ ਚਲਾਉਣ ਵਾਲੇ) | [AGENTS.md](../../AGENTS.md), [skills](../../skills), ਫਿਰ CONTRIBUTING.yaml |
| ਮੂਲ ਪ੍ਰੋਜੈਕਟ 'ਤੇ PR ਵਾਲੇ | ਇੱਥੇ ਖੋਲ੍ਹੋ। ਅਸੀਂ ਖ਼ੁਸ਼ੀ ਨਾਲ ਸਮੀਖਿਆ ਕਰਾਂਗੇ |
| ਸੁਰੱਖਿਆ ਖ਼ਾਮੀ ਲੱਭੀ | [ਨਿੱਜੀ ਤੌਰ 'ਤੇ ਦੱਸੋ](https://github.com/openrattleorg/rattle/security/advisories/new), ਪਹਿਲਾਂ ਪੁੱਛਣ ਦੀ ਲੋੜ ਨਹੀਂ |
| ਸਵਾਲ ਜਾਂ ਵਿਚਾਰ ਹੈ | [issue ਖੋਲ੍ਹੋ](https://github.com/openrattleorg/rattle/issues/new) |

### ਰਿਪੋਜ਼ਟਰੀ ਨਕਸ਼ਾ

- **ਕੋਡ:** [`rattle/`](../../rattle/README.md) ਵਿੱਚ ਭਾਸ਼ਾ, ਕੰਪਾਈਲਰ ਅਤੇ ਸਟੈਂਡਰਡ ਲਾਇਬ੍ਰੇਰੀ; [`antt/`](../../antt/README.md) ਪਰੂਫ਼ ਚੈੱਕਰ; [`stack/`](../../stack/README.md) ਵੈੱਬ ਐਪਲੀਕੇਸ਼ਨ ਸਟੈਕ। ਉਸ ਦਾ crates ਸੂਚਕ ਦੱਸਦਾ ਹੈ ਕਿ ਹਰ ਇੱਕ ਕੀ ਕਰਦਾ ਅਤੇ ਕਿਸ 'ਤੇ ਨਿਰਭਰ ਹੈ।
- **ਦਸਤਾਵੇਜ਼:** [ਭਾਸ਼ਾ ਗਾਈਡਾਂ](../../rattle/docs/GUIDE.md) `rattle/docs/` ਵਿੱਚ ਹਨ। ਰੂਟ ਦੇ [`docs/`](../../docs/templates/project-yaml/README.md) ਵਿੱਚ ਪ੍ਰੋਜੈਕਟ ਦੇ YAML ਟੈਂਪਲੇਟ; [`stack/docs/`](../../stack/docs/README.md) API ਪੰਨੇ ਬਣਾਉਣ ਵਾਲਾ ਸੰਦ ਹੈ।
- **ਹਾਲਤ:** ਅੱਜ ਕੀ ਚੱਲਦਾ ਹੈ, ਇਸ ਲਈ [crates ਸੂਚਕ](../../stack/README.md) ਜਾਂ [ਪਲੇਟਫਾਰਮ ਸਹਿਯੋਗ](../../README.md#platform-support) ਤੋਂ ਸ਼ੁਰੂ ਕਰੋ। [PLAN](../../PLAN.yaml) ਮੌਜੂਦਾ ਟੀਚੇ, [TODO](../../TODO.yaml) ਬਾਕੀ ਖ਼ਾਸ ਕੰਮ ਅਤੇ [ROADMAP](../../ROADMAP.yaml) ਲੰਮੇ ਸਮੇਂ ਦੇ ਪਲੇਟਫਾਰਮ ਟੀਚੇ ਦਰਜ ਕਰਦੇ ਹਨ।

## ਦਸ ਮਿੰਟਾਂ ਵਿੱਚ ਅਜ਼ਮਾਓ

ਪਰੂਫ਼ ਚੈੱਕਰ AnTT Linux ਅਤੇ Apple silicon Mac 'ਤੇ Cargo ਨਾਲ ਬਿਲਡ ਹੁੰਦਾ ਹੈ। Git ਅਤੇ [rustup](https://rustup.rs) ਚਾਹੀਦੇ ਹਨ; ਪਹਿਲਾ `cargo` ਰਨ ਤੈਅ ਟੂਲਚੇਨ ਇੰਸਟਾਲ ਕਰਦਾ ਹੈ।

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

ਆਖ਼ਰੀ ਕਮਾਂਡ AnTT ਸਟੈਂਡਰਡ ਲਾਇਬ੍ਰੇਰੀ ਜਾਂਚਦੀ ਹੈ। ਉਸ ਦੀ ਅਖ਼ੀਰਲੀ ਲਾਈਨ ਦੱਸੇ ਕਿ ਕਿੰਨੇ ਡੈਕਲਾਰੇਸ਼ਨ ਮੰਨੇ ਗਏ, ਅਤੇ `0 not`। ਹੁਣ `antt/lib` ਵਿੱਚ ਕੋਈ ਸਬੂਤ ਬਦਲ ਕੇ ਮੁੜ ਜਾਂਚ ਸਕਦੇ ਹੋ। [macOS 'ਤੇ AnTT ਬਿਲਡ](../../antt/docs/building-on-macos.md) ਵਿੱਚ ਵੇਰਵੇ ਹਨ, ਅਤੇ [ਟਿਊਟੋਰੀਅਲ](../../antt/docs/primer.md) ਭਾਸ਼ਾ ਸਿਖਾਉਂਦਾ ਹੈ। Rattle ਕੰਪਾਈਲਰ x86-64 Linux 'ਤੇ ਬਿਲਡ ਹੋਣ ਵਿੱਚ ਵੱਧ ਸਮਾਂ ਲੈਂਦਾ ਹੈ: [ਸੋਰਸ ਤੋਂ ਬਿਲਡ](../../rattle/README.md#building-from-source) ਵੇਖੋ।

## ਤੁਹਾਡਾ ਪਹਿਲਾ pull request

| ਕਦਮ | ਕੀ ਕਰਨਾ ਹੈ |
|---|---|
| 1. ਕੋਈ ਛੋਟੀ ਚੀਜ਼ ਚੁਣੋ | ਟਾਈਪੋ, ਅਸਪਸ਼ਟ ਦਸਤਾਵੇਜ਼ ਕਦਮ, ਜਾਂ [ਚੰਗਾ ਪਹਿਲਾ issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork ਅਤੇ ਬ੍ਰਾਂਚ | GitHub 'ਤੇ ਰਿਪੋਜ਼ਟਰੀ fork ਕਰੋ, ਤਬਦੀਲੀ ਦੇ ਨਾਂ 'ਤੇ ਬ੍ਰਾਂਚ ਬਣਾਓ |
| 3. ਤਬਦੀਲੀ ਕਰੋ | ਇੱਕੋ ਗੱਲ। commit, `python3 tools/check.py`, ਦੱਸਿਆ ਠੀਕ ਕਰੋ (ਲਾਜ਼ਮੀ) |
| 4. pull request ਖੋਲ੍ਹੋ | `main` ਵੱਲ। ਛਪੀ ਲਾਈਨ ਟੈਂਪਲੇਟ ਵਿੱਚ ਪੇਸਟ ਕਰੋ, ਮਦਦ ਕਰਨ ਵਾਲੇ AI ਮਾਡਲ ਦਾ ਨਾਂ ਦੱਸੋ |
| 5. ਜਵਾਬ ਪੜ੍ਹੋ | ਸਮੀਖਿਆ ਅਤੇ ਟਿੱਪਣੀਆਂ ਆਉਣਗੀਆਂ। ਠੀਕ ਕਰਕੇ ਮੁੜ push ਕਰੋ; ਸਭ ਪਾਸ ਹੋਣ 'ਤੇ ਮਰਜ |

## Open Rattle ਦੀ ਤੁਲਨਾ

ਆਪਣੇ commit ਅਨੁਸਾਰ ਸਾਰੇ Rattle ਫੋਰਕ। [`tools/site-stats`](../../tools/site-stats) ਦਾ ਅੰਕੜਾ ਜੌਬ ਹਰ ਕੁਝ ਮਿੰਟਾਂ ਬਾਅਦ ਇਹ ਸਾਰਣੀ ਮੁੜ ਗਿਣ ਕੇ ਬਣਾਉਂਦਾ ਹੈ; ਉਹੀ ਸਾਰਣੀ ਪਾਠ ਵਜੋਂ ਵੇਖਣ ਲਈ ਕਲਿੱਕ ਕਰੋ।

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## ਮੂਲ Rattle ਤੋਂ ਵੱਧ ਅਸੀਂ ਕੀ ਜੋੜਦੇ ਹਾਂ

Open Rattle [Anthropic ਦੇ Rattle](https://github.com/anthropics/rattle) ਤੋਂ ਆਇਆ ਹੈ ਅਤੇ ਉਸ ਦਾ ਸਭ ਕੁਝ ਰੱਖਦਾ ਹੈ। ਇਹ ਸਾਰਣੀ ਦੋਹਾਂ ਵਿੱਚ ਪੂਰੀਆਂ ਖ਼ੂਬੀਆਂ ਗਿਣਦੀ ਹੈ; ਇਹ [openrattle.org](https://openrattle.org/#original) 'ਤੇ ਵੀ ਹੈ।

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

ਸਾਡੀਆਂ ਖ਼ੂਬੀ ਸੂਚੀਆਂ ਅਨੁਸਾਰ ਗਿਣਿਆ, ਯੋਜਨਾ ਵਿੱਚ ਹੋਵੇ ਜਾਂ ਨਾ। ਸਾਡਾ ਜੋੜਿਆ ਬਹੁਤਾ ਕੁਝ ਪਰਖਿਆ ਹੋਇਆ ਹੈ, ਅਜੇ ਸਾਬਤ ਨਹੀਂ।

<!-- original:end -->

## ਪਲੇਟਫਾਰਮ ਸਹਿਯੋਗ

Rattle ਵਿੱਚ ਕਿੰਨਾ ਮੁਕੰਮਲ ਹੈ: 25/150 ਯਾਨੀ 150 ਵਿੱਚੋਂ 25 ਪੂਰੇ; ਪੂਰੀ ਗਿਣਤੀ ਹਰੀ ਹੁੰਦੀ ਹੈ। ਹਰ ਖ਼ੂਬੀ ਦੀ ਆਪਣੀ ਕਤਾਰ ਅਤੇ ਜਾਂਚ ਬਿੰਦੂ ਹਨ: UI ਸਾਰਣੀਆਂ ਹਰ ਪਲੇਟਫਾਰਮ ਦਾ ਹਰ ਕਲਿੱਕ, ਕੀਅ ਅਤੇ ਮੀਨੂ ਦਿਖਾਉਂਦੀਆਂ ਹਨ; ਹੇਠਲੀਆਂ ਸੂਚੀਆਂ ਹਰ ਮੁਕੰਮਲ ਖ਼ੂਬੀ ਦਾ ਟੈਸਟ ਦੱਸਦੀਆਂ ਹਨ; [ROADMAP.yaml](../../ROADMAP.yaml) A1 ਤੋਂ A3 ਸਬੂਤ ਪੱਧਰ ਸਮਝਾਉਂਦਾ ਹੈ। ਇਹੀ ਸਾਰਣੀਆਂ [openrattle.org](https://openrattle.org/#support) 'ਤੇ ਹਨ। ਦੋਵੇਂ `main` ਦੀ [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) ਤੋਂ ਬਣ ਕੇ ਆਪਣੇ-ਆਪ ਤਾਜ਼ਾ ਹੁੰਦੀਆਂ ਹਨ: ਖ਼ੂਬੀ ਪੂਰੀ ਕਰਨ ਵਾਲਾ pull request ਮਰਜ ਹੋਣ ਦੇ ਕੁਝ ਮਿੰਟਾਂ ਵਿੱਚ ਉਹ ਹਰੀ ਹੋ ਜਾਂਦੀ ਹੈ।

<!-- support:start -->

🟢 ਮੁਕੰਮਲ: ਹਰ ਜਾਂਚ ਬਿੰਦੂ ਪੂਰਾ · 🟡 ਬਣ ਰਿਹਾ: 25/150 ਯਾਨੀ 150 ਵਿੱਚੋਂ 25 ਪੂਰੇ · 🔴 ਯੋਜਨਾ ਵਿੱਚ ਨਹੀਂ · ⚪ ਲਾਗੂ ਨਹੀਂ

**ਓਪਰੇਟਿੰਗ ਸਿਸਟਮ ਅਤੇ ਪ੍ਰੋਸੈਸਰ**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**ਫਰੰਟਐਂਡ ਅਤੇ UI: ਹਰ ਪਲੇਟਫਾਰਮ ਦੀ ਹਰ ਖ਼ੂਬੀ**

**ਕਿੰਨਾ ਚੱਲਦਾ ਹੈ, ਗਿਣਿਆ**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**ਮਾਊਸ, ਟ੍ਰੈਕਪੈਡ ਅਤੇ ਪੈੱਨ**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad ਅਤੇ Android ਫ਼ੋਨ ਤੇ ਟੈਬਲੇਟ ਕੰਪਿਊਟਰ ਵਾਂਗ ਮਾਊਸ ਜਾਂ ਟ੍ਰੈਕਪੈਡ ਲੈਂਦੇ ਹਨ; iPhone ਸਿਰਫ਼ AssistiveTouch ਸੈਟਿੰਗ ਰਾਹੀਂ ਪੁਆਇੰਟਰ ਦਿਖਾਉਂਦਾ ਹੈ। ਸਰੋਤ: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens)।

**ਟੱਚਸਕ੍ਰੀਨ**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS ਇੱਥੇ ਹੈ ਕਿਉਂਕਿ ਟੱਚਸਕ੍ਰੀਨ Mac ਨਵੰਬਰ 2026 ਤੋਂ ਵਿਕ ਰਹੇ ਹਨ; ਹੋਰ Mac 'ਤੇ ਇਨ੍ਹਾਂ ਕਤਾਰਾਂ ਲਈ Sidecar ਨਾਲ ਜੁੜਿਆ iPad ਚਾਹੀਦਾ ਹੈ। ਸਰੋਤ: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos)।

**ਕੀਬੋਰਡ, ਪਾਠ ਅਤੇ ਕਲਿੱਪਬੋਰਡ**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

ਐਪ ਅੰਦਰਲੇ ਸ਼ਾਰਟਕੱਟ ਹਾਰਡਵੇਅਰ ਕੀਬੋਰਡ ਵਾਲੇ iPhone, iPad ਅਤੇ Android 'ਤੇ ਵੀ ਚੱਲਦੇ ਹਨ। ਗਲੋਬਲ ਸ਼ਾਰਟਕੱਟ, ਜੋ ਦੂਜੀ ਐਪ ਸਾਹਮਣੇ ਹੋਣ 'ਤੇ ਵੀ ਚੱਲਣ, ਡੈਸਕਟਾਪ ਸਿਸਟਮਾਂ ਲਈ ਹਨ: iOS 'ਤੇ ਸਾਨੂੰ ਇਸ ਦੀ ਕੋਈ ਕਾਲ ਨਹੀਂ ਮਿਲੀ, ਅਤੇ Android 'ਤੇ ਸਿਰਫ਼ ਐਕਸੈਸਿਬਿਲਿਟੀ ਸੇਵਾ ਹੋਰ ਐਪਾਂ ਦੀਆਂ ਕੀਆਂ ਵੇਖਦੀ ਹੈ। ਸਰੋਤ: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html)।

**ਫ਼ਾਰਮ ਖੇਤਰ**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**ਸਕ੍ਰੋਲਿੰਗ ਅਤੇ ਲੇਆਊਟ**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**ਮੀਨੂ, ਡਾਇਲਾਗ ਅਤੇ ਪੌਪਅੱਪ**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**ਤਿਆਰ ਕੰਪੋਨੈਂਟ**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**ਦਿੱਖ, ਮੀਡੀਆ ਅਤੇ ਐਨੀਮੇਸ਼ਨ**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**ਪਹੁੰਚਯੋਗਤਾ ਅਤੇ ਭਾਸ਼ਾਵਾਂ**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**ਕੰਪੋਨੈਂਟ**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**ਸਿਗਨਲ ਅਤੇ ਸਟੇਟ**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**ਅਸਿੰਕ ਕੰਮ ਅਤੇ ਟਾਈਮਰ**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**ਪੰਨੇ ਅਤੇ ਰੂਟਿੰਗ**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**ਵੈੱਬ ਪੰਨਾ**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**ਸਰਵਰ ਫੰਕਸ਼ਨ**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**ਕੰਪਿਊਟਰ ਜਾਂ ਫ਼ੋਨ 'ਤੇ ਐਪ**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad ਅਤੇ Android ਵੀ ਇੱਕ ਐਪ ਦੀਆਂ ਕਈ ਵਿੰਡੋਆਂ ਖੋਲ੍ਹਦੇ ਹਨ, ਅਤੇ iPadOS 26 ਐਪਾਂ ਨੂੰ ਮੀਨੂ ਬਾਰ ਦਿੰਦਾ ਹੈ। ਕੰਬਣੀ ਵਿੱਚ ਵੈੱਬ ਦਾ Vibration API (ਹਰ ਬ੍ਰਾਊਜ਼ਰ ਵਿੱਚ ਨਹੀਂ), Mac ਟ੍ਰੈਕਪੈਡ ਅਤੇ ਸਹਿਯੋਗੀ Windows ਯੰਤਰ ਸ਼ਾਮਲ ਹਨ। ਸਰੋਤ: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics)।

**ਡਿਵੈਲਪਰ ਸੰਦ**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**ਬੁਨਿਆਦੀ ਢਾਂਚਾ: ਚਲਾਉਣਾ ਅਤੇ ਡਿਪਲਾਇ ਕਰਨਾ**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**ਬੁਨਿਆਦੀ ਢਾਂਚਾ: ਸਟੋਰੇਜ, ਡਾਟਾਬੇਸ, ਕਤਾਰਾਂ ਅਤੇ AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**ਬੁਨਿਆਦੀ ਢਾਂਚਾ: ਸਿਰਫ਼ ਇੱਕ ਪ੍ਰਦਾਤਾ ਕੋਲ ਮਿਲਣ ਵਾਲੀਆਂ ਚੀਜ਼ਾਂ**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**ਸਾਈਨ-ਇਨ, ਖਾਤੇ ਅਤੇ ਕਲਾਊਡ ਸੇਵ**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a ਦਾ ਮਤਲਬ ਹੈ ਕਿ ਪ੍ਰਦਾਤਾ ਨੇ ਅਜਿਹੀ ਸੇਵਾ ਦਰਜ ਨਹੀਂ ਕੀਤੀ। GitHub, Amazon ਅਤੇ X ਕੋਈ ਯੂਜ਼ਰ ID token ਨਹੀਂ ਦਿੰਦੇ, ਇਸ ਲਈ Rattle ਉਨ੍ਹਾਂ ਦੇ API ਤੋਂ ਪੁੱਛਦਾ ਹੈ ਕਿ ਕਿਸ ਨੇ ਸਾਈਨ ਇਨ ਕੀਤਾ। Amazon ਅਤੇ LinkedIn ਨੇ ਪ੍ਰੋਗਰਾਮ ਤੋਂ ਇਜਾਜ਼ਤ ਰੱਦ ਕਰਨ ਦਾ ਤਰੀਕਾ ਦਰਜ ਨਹੀਂ ਕੀਤਾ। ਇਹ ਕੰਮ #70 ਵਿੱਚ ਟਰੈਕ ਹੁੰਦਾ ਹੈ। ਸਰੋਤ: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud)।

**ਚਿੱਪ, Python ਅਤੇ PyTorch: ਕੰਪਾਈਲ ਅਤੇ ਚਲਾਉਣਾ**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

ਛੋਟੇ ਸ਼ਬਦ ਨਿਰਮਾਤਾ ਦੇ ਆਪਣੇ ਸੰਦ ਹਨ ਜੋ Rattle ਵਰਤੇਗਾ। Python ਅਤੇ PyTorch ਚਿੱਪ ਨਹੀਂ: ਉਨ੍ਹਾਂ ਦਾ ਕਾਲਮ ਦੱਸਦਾ ਹੈ ਕਿ ਉਹੀ ਚੀਜ਼ ਉਨ੍ਹਾਂ ਵਿੱਚ ਲਿਖੇ ਕੋਡ ਤੱਕ ਕਿਵੇਂ ਪਹੁੰਚਦੀ ਹੈ। RISC-V ਪ੍ਰੋਸੈਸਰ ਹੈ, ਇਸ ਲਈ ਪ੍ਰੋਗਰਾਮ ਇਸ 'ਤੇ ਸਿੱਧਾ ਚੱਲਦਾ ਹੈ ਅਤੇ ਕੁਝ ਕਾਪੀ ਨਹੀਂ ਹੁੰਦਾ। ਇਹ ਕੰਮ GPU ਲਈ #22, TPU, Trainium ਅਤੇ Inferentia ਲਈ #24, RISC-V ਲਈ #14, ਅਤੇ Python ਤੇ PyTorch ਲਈ #26 ਵਿੱਚ ਟਰੈਕ ਹੁੰਦਾ ਹੈ। ਸਰੋਤ: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html)।

**ਚਿੱਪ, Python ਅਤੇ PyTorch: ਗਣਿਤ, ਮਾਡਲ ਅਤੇ ਕਈ ਚਿੱਪ**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium ਅਤੇ Inferentia ਆਪਣਾ ਇੰਸਟ੍ਰਕਸ਼ਨ ਸੈੱਟ ਪ੍ਰਕਾਸ਼ਿਤ ਨਹੀਂ ਕਰਦੇ, ਇਸ ਲਈ Rattle StableHLO ਅਤੇ ਉਨ੍ਹਾਂ ਦੇ ਕੰਪਾਈਲਰ ਰਾਹੀਂ ਪਹੁੰਚਦਾ ਹੈ। ਸਰੋਤ: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu)।

**ਚਿੱਪ, Python ਅਤੇ PyTorch: ਸੰਦ, ਟੈਸਟ ਅਤੇ ਸਬੂਤ**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

ਨਿਰਮਾਤਾ ਦੇ ਕੰਪਾਈਲਰ, ਡਰਾਈਵਰ ਅਤੇ ਚਿੱਪ 'ਤੇ ਭਰੋਸਾ ਕੀਤਾ ਜਾਂਦਾ ਹੈ, ਉਹ ਸਾਬਤ ਨਹੀਂ।

**ਪੂਰੇ ਸਟੈਕ ਵਿੱਚ**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**ਭਾਸ਼ਾ: ਹਰ ਖ਼ੂਬੀ**

**ਮੁਕੰਮਲ**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**ਬਣ ਰਿਹਾ**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**ਯੋਜਨਾ ਵਿੱਚ ਨਹੀਂ**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**ਸਟੈਂਡਰਡ ਲਾਇਬ੍ਰੇਰੀ: ਹਰ ਖ਼ੂਬੀ**

**ਮੁਕੰਮਲ**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**ਬਣ ਰਿਹਾ**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**ਕੰਪਾਈਲਰ: ਹਰ ਖ਼ੂਬੀ**

**ਮੁਕੰਮਲ**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**ਬਣ ਰਿਹਾ**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**ਯੋਜਨਾ ਵਿੱਚ ਨਹੀਂ**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**ਸਬੂਤ: ਹਰ ਖ਼ੂਬੀ**

**ਮੁਕੰਮਲ**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**ਬਣ ਰਿਹਾ**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**ਸੰਦ: ਹਰ ਖ਼ੂਬੀ**

**ਮੁਕੰਮਲ**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**ਬਣ ਰਿਹਾ**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**ਬੈਕਐਂਡ ਅਤੇ ਸਰਵਰ: ਹਰ ਖ਼ੂਬੀ**

**ਮੁਕੰਮਲ**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**ਬਣ ਰਿਹਾ**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**ਕਲਾਊਡ ਅਤੇ ਬੁਨਿਆਦੀ ਢਾਂਚਾ: ਹਰ ਖ਼ੂਬੀ**

**ਮੁਕੰਮਲ**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**ਬਣ ਰਿਹਾ**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, ਐਕਸੀਲਰੇਟਰ ਅਤੇ Python: ਹਰ ਖ਼ੂਬੀ**

**ਮੁਕੰਮਲ**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**ਬਣ ਰਿਹਾ**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## ਕਿੱਥੇ ਮਦਦ ਕਰੀਏ

| ਖੇਤਰ | ਮਿਸਾਲਾਂ | Rattle ਬਿਲਡ ਚਾਹੀਦਾ? |
|---|---|---|
| ਦਸਤਾਵੇਜ਼ | ਟਾਈਪੋ, ਅਸਪਸ਼ਟ ਕਦਮ, ਗਾਈਡਾਂ ਵਿੱਚ ਹੋਰ ਮਿਸਾਲਾਂ | ਨਹੀਂ |
| AnTT ਸੰਦ | `antt-lsp`, ਫ਼ਾਰਮੈਟਰ, ਗ਼ਲਤੀ ਸੁਨੇਹੇ | ਨਹੀਂ, AnTT Cargo ਨਾਲ ਬਿਲਡ ਹੁੰਦਾ ਹੈ |
| Mac | AnTT Apple silicon 'ਤੇ ਬਿਲਡ ਤੇ ਕੈਸ਼ ਹੁੰਦਾ ਹੈ: [ਕਿਵੇਂ](../../antt/docs/building-on-macos.md) | ਨਹੀਂ |
| ਸਬੂਤ ਅਤੇ ਮਿਸਾਲਾਂ | [ਮਿਸਾਲਾਂ](../../rattle/examples) ਵਿੱਚ ਨਵੇਂ ਜਾਂਚੇ ਪ੍ਰੋਗਰਾਮ | ਹਾਂ |
| ਕੰਪਾਈਲਰ ਅਤੇ ਲਾਇਬ੍ਰੇਰੀ | ਡਾਇਗਨੌਸਟਿਕ, ਇਕਰਾਰ ਵਾਲੇ ਲਾਇਬ੍ਰੇਰੀ ਫੰਕਸ਼ਨ | ਹਾਂ |
| ਖੋਜ | ਹੇਠਲੇ [ਖੁੱਲ੍ਹੇ ਸਵਾਲ](../../README.md#open-questions) | ਪਹਿਲਾਂ issue ਖੋਲ੍ਹੋ |

Mac 'ਤੇ [AnTT](../../antt/docs/building-on-macos.md) ਤੋਂ ਸ਼ੁਰੂ ਕਰੋ: ਉਹ ਲਗਭਗ ਦਸ ਮਿੰਟਾਂ ਵਿੱਚ ਬਿਲਡ ਹੁੰਦਾ ਹੈ। ਪੂਰਾ Rattle ਕੰਪਾਈਲਰ x86-64 Linux 'ਤੇ ਬਿਲਡ ਹੁੰਦਾ ਹੈ ਅਤੇ ਘੰਟੇ ਲੈਂਦਾ ਹੈ; Mac 'ਤੇ x86-64 Linux ਵਰਚੁਅਲ ਮਸ਼ੀਨ ਕੰਮ ਆਉਂਦੀ ਹੈ। ਟਾਰਗੇਟ: Linux, macOS, Windows, iOS, Android, ਵੈੱਬ, ARM64, RISC-V ਅਤੇ GPU। [ਰੋਡਮੈਪ](../../ROADMAP.yaml) 'ਤੇ ਹਰ ਇੱਕ ਦਾ ਟਰੈਕਿੰਗ issue ਹੈ।

## ਅਸੀਂ ਕਿਵੇਂ ਕੰਮ ਕਰਦੇ ਹਾਂ

- ਹਰ ਯੋਗਦਾਨ ਦਾ ਸੁਆਗਤ ਹੈ, ਭਾਵੇਂ ਕੋਈ ਜਾਂ ਕੁਝ ਵੀ ਲਿਖੇ। LLM ਨੇ ਮਦਦ ਕੀਤੀ ਤਾਂ ਦੱਸੋ। PR ਟੈਂਪਲੇਟ ਪੁੱਛਦਾ ਹੈ।
- ਤੁਹਾਡੇ PR ਦੇ ਜ਼ਿੰਮੇਵਾਰ ਤੁਸੀਂ ਹੋ। ਉਸ ਨੂੰ ਸਮਝਾਉਣ ਲਈ ਤਿਆਰ ਰਹੋ।
- AnTT ਸਬੂਤ ਜਾਂਚਦਾ ਹੈ, ਇਸ ਲਈ ਪਾਸ ਹੋਣ ਵਾਲਾ ਸਬੂਤ ਜਿਵੇਂ ਵੀ ਲਿਖਿਆ ਹੋਵੇ, ਸਹੀ ਹੈ।
- [ਭਰੋਸੇ ਦੇ ਆਧਾਰ](../../CONTRIBUTING.yaml) ਵਿੱਚ ਤਬਦੀਲੀਆਂ ਦੀ ਸਮੀਖਿਆ ਇਨਸਾਨ ਧਿਆਨ ਨਾਲ ਕਰਦੇ ਹਨ, ਕਿਉਂਕਿ ਉੱਥੇ ਦੀ ਗ਼ਲਤੀ ਝੂਠੇ ਸਬੂਤ ਪਾਸ ਕਰਵਾ ਸਕਦੀ ਹੈ।
- ਨਰਮੀ ਰੱਖੋ। ਇੱਥੇ ਬਹੁਤ ਲੋਕ ਰਸਮੀ ਜਾਂਚ ਵਿੱਚ ਨਵੇਂ ਹਨ। ਸਾਡੇ [ਭਾਈਚਾਰਕ ਨਿਯਮ](../../.github/CODE_OF_CONDUCT.md) ਦੱਸਦੇ ਹਨ ਕਿ ਅਸੀਂ ਕੀ ਵੇਖਣਾ ਚਾਹੁੰਦੇ ਹਾਂ, ਕਿਸ ਤੋਂ ਬਚਣਾ ਹੈ, ਅਤੇ ਕੁਝ ਗ਼ਲਤ ਹੋਵੇ ਤਾਂ ਕਿਵੇਂ ਦੱਸਣਾ ਹੈ।

---

*ਇਸ README ਦਾ ਬਾਕੀ ਹਿੱਸਾ ਮੂਲ ਪ੍ਰੋਜੈਕਟ ਤੋਂ ਹੈ ਅਤੇ Rattle ਨੂੰ ਉਵੇਂ ਬਿਆਨ ਕਰਦਾ ਹੈ ਜਿਵੇਂ Anthropic ਨੇ ਪ੍ਰਕਾਸ਼ਿਤ ਕੀਤਾ।*

> [!WARNING]
> Rattle ਦਾ ਸੁਰੱਖਿਆ ਆਡਿਟ ਨਹੀਂ ਹੋਇਆ, ਇਸ ਲਈ ਇਸ ਨੂੰ ਅਣਭਰੋਸੇਯੋਗ ਜਾਂ ਖ਼ਤਰਨਾਕ ਕੋਡ ਚਲਾਉਣ ਜਾਂ ਜਾਂਚਣ ਲਈ ਨਾ ਵਰਤੋ।

Rattle ਡਿਪੈਂਡੈਂਟ ਟਾਈਪਾਂ ਵਾਲੀ Rust ਵਰਗੀ ਭਾਸ਼ਾ ਹੈ, ਜਿਸ ਦੇ ਇਹ ਟੀਚੇ ਹਨ:

- **ਸਹੀਪਣ**: Rattle ਟਾਰਗੇਟ ਪ੍ਰੋਸੈਸਰ ਦੇ ਐਗਜ਼ੀਕਿਊਟੇਬਲ ਬਾਈਟਾਂ ਤੱਕ ਆਮ ਪ੍ਰੋਗਰਾਮਾਂ ਦੀ ਸ਼ੁਰੂ ਤੋਂ ਅੰਤ ਤੱਕ ਜਾਂਚ ਸੰਭਵ ਬਣਾਉਂਦਾ ਹੈ। ਇਸ ਵਿੱਚ ਮੂਲ ਤੌਰ 'ਤੇ ਮੈਮਰੀ ਸੁਰੱਖਿਆ ਸ਼ਾਮਲ ਹੈ, ਪਰ ਇਹ ਵੱਡੇ ਸਿਸਟਮਾਂ ਦੇ ਕਾਰਜ ਸਹੀਪਣ ਦੇ ਸਬੂਤਾਂ ਤੱਕ ਵਧਦਾ ਹੈ ਅਤੇ ਵਾਤਾਵਰਨ ਬਾਰੇ ਮੰਨਤਾਂ ਸਪਸ਼ਟ ਕਰਦਾ ਹੈ।
- **ਤੇਜ਼ ਕੰਪਾਈਲੇਸ਼ਨ**: Rattle ਦਾ ਟੀਚਾ Rust ਤੋਂ 10 ਗੁਣਾ ਤੇਜ਼ debug ਬਿਲਡ ਅਤੇ ਤੇਜ਼ ਇੰਕਰੀਮੈਂਟਲ ਬਿਲਡ ਹੈ, ਜਿਸ ਵਿੱਚ ਐਡਿਟ ਤੋਂ binary ਤੱਕ 100ms ਤੋਂ ਘੱਟ ਲੱਗੇ।
- **ਤੇਜ਼ binary**: Rattle Rust ਜਿੰਨਾ ਹੀ ਪ੍ਰਗਟਾਵੇ ਯੋਗ ਹੈ ਅਤੇ OS kernel ਤੇ ਡਰਾਈਵਰਾਂ ਤੋਂ ਲੈ ਕੇ ਭਾਸ਼ਾ ਰਨਟਾਈਮ ਤੇ ਵੰਡੇ ਸਿਸਟਮਾਂ ਤੱਕ ਲੋ-ਲੈਵਲ ਸਿਸਟਮ ਪ੍ਰੋਗਰਾਮਿੰਗ ਲਈ ਢੁਕਵਾਂ ਹੈ। ਇਸ ਲਈ ਇਸ ਕੋਲ ਪੂਰੀ ਤਰ੍ਹਾਂ ਜਾਂਚਿਆ, ਖ਼ੁਦ ਕੰਪਾਈਲ ਹੋਇਆ O3 ਬੈਕਐਂਡ ਹੈ ਜੋ LLVM O3 ਨਾਲ ਮੁਕਾਬਲਾ ਕਰਦਾ ਹੈ।

ਅਸੀਂ Rattle ਇਸ ਲਈ ਬਣਾ ਰਹੇ ਹਾਂ ਕਿ ਮਜ਼ਬੂਤ ਸਹੀਪਣ ਗਰੰਟੀ ਅਤੇ ਤੁਲਨਾ ਵਿੱਚ ਛੋਟੇ ਭਰੋਸਾ ਆਧਾਰ ਵਾਲੇ ਉੱਚ ਕਾਰਗੁਜ਼ਾਰੀ ਪ੍ਰੋਗਰਾਮ ਬਣਾਏ ਜਾ ਸਕਣ। ਇਸ ਦਾ ਡਿਜ਼ਾਈਨ ਵੱਡੇ ਕੋਡਬੇਸ ਅਤੇ ਮਾਡਲ ਸਮਝ ਨਾਲ ਵਧਣਾ ਚਾਹੀਦਾ ਹੈ, ਜਿੱਥੇ ਸਿਆਣੇ ਮਾਡਲ ਵਧੇਰੇ ਗੁੰਝਲਦਾਰ ਅਮਲਾਂ ਦੇ ਸਬੂਤ ਆਪਣੇ-ਆਪ ਬਣਾਉਣ ਵਿੱਚ ਮਦਦ ਕਰਨ। ਸਾਡਾ ਮੰਨਣਾ ਹੈ ਕਿ ਜਿਸ ਦੌਰ ਵਿੱਚ LLM ਬਹੁਤ ਕੋਡ ਲਿਖਦੇ ਹਨ, ਰਸਮੀ ਪ੍ਰੋਗਰਾਮ ਜਾਂਚ ਸਹੀ ਅਤੇ ਸੁਰੱਖਿਅਤ ਸਾਫ਼ਟਵੇਅਰ ਲਈ ਅਹਿਮ ਤਕਨੀਕ ਹੈ।

ਇਸ ਰਿਪੋਜ਼ਟਰੀ ਦੇ ਕੁਝ ਮੁੱਖ ਹਿੱਸੇ ਹਨ:

| ਡਾਇਰੈਕਟਰੀ | ਸਮੱਗਰੀ |
|---|---|
| [`rattle/`](../../rattle/README.md) | Rattle ਭਾਸ਼ਾ: ਕੰਪਾਈਲਰ, ਪ੍ਰੋਗਰਾਮ ਲੌਜਿਕ, ਸਟੈਂਡਰਡ ਲਾਇਬ੍ਰੇਰੀ, ਮਿਸਾਲਾਂ |
| [`antt/`](../../antt/README.md) | AnTT, ਇਕਰਾਰ ਅਤੇ ਸਬੂਤ ਲਿਖਣ ਲਈ ਡਿਪੈਂਡੈਂਟ ਟਾਈਪ ਥਿਊਰੀ ਅਤੇ ਪਰੂਫ਼ ਅਸਿਸਟੈਂਟ |
| [`x86-model/`](../../x86-model/README.md) | Lean ਅਤੇ AnTT ਵਿੱਚ x86 ਪ੍ਰੋਸੈਸਰ ਅਤੇ Linux ਪ੍ਰੋਸੈਸ ਦਾ ਰਸਮੀ ਮਾਡਲ |

## ਝਾਤ

Rattle ਫੰਕਸ਼ਨਾਂ ਨਾਲ AnTT ਵਿੱਚ ਲਿਖੇ `requires` ਅਤੇ `ensures` ਇਕਰਾਰ ਜੋੜੇ ਜਾ ਸਕਦੇ ਹਨ। ਮਿਸਾਲ ਲਈ, ਇਸ [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) ਪਹੁੰਚ ਵਿੱਚ ਬਾਊਂਡਸ ਚੈੱਕ ਨਹੀਂ, ਕਿਉਂਕਿ ਹਰ ਕਾਲਰ ਸਾਬਤ ਕਰਦਾ ਹੈ ਕਿ ਇੰਡੈਕਸ ਹੱਦ ਅੰਦਰ ਹੈ।

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

ਕੰਪਾਈਲਰ ਦੇ ਵਿਚਕਾਰਲੇ ਰੂਪ MIR 'ਤੇ Rattle ਦਾ ਪੂਰੀ ਤਰ੍ਹਾਂ ਪਰਿਭਾਸ਼ਿਤ ਰਸਮੀ ਸਿਮੈਂਟਿਕਸ ਹੈ, ਅਤੇ ਫੰਕਸ਼ਨ ਇਕਰਾਰ ਉਸ ਦੇ MIR 'ਤੇ ਸਬੂਤ ਜ਼ਿੰਮੇਵਾਰੀਆਂ ਬਣ ਜਾਂਦੇ ਹਨ। ਫਿਰ ਕੰਪਾਈਲਰ ਜਾਂਚੇ ਬੈਕਐਂਡ ਰਾਹੀਂ MIR ਨੂੰ x86 Linux ਐਗਜ਼ੀਕਿਊਟੇਬਲ ਬਣਾਉਂਦਾ ਹੈ, ਜਿੱਥੇ ਹਰ ਇੱਕ ਲਈ ਸਾਬਤ ਹੋਣਾ ਲਾਜ਼ਮੀ ਹੈ ਕਿ ਉਹ ਮੂਲ ਪ੍ਰੋਗਰਾਮ ਦਾ ਸਿਮੈਂਟਿਕਸ ਕਾਇਮ ਰੱਖਦਾ ਹੈ। Rattle ਸੋਰਸ ਕੋਡ ਤੋਂ MIR ਵਿੱਚ ਅਨੁਵਾਦ 'ਤੇ ਭਰੋਸਾ ਕੀਤਾ ਜਾਂਦਾ ਹੈ, ਕਿਉਂਕਿ ਉੱਪਰਲੀ ਭਾਸ਼ਾ ਦਾ ਅਜੇ ਪਰਿਭਾਸ਼ਿਤ ਸਿਮੈਂਟਿਕਸ ਨਹੀਂ। 

ਕੰਪਾਈਲਰ ਖ਼ੁਦ [ਸਿੱਧਾ AnTT ਤੋਂ ਬੂਟਸਟ੍ਰੈਪ ਹੁੰਦਾ ਹੈ](../../rattle/README.md#bootstrapping)। ਹੋਰ ਜਾਣਕਾਰੀ [ਥ੍ਰੈੱਟ ਮਾਡਲ](../../rattle/docs/THREAT_MODEL.md) ਵਿੱਚ।

## ਡੈਮੋ

### Rattle

- ਇੱਕ ਛੋਟੀ ਐਕਸਪ੍ਰੈਸ਼ਨ ਭਾਸ਼ਾ ਤੋਂ x86 ਐਗਜ਼ੀਕਿਊਟੇਬਲ ਤੱਕ [ਜਾਂਚਿਆ ਕੰਪਾਈਲਰ](../../rattle/examples/exprc/README.md)। ਇਸ ਦਾ ਸਪੈੱਕ ਸਿਰਫ਼ ਇੱਕ ਇੰਟਰਪ੍ਰੇਟਰ ਹੈ ਅਤੇ ਥਿਊਰਮ ਇੱਕ ਲਾਈਨ: ਨਿਕਲੇ ਬਾਈਟ, Linux ਵੱਲੋਂ ਲੋਡ ਕਰਕੇ ਚਲਾਉਣ 'ਤੇ, ਉਹੀ ਛਾਪਦੇ ਹਨ ਜੋ ਇੰਟਰਪ੍ਰੇਟਰ ਦਿੰਦਾ ਹੈ।
- ਇੱਕ [ਜਾਂਚਿਆ zlib](../../rattle/examples/zlib/README.md) ਜੋ ਸਾਡੇ ਮੁੱਢਲੇ ਮਾਪਾਂ ਵਿੱਚ ਸਭ ਤੋਂ ਤੇਜ਼ ਅਣਜਾਂਚੀ libdeflate ਲਾਇਬ੍ਰੇਰੀ ਤੋਂ ਲਗਭਗ 1.5 ਗੁਣਾ ਤੇਜ਼ੀ ਨਾਲ ਪੂਰੀ ਫ਼ਾਈਲ ਖੋਲ੍ਹਦਾ ਹੈ। ਤਿੰਨੋਂ ਅਮਲ ਉਹੀ 500 ਲਾਈਨਾਂ ਦਾ ਸਪੈੱਕ ਪੂਰਾ ਕਰਦੇ ਹਨ; inline AVX-512 assembly ਵੀ ਸਾਬਤ ਹੈ।
- ਅਸਲ ਅੰਕਾਂ ਵਾਲੀ ਭੌਤਿਕੀ ਤੋਂ ਫਲੋਟਿੰਗ ਪੁਆਇੰਟ, SIMD ਅਤੇ ਥ੍ਰੈੱਡਾਂ ਤੱਕ ਸਾਬਤ [ਜਾਂਚਿਆ ਰੇ ਟ੍ਰੇਸਰ](../../rattle/examples/ray_tracer/README.md)। ਇਸ ਦਾ ਸਪੈੱਕ ਰੈਂਡਰਿੰਗ ਸਮੀਕਰਨ ਵੱਲ ਇਕੱਠਾ ਹੋਣਾ ਸਾਬਤ ਹੈ, ਅਤੇ ਲੱਖਾਂ ਆਕਾਰਾਂ 'ਤੇ ਅਮਲ ਉਦਯੋਗਿਕ ਰੇ ਟ੍ਰੇਸਰਾਂ ਨਾਲ ਮੁਕਾਬਲਾ ਕਰਦਾ ਹੈ (ਮੁੱਢਲਾ ਨਤੀਜਾ)।

### AnTT

- AnTT ਲਾਇਬ੍ਰੇਰੀ ਵਜੋਂ [Lean ਦੀ ਲਗਭਗ ਪੂਰੀ Mathlib](../../antt/mathlib/README.md): 230,000 ਤੋਂ ਵੱਧ ਥਿਊਰਮ, ਅਨੁਵਾਦ ਅਤੇ ਜਾਂਚੇ ਹੋਏ।
- Levent Alpöge ਅਤੇ Claude ਦੇ ਸਬੂਤ 'ਤੇ ਆਧਾਰਿਤ [ਆਮ ਰੀਮਾਨ ਪਰਿਕਲਪਨਾ ਦਾ Lean ਸਬੂਤ](../../antt/mathlib/README.md), 1.4 GB AnTT ਪਰੂਫ਼ ਟਰਮਾਂ ਵਿੱਚ ਬਦਲ ਕੇ ਜਾਂਚਿਆ। ਤੁਹਾਡੇ Rattle ਪ੍ਰੋਗਰਾਮ ਜਾਂਚਣ ਵਾਲਾ ਉਹੀ ਚੈੱਕਰ ਖੋਜ ਗਣਿਤ ਤੱਕ ਵਧਦਾ ਹੈ। ਧਿਆਨ ਦਿਓ ਕਿ ਇਸ ਸਬੂਤ ਦੀ ਅਜੇ ਹਮਰੁਤਬਾ ਸਮੀਖਿਆ ਨਹੀਂ ਹੋਈ।

### x86 ਪ੍ਰੋਸੈਸਰ ਦਾ ਰਸਮੀ ਮਾਡਲ

- [ਮਾਡਲ ਵਿੱਚ Linux ਬੂਟ ਹੁੰਦਾ ਹੈ](../../x86-model/x86-examples/README.md), ਰੀਸੈੱਟ ਤੋਂ shell ਤੱਕ, ਚਾਰ ਪ੍ਰੋਸੈਸਰਾਂ 'ਤੇ। ਇਹ ਵਰਚੁਅਲ ਮਸ਼ੀਨ ਵਿੱਚ ਦੂਜਾ Linux ਵੀ ਬੂਟ ਕਰ ਸਕਦਾ ਹੈ। ਮਾਡਲ (Lean ਵਿੱਚ) ਚਲਾਉਣਯੋਗ ਹੈ ਅਤੇ ਅਸਲ kernel ਲਈ ਕਾਫ਼ੀ ਮੁਕੰਮਲ।
- [ਪੂਰੀਆਂ ਯੂਜ਼ਰ ਐਪਲੀਕੇਸ਼ਨਾਂ ਚੱਲਦੀਆਂ ਹਨ](../../x86-model/x86-examples/README.md), ਜਿਵੇਂ GCC, Python, JIT ਵਾਲਾ Java, nginx ਅਤੇ Doom। Lean ਵੀ ਮਾਡਲ ਵਿੱਚ ਚੱਲਦਾ ਹੈ ਅਤੇ ਉਸ ਵਿੱਚ ਚੱਲਦਿਆਂ ਮਾਡਲ ਬਾਰੇ ਸਬੂਤ ਜਾਂਚਦਾ ਹੈ।
- Rattle ਰੂਪ ਦੇ ਨਾਲ, [Lean ਵਿੱਚ ਇੱਕ ਛੋਟੀ ਐਕਸਪ੍ਰੈਸ਼ਨ ਭਾਸ਼ਾ ਦਾ ਜਾਂਚਿਆ ਕੰਪਾਈਲਰ](../../x86-model/x86-demo/README.md) ਦਿਖਾਉਂਦਾ ਹੈ ਕਿ ਮਾਡਲ 'ਤੇ ਪ੍ਰੋਗਰਾਮ ਕਿਵੇਂ ਸਾਬਤ ਕਰੀਏ।

## ਸ਼ੁਰੂਆਤ

- Rattle ਪ੍ਰੋਗਰਾਮ ਲਿਖਣ ਲਈ [ਕੰਪਾਈਲਰ ਬਿਲਡ ਕਰੋ](../../rattle/README.md#building-from-source) ਅਤੇ [ਗਾਈਡ](../../rattle/docs/GUIDE.md) ਪੜ੍ਹੋ।
- AnTT ਸਿੱਖਣ ਲਈ [ਟਿਊਟੋਰੀਅਲ](../../antt/docs/primer.md) ਪੜ੍ਹੋ।
- AI ਮਾਡਲ ਨਾਲ ਕੰਮ ਕਰਨ ਲਈ ਉਸ ਨੂੰ [skills](../../skills) ਦਿਓ। ਉਹ Agent Skills ਫ਼ਾਰਮੈਟ ਵਿੱਚ ਹਨ, ਇਸ ਲਈ ਆਪਣੇ ਸੰਦ ਦੇ skills ਫ਼ੋਲਡਰ ਵਿੱਚ ਕਾਪੀ ਕਰ ਸਕਦੇ ਹੋ।
- x86 ਪ੍ਰੋਸੈਸਰ ਮਾਡਲ ਵਿੱਚ binary ਚਲਾਉਣ ਲਈ [ਬਿਲਡ ਗਾਈਡ](../../x86-model/README.md#building) ਅਪਣਾਓ ਅਤੇ [ਮਿਸਾਲ ਐਪਲੀਕੇਸ਼ਨਾਂ](../../x86-model/x86-examples/README.md) ਵੇਖੋ।

## ਸੁਰੱਖਿਆ ਗੱਲਾਂ

[ਥ੍ਰੈੱਟ ਮਾਡਲ](../../rattle/docs/THREAT_MODEL.md) ਭਰੋਸਾ ਆਧਾਰ ਅਤੇ ਜਾਣੇ ਖੱਪੇ ਦਰਜ ਕਰਦਾ ਹੈ। [AnTT README](../../antt/README.md#trusted-base) ਚੈੱਕਰ ਦਾ ਭਰੋਸਾ ਆਧਾਰ ਬਿਆਨ ਕਰਦਾ ਹੈ।

- AnTT ਅਤੇ Rattle ਵਿੱਚ ਜਾਣੇ ਬੱਗ ਹਨ ਅਤੇ ਹੋਰ ਵੀ ਹੋ ਸਕਦੇ ਹਨ। ਦੋਵਾਂ ਨੂੰ ਪ੍ਰੋਡਕਸ਼ਨ ਵਿੱਚ ਨਾ ਵਰਤੋ।
- Rattle ਬੂਟਸਟ੍ਰੈਪ ਟੂਲਚੇਨ AnTT 'ਤੇ ਨਿਰਭਰ ਹੈ, ਅਤੇ AnTT ਜਾਂਚਿਆ ਨਹੀਂ ਤੇ ਉਹੀ Rust ਟੂਲਚੇਨ ਵਰਤਦਾ ਹੈ। Rattle ਕੰਪਾਈਲਰ ਬਾਰੇ ਥਿਊਰਮ `rattle` ਐਗਜ਼ੀਕਿਊਟੇਬਲ 'ਤੇ ਹੂਬਹੂ ਲਾਗੂ ਨਹੀਂ ਹੁੰਦੇ, ਕਿਉਂਕਿ ਉਹ AnTT ਅਤੇ musl ਨੂੰ ਸਟੈਟਿਕ ਲਿੰਕ ਕਰਦਾ ਹੈ।
- ਸਾਡੇ ਸਬੂਤ x86 ਅਤੇ Linux ਦੇ ਮਾਡਲ 'ਤੇ ਰੁਕਦੇ ਹਨ; ਅਸਲ ਨਾਲ ਉਸ ਦਾ ਮੇਲ ਪਰਖਿਆ ਹੈ, ਸਾਬਤ ਨਹੀਂ। ਮਾਡਲ ਵਾਤਾਵਰਨ ਬਾਰੇ ਮੰਨਤਾਂ ਕਰਦਾ ਹੈ ਜਿਨ੍ਹਾਂ ਨੂੰ ਚੱਲਣ ਵੇਲੇ ਕੁਝ ਨਹੀਂ ਜਾਂਚਦਾ। ਮਿਸਾਲ ਲਈ, ਉਹ ਮੰਨਦਾ ਹੈ ਕਿ ਪ੍ਰੋਸੈਸਰ ਅਤੇ kernel ਵਿੱਚ ਬੱਗ ਨਹੀਂ, ਕੋਈ ਡੀਬੱਗਰ ਜੁੜਿਆ ਨਹੀਂ ਅਤੇ ਕੋਈ (ਪ੍ਰੋਗਰਾਮ ਸਮੇਤ) `/proc` ਰਾਹੀਂ ਉਸ ਦੀ ਮੈਮਰੀ ਵਿੱਚ ਨਹੀਂ ਲਿਖਦਾ। [ਥ੍ਰੈੱਟ ਮਾਡਲ ਸਾਰ](../../rattle/docs/THREAT_MODEL.md#the-machine) ਅਤੇ [Linux](../../x86-model/x86-user/docs/CLAIM.md) ਤੇ [ਪ੍ਰੋਸੈਸਰ](../../x86-model/x86/docs/CLAIM.md) ਦੀਆਂ ਪੂਰੀਆਂ ਮੰਨਤ ਸੂਚੀਆਂ ਵੇਖੋ।
- ਜਾਂਚ ਵੈਰੀ ਬਿਲਡ ਫ਼ਾਈਲ ਜਾਂ ਜ਼ਹਿਰੀਲੀ ਕੈਸ਼ ਤੋਂ ਨਹੀਂ ਬਚਾਉਂਦੀ। ਜਿਨ੍ਹਾਂ ਲੋਕਾਂ ਜਾਂ ਕੰਮਾਂ 'ਤੇ ਭਰੋਸਾ ਨਹੀਂ, ਉਨ੍ਹਾਂ ਨਾਲ AnTT ਜਾਂ Bazel ਕੈਸ਼ ਸਾਂਝੀ ਨਾ ਕਰੋ।
- ਸਬੂਤਾਂ ਤੋਂ ਬਿਨਾਂ ਬਣੇ ਪ੍ਰੋਗਰਾਮਾਂ ਬਾਰੇ Rattle ਕੋਈ ਗਰੰਟੀ ਨਹੀਂ ਦਿੰਦਾ।
- `tools` ਅਤੇ `tests` ਫ਼ੋਲਡਰਾਂ ਦੀਆਂ ਸਕ੍ਰਿਪਟਾਂ ਸਿਰਫ਼ ਭਰੋਸੇਯੋਗ ਇਨਪੁੱਟ ਲਈ ਹਨ।

## ਖੁੱਲ੍ਹੇ ਸਵਾਲ

- **ਇਫ਼ੈਕਟ**: ਇਕਰਾਰ ਦੱਸ ਸਕਦਾ ਹੈ ਕਿ ਫੰਕਸ਼ਨ ਕਿਹੜੀਆਂ ਸਿਸਟਮ ਕਾਲਾਂ ਕਰਦਾ ਹੈ, panic ਕਰ ਸਕਦਾ ਹੈ ਜਾਂ ਸ਼ਾਇਦ ਖ਼ਤਮ ਨਾ ਹੋਵੇ, ਪਰ ਹਰ ਕਥਨ ਦਾ ਵੱਖਰਾ ਪ੍ਰਬੰਧ ਹੈ। ਕੀ ਭਾਸ਼ਾ ਦਾ ਇਫ਼ੈਕਟ ਸਿਸਟਮ ਇਨ੍ਹਾਂ ਨੂੰ ਇੱਕ ਕਰ ਸਕਦਾ ਹੈ?
- **ਇਕਰਾਰਾਂ ਦੀ ਪੜ੍ਹਨਯੋਗਤਾ**: AnTT ਨਾ ਜਾਣਨ ਵਾਲਿਆਂ ਲਈ ਇਕਰਾਰ ਪੜ੍ਹਨਯੋਗ ਕਿਵੇਂ ਬਣਨ? ਰਸਮੀ ਤਰੀਕਿਆਂ ਦੇ ਅਪਣਾਉਣ ਲਈ “ਕਾਮਯਾਬੀ ਬਟਨ” ਕਿਵੇਂ ਘੜੀਏ?
- **stack ਅਤੇ heap ਓਵਰਫ਼ਲੋ ਕਰੈਸ਼ ਨਾ ਹੋਣ ਦਾ ਸਬੂਤ**: Rattle ਦਾ ਸਿਮੈਂਟਿਕਸ ਓਵਰਫ਼ਲੋ ਮਾਡਲ ਕਰਦਾ ਹੈ, ਅਜੇ ਰੱਦ ਨਹੀਂ ਕਰਦਾ। ਇਕਰਾਰਾਂ ਵਿੱਚ, ਆਪਟੀਮਾਈਜ਼ਿੰਗ ਬੈਕਐਂਡ ਤੱਕ, ਸਰੋਤ ਹੱਦਾਂ ਕਿਹੋ ਜਿਹੀਆਂ ਹੋਣ?
- **ਲਾਈਵਨੈੱਸ ਅਤੇ ਸਥਿਰ ਸਮਾਂ ਸਾਬਤ ਕਰਨਾ**: ਖ਼ਤਮ ਹੋਣਾ ਸਾਬਤ ਹੋ ਸਕਦਾ ਹੈ, ਲਾਈਵਨੈੱਸ ਜਾਂ ਟਾਈਮਿੰਗ ਤੇ ਸਾਈਡ ਚੈਨਲ ਸੁਰੱਖਿਆ ਗੁਣ ਨਹੀਂ।
- **FFI ਸਾਬਤ ਕਰਨਾ**: C ਨੂੰ ਕਾਲਾਂ ਨੂੰ axiom ਵਜੋਂ ਐਲਾਨੇ ਇਕਰਾਰ ਮਿਲਦੇ ਹਨ, ਅਤੇ ਬਣੇ ਐਗਜ਼ੀਕਿਊਟੇਬਲ ਨੂੰ ਕੋਈ ਥਿਊਰਮ ਨਹੀਂ ਢੱਕਦਾ। ਕੀ ਭਾਸ਼ਾਵਾਂ ਵਿਚਕਾਰ ਥਿਊਰਮ ਸੌਖੇ ਜੋੜੇ ਜਾ ਸਕਦੇ ਹਨ?
- **kernel ਵਿਕਾਸ ਲਈ Rattle**: ਉੱਚ ਭਰੋਸੇ ਵਾਲੇ kernel ਲਈ Rattle ਢੁਕਵਾਂ ਹੈ, ਪਰ ਫ੍ਰੀਸਟੈਂਡਿੰਗ ਟਾਰਗੇਟ, ਹਾਰਡਵੇਅਰ ਮਾਡਲ ਅਤੇ ਕਾਲਿੰਗ ਕਨਵੈਨਸ਼ਨ ਤੋਂ ਹਟਵੇਂ assembly ਸਟੱਬ ਚਾਹੀਦੇ ਹਨ।
- **ਹੋਰ ਟਾਰਗੇਟ**: ਕਈ ਆਰਕੀਟੈਕਚਰਾਂ ਅਤੇ ਓਪਰੇਟਿੰਗ ਸਿਸਟਮਾਂ ਲਈ ਲਾਇਬ੍ਰੇਰੀ crates ਕਿਵੇਂ ਸਾਬਤ ਕਰੀਏ? ਅਜੇ ਸਿਰਫ਼ glibc ਤੋਂ ਬਿਨਾਂ x86-64 Linux।
- **ਜਾਂਚ ਵਧਾਉਣੀ**: ਅੱਜ Rattle ਇੱਕ Linux ਯੂਜ਼ਰ ਪ੍ਰੋਸੈਸ ਜਾਂਚਦਾ ਹੈ। ਵੱਡੇ ਵੰਡੇ ਸਿਸਟਮਾਂ ਬਾਰੇ ਥਿਊਰਮਾਂ ਤੱਕ ਕਿਵੇਂ ਵਧੀਏ?
- **ਕਦਮ-ਦਰ-ਕਦਮ ਅਪਣਾਉਣਾ**: ਮੌਜੂਦਾ Rust crate ਗ੍ਰਾਫ਼ ਵਿੱਚ ਅਤੇ JavaScript, JVM, .NET ਵਰਗੇ ਹੋਰ ਈਕੋਸਿਸਟਮਾਂ ਤੋਂ Rattle ਨੂੰ ਹੌਲੀ-ਹੌਲੀ ਲਿਆਉਣਾ ਸੌਖਾ ਕਿਵੇਂ ਕਰੀਏ?
- **ਟੂਲਚੇਨ ਅਤੇ ਪੈਕੇਜ ਪ੍ਰਬੰਧ**: ਅੱਜ Rattle Bazel ਨਾਲ ਚੱਲਦੇ monorepo ਵਰਗੇ ਢਾਂਚੇ ਨੂੰ ਮੰਨ ਕੇ ਚੱਲਦਾ ਹੈ ਅਤੇ ਕੋਈ ਪੈਕੇਜ ਰਜਿਸਟਰੀ ਨਹੀਂ ਦਿੰਦਾ।

## ਮਾਣ-ਪਛਾਣ

Rattle ਪ੍ਰੋਗਰਾਮਿੰਗ ਭਾਸ਼ਾ ਭਾਈਚਾਰੇ ਦੇ ਦਹਾਕਿਆਂ ਦੇ ਕੰਮ 'ਤੇ ਖੜ੍ਹਾ ਹੈ। ਅਸੀਂ ਖ਼ਾਸ ਕਰਕੇ ਇਨ੍ਹਾਂ ਦੇ ਰਿਣੀ ਹਾਂ:

- **Rust**: Rattle ਦਾ ਸਿੰਟੈਕਸ, ਟਾਈਪ ਸਿਸਟਮ, MIR ਅਤੇ ਸਟੈਂਡਰਡ ਲਾਇਬ੍ਰੇਰੀ Rust ਨੂੰ, ਅਤੇ ਸਾਡਾ ਬੌਰੋ ਚੈੱਕਰ Polonius ਨੂੰ ਅਪਣਾਉਂਦੇ ਹਨ। ਸਾਡਾ pinning ਡਿਜ਼ਾਈਨ withoutboats ਦੇ ਲੇਖਾਂ, ਖ਼ਾਸ ਕਰਕੇ Pinned Places (withoutboats, 2024) 'ਤੇ ਆਧਾਰਿਤ ਹੈ।
- **RustBelt ਅਤੇ ਉਸ ਦੇ ਵਾਰਸ**: ਸਾਡਾ ਪ੍ਰੋਗਰਾਮ ਲੌਜਿਕ Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) ਤੇ ਉਸ ਦੇ ਵਿਸਤਾਰ (Gäher et al., OOPSLA 2026), ਅਤੇ Nola (Matsushita et al., PLDI 2025) 'ਤੇ ਬਣਿਆ ਹੈ।
- **ਸਿਮੈਂਟਿਕਸ**: MIR ਸਿਮੈਂਟਿਕਸ MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) ਅਤੇ VIP (Lepigre et al., POPL 2022) ਤੋਂ ਲੈਂਦਾ ਹੈ।
- **ਖ਼ਤਮ ਹੋਣਾ ਅਤੇ ਡੈੱਡਲਾਕ ਤੋਂ ਮੁਕਤੀ**: ਅਸੀਂ Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) ਅਤੇ Ghost Signals (Reinhard et al., CAV 2021) ਨੂੰ ਅਪਣਾਉਂਦੇ ਹਾਂ।
- **ਜਾਂਚੀ ਕੰਪਾਈਲੇਸ਼ਨ**: ਸਾਡੇ ਬੈਕਐਂਡ ਸਬੂਤ CompCert (Leroy, CACM 2009), Concurrent CompCert (Cuellar et al., Princeton TR 2020) ਦੀਆਂ ਲਿਖਤਾਂ ਅਤੇ Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022) ਨੂੰ ਅਪਣਾਉਂਦੇ ਹਨ।
- **ਕੰਪਾਈਲਰ ਅਤੇ ਰਨਟਾਈਮ**: ਅਸੀਂ generics ਦਾ ਤਰੀਕਾ Swift ਤੋਂ, ਕਈ ਆਪਟੀਮਾਈਜ਼ੇਸ਼ਨ LLVM ਤੋਂ, ਡਾਟਾ-ਕੇਂਦਰਿਤ ਕੰਪਾਈਲਰ ਡਿਜ਼ਾਈਨ Zig ਤੋਂ, ਅਤੇ ਅਲੋਕੇਟਰ ਡਿਜ਼ਾਈਨ Mimalloc (Leijen et al., APLAS 2019) ਤੋਂ ਲਿਆ।
- **ਟਾਈਪ ਥਿਊਰੀ**: AnTT ਉੱਚ ਇੰਡਕਟਿਵ ਟਾਈਪਾਂ (Cavallo et al., POPL 2019) ਸਮੇਤ Cartesian cubical ਟਾਈਪ ਥਿਊਰੀ (Angiuli et al., MSCS 2021) ਲਾਗੂ ਕਰਦਾ ਹੈ। ਇਹ cooltt, redtt, Agda, ਅਤੇ András Kovács ਦੇ cctt ਤੇ smalltt ਤੋਂ ਲੈਂਦਾ ਹੈ; ਇਸ ਦੀ ਲਾਇਬ੍ਰੇਰੀ Lean ਅਤੇ Mathlib ਨੂੰ ਅਪਣਾਉਂਦੀ ਹੈ।
- **ਪ੍ਰੋਸੈਸਰ ਅਤੇ ਮੈਮਰੀ ਮਾਡਲ**: ਅਸੀਂ x86 ਪ੍ਰੋਸੈਸਰ ਬਿਆਨ ਕਰਨ ਵਾਲਾ ਮਿਆਰੀ ਨੌਨ-ਡਿਟਰਮਿਨਿਸਟਿਕ ਓਪਰੇਸ਼ਨਲ ਸਿਮੈਂਟਿਕਸ ਲਾਗੂ ਕਰਦੇ ਹਾਂ। ਇੰਸਟ੍ਰਕਸ਼ਨ ਸਿਮੈਂਟਿਕਸ Intel ਤੇ AMD ਮੈਨੂਅਲਾਂ ਅਤੇ ਵੇਖੇ ਤਜਰਬਾ ਡਾਟਾ ਦੇ ਮੇਲ ਤੋਂ ਹੈ, Stratified Synthesis (Heule et al., PLDI 2016) ਵਾਂਗ। ਅਸੀਂ x86-TSO ਮੈਮਰੀ ਮਾਡਲ (Sewell et al., CACM 2010) ਲਾਗੂ ਕਰਦੇ ਹਾਂ।

ਪੂਰੀਆਂ ਸੂਚੀਆਂ [Rattle ਸਬੰਧਿਤ ਕੰਮ](../../rattle/RELATED_WORK.md), [AnTT ਹਵਾਲੇ](../../antt/docs/sources.md) ਅਤੇ [ਸੂਚਨਾਵਾਂ](../../NOTICE) ਵਿੱਚ ਹਨ।

## ਧੰਨਵਾਦ

Open Rattle ਦੇ ਸਹਿਯੋਗ ਲਈ [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) ਅਤੇ [Latchkey](https://latchkey.dev) ਦਾ ਧੰਨਵਾਦ।

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## ਲਾਇਸੰਸ

Copyright 2026 Anthropic PBC

ਜਿੱਥੇ `NOTICE` ਜਾਂ ਡਾਇਰੈਕਟਰੀ ਦੀ ਲਾਇਸੰਸ ਫ਼ਾਈਲ ਹੋਰ ਨਾ ਕਹੇ, ਕੋਡ [Apache 2.0 ਲਾਇਸੰਸ](../../LICENSE) ਹੇਠ ਹੈ। [`NOTICE`](../../NOTICE) ਤੀਜੀ ਧਿਰ ਦੇ ਕੰਮ ਦੀਆਂ ਸੂਚਨਾਵਾਂ ਦਿੰਦਾ ਹੈ।
