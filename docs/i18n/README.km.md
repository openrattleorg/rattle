# Open Rattle៖ Rattle ប្រភពបើកចំហដែលអ្នកអាចរួមចំណែក

<!-- intro:start -->
Open Rattle គឺជា community fork ប្រភពបើកចំហរបស់ Rattle ដែលជាភាសាសរសេរកម្មវិធីស្រដៀង Rust ដែលកម្មវិធីមានភស្តុតាងដែលម៉ាស៊ីនបានពិនិត្យ។
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**អ្នកឧបត្ថម្ភ:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[ក្លាយជាអ្នកឧបត្ថម្ភ →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**សូមស្វាគមន៍!** Open Rattle គឺជា community fork ប្រភពបើកចំហរបស់ [Rattle](https://github.com/anthropics/rattle) ដែលជាភាសាស្រដៀង Rust ពី Anthropic ដែលកម្មវិធីមកជាមួយភស្តុតាងដែលម៉ាស៊ីនបានពិនិត្យ។ Upstream ជា research preview ដែលមិនទទួលការរួមចំណែក។ នៅទីនេះ យើងទទួល៖ ពីមនុស្ស ពី AI agent និងពីមនុស្សដែលធ្វើការជាមួយ agent។ គេហទំព័រ៖ [openrattle.org](https://openrattle.org/)។ ជជែក៖ [Discord](https://discord.gg/gbQxNXMdR2)។ Reddit៖ [r/openrattle](https://www.reddit.com/r/openrattle/)។ កញ្ចប់៖ [crates.openrattle.org](https://crates.openrattle.org/) រាយពួកវា; នរណាក៏អាច [ចេញផ្សាយមួយ](../../stack/cargo-rattle/GUIDE.md#publish-a-package)។

**មានថវិកាធានា៖ Open Rattle ស្ថិតស្ថេរពេញលេញសម្រាប់ពីរឆ្នាំខាងមុខ។** pull request នីមួយៗត្រូវបានពិនិត្យ ហើយទទួលការសម្រេចក្នុង 24 ម៉ោង។

**រកឃើញចន្លោះសុវត្ថិភាព ឬភស្តុតាងក្លែងដែលឆ្លងកាត់? [រាយការណ៍ជាឯកជននៅទីនេះ](https://github.com/openrattleorg/rattle/security/advisories/new)។** គណនី GitHub ណាក៏អាចផ្ញើបាន ហើយអ្នកមិនចាំបាច់សួរយើងជាមុនទេ។ មានតែ maintainer ឃើញ។ សូមកុំបើក issue សាធារណៈសម្រាប់វា។

សូមដាក់ស្នើ issue ឬ pull request ណាក៏បាន។ យើងមិនហាមឃាត់នរណាចំពោះកំហុសស្មោះត្រង់ទេ មានតែចំពោះកូដព្យាបាទដោយចេតនា។ យើង merge អ្វីដែលចូលមកភាគច្រើន ហើយធ្វើការលឿន ដូច្នេះការរួមចំណែកកកកុញលឿននៅទីនេះ។ កំណត់ចំណាំផ្ទាល់របស់ maintainer (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` និង `reviews/`) ជាសាធារណៈ ដូច្នេះ AI របស់អ្នកអាចរៀនពីវា។ Anthropic និង OpenAI មានកម្មវិធីផ្ដល់គម្រោង Claude និង Codex ឥតគិតថ្លៃដល់អ្នករួមចំណែកប្រភពបើកចំហ៖ ការងាររបស់អ្នកនៅទីនេះអាចគាំទ្រពាក្យសុំរបស់អ្នក។

**ដំណើរការការពិនិត្យមុនពេលបើក pull request៖** commit ដំណើរការ `python3 tools/check.py` កែអ្វីដែលវារាយការណ៍ ហើយដាក់បន្ទាត់ដែលវាបោះពុម្ពក្នុងការពិពណ៌នា PR៖ វាប្រកាសថាការពិនិត្យរបស់អ្នកជាប់។ បើគ្មានវា ឬចម្លើយពណ៌ក្រហម CI មិនចាប់ផ្ដើម PR មិនអាច merge ហើយ bot ផ្ញើវាត្រឡប់ទៅអ្នក។ ពាក្យបញ្ជាជ្រើសការពិនិត្យសម្រាប់អ្វីដែលអ្នកផ្លាស់ប្ដូរ ហើយរាយអ្វីដែលម៉ាស៊ីនរបស់អ្នកមិនអាចដំណើរការ។ កំហុសស្មោះត្រង់មិនអីទេ ព្រោះវាមិនអាចឆ្លងកាត់៖ CI ពិនិត្យ pull request នីមួយៗម្ដងទៀត ហើយគ្មានអ្វី merge រហូតដល់ការពិនិត្យទាំងអស់ជាប់។ បើមួយបរាជ័យ អ្នក ឬ AI របស់អ្នកកែ ហើយ push ម្ដងទៀត; maintainer មិនកែជំនួសអ្នកទេ។ core maintainer ចាប់ផ្ដើម CI លើ pull request ដែលប៉ះ core ហើយ review វា។

> [!NOTE]
> Open Rattle មិនពាក់ព័ន្ធ ឬទទួលការគាំទ្រពី Anthropic ទេ។ "Rattle" ជាឈ្មោះគម្រោង upstream របស់ Anthropic។ fork នេះដំណើរការដោយ contributor របស់វា ហើយការផ្លាស់ប្ដូររបស់យើងលើឯកសារ upstream មានក្នុងប្រវត្តិ Git។

## ចាប់ផ្ដើមទីនេះ

| អ្នកគឺ | ចាប់ផ្ដើមជាមួយ |
|---|---|
| ថ្មីចំពោះ Rattle | [មគ្គុទ្ទេសក៍](../../rattle/docs/GUIDE.md) បន្ទាប់មក [AnTT primer](../../antt/docs/primer.md) |
| កំពុងរកអ្វីធ្វើ | មើល [ROADMAP.yaml](../../ROADMAP.yaml) សម្រាប់លំដាប់ និង [pull request ដែលបើក](https://github.com/openrattleorg/rattle/pulls) ដើម្បីជៀសការងារស្ទួន |
| ត្រៀមរួមចំណែក | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml)៖ របៀបដែលការផ្លាស់ប្ដូរចូល |
| រកគោលដៅធំ | [ROADMAP.yaml](../../ROADMAP.yaml)៖ Windows, macOS, iOS, Android, វេប, RISC-V, ARM64, GPU |
| របៀបធ្វើការសម្រេច | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) និង [MAINTAINERS](../../MAINTAINERS) |
| AI agent (ឬអ្នកបញ្ជាវា) | [AGENTS.md](../../AGENTS.md) និង [skills](../../skills) បន្ទាប់មក CONTRIBUTING.yaml |
| អ្នកមាន PR លើ upstream | បើកវានៅទីនេះជំនួស។ យើងរីករាយ review វា |
| អ្នករកឃើញចន្លោះសុវត្ថិភាព | [រាយការណ៍ជាឯកជន](https://github.com/openrattleorg/rattle/security/advisories/new) មិនចាំបាច់សួរជាមុន |
| អ្នកមានសំណួរ ឬគំនិត | [បើក issue](https://github.com/openrattleorg/rattle/issues/new) |

### ផែនទី repository

- **កូដ៖** [`rattle/`](../../rattle/README.md) មានភាសា compiler និង standard library; [`antt/`](../../antt/README.md) ជា proof checker; [`stack/`](../../stack/README.md) ជា web application stack។ crate index របស់វាបង្ហាញថា crate នីមួយៗធ្វើអ្វី និងពឹងលើអ្វី។
- **ឯកសារ៖** [មគ្គុទ្ទេសក៍ភាសា](../../rattle/docs/GUIDE.md) ស្ថិតក្រោម `rattle/docs/`។ [`docs/`](../../docs/templates/project-yaml/README.md) នៅ root មាន template YAML របស់គម្រោង; [`stack/docs/`](../../stack/docs/README.md) ជាឧបករណ៍បង្កើតទំព័រ API។
- **ស្ថានភាព៖** ចាប់ផ្ដើមពី [crate index](../../stack/README.md) ឬ [ការគាំទ្រ platform](../../README.md#platform-support) សម្រាប់អ្វីដែលដំណើរការឥឡូវ។ [PLAN](../../PLAN.yaml) រាយគោលដៅបច្ចុប្បន្ន [TODO](../../TODO.yaml) រាយកិច្ចការជាក់លាក់ដែលបើក ហើយ [ROADMAP](../../ROADMAP.yaml) គូសគោលដៅ platform រយៈពេលវែង។

## សាកក្នុងដប់នាទី

AnTT ដែលជា proof checker build ជាមួយ Cargo លើ Linux និង Mac Apple silicon។ អ្នកត្រូវការ Git និង [rustup](https://rustup.rs); ការ run `cargo` ដំបូងដំឡើង toolchain ដែលបានកំណត់។

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

ពាក្យបញ្ជាចុងក្រោយពិនិត្យ standard library របស់ AnTT។ បន្ទាត់ចុងក្រោយគួរប្រាប់ថា declaration ប៉ុន្មានត្រូវបានទទួល និង `0 not`។ ឥឡូវអ្នកអាចកែភស្តុតាងក្រោម `antt/lib` ហើយពិនិត្យម្ដងទៀត។ [ការ build AnTT លើ macOS](../../antt/docs/building-on-macos.md) មានព័ត៌មានលម្អិត ហើយ [primer](../../antt/docs/primer.md) បង្រៀនភាសា។ compiler Rattle ជា build យូរជាង លើ x86-64 Linux៖ មើល [ការ build ពី source](../../rattle/README.md#building-from-source)។

## pull request ដំបូងរបស់អ្នក

| ជំហាន | អ្វីត្រូវធ្វើ |
|---|---|
| 1. ជ្រើសរឿងតូចមួយ | កំហុសអក្ខរាវិរុទ្ធ ជំហានមិនច្បាស់ក្នុងឯកសារ ឬ [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork និង branch | Fork repository នេះលើ GitHub ហើយបង្កើត branch ដាក់ឈ្មោះតាមការផ្លាស់ប្ដូរ |
| 3. ធ្វើការផ្លាស់ប្ដូរ | ប្រធានបទតែមួយ។ Commit ដំណើរការ `python3 tools/check.py` ហើយកែអ្វីដែលវារាយការណ៍ (ចាំបាច់) |
| 4. បើក pull request | ទៅ `main`។ ដាក់បន្ទាត់ដែលពាក្យបញ្ជាបោះពុម្ពក្នុង template ហើយប្រាប់ថា AI model ណាជួយ បើមាន |
| 5. អានចម្លើយ | ការពិនិត្យ និង review ត្រឡប់មក។ កែអ្វីដែលវារកឃើញ ហើយ push ម្ដងទៀត; វា merge ពេលការពិនិត្យទាំងអស់ជាប់ |

## ការប្រៀបធៀប Open Rattle

fork នីមួយៗនៃ Rattle តម្រៀបតាម commit ផ្ទាល់ខ្លួន។ stats job ក្នុង [`tools/site-stats`](../../tools/site-stats) រាប់ម្ដងទៀត ហើយគូរតារាងនេះឡើងវិញរៀងរាល់ពីរបីនាទី; ចុចវាដើម្បីមើលតារាងដដែលជាអត្ថបទ។

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## អ្វីដែលយើងបន្ថែមលើ Rattle ដើម

Open Rattle ចាប់ផ្ដើមពី [Rattle របស់ Anthropic](https://github.com/anthropics/rattle) ហើយរក្សាអ្វីគ្រប់យ៉ាងដែលវាមាន។ តារាងនេះរាប់មុខងារដែលបានបញ្ចប់នៃទាំងពីរ; តារាងក៏មាននៅលើ [openrattle.org](https://openrattle.org/#original)។

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

រាប់លើបញ្ជីមុខងាររបស់យើងផ្ទាល់ ទាំងមានផែនការ ឬគ្មាន។ អ្វីដែលយើងបន្ថែមភាគច្រើនបាន test ប៉ុន្តែមិនទាន់បញ្ជាក់។

<!-- original:end -->

## ការគាំទ្រ platform

Rattle បានធ្វើរួចប៉ុន្មាន រាប់ជាចំនួន៖ 25/150 មានន័យថា 25 ក្នុង 150 រួចរាល់ ហើយចំនួនពេញមានពណ៌បៃតង។ មុខងារនីមួយៗមានជួរផ្ទាល់ និង checkpoint របស់វា៖ តារាង UI បង្ហាញ click, key និង menu នីមួយៗលើ platform នីមួយៗ ហើយបញ្ជីខាងក្រោមប្រាប់ឈ្មោះ test ពីក្រោយមុខងារដែលបញ្ចប់នីមួយៗ; [ROADMAP.yaml](../../ROADMAP.yaml) ពន្យល់កម្រិតភស្តុតាង A1 ដល់ A3។ តារាងដដែលមាននៅលើ [openrattle.org](https://openrattle.org/#support)។ ទាំងពីរបង្កើតពី [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) លើ `main` ហើយតាមវាដោយស្វ័យប្រវត្តិ៖ មុខងារប្ដូរជាពណ៌បៃតងប៉ុន្មាននាទីបន្ទាប់ពី pull request ដែលបញ្ចប់វាចូល។

<!-- support:start -->

🟢 រួចរាល់៖ checkpoint ទាំងអស់ធ្វើរួច · 🟡 កំពុងអភិវឌ្ឍ៖ 25/150 មានន័យថា 25 ក្នុង 150 រួច · 🔴 គ្មានផែនការ · ⚪ មិនអនុវត្ត

**ប្រព័ន្ធប្រតិបត្តិការ និង processor**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Front end និង UI៖ គ្រប់មុខងារលើគ្រប់ platform**

**ដំណើរការបានប៉ុន្មាន រាប់ជាចំនួន**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Mouse, trackpad និង pen**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad និងទូរសព្ទ និង tablet Android ទទួល mouse ឬ trackpad ដូចកុំព្យូទ័រ; iPhone បង្ហាញ pointer តែតាម setting AssistiveTouch របស់វា។ ប្រភព៖ [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input លើអេក្រង់ធំ](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens)។

**អេក្រង់ប៉ះ**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS មាននៅទីនេះ ព្រោះ Mac ដែលមានអេក្រង់ប៉ះបានដាក់លក់ក្នុងខែវិច្ឆិកា 2026; លើ Mac ផ្សេង ជួរទាំងនេះត្រូវការ iPad ភ្ជាប់ជាមួយ Sidecar។ ប្រភព៖ [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, ការរចនាសម្រាប់ macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos)។

**ក្ដារចុច អត្ថបទ និង clipboard**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

shortcut ក្នុង app ក៏ដំណើរការលើ iPhone, iPad និង Android ជាមួយក្ដារចុច hardware។ shortcut សកល ដែលដំណើរការពេល app ផ្សេងនៅខាងមុខ គឺសម្រាប់ប្រព័ន្ធ desktop៖ យើងរកមិនឃើញ call iOS សម្រាប់វា ហើយលើ Android មានតែ accessibility service ឃើញ key ដែលបម្រុងសម្រាប់ app ផ្សេង។ ប្រភព៖ [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html)។

**ប្រអប់ form**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**ការ scroll និង layout**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Menu, dialog និង pop-up**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**component រួចជាស្រេច**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**រូបរាង media និង animation**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Accessibility និងភាសា**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Component**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Signal និង state**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**ការងារ async និង timer**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**ទំព័រ និង routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**ទំព័រវេប**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Server function**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**App លើកុំព្យូទ័រ ឬទូរសព្ទ**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad និង Android ក៏បើកផ្ទាំងច្រើននៃ app មួយ ហើយ iPadOS 26 មាន menu bar សម្រាប់ app។ Vibration គ្របដណ្ដប់ Vibration API របស់វេប (មិនមាននៅគ្រប់ browser), trackpad Mac និងឧបករណ៍ Windows ដែលមានវា។ ប្រភព៖ [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics)។

**ឧបករណ៍អ្នកអភិវឌ្ឍ**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Infra៖ ដំណើរការ និង deploy**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Infra៖ storage, database, queue និង AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Infra៖ មានតែ provider មួយ**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Sign in, គណនី និង cloud save**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a មានន័យថាឯកសាររបស់ provider ផ្ទាល់មិនបង្ហាញសេវានោះ។ GitHub, Amazon និង X មិនផ្ដល់ ID token សម្រាប់អ្នកប្រើ ដូច្នេះ Rattle នឹងសួរ API របស់ពួកគេថាអ្នកណា sign in។ Amazon និង LinkedIn មិនមានឯកសាររបៀបដកសិទ្ធិចូលពីកម្មវិធី។ ការងារនេះតាមដានក្នុង #70។ ប្រភព៖ [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud)។

**Chip, Python និង PyTorch៖ compile និង run**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

ពាក្យតូចៗប្រាប់ឈ្មោះឧបករណ៍របស់អ្នកផលិតដែល Rattle នឹងប្រើ។ Python និង PyTorch មិនមែនជា chip ទេ៖ ជួរឈររបស់វាប្រាប់ថារឿងដដែលទៅដល់កូដដែលសរសេរក្នុងវាដោយរបៀបណា។ RISC-V ជា processor ដូច្នេះកម្មវិធីដំណើរការលើវាដោយផ្ទាល់ ហើយគ្មានអ្វីត្រូវចម្លងទៅវា។ ការងារតាមដានក្នុង #22 សម្រាប់ GPU, #24 សម្រាប់ TPU, Trainium និង Inferentia, #14 សម្រាប់ RISC-V និង #26 សម្រាប់ Python និង PyTorch។ ប្រភព៖ [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html)។

**Chip, Python និង PyTorch៖ គណិត model និង chip ច្រើន**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium និង Inferentia មិនចេញផ្សាយ instruction set ដូច្នេះ Rattle ទៅដល់វាតាម StableHLO និង compiler របស់វា។ ប្រភព៖ [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch លើ Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu)។

**Chip, Python និង PyTorch៖ ឧបករណ៍ test និងភស្តុតាង**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

compiler, driver និង chip របស់អ្នកផលិតត្រូវបានជឿទុកចិត្ត មិនបានបញ្ជាក់។

**ទូទាំង stack**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**ភាសា៖ គ្រប់មុខងារ**

**រួចរាល់**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**កំពុងអភិវឌ្ឍ**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**គ្មានផែនការ**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Standard library៖ គ្រប់មុខងារ**

**រួចរាល់**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**កំពុងអភិវឌ្ឍ**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Compiler៖ គ្រប់មុខងារ**

**រួចរាល់**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**កំពុងអភិវឌ្ឍ**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**គ្មានផែនការ**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**ភស្តុតាង៖ គ្រប់មុខងារ**

**រួចរាល់**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**កំពុងអភិវឌ្ឍ**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**ឧបករណ៍៖ គ្រប់មុខងារ**

**រួចរាល់**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**កំពុងអភិវឌ្ឍ**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend និង server៖ គ្រប់មុខងារ**

**រួចរាល់**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**កំពុងអភិវឌ្ឍ**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud និង infrastructure៖ គ្រប់មុខងារ**

**រួចរាល់**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**កំពុងអភិវឌ្ឍ**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, accelerator និង Python៖ គ្រប់មុខងារ**

**រួចរាល់**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**កំពុងអភិវឌ្ឍ**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## កន្លែងល្អសម្រាប់ជួយ

| ផ្នែក | ឧទាហរណ៍ | ត្រូវការ Rattle build? |
|---|---|---|
| ឯកសារ | អក្ខរាវិរុទ្ធ ជំហានមិនច្បាស់ ឧទាហរណ៍បន្ថែម | ទេ |
| ឧបករណ៍ AnTT | `antt-lsp`, formatter, សារកំហុស | ទេ AnTT build ជាមួយ Cargo |
| Mac | AnTT build និង cache លើ Apple silicon៖ [របៀប](../../antt/docs/building-on-macos.md) | ទេ |
| ភស្តុតាង និងឧទាហរណ៍ | កម្មវិធីបានផ្ទៀងផ្ទាត់ថ្មីក្នុង [ឧទាហរណ៍](../../rattle/examples) | បាទ/ចាស |
| Compiler និង library | Diagnostic, function library ជាមួយ contract | បាទ/ចាស |
| ស្រាវជ្រាវ | [សំណួរដែលនៅបើក](../../README.md#open-questions) ខាងក្រោម | បើក issue ជាមុន |

លើ Mac ចាប់ផ្ដើមពី [AnTT](../../antt/docs/building-on-macos.md)៖ វា build ក្នុងប្រហែលដប់នាទី។ compiler Rattle ពេញលេញ build លើ x86-64 Linux ហើយចំណាយពេលច្រើនម៉ោង; លើ Mac VM x86-64 Linux ដំណើរការ។ គោលដៅគឺ Linux, macOS, Windows, iOS, Android, វេប, ARM64, RISC-V និង GPU។ [ផែនទីផ្លូវ](../../ROADMAP.yaml) មាន tracking issue សម្រាប់មួយៗ។

## របៀបដែលយើងធ្វើការ

- ស្វាគមន៍ការរួមចំណែកគ្រប់យ៉ាង មិនថាអ្នកណា ឬអ្វីសរសេរ។ ប្រាប់បើ LLM បានជួយ។ PR template សួរ។
- អ្នកទទួលខុសត្រូវចំពោះ PR របស់អ្នក។ ត្រៀមពន្យល់វា។
- AnTT ពិនិត្យភស្តុតាង ដូច្នេះភស្តុតាងដែលជាប់ត្រូវបានរាប់ មិនថាសរសេរដោយរបៀបណា។
- ការផ្លាស់ប្ដូរលើ [មូលដ្ឋានដែលទុកចិត្ត](../../CONTRIBUTING.yaml) ទទួលការ review ដោយមនុស្សយ៉ាងប្រុងប្រយ័ត្ន ព្រោះ bug មួយនៅទីនោះអាចធ្វើឲ្យភស្តុតាងក្លែងឆ្លងកាត់។
- ចិត្តល្អ។ មនុស្សជាច្រើននៅទីនេះថ្មីចំពោះ formal verification។ [ច្បាប់សហគមន៍](../../.github/CODE_OF_CONDUCT.md) របស់យើងប្រាប់អ្វីដែលយើងចង់ឃើញ អ្វីត្រូវជៀស និងរបៀបប្រាប់យើងពេលមានអ្វីខុស។

---

*ផ្នែកដែលនៅសល់នៃ README នេះមកពី upstream ហើយពិពណ៌នា Rattle ដូចដែល Anthropic បានចេញផ្សាយ។*

> [!WARNING]
> Rattle មិនទាន់ audit សុវត្ថិភាព ដូច្នេះមិនគួរប្រើសម្រាប់ deploy ឬផ្ទៀងផ្ទាត់កូដដែលមិនទុកចិត្ត ឬព្យាបាទទេ។

Rattle ជាភាសាស្រដៀង Rust មាន dependent type ដែលមានគោលដៅដូចខាងក្រោម៖

- **ភាពត្រឹមត្រូវ**៖ Rattle អនុញ្ញាតការផ្ទៀងផ្ទាត់ពីដើមដល់ចប់នៃកម្មវិធីទូទៅ រហូតដល់ byte នៃ executable ដែលដំណើរការលើ processor គោលដៅ។ វារួមបញ្ចូល memory safety តាម default ប៉ុន្តែពង្រីកដល់ភស្តុតាង functional correctness នៃប្រព័ន្ធធំ ហើយប្រាប់ច្បាស់ពីការសន្មតអំពីបរិស្ថានរបស់វា។
- **compile លឿន**៖ Rattle មានគោលដៅ debug build លឿនជាង Rust 10x និង incremental build លឿន ដោយតិចជាង 100ms ពីការកែដល់ binary ក្នុង incremental mode។
- **binary លឿន**៖ Rattle មានសមត្ថភាពបញ្ចេញដូច Rust ហើយសមសម្រាប់ systems programming កម្រិតទាប ចាប់ពី OS kernel និង driver ដល់ language runtime និង distributed system។ វាមាន O3 backend ដែលផ្ទៀងផ្ទាត់ពេញលេញ និង self-hosted ដែលប្រកួតប្រជែងជាមួយ LLVM O3។

យើងបង្កើត Rattle ដើម្បីអាចអភិវឌ្ឍកម្មវិធីទូទៅសមត្ថភាពខ្ពស់ ជាមួយការធានាភាពត្រឹមត្រូវរឹងមាំ និង trusted codebase តូចគួរសម។ ការរចនារបស់ Rattle មានបំណងពង្រីកទៅ codebase ធំ និងជាមួយភាពវៃឆ្លាតរបស់ model ដែលកើនឡើង ដែល model ឆ្លាតជាងអាចជួយសរសេរភស្តុតាងសម្រាប់ implementation ដែលស្មុគស្មាញកាន់តែខ្លាំង។ យើងជឿថា formal verification ជាបច្ចេកវិទ្យាសំខាន់សម្រាប់ការអភិវឌ្ឍ software ត្រឹមត្រូវ និងសុវត្ថិភាព ពេល LLM សរសេរកូដភាគច្រើន។

repository នេះមានផ្នែកសំខាន់ៗមួយចំនួន៖

| Folder | មាតិកា |
|---|---|
| [`rattle/`](../../rattle/README.md) | ភាសា Rattle៖ compiler, program logic, standard library និងឧទាហរណ៍ |
| [`antt/`](../../antt/README.md) | AnTT ជា dependent type theory និង proof assistant ដែលសរសេរ contract និងភស្តុតាង |
| [`x86-model/`](../../x86-model/README.md) | formal model នៃ processor x86 និង process Linux ទាំង Lean និង AnTT |

## ទិដ្ឋភាពទូទៅ

function របស់ Rattle មាន contract `requires` និង `ensures` ដែលសរសេរជា AnTT។ ឧទាហរណ៍ accessor នេះនៃ [`Vec` មួយ](../../rattle/tests/programs/vec/vec/src/lib.rt) គ្មាន bounds check ព្រោះអ្នកហៅនីមួយៗបញ្ជាក់ថា index ស្ថិតក្នុងព្រំដែន។

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle មាន formal semantics កំណត់ពេញលេញលើ MIR ដែលជាតំណាងកម្រិតកណ្ដាលរបស់ compiler ហើយ contract របស់ function ត្រូវបានលើកជា proof obligation លើ MIR របស់វា។ បន្ទាប់មក compiler បន្ថយ MIR ទៅជា executable x86 Linux តាម backend ដែលបានផ្ទៀងផ្ទាត់ ហើយ backend នីមួយៗត្រូវបញ្ជាក់ថាវារក្សា semantics នៃកម្មវិធីដើម។ ព្រោះ surface language បច្ចុប្បន្នគ្មាន semantics កំណត់ ការ compile ពី source Rattle ទៅ MIR ដោយ frontend ត្រូវបានជឿទុកចិត្ត។

compiler ខ្លួនឯងត្រូវបាន [bootstrap ដោយផ្ទាល់ពី AnTT](../../rattle/README.md#bootstrapping)។ មើល [threat model](../../rattle/docs/THREAT_MODEL.md) សម្រាប់ព័ត៌មានបន្ថែម។

## Demo

### Rattle

- [compiler ដែលបានផ្ទៀងផ្ទាត់](../../rattle/examples/exprc/README.md) ពីភាសា expression តូចមួយទៅ executable x86។ specification របស់វាគ្រាន់តែជា interpreter ហើយ theorem មានមួយបន្ទាត់៖ ពេល Linux load និង run byte ដែលវាបញ្ចេញ វាបោះពុម្ពអ្វីដែល interpreter ត្រឡប់មក។
- [zlib ដែលបានផ្ទៀងផ្ទាត់](../../rattle/examples/zlib/README.md) ដែល decompress ឯកសារទាំងមូលលឿនប្រហែល 1.5x ជាង libdeflate ដែលជា library មិនបានផ្ទៀងផ្ទាត់លឿនបំផុតក្នុង benchmark បឋមរបស់យើង។ implementation បីបំពេញ specification 500 បន្ទាត់ដដែល ហើយសូម្បី inline AVX-512 assembly ក៏បានបញ្ជាក់។
- [ray tracer ដែលបានផ្ទៀងផ្ទាត់](../../rattle/examples/ray_tracer/README.md) បញ្ជាក់ចាប់ពីរូបវិទ្យាលើចំនួនពិត ចុះដល់ floating point, SIMD និង thread។ specification របស់វាបានបញ្ជាក់ថា converge ទៅ rendering equation ហើយ implementation ប្រកួតប្រជែងជាមួយ ray tracer ឧស្សាហកម្មលើរូបរាងរាប់លាន (បឋម)។

### AnTT

- [Mathlib របស់ Lean ស្ទើរទាំងអស់](../../antt/mathlib/README.md) ជា library AnTT៖ theorem ជាង 230,000 បានបកប្រែ និងពិនិត្យ។
- [ភស្តុតាង Lean ដែលមានស្រាប់នៃ Generalized Riemann Hypothesis](../../antt/mathlib/README.md) ផ្អែកលើភស្តុតាងរបស់ Levent Alpöge ជាមួយ Claude ហើយបកប្រែជា proof term AnTT 1.4 GB និងពិនិត្យ។ checker ដដែលដែលផ្ទៀងផ្ទាត់កម្មវិធី Rattle របស់អ្នក ពង្រីកដល់គណិតវិទ្យាស្រាវជ្រាវ។ ចំណាំថាភស្តុតាងនេះមិនទាន់ឆ្លង peer review ទេ។

### formal model នៃ processor x86

- [Linux boot លើ model](../../x86-model/x86-examples/README.md) ពី reset ដល់ shell លើ processor បួន។ វាក៏អាច boot Linux ទីពីរក្នុង virtual machine។ model អាចប្រតិបត្តិបាន (ក្នុង Lean) ហើយពេញលេញគ្រប់គ្រាន់ដើម្បី run kernel ពិត។
- [app user-space ពេញលេញ](../../x86-model/x86-examples/README.md) ដូចជា GCC, Python, Java ជាមួយ JIT, nginx និង Doom ដំណើរការ។ សូម្បី Lean ក៏ដំណើរការលើ model ដែលវាពិនិត្យភស្តុតាងអំពី model ខណៈដំណើរការលើ model។
- [compiler បានផ្ទៀងផ្ទាត់សម្រាប់ភាសា expression តូចក្នុង Lean](../../x86-model/x86-demo/README.md) ដែលជាគូរបស់ Rattle បង្ហាញរបៀបបញ្ជាក់កម្មវិធីធៀបនឹង model។

## ចាប់ផ្ដើម

- ដើម្បីសរសេរកម្មវិធី Rattle សូម [build compiler](../../rattle/README.md#building-from-source) ហើយអាន [មគ្គុទ្ទេសក៍](../../rattle/docs/GUIDE.md)។
- ដើម្បីរៀន AnTT សូមអាន [primer](../../antt/docs/primer.md)។
- ដើម្បីធ្វើការជាមួយ AI model សូមផ្ដល់ [skills](../../skills) ឲ្យវា។ វាតាមទម្រង់ Agent Skills ដូច្នេះអ្នកអាចចម្លងទៅ folder skills នៃឧបករណ៍របស់អ្នក។
- ដើម្បី run binary លើ model processor x86 សូមតាម [ការណែនាំ build](../../x86-model/README.md#building) ហើយមើល [app demo](../../x86-model/x86-examples/README.md)។

## ការពិចារណាសុវត្ថិភាព

[threat model](../../rattle/docs/THREAT_MODEL.md) រាយ trusted base និងចន្លោះដែលគេដឹង។ [README របស់ AnTT](../../antt/README.md#trusted-base) ពិពណ៌នា trusted base របស់ proof checker។

- AnTT និង Rattle ទាំងពីរមានចន្លោះដែលគេដឹង ហើយអាចមានទៀត។ សូមកុំប្រើណាមួយក្នុង production។
- ការ bootstrap toolchain Rattle ពឹងលើ AnTT ដែលបច្ចុប្បន្នមិនទាន់ផ្ទៀងផ្ទាត់ ហើយ AnTT ប្រើ toolchain Rust។ theorem អំពី compiler Rattle មិនអនុវត្តយ៉ាងតឹងរ៉ឹងដល់ executable `rattle` ទេ ព្រោះវា link AnTT និង musl ជា static។
- ភស្តុតាងរបស់យើងបញ្ចប់នៅ model នៃ x86 និង Linux ដែលការផ្គូផ្គងជាមួយរបស់ពិតត្រូវបាន test មិនបានបញ្ជាក់។ វាសន្មតអំពីបរិស្ថាន ហើយគ្មានអ្វីពិនិត្យវាពេល run ទេ។ ឧទាហរណ៍ វាសន្មតថា processor និង kernel គ្មាន bug គ្មាន debugger ភ្ជាប់ ហើយគ្មាននរណា (រួមទាំងកម្មវិធីខ្លួនឯង) សរសេរទៅ memory របស់វាតាម `/proc`។ មើល [សេចក្ដីសង្ខេប threat model](../../rattle/docs/THREAT_MODEL.md#the-machine) និងបញ្ជីការសន្មតពេញលេញសម្រាប់ [Linux](../../x86-model/x86-user/docs/CLAIM.md) និង [processor](../../x86-model/x86/docs/CLAIM.md)។
- ការពិនិត្យមិនការពារពីឯកសារ build ព្យាបាទ ឬ cache ក្លែងទេ។ សូមកុំចែករំលែក cache របស់ AnTT ឬ Bazel ជាមួយមនុស្ស ឬ job ដែលអ្នកមិនទុកចិត្ត។
- Rattle មិនធានាអ្វីចំពោះកម្មវិធីដែល build ដោយគ្មានភស្តុតាង។
- script ក្រោម folder `tools` និង `tests` សម្រាប់តែ input ដែលទុកចិត្ត។

## សំណួរដែលនៅបើក

- **Effects**៖ contract អាចប្រាប់ថា function ហៅ system call ណា និងថាវាអាច panic ឬមិនចប់ ប៉ុន្តែសេចក្ដីថ្លែងនីមួយៗមានយន្តការផ្ទាល់។ តើយើងអាចបង្រួបបង្រួមវាជាមួយ effect system ក្នុង surface language បានទេ?
- **ភាពងាយអានរបស់ contract**៖ តើធ្វើដូចម្ដេចឲ្យ contract ងាយអានសម្រាប់មនុស្សដែលមិនស្គាល់ AnTT? ហើយតើរចនា "រណ្ដៅនៃជោគជ័យ" សម្រាប់ការទទួលយក formal methods ដោយរបៀបណា?
- **បញ្ជាក់ abort-freedom ជាមួយ stack និង heap overflow**៖ semantics របស់ Rattle model stack និង heap overflow ប៉ុន្តែបច្ចុប្បន្នគ្មានយន្តការបដិសេធវា។ តើព្រំដែនធនធានគួរមានរូបរាងយ៉ាងណាក្នុង contract ហើយបញ្ជូនទៅ optimizing backend ដោយរបៀបណា?
- **បញ្ជាក់ liveness និង constant time**៖ យើងអាចបញ្ជាក់ termination ប៉ុន្តែមិនអាចបង្ហាញ liveness ឬលក្ខណៈសុវត្ថិភាពអំពី timing ឬ side channel។
- **បញ្ជាក់ FFI**៖ ការហៅ C យក contract ដែលប្រកាសជា axiom ហើយគ្មាន theorem គ្របដណ្ដប់ executable លទ្ធផល។ តើមានវិធីងាយផ្គុំ theorem ឆ្លងភាសាបានទេ?
- **Rattle សម្រាប់ kernel development**៖ Rattle ល្អសម្រាប់ kernel ធានាខ្ពស់ ប៉ុន្តែត្រូវការ freestanding target, model នៃ hardware និង assembly stub ដែលមិនតាម calling convention។
- **target បន្ថែម**៖ តើ library crate គួរបញ្ជាក់ឆ្លង architecture និង OS ច្រើនដោយរបៀបណា? បច្ចុប្បន្នយើងគាំទ្រតែ x86-64 Linux គ្មាន glibc។
- **ការពង្រីក verification**៖ បច្ចុប្បន្ន Rattle ផ្ទៀងផ្ទាត់ process Linux userspace តែមួយ។ តើវាអាចពង្រីកដល់ theorem សម្រាប់ distributed system ធំដោយរបៀបណា?
- **ការទទួលយកបន្តិចម្ដងៗ**៖ តើធ្វើដូចម្ដេចឲ្យងាយទទួលយក Rattle បន្តិចម្ដងៗក្នុង Rust crate graph ដែលមានស្រាប់ និងពី ecosystem ភាសាផ្សេង ដូចជា JavaScript, JVM និង .NET?
- **ការគ្រប់គ្រង toolchain និងកញ្ចប់**៖ បច្ចុប្បន្ន Rattle សន្មតការរៀបចំស្រដៀង monorepo ដែលបើកដោយ Bazel ហើយមិនផ្ដល់ package registry ណាទេ។

## ការទទួលស្គាល់គុណ

Rattle សាងសង់លើការងាររាប់ទសវត្សរ៍ពីសហគមន៍ភាសាសរសេរកម្មវិធី។ យើងជំពាក់គុណច្រើនបំផុតចំពោះ៖

- **Rust**៖ syntax, ប្រព័ន្ធ type, MIR និង standard library របស់ Rattle សុទ្ធតែតាម Rust ហើយ borrow checker របស់យើងតាម Polonius។ ការរចនា pinning មកពីអត្ថបទរបស់ withoutboats ជាពិសេស Pinned Places (withoutboats, 2024)។
- **RustBelt និងអ្នកបន្ត**៖ program logic របស់យើងសាងសង់លើ Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) និងការបន្ត (Gäher et al., OOPSLA 2026) និង Nola (Matsushita et al., PLDI 2025)។
- **Semantics**៖ semantics របស់ MIR ដកស្រង់ពី MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) និង VIP (Lepigre et al., POPL 2022)។
- **Termination និងភាពគ្មាន deadlock**៖ យើងតាម Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) និង Ghost Signals (Reinhard et al., CAV 2021)។
- **ការ compile ដែលបានផ្ទៀងផ្ទាត់**៖ ភស្តុតាង backend របស់យើងតាមឯកសារអំពី CompCert (Leroy, CACM 2009) និង Concurrent CompCert (Cuellar et al., Princeton TR 2020) រួមជាមួយ Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022)។
- **Compiler និង runtime**៖ យើងយកវិធី generics ពី Swift, optimization ជាច្រើនពី LLVM, ការរចនា data-oriented របស់ compiler ពី Zig និងការរចនា allocator ពី Mimalloc (Leijen et al., APLAS 2019)។
- **Type theory**៖ AnTT អនុវត្ត Cartesian cubical type theory (Angiuli et al., MSCS 2021) ជាមួយ higher inductive types (Cavallo et al., POPL 2019)។ វាដកស្រង់ពី cooltt, redtt, Agda និង cctt និង smalltt របស់ András Kovács ហើយ library របស់វាតាម Lean និង Mathlib។
- **ការ model processor និង memory**៖ យើងអនុវត្ត non-deterministic operational semantics ស្តង់ដារដែលពិពណ៌នា processor x86។ instruction semantics ផ្អែកលើ manual របស់ Intel និង AMD ព្រមទាំងការសំយោគទិន្នន័យពិសោធន៍ ស្រដៀង Stratified Synthesis (Heule et al., PLDI 2016)។ យើងអនុវត្ត x86-TSO memory model (Sewell et al., CACM 2010)។

មើល [ការងារពាក់ព័ន្ធរបស់ Rattle](../../rattle/RELATED_WORK.md), [ប្រភពរបស់ AnTT](../../antt/docs/sources.md) និង [notice](../../NOTICE) សម្រាប់បញ្ជីពេញ។

## អរគុណ

អរគុណ [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) និង [Latchkey](https://latchkey.dev) ដែលគាំទ្រ Open Rattle។

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## អាជ្ញាបណ្ណ

Copyright 2026 Anthropic PBC

កូដស្ថិតក្រោម [Apache License 2.0](../../LICENSE) លើកលែងតែកន្លែងដែល `NOTICE` ឬឯកសារ license របស់ folder ប្រាប់ផ្សេង។ [`NOTICE`](../../NOTICE) រាយ notice សម្រាប់ការងាររបស់អ្នកដទៃ។
