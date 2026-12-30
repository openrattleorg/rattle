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

ಸ್ವಂತ commit ಗಳ ಪ್ರಕಾರ ಎಲ್ಲಾ Rattle ಫೋರ್ಕ್‌ಗಳು. [`tools/site-stats`](../../tools/site-stats) ನ ಅಂಕಿಅಂಶ ಕೆಲಸ ಕೆಲವು ನಿಮಿಷಗಳಿಗೊಮ್ಮೆ ಈ ಕೋಷ್ಟಕ ಮತ್ತೆ ಎಣಿಸಿ ಬಿಡಿಸುತ್ತದೆ; ಅದೇ ಕೋಷ್ಟಕವನ್ನು ಪಠ್ಯದಲ್ಲಿ ನೋಡಲು ಕ್ಲಿಕ್ ಮಾಡಿ.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## ಮೂಲ Rattle ಮೇಲೆ ನಾವು ಏನು ಸೇರಿಸುತ್ತೇವೆ

Open Rattle [Anthropic ನ Rattle](https://github.com/anthropics/rattle) ನಿಂದ ಬರುತ್ತದೆ ಮತ್ತು ಅದರಲ್ಲಿರುವ ಎಲ್ಲವನ್ನೂ ಉಳಿಸುತ್ತದೆ. ಈ ಕೋಷ್ಟಕ ಎರಡರಲ್ಲಿ ಪೂರ್ಣಗೊಂಡ ವೈಶಿಷ್ಟ್ಯಗಳನ್ನು ಎಣಿಸುತ್ತದೆ; ಇದು [openrattle.org](https://openrattle.org/#original) ನಲ್ಲೂ ಇದೆ.

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

ಯೋಜಿತವಿರಲಿ ಇಲ್ಲದಿರಲಿ, ನಮ್ಮ ವೈಶಿಷ್ಟ್ಯ ಪಟ್ಟಿಗಳ ಪ್ರಕಾರ ಎಣಿಸಲಾಗಿದೆ. ನಾವು ಸೇರಿಸುವುದರಲ್ಲಿ ಹೆಚ್ಚಿನದು ಪರೀಕ್ಷಿಸಿದ್ದು, ಇನ್ನೂ ಸಾಬೀತಾಗಿಲ್ಲ.

<!-- original:end -->

## ಪ್ಲಾಟ್‌ಫಾರ್ಮ್ ಬೆಂಬಲ

Rattle ನಲ್ಲಿ ಎಷ್ಟು ಮುಗಿದಿದೆ: 25/150 ಎಂದರೆ 150 ರಲ್ಲಿ 25 ಮುಗಿದಿದೆ; ಪೂರ್ಣ ಎಣಿಕೆ ಹಸಿರು. ಪ್ರತಿ ವೈಶಿಷ್ಟ್ಯಕ್ಕೆ ಸ್ವಂತ ಸಾಲು ಮತ್ತು ಪರಿಶೀಲನಾ ಘಟ್ಟಗಳು: UI ಕೋಷ್ಟಕಗಳು ಪ್ರತಿ ಪ್ಲಾಟ್‌ಫಾರ್ಮ್‌ನ ಪ್ರತಿ ಕ್ಲಿಕ್, ಕೀ, ಮೆನು ತೋರಿಸುತ್ತವೆ; ಅವುಗಳ ಕೆಳಗಿನ ಪಟ್ಟಿಗಳು ಮುಗಿದ ಪ್ರತಿ ವೈಶಿಷ್ಟ್ಯದ ಟೆಸ್ಟ್ ಹೆಸರಿಸುತ್ತವೆ; [ROADMAP.yaml](../../ROADMAP.yaml) A1 ರಿಂದ A3 ಪುರಾವೆ ಹಂತ ವಿವರಿಸುತ್ತದೆ. ಅದೇ ಕೋಷ್ಟಕಗಳು [openrattle.org](https://openrattle.org/#support) ನಲ್ಲಿವೆ. ಎರಡೂ `main` ನ [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) ನಿಂದ ನಿರ್ಮಾಣವಾಗಿ ತಾನಾಗಿ ಅನುಸರಿಸುತ್ತವೆ: ವೈಶಿಷ್ಟ್ಯ ಮುಗಿಸುವ pull request ವಿಲೀನವಾದ ಕೆಲವು ನಿಮಿಷಗಳಲ್ಲಿ ಅದು ಹಸಿರಾಗುತ್ತದೆ.

<!-- support:start -->

🟢 ಮುಗಿದಿದೆ: ಎಲ್ಲಾ ಪರಿಶೀಲನಾ ಘಟ್ಟ ಪೂರ್ಣ · 🟡 ನಿರ್ಮಾಣದಲ್ಲಿ: 25/150 ಎಂದರೆ 150 ರಲ್ಲಿ 25 ಮುಗಿದಿದೆ · 🔴 ಯೋಜನೆಯಲ್ಲಿಲ್ಲ · ⚪ ಅನ್ವಯಿಸುವುದಿಲ್ಲ

**ಆಪರೇಟಿಂಗ್ ಸಿಸ್ಟಮ್‌ಗಳು ಮತ್ತು ಪ್ರೊಸೆಸರ್‌ಗಳು**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**ಫ್ರಂಟ್‌ಎಂಡ್ ಮತ್ತು UI: ಪ್ರತಿ ಪ್ಲಾಟ್‌ಫಾರ್ಮ್‌ನ ಪ್ರತಿ ವೈಶಿಷ್ಟ್ಯ**

**ಎಷ್ಟು ಕೆಲಸ ಮಾಡುತ್ತದೆ, ಎಣಿಸಿದ್ದು**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**ಮೌಸ್, ಟ್ರ್ಯಾಕ್‌ಪ್ಯಾಡ್ ಮತ್ತು ಪೆನ್**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad ಮತ್ತು Android ಫೋನ್, ಟ್ಯಾಬ್ಲೆಟ್‌ಗಳು ಕಂಪ್ಯೂಟರ್‌ನಂತೆ ಮೌಸ್ ಅಥವಾ ಟ್ರ್ಯಾಕ್‌ಪ್ಯಾಡ್ ಸ್ವೀಕರಿಸುತ್ತವೆ; iPhone AssistiveTouch ಸೆಟ್ಟಿಂಗ್ ಮೂಲಕ ಮಾತ್ರ ಪಾಯಿಂಟರ್ ತೋರಿಸುತ್ತದೆ. ಮೂಲಗಳು: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**ಟಚ್‌ಸ್ಕ್ರೀನ್**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

ಟಚ್‌ಸ್ಕ್ರೀನ್ Mac ಗಳು 2026 ನವೆಂಬರ್‌ನಿಂದ ಮಾರಾಟದಲ್ಲಿರುವುದರಿಂದ macOS ಇಲ್ಲಿದೆ; ಇತರ Mac ಗಳಲ್ಲಿ ಈ ಸಾಲುಗಳಿಗೆ Sidecar ಮೂಲಕ ಜೋಡಿಸಿದ iPad ಬೇಕು. ಮೂಲಗಳು: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**ಕೀಬೋರ್ಡ್, ಪಠ್ಯ ಮತ್ತು ಕ್ಲಿಪ್‌ಬೋರ್ಡ್**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

ಆ್ಯಪ್ ಒಳಗಿನ ಶಾರ್ಟ್‌ಕಟ್‌ಗಳು ಹಾರ್ಡ್‌ವೇರ್ ಕೀಬೋರ್ಡ್ ಇರುವ iPhone, iPad, Android ನಲ್ಲೂ ಕೆಲಸ ಮಾಡುತ್ತವೆ. ಬೇರೆ ಆ್ಯಪ್ ಮುಂದಿರುವಾಗಲೂ ಕೆಲಸ ಮಾಡುವ ಗ್ಲೋಬಲ್ ಶಾರ್ಟ್‌ಕಟ್‌ಗಳು ಡೆಸ್ಕ್‌ಟಾಪ್ ಸಿಸ್ಟಮ್‌ಗಳಿಗೆ: iOS ನಲ್ಲಿ ಅದಕ್ಕೆ ಯಾವ ಕರೆಯೂ ನಮಗೆ ಸಿಕ್ಕಿಲ್ಲ, Android ನಲ್ಲಿ ಆಕ್ಸೆಸಿಬಿಲಿಟಿ ಸೇವೆ ಮಾತ್ರ ಇತರ ಆ್ಯಪ್‌ಗಳ ಕೀ ನೋಡುತ್ತದೆ. ಮೂಲಗಳು: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**ಫಾರ್ಮ್ ಫೀಲ್ಡ್‌ಗಳು**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**ಸ್ಕ್ರೋಲಿಂಗ್ ಮತ್ತು ಲೇಔಟ್**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**ಮೆನುಗಳು, ಡೈಲಾಗ್‌ಗಳು ಮತ್ತು ಪಾಪ್‌ಅಪ್‌ಗಳು**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**ಸಿದ್ಧ ಘಟಕಗಳು**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**ನೋಟ, ಮೀಡಿಯಾ ಮತ್ತು ಅನಿಮೇಶನ್**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**ಪ್ರವೇಶಸಾಧ್ಯತೆ ಮತ್ತು ಭಾಷೆಗಳು**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**ಘಟಕಗಳು**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**ಸಿಗ್ನಲ್‌ಗಳು ಮತ್ತು ಸ್ಟೇಟ್**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**ಅಸಿಂಕ್ ಕೆಲಸ ಮತ್ತು ಟೈಮರ್‌ಗಳು**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**ಪುಟಗಳು ಮತ್ತು ರೂಟಿಂಗ್**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**ವೆಬ್ ಪುಟ**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**ಸರ್ವರ್ ಫಂಕ್ಷನ್‌ಗಳು**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**ಕಂಪ್ಯೂಟರ್ ಅಥವಾ ಫೋನ್‌ನಲ್ಲಿ ಆ್ಯಪ್**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad ಮತ್ತು Android ಕೂಡ ಒಂದು ಆ್ಯಪ್‌ನ ಹಲವು ವಿಂಡೋ ತೆರೆಯುತ್ತವೆ; iPadOS 26 ಆ್ಯಪ್‌ಗಳಿಗೆ ಮೆನು ಬಾರ್ ನೀಡುತ್ತದೆ. ಕಂಪನದಲ್ಲಿ ವೆಬ್ Vibration API (ಎಲ್ಲಾ ಬ್ರೌಸರ್‌ಗಳಲ್ಲಿಲ್ಲ), Mac ಟ್ರ್ಯಾಕ್‌ಪ್ಯಾಡ್‌ಗಳು ಮತ್ತು ಬೆಂಬಲಿತ Windows ಸಾಧನಗಳಿವೆ. ಮೂಲಗಳು: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**ಡೆವಲಪರ್ ಸಾಧನಗಳು**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**ಮೂಲಸೌಕರ್ಯ: ನಡೆಸುವುದು ಮತ್ತು ನಿಯೋಜಿಸುವುದು**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**ಮೂಲಸೌಕರ್ಯ: ಸ್ಟೋರೇಜ್, ಡೇಟಾಬೇಸ್, ಕ್ಯೂ ಮತ್ತು AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**ಮೂಲಸೌಕರ್ಯ: ಒಂದೇ ಪೂರೈಕೆದಾರರಲ್ಲಿರುವ ವಸ್ತುಗಳು**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**ಸೈನ್-ಇನ್, ಖಾತೆಗಳು ಮತ್ತು ಕ್ಲೌಡ್ ಸೇವ್**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a ಎಂದರೆ ಪೂರೈಕೆದಾರರ ದಾಖಲೆಯಲ್ಲಿ ಅಂತಹ ಸೇವೆ ಇಲ್ಲ. GitHub, Amazon, X ಯೂಸರ್ ID token ನೀಡುವುದಿಲ್ಲ, ಹಾಗಾಗಿ ಯಾರು ಸೈನ್ ಇನ್ ಆದರು ಎಂದು Rattle ಅವುಗಳ API ಕೇಳುತ್ತದೆ. ಪ್ರೋಗ್ರಾಂನಿಂದ ಅನುಮತಿ ರದ್ದುಪಡಿಸುವ ದಾರಿಯನ್ನು Amazon ಮತ್ತು LinkedIn ದಾಖಲಿಸಿಲ್ಲ. ಈ ಕೆಲಸ #70 ರಲ್ಲಿ ಟ್ರ್ಯಾಕ್ ಆಗುತ್ತದೆ. ಮೂಲಗಳು: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**ಚಿಪ್, Python ಮತ್ತು PyTorch: ಕಂಪೈಲ್ ಮತ್ತು ರನ್**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

ಸಣ್ಣ ಪದಗಳು Rattle ಬಳಸಲಿರುವ ತಯಾರಕರ ಸ್ವಂತ ಸಾಧನಗಳು. Python ಮತ್ತು PyTorch ಚಿಪ್‌ಗಳಲ್ಲ: ಅವುಗಳಲ್ಲಿ ಬರೆದ ಕೋಡ್‌ಗೆ ಅದೇ ಸಂಗತಿ ಹೇಗೆ ತಲುಪುತ್ತದೆ ಎಂದು ಅವುಗಳ ಕಾಲಂ ಹೇಳುತ್ತದೆ. RISC-V ಪ್ರೊಸೆಸರ್, ಹಾಗಾಗಿ ಪ್ರೋಗ್ರಾಂ ಅದರಲ್ಲಿ ನೇರವಾಗಿ ನಡೆಯುತ್ತದೆ, ಏನೂ ನಕಲಾಗುವುದಿಲ್ಲ. ಈ ಕೆಲಸ GPU ಗೆ #22, TPU, Trainium, Inferentia ಗೆ #24, RISC-V ಗೆ #14, Python ಮತ್ತು PyTorch ಗೆ #26 ರಲ್ಲಿ ಟ್ರ್ಯಾಕ್ ಆಗುತ್ತದೆ. ಮೂಲಗಳು: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**ಚಿಪ್, Python ಮತ್ತು PyTorch: ಗಣಿತ, ಮಾಡೆಲ್ ಮತ್ತು ಹಲವು ಚಿಪ್**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium, Inferentia ತಮ್ಮ ಇನ್‌ಸ್ಟ್ರಕ್ಷನ್ ಸೆಟ್ ಪ್ರಕಟಿಸುವುದಿಲ್ಲ, ಹಾಗಾಗಿ Rattle StableHLO ಮತ್ತು ಅವುಗಳ ಕಂಪೈಲರ್ ಮೂಲಕ ತಲುಪುತ್ತದೆ. ಮೂಲಗಳು: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**ಚಿಪ್, Python ಮತ್ತು PyTorch: ಸಾಧನ, ಟೆಸ್ಟ್ ಮತ್ತು ಪುರಾವೆ**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

ತಯಾರಕರ ಕಂಪೈಲರ್, ಡ್ರೈವರ್, ಚಿಪ್‌ಗಳನ್ನು ನಂಬಲಾಗಿದೆ, ಸಾಬೀತುಪಡಿಸಿಲ್ಲ.

**ಇಡೀ ಸ್ಟ್ಯಾಕ್‌ನಾದ್ಯಂತ**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**ಭಾಷೆ: ಪ್ರತಿ ವೈಶಿಷ್ಟ್ಯ**

**ಮುಗಿದಿದೆ**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**ನಿರ್ಮಾಣದಲ್ಲಿ**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**ಯೋಜನೆಯಲ್ಲಿಲ್ಲ**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**ಸ್ಟ್ಯಾಂಡರ್ಡ್ ಲೈಬ್ರರಿ: ಪ್ರತಿ ವೈಶಿಷ್ಟ್ಯ**

**ಮುಗಿದಿದೆ**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**ನಿರ್ಮಾಣದಲ್ಲಿ**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**ಕಂಪೈಲರ್: ಪ್ರತಿ ವೈಶಿಷ್ಟ್ಯ**

**ಮುಗಿದಿದೆ**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**ನಿರ್ಮಾಣದಲ್ಲಿ**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**ಯೋಜನೆಯಲ್ಲಿಲ್ಲ**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**ಪುರಾವೆಗಳು: ಪ್ರತಿ ವೈಶಿಷ್ಟ್ಯ**

**ಮುಗಿದಿದೆ**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**ನಿರ್ಮಾಣದಲ್ಲಿ**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**ಸಾಧನಗಳು: ಪ್ರತಿ ವೈಶಿಷ್ಟ್ಯ**

**ಮುಗಿದಿದೆ**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**ನಿರ್ಮಾಣದಲ್ಲಿ**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**ಬ್ಯಾಕ್‌ಎಂಡ್ ಮತ್ತು ಸರ್ವರ್: ಪ್ರತಿ ವೈಶಿಷ್ಟ್ಯ**

**ಮುಗಿದಿದೆ**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**ನಿರ್ಮಾಣದಲ್ಲಿ**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**ಕ್ಲೌಡ್ ಮತ್ತು ಮೂಲಸೌಕರ್ಯ: ಪ್ರತಿ ವೈಶಿಷ್ಟ್ಯ**

**ಮುಗಿದಿದೆ**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**ನಿರ್ಮಾಣದಲ್ಲಿ**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, ಆಕ್ಸೆಲರೇಟರ್ ಮತ್ತು Python: ಪ್ರತಿ ವೈಶಿಷ್ಟ್ಯ**

**ಮುಗಿದಿದೆ**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**ನಿರ್ಮಾಣದಲ್ಲಿ**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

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
