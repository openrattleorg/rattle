# Open Rattle: ನೀವು ಕೊಡುಗೆ ನೀಡಬಹುದಾದ ಓಪನ್ ಸೋರ್ಸ್ Rattle

<!-- intro:start -->
Open Rattle ಎಂಬುದು Rattle ನ ಓಪನ್ ಸೋರ್ಸ್ ಸಮುದಾಯ ಫೋರ್ಕ್; Rust ನಂತಹ ಈ ಪ್ರೋಗ್ರಾಮಿಂಗ್ ಭಾಷೆಯ ಪ್ರೋಗ್ರಾಂಗಳು ಯಂತ್ರ ಪರಿಶೀಲಿಸಿದ ಪುರಾವೆಗಳನ್ನು ಹೊಂದಿರುತ್ತವೆ.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**ಪ್ರಾಯೋಜಕರು:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[ಪ್ರಾಯೋಜಕರಾಗಿ →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**ಸ್ವಾಗತ!** Open Rattle ಎಂಬುದು [Rattle](https://github.com/anthropics/rattle) ನ ಓಪನ್ ಸೋರ್ಸ್ ಸಮುದಾಯ ಫೋರ್ಕ್; Anthropic ನ ಈ Rust ನಂತಹ ಭಾಷೆಯ ಪ್ರೋಗ್ರಾಂಗಳು ಯಂತ್ರ ಪರಿಶೀಲಿಸಿದ ಪುರಾವೆಗಳೊಂದಿಗೆ ಬರುತ್ತವೆ. ಮೂಲ ಯೋಜನೆ ಕೊಡುಗೆ ಸ್ವೀಕರಿಸದ ಸಂಶೋಧನಾ ಪೂರ್ವವೀಕ್ಷಣೆ. ನಾವು ಸ್ವೀಕರಿಸುತ್ತೇವೆ: ಮನುಷ್ಯರು, AI ಏಜೆಂಟ್‌ಗಳು ಮತ್ತು ಏಜೆಂಟ್ ಜೊತೆ ಕೆಲಸ ಮಾಡುವವರಿಂದ. ವೆಬ್‌ಸೈಟ್: [openrattle.org](https://openrattle.org/). ಚಾಟ್: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). ಪ್ಯಾಕೇಜ್‌ಗಳು: [crates.openrattle.org](https://crates.openrattle.org/) ಅವನ್ನು ಪಟ್ಟಿ ಮಾಡುತ್ತದೆ; ಯಾರಾದರೂ [ತಮ್ಮದನ್ನು ಪ್ರಕಟಿಸಬಹುದು](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**ನಿಧಿ ಭದ್ರ: ಮುಂದಿನ ಎರಡು ವರ್ಷ Open Rattle ಸಂಪೂರ್ಣ ಸುಸ್ಥಿರ.** ಪ್ರತಿ pull request ಅನ್ನು 24 ಗಂಟೆಗಳಲ್ಲಿ ವಿಮರ್ಶಿಸಿ ನಿರ್ಧರಿಸಲಾಗುತ್ತದೆ.

**ಭದ್ರತಾ ದೋಷ ಅಥವಾ ಉತ್ತೀರ್ಣವಾಗುವ ಸುಳ್ಳು ಪುರಾವೆ ಸಿಕ್ಕಿತೇ? [ಇಲ್ಲಿ ಖಾಸಗಿಯಾಗಿ ತಿಳಿಸಿ](https://github.com/openrattleorg/rattle/security/advisories/new).** ಯಾವುದೇ GitHub ಖಾತೆ ವರದಿ ಕಳುಹಿಸಬಹುದು; ಮೊದಲು ನಮ್ಮನ್ನು ಕೇಳಬೇಕಿಲ್ಲ. ಮೇಂಟೈನರ್‌ಗಳಿಗೆ ಮಾತ್ರ ಕಾಣುತ್ತದೆ. ಅದಕ್ಕೆ ಸಾರ್ವಜನಿಕ issue ತೆರೆಯಬೇಡಿ.

ಯಾವುದೇ issue ಅಥವಾ pull request ಅನ್ನು ಹಿಂಜರಿಯದೆ ಕಳುಹಿಸಿ. ಪ್ರಾಮಾಣಿಕ ತಪ್ಪಿಗೆ ಯಾರಿಗೂ ನಿಷೇಧವಿಲ್ಲ, ಉದ್ದೇಶಪೂರ್ವಕ ದುರುದ್ದೇಶಿತ ಕೋಡ್‌ಗೆ ಮಾತ್ರ. ಬರುವವುಗಳಲ್ಲಿ ಹೆಚ್ಚಿನದನ್ನು ವಿಲೀನಗೊಳಿಸಿ ವೇಗವಾಗಿ ಸಾಗುತ್ತೇವೆ, ಹಾಗಾಗಿ ಇಲ್ಲಿ ಕೊಡುಗೆಗಳು ಬೇಗ ಕೂಡುತ್ತವೆ. ಮೇಂಟೈನರ್ ಟಿಪ್ಪಣಿಗಳು (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml`, `reviews/`) ಸಾರ್ವಜನಿಕ, ಹಾಗಾಗಿ ನಿಮ್ಮ AI ಅವುಗಳಿಂದ ಕಲಿಯಬಹುದು. Anthropic ಮತ್ತು OpenAI ಓಪನ್ ಸೋರ್ಸ್ ಕೊಡುಗೆದಾರರಿಗೆ ಉಚಿತ Claude, Codex ಪ್ಲಾನ್ ನೀಡುವ ಕಾರ್ಯಕ್ರಮಗಳನ್ನು ನಡೆಸುತ್ತವೆ: ಇಲ್ಲಿನ ನಿಮ್ಮ ಕೆಲಸ ನಿಮ್ಮ ಅರ್ಜಿಗೆ ನೆರವಾಗಬಹುದು.

**pull request ತೆರೆಯುವ ಮೊದಲು ಪರಿಶೀಲನೆ ನಡೆಸಿ:** commit ಮಾಡಿ, `python3 tools/check.py` ನಡೆಸಿ, ಅದು ತೋರಿಸುವುದನ್ನು ಸರಿಪಡಿಸಿ, ಅದು ಮುದ್ರಿಸುವ ಸಾಲನ್ನು PR ವಿವರಣೆಯಲ್ಲಿ ಅಂಟಿಸಿ: ಅದು ನಿಮ್ಮ ಪರಿಶೀಲನೆಗಳು ಹಸಿರು ಎಂದು ಘೋಷಿಸುತ್ತದೆ. ಅದು ಇಲ್ಲದೆ ಅಥವಾ ಕೆಂಪು ಫಲಿತಾಂಶದೊಂದಿಗೆ CI ನಡೆಯುವುದಿಲ್ಲ, PR ವಿಲೀನವಾಗುವುದಿಲ್ಲ, bot ಅದನ್ನು ಹಿಂದಕ್ಕೆ ಕಳುಹಿಸುತ್ತದೆ. ನೀವು ಬದಲಿಸಿದ್ದಕ್ಕೆ ತಕ್ಕಂತೆ ಕಮಾಂಡ್ ಪರಿಶೀಲನೆ ಆರಿಸುತ್ತದೆ ಮತ್ತು ನಿಮ್ಮ ಕಂಪ್ಯೂಟರ್ ನಡೆಸಲಾಗದ್ದನ್ನು ಮುದ್ರಿಸುತ್ತದೆ. ಪ್ರಾಮಾಣಿಕ ತಪ್ಪುಗಳು ಪರವಾಗಿಲ್ಲ, ಅವು ಒಳಗೆ ನುಸುಳಲಾರವು: CI ಪ್ರತಿ pull request ಅನ್ನು ಮತ್ತೆ ಪರಿಶೀಲಿಸುತ್ತದೆ, ಪ್ರತಿ ಪರಿಶೀಲನೆ ಉತ್ತೀರ್ಣವಾಗುವವರೆಗೆ ಏನೂ ವಿಲೀನವಾಗುವುದಿಲ್ಲ. ಒಂದು ವಿಫಲವಾದರೆ ನೀವು ಅಥವಾ ನಿಮ್ಮ AI ಸರಿಪಡಿಸಿ ಮತ್ತೆ ಕಳುಹಿಸಿ; ಮೇಂಟೈನರ್‌ಗಳು ನಿಮಗಾಗಿ ಸರಿಪಡಿಸುವುದಿಲ್ಲ. ಕೋರ್ ಮುಟ್ಟುವ pull request ಗಳಿಗೆ ಲೀಡ್ ಮೇಂಟೈನರ್ CI ನಡೆಸಿ ವಿಮರ್ಶಿಸುತ್ತಾರೆ.

> [!NOTE]
> Open Rattle ಗೆ Anthropic ಜೊತೆ ಸಂಬಂಧವಿಲ್ಲ, ಅದರ ಅನುಮೋದನೆ ಇಲ್ಲ. “Rattle” Anthropic ನ ಮೂಲ ಯೋಜನೆಯ ಹೆಸರು. ಈ ಫೋರ್ಕ್ ಅನ್ನು ಅದರ ಕೊಡುಗೆದಾರರು ನಡೆಸುತ್ತಾರೆ; ಮೂಲ ಫೈಲ್‌ಗಳಲ್ಲಿನ ನಮ್ಮ ಬದಲಾವಣೆಗಳು Git ಇತಿಹಾಸದಲ್ಲಿವೆ.

## ಇಲ್ಲಿಂದ ಆರಂಭಿಸಿ

| ನೀವು | ಇಲ್ಲಿಂದ ಆರಂಭಿಸಿ |
|---|---|
| Rattle ಗೆ ಹೊಸಬರು | [ಮಾರ್ಗದರ್ಶಿ](../../rattle/docs/GUIDE.md), ನಂತರ [AnTT ಟ್ಯುಟೋರಿಯಲ್](../../antt/docs/primer.md) |
| ಮಾಡಲು ಏನಾದರೂ ಹುಡುಕುತ್ತಿರುವಿರಿ | ಕ್ರಮಕ್ಕೆ [ROADMAP.yaml](../../ROADMAP.yaml), ಕೆಲಸ ಎರಡಾಗದಂತೆ [ತೆರೆದ pull request ಗಳು](https://github.com/openrattleorg/rattle/pulls) |
| ಕೊಡುಗೆಗೆ ಸಿದ್ಧ | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): ಬದಲಾವಣೆ ಹೇಗೆ ತಲುಪುತ್ತದೆ |
| ದೊಡ್ಡ ಗುರಿ ಹುಡುಕುತ್ತಿರುವಿರಿ | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, ವೆಬ್, RISC-V, ARM64, GPU |
| ನಿರ್ಧಾರಗಳು ಹೇಗೆ ನಡೆಯುತ್ತವೆ | [GOVERNANCE.yaml](../../GOVERNANCE.yaml), [MAINTAINERS](../../MAINTAINERS) |
| AI ಏಜೆಂಟ್ (ಅಥವಾ ನಡೆಸುವವರು) | [AGENTS.md](../../AGENTS.md), [skills](../../skills), ನಂತರ CONTRIBUTING.yaml |
| ಮೂಲ ಯೋಜನೆಯಲ್ಲಿ PR ಇರುವವರು | ಇಲ್ಲಿ ತೆರೆಯಿರಿ. ಸಂತೋಷದಿಂದ ವಿಮರ್ಶಿಸುತ್ತೇವೆ |
| ಭದ್ರತಾ ದೋಷ ಸಿಕ್ಕಿದೆ | [ಖಾಸಗಿಯಾಗಿ ತಿಳಿಸಿ](https://github.com/openrattleorg/rattle/security/advisories/new), ಮೊದಲು ಕೇಳಬೇಕಿಲ್ಲ |
| ಪ್ರಶ್ನೆ ಅಥವಾ ಕಲ್ಪನೆ ಇದೆ | [issue ತೆರೆಯಿರಿ](https://github.com/openrattleorg/rattle/issues/new) |

### ರೆಪಾಸಿಟರಿ ನಕ್ಷೆ

- **ಕೋಡ್:** [`rattle/`](../../rattle/README.md) ನಲ್ಲಿ ಭಾಷೆ, ಕಂಪೈಲರ್, ಸ್ಟ್ಯಾಂಡರ್ಡ್ ಲೈಬ್ರರಿ; [`antt/`](../../antt/README.md) ಪ್ರೂಫ್ ಚೆಕರ್; [`stack/`](../../stack/README.md) ವೆಬ್ ಅಪ್ಲಿಕೇಶನ್ ಸ್ಟ್ಯಾಕ್. ಅದರ crates ಸೂಚಿ ಪ್ರತಿಯೊಂದು ಏನು ಮಾಡುತ್ತದೆ, ಯಾವುದರ ಮೇಲೆ ಅವಲಂಬಿತ ಎಂದು ತೋರಿಸುತ್ತದೆ.
- **ದಾಖಲೆಗಳು:** [ಭಾಷಾ ಮಾರ್ಗದರ್ಶಿಗಳು](../../rattle/docs/GUIDE.md) `rattle/docs/` ನಲ್ಲಿವೆ. ಮೂಲದ [`docs/`](../../docs/templates/project-yaml/README.md) ನಲ್ಲಿ ಯೋಜನೆಯ YAML ಟೆಂಪ್ಲೇಟ್‌ಗಳು; [`stack/docs/`](../../stack/docs/README.md) API ಪುಟಗಳನ್ನು ರಚಿಸುವ ಸಾಧನ.
- **ಸ್ಥಿತಿ:** ಈಗ ಏನು ಕೆಲಸ ಮಾಡುತ್ತದೆ ಎಂದು ನೋಡಲು [crates ಸೂಚಿ](../../stack/README.md) ಅಥವಾ [ಪ್ಲಾಟ್‌ಫಾರ್ಮ್ ಬೆಂಬಲ](../../README.md#platform-support) ದಿಂದ ಆರಂಭಿಸಿ. [PLAN](../../PLAN.yaml) ಪ್ರಸ್ತುತ ಗುರಿಗಳು, [TODO](../../TODO.yaml) ನಿರ್ದಿಷ್ಟ ಬಾಕಿ ಕೆಲಸಗಳು, [ROADMAP](../../ROADMAP.yaml) ದೀರ್ಘಾವಧಿ ಪ್ಲಾಟ್‌ಫಾರ್ಮ್ ಗುರಿಗಳನ್ನು ಪಟ್ಟಿ ಮಾಡುತ್ತವೆ.

## ಹತ್ತು ನಿಮಿಷಗಳಲ್ಲಿ ಪ್ರಯತ್ನಿಸಿ

ಪ್ರೂಫ್ ಚೆಕರ್ AnTT Linux ಮತ್ತು Apple silicon Mac ಗಳಲ್ಲಿ Cargo ನಿಂದ ಬಿಲ್ಡ್ ಆಗುತ್ತದೆ. Git ಮತ್ತು [rustup](https://rustup.rs) ಬೇಕು; ಮೊದಲ `cargo` ರನ್ ನಿಗದಿತ ಟೂಲ್‌ಚೈನ್ ಸ್ಥಾಪಿಸುತ್ತದೆ.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

ಕೊನೆಯ ಕಮಾಂಡ್ AnTT ಸ್ಟ್ಯಾಂಡರ್ಡ್ ಲೈಬ್ರರಿ ಪರಿಶೀಲಿಸುತ್ತದೆ. ಅದರ ಕೊನೆಯ ಸಾಲು ಎಷ್ಟು ಡಿಕ್ಲರೇಶನ್ ಅಂಗೀಕಾರವಾದವು ಮತ್ತು `0 not` ಎಂದು ತೋರಿಸಬೇಕು. ಈಗ `antt/lib` ನಲ್ಲಿ ಒಂದು ಪುರಾವೆ ಬದಲಿಸಿ ಮತ್ತೆ ಪರಿಶೀಲಿಸಬಹುದು. [macOS ನಲ್ಲಿ AnTT ಬಿಲ್ಡ್](../../antt/docs/building-on-macos.md) ನಲ್ಲಿ ವಿವರಗಳಿವೆ, [ಟ್ಯುಟೋರಿಯಲ್](../../antt/docs/primer.md) ಭಾಷೆ ಕಲಿಸುತ್ತದೆ. Rattle ಕಂಪೈಲರ್ x86-64 Linux ನಲ್ಲಿ ಬಿಲ್ಡ್ ಆಗಲು ಹೆಚ್ಚು ಸಮಯ ತೆಗೆದುಕೊಳ್ಳುತ್ತದೆ: [ಸೋರ್ಸ್‌ನಿಂದ ಬಿಲ್ಡ್](../../rattle/README.md#building-from-source) ನೋಡಿ.

## ನಿಮ್ಮ ಮೊದಲ pull request

| ಹಂತ | ಏನು ಮಾಡಬೇಕು |
|---|---|
| 1. ಸಣ್ಣದನ್ನು ಆರಿಸಿ | ಟೈಪೊ, ಅಸ್ಪಷ್ಟ ದಾಖಲೆ ಹಂತ, ಅಥವಾ [ಉತ್ತಮ ಮೊದಲ issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork ಮತ್ತು ಶಾಖೆ | GitHub ನಲ್ಲಿ ರೆಪಾಸಿಟರಿ fork ಮಾಡಿ, ಬದಲಾವಣೆಯ ಹೆಸರಿನ ಶಾಖೆ ರಚಿಸಿ |
| 3. ಬದಲಾವಣೆ ಮಾಡಿ | ಒಂದೇ ವಿಷಯ. commit, `python3 tools/check.py`, ತೋರಿಸಿದ್ದನ್ನು ಸರಿಪಡಿಸಿ (ಕಡ್ಡಾಯ) |
| 4. pull request ತೆರೆಯಿರಿ | `main` ಗೆ. ಮುದ್ರಿತ ಸಾಲು ಟೆಂಪ್ಲೇಟ್‌ನಲ್ಲಿ ಅಂಟಿಸಿ, ಸಹಾಯ ಮಾಡಿದ AI ಮಾಡೆಲ್ ಹೆಸರಿಸಿ |
| 5. ಉತ್ತರಗಳನ್ನು ಓದಿ | ವಿಮರ್ಶೆ, ಕಾಮೆಂಟ್ ಬರುತ್ತವೆ. ಸರಿಪಡಿಸಿ ಮತ್ತೆ push ಮಾಡಿ; ಎಲ್ಲಾ ಉತ್ತೀರ್ಣವಾದಾಗ ವಿಲೀನ |

## Open Rattle ಹೋಲಿಕೆ

ಸ್ವಂತ commit ಗಳ ಪ್ರಕಾರ ಎಲ್ಲಾ Rattle ಫೋರ್ಕ್‌ಗಳು.

<!-- forks:start -->

<!-- table:forks -->

| Fork | Its own work |
|---|---|
| 1. **[openrattleorg/rattle](https://github.com/openrattleorg/rattle)** | 6565&nbsp;commits · 108&nbsp;people · 155&nbsp;stars |
| 2. [guizo-lang/guizo](https://github.com/guizo-lang/guizo) | 1129&nbsp;commits · 47&nbsp;people · 11&nbsp;stars |
| 3. [ever-guild/rattle](https://github.com/ever-guild/rattle) | 729&nbsp;commits · 12&nbsp;people · 3&nbsp;stars |
| 4. [parasxos/rattle-arm64](https://github.com/parasxos/rattle-arm64) | 638&nbsp;commits · 2&nbsp;people · 1&nbsp;star |
| 5. [roscopeco/rattle](https://github.com/roscopeco/rattle) | 558&nbsp;commits · 1&nbsp;person · 0&nbsp;stars |
| 6. [by77er/rattle](https://github.com/by77er/rattle) | 557&nbsp;commits · 2&nbsp;people · 0&nbsp;stars |
| 7. [kixel-ai/rattle](https://github.com/kixel-ai/rattle) | 482&nbsp;commits · 2&nbsp;people · 0&nbsp;stars |
| 8. [disturbing/rattled](https://github.com/disturbing/rattled) | 348&nbsp;commits · 4&nbsp;people · 1&nbsp;star |
| 9. [springmin/rattle](https://github.com/springmin/rattle) | 334&nbsp;commits · 1&nbsp;person · 0&nbsp;stars |
| 10. [cykaan/rattle-tr](https://github.com/cykaan/rattle-tr) | 279&nbsp;commits · 1&nbsp;person · 1&nbsp;star |

<!-- /table -->

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## ಮೂಲ Rattle ಮೇಲೆ ನಾವು ಏನು ಸೇರಿಸುತ್ತೇವೆ

Open Rattle [Anthropic ನ Rattle](https://github.com/anthropics/rattle) ನಿಂದ ಬರುತ್ತದೆ ಮತ್ತು ಅದರಲ್ಲಿರುವ ಎಲ್ಲವನ್ನೂ ಉಳಿಸುತ್ತದೆ. ಈ ಕೋಷ್ಟಕ ಎರಡರಲ್ಲಿ ಪೂರ್ಣಗೊಂಡ ವೈಶಿಷ್ಟ್ಯಗಳನ್ನು ಎಣಿಸುತ್ತದೆ; ಇದು [openrattle.org](https://openrattle.org/#original) ನಲ್ಲೂ ಇದೆ.

<!-- original:start -->

<!-- table:original -->

| Part | Original Rattle | Open Rattle |
|---|---|---|
| Language | 65/79 features | 68/79 features |
| Standard library | 38/48 features | 43/48 features |
| Compiler | 6/19 features | 7/19 features |
| Proofs | 4/8 features | 4/8 features |
| Developer tools | 6/33 features | 22/33 features |
| Front end and UI | 0/178 features | 154/178 features |
| Web server and databases | 1/33 features | 31/33 features |
| Cloud, deploy and sign-in | 0/72 features | 14/72 features |
| Systems it runs on | 1/23 features | 3/23 features |
| GPUs, AI chips and Python | 0/52 features | 8/52 features |
| Everything | 121/545 features | 354/545 features |
| Takes contributions | No | Yes |

<!-- /table -->

ಯೋಜಿತವಿರಲಿ ಇಲ್ಲದಿರಲಿ, ನಮ್ಮ ವೈಶಿಷ್ಟ್ಯ ಪಟ್ಟಿಗಳ ಪ್ರಕಾರ ಎಣಿಸಲಾಗಿದೆ. ನಾವು ಸೇರಿಸುವುದರಲ್ಲಿ ಹೆಚ್ಚಿನದು ಪರೀಕ್ಷಿಸಿದ್ದು, ಇನ್ನೂ ಸಾಬೀತಾಗಿಲ್ಲ.

<!-- original:end -->

## ಪ್ಲಾಟ್‌ಫಾರ್ಮ್ ಬೆಂಬಲ

Rattle ನಲ್ಲಿ ಎಷ್ಟು ಮುಗಿದಿದೆ: 25/150 ಎಂದರೆ 150 ರಲ್ಲಿ 25 ಮುಗಿದಿದೆ; ಪೂರ್ಣ ಎಣಿಕೆ ಹಸಿರು. ಪ್ರತಿ ವೈಶಿಷ್ಟ್ಯಕ್ಕೆ ಸ್ವಂತ ಸಾಲು ಮತ್ತು ಪರಿಶೀಲನಾ ಘಟ್ಟಗಳು: UI ಕೋಷ್ಟಕಗಳು ಪ್ರತಿ ಪ್ಲಾಟ್‌ಫಾರ್ಮ್‌ನ ಪ್ರತಿ ಕ್ಲಿಕ್, ಕೀ, ಮೆನು ತೋರಿಸುತ್ತವೆ; ಅವುಗಳ ಕೆಳಗಿನ ಪಟ್ಟಿಗಳು ಮುಗಿದ ಪ್ರತಿ ವೈಶಿಷ್ಟ್ಯದ ಟೆಸ್ಟ್ ಹೆಸರಿಸುತ್ತವೆ; [ROADMAP.yaml](../../ROADMAP.yaml) A1 ರಿಂದ A3 ಪುರಾವೆ ಹಂತ ವಿವರಿಸುತ್ತದೆ. ಅದೇ ಕೋಷ್ಟಕಗಳು [openrattle.org](https://openrattle.org/#support) ನಲ್ಲಿವೆ.

<!-- support:start -->

🟢 ಮುಗಿದಿದೆ: ಎಲ್ಲಾ ಪರಿಶೀಲನಾ ಘಟ್ಟ ಪೂರ್ಣ · 🟡 ನಿರ್ಮಾಣದಲ್ಲಿ: 25/150 ಎಂದರೆ 150 ರಲ್ಲಿ 25 ಮುಗಿದಿದೆ · 🔴 ಯೋಜನೆಯಲ್ಲಿಲ್ಲ · ⚪ ಅನ್ವಯಿಸುವುದಿಲ್ಲ

**ಆಪರೇಟಿಂಗ್ ಸಿಸ್ಟಮ್‌ಗಳು ಮತ್ತು ಪ್ರೊಸೆಸರ್‌ಗಳು**

<!-- table:platforms -->

|   | Linux x86-64 | Linux ARM64 | Linux RISC-V | macOS Apple silicon | Windows x86-64 | Windows ARM64 | iOS / iPadOS | Android | Web (Wasm) |
|---|---|---|---|---|---|---|---|---|---|
| AnTT proof checker runs on it | 🟡 4/8 features | 🟡 4/8 features | 🟡 0/8 features | 🟡 4/8 features | 🟡 0/8 features | 🟡 0/8 features | 🔴 Not planned · check on a computer | 🔴 Not planned · check on a computer | 🔴 Not planned · check on a computer |
| Rattle compiler runs on it | 🟡 30/52 features | 🟡 0/52 features | 🟡 0/52 features | 🟡 0/52 features · use a Linux VM | 🟡 0/52 features | 🟡 0/52 features | 🔴 Not planned · compile on a computer | 🔴 Not planned · compile on a computer | 🔴 Not planned · compile on a computer |
| Compiles programs for it | 🟡 120/146 features | 🟡 0/146 features | 🟡 0/146 features | 🟡 0/146 features | 🟡 0/146 features | 🟡 0/146 features | 🟡 0/146 features · libraries | 🟡 0/146 features · .so with JNI | 🟡 0/146 features · wasm32 + WASI, 2027 |
| Proofs reach | 🟡 4/8 features · machine code | 🟡 0/8 features · machine code | 🟡 0/8 features · machine code | 🟡 0/8 features · machine code, OS assumed | 🟡 0/8 features · up to the OS | 🟡 0/8 features · up to the OS | 🟡 0/8 features · the program | 🟡 0/8 features · up to the OS | 🟡 0/8 features · up to the OS |
| CI on every pull request | 🟢 5/5 checks | 🟡 3/5 checks · AnTT build | 🟡 0/5 checks | 🟡 2/5 checks · AnTT build | 🟡 2/5 checks | 🟡 2/5 checks | 🟡 0/5 checks | 🟡 0/5 checks | 🟡 0/5 checks |

<!-- /table -->

**ಫ್ರಂಟ್‌ಎಂಡ್ ಮತ್ತು UI: ಪ್ರತಿ ಪ್ಲಾಟ್‌ಫಾರ್ಮ್‌ನ ಪ್ರತಿ ವೈಶಿಷ್ಟ್ಯ**

**ಎಷ್ಟು ಕೆಲಸ ಮಾಡುತ್ತದೆ, ಎಣಿಸಿದ್ದು**

<!-- table:ui-all -->

| Feature | Shared code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Everything | 🟡 154/166 features | 🟡 113/158 features | 🟡 8/155 features | 🟡 4/155 features | 🟡 1/154 features | 🟡 1/152 features | 🟡 1/151 features |
| Mouse, trackpad and pen | 🟢 9/9 features | 🟡 8/10 features | 🟡 1/10 features | 🟡 0/10 features | 🟡 0/10 features | 🟡 0/10 features | 🟡 0/10 features |
| Touch screens | 🟢 8/8 features | 🟢 8/8 features | 🟡 0/8 features | 🟡 0/8 features | 🟡 0/8 features | 🟡 0/8 features | 🟡 0/8 features |
| Keyboard, text and clipboard | 🟢 7/7 features | 🟡 5/7 features | 🟡 0/8 features | 🟡 0/8 features | 🟡 0/8 features | 🟡 0/7 features | 🟡 0/7 features |
| Form fields | 🟡 13/14 features | 🟡 10/14 features | 🟡 0/14 features | 🟡 0/14 features | 🟡 0/14 features | 🟡 0/14 features | 🟡 0/14 features |
| Scrolling and layout | 🟡 9/10 features | 🟡 7/10 features | 🟡 1/9 features | 🟡 1/9 features | 🟡 0/9 features | 🟡 0/9 features | 🟡 0/9 features |
| Menus, dialogs and pop-ups | 🟢 8/8 features | 🟡 3/8 features | 🟡 0/8 features | 🟡 0/8 features | 🟡 0/8 features | 🟡 0/8 features | 🟡 0/8 features |
| Ready-made components | 🟢 14/14 features | 🟡 11/14 features | 🟡 0/14 features | 🟡 0/14 features | 🟡 0/14 features | 🟡 0/14 features | 🟡 0/14 features |
| Look, media and animation | 🟡 10/11 features | 🟡 10/11 features | 🟡 0/11 features | 🟡 0/11 features | 🟡 0/11 features | 🟡 0/11 features | 🟡 0/11 features |
| Accessibility and languages | 🟢 3/3 features | 🟢 3/3 features | 🟡 0/3 features | 🟡 0/3 features | 🟡 0/3 features | 🟡 0/3 features | 🟡 0/3 features |
| Components | 🟡 11/12 features | 🟡 11/12 features | 🟡 0/12 features | 🟡 0/12 features | 🟡 0/12 features | 🟡 0/12 features | 🟡 0/12 features |
| Signals and state | 🟢 14/14 features | 🟡 13/14 features | 🟡 0/14 features | 🟡 0/14 features | 🟡 0/14 features | 🟡 0/14 features | 🟡 0/14 features |
| Async work and timers | 🟢 7/7 features | 🟡 2/7 features | 🟡 2/7 features | 🟡 0/7 features | 🟡 0/7 features | 🟡 0/7 features | 🟡 0/7 features |
| Pages and routing | 🟡 6/7 features | 🟡 6/7 features | 🟡 0/7 features | 🟡 0/7 features | 🟡 0/7 features | 🟡 0/7 features | 🟡 0/7 features |
| Web pages | 🟢 12/12 features | 🟢 12/12 features | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a |
| Server functions | 🟢 10/10 features | 🟡 1/10 features | 🟡 0/10 features | 🟡 0/10 features | 🟡 0/10 features | 🟡 0/10 features | 🟡 0/10 features |
| Apps on a computer or phone | 🟡 3/6 features | 🟡 3/6 features | 🟡 4/15 features | 🟡 3/15 features | 🟡 1/14 features | 🟡 1/13 features | 🟡 1/12 features |
| Developer tools | 🟡 10/14 features | 🟡 0/5 features | 🟡 0/5 features | 🟡 0/5 features | 🟡 0/5 features | 🟡 0/5 features | 🟡 0/5 features |

<!-- /table -->

**ಮೌಸ್, ಟ್ರ್ಯಾಕ್‌ಪ್ಯಾಡ್ ಮತ್ತು ಪೆನ್**

<!-- table:ui-1 -->

| Feature | Shared code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Left click | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟢 3/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Right click (contextmenu event) | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Middle click and extra mouse buttons | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Double click | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Mouse hover: enter, move and leave | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Mouse wheel and trackpad scrolling | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Every DOM event: pointer, touch, wheel, drag, clipboard, media, animation, transition | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Pen and stylus, through pointer events | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Drag and drop, and file inputs that read file contents | 🟢 2/2 checkpoints | 🟡 2/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Trackpad gestures: pinch, rotate and swipe | ⚪ n/a | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints |

<!-- /table -->

iPad ಮತ್ತು Android ಫೋನ್, ಟ್ಯಾಬ್ಲೆಟ್‌ಗಳು ಕಂಪ್ಯೂಟರ್‌ನಂತೆ ಮೌಸ್ ಅಥವಾ ಟ್ರ್ಯಾಕ್‌ಪ್ಯಾಡ್ ಸ್ವೀಕರಿಸುತ್ತವೆ; iPhone AssistiveTouch ಸೆಟ್ಟಿಂಗ್ ಮೂಲಕ ಮಾತ್ರ ಪಾಯಿಂಟರ್ ತೋರಿಸುತ್ತದೆ. ಮೂಲಗಳು: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**ಟಚ್‌ಸ್ಕ್ರೀನ್**

<!-- table:ui-2 -->

| Feature | Shared code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Touch: start, move, end and cancel | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Tap with a finger | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Double tap | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Long press (tap and hold) | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Swipe with a finger | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Pinch to zoom and rotate with two fingers | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Scroll and fling with a finger | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Long-press menu | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |

<!-- /table -->

ಟಚ್‌ಸ್ಕ್ರೀನ್ Mac ಗಳು 2026 ನವೆಂಬರ್‌ನಿಂದ ಮಾರಾಟದಲ್ಲಿರುವುದರಿಂದ macOS ಇಲ್ಲಿದೆ; ಇತರ Mac ಗಳಲ್ಲಿ ಈ ಸಾಲುಗಳಿಗೆ Sidecar ಮೂಲಕ ಜೋಡಿಸಿದ iPad ಬೇಕು. ಮೂಲಗಳು: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**ಕೀಬೋರ್ಡ್, ಪಠ್ಯ ಮತ್ತು ಕ್ಲಿಪ್‌ಬೋರ್ಡ್**

<!-- table:ui-3 -->

| Feature | Shared code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Event handlers on elements (click, input, submit, key) | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Key press and key release | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Keyboard shortcuts inside the app | 🟢 2/2 checkpoints | 🟡 2/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Focus and blur of a field | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Copy, cut and paste | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Text selection | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Arrow-key focus and typeahead in lists | 🟢 2/2 checkpoints | 🟡 2/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Global keyboard shortcuts, while another app is in front | ⚪ n/a | ⚪ n/a | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | ⚪ n/a | ⚪ n/a |

<!-- /table -->

ಆ್ಯಪ್ ಒಳಗಿನ ಶಾರ್ಟ್‌ಕಟ್‌ಗಳು ಹಾರ್ಡ್‌ವೇರ್ ಕೀಬೋರ್ಡ್ ಇರುವ iPhone, iPad, Android ನಲ್ಲೂ ಕೆಲಸ ಮಾಡುತ್ತವೆ. ಬೇರೆ ಆ್ಯಪ್ ಮುಂದಿರುವಾಗಲೂ ಕೆಲಸ ಮಾಡುವ ಗ್ಲೋಬಲ್ ಶಾರ್ಟ್‌ಕಟ್‌ಗಳು ಡೆಸ್ಕ್‌ಟಾಪ್ ಸಿಸ್ಟಮ್‌ಗಳಿಗೆ: iOS ನಲ್ಲಿ ಅದಕ್ಕೆ ಯಾವ ಕರೆಯೂ ನಮಗೆ ಸಿಕ್ಕಿಲ್ಲ, Android ನಲ್ಲಿ ಆಕ್ಸೆಸಿಬಿಲಿಟಿ ಸೇವೆ ಮಾತ್ರ ಇತರ ಆ್ಯಪ್‌ಗಳ ಕೀ ನೋಡುತ್ತದೆ. ಮೂಲಗಳು: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**ಫಾರ್ಮ್ ಫೀಲ್ಡ್‌ಗಳು**

<!-- table:ui-4 -->

| Feature | Shared code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Controlled form inputs and validation | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Text box | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Text area (several lines) | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Checkbox | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Radio buttons | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Drop-down list (the platform's own) | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| An accessible select | 🟢 2/2 checkpoints | 🟡 2/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| An accessible switch | 🟢 2/2 checkpoints | 🟡 2/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| An accessible slider | 🟢 2/2 checkpoints | 🟡 2/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Drop-down with search (combobox) | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Number field with step buttons | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Date picker and calendar | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Colour picker | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Rich text editor | 🟡 2/4 checkpoints | 🟡 2/4 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints |

<!-- /table -->

**ಸ್ಕ್ರೋಲಿಂಗ್ ಮತ್ತು ಲೇಔಟ್**

<!-- table:ui-5 -->

| Feature | Shared code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Scroll position events | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Read an element's size and position, scroll it and focus it | 🟢 2/2 checkpoints | 🟡 2/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Resize and visibility observers on elements | 🟢 2/2 checkpoints | 🟡 2/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Styled scroll bar and scroll area | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Virtual list: only the visible rows are built | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Pull to refresh | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Split panels the user can resize | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Restore the scroll position when going back | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a |
| Signals for window size and media queries | 🟢 1/1 checkpoints | 🟢 2/2 checkpoints | 🟢 2/2 checkpoints | 🟢 2/2 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints |
| Safe areas and the on-screen keyboard | 🟡 0/2 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints |

<!-- /table -->

**ಮೆನುಗಳು, ಡೈಲಾಗ್‌ಗಳು ಮತ್ತು ಪಾಪ್‌ಅಪ್‌ಗಳು**

<!-- table:ui-6 -->

| Feature | Shared code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| An accessible tooltip | 🟢 2/2 checkpoints | 🟡 2/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| An accessible dropdown menu | 🟢 2/2 checkpoints | 🟡 2/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| An accessible popover | 🟢 2/2 checkpoints | 🟡 2/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Dialog (modal window) that keeps the focus inside | 🟢 2/2 checkpoints | 🟡 2/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Toasts that close on time and announce errors at once | 🟢 2/2 checkpoints | 🟡 2/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Right-click menu | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Hover card | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Alert dialog that must be answered | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |

<!-- /table -->

**ಸಿದ್ಧ ಘಟಕಗಳು**

<!-- table:ui-7 -->

| Feature | Shared code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| A first-party set of accessible primitive components (dialog, menu, tabs, slider) | 🟢 2/2 checkpoints | 🟡 2/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Accessible tabs | 🟢 2/2 checkpoints | 🟡 2/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| An accessible accordion | 🟢 2/2 checkpoints | 🟡 2/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Progress bar | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Loading spinner and skeleton | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Avatar and badge | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Breadcrumb | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Pagination | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Navigation menu and sidebar | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Toolbar and toggle group | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Table with sorting and filters | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Tree view | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Carousel | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Chart components | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |

<!-- /table -->

**ನೋಟ, ಮೀಡಿಯಾ ಮತ್ತು ಅನಿಮೇಶನ್**

<!-- table:ui-8 -->

| Feature | Shared code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Styles: classes, inline styles and scoped CSS | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| SVG elements and attributes | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Scoped CSS modules with typed class names | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Utility-first CSS built in, with no Node install | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Styles for hover, focus and screen width | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Fonts and favicon bundled as assets | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Audio and video events: play, pause, time, ended | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| CSS animation and transition events | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Dark mode that follows the system | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Spring and keyframe animations from code | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Compile-time asset pipeline: hashed file names, image resizing and AVIF, minified CSS and JS | 🟡 3/5 checkpoints | 🟡 3/5 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints |

<!-- /table -->

**ಪ್ರವೇಶಸಾಧ್ಯತೆ ಮತ್ತು ಭಾಷೆಗಳು**

<!-- table:ui-9 -->

| Feature | Shared code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Accessible output: roles, labels, focus order | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Translations for apps in several languages | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Right-to-left languages | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |

<!-- /table -->

**ಘಟಕಗಳು**

<!-- table:ui-10 -->

| Feature | Shared code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| An element tree: tags, attributes, text and keyed children | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Diff two trees into patches; applying them gives the new tree | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| An app runtime: messages in, new view, patches out | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| A markup macro to write elements like HTML | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Components with props and children | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Stable callbacks passed as props without re-rendering children | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Mount and destroy hooks | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Lists and conditional rendering with stable keys | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Optional, default and generic props, and attribute spread | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Spread a caller's attributes onto a component's root | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Error boundaries: a failing component shows a fallback, the rest of the page lives | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Markup is escaped by default; raw HTML only by explicit opt-in | 🟡 1/2 checkpoints | 🟡 1/2 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints |

<!-- /table -->

**ಸಿಗ್ನಲ್‌ಗಳು ಮತ್ತು ಸ್ಟೇಟ್**

<!-- table:ui-11 -->

| Feature | Shared code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Signals: a write wakes exactly the readers of that value | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Effects and memos that rerun when their inputs change | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Context shared down the tree without props | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Provide a context at the root from anywhere in the tree | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Stores: fine-grained reactive state inside nested structs and lists | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Global signals and memos usable from any component | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Rerun a hook when a plain (non-signal) prop changes | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| A diamond of memos never shows a half-updated value | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Memos are read-only signals | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Derive a read-only view of part of a signal without copying it | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| A selector that wakes only the item whose key matches a value | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| A sorted view of a list signal that stays sorted on change | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Warn when a component writes a signal while it renders | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Signals shared across threads | 🟢 2/2 checkpoints | 🟡 2/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |

<!-- /table -->

**ಅಸಿಂಕ್ ಕೆಲಸ ಮತ್ತು ಟೈಮರ್‌ಗಳು**

<!-- table:ui-12 -->

| Feature | Shared code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Load data asynchronously and show it when ready | 🟢 2/2 checkpoints | 🟡 2/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Suspense: show a placeholder until async children are ready | 🟢 2/2 checkpoints | 🟡 2/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Run code once every suspended child has resolved | 🟢 2/2 checkpoints | 🟡 2/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Coroutines and background futures tied to a component's life | 🟢 2/2 checkpoints | 🟡 2/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Actions: run an async task on demand and read its pending, result and error | 🟢 2/2 checkpoints | 🟡 2/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Async closures as event handlers | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟢 3/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Intervals and timeouts owned by a component, stopped when it unmounts | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟢 3/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |

<!-- /table -->

**ಪುಟಗಳು ಮತ್ತು ರೂಟಿಂಗ್**

<!-- table:ui-13 -->

| Feature | Shared code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Client-side routing with typed routes and history | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Nested layouts and outlets in the router | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Typed query and hash-fragment parameters in routes | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Links, programmatic navigation, back and forward, redirects | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| A not-found route and route-level error pages | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Redirect chains arrive and redirect loops stop | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Links that open the app | 🟡 0/2 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints |

<!-- /table -->

**ವೆಬ್ ಪುಟ**

<!-- table:ui-14 -->

| Feature | Shared code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Render the tree to HTML on the server, escaped | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a |
| Hydrate server-rendered HTML in the browser | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a |
| A browser renderer: apply patches to the DOM from wasm | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a |
| Call JavaScript and the DOM from Rattle in the browser | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a |
| Run JavaScript and exchange messages with it | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a |
| Use custom elements and web components | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a |
| Set the page title, meta tags, links, scripts and stylesheets from components | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a |
| Static site generation and incremental regeneration | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a |
| Stream server-rendered HTML as suspense boundaries resolve | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a |
| Server-driven UI: the app runs on the server and drives the browser over a socket | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a |
| Installable progressive web app with offline service worker | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a |
| Split the wasm bundle and load parts lazily | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a |

<!-- /table -->

**ಸರ್ವರ್ ಫಂಕ್ಷನ್‌ಗಳು**

<!-- table:ui-15 -->

| Feature | Shared code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Server functions called from the client like local ones | 🟢 2/2 checkpoints | 🟡 2/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Server-sent events from a server function | 🟢 2/2 checkpoints | 🟡 2/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| WebSockets between client and server functions | 🟢 2/2 checkpoints | 🟡 2/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Streamed request and response bodies, and streamed file upload | 🟢 2/2 checkpoints | 🟡 2/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Form and multipart submissions to server functions | 🟢 2/2 checkpoints | 🟡 2/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Headers, cookies, query and full request access in server functions | 🟢 2/2 checkpoints | 🟡 2/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Middleware and auth on server functions | 🟢 2/2 checkpoints | 🟡 2/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Pick the wire format: JSON, CBOR, MessagePack, postcard | 🟢 2/2 checkpoints | 🟡 2/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Shared server state and a custom server around the app | 🟢 2/2 checkpoints | 🟡 2/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Code marked to run only on the server | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |

<!-- /table -->

**ಕಂಪ್ಯೂಟರ್ ಅಥವಾ ಫೋನ್‌ನಲ್ಲಿ ಆ್ಯಪ್**

<!-- table:ui-16 -->

| Feature | Shared code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Vibration and haptics | ⚪ n/a | 🟢 3/3 checkpoints | 🟢 3/3 checkpoints | 🟢 3/3 checkpoints | ⚪ n/a | 🟢 3/3 checkpoints | 🟢 3/3 checkpoints |
| Render the same components in a terminal | 🟢 2/2 checkpoints | ⚪ n/a | 🟢 3/3 checkpoints | 🟢 3/3 checkpoints | 🟢 3/3 checkpoints | ⚪ n/a | ⚪ n/a |
| Share sheet | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Print a page | 🟢 2/2 checkpoints | 🟢 3/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| A desktop renderer: a native window on macOS, Windows and Linux | ⚪ n/a | ⚪ n/a | 🟢 2/2 checkpoints | 🟢 2/2 checkpoints | 🟡 0/2 checkpoints | ⚪ n/a | ⚪ n/a |
| Multiple windows, popups, zoom and window events | ⚪ n/a | ⚪ n/a | 🟢 2/2 checkpoints | 🟡 1/2 checkpoints | 🟡 0/8 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints |
| Icon in the system tray or menu bar | ⚪ n/a | ⚪ n/a | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | ⚪ n/a | ⚪ n/a |
| App menu bar with your own menus | ⚪ n/a | ⚪ n/a | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | ⚪ n/a |
| A mobile renderer for iOS and Android | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints |
| A GPU-drawn native renderer with no web view | ⚪ n/a | ⚪ n/a | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints |
| Embed the UI in a game engine or a WGPU surface | ⚪ n/a | ⚪ n/a | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints |
| Call platform APIs from components (Kotlin/JNI, Swift/Objective-C) | ⚪ n/a | ⚪ n/a | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints |
| Bundle signed installers: .app, .dmg, .msi, .deb, .apk, .ipa | ⚪ n/a | ⚪ n/a | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints |
| Camera and microphone | 🟡 0/2 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints |
| Push notifications | 🟡 0/2 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints |
| Fingerprint and face sign-in | 🟡 0/2 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints | 🟡 0/3 checkpoints |

<!-- /table -->

iPad ಮತ್ತು Android ಕೂಡ ಒಂದು ಆ್ಯಪ್‌ನ ಹಲವು ವಿಂಡೋ ತೆರೆಯುತ್ತವೆ; iPadOS 26 ಆ್ಯಪ್‌ಗಳಿಗೆ ಮೆನು ಬಾರ್ ನೀಡುತ್ತದೆ. ಕಂಪನದಲ್ಲಿ ವೆಬ್ Vibration API (ಎಲ್ಲಾ ಬ್ರೌಸರ್‌ಗಳಲ್ಲಿಲ್ಲ), Mac ಟ್ರ್ಯಾಕ್‌ಪ್ಯಾಡ್‌ಗಳು ಮತ್ತು ಬೆಂಬಲಿತ Windows ಸಾಧನಗಳಿವೆ. ಮೂಲಗಳು: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**ಡೆವಲಪರ್ ಸಾಧನಗಳು**

<!-- table:ui-17 -->

| Feature | Shared code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| A CLI to create, serve and bundle an app | 🟢 2/2 checkpoints | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a |
| Hot reload of markup while the app runs | 🟢 2/2 checkpoints | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a |
| Formatter for markup inside the macro | 🟢 2/2 checkpoints | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a |
| Translate HTML into the markup macro | 🟢 2/2 checkpoints | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a |
| Lint hook rules (no hooks in conditionals or loops) | 🟢 2/2 checkpoints | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a |
| Heavy work in a browser worker, so the page stays responsive | 🟢 2/2 checkpoints | 🟡 2/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Islands: only the interactive parts of a page are shipped and hydrated | 🟢 2/2 checkpoints | 🟡 2/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Cached server data with refetch and invalidation | 🟢 2/2 checkpoints | 🟡 2/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Show a change at once and take it back when the server refuses it | 🟢 2/2 checkpoints | 🟡 2/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Histograms of measurements | 🟢 2/2 checkpoints | 🟡 2/3 checkpoints | 🟡 2/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints | 🟡 1/3 checkpoints |
| Developer tools: logging and a dev overlay | 🟡 3/4 checkpoints | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a |
| Test components headless and end to end in a browser | 🟡 1/3 checkpoints | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a |
| Hot-patch compiled code while the app runs, keeping state | 🟡 0/2 checkpoints | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a |
| Fetch ready-made components into a project from the CLI | 🟡 0/2 checkpoints | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a |

<!-- /table -->

**ಮೂಲಸೌಕರ್ಯ: ನಡೆಸುವುದು ಮತ್ತು ನಿಯೋಜಿಸುವುದು**

<!-- table:infra -->

|   | Google Cloud | AWS | Azure | Oracle Cloud | Cloudflare | Backblaze | GitHub |
|---|---|---|---|---|---|---|---|
| Run containers | 🟢 2/2 features · Cloud Run | 🟢 2/2 checkpoints · ECS | 🟡 0/2 checkpoints · Container Apps | 🟢 2/2 checkpoints · Container Instances | 🟡 0/2 checkpoints · Containers | ⚪ n/a | ⚪ n/a |
| Kubernetes | 🟡 1/2 checkpoints · GKE, deploy file ready | 🟡 1/2 checkpoints · EKS, deploy file ready | 🟡 1/2 checkpoints · AKS, deploy file ready | 🟡 1/2 checkpoints · OKE, deploy file ready | ⚪ n/a | ⚪ n/a | ⚪ n/a |
| Serverless functions | 🟡 1/2 checkpoints · Cloud Run functions | 🟢 2/2 checkpoints · Lambda | 🟡 1/2 checkpoints · Azure Functions | 🟡 1/2 checkpoints · OCI Functions | 🟡 0/2 checkpoints · Workers | ⚪ n/a | ⚪ n/a |
| Functions beside the CDN | 🟡 0/2 checkpoints · Service Extensions | 🟡 3/6 checkpoints · Lambda@Edge | ⚪ n/a | ⚪ n/a | 🟡 0/2 checkpoints · Workers | ⚪ n/a | ⚪ n/a |
| Scheduled jobs | 🟡 1/3 checkpoints · Cloud Scheduler | 🟡 1/3 checkpoints · EventBridge | 🟡 1/3 checkpoints · Logic Apps | 🟡 1/3 checkpoints · Resource Scheduler | 🟡 1/3 checkpoints · Cron Triggers | ⚪ n/a | 🟡 1/3 checkpoints · Actions schedule |
| Static site and CDN | 🟡 2/3 checkpoints · Cloud CDN | 🟡 2/3 checkpoints · S3, CloudFront | 🟡 2/3 checkpoints · Front Door | 🟡 2/3 checkpoints · Object Storage | 🟡 2/3 checkpoints · Workers, Pages | 🟡 2/3 checkpoints · B2 | 🟡 2/3 checkpoints · Pages |
| Container registry | 🟡 2/4 checkpoints · Artifact Registry | 🟡 2/4 checkpoints · ECR | 🟡 2/4 checkpoints · ACR | 🟡 2/4 checkpoints · OCIR | 🟡 2/4 checkpoints · Containers registry | ⚪ n/a | 🟡 0/2 checkpoints · ghcr.io |
| Logs and metrics | 🟡 2/3 checkpoints · Cloud Monitoring | 🟡 2/3 checkpoints · CloudWatch | 🟡 2/3 checkpoints · Azure Monitor | 🟡 2/3 checkpoints · OCI Monitoring | 🟡 2/3 checkpoints · Workers Logs | ⚪ n/a | ⚪ n/a |
| Build and test images in CI | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | 🟡 0/2 checkpoints · Actions, x86-64 and ARM64 |
| Deploy from CI | 🟡 2/4 checkpoints · from Actions | 🟡 2/4 checkpoints · from Actions | 🟡 2/4 checkpoints · from Actions | 🟡 2/4 checkpoints · from Actions | 🟡 2/4 checkpoints · from Actions | ⚪ n/a | 🟡 2/4 checkpoints · the action itself |
| Setup as code | 🟡 2/4 checkpoints | 🟡 2/4 checkpoints | 🟡 2/4 checkpoints | 🟡 2/4 checkpoints | 🟡 2/4 checkpoints | ⚪ n/a | ⚪ n/a |

<!-- /table -->

**ಮೂಲಸೌಕರ್ಯ: ಸ್ಟೋರೇಜ್, ಡೇಟಾಬೇಸ್, ಕ್ಯೂ ಮತ್ತು AI**

<!-- table:infra-data -->

|   | Google Cloud | AWS | Azure | Oracle Cloud | Cloudflare | Backblaze | GitHub |
|---|---|---|---|---|---|---|---|
| Object storage | 🟡 3/4 checkpoints · Cloud Storage | 🟡 3/4 checkpoints · S3 | 🟡 0/2 checkpoints · Blob Storage | 🟡 2/3 checkpoints · Object Storage | 🟡 2/3 checkpoints · R2 | 🟡 2/3 checkpoints · B2 | ⚪ n/a |
| Managed Postgres | 🟡 2/3 checkpoints · Cloud SQL | 🟡 2/3 checkpoints · RDS, Aurora | 🟡 2/3 checkpoints · Azure Database | 🟡 2/3 checkpoints · OCI PostgreSQL | ⚪ n/a | ⚪ n/a | ⚪ n/a |
| Message queues | 🟡 1/3 checkpoints · Pub/Sub | 🟡 1/3 checkpoints · SQS | 🟡 1/3 checkpoints · Service Bus | 🟡 1/3 checkpoints · OCI Queue | 🟡 1/3 checkpoints · Queues | ⚪ n/a | ⚪ n/a |
| Secrets | 🟡 2/4 checkpoints · Secret Manager | 🟡 2/4 checkpoints · Secrets Manager | 🟡 2/4 checkpoints · Key Vault | 🟡 2/4 checkpoints · OCI Vault | 🟡 2/4 checkpoints · Secrets Store | ⚪ n/a | 🟡 2/4 checkpoints · Actions secrets |
| Document and key-value database | 🟡 0/2 checkpoints · Firestore | 🟡 0/2 checkpoints · DynamoDB | 🟡 0/2 checkpoints · Cosmos DB | 🟡 0/2 checkpoints · OCI NoSQL | 🟡 0/2 checkpoints · Workers KV | ⚪ n/a | ⚪ n/a |
| Data warehouse | 🟡 0/2 checkpoints · BigQuery | 🟡 0/2 checkpoints · Redshift | 🟡 0/2 checkpoints · Synapse | 🟡 0/2 checkpoints · Autonomous Data Warehouse | 🟡 0/2 checkpoints · Basin SQL | ⚪ n/a | ⚪ n/a |
| Hosted AI models | 🟢 2/2 checkpoints · Vertex AI | 🟢 2/2 checkpoints · Bedrock | 🟢 2/2 checkpoints · Azure OpenAI | 🟢 2/2 checkpoints · OCI Generative AI | 🟢 2/2 checkpoints · Workers AI | ⚪ n/a | ⚪ n/a |

<!-- /table -->

**ಮೂಲಸೌಕರ್ಯ: ಒಂದೇ ಪೂರೈಕೆದಾರರಲ್ಲಿರುವ ವಸ್ತುಗಳು**

<!-- table:infra-own -->

|   | Google Cloud | AWS | Azure | Oracle Cloud | Cloudflare | Backblaze | GitHub |
|---|---|---|---|---|---|---|---|
| Spanner database | 🟡 0/2 checkpoints | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a |
| Aurora DSQL database | ⚪ n/a | 🟡 0/2 checkpoints | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a |
| Autonomous Database | ⚪ n/a | ⚪ n/a | ⚪ n/a | 🟡 0/2 checkpoints | ⚪ n/a | ⚪ n/a | ⚪ n/a |
| Durable Objects: state beside the code | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | 🟡 0/2 checkpoints | ⚪ n/a | ⚪ n/a |
| D1: SQLite as a service | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | 🟡 0/2 checkpoints | ⚪ n/a | ⚪ n/a |
| Native B2 API | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | 🟡 0/2 checkpoints | ⚪ n/a |
| Publish a release | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | 🟢 2/2 checkpoints · Releases |

<!-- /table -->

**ಸೈನ್-ಇನ್, ಖಾತೆಗಳು ಮತ್ತು ಕ್ಲೌಡ್ ಸೇವ್**

<!-- table:sign-in -->

| Provider | Website sign-in | App sign-in | Auth: who it is | Name and email | Stay signed in | Revoke access | Cloud save | Game scores |
|---|---|---|---|---|---|---|---|---|
| Google | 🟡 0/2 checkpoints | 🟡 0/2 checkpoints | 🟢 2/2 checkpoints · ID token | 🟢 2/2 checkpoints | 🟢 2/2 checkpoints | 🟢 2/2 checkpoints | 🟡 0/2 checkpoints · Drive, Play Games | 🟡 0/2 checkpoints · Play Games |
| Apple | 🟡 0/2 checkpoints | 🟡 0/2 checkpoints | 🟢 2/2 checkpoints · ID token | 🟢 2/2 checkpoints · first time only | 🟢 2/2 checkpoints | 🟢 2/2 checkpoints | 🟡 0/2 checkpoints · iCloud | 🟡 0/2 checkpoints · Game Center |
| Microsoft | 🟡 0/2 checkpoints · Entra ID | 🟡 0/2 checkpoints | 🟢 2/2 checkpoints · ID token | 🟢 2/2 checkpoints | 🟢 2/2 checkpoints | 🟢 2/2 checkpoints · all sessions | 🟡 0/2 checkpoints · OneDrive, Xbox | 🟡 0/2 checkpoints · Xbox |
| GitHub | 🟡 0/2 checkpoints | 🟡 0/2 checkpoints | 🟢 2/2 checkpoints · asks its API | 🟢 2/2 checkpoints | 🟢 2/2 checkpoints | 🟢 2/2 checkpoints | ⚪ n/a | ⚪ n/a |
| Facebook | 🟡 0/2 checkpoints | 🟡 0/2 checkpoints | 🟢 2/2 checkpoints · ID token | 🟢 2/2 checkpoints | 🟢 2/2 checkpoints · long-lived token | 🟢 2/2 checkpoints | ⚪ n/a | ⚪ n/a |
| Amazon | 🟡 0/2 checkpoints | 🟡 0/2 checkpoints | 🟢 2/2 checkpoints · asks its API | 🟢 2/2 checkpoints | 🟢 2/2 checkpoints | ⚪ n/a | ⚪ n/a | ⚪ n/a |
| X | 🟡 0/2 checkpoints | 🟡 0/2 checkpoints | 🟢 2/2 checkpoints · asks its API | 🟢 2/2 checkpoints | 🟢 2/2 checkpoints | 🟢 2/2 checkpoints | ⚪ n/a | ⚪ n/a |
| Discord | 🟡 0/2 checkpoints | 🟡 0/2 checkpoints | 🟢 2/2 checkpoints · ID token | 🟢 2/2 checkpoints | 🟢 2/2 checkpoints | 🟢 2/2 checkpoints | ⚪ n/a | ⚪ n/a |
| LinkedIn | 🟡 0/2 checkpoints | 🟡 0/2 checkpoints | 🟢 2/2 checkpoints · ID token | 🟢 2/2 checkpoints | 🟢 2/2 checkpoints · partners only | ⚪ n/a | ⚪ n/a | ⚪ n/a |
| GitLab | 🟡 0/2 checkpoints | 🟡 0/2 checkpoints | 🟢 2/2 checkpoints · ID token | 🟢 2/2 checkpoints | 🟢 2/2 checkpoints | 🟢 2/2 checkpoints | ⚪ n/a | ⚪ n/a |
| Steam | 🟡 0/2 checkpoints | 🟡 0/2 checkpoints · session ticket | 🟡 0/2 checkpoints · Steam ID | 🟡 0/2 checkpoints · name only | ⚪ n/a | ⚪ n/a | 🟡 0/2 checkpoints · Steam Cloud | 🟡 0/2 checkpoints · Steamworks |
| Any other OpenID provider | 🟢 2/2 checkpoints | 🟡 0/2 checkpoints | 🟢 2/2 checkpoints · ID token | 🟢 2/2 checkpoints | 🟢 2/2 checkpoints | 🟢 2/2 checkpoints | ⚪ n/a | ⚪ n/a |
| Email and password | 🟢 2/2 checkpoints | 🟢 2/2 checkpoints · bearer token | 🟢 2/2 checkpoints · our own token | ⚪ n/a | 🟢 2/2 checkpoints · session | 🟢 2/2 checkpoints · ends sessions | 🟢 2/2 checkpoints · your server | ⚪ n/a |
| Passkey | 🟡 0/2 checkpoints | 🟡 0/2 checkpoints | 🟡 0/2 checkpoints · signature | ⚪ n/a | 🟡 0/2 checkpoints · session | 🟡 0/2 checkpoints · ends sessions | ⚪ n/a | ⚪ n/a |
| Authenticator app code | 🟢 2/2 checkpoints · second step | 🟢 2/2 checkpoints · second step | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a |

<!-- /table -->

n/a ಎಂದರೆ ಪೂರೈಕೆದಾರರ ದಾಖಲೆಯಲ್ಲಿ ಅಂತಹ ಸೇವೆ ಇಲ್ಲ. GitHub, Amazon, X ಯೂಸರ್ ID token ನೀಡುವುದಿಲ್ಲ, ಹಾಗಾಗಿ ಯಾರು ಸೈನ್ ಇನ್ ಆದರು ಎಂದು Rattle ಅವುಗಳ API ಕೇಳುತ್ತದೆ. ಪ್ರೋಗ್ರಾಂನಿಂದ ಅನುಮತಿ ರದ್ದುಪಡಿಸುವ ದಾರಿಯನ್ನು Amazon ಮತ್ತು LinkedIn ದಾಖಲಿಸಿಲ್ಲ. ಈ ಕೆಲಸ #70 ರಲ್ಲಿ ಟ್ರ್ಯಾಕ್ ಆಗುತ್ತದೆ. ಮೂಲಗಳು: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**ಚಿಪ್, Python ಮತ್ತು PyTorch: ಕಂಪೈಲ್ ಮತ್ತು ರನ್**

<!-- table:chips-run -->

|   | NVIDIA | AMD | Intel | Apple | Google TPU | AWS Trainium / Inferentia | RISC-V | Python | PyTorch |
|---|---|---|---|---|---|---|---|---|---|
| Compile Rattle code for it | 🟡 1/3 checkpoints · PTX | 🟡 0/2 checkpoints · GPU code object | 🟡 0/2 checkpoints · SPIR-V | 🟡 0/2 checkpoints · SPIR-V, translated | 🟡 0/2 checkpoints · StableHLO | 🟡 0/2 checkpoints · StableHLO | 🟡 0/2 checkpoints · Linux programs | 🟡 1/4 checkpoints · extension module | 🟡 2/3 checkpoints · custom operator |
| Load a program and launch it | 🟡 1/3 checkpoints · CUDA driver | 🟡 0/2 checkpoints · HIP | 🟡 0/2 checkpoints · Level Zero | 🟡 0/2 checkpoints · Metal | 🟡 0/2 checkpoints · PJRT | 🟡 0/2 checkpoints · Neuron runtime | ⚪ n/a | 🟡 1/4 checkpoints · import | 🟡 2/3 checkpoints · torch.ops |
| One kernel source for every chip | 🟡 0/2 checkpoints | 🟡 0/2 checkpoints | 🟡 0/2 checkpoints | 🟡 0/2 checkpoints | 🟡 0/2 checkpoints | 🟡 0/2 checkpoints | ⚪ n/a | ⚪ n/a | 🟡 0/2 checkpoints · CPU and GPU |
| Hand-tuned kernels | 🟡 1/2 checkpoints · PTX | 🟡 0/2 checkpoints · HIP | 🟡 0/2 checkpoints · SYCL, SPIR-V | 🟡 0/2 checkpoints · Metal shaders | 🟡 0/2 checkpoints · Pallas | 🟡 0/2 checkpoints · NKI | ⚪ n/a | ⚪ n/a | ⚪ n/a |
| Copy data in and out | 🟡 1/3 checkpoints · CUDA driver | 🟡 0/2 checkpoints · HIP | 🟡 0/2 checkpoints · Level Zero | 🟡 0/2 checkpoints · Metal buffers | 🟡 0/2 checkpoints · PJRT buffers | 🟡 0/2 checkpoints · Neuron runtime | ⚪ n/a | 🟡 0/2 checkpoints · buffer protocol | 🟡 0/2 checkpoints · tensors |
| Share memory, no copy | 🟡 0/2 checkpoints · managed memory | 🟡 0/2 checkpoints · managed memory | 🟡 0/2 checkpoints · shared USM | 🟡 0/2 checkpoints · shared buffers | ⚪ n/a | ⚪ n/a | ⚪ n/a | 🟡 0/2 checkpoints · NumPy, DLPack | 🟡 0/2 checkpoints · DLPack |
| Pinned memory for fast copies | 🟡 1/3 checkpoints · Rust host | 🟡 0/2 checkpoints · HIP | 🟡 0/2 checkpoints · Level Zero | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | 🟡 0/2 checkpoints · pin\_memory |
| Launch without waiting | 🟢 3/3 checkpoints · streams | 🟡 0/2 checkpoints · streams | 🟡 0/2 checkpoints · command lists | 🟡 0/2 checkpoints · command queues | 🟡 0/2 checkpoints · PJRT | 🟡 0/2 checkpoints · Neuron runtime | ⚪ n/a | ⚪ n/a | 🟡 0/2 checkpoints · device streams |
| Wait for work and time it | 🟢 3/3 checkpoints · events | 🟡 0/2 checkpoints · events | 🟡 0/2 checkpoints · events | 🟡 0/2 checkpoints · shared events | 🟡 0/2 checkpoints · PJRT | 🟡 0/2 checkpoints · Neuron runtime | ⚪ n/a | ⚪ n/a | 🟡 0/2 checkpoints · device events |
| Shared memory and barriers | 🟡 1/2 checkpoints · thread blocks | 🟡 0/2 checkpoints · work groups | 🟡 0/2 checkpoints · work groups | 🟡 0/2 checkpoints · thread groups | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a |
| Atomic operations | 🟡 1/3 checkpoints · model only | 🟡 0/2 checkpoints | 🟡 0/2 checkpoints | 🟡 0/2 checkpoints | ⚪ n/a | ⚪ n/a | 🟡 0/2 checkpoints · A extension | ⚪ n/a | ⚪ n/a |
| Clear errors from the chip | 🟢 2/2 checkpoints | 🟢 2/2 checkpoints | 🟢 2/2 checkpoints | 🟢 2/2 checkpoints | 🟢 2/2 checkpoints | 🟢 2/2 checkpoints | ⚪ n/a | 🟢 2/2 checkpoints · exceptions | 🟢 2/2 checkpoints · exceptions |

<!-- /table -->

ಸಣ್ಣ ಪದಗಳು Rattle ಬಳಸಲಿರುವ ತಯಾರಕರ ಸ್ವಂತ ಸಾಧನಗಳು. Python ಮತ್ತು PyTorch ಚಿಪ್‌ಗಳಲ್ಲ: ಅವುಗಳಲ್ಲಿ ಬರೆದ ಕೋಡ್‌ಗೆ ಅದೇ ಸಂಗತಿ ಹೇಗೆ ತಲುಪುತ್ತದೆ ಎಂದು ಅವುಗಳ ಕಾಲಂ ಹೇಳುತ್ತದೆ. RISC-V ಪ್ರೊಸೆಸರ್, ಹಾಗಾಗಿ ಪ್ರೋಗ್ರಾಂ ಅದರಲ್ಲಿ ನೇರವಾಗಿ ನಡೆಯುತ್ತದೆ, ಏನೂ ನಕಲಾಗುವುದಿಲ್ಲ. ಈ ಕೆಲಸ GPU ಗೆ #22, TPU, Trainium, Inferentia ಗೆ #24, RISC-V ಗೆ #14, Python ಮತ್ತು PyTorch ಗೆ #26 ರಲ್ಲಿ ಟ್ರ್ಯಾಕ್ ಆಗುತ್ತದೆ. ಮೂಲಗಳು: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**ಚಿಪ್, Python ಮತ್ತು PyTorch: ಗಣಿತ, ಮಾಡೆಲ್ ಮತ್ತು ಹಲವು ಚಿಪ್**

<!-- table:chips-maths -->

|   | NVIDIA | AMD | Intel | Apple | Google TPU | AWS Trainium / Inferentia | RISC-V | Python | PyTorch |
|---|---|---|---|---|---|---|---|---|---|
| 32-bit floats | 🟢 2/2 checkpoints · FP32 | 🟢 2/2 checkpoints · FP32 | 🟢 2/2 checkpoints · FP32 | 🟢 2/2 checkpoints · FP32 | 🟢 2/2 checkpoints · FP32 | 🟢 2/2 checkpoints · FP32 | 🟢 2/2 checkpoints · F extension | 🟢 2/2 checkpoints · float32 | 🟢 2/2 checkpoints · float32 |
| 16-bit floats | 🟢 2/2 checkpoints · FP16 | 🟢 2/2 checkpoints · FP16, BF16 | 🟢 2/2 checkpoints · FP16, BF16 | 🟢 2/2 checkpoints · FP16, BF16 | 🟢 2/2 checkpoints · BF16 | 🟢 2/2 checkpoints · FP16, BF16 | 🟢 2/2 checkpoints · FP16, BF16 | 🟢 2/2 checkpoints · float16 | 🟢 2/2 checkpoints · both |
| 8-bit integers | 🟢 2/2 checkpoints · INT8 | 🟢 2/2 checkpoints · INT8 | 🟢 2/2 checkpoints · INT8 | 🟢 2/2 checkpoints · INT8 | 🟢 2/2 checkpoints · INT8 | 🟢 2/2 checkpoints · INT8 | 🟢 2/2 checkpoints · INT8 | 🟢 2/2 checkpoints · int8 | 🟢 2/2 checkpoints · int8 |
| Vector instructions | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | ⚪ n/a | 🟡 0/2 checkpoints · vector extension | ⚪ n/a | ⚪ n/a |
| Matrix hardware | 🟡 1/2 checkpoints · tensor cores | 🟡 0/2 checkpoints · matrix cores | 🟡 0/2 checkpoints · XMX | 🟡 0/2 checkpoints · Metal tensors | 🟡 0/2 checkpoints · through XLA | 🟡 0/2 checkpoints · through Neuron | ⚪ n/a | ⚪ n/a | ⚪ n/a |
| Maths library | 🟢 2/2 checkpoints · cuBLAS | 🟡 0/2 checkpoints · rocBLAS | 🟡 0/2 checkpoints · oneMKL | 🟡 0/2 checkpoints · Performance Shaders | ⚪ n/a | ⚪ n/a | ⚪ n/a | 🟡 0/2 checkpoints · NumPy arrays | 🟡 0/2 checkpoints · tensors |
| Neural network library | 🟡 1/2 checkpoints · cuDNN | 🟡 0/2 checkpoints · MIOpen | 🟡 0/2 checkpoints · oneDNN | 🟡 0/2 checkpoints · MPSGraph | 🟡 0/2 checkpoints · StableHLO | 🟡 0/2 checkpoints · StableHLO | ⚪ n/a | ⚪ n/a | ⚪ n/a |
| Add up a whole array | 🟡 1/2 checkpoints · sum | 🟡 0/2 checkpoints | 🟡 0/2 checkpoints | 🟡 0/2 checkpoints | 🟡 0/2 checkpoints · StableHLO | 🟡 0/2 checkpoints · StableHLO | ⚪ n/a | ⚪ n/a | ⚪ n/a |
| Run an exported model | 🟡 0/2 checkpoints · through XLA | 🟡 0/2 checkpoints · through XLA | 🟡 0/2 checkpoints · through XLA | ⚪ n/a | 🟡 0/2 checkpoints · StableHLO | 🟡 0/2 checkpoints · StableHLO | ⚪ n/a | 🟡 0/2 checkpoints · JAX | 🟡 0/2 checkpoints · torch.export |
| Several chips in one machine | 🟢 2/2 checkpoints | 🟢 2/2 checkpoints | 🟢 2/2 checkpoints | ⚪ n/a | 🟡 0/2 checkpoints | 🟡 0/2 checkpoints · NeuronLink | ⚪ n/a | ⚪ n/a | 🟢 2/2 checkpoints · torch.distributed |
| Several machines | 🟢 2/2 checkpoints · NCCL | 🟢 2/2 checkpoints · RCCL | 🟢 2/2 checkpoints · oneCCL | 🟢 2/2 checkpoints · RDMA, Thunderbolt 5 | 🟢 2/2 checkpoints · TPU slices | 🟢 2/2 checkpoints · UltraServers | ⚪ n/a | ⚪ n/a | 🟢 2/2 checkpoints · torch.distributed |

<!-- /table -->

TPU, Trainium, Inferentia ತಮ್ಮ ಇನ್‌ಸ್ಟ್ರಕ್ಷನ್ ಸೆಟ್ ಪ್ರಕಟಿಸುವುದಿಲ್ಲ, ಹಾಗಾಗಿ Rattle StableHLO ಮತ್ತು ಅವುಗಳ ಕಂಪೈಲರ್ ಮೂಲಕ ತಲುಪುತ್ತದೆ. ಮೂಲಗಳು: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**ಚಿಪ್, Python ಮತ್ತು PyTorch: ಸಾಧನ, ಟೆಸ್ಟ್ ಮತ್ತು ಪುರಾವೆ**

<!-- table:chips-checks -->

|   | NVIDIA | AMD | Intel | Apple | Google TPU | AWS Trainium / Inferentia | RISC-V | Python | PyTorch |
|---|---|---|---|---|---|---|---|---|---|
| Ready-made package | 🟡 0/2 checkpoints | 🟡 0/2 checkpoints | 🟡 0/2 checkpoints | 🟡 0/2 checkpoints | 🟡 0/2 checkpoints | 🟡 0/2 checkpoints | ⚪ n/a | 🟡 1/4 checkpoints · wheel | 🟡 2/3 checkpoints · wheel |
| Works in the maker's profiler | 🟢 1/1 checkpoints · Nsight | 🟡 0/2 checkpoints · rocprofv3 | 🟡 0/2 checkpoints · unitrace | 🟡 0/2 checkpoints · Instruments | 🟡 0/2 checkpoints · XProf | 🟡 0/2 checkpoints · Neuron Explorer | ⚪ n/a | ⚪ n/a | 🟡 0/2 checkpoints · torch.profiler |
| Works in the maker's debugger | 🟡 1/2 checkpoints · cuda-gdb | 🟡 0/2 checkpoints · ROCgdb | 🟡 0/2 checkpoints · gdb-oneapi | 🟡 0/2 checkpoints · Metal debugger | ⚪ n/a | ⚪ n/a | 🟡 0/2 checkpoints · GDB | ⚪ n/a | ⚪ n/a |
| Tests without the chip | 🟡 1/2 checkpoints · PTX model | 🟡 0/2 checkpoints | 🟡 0/2 checkpoints | 🟡 0/2 checkpoints | 🟡 0/2 checkpoints · XLA on a CPU | 🟡 0/2 checkpoints · XLA on a CPU | 🟡 0/2 checkpoints · emulator | 🟡 1/4 checkpoints · pytest | 🟡 2/3 checkpoints · pytest, CPU |
| Tests on the real chip in CI | 🟡 0/2 checkpoints · run by hand | 🟡 0/2 checkpoints | 🟡 0/2 checkpoints | 🟡 0/2 checkpoints | 🟡 0/2 checkpoints | 🟡 0/2 checkpoints | 🟡 0/2 checkpoints | ⚪ n/a | ⚪ n/a |
| Formal model for proofs | 🟡 3/5 checkpoints · PTX | 🟢 2/2 checkpoints · SPIR-V | 🟢 2/2 checkpoints · SPIR-V | ⚪ n/a | 🟡 0/2 checkpoints · StableHLO | 🟡 0/2 checkpoints · StableHLO | 🟡 0/2 checkpoints · instruction set | ⚪ n/a | 🟡 0/2 checkpoints · StableHLO |
| No data races, checked | 🟡 1/2 checkpoints · PTX model | 🟡 0/2 checkpoints | 🟡 0/2 checkpoints | 🟡 0/2 checkpoints | ⚪ n/a | ⚪ n/a | ⚪ n/a | 🟡 0/2 checkpoints · no shared arrays | 🟡 0/2 checkpoints · no shared arrays |
| Proof of the result | 🟡 0/2 checkpoints · the kernel | 🟡 0/2 checkpoints · the kernel | 🟡 0/2 checkpoints · the kernel | 🟡 0/2 checkpoints · the kernel | 🟡 0/2 checkpoints · the program | 🟡 0/2 checkpoints · the program | 🟡 0/2 checkpoints · machine code | 🟡 0/2 checkpoints · the Rattle code | 🟡 0/2 checkpoints · the operator |

<!-- /table -->

ತಯಾರಕರ ಕಂಪೈಲರ್, ಡ್ರೈವರ್, ಚಿಪ್‌ಗಳನ್ನು ನಂಬಲಾಗಿದೆ, ಸಾಬೀತುಪಡಿಸಿಲ್ಲ.

**ಇಡೀ ಸ್ಟ್ಯಾಕ್‌ನಾದ್ಯಂತ**

<!-- table:stack-1 -->

| Part | Done | In development | All features |
|---|---|---|---|
| Everything | 🟡 351/520 features | 169 | 520 |
| Language | 🟡 68/78 features | 10 | 78 |
| Standard library | 🟡 43/48 features | 5 | 48 |
| Compiler | 🟡 7/18 features | 11 | 18 |
| Proofs | 🟡 4/8 features | 4 | 8 |
| Tools | 🟡 22/33 features | 11 | 33 |
| Front end and UI | 🟡 154/178 features | 24 | 178 |
| Backend and servers | 🟡 31/33 features | 2 | 33 |
| Cloud and infrastructure | 🟡 14/72 features | 58 | 72 |
| GPUs, accelerators and Python | 🟡 8/52 features | 44 | 52 |

<!-- /table -->

**ಭಾಷೆ: ಪ್ರತಿ ವೈಶಿಷ್ಟ್ಯ**

**ಮುಗಿದಿದೆ**

<!-- table:list-language-yes -->

| Feature | Status | Proved by, or what is missing | Done on | Issue |
|---|---|---|---|---|
| One owner per value, shared &amp; and exclusive &amp;mut borrows | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Structs, enums and pattern matching | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Generics and traits, with impl Trait and dyn | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Closures that capture by reference or by move | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| async fn, async blocks and await | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Macros by example (macro\_rules!) | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| #[derive] for the standard traits | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Threads, locks and atomics | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| static mut | 🟢 2/2 checkpoints | fn raw\_borrows | 2026-12-21 | #227 |
| include\_bytes! and include\_str! | 🟢 2/2 checkpoints | include\_bytes | 2026-12-22 | #231 |
| Call C functions, and be called from C | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Modules, use paths, glob imports and pub(crate) visibility | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| extern crate and paths into other crates | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Type aliases | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| const and static items | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Thread-local statics | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| const fn evaluated at compile time | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Inline const blocks | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Const generic parameters | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Default type parameters | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| where clauses and supertraits | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Associated types and constants | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Bounds on associated types in place | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Generic associated types | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Higher-ranked trait bounds | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| impl Trait in argument and return position | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Precise capturing of impl Trait | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| impl Trait and async fn in traits | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Trait objects and upcasting to a supertrait | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Any and downcasting | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| ?Sized bounds over slices, str and dyn | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Operator overloading with Add, Index, Deref and the rest | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| From, Into, TryFrom, FromStr, AsRef and Borrow | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Destructors and drop order | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Pinning | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| unsafe blocks, unsafe fn and unsafe traits | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| unsafe extern blocks | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Raw pointers and raw references | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Function pointers | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Functions that never return | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Importing a variadic C function | 🟢 2/2 checkpoints | fn printf | 2026-12-22 | #879 |
| let-else | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| let chains in if and while | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| while let loops | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Labeled loops and blocks, break with a value | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| The ? operator on Result and Option | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| main returning a Result | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Struct update syntax | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Explicit enum discriminants and integer reprs | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Transparent newtypes | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Match guards and or-patterns | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| @ bindings | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Slice patterns with rest | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Inclusive and exclusive range patterns | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Byte, raw, C-string and char literals | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Every integer width up to 128 bits, f32 and f64 | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Local type inference | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Conditional compilation | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Unit tests and should\_panic | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| inline, cold, track\_caller, no\_mangle and export\_name | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Macro fragments and repetitions | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| env!, option\_env!, concat!, stringify!, include\_str!, offset\_of! | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| format!, println!, write! with {:?}, {:#?}, widths and radixes | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Variables named inside format strings | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Tuples and parameter lists of any length | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Non-exhaustive types | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Several named impls of one trait for one type | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Linear types that must be used up | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |

<!-- /table -->

**ನಿರ್ಮಾಣದಲ್ಲಿ**

<!-- table:list-language-dev -->

| Feature | Status | Proved by, or what is missing | Done on | Issue |
|---|---|---|---|---|
| Editions 2015, 2018 and 2021 for .rs files | 🟡 7/9 checkpoints | Left: use \* for the root in 2015; names of 2015 that are keywords since |  | #1500 |
| async closures that lend their captures, and AsyncFn | 🟡 0/2 checkpoints | AsyncFn, AsyncFnMut and AsyncFnOnce bounds work (rattle/tests/dialect/async\_bounds). REFERENCE.md: an async closure can't lend its captures to its future yet, so one that changes a capture is only AsyncFnOnce. |  | #225 |
| Procedural macros (derive, attribute and function-like) | 🟡 0/2 checkpoints | REFERENCE.md lists procedural macros as missing. Needs a design (an RFC) first. |  | #226 |
| union types | 🟡 0/2 checkpoints | A union is defined, made from one field, and read and written by field in unsafe code (tests/dialect/unions). It can't be matched, held by a constant or passed to C by value, and fields of different types must have sizes known where it is declared. |  | #228 |
| repr(C) and repr(packed) layouts | 🟡 0/2 checkpoints | repr(C) works on structs and on enums, and repr(packed) and repr(packed(N)) on structs, tested in rattle/tests/dialect/c\_layouts against rustc's sizes and offsets. A packed struct's field that needs more alignment than N is kept as bytes and copied in and out, which no contract covers. It has to be Copy and of a type that isn't generic, a tuple or pinned, N has to be under 16, and no constant can hold the struct. Still refused: a repr(C) enum where a variant's first field needs less alignment than another variant's fields. MIR has no layout rule for it. |  | #229 |
| Inline assembly (asm!) and core::arch intrinsics | 🟡 0/2 checkpoints | REFERENCE.md lists both as missing. std::arch has a few x86-64 functions in portable code, so that code with a path for them builds (#2077). SIMD and GPU work want core::arch. |  | #230 |
| Build scripts that run before a crate compiles | 🟡 0/2 checkpoints | REFERENCE.md lists build scripts as missing; tied to the package manager design (rfcs/0157-packages.md). |  | #232 |
| Overflow checks that do not stop loops from vectorizing | 🟡 0/2 checkpoints | Overflow checks keep a matmul loop scalar, 10-11x slower than Rust. |  | #108 |
| #[link], extern "system" and statics in extern blocks | 🟡 0/2 checkpoints | Statics in extern "C" blocks work on x86-64 Linux (tests/ffi/statics). REFERENCE.md lists #[link] and extern "system" as refused. |  | #886 |
| Volatile memory access and a custom global allocator | 🟡 0/2 checkpoints | Volatile reads and writes work (rattle/tests/dialect/volatile). GlobalAlloc is still refused. |  | #886 |

<!-- /table -->

**ಯೋಜನೆಯಲ್ಲಿಲ್ಲ**

<!-- table:list-language-no -->

| Feature | Status | Proved by, or what is missing | Done on | Issue |
|---|---|---|---|---|
| Panics that unwind and run destructors | 🔴 Not planned | By default a panic aborts and nothing unwinds, so proofs never need an unwind path, and catch\_unwind can't catch a panic. A program built with --unproved --panic unwind runs its destructors, and catch\_unwind, join and a poisoned lock work as in Rust (rfcs/2080-unwinding.md). One difference stays: a panic that leaves a destructor always ends that program, and Rust unwinds unless another panic runs the destructor. |  |  |

<!-- /table -->

**ಸ್ಟ್ಯಾಂಡರ್ಡ್ ಲೈಬ್ರರಿ: ಪ್ರತಿ ವೈಶಿಷ್ಟ್ಯ**

**ಮುಗಿದಿದೆ**

<!-- table:list-library-yes -->

| Feature | Status | Proved by, or what is missing | Done on | Issue |
|---|---|---|---|---|
| Vec, String, HashMap, BTreeMap, VecDeque, BinaryHeap and sets | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Files and directories | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| TCP and UDP sockets, IP addresses, DNS lookup | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| An async runtime: executor, timers and non-blocking sockets | 🟢 2/2 checkpoints | many\_streams\_progress\_at\_once\_on\_one\_thread | 2026-12-21 | #240 |
| Calendar dates, time zones and HTTP dates | 🟢 2/2 checkpoints | a\_zone\_file\_and\_its\_rule\_give\_the\_offset\_at\_each\_instant | 2026-12-20 | #241 |
| Monotonic and system clocks, durations | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Secure random numbers from the OS | 🟢 2/2 checkpoints | the\_real\_source\_gives\_fresh\_bytes\_for\_every\_size\_and\_past\_one\_read\_of\_the\_kernel | 2026-12-22 | #242 |
| SHA-2, HMAC and constant-time compare | 🟢 2/2 checkpoints | hmac\_known\_answers | 2026-12-20 | #243 |
| Option and Result with their combinators | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Iterator adapters: map, filter, zip, fold, flat\_map, peekable, step\_by, rev | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Slice methods: sort, binary\_search, chunks, windows | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| str and String: split, trim, parse, chars, char\_indices, UTF-8 | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| char methods and conversions | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Checked, wrapping and saturating arithmetic, bit counts, byte order | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Float math and constants | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Ordering, Reverse, Hash and Hasher | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Display and Debug, formatter builders | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| The Error trait and boxed errors | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Read, Write, BufRead, BufReader, BufWriter, Cursor, Seek, stdin and stdout | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Path, PathBuf, OsString, env::args and env::var | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| env::set\_var and env::remove\_var | 🟢 2/2 checkpoints | fn are\_listed | 2026-12-23 | #1152 |
| CString, CStr and OsStr | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Box, Rc, Arc, Weak and Cow | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Cell, RefCell, OnceCell | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Mutex, RwLock, Condvar, Barrier, Once, OnceLock, LazyLock | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Atomic integers and fences | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Channels between threads | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Scoped threads, park, sleep, yield, available\_parallelism | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Future, Waker and Context | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| mem::swap/take/replace, MaybeUninit, ManuallyDrop, NonNull, PhantomData | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Exit codes and panic hooks | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Portable SIMD vectors | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| IPv6 addresses and DNS lookups | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Socket timeouts, non-blocking mode and shutdown | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Unix domain sockets: streams, listeners and datagrams | 🟢 2/2 checkpoints | Rattle's own test suite | 2026-12-23 |  |
| Directories, metadata, permissions, symlinks and canonical paths | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Telling whether a stream is a terminal | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Handling Unix signals | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Layouts and raw allocation | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Optimizer hints | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Array methods: map, from\_fn, iteration by value | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| The map entry API | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| VecDeque, BinaryHeap and LinkedList | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |

<!-- /table -->

**ನಿರ್ಮಾಣದಲ್ಲಿ**

<!-- table:list-library-dev -->

| Feature | Status | Proved by, or what is missing | Done on | Issue |
|---|---|---|---|---|
| String, maps, Rc and Arc take an allocator | 🟡 4/8 checkpoints | Left: String; the maps; Rc; Arc |  | #238 |
| mmap, mprotect and io\_uring on Linux | 🟡 1/4 checkpoints | Left: mprotect; file mappings; io\_uring |  | #239 |
| Every stable method of the usual std types | 🟡 1/3 checkpoints | Left: the rarer methods; an allocator for String and the maps and VecDeque and Rc and Arc |  | #881 |
| Start a child process | 🟡 0/2 checkpoints | REFERENCE.md: the standard library can't start a process. |  | #237 |
| Backtraces that name the calls that led to a point | 🟡 0/2 checkpoints | On x86-64 Linux it names the calls in every kind of build, without those that the optimizer inlined. No file or line yet, and unsupported on Windows, macOS and in a browser. |  | #1494 |

<!-- /table -->

**ಕಂಪೈಲರ್: ಪ್ರತಿ ವೈಶಿಷ್ಟ್ಯ**

**ಮುಗಿದಿದೆ**

<!-- table:list-compiler-yes -->

| Feature | Status | Proved by, or what is missing | Done on | Issue |
|---|---|---|---|---|
| Compile a program to a native Linux x86-64 executable | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Error messages that name the cause and where | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Panic messages that say what went wrong (index and length) | 🟢 2/2 checkpoints | index out of bounds: the len is 2 but the index is 2 | 2026-12-21 | #125 |
| Compile only the parts of a crate that changed | 🟢 2/2 checkpoints | Rattle's own test suite | 2026-12-23 |  |
| Optimized builds | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Run a program in an interpreter that checks undefined behavior | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Start a new crate from the command line | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |

<!-- /table -->

**ನಿರ್ಮಾಣದಲ್ಲಿ**

<!-- table:list-compiler-dev -->

| Feature | Status | Proved by, or what is missing | Done on | Issue |
|---|---|---|---|---|
| A first hello world built and timed against Rust | 🟡 2/5 checkpoints | Left: built with a verified compiler; a check that fails when a number moves; the tutorial |  | #1371 |
| Cross-compile to iOS, Android and RISC-V through an LLVM backend (unproved) | 🟡 1/6 checkpoints | Left: L1 integers on x86-64 Linux; L2 memory and structs; L3 RISC-V Linux; L5 iOS; L6 Android |  | #779 |
| Download a prebuilt compiler and checker | 🟡 3/9 checkpoints | Left: the release key set by the owner; the notices of everything linked into the compiler in the package; a published release; macOS - a package once the compiler runs there; the checker in the package; package managers |  | #1371 |
| Bootstrap the compiler from source and get the same bytes | 🟡 0/2 checkpoints | Two machines got the same bytes from source at 163b03906 (rattle/docs/bootstrap-linux.md). The weekly bootstrap.yml now builds it twice and compares the bytes. It stays No until that has passed once. |  | #233 |
| Build a library that C can link: shared and static | 🟡 0/2 checkpoints | On x86-64 Linux, rattle\_shared\_library makes a .so, and rattle\_static\_library or `rattle archive` an .a. There is no .dylib or .dll, and cargo-rattle can't ask for either. |  | #1363 |
| Link-time optimization across crates | 🟡 0/2 checkpoints | Each unit is optimized by itself. |  | #1364 |
| Profile-guided optimization | 🟡 0/2 checkpoints | There is no way to record a profile or to use one. |  | #1364 |
| Debug information: line tables and unwind tables | 🟡 0/2 checkpoints | REFERENCE.md: `rattle build --unproved -g` maps each function to the line of its `fn` and gives the types of its parameters and result, but does not map the statements inside or give local variables; no unwind tables, and proved builds have no line tables. |  | #234 |
| Machine-readable diagnostics for tools and agents | 🟡 0/2 checkpoints | Not finished |  | #127 |
| Large return values as cheap as in Rust | 🟡 0/2 checkpoints | Large inline return values cost about 2.5x in a router hot path. |  | #95 |
| Warnings and lint levels | 🟡 0/2 checkpoints | `rattle lint` finds unused variables, parameters, private items, imports and `mut`, and an unused Result or #[must\_use] of a function of the same crate, and a use of the crate's own deprecated items. It also finds code after a return, break or continue, needless parentheses and unusual names. It obeys allow, warn, deny, forbid and expect, and reports an unfulfilled #[expect] of unused\_variables and unused\_mut where it can be sure. Still missing: warnings from an ordinary build, an unused result or a deprecated item of another crate, #[must\_use] on a type, a deprecated field or method that needs types, code after a call that never returns, and an unfulfilled #[expect] of any other lint. |  | #878 |

<!-- /table -->

**ಯೋಜನೆಯಲ್ಲಿಲ್ಲ**

<!-- table:list-compiler-no -->

| Feature | Status | Proved by, or what is missing | Done on | Issue |
|---|---|---|---|---|
| A stack overflow prints a message instead of a bare trap | 🔴 Not planned | No write before the trap can be proved to come back, so the runtime stays silent (RFC 1309). `cargo rattle run`, `test` and `bench` say after the program what a trap without a panic message probably means. |  |  |

<!-- /table -->

**ಪುರಾವೆಗಳು: ಪ್ರತಿ ವೈಶಿಷ್ಟ್ಯ**

**ಮುಗಿದಿದೆ**

<!-- table:list-proofs-yes -->

| Feature | Status | Proved by, or what is missing | Done on | Issue |
|---|---|---|---|---|
| Every program is proved free of undefined behavior | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Contracts: requires, ensures, invariants, total | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Proofs reach the machine code (assurance level A3) | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| AnTT, the small checker every proof goes through | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |

<!-- /table -->

**ನಿರ್ಮಾಣದಲ್ಲಿ**

<!-- table:list-proofs-dev -->

| Feature | Status | Proved by, or what is missing | Done on | Issue |
|---|---|---|---|---|
| Contracts for the whole standard library | 🟡 2/3 checkpoints | Left: contracts for every module |  | #235 |
| A proved model of ARM64 (A64) to carry proofs to ARM machine code | 🟡 1/3 checkpoints | Left: the rest of integer user mode; the same model in AnTT |  | #7 |
| Generated proofs that always check | 🟡 0/2 checkpoints | REFERENCE.md: some valid functions get 'the proof generated doesn't check'. |  | #31 |
| Proofs of very large crates in one run | 🟡 0/2 checkpoints | REFERENCE.md: 3,000 generated functions take over half of AnTT's step limit. |  | #236 |

<!-- /table -->

**ಸಾಧನಗಳು: ಪ್ರತಿ ವೈಶಿಷ್ಟ್ಯ**

**ಮುಗಿದಿದೆ**

<!-- table:list-tooling-yes -->

| Feature | Status | Proved by, or what is missing | Done on | Issue |
|---|---|---|---|---|
| A source formatter whose output is proved to keep the program | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| A language server for AnTT proofs | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Syntax highlighting grammars (TextMate, tree-sitter) | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| antt check of a project writes the project YAML notes its repository lacks; they are mandatory | 🟢 2/2 checkpoints | a\_check\_of\_a\_project\_writes\_the\_missing\_notes | 2026-12-22 |  |
| Profiles that name inlined functions | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| One command that runs a crate's tests | 🟢 2/2 checkpoints | test\_runs\_every\_test\_target\_and\_sums\_the\_counts | 2026-12-22 | #245 |
| Tests, examples, benches and several programs in one package | 🟢 2/2 checkpoints | test\_bin\_and\_example\_each\_start\_the\_right\_program | 2026-12-23 | #1366 |
| API docs generated from doc comments | 🟢 2/2 checkpoints | each\_public\_module\_gets\_a\_page\_linked\_from\_its\_parent | 2026-12-21 | #246 |
| Doc links to enum variants and public named struct fields | 🟢 2/2 checkpoints | public\_type\_members\_have\_links\_on\_their\_types\_page | 2026-12-24 | #1801 |
| Benchmarks | 🟢 2/2 checkpoints | test\_a\_program\_is\_built\_with\_the\_library\_and\_timed\_and\_compared | 2026-12-23 | #880 |
| Code coverage reports | 🟢 2/2 checkpoints | test\_how\_often\_each\_line\_ran | 2026-12-24 | #880 |
| Fuzz testing of a user's crate | 🟢 2/2 checkpoints | test\_coverage\_leads\_to\_a\_panic\_behind\_five\_conditions | 2026-12-23 | #880 |
| Examples in doc comments run as tests | 🟢 2/2 checkpoints | test\_each\_example\_is\_built\_and\_run | 2026-12-23 | #880 |
| Hermetic builds of many crates | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Prove a program's largest stack depth | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Pack a package into an archive with its checksum | 🟢 2/2 checkpoints | test\_pack\_writes\_archive\_with\_manifest\_and\_sha256 | 2026-12-20 |  |
| Warn when a dependency has a known vulnerability | 🟢 2/2 checkpoints | test\_a\_known\_vulnerability\_in\_the\_lock\_exits\_nonzero | 2026-12-21 | #1156 |
| Add a dependency from the command line | 🟢 2/2 checkpoints | test\_add\_writes\_entry\_and\_rechecks\_sha256 | 2026-12-20 |  |
| Print the dependency graph | 🟢 2/2 checkpoints | test\_the\_tree\_is\_drawn\_like\_cargo\_tree | 2026-12-22 |  |
| Copy every dependency's source into the repo | 🟢 2/2 checkpoints | test\_every\_package\_is\_copied\_into\_its\_folder\_and\_the\_paths\_are\_printed | 2026-12-22 |  |
| Machine-readable package and dependency data | 🟢 2/2 checkpoints | test\_format\_version\_and\_one\_line | 2026-12-22 |  |
| A command that runs again after each change | 🟢 2/2 checkpoints | test\_a\_save\_starts\_one\_more\_run | 2026-12-28 |  |

<!-- /table -->

**ನಿರ್ಮಾಣದಲ್ಲಿ**

<!-- table:list-tooling-dev -->

| Feature | Status | Proved by, or what is missing | Done on | Issue |
|---|---|---|---|---|
| A package manager: depend on other people's crates by version | 🟡 2/3 checkpoints | Left: an index that is online |  | #1381 |
| Try the language in a browser | 🟡 0/2 checkpoints | stack/playground is a page of recorded examples. Neither the compiler nor antt runs in the browser. |  | #1370 |
| A language server for Rattle source in editors | 🟡 0/2 checkpoints | stack/lsp shows the compiler's errors as you type and answers hover, go to definition, completion, references and document symbols by name and scope. With rattle analysis, hover and go to definition can use the compiler's choice of method. Rename still refuses ambiguous calls. Code actions are missing. antt-lsp serves AnTT files. |  | #1163 |
| Editor help that knows types: methods, code actions, inlay hints and signature help | 🟡 0/2 checkpoints | With rattle analysis, stack/lsp can use the compiler's choice of method for hover and go to definition. Code actions, inlay hints and signature help are missing. |  | #1365 |
| An agent toolkit for proofs (MCP server, CI action, benchmark) | 🟡 0/2 checkpoints | Not finished |  | #128 |
| A linter with style and correctness checks | 🟡 0/2 checkpoints | Besides the compiler's own lints (see compiler-warnings), `rattle lint` has eleven of Clippy's by the same names: eq\_op, never\_loop, self\_assignment, collapsible\_if, collapsible\_else\_if, needless\_bool, needless\_return, redundant\_field\_names, redundant\_static\_lifetimes, unused\_unit and wildcard\_in\_or\_patterns, and the groups clippy::all, style, complexity and correctness. Clippy has several hundred. It also suggests loop for while true. It knows no types, so every lint that needs one is missing. |  | #878 |
| Workspaces, feature flags and a lock file | 🟡 0/2 checkpoints | cargo rattle supports workspaces and a shared Rattle.lock.json, but manifest feature flags are still missing. |  | #897 |
| Publish a package to a shared index | 🟡 0/2 checkpoints | cargo rattle publish writes the entry for an index, with tests against a sample one; no index is online yet. |  | #1381 |
| Search the package index from the command line | 🟡 0/2 checkpoints | cargo rattle search reads an index, with tests against a sample one; no index is online yet. |  | #1381 |
| Build and install a binary package | 🟡 0/2 checkpoints | `cargo rattle install` builds a program in a local module with Bazel and copies it; it cannot install a package by name yet. |  | #897 |
| Move dependencies to newer versions within their bounds | 🟡 0/2 checkpoints | `cargo rattle update` works against an index folder; the public index holds no package yet (#405). |  | #897 |

<!-- /table -->

**ಬ್ಯಾಕ್‌ಎಂಡ್ ಮತ್ತು ಸರ್ವರ್: ಪ್ರತಿ ವೈಶಿಷ್ಟ್ಯ**

**ಮುಗಿದಿದೆ**

<!-- table:list-backend-yes -->

| Feature | Status | Proved by, or what is missing | Done on | Issue |
|---|---|---|---|---|
| Parse HTTP/1.1 request heads strictly, refusing smuggling tricks | 🟢 2/2 checkpoints | malformed\_heads\_are\_refused | 2026-12-20 |  |
| Parse a head that arrives in pieces | 🟢 2/2 checkpoints | every\_prefix\_of\_a\_head\_is\_incomplete\_never\_refused | 2026-12-20 |  |
| An HTTP parser proved against a written grammar | 🟢 2/2 checkpoints | test\_this\_tree\_passes | 2026-12-22 | #151 |
| Build responses that carry the real length and refuse header injection | 🟢 2/2 checkpoints | responses\_carry\_the\_real\_length\_and\_refuse\_split\_headers | 2026-12-20 |  |
| A router with path parameters and 405 with Allow | 🟢 2/2 checkpoints | a\_path\_with\_other\_methods\_lists\_them | 2026-12-20 |  |
| JSON: strict decode, compact encode, round trip | 🟢 2/2 checkpoints | decode\_reads\_back\_what\_encode\_wrote | 2026-12-20 |  |
| Turn structs to and from JSON without hand-written code | 🟢 2/2 checkpoints | a\_record\_writes\_its\_fields\_in\_order\_and\_reads\_them\_back | 2026-12-20 | #267 |
| Serve HTTP over TCP with limits on body size and connections | 🟢 2/2 checkpoints | the\_server\_answers\_over\_a\_real\_socket\_and\_survives\_a\_panic | 2026-12-20 |  |
| Answer 503 past the connection limit instead of falling over | 🟢 2/2 checkpoints | past\_the\_connection\_limit\_a\_new\_connection\_gets\_503 | 2026-12-20 |  |
| A handler that panics gets 500 and the server keeps running | 🟢 2/2 checkpoints | a\_panicking\_handler\_gets\_500 | 2026-12-20 |  |
| An example app: accounts, a page and a JSON API from the whole stack | 🟢 2/2 checkpoints | a\_person\_signs\_up\_and\_keeps\_notes\_through\_the\_api | 2026-12-20 |  |
| Keep-alive: many requests on one connection | 🟢 2/2 checkpoints | two\_requests\_share\_one\_connection\_until\_one\_asks\_to\_close | 2026-12-19 |  |
| Chunked transfer encoding and streamed bodies | 🟢 2/2 checkpoints | a\_streamed\_response\_is\_chunked\_for\_http\_1\_1\_and\_until\_close\_for\_http\_1\_0 | 2026-12-19 |  |
| An async server instead of a thread per connection | 🟢 2/2 checkpoints | a\_slow\_reader\_does\_not\_hold\_the\_event\_loop | 2026-12-22 | #270 |
| HTTP/3 over QUIC | 🟢 2/2 checkpoints | a\_client\_gets\_the\_answers\_that\_it\_would\_get\_over\_http\_2 | 2026-12-22 | #273 |
| WebSockets | 🟢 2/2 checkpoints | three\_messages\_come\_back\_in\_order\_and\_the\_close\_is\_clean | 2026-12-20 | #274 |
| Serve static files with ETag and Range | 🟢 2/2 checkpoints | files\_are\_served\_over\_a\_real\_socket\_with\_etag\_range\_and\_conditions | 2026-12-20 |  |
| Middleware: logging, timeouts, CORS, compression | 🟢 2/2 checkpoints | text\_is\_compressed\_for\_a\_client\_that\_accepts\_gzip | 2026-12-20 | #276 |
| Limit how many requests a client may make | 🟢 2/2 checkpoints | a\_burst\_passes\_and\_the\_next\_is\_refused\_with\_the\_time\_to\_wait | 2026-12-23 |  |
| Refuse requests that another site makes with a user's cookies | 🟢 2/2 checkpoints | cross\_site\_same\_site\_and\_unknown\_values\_are\_refused | 2026-12-23 |  |
| Cookies and signed sessions | 🟢 2/2 checkpoints | a\_session\_goes\_through\_the\_server\_and\_back | 2026-12-19 |  |
| Authentication: password hashing and bearer tokens | 🟢 2/2 checkpoints | the\_hs256\_example\_of\_rfc\_7515\_verifies | 2026-12-20 | #278 |
| Graceful shutdown on SIGTERM: finish open requests, then stop | 🟢 2/2 checkpoints | a\_signal\_finishes\_the\_request\_in\_flight\_and\_then\_serve\_returns | 2026-12-27 | #279 |
| An HTTP client | 🟢 2/2 checkpoints | the\_client\_talks\_to\_the\_stack\_server | 2026-12-19 | #280 |
| An embedded SQL database | 🟢 2/2 checkpoints | what\_committed\_is\_there\_when\_it\_opens\_again | 2026-12-21 |  |
| A Postgres client | 🟢 2/2 checkpoints | a\_session\_signs\_in\_with\_scram\_asks\_and\_ends\_in\_order | 2026-12-20 |  |
| An ORM: tables as structs, and queries that the compiler checks | 🟢 2/2 checkpoints | the\_embedded\_database\_passes\_the\_suite | 2026-12-23 | #69 |
| Structured logs and traces | 🟢 2/2 checkpoints | a\_line\_is\_time\_level\_message\_then\_the\_fields | 2026-12-20 |  |
| Configuration from the environment and arguments | 🟢 2/2 checkpoints | Rattle's own test suite |  |  |
| Background jobs and scheduled tasks | 🟢 2/2 checkpoints | a\_queue\_retries\_failures\_with\_doubling\_waits\_and\_shuts\_down\_gracefully | 2026-12-20 | #284 |
| One-time codes from an authenticator app (TOTP and HOTP) | 🟢 2/2 checkpoints | totp\_gives\_the\_values\_of\_rfc\_6238\_appendix\_b\_for\_the\_three\_hashes | 2026-12-21 |  |

<!-- /table -->

**ನಿರ್ಮಾಣದಲ್ಲಿ**

<!-- table:list-backend-dev -->

| Feature | Status | Proved by, or what is missing | Done on | Issue |
|---|---|---|---|---|
| HTTPS (TLS 1.3) | 🟡 2/4 checkpoints | Left: runs against more clients; an outside review |  | #271 |
| HTTP/2 | 🟡 5/6 checkpoints | Left: runs against more clients |  | #272 |

<!-- /table -->

**ಕ್ಲೌಡ್ ಮತ್ತು ಮೂಲಸೌಕರ್ಯ: ಪ್ರತಿ ವೈಶಿಷ್ಟ್ಯ**

**ಮುಗಿದಿದೆ**

<!-- table:list-cloud-yes -->

| Feature | Status | Proved by, or what is missing | Done on | Issue |
|---|---|---|---|---|
| A minimal container image: static binary, scratch base, non-root | 🟢 2/2 checkpoints | 65534 | 2026-12-20 |  |
| Deploy templates for common hosts (Fly, Cloud Run, Kubernetes) | 🟢 2/2 checkpoints | each\_file\_names\_the\_image\_port\_and\_health\_path | 2026-12-20 |  |
| Serverless functions | 🟢 2/2 checkpoints | the\_loop\_answers\_each\_invocation\_and\_reports\_a\_bad\_one | 2026-12-20 |  |
| Health checks and metrics endpoints | 🟢 2/2 checkpoints | the\_endpoints\_work\_over\_a\_real\_socket | 2026-12-19 |  |
| AWS: a deploy file for containers on ECS | 🟢 2/2 checkpoints | an\_ecs\_template\_has\_the\_service\_and\_its\_two\_roles | 2026-12-23 |  |
| Oracle Cloud: a deploy file for Container Instances | 🟢 2/2 checkpoints | an\_oracle\_instance\_runs\_without\_root\_on\_a\_read\_only\_root | 2026-12-23 |  |
| AI models hosted by a cloud, called from a server | 🟢 2/2 checkpoints | a\_recorded\_answer\_is\_read\_whole\_and\_streamed | 2026-12-23 | #1431 |
| GitHub: publish built programs as a release | 🟢 2/2 checkpoints | test\_every\_built\_file\_is\_published\_with\_its\_sum | 2026-12-23 | #1433 |
| Sign in with any OpenID Connect provider | 🟢 2/2 checkpoints | a\_person\_signs\_in | 2026-12-23 | #1408 |
| Check a provider's ID token (RS256 and ES256 signatures) | 🟢 2/2 checkpoints | the\_examples\_of\_openid\_connect\_core\_verify | 2026-12-22 | #1375 |
| Read the signed-in person's name and email from the provider | 🟢 2/2 checkpoints | the\_name\_and\_the\_address\_come\_from\_the\_provider\_and\_may\_be\_missing | 2026-12-23 | #1414 |
| Stay signed in: renew a provider's token | 🟢 2/2 checkpoints | a\_renewal\_leaves\_the\_refresh\_token\_to\_use\_next | 2026-12-23 | #1414 |
| Sign out at the provider: revoke its token | 🟢 2/2 checkpoints | a\_token\_that\_was\_given\_back\_is\_dead | 2026-12-23 | #1414 |
| Cloud save on your own server | 🟢 2/2 checkpoints | two\_devices\_in\_conflict\_over\_the\_network | 2026-12-23 | #1434 |

<!-- /table -->

**ನಿರ್ಮಾಣದಲ್ಲಿ**

<!-- table:list-cloud-dev -->

| Feature | Status | Proved by, or what is missing | Done on | Issue |
|---|---|---|---|---|
| Google Cloud: read and write Cloud Storage from a Rattle server | 🟡 3/4 checkpoints | Left: a run that stores and reads an object in a real bucket |  | #1417 |
| AWS: read and write S3 with signed requests from a Rattle server | 🟡 3/4 checkpoints | Left: a run against AWS |  | #1416 |
| Oracle Cloud: read and write Object Storage | 🟡 2/3 checkpoints | Left: a run against Oracle Cloud |  | #1416 |
| Backblaze: read and write B2 storage | 🟡 2/3 checkpoints | Left: a run against Backblaze |  | #1416 |
| The Kubernetes deploy file run on GKE, EKS, AKS and OKE | 🟡 1/5 checkpoints | Left: Google Cloud - a run on GKE; AWS - a run on EKS; Azure - a run on AKS; Oracle Cloud - a run on OKE |  | #1423 |
| Google Cloud: serverless functions | 🟡 1/2 checkpoints | Left: a run on Cloud Run |  | #1421 |
| Azure: serverless functions | 🟡 1/2 checkpoints | Left: a run in the Azure Functions host |  | #1421 |
| Oracle Cloud: serverless functions | 🟡 1/2 checkpoints | Left: a run on Oracle Cloud |  | #1421 |
| Managed Postgres on each cloud, over TLS | 🟡 2/6 checkpoints | Left: Google Cloud - a run against Cloud SQL; AWS - a run against RDS; Azure - a run against Azure Database; Oracle Cloud - a run against OCI PostgreSQL |  | #1422 |
| Push images to each cloud's own registry | 🟡 2/4 checkpoints | Left: a real run for each cloud that is linked in the pull request; Oracle Cloud |  | #1424 |
| Read secrets from each cloud's secret store | 🟡 2/4 checkpoints | Left: a run that reads a real secret in each cloud; keys and tokens from the metadata service |  | #1425 |
| Message queues: send and receive jobs | 🟡 1/3 checkpoints | Left: a run against a real queue; the queues of the other clouds |  | #1426 |
| Run a job on a schedule from the cloud | 🟡 1/3 checkpoints | Left: a run with a job of the real scheduler; the schedulers of the other clouds |  | #1426 |
| Publish a static site to storage behind a CDN | 🟡 2/3 checkpoints | Left: a run that publishes a site to a real bucket behind a CDN |  | #1427 |
| Send logs and metrics to each cloud's monitoring | 🟡 2/3 checkpoints | Left: a run against the monitoring of each cloud |  | #1428 |
| Deploy from GitHub Actions to each cloud | 🟡 2/4 checkpoints | Left: a real run for each cloud that is linked in the pull request; Oracle Cloud |  | #1424 |
| Describe the whole setup as code | 🟡 2/4 checkpoints | Left: a run that makes the setup in a real project; a setup for the other clouds |  | #1423 |
| AWS: Lambda@Edge functions beside the CDN | 🟡 3/6 checkpoints | Left: a run on the real service; another bucket as the origin; the deploy file |  | #70 |
| Cloudflare: read and write R2 storage | 🟡 2/3 checkpoints | Left: a run against Cloudflare |  | #1416 |
| Build and smoke-test the image on x86-64 and arm64 in CI | 🟡 0/2 checkpoints | The image is built and smoke-tested on x86-64 (.github/workflows/stack-cloud.yml). Rattle can't compile programs for Linux ARM64 yet, so there is no arm64 image. |  | #292 |
| Publish signed images to a registry | 🟡 0/2 checkpoints | Publishing needs the owner's approval; nothing is pushed today. |  | #285 |
| Azure: a deploy file for Container Apps | 🟡 0/2 checkpoints | No Azure deploy file yet. |  | #70 |
| Azure: read and write Blob Storage | 🟡 0/2 checkpoints | No Azure storage client yet. |  | #70 |
| Document and key-value databases of the clouds | 🟡 0/2 checkpoints | DynamoDB only (`stack/cloud-db`). Firestore and Cosmos DB are missing. |  | #1429 |
| Data warehouses: load rows and run queries | 🟡 0/2 checkpoints | No client yet. |  | #1430 |
| Google Cloud: Spanner database | 🟡 0/2 checkpoints | No client yet. |  | #1432 |
| AWS: Aurora DSQL database | 🟡 0/2 checkpoints | No client yet, and no signed sign-in tokens for it. |  | #1422 |
| Azure: sign in with Entra ID | 🟡 0/2 checkpoints | The settings are in stack/openid; nobody has signed in with a real account yet. |  | #1409 |
| Oracle Cloud: Autonomous Database | 🟡 0/2 checkpoints | No Oracle Database driver yet. |  | #70 |
| Backblaze: the native B2 API, beside the S3 one | 🟡 0/2 checkpoints | No client yet. |  | #70 |
| GitHub: sign in with GitHub | 🟡 0/2 checkpoints | stack/openid does it against a test provider; nobody has signed in with a real account yet. |  | #1411 |
| Sign in with Google on a website | 🟡 0/2 checkpoints | The settings are in stack/openid; nobody has signed in with a real account yet. |  | #1409 |
| Sign in with Apple on a website | 🟡 0/2 checkpoints | The settings are in stack/openid; nobody has signed in with a real account yet. |  | #1410 |
| Sign in with Facebook | 🟡 0/2 checkpoints | No client yet. |  | #1411 |
| Sign in with Amazon | 🟡 0/2 checkpoints | No client yet. |  | #1411 |
| Sign in with X | 🟡 0/2 checkpoints | No client yet. |  | #1411 |
| Sign in with Discord | 🟡 0/2 checkpoints | stack/openid does it against a test provider; nobody has signed in with a real account yet. |  | #1411 |
| Sign in with LinkedIn | 🟡 0/2 checkpoints | No client yet. |  | #1409 |
| Sign in with GitLab | 🟡 0/2 checkpoints | The settings are in stack/openid; nobody has signed in with a real account yet. |  | #1409 |
| Sign in with Steam: website, session tickets, player name | 🟡 0/2 checkpoints | No client yet. |  | #1412 |
| Sign in from an app through the system's browser | 🟡 0/2 checkpoints | No client yet. |  | #1413 |
| Sign in with Google from an app | 🟡 0/2 checkpoints | No client yet. |  | #1413 |
| Sign in with Apple from an app, with the system's own sheet | 🟡 0/2 checkpoints | No client yet. |  | #1413 |
| Sign in with a passkey (WebAuthn) | 🟡 0/2 checkpoints | No client yet. |  | #1415 |
| Cloud save: Google Drive app folder and Play Games | 🟡 0/2 checkpoints | No client yet. |  | #1435 |
| Cloud save: iCloud and Game Center | 🟡 0/2 checkpoints | No client yet. |  | #1436 |
| Cloud save: OneDrive app folder and Xbox | 🟡 0/2 checkpoints | No client yet. |  | #1437 |
| Cloud save: Steam Cloud | 🟡 0/2 checkpoints | No client yet. |  | #1438 |
| Scores and achievements: Google Play Games | 🟡 0/2 checkpoints | No client yet. |  | #1435 |
| Scores and achievements: Game Center | 🟡 0/2 checkpoints | No client yet. |  | #1436 |
| Scores and achievements: Xbox | 🟡 0/2 checkpoints | No client yet. |  | #1437 |
| Scores and achievements: Steam | 🟡 0/2 checkpoints | No client yet. |  | #1438 |
| Cloudflare: a deploy file for Containers | 🟡 0/2 checkpoints | No Cloudflare deploy file yet; a container there is started by a Worker. |  | #1420 |
| Cloudflare: serverless functions (Workers) | 🟡 0/2 checkpoints | Only the AWS Lambda loop exists (cloud-serverless); a Worker is a Wasm module. |  | #1419 |
| Google Cloud: Service Extensions plugins beside the CDN | 🟡 0/2 checkpoints | Nothing builds a Proxy-Wasm plugin yet. |  | #70 |
| Cloudflare: Workers in front of the CDN cache | 🟡 0/2 checkpoints | Needs infra-functions-cloudflare first. |  | #1419 |
| Cloudflare: D1, SQLite as a service | 🟡 0/2 checkpoints | No client yet. |  | #1420 |
| Cloudflare: Durable Objects, state kept beside the code | 🟡 0/2 checkpoints | Needs infra-functions-cloudflare first. |  | #1420 |

<!-- /table -->

**GPU, ಆಕ್ಸೆಲರೇಟರ್ ಮತ್ತು Python: ಪ್ರತಿ ವೈಶಿಷ್ಟ್ಯ**

**ಮುಗಿದಿದೆ**

<!-- table:list-compute-yes -->

| Feature | Status | Proved by, or what is missing | Done on | Issue |
|---|---|---|---|---|
| NVIDIA: call cuBLAS | 🟢 2/2 checkpoints | cublas\_multiplies\_packed\_rectangular\_matrices | 2026-12-29 | #297 |
| Use several devices at once | 🟢 2/2 checkpoints | devices\_get\_balanced\_parts\_in\_order | 2026-12-27 | #1440 |
| A formal model of SPIR-V, for proofs about kernels | 🟢 2/2 checkpoints | test\_vector\_vulkan | 2026-12-25 | #1441 |
| A failed launch or copy comes back as a Rattle error | 🟢 2/2 checkpoints | launch\_and\_copy\_errors\_keep\_the\_driver\_call\_and\_code | 2026-12-29 | #1443 |
| 32-bit float maths in kernels | 🟢 2/2 checkpoints | compare | 2026-12-25 | #1445 |
| 16-bit float maths in kernels (FP16 and BF16) | 🟢 2/2 checkpoints | native\_arithmetic | 2026-12-25 | #1445 |
| 8-bit integer maths in kernels | 🟢 2/2 checkpoints | compare | 2026-12-25 | #1445 |
| Use the chips of several machines together | 🟢 2/2 checkpoints | remote\_parts\_return\_to\_their\_own\_places | 2026-12-27 | #1440 |

<!-- /table -->

**ನಿರ್ಮಾಣದಲ್ಲಿ**

<!-- table:list-compute-dev -->

| Feature | Status | Proved by, or what is missing | Done on | Issue |
|---|---|---|---|---|
| Run kernels on NVIDIA GPUs (CUDA-compatible PTX, not a CUDA clone) | 🟡 1/3 checkpoints | Left: a run on Linux; PTX made from Rattle code |  | #297 |
| Write Python extension modules and ship wheels | 🟡 1/4 checkpoints | Left: C layout for structs; an extension module; a wheel |  | #302 |
| PyTorch operators written in Rattle (torch.library) | 🟡 2/3 checkpoints | Left: the test run against the joined library |  | #303 |
| NVIDIA: load a kernel, copy memory and launch it | 🟡 1/3 checkpoints | Left: a run on Linux; the same from a Rattle program |  | #297 |
| A formal model of PTX, for proofs about kernels | 🟡 3/5 checkpoints | Left: the rest of PTX; the weaker order of memory |  | #22 |
| Hand-tuned kernels in each chip maker's own kernel language | 🟡 1/3 checkpoints | Left: NVIDIA - the same from Rattle code; Other chips - the same for the other makers |  | #1442 |
| Copy data to a chip and back | 🟡 1/4 checkpoints | Left: NVIDIA - a run on Linux; NVIDIA - the same from a Rattle program; Other chips - the same for the other makers |  | #22 |
| Pinned host memory, for faster copies to a GPU | 🟡 1/4 checkpoints | Left: NVIDIA - a run on Linux; NVIDIA - the same from a Rattle program; Other chips - the same for the other makers |  | #22 |
| Start work on a chip and go on without waiting for it | 🟡 3/4 checkpoints | Left: Other chips - the same for the other makers |  | #1443 |
| Wait for work on a chip to finish, and time it | 🟡 3/4 checkpoints | Left: Other chips - the same for the other makers |  | #1443 |
| Memory and barriers shared by a group of GPU threads | 🟡 1/3 checkpoints | Left: NVIDIA - the same from Rattle code; Other chips - the same for the other makers |  | #1444 |
| Atomic operations inside a kernel | 🟡 1/4 checkpoints | Left: NVIDIA - the other operations; NVIDIA - the same from Rattle code; Other chips - the same for the other makers |  | #1444 |
| Use the matrix units of a chip | 🟡 1/3 checkpoints | Left: NVIDIA - the same from Rattle code; Other chips - the same for the other makers |  | #1446 |
| Call the chip makers' neural network libraries | 🟡 1/3 checkpoints | Left: NVIDIA - the same from Rattle code; Other chips - the same for the other makers |  | #1446 |
| Reductions: one result from a whole array | 🟡 1/3 checkpoints | Left: NVIDIA - the same from Rattle code; Other chips - the same for the other makers |  | #1447 |
| Rattle kernels show up in the chip maker's profiler | 🟡 1/2 checkpoints | Left: Other chips - check names in their profilers |  | #1448 |
| Step through a Rattle kernel in the chip maker's debugger | 🟡 1/3 checkpoints | Left: NVIDIA - step through individual Rattle statements; Other chips - check their debuggers |  | #1448 |
| Test a kernel on a computer without the chip | 🟡 1/3 checkpoints | Left: NVIDIA - the rest of PTX; Other chips - the same for the other makers |  | #1449 |
| A kernel is checked to have no data races | 🟡 1/3 checkpoints | Left: NVIDIA - kernels written in Rattle; Other chips - the same for the other makers |  | #1449 |
| Run kernels on AMD GPUs (ROCm / HIP) | 🟡 0/2 checkpoints | Not finished |  | #298 |
| Run kernels through Vulkan or OpenCL (SPIR-V) | 🟡 0/2 checkpoints | Not finished |  | #299 |
| Run kernels on Apple GPUs (Metal) | 🟡 0/2 checkpoints | Not finished |  | #300 |
| Run on Google TPU and AWS Trainium / Inferentia through StableHLO | 🟡 0/2 checkpoints | Not finished |  | #24 |
| Portable SIMD on the CPU | 🟡 0/2 checkpoints | core::arch is missing (lang-inline-asm). |  | #301 |
| AMD: load a kernel, copy memory and launch it | 🟡 0/2 checkpoints | Not built yet. |  | #298 |
| Vulkan and OpenCL: load a kernel, copy memory and launch it | 🟡 0/2 checkpoints | Not built yet. |  | #299 |
| Apple Metal: load a kernel, copy memory and launch it | 🟡 0/2 checkpoints | Not built yet. |  | #300 |
| TPU and Trainium: hand a program to the runtime and run it | 🟡 0/2 checkpoints | Not built yet. |  | #24 |
| AMD: call rocBLAS | 🟡 0/2 checkpoints | Not built yet. |  | #298 |
| Apple: call Metal Performance Shaders | 🟡 0/2 checkpoints | Not built yet. |  | #300 |
| Share arrays with Python without copying (NumPy, DLPack) | 🟡 0/2 checkpoints | Not built yet. |  | #26 |
| Use several TPU or Trainium chips at once | 🟡 0/2 checkpoints | Not built yet. |  | #24 |
| Test on real GPUs in CI | 🟡 0/2 checkpoints | CI has no GPU runner; the hardware test of rattle/examples/ptx-host is run by hand. |  | #22 |
| Test on real TPU and Trainium in CI | 🟡 0/2 checkpoints | CI has no such runner. |  | #24 |
| A formal model of StableHLO, for proofs about programs | 🟡 0/2 checkpoints | Not built yet. |  | #24 |
| Intel: load a kernel, copy memory and launch it | 🟡 0/2 checkpoints | Not built yet. |  | #1439 |
| Write a kernel once and compile it for every GPU | 🟡 0/2 checkpoints | Not built yet. |  | #1442 |
| Memory shared by the processor and the GPU, with no copy | 🟡 0/2 checkpoints | Not built yet. |  | #300 |
| Intel: call oneMKL | 🟡 0/2 checkpoints | Not built yet. |  | #1439 |
| Read a model as StableHLO, check facts about it and run it | 🟡 0/2 checkpoints | Not built yet. |  | #24 |
| A ready-made package for GPUs and accelerators | 🟡 0/2 checkpoints | Planned as stack/gpu; see rfcs/0993-ptx-backend.md. |  | #22 |
| Test on real RISC-V hardware in CI | 🟡 0/2 checkpoints | CI has no such runner. |  | #14 |
| A proof that a kernel or operator gives the right result | 🟡 0/2 checkpoints | Not built yet. |  | #1449 |
| A formal model of RISC-V, for proofs about its machine code | 🟡 0/2 checkpoints | Not finished. |  | #14 |

<!-- /table -->

<!-- support:end -->

## ಎಲ್ಲಿ ಸಹಾಯ ಮಾಡಬಹುದು

| ಕ್ಷೇತ್ರ | ಉದಾಹರಣೆಗಳು | Rattle ಬಿಲ್ಡ್ ಬೇಕೇ? |
|---|---|---|
| ದಾಖಲೆಗಳು | ಟೈಪೊ, ಅಸ್ಪಷ್ಟ ಹಂತ, ಮಾರ್ಗದರ್ಶಿಗಳಲ್ಲಿ ಹೆಚ್ಚು ಉದಾಹರಣೆ | ಇಲ್ಲ |
| AnTT ಸಾಧನಗಳು | `antt-lsp`, ಫಾರ್ಮ್ಯಾಟರ್, ದೋಷ ಸಂದೇಶಗಳು | ಇಲ್ಲ, AnTT Cargo ನಿಂದ ಬಿಲ್ಡ್ ಆಗುತ್ತದೆ |
| Mac | AnTT Apple silicon ನಲ್ಲಿ ಬಿಲ್ಡ್, ಕ್ಯಾಶ್ ಆಗುತ್ತದೆ: [ಹೇಗೆ](../../antt/docs/building-on-macos.md) | ಇಲ್ಲ |
| ಪುರಾವೆಗಳು ಮತ್ತು ಉದಾಹರಣೆಗಳು | [ಉದಾಹರಣೆಗಳಲ್ಲಿ](../../rattle/examples) ಹೊಸ ಪರಿಶೀಲಿತ ಪ್ರೋಗ್ರಾಂಗಳು | ಹೌದು |
| ಕಂಪೈಲರ್ ಮತ್ತು ಲೈಬ್ರರಿ | ಡಯಾಗ್ನೋಸ್ಟಿಕ್ಸ್, ಒಪ್ಪಂದವಿರುವ ಲೈಬ್ರರಿ ಫಂಕ್ಷನ್‌ಗಳು | ಹೌದು |
| ಸಂಶೋಧನೆ | ಕೆಳಗಿನ [ತೆರೆದ ಪ್ರಶ್ನೆಗಳು](../../README.md#open-questions) | ಮೊದಲು issue ತೆರೆಯಿರಿ |

Mac ನಲ್ಲಿ [AnTT](../../antt/docs/building-on-macos.md) ಯಿಂದ ಆರಂಭಿಸಿ: ಅದು ಸುಮಾರು ಹತ್ತು ನಿಮಿಷಗಳಲ್ಲಿ ಬಿಲ್ಡ್ ಆಗುತ್ತದೆ. ಪೂರ್ಣ Rattle ಕಂಪೈಲರ್ x86-64 Linux ನಲ್ಲಿ ಬಿಲ್ಡ್ ಆಗುತ್ತದೆ, ಗಂಟೆಗಳು ಹಿಡಿಯುತ್ತವೆ; Mac ನಲ್ಲಿ x86-64 Linux ವರ್ಚುವಲ್ ಮೆಷಿನ್ ನೆರವಾಗುತ್ತದೆ. ಗುರಿಗಳು: Linux, macOS, Windows, iOS, Android, ವೆಬ್, ARM64, RISC-V ಮತ್ತು GPU. [ಮಾರ್ಗನಕ್ಷೆಯಲ್ಲಿ](../../ROADMAP.yaml) ಪ್ರತಿಯೊಂದಕ್ಕೂ ಟ್ರ್ಯಾಕಿಂಗ್ issue ಇದೆ.

## ನಾವು ಹೇಗೆ ಕೆಲಸ ಮಾಡುತ್ತೇವೆ

- ಯಾರು ಅಥವಾ ಯಾವುದು ಬರೆದರೂ ಪ್ರತಿ ಕೊಡುಗೆಗೆ ಸ್ವಾಗತ. LLM ಸಹಾಯ ಮಾಡಿದ್ದರೆ ಹೇಳಿ. PR ಟೆಂಪ್ಲೇಟ್ ಕೇಳುತ್ತದೆ.
- ನಿಮ್ಮ PR ನ ಹೊಣೆ ನಿಮ್ಮದು. ಅದನ್ನು ವಿವರಿಸಲು ಸಿದ್ಧರಿರಿ.
- AnTT ಪುರಾವೆಗಳನ್ನು ಪರಿಶೀಲಿಸುತ್ತದೆ, ಹಾಗಾಗಿ ಉತ್ತೀರ್ಣವಾಗುವ ಪುರಾವೆ ಹೇಗೆ ಬರೆದರೂ ಮಾನ್ಯ.
- [ನಂಬಿಕೆಯ ತಳಹದಿಗೆ](../../CONTRIBUTING.yaml) ಮಾಡುವ ಬದಲಾವಣೆಗಳನ್ನು ಮನುಷ್ಯರು ಎಚ್ಚರಿಕೆಯಿಂದ ವಿಮರ್ಶಿಸುತ್ತಾರೆ, ಏಕೆಂದರೆ ಅಲ್ಲಿನ ತಪ್ಪು ಸುಳ್ಳು ಪುರಾವೆಗಳನ್ನು ಉತ್ತೀರ್ಣಗೊಳಿಸಬಹುದು.
- ಸೌಜನ್ಯದಿಂದಿರಿ. ಇಲ್ಲಿ ಅನೇಕರು ಔಪಚಾರಿಕ ಪರಿಶೀಲನೆಗೆ ಹೊಸಬರು. ನಾವು ಏನು ನೋಡಲು ಬಯಸುತ್ತೇವೆ, ಏನನ್ನು ತಪ್ಪಿಸಬೇಕು, ಏನಾದರೂ ತಪ್ಪಾದರೆ ಹೇಗೆ ತಿಳಿಸಬೇಕು ಎಂದು ನಮ್ಮ [ಸಮುದಾಯ ನಿಯಮಗಳು](../../.github/CODE_OF_CONDUCT.md) ಹೇಳುತ್ತವೆ.

---

*ಈ README ಯ ಉಳಿದ ಭಾಗ ಮೂಲ ಯೋಜನೆಯಿಂದ ಬಂದಿದೆ, Anthropic ಪ್ರಕಟಿಸಿದಂತೆ Rattle ಅನ್ನು ವಿವರಿಸುತ್ತದೆ.*

> [!WARNING]
> Rattle ಗೆ ಭದ್ರತಾ ಆಡಿಟ್ ಆಗಿಲ್ಲ, ಹಾಗಾಗಿ ನಂಬಲಾಗದ ಅಥವಾ ದುರುದ್ದೇಶಿತ ಕೋಡ್ ನಡೆಸಲು ಅಥವಾ ಪರಿಶೀಲಿಸಲು ಬಳಸಬಾರದು.

Rattle ಡಿಪೆಂಡೆಂಟ್ ಟೈಪ್‌ಗಳಿರುವ Rust ನಂತಹ ಭಾಷೆ, ಈ ಗುರಿಗಳೊಂದಿಗೆ:

- **ಸರಿತನ**: ಗುರಿ ಪ್ರೊಸೆಸರ್‌ನ ಎಕ್ಸಿಕ್ಯೂಟಬಲ್ ಬೈಟ್‌ಗಳವರೆಗೆ ಸಾಮಾನ್ಯ ಉದ್ದೇಶದ ಪ್ರೋಗ್ರಾಂಗಳ ಎಂಡ್-ಟು-ಎಂಡ್ ಪರಿಶೀಲನೆಯನ್ನು Rattle ಸಾಧ್ಯವಾಗಿಸುತ್ತದೆ. ಅದು ಪೂರ್ವನಿಯೋಜಿತವಾಗಿ ಮೆಮೊರಿ ಸುರಕ್ಷತೆ ಒಳಗೊಳ್ಳುತ್ತದೆ, ಆದರೆ ದೊಡ್ಡ ಸಿಸ್ಟಮ್‌ಗಳ ಕಾರ್ಯಾತ್ಮಕ ಸರಿತನದ ಪುರಾವೆಗಳವರೆಗೆ ವಿಸ್ತರಿಸುತ್ತದೆ, ಪರಿಸರದ ಕುರಿತ ಊಹೆಗಳನ್ನು ಸ್ಪಷ್ಟಪಡಿಸುತ್ತದೆ.
- **ವೇಗದ ಕಂಪೈಲೇಶನ್**: Rattle ಗುರಿ Rust ಗಿಂತ 10 ಪಟ್ಟು ವೇಗದ debug ಬಿಲ್ಡ್ ಮತ್ತು ಇಂಕ್ರಿಮೆಂಟಲ್ ಮೋಡ್‌ನಲ್ಲಿ ಎಡಿಟ್‌ನಿಂದ binary ವರೆಗೆ 100ms ಗಿಂತ ಕಡಿಮೆ ಸಮಯದ ವೇಗದ ಇಂಕ್ರಿಮೆಂಟಲ್ ಬಿಲ್ಡ್.
- **ವೇಗದ binary**: Rattle Rust ನಷ್ಟೇ ಅಭಿವ್ಯಕ್ತಿಶೀಲ, OS kernel ಮತ್ತು ಡ್ರೈವರ್‌ಗಳಿಂದ ಭಾಷಾ ರನ್‌ಟೈಮ್ ಮತ್ತು ವಿತರಿತ ಸಿಸ್ಟಮ್‌ಗಳವರೆಗಿನ ಲೋ-ಲೆವೆಲ್ ಸಿಸ್ಟಮ್ಸ್ ಪ್ರೋಗ್ರಾಮಿಂಗ್‌ಗೆ ಸೂಕ್ತ. ಅದಕ್ಕೆ LLVM O3 ಜೊತೆ ಸ್ಪರ್ಧಿಸುವ, ಪೂರ್ಣ ಪರಿಶೀಲಿತ, ಸ್ವತಃ ಕಂಪೈಲ್ ಆದ O3 ಬ್ಯಾಕ್‌ಎಂಡ್ ಇದೆ.

ಬಲವಾದ ಸರಿತನದ ಖಾತರಿ ಮತ್ತು ತುಲನಾತ್ಮಕವಾಗಿ ಸಣ್ಣ ನಂಬಿಕೆಯ ತಳಹದಿಯ ಉನ್ನತ ಕಾರ್ಯಕ್ಷಮತೆಯ ಪ್ರೋಗ್ರಾಂಗಳನ್ನು ರಚಿಸಲು ಸಾಧ್ಯವಾಗಲು ನಾವು Rattle ನಿರ್ಮಿಸುತ್ತಿದ್ದೇವೆ. ಅದರ ವಿನ್ಯಾಸ ದೊಡ್ಡ ಕೋಡ್‌ಬೇಸ್ ಮತ್ತು ಮಾಡೆಲ್ ಬುದ್ಧಿಮತ್ತೆಯೊಂದಿಗೆ ವಿಸ್ತರಿಸಬೇಕು; ಹೆಚ್ಚು ಜಾಣ ಮಾಡೆಲ್‌ಗಳು ಹೆಚ್ಚು ಸಂಕೀರ್ಣ ಅನುಷ್ಠಾನಗಳ ಪುರಾವೆಗಳನ್ನು ಸ್ವಯಂಚಾಲಿತಗೊಳಿಸಲು ನೆರವಾಗುತ್ತವೆ. LLM ಗಳು ಬಹಳ ಕೋಡ್ ಬರೆಯುವ ಕಾಲದಲ್ಲಿ ಸರಿಯಾದ, ಸುರಕ್ಷಿತ ಸಾಫ್ಟ್‌ವೇರ್‌ಗೆ ಔಪಚಾರಿಕ ಪ್ರೋಗ್ರಾಂ ಪರಿಶೀಲನೆ ಪ್ರಮುಖ ತಂತ್ರಜ್ಞಾನ ಎಂದು ನಂಬುತ್ತೇವೆ.

ಈ ರೆಪಾಸಿಟರಿಯಲ್ಲಿ ಕೆಲವು ಮುಖ್ಯ ಭಾಗಗಳಿವೆ:

| ಡೈರೆಕ್ಟರಿ | ವಿಷಯ |
|---|---|
| [`rattle/`](../../rattle/README.md) | Rattle ಭಾಷೆ: ಕಂಪೈಲರ್, ಪ್ರೋಗ್ರಾಂ ಲಾಜಿಕ್, ಸ್ಟ್ಯಾಂಡರ್ಡ್ ಲೈಬ್ರರಿ, ಉದಾಹರಣೆಗಳು |
| [`antt/`](../../antt/README.md) | AnTT, ಒಪ್ಪಂದ ಮತ್ತು ಪುರಾವೆ ಬರೆಯುವ ಡಿಪೆಂಡೆಂಟ್ ಟೈಪ್ ಥಿಯರಿ, ಪ್ರೂಫ್ ಅಸಿಸ್ಟೆಂಟ್ |
| [`x86-model/`](../../x86-model/README.md) | Lean ಮತ್ತು AnTT ನಲ್ಲಿ x86 ಪ್ರೊಸೆಸರ್, Linux ಪ್ರೋಸೆಸ್‌ನ ಔಪಚಾರಿಕ ಮಾದರಿ |

## ಅವಲೋಕನ

Rattle ಫಂಕ್ಷನ್‌ಗಳಿಗೆ AnTT ಯಲ್ಲಿ ಬರೆದ `requires` ಮತ್ತು `ensures` ಒಪ್ಪಂದಗಳನ್ನು ಜೋಡಿಸಲಾಗುತ್ತದೆ. ಉದಾಹರಣೆಗೆ, ಈ [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) ಪ್ರವೇಶದಲ್ಲಿ ಬೌಂಡ್ಸ್ ಚೆಕ್ ಇಲ್ಲ, ಏಕೆಂದರೆ ಪ್ರತಿ ಕಾಲರ್ ಇಂಡೆಕ್ಸ್ ಮಿತಿಯಲ್ಲಿದೆ ಎಂದು ಸಾಬೀತುಪಡಿಸುತ್ತದೆ.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

ಕಂಪೈಲರ್‌ನ ಮಧ್ಯಂತರ ರೂಪ MIR ಮೇಲೆ Rattle ಗೆ ಪೂರ್ಣ ವ್ಯಾಖ್ಯಾನಿತ ಔಪಚಾರಿಕ ಸೆಮ್ಯಾಂಟಿಕ್ಸ್ ಇದೆ; ಫಂಕ್ಷನ್ ಒಪ್ಪಂದಗಳು ಅದರ MIR ಮೇಲಿನ ಪುರಾವೆ ಹೊಣೆಗಳಾಗುತ್ತವೆ. ನಂತರ ಕಂಪೈಲರ್ ಪರಿಶೀಲಿತ ಬ್ಯಾಕ್‌ಎಂಡ್ ಮೂಲಕ MIR ಅನ್ನು x86 Linux ಎಕ್ಸಿಕ್ಯೂಟಬಲ್‌ಗಳಾಗಿಸುತ್ತದೆ; ಪ್ರತಿಯೊಂದೂ ಮೂಲ ಪ್ರೋಗ್ರಾಂನ ಸೆಮ್ಯಾಂಟಿಕ್ಸ್ ಉಳಿಸಿದೆ ಎಂದು ಸಾಬೀತಾಗಬೇಕು. ಮೇಲ್ಭಾಷೆಗೆ ಇನ್ನೂ ವ್ಯಾಖ್ಯಾನಿತ ಸೆಮ್ಯಾಂಟಿಕ್ಸ್ ಇಲ್ಲದ ಕಾರಣ Rattle ಸೋರ್ಸ್ ಕೋಡ್‌ನಿಂದ MIR ಗೆ ಅನುವಾದವನ್ನು ನಂಬಲಾಗಿದೆ. 

ಕಂಪೈಲರ್ ಸ್ವತಃ [ನೇರವಾಗಿ AnTT ಯಿಂದ ಬೂಟ್‌ಸ್ಟ್ರ್ಯಾಪ್ ಆಗುತ್ತದೆ](../../rattle/README.md#bootstrapping). ಹೆಚ್ಚಿನ ವಿವರ [ಥ್ರೆಟ್ ಮಾಡೆಲ್‌ನಲ್ಲಿ](../../rattle/docs/THREAT_MODEL.md).

## ಡೆಮೊಗಳು

### Rattle

- ಸಣ್ಣ ಎಕ್ಸ್‌ಪ್ರೆಶನ್ ಭಾಷೆಯಿಂದ x86 ಎಕ್ಸಿಕ್ಯೂಟಬಲ್‌ಗೆ [ಪರಿಶೀಲಿತ ಕಂಪೈಲರ್](../../rattle/examples/exprc/README.md). ಅದರ ಸ್ಪೆಕ್ ಕೇವಲ ಒಂದು ಇಂಟರ್‌ಪ್ರಿಟರ್, ಪ್ರಮೇಯ ಒಂದೇ ಸಾಲು: ಹೊರಬಂದ ಬೈಟ್‌ಗಳನ್ನು Linux ಲೋಡ್ ಮಾಡಿ ನಡೆಸಿದಾಗ ಇಂಟರ್‌ಪ್ರಿಟರ್ ನೀಡುವುದನ್ನೇ ಮುದ್ರಿಸುತ್ತವೆ.
- ನಮ್ಮ ಆರಂಭಿಕ ಅಳತೆಗಳಲ್ಲಿ ಅತಿ ವೇಗದ ಅಪರಿಶೀಲಿತ libdeflate ಲೈಬ್ರರಿಗಿಂತ ಸುಮಾರು 1.5 ಪಟ್ಟು ವೇಗವಾಗಿ ಪೂರ್ಣ ಫೈಲ್ ಬಿಚ್ಚುವ [ಪರಿಶೀಲಿತ zlib](../../rattle/examples/zlib/README.md). ಮೂರು ಅನುಷ್ಠಾನಗಳು ಅದೇ 500 ಸಾಲಿನ ಸ್ಪೆಕ್ ಪೂರೈಸುತ್ತವೆ; inline AVX-512 assembly ಕೂಡ ಸಾಬೀತಾಗಿದೆ.
- ನೈಜ ಸಂಖ್ಯೆಗಳ ಭೌತಶಾಸ್ತ್ರದಿಂದ ಫ್ಲೋಟಿಂಗ್ ಪಾಯಿಂಟ್, SIMD ಮತ್ತು ಥ್ರೆಡ್‌ಗಳವರೆಗೆ ಸಾಬೀತಾದ [ಪರಿಶೀಲಿತ ರೇ ಟ್ರೇಸರ್](../../rattle/examples/ray_tracer/README.md). ಅದರ ಸ್ಪೆಕ್ ರೆಂಡರಿಂಗ್ ಸಮೀಕರಣಕ್ಕೆ ಒಮ್ಮುಖವಾಗುತ್ತದೆ ಎಂದು ಸಾಬೀತಾಗಿದೆ; ಲಕ್ಷಾಂತರ ಆಕೃತಿಗಳಲ್ಲಿ ಅನುಷ್ಠಾನ ಕೈಗಾರಿಕಾ ರೇ ಟ್ರೇಸರ್‌ಗಳೊಂದಿಗೆ ಸ್ಪರ್ಧಿಸುತ್ತದೆ (ಪ್ರಾಥಮಿಕ ಫಲಿತಾಂಶ).

### AnTT

- AnTT ಲೈಬ್ರರಿಯಾಗಿ [Lean ನ ಬಹುತೇಕ ಇಡೀ Mathlib](../../antt/mathlib/README.md): 230,000 ಕ್ಕೂ ಹೆಚ್ಚು ಪ್ರಮೇಯ, ಅನುವಾದಿಸಿ ಪರಿಶೀಲಿಸಲಾಗಿದೆ.
- Levent Alpöge ಮತ್ತು Claude ಅವರ ಪುರಾವೆ ಆಧಾರಿತ [ಸಾಮಾನ್ಯೀಕೃತ ರೀಮನ್ ಊಹೆಯ Lean ಪುರಾವೆ](../../antt/mathlib/README.md), 1.4 GB AnTT ಪ್ರೂಫ್ ಟರ್ಮ್‌ಗಳಾಗಿಸಿ ಪರಿಶೀಲಿಸಲಾಗಿದೆ. ನಿಮ್ಮ Rattle ಪ್ರೋಗ್ರಾಂ ಪರಿಶೀಲಿಸುವ ಅದೇ ಚೆಕರ್ ಸಂಶೋಧನಾ ಗಣಿತದವರೆಗೆ ವಿಸ್ತರಿಸುತ್ತದೆ. ಈ ಪುರಾವೆಗೆ ಇನ್ನೂ ಸಮಾನ ವಿಮರ್ಶೆ ಆಗಿಲ್ಲ ಎಂಬುದನ್ನು ಗಮನಿಸಿ.

### x86 ಪ್ರೊಸೆಸರ್‌ನ ಔಪಚಾರಿಕ ಮಾದರಿ

- [ಮಾದರಿಯಲ್ಲಿ Linux ಬೂಟ್ ಆಗುತ್ತದೆ](../../x86-model/x86-examples/README.md), ರೀಸೆಟ್‌ನಿಂದ shell ವರೆಗೆ ನಾಲ್ಕು ಪ್ರೊಸೆಸರ್‌ಗಳಲ್ಲಿ. ವರ್ಚುವಲ್ ಮೆಷಿನ್‌ನಲ್ಲಿ ಎರಡನೇ Linux ಅನ್ನೂ ಬೂಟ್ ಮಾಡಬಲ್ಲದು. ಮಾದರಿ (Lean ನಲ್ಲಿ) ನಡೆಸಬಹುದಾದದ್ದು, ನಿಜ kernel ಗೆ ಸಾಕಾಗುವಷ್ಟು ಸಂಪೂರ್ಣ.
- GCC, Python, JIT ಜೊತೆ Java, nginx, Doom ನಂತಹ [ಪೂರ್ಣ ಯೂಸರ್ ಅಪ್ಲಿಕೇಶನ್‌ಗಳು ನಡೆಯುತ್ತವೆ](../../x86-model/x86-examples/README.md). Lean ಕೂಡ ಮಾದರಿಯಲ್ಲಿ ನಡೆಯುತ್ತದೆ, ಅದರಲ್ಲಿ ನಡೆಯುತ್ತಲೇ ಮಾದರಿ ಕುರಿತ ಪುರಾವೆ ಪರಿಶೀಲಿಸುತ್ತದೆ.
- Rattle ಆವೃತ್ತಿಯ ಜೊತೆಗೆ [Lean ನಲ್ಲಿ ಸಣ್ಣ ಎಕ್ಸ್‌ಪ್ರೆಶನ್ ಭಾಷೆಯ ಪರಿಶೀಲಿತ ಕಂಪೈಲರ್](../../x86-model/x86-demo/README.md) ಮಾದರಿಯಲ್ಲಿ ಪ್ರೋಗ್ರಾಂ ಹೇಗೆ ಸಾಬೀತುಪಡಿಸುವುದು ಎಂದು ತೋರಿಸುತ್ತದೆ.

## ಪ್ರಾರಂಭಿಸುವುದು

- Rattle ಪ್ರೋಗ್ರಾಂ ಬರೆಯಲು [ಕಂಪೈಲರ್ ಬಿಲ್ಡ್ ಮಾಡಿ](../../rattle/README.md#building-from-source), [ಮಾರ್ಗದರ್ಶಿ](../../rattle/docs/GUIDE.md) ಓದಿ.
- AnTT ಕಲಿಯಲು [ಟ್ಯುಟೋರಿಯಲ್](../../antt/docs/primer.md) ಓದಿ.
- AI ಮಾಡೆಲ್ ಜೊತೆ ಕೆಲಸ ಮಾಡಲು ಅದಕ್ಕೆ [skills](../../skills) ನೀಡಿ. ಅವು Agent Skills ಸ್ವರೂಪದಲ್ಲಿವೆ, ಹಾಗಾಗಿ ನಿಮ್ಮ ಸಾಧನದ skills ಫೋಲ್ಡರ್‌ಗೆ ನಕಲಿಸಬಹುದು.
- x86 ಪ್ರೊಸೆಸರ್ ಮಾದರಿಯಲ್ಲಿ binary ನಡೆಸಲು [ಬಿಲ್ಡ್ ಗೈಡ್](../../x86-model/README.md#building) ಅನುಸರಿಸಿ, [ಉದಾಹರಣೆ ಅಪ್ಲಿಕೇಶನ್‌ಗಳು](../../x86-model/x86-examples/README.md) ನೋಡಿ.

## ಭದ್ರತಾ ಪರಿಗಣನೆಗಳು

[ಥ್ರೆಟ್ ಮಾಡೆಲ್](../../rattle/docs/THREAT_MODEL.md) ನಂಬಿಕೆಯ ತಳಹದಿ ಮತ್ತು ತಿಳಿದ ಅಂತರಗಳನ್ನು ಪಟ್ಟಿ ಮಾಡುತ್ತದೆ. [AnTT README](../../antt/README.md#trusted-base) ಚೆಕರ್‌ನ ನಂಬಿಕೆಯ ತಳಹದಿ ವಿವರಿಸುತ್ತದೆ.

- AnTT ಮತ್ತು Rattle ನಲ್ಲಿ ತಿಳಿದ ದೋಷಗಳಿವೆ, ಇನ್ನೂ ಇರಬಹುದು. ಎರಡನ್ನೂ ಪ್ರೊಡಕ್ಷನ್‌ನಲ್ಲಿ ಬಳಸಬೇಡಿ.
- Rattle ಬೂಟ್‌ಸ್ಟ್ರ್ಯಾಪ್ ಟೂಲ್‌ಚೈನ್ AnTT ಮೇಲೆ ಅವಲಂಬಿತ; AnTT ಪರಿಶೀಲಿತವಲ್ಲ, ಅದೇ Rust ಟೂಲ್‌ಚೈನ್ ಬಳಸುತ್ತದೆ. Rattle ಕಂಪೈಲರ್ ಕುರಿತ ಪ್ರಮೇಯಗಳು `rattle` ಎಕ್ಸಿಕ್ಯೂಟಬಲ್‌ಗೆ ನಿಖರವಾಗಿ ಅನ್ವಯಿಸುವುದಿಲ್ಲ, ಏಕೆಂದರೆ ಅದು AnTT ಮತ್ತು musl ಅನ್ನು ಸ್ಟ್ಯಾಟಿಕ್ ಲಿಂಕ್ ಮಾಡುತ್ತದೆ.
- ನಮ್ಮ ಪುರಾವೆಗಳು x86 ಮತ್ತು Linux ಮಾದರಿಯಲ್ಲಿ ನಿಲ್ಲುತ್ತವೆ; ನಿಜವಾದವುಗಳೊಂದಿಗೆ ಅದರ ಹೊಂದಿಕೆ ಪರೀಕ್ಷಿತ, ಸಾಬೀತಲ್ಲ. ಮಾದರಿ ಪರಿಸರದ ಬಗ್ಗೆ ಊಹೆ ಮಾಡುತ್ತದೆ, ನಡೆಯುವಾಗ ಯಾವುದೂ ಅವನ್ನು ಪರಿಶೀಲಿಸುವುದಿಲ್ಲ. ಉದಾಹರಣೆಗೆ, ಪ್ರೊಸೆಸರ್, kernel ನಲ್ಲಿ ಬಗ್ ಇಲ್ಲ, ಡೀಬಗರ್ ಜೋಡಿಸಿಲ್ಲ, ಯಾರೂ (ಪ್ರೋಗ್ರಾಂ ಸ್ವತಃ ಸೇರಿ) `/proc` ಮೂಲಕ ಅದರ ಮೆಮೊರಿಗೆ ಬರೆಯುವುದಿಲ್ಲ ಎಂದು ಊಹಿಸುತ್ತದೆ. [ಥ್ರೆಟ್ ಮಾಡೆಲ್ ಸಾರಾಂಶ](../../rattle/docs/THREAT_MODEL.md#the-machine) ಮತ್ತು [Linux](../../x86-model/x86-user/docs/CLAIM.md), [ಪ್ರೊಸೆಸರ್](../../x86-model/x86/docs/CLAIM.md) ಗಳ ಪೂರ್ಣ ಊಹೆ ಪಟ್ಟಿ ನೋಡಿ.
- ಪರಿಶೀಲನೆ ಹಗೆತನದ ಬಿಲ್ಡ್ ಫೈಲ್ ಅಥವಾ ವಿಷಪೂರಿತ ಕ್ಯಾಶ್‌ನಿಂದ ರಕ್ಷಿಸುವುದಿಲ್ಲ. ನಂಬದ ಜನರು ಅಥವಾ ಕೆಲಸಗಳೊಂದಿಗೆ AnTT ಅಥವಾ Bazel ಕ್ಯಾಶ್ ಹಂಚಬೇಡಿ.
- ಪುರಾವೆಗಳಿಲ್ಲದೆ ರಚಿಸಿದ ಪ್ರೋಗ್ರಾಂಗಳ ಬಗ್ಗೆ Rattle ಯಾವ ಖಾತರಿಯೂ ನೀಡುವುದಿಲ್ಲ.
- `tools` ಮತ್ತು `tests` ಫೋಲ್ಡರ್‌ನ ಸ್ಕ್ರಿಪ್ಟ್‌ಗಳು ನಂಬಲರ್ಹ ಇನ್‌ಪುಟ್‌ಗೆ ಮಾತ್ರ.

## ತೆರೆದ ಪ್ರಶ್ನೆಗಳು

- **ಎಫೆಕ್ಟ್‌ಗಳು**: ಫಂಕ್ಷನ್ ಯಾವ ಸಿಸ್ಟಮ್ ಕಾಲ್ ಮಾಡುತ್ತದೆ, panic ಆಗಬಹುದೇ, ಮುಗಿಯದಿರಬಹುದೇ ಎಂದು ಒಪ್ಪಂದ ಹೇಳಬಲ್ಲದು, ಆದರೆ ಪ್ರತಿ ಹೇಳಿಕೆಗೆ ಬೇರೆ ವ್ಯವಸ್ಥೆ ಇದೆ. ಭಾಷೆಯ ಎಫೆಕ್ಟ್ ಸಿಸ್ಟಮ್ ಅವನ್ನು ಒಂದಾಗಿಸಬಲ್ಲದೇ?
- **ಒಪ್ಪಂದಗಳ ಓದುವಿಕೆ**: AnTT ತಿಳಿಯದವರಿಗೆ ಒಪ್ಪಂದ ಓದುವಂತೆ ಮಾಡುವುದು ಹೇಗೆ? ಔಪಚಾರಿಕ ವಿಧಾನ ಅಳವಡಿಕೆಗೆ “ಯಶಸ್ಸಿನ ಗುಂಡಿ” ಹೇಗೆ ರೂಪಿಸುವುದು?
- **stack ಮತ್ತು heap ಓವರ್‌ಫ್ಲೋ ಕ್ರ್ಯಾಶ್ ಇಲ್ಲದ ಪುರಾವೆ**: Rattle ಸೆಮ್ಯಾಂಟಿಕ್ಸ್ ಓವರ್‌ಫ್ಲೋ ಮಾದರಿ ಮಾಡುತ್ತದೆ, ಇನ್ನೂ ತಳ್ಳಿಹಾಕುವುದಿಲ್ಲ. ಒಪ್ಪಂದಗಳಲ್ಲಿ, ಆಪ್ಟಿಮೈಸಿಂಗ್ ಬ್ಯಾಕ್‌ಎಂಡ್‌ವರೆಗೆ ಸಂಪನ್ಮೂಲ ಮಿತಿ ಹೇಗಿರಬೇಕು?
- **ಲೈವ್‌ನೆಸ್ ಮತ್ತು ಸ್ಥಿರ ಸಮಯ ಸಾಬೀತು**: ಮುಕ್ತಾಯ ಸಾಬೀತುಪಡಿಸಬಹುದು, ಲೈವ್‌ನೆಸ್ ಅಥವಾ ಟೈಮಿಂಗ್, ಸೈಡ್ ಚಾನಲ್ ಭದ್ರತಾ ಗುಣಗಳನ್ನಲ್ಲ.
- **FFI ಪುರಾವೆ**: C ಗೆ ಕರೆಗಳು axiom ಆಗಿ ಘೋಷಿಸಿದ ಒಪ್ಪಂದ ಪಡೆಯುತ್ತವೆ, ಫಲಿತ ಎಕ್ಸಿಕ್ಯೂಟಬಲ್ ಅನ್ನು ಯಾವ ಪ್ರಮೇಯವೂ ಒಳಗೊಳ್ಳುವುದಿಲ್ಲ. ಭಾಷೆಗಳ ನಡುವೆ ಪ್ರಮೇಯ ಸುಲಭವಾಗಿ ಜೋಡಿಸಬಹುದೇ?
- **kernel ಅಭಿವೃದ್ಧಿಗೆ Rattle**: ಉನ್ನತ ಖಾತರಿಯ kernel ಗೆ Rattle ಸೂಕ್ತ, ಆದರೆ ಫ್ರೀಸ್ಟ್ಯಾಂಡಿಂಗ್ ಗುರಿ, ಹಾರ್ಡ್‌ವೇರ್ ಮಾದರಿ, ಕಾಲಿಂಗ್ ಕನ್ವೆನ್ಷನ್ ಪಾಲಿಸದ assembly ಸ್ಟಬ್ ಬೇಕು.
- **ಹೆಚ್ಚಿನ ಗುರಿಗಳು**: ಹಲವು ಆರ್ಕಿಟೆಕ್ಚರ್, ಆಪರೇಟಿಂಗ್ ಸಿಸ್ಟಮ್‌ಗಳಿಗೆ ಲೈಬ್ರರಿ crates ಹೇಗೆ ಸಾಬೀತುಪಡಿಸುವುದು? ಸದ್ಯ glibc ಇಲ್ಲದ x86-64 Linux ಮಾತ್ರ ಬೆಂಬಲಿತ.
- **ಪರಿಶೀಲನೆ ವಿಸ್ತರಣೆ**: ಇಂದು Rattle ಒಂದು Linux ಯೂಸರ್ ಪ್ರೋಸೆಸ್ ಪರಿಶೀಲಿಸುತ್ತದೆ. ದೊಡ್ಡ ವಿತರಿತ ಸಿಸ್ಟಮ್‌ಗಳ ಪ್ರಮೇಯಗಳವರೆಗೆ ಹೇಗೆ ವಿಸ್ತರಿಸುವುದು?
- **ಹಂತಹಂತದ ಅಳವಡಿಕೆ**: ಈಗಿರುವ Rust crate ಗ್ರಾಫ್‌ಗೆ ಮತ್ತು JavaScript, JVM, .NET ನಂತಹ ಇತರ ಇಕೋಸಿಸ್ಟಮ್‌ಗಳಿಂದ Rattle ಅನ್ನು ಹಂತಹಂತವಾಗಿ ತರುವುದು ಸುಲಭ ಮಾಡುವುದು ಹೇಗೆ?
- **ಟೂಲ್‌ಚೈನ್ ಮತ್ತು ಪ್ಯಾಕೇಜ್ ನಿರ್ವಹಣೆ**: ಇಂದು Rattle Bazel ನಡೆಸುವ monorepo ನಂತಹ ವ್ಯವಸ್ಥೆ ಊಹಿಸುತ್ತದೆ, ಪ್ಯಾಕೇಜ್ ರಿಜಿಸ್ಟ್ರಿ ನೀಡುವುದಿಲ್ಲ.

## ಕೃತಜ್ಞತೆಗಳು

ಪ್ರೋಗ್ರಾಮಿಂಗ್ ಭಾಷಾ ಸಮುದಾಯದ ದಶಕಗಳ ಕೆಲಸದ ಮೇಲೆ Rattle ನಿಂತಿದೆ. ನಾವು ವಿಶೇಷವಾಗಿ ಋಣಿಗಳು:

- **Rust**: Rattle ನ ಸಿಂಟ್ಯಾಕ್ಸ್, ಟೈಪ್ ಸಿಸ್ಟಮ್, MIR, ಸ್ಟ್ಯಾಂಡರ್ಡ್ ಲೈಬ್ರರಿ Rust ಅನ್ನು, ನಮ್ಮ ಬಾರೋ ಚೆಕರ್ Polonius ಅನ್ನು ಅನುಸರಿಸುತ್ತವೆ. ನಮ್ಮ pinning ವಿನ್ಯಾಸ withoutboats ಲೇಖನಗಳನ್ನು, ವಿಶೇಷವಾಗಿ Pinned Places (withoutboats, 2024) ಆಧರಿಸಿದೆ.
- **RustBelt ಮತ್ತು ಅದರ ಉತ್ತರಾಧಿಕಾರಿಗಳು**: ನಮ್ಮ ಪ್ರೋಗ್ರಾಂ ಲಾಜಿಕ್ Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) ಮತ್ತು ಅದರ ವಿಸ್ತರಣೆ (Gäher et al., OOPSLA 2026), Nola (Matsushita et al., PLDI 2025) ಮೇಲೆ ನಿರ್ಮಿತ.
- **ಸೆಮ್ಯಾಂಟಿಕ್ಸ್**: MIR ಸೆಮ್ಯಾಂಟಿಕ್ಸ್ MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023), VIP (Lepigre et al., POPL 2022) ಗಳಿಂದ ಪಡೆಯುತ್ತದೆ.
- **ಮುಕ್ತಾಯ ಮತ್ತು ಡೆಡ್‌ಲಾಕ್ ರಾಹಿತ್ಯ**: Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015), Ghost Signals (Reinhard et al., CAV 2021) ಅನುಸರಿಸುತ್ತೇವೆ.
- **ಪರಿಶೀಲಿತ ಕಂಪೈಲೇಶನ್**: ನಮ್ಮ ಬ್ಯಾಕ್‌ಎಂಡ್ ಪುರಾವೆಗಳು CompCert (Leroy, CACM 2009), Concurrent CompCert (Cuellar et al., Princeton TR 2020) ಬರಹಗಳನ್ನು ಮತ್ತು Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022) ಅನುಸರಿಸುತ್ತವೆ.
- **ಕಂಪೈಲರ್ ಮತ್ತು ರನ್‌ಟೈಮ್**: generics ವಿಧಾನವನ್ನು Swift ನಿಂದ, ಅನೇಕ ಆಪ್ಟಿಮೈಸೇಶನ್ LLVM ನಿಂದ, ಡೇಟಾ ಕೇಂದ್ರಿತ ಕಂಪೈಲರ್ ವಿನ್ಯಾಸ Zig ನಿಂದ, ಅಲೊಕೇಟರ್ ವಿನ್ಯಾಸ Mimalloc (Leijen et al., APLAS 2019) ನಿಂದ ಪಡೆದಿದ್ದೇವೆ.
- **ಟೈಪ್ ಥಿಯರಿ**: AnTT ಹೈಯರ್ ಇಂಡಕ್ಟಿವ್ ಟೈಪ್ (Cavallo et al., POPL 2019) ಜೊತೆ Cartesian cubical ಟೈಪ್ ಥಿಯರಿ (Angiuli et al., MSCS 2021) ಅನುಷ್ಠಾನಗೊಳಿಸುತ್ತದೆ. cooltt, redtt, Agda, András Kovács ಅವರ cctt ಮತ್ತು smalltt ಗಳಿಂದ ಪಡೆಯುತ್ತದೆ; ಅದರ ಲೈಬ್ರರಿ Lean ಮತ್ತು Mathlib ಅನುಸರಿಸುತ್ತದೆ.
- **ಪ್ರೊಸೆಸರ್ ಮತ್ತು ಮೆಮೊರಿ ಮಾಡೆಲಿಂಗ್**: x86 ಪ್ರೊಸೆಸರ್ ವರ್ಣಿಸುವ ಪ್ರಮಾಣಿತ ನಾನ್-ಡಿಟರ್ಮಿನಿಸ್ಟಿಕ್ ಆಪರೇಶನಲ್ ಸೆಮ್ಯಾಂಟಿಕ್ಸ್ ಅನುಷ್ಠಾನಗೊಳಿಸುತ್ತೇವೆ. ಇನ್‌ಸ್ಟ್ರಕ್ಷನ್ ಸೆಮ್ಯಾಂಟಿಕ್ಸ್ Intel, AMD ಕೈಪಿಡಿಗಳು ಮತ್ತು ಗಮನಿಸಿದ ಪ್ರಯೋಗ ಡೇಟಾದ ಸಂಶ್ಲೇಷಣೆಯಿಂದ, Stratified Synthesis (Heule et al., PLDI 2016) ರೀತಿ. x86-TSO ಮೆಮೊರಿ ಮಾದರಿ (Sewell et al., CACM 2010) ಅನುಷ್ಠಾನಗೊಳಿಸುತ್ತೇವೆ.

ಪೂರ್ಣ ಪಟ್ಟಿಗಳು [Rattle ಸಂಬಂಧಿತ ಕೆಲಸ](../../rattle/RELATED_WORK.md), [AnTT ಉಲ್ಲೇಖಗಳು](../../antt/docs/sources.md), [ಸೂಚನೆಗಳು](../../NOTICE) ನಲ್ಲಿವೆ.

## ಧನ್ಯವಾದಗಳು

Open Rattle ಅನ್ನು ಬೆಂಬಲಿಸಿದ [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) ಮತ್ತು [Latchkey](https://latchkey.dev) ಅವರಿಗೆ ಧನ್ಯವಾದಗಳು.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## ಪರವಾನಗಿ

Copyright 2026 Anthropic PBC

`NOTICE` ಅಥವಾ ಡೈರೆಕ್ಟರಿಯ ಪರವಾನಗಿ ಫೈಲ್ ಬೇರೆ ಹೇಳದ ಕಡೆ ಕೋಡ್ [Apache 2.0 ಪರವಾನಗಿ](../../LICENSE) ಅಡಿಯಲ್ಲಿದೆ. [`NOTICE`](../../NOTICE) ಇತರರ ಕೆಲಸದ ಸೂಚನೆ ನೀಡುತ್ತದೆ.
