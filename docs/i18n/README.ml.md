# Open Rattle: നിങ്ങൾക്ക് സംഭാവന ചെയ്യാവുന്ന ഓപ്പൺ സോഴ്സ് Rattle

<!-- intro:start -->
Open Rattle, Rattle-ൻ്റെ ഓപ്പൺ സോഴ്സ് സമൂഹ ഫോർക്കാണ്; Rust പോലുള്ള ഈ പ്രോഗ്രാമിംഗ് ഭാഷയിലെ പ്രോഗ്രാമുകൾക്ക് യന്ത്രം പരിശോധിച്ച തെളിവുകളുണ്ട്.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**സ്പോൺസർമാർ:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[സ്പോൺസർ ആകൂ →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**സ്വാഗതം!** [Rattle](https://github.com/anthropics/rattle)-ൻ്റെ ഓപ്പൺ സോഴ്സ് സമൂഹ ഫോർക്കാണ് Open Rattle; Anthropic-ൻ്റെ ഈ Rust പോലുള്ള ഭാഷയിലെ പ്രോഗ്രാമുകൾ യന്ത്രം പരിശോധിച്ച തെളിവുകളോടെ വരുന്നു. യഥാർത്ഥ പദ്ധതി സംഭാവന സ്വീകരിക്കാത്ത ഗവേഷണ പ്രിവ്യൂ ആണ്. ഞങ്ങൾ സ്വീകരിക്കുന്നു: ആളുകൾ, AI ഏജൻ്റുകൾ, ഏജൻ്റിനൊപ്പം ജോലി ചെയ്യുന്നവർ എന്നിവരിൽ നിന്ന്. വെബ്‌സൈറ്റ്: [openrattle.org](https://openrattle.org/). ചാറ്റ്: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). പാക്കേജുകൾ: [crates.openrattle.org](https://crates.openrattle.org/) അവ പട്ടികപ്പെടുത്തുന്നു; ആർക്കും [സ്വന്തം പാക്കേജ് പ്രസിദ്ധീകരിക്കാം](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**ധനസഹായം ഉറപ്പ്: അടുത്ത രണ്ട് വർഷം Open Rattle പൂർണ്ണമായും സുസ്ഥിരം.** ഓരോ pull request-ഉം 24 മണിക്കൂറിനകം അവലോകനം ചെയ്ത് തീരുമാനിക്കുന്നു.

**സുരക്ഷാ പിഴവോ പാസാകുന്ന തെറ്റായ തെളിവോ കണ്ടെത്തിയോ? [ഇവിടെ സ്വകാര്യമായി അറിയിക്കുക](https://github.com/openrattleorg/rattle/security/advisories/new).** ഏത് GitHub അക്കൗണ്ടിനും റിപ്പോർട്ട് അയക്കാം; ആദ്യം ഞങ്ങളോട് ചോദിക്കേണ്ട. മെയിൻ്റെയ്നർമാർ മാത്രം കാണും. അതിന് പൊതു issue തുറക്കരുത്.

ഏത് issue-വും pull request-ഉം ധൈര്യമായി അയക്കൂ. സത്യസന്ധമായ തെറ്റിന് ആരെയും വിലക്കില്ല, മനഃപൂർവമുള്ള ദുരുദ്ദേശ്യ കോഡിന് മാത്രം. വരുന്നവയിൽ മിക്കതും ലയിപ്പിച്ച് ഞങ്ങൾ വേഗത്തിൽ നീങ്ങുന്നു, അതിനാൽ ഇവിടെ സംഭാവനകൾ വേഗം കൂടുന്നു. മെയിൻ്റെയ്നർ കുറിപ്പുകൾ (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml`, `reviews/`) പൊതുവാണ്, അതിനാൽ നിങ്ങളുടെ AI-ക്ക് അവയിൽ നിന്ന് പഠിക്കാം. Anthropic-ഉം OpenAI-യും ഓപ്പൺ സോഴ്സ് സംഭാവകർക്ക് സൗജന്യ Claude, Codex പ്ലാനുകൾ നൽകുന്ന പദ്ധതികൾ നടത്തുന്നു: ഇവിടത്തെ നിങ്ങളുടെ ജോലി അപേക്ഷയ്ക്ക് സഹായിച്ചേക്കാം.

**pull request തുറക്കുന്നതിന് മുമ്പ് പരിശോധനകൾ ഓടിക്കുക:** commit ചെയ്യുക, `python3 tools/check.py` ഓടിക്കുക, അത് കാണിക്കുന്നത് ശരിയാക്കുക, അത് അച്ചടിക്കുന്ന വരി PR വിവരണത്തിൽ ഒട്ടിക്കുക: അത് നിങ്ങളുടെ പരിശോധനകൾ പച്ചയാണെന്ന് പ്രഖ്യാപിക്കുന്നു. അതില്ലാതെയോ ചുവന്ന ഫലത്തോടെയോ CI ഓടില്ല, PR ലയിപ്പിക്കില്ല, bot അത് തിരിച്ചയക്കും. നിങ്ങൾ മാറ്റിയതനുസരിച്ച് കമാൻഡ് പരിശോധനകൾ തിരഞ്ഞെടുക്കുകയും നിങ്ങളുടെ കമ്പ്യൂട്ടറിന് ഓടിക്കാൻ കഴിയാത്തത് അച്ചടിക്കുകയും ചെയ്യും. സത്യസന്ധമായ തെറ്റുകൾ സാരമില്ല, അവ അകത്തേക്ക് കടക്കില്ല: CI ഓരോ pull request-ഉം വീണ്ടും പരിശോധിക്കുന്നു, എല്ലാ പരിശോധനയും പാസാകുന്നതുവരെ ഒന്നും ലയിപ്പിക്കില്ല. ഒന്ന് പരാജയപ്പെട്ടാൽ നിങ്ങളോ നിങ്ങളുടെ AI-യോ ശരിയാക്കി വീണ്ടും അയക്കുക; മെയിൻ്റെയ്നർമാർ നിങ്ങൾക്കായി ശരിയാക്കില്ല. കോർ തൊടുന്ന pull request-കൾക്ക് ലീഡ് മെയിൻ്റെയ്നർ CI ഓടിച്ച് അവലോകനം ചെയ്യുന്നു.

> [!NOTE]
> Open Rattle-ന് Anthropic-മായി ബന്ധമില്ല, അവരുടെ അംഗീകാരമില്ല. “Rattle” Anthropic-ൻ്റെ യഥാർത്ഥ പദ്ധതിയുടെ പേരാണ്. ഈ ഫോർക്ക് അതിൻ്റെ സംഭാവകർ നടത്തുന്നു; യഥാർത്ഥ ഫയലുകളിലെ ഞങ്ങളുടെ മാറ്റങ്ങൾ Git ചരിത്രത്തിലുണ്ട്.

## ഇവിടെ തുടങ്ങുക

| നിങ്ങൾ | ഇവിടെ തുടങ്ങുക |
|---|---|
| Rattle-ൽ പുതിയ ആൾ | [ഗൈഡ്](../../rattle/docs/GUIDE.md), പിന്നെ [AnTT ട്യൂട്ടോറിയൽ](../../antt/docs/primer.md) |
| ചെയ്യാൻ എന്തെങ്കിലും തേടുന്നു | ക്രമത്തിന് [ROADMAP.yaml](../../ROADMAP.yaml), ജോലി ഇരട്ടിക്കാതിരിക്കാൻ [തുറന്ന pull request-കൾ](https://github.com/openrattleorg/rattle/pulls) |
| സംഭാവനയ്ക്ക് തയ്യാർ | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): മാറ്റം എങ്ങനെ എത്തുന്നു |
| വലിയ ലക്ഷ്യം തേടുന്നു | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, വെബ്, RISC-V, ARM64, GPU |
| തീരുമാനങ്ങൾ എങ്ങനെ | [GOVERNANCE.yaml](../../GOVERNANCE.yaml), [MAINTAINERS](../../MAINTAINERS) |
| AI ഏജൻ്റ് (അല്ലെങ്കിൽ ഓടിക്കുന്നയാൾ) | [AGENTS.md](../../AGENTS.md), [skills](../../skills), പിന്നെ CONTRIBUTING.yaml |
| യഥാർത്ഥ പദ്ധതിയിൽ PR ഉള്ളയാൾ | ഇവിടെ തുറക്കൂ. സന്തോഷത്തോടെ അവലോകനം ചെയ്യും |
| സുരക്ഷാ പിഴവ് കണ്ടെത്തി | [സ്വകാര്യമായി അറിയിക്കുക](https://github.com/openrattleorg/rattle/security/advisories/new), ആദ്യം ചോദിക്കേണ്ട |
| ചോദ്യമോ ആശയമോ ഉണ്ട് | [issue തുറക്കുക](https://github.com/openrattleorg/rattle/issues/new) |

### റിപ്പോസിറ്ററി ഭൂപടം

- **കോഡ്:** [`rattle/`](../../rattle/README.md)-ൽ ഭാഷ, കംപൈലർ, സ്റ്റാൻഡേർഡ് ലൈബ്രറി; [`antt/`](../../antt/README.md) പ്രൂഫ് ചെക്കർ; [`stack/`](../../stack/README.md) വെബ് ആപ്ലിക്കേഷൻ സ്റ്റാക്ക്. അതിൻ്റെ crates സൂചിക ഓരോന്നും എന്ത് ചെയ്യുന്നു, എന്തിനെ ആശ്രയിക്കുന്നു എന്ന് കാണിക്കുന്നു.
- **ഡോക്യുമെൻ്റേഷൻ:** [ഭാഷാ ഗൈഡുകൾ](../../rattle/docs/GUIDE.md) `rattle/docs/`-ലാണ്. റൂട്ടിലെ [`docs/`](../../docs/templates/project-yaml/README.md)-ൽ പദ്ധതിയുടെ YAML ടെംപ്ലേറ്റുകൾ; [`stack/docs/`](../../stack/docs/README.md) API പേജുകൾ സൃഷ്ടിക്കുന്ന ഉപകരണം.
- **സ്ഥിതി:** ഇന്ന് എന്ത് പ്രവർത്തിക്കുന്നു എന്നറിയാൻ [crates സൂചിക](../../stack/README.md) അല്ലെങ്കിൽ [പ്ലാറ്റ്‌ഫോം പിന്തുണ](../../README.md#platform-support) നോക്കുക. [PLAN](../../PLAN.yaml) നിലവിലെ ലക്ഷ്യങ്ങളും, [TODO](../../TODO.yaml) ബാക്കിയുള്ള പ്രത്യേക ജോലികളും, [ROADMAP](../../ROADMAP.yaml) ദീർഘകാല പ്ലാറ്റ്‌ഫോം ലക്ഷ്യങ്ങളും പട്ടികപ്പെടുത്തുന്നു.

## പത്ത് മിനിറ്റിൽ പരീക്ഷിക്കൂ

പ്രൂഫ് ചെക്കർ AnTT Linux-ലും Apple silicon Mac-കളിലും Cargo ഉപയോഗിച്ച് ബിൽഡ് ചെയ്യുന്നു. Git-ഉം [rustup](https://rustup.rs)-ഉം വേണം; ആദ്യ `cargo` റൺ നിശ്ചയിച്ച ടൂൾചെയിൻ ഇൻസ്റ്റാൾ ചെയ്യുന്നു.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

അവസാന കമാൻഡ് AnTT സ്റ്റാൻഡേർഡ് ലൈബ്രറി പരിശോധിക്കുന്നു. അതിൻ്റെ അവസാന വരി എത്ര ഡിക്ലറേഷനുകൾ സ്വീകരിച്ചു എന്നും `0 not` എന്നും കാണിക്കണം. ഇനി `antt/lib`-ലെ ഒരു തെളിവ് മാറ്റി വീണ്ടും പരിശോധിക്കാം. [macOS-ൽ AnTT ബിൽഡ്](../../antt/docs/building-on-macos.md)-ൽ വിശദാംശങ്ങളുണ്ട്, [ട്യൂട്ടോറിയൽ](../../antt/docs/primer.md) ഭാഷ പഠിപ്പിക്കുന്നു. Rattle കംപൈലർ x86-64 Linux-ൽ ബിൽഡ് ചെയ്യാൻ കൂടുതൽ സമയമെടുക്കും: [സോഴ്സിൽ നിന്ന് ബിൽഡ്](../../rattle/README.md#building-from-source) കാണുക.

## നിങ്ങളുടെ ആദ്യ pull request

| ഘട്ടം | എന്ത് ചെയ്യണം |
|---|---|
| 1. ചെറുത് ഒന്ന് തിരഞ്ഞെടുക്കുക | ടൈപ്പോ, വ്യക്തമല്ലാത്ത ഡോക് ഘട്ടം, അല്ലെങ്കിൽ [നല്ല ആദ്യ issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork, ബ്രാഞ്ച് | GitHub-ൽ റിപ്പോസിറ്ററി fork ചെയ്ത്, മാറ്റത്തിൻ്റെ പേരിൽ ബ്രാഞ്ച് ഉണ്ടാക്കുക |
| 3. മാറ്റം വരുത്തുക | ഒറ്റ കാര്യം. commit, `python3 tools/check.py`, കാണിച്ചത് ശരിയാക്കുക (നിർബന്ധം) |
| 4. pull request തുറക്കുക | `main`-ലേക്ക്. അച്ചടിച്ച വരി ടെംപ്ലേറ്റിൽ ഒട്ടിച്ച്, സഹായിച്ച AI മോഡലിൻ്റെ പേര് പറയുക |
| 5. മറുപടികൾ വായിക്കുക | അവലോകനവും കമൻ്റും വരും. ശരിയാക്കി വീണ്ടും push ചെയ്യുക; എല്ലാം പാസാകുമ്പോൾ ലയനം |

## Open Rattle താരതമ്യം

സ്വന്തം commit-കൾ അനുസരിച്ച് എല്ലാ Rattle ഫോർക്കുകളും. [`tools/site-stats`](../../tools/site-stats)-ലെ സ്ഥിതിവിവര ജോലി ഏതാനും മിനിറ്റുകൾ കൂടുമ്പോൾ ഈ പട്ടിക വീണ്ടും എണ്ണി വരയ്ക്കുന്നു; അതേ പട്ടിക വാചകമായി കാണാൻ ക്ലിക്ക് ചെയ്യുക.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## യഥാർത്ഥ Rattle-ന് മുകളിൽ ഞങ്ങൾ ചേർക്കുന്നത്

Open Rattle [Anthropic-ൻ്റെ Rattle](https://github.com/anthropics/rattle)-ൽ നിന്ന് ഉത്ഭവിക്കുന്നു, അതിലുള്ളതെല്ലാം നിലനിർത്തുന്നു. ഈ പട്ടിക രണ്ടിലും പൂർത്തിയായ സവിശേഷതകൾ എണ്ണുന്നു; ഇത് [openrattle.org](https://openrattle.org/#original)-ലും ഉണ്ട്.

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

ആസൂത്രണം ചെയ്തതായാലും അല്ലെങ്കിലും, ഞങ്ങളുടെ സവിശേഷതാ പട്ടികകൾ പ്രകാരം എണ്ണിയത്. ഞങ്ങൾ ചേർക്കുന്നതിൽ മിക്കതും പരീക്ഷിച്ചതാണ്, ഇതുവരെ തെളിയിച്ചിട്ടില്ല.

<!-- original:end -->

## പ്ലാറ്റ്‌ഫോം പിന്തുണ

Rattle-ൽ എത്രത്തോളം പൂർത്തിയായി: 25/150 എന്നാൽ 150-ൽ 25 പൂർത്തിയായി; പൂർണ്ണ എണ്ണം പച്ച. ഓരോ സവിശേഷതയ്ക്കും സ്വന്തം വരിയും പരിശോധനാ ഘട്ടങ്ങളും: UI പട്ടികകൾ ഓരോ പ്ലാറ്റ്‌ഫോമിലെയും ഓരോ ക്ലിക്ക്, കീ, മെനു കാണിക്കുന്നു; അവയ്ക്ക് താഴെയുള്ള പട്ടികകൾ പൂർത്തിയായ ഓരോ സവിശേഷതയുടെയും ടെസ്റ്റ് പേരെടുത്ത് പറയുന്നു; [ROADMAP.yaml](../../ROADMAP.yaml) A1 മുതൽ A3 വരെയുള്ള തെളിവ് തലങ്ങൾ വിശദീകരിക്കുന്നു. അതേ പട്ടികകൾ [openrattle.org](https://openrattle.org/#support)-ൽ ഉണ്ട്. രണ്ടും `main`-ലെ [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml)-ൽ നിന്ന് നിർമ്മിച്ച് സ്വയം പിന്തുടരുന്നു: ഒരു സവിശേഷത പൂർത്തിയാക്കുന്ന pull request ലയിച്ച് ഏതാനും മിനിറ്റിൽ അത് പച്ചയാകും.

<!-- support:start -->

🟢 പൂർത്തിയായി: എല്ലാ പരിശോധനാ ഘട്ടവും പൂർണ്ണം · 🟡 നിർമ്മാണത്തിൽ: 25/150 എന്നാൽ 150-ൽ 25 പൂർത്തിയായി · 🔴 പദ്ധതിയിലില്ല · ⚪ ബാധകമല്ല

**ഓപ്പറേറ്റിംഗ് സിസ്റ്റങ്ങളും പ്രോസസറുകളും**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**ഫ്രണ്ട്‌എൻഡും UI-യും: ഓരോ പ്ലാറ്റ്‌ഫോമിലെയും ഓരോ സവിശേഷത**

**എത്രത്തോളം പ്രവർത്തിക്കുന്നു, എണ്ണിയത്**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**മൗസ്, ട്രാക്ക്പാഡ്, പെൻ**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad-ഉം Android ഫോണുകളും ടാബ്‌ലെറ്റുകളും കമ്പ്യൂട്ടറിനെപ്പോലെ മൗസോ ട്രാക്ക്പാഡോ സ്വീകരിക്കുന്നു; iPhone AssistiveTouch ക്രമീകരണം വഴി മാത്രമേ പോയിൻ്റർ കാണിക്കൂ. ഉറവിടങ്ങൾ: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**ടച്ച്‌സ്ക്രീൻ**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

ടച്ച്‌സ്ക്രീൻ Mac-കൾ 2026 നവംബർ മുതൽ വിൽപ്പനയിലുള്ളതിനാൽ macOS ഇവിടെയുണ്ട്; മറ്റ് Mac-കളിൽ ഈ വരികൾക്ക് Sidecar വഴി ബന്ധിപ്പിച്ച iPad വേണം. ഉറവിടങ്ങൾ: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**കീബോർഡ്, വാചകം, ക്ലിപ്ബോർഡ്**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

ആപ്പിനുള്ളിലെ ഷോർട്ട്കട്ടുകൾ ഹാർഡ്‌വെയർ കീബോർഡുള്ള iPhone, iPad, Android എന്നിവയിലും പ്രവർത്തിക്കുന്നു. മറ്റൊരു ആപ്പ് മുന്നിലുള്ളപ്പോഴും പ്രവർത്തിക്കുന്ന ഗ്ലോബൽ ഷോർട്ട്കട്ടുകൾ ഡെസ്ക്ടോപ്പ് സിസ്റ്റങ്ങൾക്കാണ്: iOS-ൽ അതിനുള്ള ഒരു വിളിയും ഞങ്ങൾ കണ്ടെത്തിയില്ല, Android-ൽ ആക്സസിബിലിറ്റി സേവനം മാത്രമേ മറ്റ് ആപ്പുകളുടെ കീകൾ കാണൂ. ഉറവിടങ്ങൾ: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**ഫോം ഫീൽഡുകൾ**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**സ്ക്രോളിംഗും ലേഔട്ടും**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**മെനു, ഡയലോഗ്, പോപ്പപ്പ്**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**തയ്യാർ ഘടകങ്ങൾ**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**രൂപം, മീഡിയ, ആനിമേഷൻ**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**പ്രവേശനക്ഷമതയും ഭാഷകളും**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**ഘടകങ്ങൾ**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**സിഗ്നലുകളും സ്റ്റേറ്റും**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**അസിങ്ക് ജോലിയും ടൈമറുകളും**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**പേജുകളും റൂട്ടിംഗും**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**വെബ് പേജ്**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**സെർവർ ഫങ്ഷനുകൾ**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**കമ്പ്യൂട്ടറിലോ ഫോണിലോ ആപ്പ്**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad-ഉം Android-ഉം ഒരു ആപ്പിൻ്റെ പല വിൻഡോകൾ തുറക്കുന്നു; iPadOS 26 ആപ്പുകൾക്ക് മെനു ബാർ നൽകുന്നു. വൈബ്രേഷനിൽ വെബ് Vibration API (എല്ലാ ബ്രൗസറിലുമില്ല), Mac ട്രാക്ക്പാഡുകൾ, പിന്തുണയുള്ള Windows ഉപകരണങ്ങൾ എന്നിവയുണ്ട്. ഉറവിടങ്ങൾ: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**ഡെവലപ്പർ ഉപകരണങ്ങൾ**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**ഇൻഫ്രാസ്ട്രക്ചർ: ഓടിക്കലും വിന്യാസവും**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**ഇൻഫ്രാസ്ട്രക്ചർ: സ്റ്റോറേജ്, ഡാറ്റാബേസ്, ക്യൂ, AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**ഇൻഫ്രാസ്ട്രക്ചർ: ഒരു ദാതാവിൻ്റെ പക്കൽ മാത്രമുള്ളവ**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**സൈൻ-ഇൻ, അക്കൗണ്ടുകൾ, ക്ലൗഡ് സേവ്**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a എന്നാൽ ദാതാവ് അത്തരം സേവനം രേഖപ്പെടുത്തിയിട്ടില്ല. GitHub, Amazon, X എന്നിവ യൂസർ ID token നൽകുന്നില്ല, അതിനാൽ ആരാണ് സൈൻ ഇൻ ചെയ്തതെന്ന് Rattle അവയുടെ API-യോട് ചോദിക്കുന്നു. പ്രോഗ്രാമിൽ നിന്ന് അനുമതി റദ്ദാക്കാനുള്ള വഴി Amazon-ഉം LinkedIn-ഉം രേഖപ്പെടുത്തിയിട്ടില്ല. ഈ ജോലി #70-ൽ ട്രാക്ക് ചെയ്യുന്നു. ഉറവിടങ്ങൾ: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**ചിപ്പ്, Python, PyTorch: കംപൈലും റണ്ണും**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

ചെറിയ വാക്കുകൾ Rattle ഉപയോഗിക്കുന്ന നിർമ്മാതാവിൻ്റെ സ്വന്തം ഉപകരണങ്ങളാണ്. Python-ഉം PyTorch-ഉം ചിപ്പുകളല്ല: അവയിൽ എഴുതിയ കോഡിൽ അതേ കാര്യം എങ്ങനെ എത്തുന്നു എന്ന് അവയുടെ കോളം പറയുന്നു. RISC-V ഒരു പ്രോസസറാണ്, അതിനാൽ പ്രോഗ്രാം അതിൽ നേരിട്ട് ഓടുന്നു, ഒന്നും പകർത്തുന്നില്ല. ഈ ജോലി GPU-ക്ക് #22, TPU, Trainium, Inferentia എന്നിവയ്ക്ക് #24, RISC-V-ക്ക് #14, Python, PyTorch എന്നിവയ്ക്ക് #26 എന്നിവയിൽ ട്രാക്ക് ചെയ്യുന്നു. ഉറവിടങ്ങൾ: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**ചിപ്പ്, Python, PyTorch: ഗണിതം, മോഡലുകൾ, പല ചിപ്പുകൾ**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium, Inferentia എന്നിവ അവയുടെ ഇൻസ്ട്രക്ഷൻ സെറ്റ് പ്രസിദ്ധീകരിക്കുന്നില്ല, അതിനാൽ Rattle StableHLO വഴിയും അവയുടെ കംപൈലർ വഴിയും എത്തുന്നു. ഉറവിടങ്ങൾ: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**ചിപ്പ്, Python, PyTorch: ഉപകരണങ്ങൾ, ടെസ്റ്റുകൾ, തെളിവ്**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

നിർമ്മാതാവിൻ്റെ കംപൈലറും ഡ്രൈവറും ചിപ്പും വിശ്വസിക്കപ്പെടുന്നു, തെളിയിക്കപ്പെട്ടതല്ല.

**സ്റ്റാക്കിലുടനീളം**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**ഭാഷ: ഓരോ സവിശേഷതയും**

**പൂർത്തിയായി**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**നിർമ്മാണത്തിൽ**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**പദ്ധതിയിലില്ല**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**സ്റ്റാൻഡേർഡ് ലൈബ്രറി: ഓരോ സവിശേഷതയും**

**പൂർത്തിയായി**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**നിർമ്മാണത്തിൽ**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**കംപൈലർ: ഓരോ സവിശേഷതയും**

**പൂർത്തിയായി**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**നിർമ്മാണത്തിൽ**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**പദ്ധതിയിലില്ല**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**തെളിവുകൾ: ഓരോ സവിശേഷതയും**

**പൂർത്തിയായി**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**നിർമ്മാണത്തിൽ**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**ഉപകരണങ്ങൾ: ഓരോ സവിശേഷതയും**

**പൂർത്തിയായി**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**നിർമ്മാണത്തിൽ**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**ബാക്ക്‌എൻഡും സെർവറും: ഓരോ സവിശേഷതയും**

**പൂർത്തിയായി**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**നിർമ്മാണത്തിൽ**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**ക്ലൗഡും ഇൻഫ്രാസ്ട്രക്ചറും: ഓരോ സവിശേഷതയും**

**പൂർത്തിയായി**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**നിർമ്മാണത്തിൽ**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, ആക്സിലറേറ്റർ, Python: ഓരോ സവിശേഷതയും**

**പൂർത്തിയായി**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**നിർമ്മാണത്തിൽ**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## എവിടെ സഹായിക്കാം

| മേഖല | ഉദാഹരണങ്ങൾ | Rattle ബിൽഡ് വേണോ? |
|---|---|---|
| ഡോക്യുമെൻ്റേഷൻ | ടൈപ്പോ, വ്യക്തമല്ലാത്ത ഘട്ടം, ഗൈഡുകളിൽ കൂടുതൽ ഉദാഹരണം | വേണ്ട |
| AnTT ഉപകരണങ്ങൾ | `antt-lsp`, ഫോർമാറ്റർ, പിഴവ് സന്ദേശങ്ങൾ | വേണ്ട, AnTT Cargo-യിൽ ബിൽഡ് ചെയ്യാം |
| Mac | AnTT Apple silicon-ൽ ബിൽഡ്, കാഷെ ചെയ്യുന്നു: [എങ്ങനെ](../../antt/docs/building-on-macos.md) | വേണ്ട |
| തെളിവുകളും ഉദാഹരണങ്ങളും | [ഉദാഹരണങ്ങളിൽ](../../rattle/examples) പുതിയ പരിശോധിത പ്രോഗ്രാമുകൾ | വേണം |
| കംപൈലറും ലൈബ്രറിയും | ഡയഗ്നോസ്റ്റിക്സ്, കരാറുള്ള ലൈബ്രറി ഫങ്ഷനുകൾ | വേണം |
| ഗവേഷണം | താഴെയുള്ള [തുറന്ന ചോദ്യങ്ങൾ](../../README.md#open-questions) | ആദ്യം issue തുറക്കുക |

Mac-ൽ [AnTT](../../antt/docs/building-on-macos.md) കൊണ്ട് തുടങ്ങുക: അത് ഏകദേശം പത്ത് മിനിറ്റിൽ ബിൽഡ് ചെയ്യാം. പൂർണ്ണ Rattle കംപൈലർ x86-64 Linux-ൽ ബിൽഡ് ചെയ്യുന്നു, മണിക്കൂറുകൾ എടുക്കും; Mac-ൽ x86-64 Linux വെർച്വൽ മെഷീൻ സഹായിക്കും. ലക്ഷ്യങ്ങൾ: Linux, macOS, Windows, iOS, Android, വെബ്, ARM64, RISC-V, GPU. [റോഡ്മാപ്പിൽ](../../ROADMAP.yaml) ഓരോന്നിനും ട്രാക്കിംഗ് issue ഉണ്ട്.

## ഞങ്ങൾ എങ്ങനെ പ്രവർത്തിക്കുന്നു

- ആര് അല്ലെങ്കിൽ എന്ത് എഴുതിയാലും എല്ലാ സംഭാവനയ്ക്കും സ്വാഗതം. LLM സഹായിച്ചെങ്കിൽ പറയുക. PR ടെംപ്ലേറ്റ് ചോദിക്കുന്നു.
- നിങ്ങളുടെ PR-ൻ്റെ ഉത്തരവാദിത്തം നിങ്ങൾക്കാണ്. അത് വിശദീകരിക്കാൻ തയ്യാറാകുക.
- AnTT തെളിവുകൾ പരിശോധിക്കുന്നു, അതിനാൽ പാസാകുന്ന തെളിവ് എങ്ങനെ എഴുതിയാലും സാധുവാണ്.
- [വിശ്വാസ അടിത്തറയിലെ](../../CONTRIBUTING.yaml) മാറ്റങ്ങൾ മനുഷ്യർ സൂക്ഷ്മമായി അവലോകനം ചെയ്യുന്നു, കാരണം അവിടത്തെ പിഴവ് തെറ്റായ തെളിവുകളെ പാസാക്കിയേക്കാം.
- ദയ കാണിക്കുക. ഇവിടെ പലരും ഔപചാരിക പരിശോധനയിൽ പുതിയവരാണ്. ഞങ്ങൾ എന്ത് കാണാൻ ആഗ്രഹിക്കുന്നു, എന്ത് ഒഴിവാക്കണം, തെറ്റ് സംഭവിച്ചാൽ എങ്ങനെ അറിയിക്കണം എന്ന് ഞങ്ങളുടെ [സമൂഹ നിയമങ്ങൾ](../../.github/CODE_OF_CONDUCT.md) പറയുന്നു.

---

*ഈ README-യുടെ ബാക്കി ഭാഗം യഥാർത്ഥ പദ്ധതിയിൽ നിന്നാണ്, Anthropic പ്രസിദ്ധീകരിച്ചതുപോലെ Rattle-നെ വിവരിക്കുന്നു.*

> [!WARNING]
> Rattle-ന് സുരക്ഷാ ഓഡിറ്റ് നടന്നിട്ടില്ല, അതിനാൽ വിശ്വാസമില്ലാത്തതോ ദുരുദ്ദേശ്യമുള്ളതോ ആയ കോഡ് ഓടിക്കാനോ പരിശോധിക്കാനോ ഉപയോഗിക്കരുത്.

ഡിപെൻഡൻ്റ് ടൈപ്പുകളുള്ള Rust പോലുള്ള ഭാഷയാണ് Rattle, ഈ ലക്ഷ്യങ്ങളോടെ:

- **ശരിത്തം**: ലക്ഷ്യ പ്രോസസറിൻ്റെ എക്സിക്യൂട്ടബിൾ ബൈറ്റുകൾ വരെ പൊതു ആവശ്യ പ്രോഗ്രാമുകളുടെ എൻഡ്-ടു-എൻഡ് പരിശോധന Rattle സാധ്യമാക്കുന്നു. അത് സ്വതവേ മെമ്മറി സുരക്ഷ ഉൾക്കൊള്ളുന്നു, എന്നാൽ വലിയ സിസ്റ്റങ്ങളുടെ പ്രവർത്തന ശരിത്തത്തിൻ്റെ തെളിവുകൾ വരെ വളരുന്നു, പരിസ്ഥിതിയെക്കുറിച്ചുള്ള അനുമാനങ്ങൾ വ്യക്തമാക്കുന്നു.
- **വേഗമേറിയ കംപൈലേഷൻ**: Rust-നേക്കാൾ 10 മടങ്ങ് വേഗമേറിയ debug ബിൽഡും, ഇൻക്രിമെൻ്റൽ മോഡിൽ എഡിറ്റ് മുതൽ binary വരെ 100ms-ൽ താഴെ സമയമുള്ള വേഗ ഇൻക്രിമെൻ്റൽ ബിൽഡും Rattle ലക്ഷ്യമിടുന്നു.
- **വേഗമേറിയ binary-കൾ**: Rattle Rust പോലെ ആവിഷ്കാരശേഷിയുള്ളതാണ്, OS kernel-കളും ഡ്രൈവറുകളും മുതൽ ഭാഷാ റൺടൈമുകളും വിതരണ സിസ്റ്റങ്ങളും വരെയുള്ള ലോ-ലെവൽ സിസ്റ്റംസ് പ്രോഗ്രാമിംഗിന് അനുയോജ്യം. അതിനായി LLVM O3-യോട് മത്സരിക്കുന്ന, പൂർണ്ണമായി പരിശോധിച്ച, സ്വയം കംപൈൽ ചെയ്ത O3 ബാക്ക്‌എൻഡ് അതിനുണ്ട്.

ശക്തമായ ശരിത്ത ഉറപ്പും താരതമ്യേന ചെറിയ വിശ്വാസ അടിത്തറയുമുള്ള ഉയർന്ന പ്രകടന പ്രോഗ്രാമുകൾ സൃഷ്ടിക്കാൻ കഴിയുന്നതിനായാണ് ഞങ്ങൾ Rattle നിർമ്മിക്കുന്നത്. അതിൻ്റെ രൂപകൽപ്പന വലിയ കോഡ്ബേസിനൊപ്പവും മോഡൽ ബുദ്ധിയോടൊപ്പവും വളരണം; മിടുക്കരായ മോഡലുകൾ കൂടുതൽ സങ്കീർണ്ണ നടപ്പാക്കലുകളുടെ തെളിവുകൾ സ്വയംചലിതമാക്കാൻ സഹായിക്കും. LLM-കൾ ധാരാളം കോഡ് എഴുതുന്ന കാലത്ത് ശരിയും സുരക്ഷിതവുമായ സോഫ്റ്റ്‌വെയറിന് ഔപചാരിക പ്രോഗ്രാം പരിശോധന പ്രധാന സാങ്കേതികവിദ്യയാണെന്ന് ഞങ്ങൾ വിശ്വസിക്കുന്നു.

ഈ റിപ്പോസിറ്ററിക്ക് ഏതാനും പ്രധാന ഭാഗങ്ങളുണ്ട്:

| ഡയറക്ടറി | ഉള്ളടക്കം |
|---|---|
| [`rattle/`](../../rattle/README.md) | Rattle ഭാഷ: കംപൈലർ, പ്രോഗ്രാം ലോജിക്, സ്റ്റാൻഡേർഡ് ലൈബ്രറി, ഉദാഹരണങ്ങൾ |
| [`antt/`](../../antt/README.md) | AnTT, കരാറുകളും തെളിവുകളും എഴുതാനുള്ള ഡിപെൻഡൻ്റ് ടൈപ്പ് തിയറി, പ്രൂഫ് അസിസ്റ്റൻ്റ് |
| [`x86-model/`](../../x86-model/README.md) | Lean-ലും AnTT-യിലും x86 പ്രോസസറിൻ്റെയും Linux പ്രോസസിൻ്റെയും ഔപചാരിക മാതൃക |

## അവലോകനം

Rattle ഫങ്ഷനുകളിൽ AnTT-യിൽ എഴുതിയ `requires`, `ensures` കരാറുകൾ ചേർക്കാം. ഉദാഹരണത്തിന്, ഈ [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) ആക്സസിന് ബൗണ്ട്സ് ചെക്ക് ഇല്ല, കാരണം ഓരോ വിളിക്കുന്നയാളും ഇൻഡക്സ് പരിധിയിലാണെന്ന് തെളിയിക്കുന്നു.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

കംപൈലറിൻ്റെ ഇടനില രൂപമായ MIR-ന് Rattle-ൽ പൂർണ്ണമായി നിർവചിച്ച ഔപചാരിക സെമാൻ്റിക്സ് ഉണ്ട്; ഫങ്ഷൻ കരാറുകൾ അതിൻ്റെ MIR-ലെ തെളിവ് ബാധ്യതകളായി മാറുന്നു. തുടർന്ന് കംപൈലർ പരിശോധിച്ച ബാക്ക്‌എൻഡ് വഴി MIR-നെ x86 Linux എക്സിക്യൂട്ടബിളുകളാക്കുന്നു; ഓരോന്നും യഥാർത്ഥ പ്രോഗ്രാമിൻ്റെ സെമാൻ്റിക്സ് നിലനിർത്തുന്നു എന്ന് തെളിയിക്കണം. ഉപരിതല ഭാഷയ്ക്ക് ഇതുവരെ നിർവചിച്ച സെമാൻ്റിക്സ് ഇല്ലാത്തതിനാൽ Rattle സോഴ്സ് കോഡിൽ നിന്ന് MIR-ലേക്കുള്ള വിവർത്തനം വിശ്വസിക്കപ്പെടുന്നു. 

കംപൈലർ തന്നെ [AnTT-യിൽ നിന്ന് നേരിട്ട് ബൂട്ട്സ്ട്രാപ്പ് ചെയ്യുന്നു](../../rattle/README.md#bootstrapping). കൂടുതൽ വിവരം [ത്രെറ്റ് മോഡലിൽ](../../rattle/docs/THREAT_MODEL.md).

## ഡെമോകൾ

### Rattle

- ചെറിയ എക്സ്പ്രഷൻ ഭാഷയിൽ നിന്ന് x86 എക്സിക്യൂട്ടബിളിലേക്കുള്ള [പരിശോധിത കംപൈലർ](../../rattle/examples/exprc/README.md). അതിൻ്റെ സ്പെക് വെറും ഒരു ഇൻ്റർപ്രെറ്ററാണ്, സിദ്ധാന്തം ഒറ്റ വരി: പുറത്തുവരുന്ന ബൈറ്റുകൾ Linux ലോഡ് ചെയ്ത് ഓടിക്കുമ്പോൾ ഇൻ്റർപ്രെറ്റർ നൽകുന്നതുതന്നെ അച്ചടിക്കുന്നു.
- ഞങ്ങളുടെ പ്രാഥമിക അളവുകളിൽ, ഏറ്റവും വേഗമേറിയ പരിശോധിക്കാത്ത libdeflate ലൈബ്രറിയേക്കാൾ ഏകദേശം 1.5 മടങ്ങ് വേഗത്തിൽ മുഴുവൻ ഫയൽ വികസിപ്പിക്കുന്ന [പരിശോധിത zlib](../../rattle/examples/zlib/README.md). മൂന്ന് നടപ്പാക്കലുകളും അതേ 500 വരി സ്പെക് പാലിക്കുന്നു; inline AVX-512 assembly പോലും തെളിയിച്ചിട്ടുണ്ട്.
- യഥാർത്ഥ സംഖ്യകളിലെ ഭൗതികശാസ്ത്രം മുതൽ ഫ്ലോട്ടിംഗ് പോയിൻ്റ്, SIMD, ത്രെഡുകൾ വരെ തെളിയിച്ച [പരിശോധിത റേ ട്രേസർ](../../rattle/examples/ray_tracer/README.md). അതിൻ്റെ സ്പെക് റെൻഡറിംഗ് സമവാക്യത്തിലേക്ക് സംഗമിക്കുന്നു എന്ന് തെളിയിച്ചിട്ടുണ്ട്; ലക്ഷക്കണക്കിന് രൂപങ്ങളിൽ നടപ്പാക്കൽ വ്യാവസായിക റേ ട്രേസറുകളോട് മത്സരിക്കുന്നു (പ്രാഥമിക ഫലം).

### AnTT

- AnTT ലൈബ്രറിയായി [Lean-ൻ്റെ ഏതാണ്ട് മുഴുവൻ Mathlib](../../antt/mathlib/README.md): 230,000-ലധികം സിദ്ധാന്തങ്ങൾ, വിവർത്തനം ചെയ്ത് പരിശോധിച്ചു.
- Levent Alpöge-യുടെയും Claude-ൻ്റെയും തെളിവിനെ അടിസ്ഥാനമാക്കിയ [സാമാന്യവൽക്കരിച്ച റീമാൻ പരികൽപ്പനയുടെ Lean തെളിവ്](../../antt/mathlib/README.md), 1.4 GB AnTT പ്രൂഫ് ടേമുകളാക്കി പരിശോധിച്ചു. നിങ്ങളുടെ Rattle പ്രോഗ്രാം പരിശോധിക്കുന്ന അതേ ചെക്കർ ഗവേഷണ ഗണിതത്തിലേക്കും വളരുന്നു. ഈ തെളിവിന് ഇതുവരെ സഹവിദഗ്ധ അവലോകനം നടന്നിട്ടില്ലെന്ന് ശ്രദ്ധിക്കുക.

### x86 പ്രോസസറിൻ്റെ ഔപചാരിക മാതൃക

- [മാതൃകയിൽ Linux ബൂട്ട് ചെയ്യുന്നു](../../x86-model/x86-examples/README.md), റീസെറ്റ് മുതൽ shell വരെ നാല് പ്രോസസറുകളിൽ. വെർച്വൽ മെഷീനിൽ രണ്ടാമതൊരു Linux-ഉം ബൂട്ട് ചെയ്യാം. മാതൃക (Lean-ൽ) ഓടിക്കാവുന്നതാണ്, യഥാർത്ഥ kernel-ന് മതിയായത്ര പൂർണ്ണം.
- GCC, Python, JIT ഉള്ള Java, nginx, Doom പോലുള്ള [പൂർണ്ണ യൂസർ ആപ്ലിക്കേഷനുകൾ ഓടുന്നു](../../x86-model/x86-examples/README.md). Lean പോലും മാതൃകയിൽ ഓടുന്നു, അതിൽ ഓടിക്കൊണ്ടുതന്നെ മാതൃകയെക്കുറിച്ചുള്ള തെളിവ് പരിശോധിക്കുന്നു.
- Rattle പതിപ്പിനൊപ്പം, [Lean-ൽ ചെറിയ എക്സ്പ്രഷൻ ഭാഷയുടെ പരിശോധിത കംപൈലർ](../../x86-model/x86-demo/README.md) മാതൃകയിൽ പ്രോഗ്രാം എങ്ങനെ തെളിയിക്കാം എന്ന് കാണിക്കുന്നു.

## തുടങ്ങുന്നത്

- Rattle പ്രോഗ്രാം എഴുതാൻ [കംപൈലർ ബിൽഡ് ചെയ്ത്](../../rattle/README.md#building-from-source) [ഗൈഡ്](../../rattle/docs/GUIDE.md) വായിക്കുക.
- AnTT പഠിക്കാൻ [ട്യൂട്ടോറിയൽ](../../antt/docs/primer.md) വായിക്കുക.
- AI മോഡലിനൊപ്പം ജോലി ചെയ്യാൻ അതിന് [skills](../../skills) നൽകുക. അവ Agent Skills രൂപത്തിലാണ്, അതിനാൽ നിങ്ങളുടെ ഉപകരണത്തിൻ്റെ skills ഫോൾഡറിലേക്ക് പകർത്താം.
- x86 പ്രോസസർ മാതൃകയിൽ binary ഓടിക്കാൻ [ബിൽഡ് ഗൈഡ്](../../x86-model/README.md#building) പിന്തുടർന്ന് [ഉദാഹരണ ആപ്ലിക്കേഷനുകൾ](../../x86-model/x86-examples/README.md) കാണുക.

## സുരക്ഷാ പരിഗണനകൾ

[ത്രെറ്റ് മോഡൽ](../../rattle/docs/THREAT_MODEL.md) വിശ്വാസ അടിത്തറയും അറിയാവുന്ന വിടവുകളും പട്ടികപ്പെടുത്തുന്നു. [AnTT README](../../antt/README.md#trusted-base) ചെക്കറിൻ്റെ വിശ്വാസ അടിത്തറ വിവരിക്കുന്നു.

- AnTT-യിലും Rattle-ലും അറിയാവുന്ന പിഴവുകളുണ്ട്, ഇനിയും ഉണ്ടാകാം. രണ്ടും പ്രൊഡക്ഷനിൽ ഉപയോഗിക്കരുത്.
- Rattle ബൂട്ട്സ്ട്രാപ്പ് ടൂൾചെയിൻ AnTT-യെ ആശ്രയിക്കുന്നു; AnTT പരിശോധിക്കപ്പെട്ടതല്ല, അത് Rust ടൂൾചെയിൻ തന്നെ ഉപയോഗിക്കുന്നു. Rattle കംപൈലറിനെക്കുറിച്ചുള്ള സിദ്ധാന്തങ്ങൾ `rattle` എക്സിക്യൂട്ടബിളിന് കൃത്യമായി ബാധകമല്ല, കാരണം അത് AnTT-യും musl-ഉം സ്റ്റാറ്റിക്കായി ലിങ്ക് ചെയ്യുന്നു.
- ഞങ്ങളുടെ തെളിവുകൾ x86-ൻ്റെയും Linux-ൻ്റെയും മാതൃകയിൽ അവസാനിക്കുന്നു; യഥാർത്ഥവയുമായുള്ള അതിൻ്റെ പൊരുത്തം പരീക്ഷിച്ചതാണ്, തെളിയിച്ചതല്ല. മാതൃക പരിസ്ഥിതിയെക്കുറിച്ച് അനുമാനങ്ങൾ എടുക്കുന്നു, ഓടുമ്പോൾ ഒന്നും അവ പരിശോധിക്കുന്നില്ല. ഉദാഹരണത്തിന്, പ്രോസസറിലും kernel-ലും ബഗ് ഇല്ല, ഡീബഗർ ഘടിപ്പിച്ചിട്ടില്ല, ആരും (പ്രോഗ്രാം തന്നെ ഉൾപ്പെടെ) `/proc` വഴി അതിൻ്റെ മെമ്മറിയിൽ എഴുതുന്നില്ല എന്ന് അനുമാനിക്കുന്നു. [ത്രെറ്റ് മോഡൽ സംഗ്രഹവും](../../rattle/docs/THREAT_MODEL.md#the-machine) [Linux](../../x86-model/x86-user/docs/CLAIM.md), [പ്രോസസർ](../../x86-model/x86/docs/CLAIM.md) എന്നിവയുടെ പൂർണ്ണ അനുമാന പട്ടികയും കാണുക.
- പരിശോധന ശത്രുതാപരമായ ബിൽഡ് ഫയലിൽ നിന്നോ വിഷം കലർന്ന കാഷെയിൽ നിന്നോ സംരക്ഷിക്കുന്നില്ല. നിങ്ങൾ വിശ്വസിക്കാത്ത ആളുകളുമായോ ജോലികളുമായോ AnTT അല്ലെങ്കിൽ Bazel കാഷെ പങ്കിടരുത്.
- തെളിവുകളില്ലാതെ സൃഷ്ടിച്ച പ്രോഗ്രാമുകളെക്കുറിച്ച് Rattle ഒരു ഉറപ്പും നൽകുന്നില്ല.
- `tools`, `tests` ഫോൾഡറുകളിലെ സ്ക്രിപ്റ്റുകൾ വിശ്വസനീയ ഇൻപുട്ടിന് മാത്രമാണ്.

## തുറന്ന ചോദ്യങ്ങൾ

- **ഇഫക്ടുകൾ**: ഫങ്ഷൻ ഏത് സിസ്റ്റം കോൾ ചെയ്യുന്നു, panic ചെയ്യുമോ, അവസാനിക്കാതിരിക്കുമോ എന്ന് കരാറിന് പറയാം, പക്ഷേ ഓരോ പ്രസ്താവനയ്ക്കും വേറെ സംവിധാനമാണ്. ഭാഷയിലെ ഇഫക്ട് സിസ്റ്റത്തിന് അവ ഏകീകരിക്കാനാകുമോ?
- **കരാറുകളുടെ വായനാക്ഷമത**: AnTT അറിയാത്തവർക്ക് കരാറുകൾ എങ്ങനെ വായിക്കാവുന്നതാക്കാം? ഔപചാരിക രീതികളുടെ സ്വീകാര്യതയ്ക്ക് “വിജയ ബട്ടൺ” എങ്ങനെ രൂപകൽപ്പന ചെയ്യാം?
- **stack, heap ഓവർഫ്ലോ ക്രാഷ് ഇല്ലെന്ന് തെളിയിക്കൽ**: Rattle സെമാൻ്റിക്സ് ഓവർഫ്ലോ മാതൃകയാക്കുന്നു, ഇതുവരെ ഒഴിവാക്കുന്നില്ല. കരാറുകളിൽ, ഒപ്റ്റിമൈസിംഗ് ബാക്ക്‌എൻഡ് വരെ, വിഭവ പരിധി എങ്ങനെയിരിക്കണം?
- **ലൈവ്നെസും സ്ഥിര സമയവും തെളിയിക്കൽ**: അവസാനിക്കൽ തെളിയിക്കാം, ലൈവ്നെസ്, ടൈമിംഗ്, സൈഡ് ചാനൽ സുരക്ഷാ ഗുണങ്ങൾ പറ്റില്ല.
- **FFI തെളിയിക്കൽ**: C-ലേക്കുള്ള വിളികൾക്ക് axiom ആയി പ്രഖ്യാപിച്ച കരാർ ലഭിക്കുന്നു, ഫലമായ എക്സിക്യൂട്ടബിളിനെ ഒരു സിദ്ധാന്തവും ഉൾക്കൊള്ളുന്നില്ല. ഭാഷകൾക്കിടയിൽ സിദ്ധാന്തങ്ങൾ എളുപ്പം ചേർക്കാനാകുമോ?
- **kernel വികസനത്തിന് Rattle**: ഉയർന്ന ഉറപ്പുള്ള kernel-കൾക്ക് Rattle അനുയോജ്യമാണ്, പക്ഷേ ഫ്രീസ്റ്റാൻഡിംഗ് ലക്ഷ്യം, ഹാർഡ്‌വെയർ മാതൃകകൾ, കോളിംഗ് കൺവെൻഷൻ പാലിക്കാത്ത assembly സ്റ്റബുകൾ എന്നിവ വേണം.
- **കൂടുതൽ ലക്ഷ്യങ്ങൾ**: പല ആർക്കിടെക്ചറുകൾക്കും ഓപ്പറേറ്റിംഗ് സിസ്റ്റങ്ങൾക്കുമായി ലൈബ്രറി crates എങ്ങനെ തെളിയിക്കാം? ഇപ്പോൾ glibc ഇല്ലാത്ത x86-64 Linux മാത്രം.
- **പരിശോധന വിപുലമാക്കൽ**: ഇന്ന് Rattle ഒരു Linux യൂസർ പ്രോസസ് പരിശോധിക്കുന്നു. വലിയ വിതരണ സിസ്റ്റങ്ങളുടെ സിദ്ധാന്തങ്ങൾ വരെ എങ്ങനെ വളരാം?
- **ഘട്ടംഘട്ടമായ സ്വീകാര്യത**: നിലവിലുള്ള Rust crate ഗ്രാഫിലേക്കും JavaScript, JVM, .NET പോലുള്ള മറ്റ് ഇക്കോസിസ്റ്റങ്ങളിൽ നിന്നും Rattle ഘട്ടംഘട്ടമായി കൊണ്ടുവരുന്നത് എങ്ങനെ എളുപ്പമാക്കാം?
- **ടൂൾചെയിൻ, പാക്കേജ് മാനേജ്മെൻ്റ്**: ഇന്ന് Rattle Bazel ഓടിക്കുന്ന monorepo പോലുള്ള ക്രമീകരണം അനുമാനിക്കുന്നു, പാക്കേജ് രജിസ്ട്രി നൽകുന്നില്ല.

## കടപ്പാടുകൾ

പ്രോഗ്രാമിംഗ് ഭാഷാ സമൂഹത്തിൻ്റെ ദശാബ്ദങ്ങളുടെ പ്രവർത്തനത്തിന് മുകളിലാണ് Rattle നിൽക്കുന്നത്. ഞങ്ങൾ പ്രത്യേകമായി കടപ്പെട്ടിരിക്കുന്നത്:

- **Rust**: Rattle-ൻ്റെ സിൻ്റാക്സ്, ടൈപ്പ് സിസ്റ്റം, MIR, സ്റ്റാൻഡേർഡ് ലൈബ്രറി എന്നിവ Rust-നെയും, ഞങ്ങളുടെ ബോറോ ചെക്കർ Polonius-നെയും പിന്തുടരുന്നു. ഞങ്ങളുടെ pinning രൂപകൽപ്പന withoutboats-ൻ്റെ ലേഖനങ്ങൾ, പ്രത്യേകിച്ച് Pinned Places (withoutboats, 2024) അടിസ്ഥാനമാക്കിയതാണ്.
- **RustBelt-ഉം പിൻഗാമികളും**: ഞങ്ങളുടെ പ്രോഗ്രാം ലോജിക് Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024), അതിൻ്റെ വിപുലീകരണം (Gäher et al., OOPSLA 2026), Nola (Matsushita et al., PLDI 2025) എന്നിവയ്ക്ക് മുകളിൽ നിർമ്മിച്ചത്.
- **സെമാൻ്റിക്സ്**: MIR സെമാൻ്റിക്സ് MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023), VIP (Lepigre et al., POPL 2022) എന്നിവയിൽ നിന്ന് ഉൾക്കൊള്ളുന്നു.
- **അവസാനിക്കലും ഡെഡ്‌ലോക്ക് ഇല്ലായ്മയും**: Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015), Ghost Signals (Reinhard et al., CAV 2021) എന്നിവ പിന്തുടരുന്നു.
- **പരിശോധിത കംപൈലേഷൻ**: ഞങ്ങളുടെ ബാക്ക്‌എൻഡ് തെളിവുകൾ CompCert (Leroy, CACM 2009), Concurrent CompCert (Cuellar et al., Princeton TR 2020) രചനകളെയും Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022)-നെയും പിന്തുടരുന്നു.
- **കംപൈലറും റൺടൈമും**: generics സമീപനം Swift-ൽ നിന്നും, പല ഒപ്റ്റിമൈസേഷനുകളും LLVM-ൽ നിന്നും, ഡാറ്റാ കേന്ദ്രീകൃത കംപൈലർ രൂപകൽപ്പന Zig-ൽ നിന്നും, അലോക്കേറ്റർ രൂപകൽപ്പന Mimalloc (Leijen et al., APLAS 2019)-ൽ നിന്നും എടുത്തു.
- **ടൈപ്പ് തിയറി**: AnTT ഉയർന്ന ഇൻഡക്ടീവ് ടൈപ്പുകളോടെ (Cavallo et al., POPL 2019) Cartesian cubical ടൈപ്പ് തിയറി (Angiuli et al., MSCS 2021) നടപ്പാക്കുന്നു. cooltt, redtt, Agda, András Kovács-ൻ്റെ cctt, smalltt എന്നിവയിൽ നിന്ന് ഉൾക്കൊള്ളുന്നു; അതിൻ്റെ ലൈബ്രറി Lean-നെയും Mathlib-നെയും പിന്തുടരുന്നു.
- **പ്രോസസർ, മെമ്മറി മാതൃക**: x86 പ്രോസസർ വിവരിക്കുന്ന സ്റ്റാൻഡേർഡ് നോൺ-ഡിറ്റർമിനിസ്റ്റിക് ഓപ്പറേഷണൽ സെമാൻ്റിക്സ് നടപ്പാക്കുന്നു. ഇൻസ്ട്രക്ഷൻ സെമാൻ്റിക്സ് Intel, AMD മാനുവലുകളുടെയും നിരീക്ഷിച്ച പരീക്ഷണ ഡാറ്റയുടെയും സംശ്ലേഷണത്തിൽ നിന്ന്, Stratified Synthesis (Heule et al., PLDI 2016) പോലെ. x86-TSO മെമ്മറി മാതൃക (Sewell et al., CACM 2010) നടപ്പാക്കുന്നു.

പൂർണ്ണ പട്ടികകൾ [Rattle അനുബന്ധ പ്രവർത്തനം](../../rattle/RELATED_WORK.md), [AnTT അവലംബങ്ങൾ](../../antt/docs/sources.md), [അറിയിപ്പുകൾ](../../NOTICE) എന്നിവയിലാണ്.

## നന്ദി

Open Rattle-നെ പിന്തുണച്ചതിന് [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai), [Latchkey](https://latchkey.dev) എന്നിവർക്ക് നന്ദി.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## ലൈസൻസ്

Copyright 2026 Anthropic PBC

`NOTICE` അല്ലെങ്കിൽ ഡയറക്ടറിയുടെ ലൈസൻസ് ഫയൽ മറ്റൊന്ന് പറയാത്തിടത്ത് കോഡ് [Apache 2.0 ലൈസൻസിൽ](../../LICENSE) ആണ്. [`NOTICE`](../../NOTICE) മൂന്നാം കക്ഷി ജോലികളുടെ അറിയിപ്പുകൾ നൽകുന്നു.
