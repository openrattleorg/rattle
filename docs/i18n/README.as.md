# Open Rattle: আপুনি অৱদান দিব পৰা মুক্ত উৎসৰ Rattle

<!-- intro:start -->
Open Rattle হৈছে Rattle ৰ মুক্ত উৎস সম্প্ৰদায়িক ফৰ্ক, Rust ৰ দৰে প্ৰগ্ৰেমিং ভাষা যাৰ প্ৰগ্ৰেমবোৰে যন্ত্ৰই পৰীক্ষা কৰা প্ৰমাণ বহন কৰে।
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**পৃষ্ঠপোষক:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[পৃষ্ঠপোষক হওক →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**স্বাগতম!** Open Rattle হৈছে [Rattle](https://github.com/anthropics/rattle) ৰ মুক্ত উৎস সম্প্ৰদায়িক ফৰ্ক, Anthropic ৰ Rust ৰ দৰে ভাষা যাৰ প্ৰগ্ৰেমবোৰে যন্ত্ৰই পৰীক্ষা কৰা প্ৰমাণ বহন কৰে। মূল প্ৰকল্পটো অৱদান গ্ৰহণ নকৰা গৱেষণা পূৰ্বদৰ্শন। আমি ইয়াত গ্ৰহণ কৰো: মানুহৰ পৰা, AI এজেণ্টৰ পৰা, আৰু এজেণ্টৰ সৈতে কাম কৰা লোকৰ পৰা। ছাইট: [openrattle.org](https://openrattle.org/)। চেট: [Discord](https://discord.gg/gbQxNXMdR2)। Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/)। পেকেজ: [crates.openrattle.org](https://crates.openrattle.org/) ত তালিকাভুক্ত, আৰু যিকোনোৱে [এটা প্ৰকাশ](../../stack/cargo-rattle/GUIDE.md#publish-a-package) কৰিব পাৰে।

**পুঁজি সুৰক্ষিত: Open Rattle আহা দুবছৰৰ বাবে সম্পূৰ্ণ বহনক্ষম।** প্ৰতিটো pull request 24 ঘণ্টাৰ ভিতৰত পৰ্যালোচনা আৰু সিদ্ধান্ত লোৱা হয়।

**সুৰক্ষা ফুটা, বা পাছ হোৱা মিছা প্ৰমাণ পালে? [ইয়াত ব্যক্তিগতভাৱে জনাওক](https://github.com/openrattleorg/rattle/security/advisories/new)।** যিকোনো GitHub একাউণ্টে পঠিয়াব পাৰে, আৰু প্ৰথমে আমাক সুধিবৰ প্ৰয়োজন নাই। কেৱল মেইনটেইনাৰসকলেহে দেখিব পাৰে। অনুগ্ৰহ কৰি ইয়াৰ বাবে ৰাজহুৱা সমস্যা নুখুলিব।

ভয় নকৰাকৈ যিকোনো সমস্যা বা pull request পঠিয়াওক। আমি সৎ ভুলৰ বাবে কাকো ব্লক নকৰো, কেৱল জানি-বুজি কৰা ক্ষতিকাৰক ক'ডৰ বাবেহে। আমি অহা বেছিভাগেই মাৰ্জ কৰো আৰু দ্ৰুতভাৱে আগবাঢ়ো, সেয়ে ইয়াত অৱদান সোনকালে বাঢ়ে। মেইনটেইনাৰৰ নিজা ৰেকৰ্ড (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` আৰু `reviews/`) ৰাজহুৱা, যাতে আপোনাৰ AI এ ইয়াৰ পৰা শিকিব পাৰে। Anthropic আৰু OpenAI ৰ এনে কাৰ্যসূচী আছে যিয়ে মুক্ত উৎস অৱদানকাৰীক বিনামূলীয়া Claude আৰু Codex প্লেন দিয়ে: ইয়াত আপোনাৰ কামে আপোনাৰ আবেদন সমৰ্থন কৰিব পাৰে।

**pull request খোলাৰ আগতে পৰীক্ষা চলাওক:** commit কৰক, `python3 tools/check.py` চলাওক, ই যি জনায় ঠিক কৰক, আৰু ই ছপা কৰা শাৰীটো PR বিৱৰণত পেষ্ট কৰক: সেয়া আপোনাৰ পৰীক্ষা সেউজীয়া বুলি প্ৰমাণ। ইয়াক অবিহনে, বা পুৰণি ফলাফলৰ সৈতে, CI নচলে, PR মাৰ্জ হ'ব নোৱাৰে আৰু বটে আপোনালৈ ঘূৰাই পঠিয়ায়। কমাণ্ডে আপোনাৰ পৰিৱৰ্তনৰ পৰীক্ষা বাছে আৰু আপোনাৰ যন্ত্ৰই চলাব নোৱাৰাবোৰ তালিকাভুক্ত কৰে। সৎ ভুলত সমস্যা নাই কাৰণ সেইবোৰ পাৰ হ'ব নোৱাৰে: CI এ প্ৰতিটো pull request পুনৰ পৰীক্ষা কৰে, আৰু সকলো পৰীক্ষা পাছ নোহোৱালৈকে একো মাৰ্জ নহয়। এটা বিফল হ'লে আপুনি বা আপোনাৰ AI এ ঠিক কৰি পুনৰ push কৰে; মেইনটেইনাৰে আপোনাৰ বাবে ঠিক নকৰে। ডাঙৰ pull request ত মূল মেইনটেইনাৰে CI চলাই চায়।

> [!NOTE]
> Open Rattle Anthropic ৰ সৈতে জড়িত নহয় আৰু তেওঁলোকে অনুমোদন কৰা নাই। "Rattle" Anthropic ৰ মূল প্ৰকল্পৰ নাম। এই ফৰ্কে ইয়াৰ অৱদানকাৰীসকলক ৰাখে, আৰু মূল ফাইলত আমাৰ পৰিৱৰ্তন Git ইতিহাসত লিপিবদ্ধ।

## ইয়াৰ পৰা আৰম্ভ কৰক

| আপুনি | ক'ৰ পৰা |
|---|---|
| Rattle ত নতুন | [সহায়িকা](../../rattle/docs/GUIDE.md), তাৰ পিছত [AnTT পৰিচয়](../../antt/docs/primer.md) |
| কাম বিচাৰিছে | ক্ৰমৰ বাবে [ROADMAP.yaml](../../ROADMAP.yaml), দুবাৰ নকৰিবলৈ [খোলা pull request](https://github.com/openrattleorg/rattle/pulls) |
| অৱদান দিবলৈ সাজু | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): পৰিৱৰ্তন কেনেকৈ সোমায় |
| ডাঙৰ লক্ষ্য বিচাৰিছে | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, ৱেব, RISC-V, ARM64, GPU |
| সিদ্ধান্ত কেনেকৈ হয় | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) আৰু [MAINTAINERS](../../MAINTAINERS) |
| AI এজেণ্ট (বা এজনক পঠিয়াইছে) | [AGENTS.md](../../AGENTS.md) আৰু [skills](../../skills), তাৰ পিছত CONTRIBUTING.yaml |
| মূল প্ৰকল্পত PR আছে | ইয়াত খোলক। আমি চাব বিচাৰো |
| ফুটা পাইছে | [ব্যক্তিগতভাৱে জনাওক](https://github.com/openrattleorg/rattle/security/advisories/new), প্ৰথমে নুসুধিব |
| প্ৰশ্ন বা ধাৰণা আছে | [সমস্যা খোলক](https://github.com/openrattleorg/rattle/issues/new) |

### ভঁৰালৰ মানচিত্ৰ

- **ক'ড:** ভাষা, কম্পাইলাৰ আৰু মূল লাইব্ৰেৰী [`rattle/`](../../rattle/README.md) ত; প্ৰমাণ পৰীক্ষক [`antt/`](../../antt/README.md) ত; ৱেব এপ্লিকেচন ষ্টেক [`stack/`](../../stack/README.md) ত। ইয়াৰ crate সূচীয়ে প্ৰতিটো crate এ কি কৰে আৰু কিহৰ ওপৰত নিৰ্ভৰ কৰে দেখুৱায়।
- **নথি:** [ভাষা সহায়িকা](../../rattle/docs/GUIDE.md) `rattle/docs/` ত আছে। মূল [`docs/`](../../docs/templates/project-yaml/README.md) এ প্ৰকল্পৰ YAML ফৰ্ম ৰাখে; [`stack/docs/`](../../stack/docs/README.md) হৈছে API পৃষ্ঠা নিৰ্মাণ কৰা সঁজুলি।
- **অৱস্থা:** এতিয়া কি কাম কৰে জানিবলৈ [crate সূচী](../../stack/README.md) বা [প্লেটফৰ্ম সমৰ্থন](../../README.md#platform-support) ৰ পৰা আৰম্ভ কৰক। [PLAN](../../PLAN.yaml) এ বৰ্তমানৰ লক্ষ্য, [TODO](../../TODO.yaml) এ নিৰ্দিষ্ট খোলা কাম, আৰু [ROADMAP](../../ROADMAP.yaml) এ দীৰ্ঘম্যাদী প্লেটফৰ্ম লক্ষ্য তালিকাভুক্ত কৰে।

## দহ মিনিটত চেষ্টা কৰক

AnTT প্ৰমাণ পৰীক্ষক Linux আৰু Apple silicon Mac ত Cargo ৰে নিৰ্মাণ হয়। Git আৰু [rustup](https://rustup.rs) লাগিব; প্ৰথম `cargo` এ নিৰ্ধাৰিত toolchain ইনষ্টল কৰে।

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

শেষ কমাণ্ডে AnTT মূল লাইব্ৰেৰী পৰীক্ষা কৰে। ইয়াৰ শেষ শাৰীয়ে গৃহীত ঘোষণাৰ সংখ্যা আৰু `0 not` জনাব লাগে। এতিয়া `antt/lib` ত এটা প্ৰমাণ সলনি কৰি পুনৰ পৰীক্ষা কৰিব পাৰে। অধিক [macOS ত AnTT নিৰ্মাণ](../../antt/docs/building-on-macos.md) ত, আৰু [পৰিচয়](../../antt/docs/primer.md) এ ভাষা শিকায়। Rattle কম্পাইলাৰ নিৰ্মাণত বেছি সময় লাগে, x86-64 Linux ত: [উৎসৰ পৰা নিৰ্মাণ](../../rattle/README.md#building-from-source) চাওক।

## আপোনাৰ প্ৰথম pull request

| পদক্ষেপ | কি কৰিব |
|---|---|
| 1. সৰু কিবা বাছক | আখৰ ভুল, নথিত ভুল পদক্ষেপ, বা [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. ফৰ্ক আৰু branch | GitHub ত এই ভঁৰাল ফৰ্ক কৰি পৰিৱৰ্তনৰ নামেৰে branch বনাওক |
| 3. পৰিৱৰ্তন কৰক | এটা বিষয়। commit কৰি `python3 tools/check.py` চলাই ঠিক কৰক (বাধ্যতামূলক) |
| 4. pull request খোলক | `main` লৈ। ছপা শাৰী পেষ্ট কৰক আৰু AI সহায় হ'লে মডেলৰ নাম দিয়ক |
| 5. উত্তৰ পঢ়ক | পৰীক্ষা আৰু পৰ্যালোচনা চলে। ফলাফল ঠিক কৰি push কৰক; সকলো পাছ হ'লে মাৰ্জ হয় |

## Open Rattle কেনেকৈ তুলনা হয়

Rattle ৰ সকলো ফৰ্ক, নিজা commit অনুসৰি ক্ৰমবদ্ধ। [`tools/site-stats`](../../tools/site-stats) ৰ পৰিসংখ্যা কামে প্ৰতি কেইমিনিটমানত পুনৰ গণনা কৰি এই তালিকা পুনৰ আঁকে; পাঠ হিচাপে চাবলৈ ক্লিক কৰক।

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## মূল Rattle ত আমি যি যোগ কৰো

Open Rattle [Anthropic ৰ Rattle](https://github.com/anthropics/rattle) ৰ পৰা আৰম্ভ হৈছিল আৰু তাত থকা সকলো ৰাখে। তালিকাই দুয়োটাৰ সাজু কাৰ্য গণনা কৰে; [openrattle.org](https://openrattle.org/#original) তো আছে।

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

আমাৰ নিজা কাৰ্য তালিকাৰ বিপৰীতে গণনা কৰা, পৰিকল্পিত হওক বা নহওক। আমাৰ বেছিভাগ সংযোজন পৰীক্ষিত, এতিয়াও প্ৰমাণিত নহয়।

<!-- original:end -->

## প্লেটফৰ্ম সমৰ্থন

Rattle ৰ কিমান সাজু, গণনা কৰা: 25/150 মানে 150 ৰ 25, মুঠ সেউজীয়া। প্ৰতিটো কাৰ্যৰ নিজা শাৰী আৰু পৰীক্ষা বিন্দু আছে: UI তালিকাই প্ৰতিটো প্লেটফৰ্মত প্ৰতিটো জেশ্চাৰ, বুটাম আৰু মেনু দেখুৱায়, আৰু তলৰ তালিকাই প্ৰতিটো সাজু কাৰ্যৰ পৰীক্ষাৰ নাম দিয়ে; [ROADMAP.yaml](../../ROADMAP.yaml) এ প্ৰমাণৰ A1 ৰ পৰা A3 স্তৰ ব্যাখ্যা কৰে। একে তালিকা [openrattle.org](https://openrattle.org/#support) ত আছে। দুয়োটা `main` ৰ [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) ৰ পৰা বনোৱা হয় আৰু নিজে অনুসৰণ কৰে: কাৰ্য সম্পূৰ্ণ কৰা pull request সোমোৱাৰ কেইমিনিটমানৰ পিছত ই সেউজীয়া হয়।

<!-- support:start -->

🟢 সাজু: সকলো বিন্দু সম্পূৰ্ণ · 🟡 আহি আছে: 25/150 মানে 150 ৰ 25 সম্পূৰ্ণ · 🔴 পৰিকল্পিত নহয় · ⚪ প্ৰযোজ্য নহয়

**অপাৰেটিং চিষ্টেম আৰু প্ৰচেছৰ**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**ফ্ৰণ্টএণ্ড আৰু UI: প্ৰতিটো প্লেটফৰ্মত প্ৰতিটো কাৰ্য**

**কিমান কাম, গণনা কৰা**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**মাউছ, trackpad আৰু stylus**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad আৰু Android ফোন আৰু টেবলেটে কম্পিউটাৰৰ দৰে মাউছ বা trackpad লয়; iPhone এ কেৱল AssistiveTouch ছেটিঙেৰেহে পইণ্টাৰ দেখুৱায়। উৎস: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, ডাঙৰ পৰ্দাৰ ইনপুট](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens)।

**টাচস্ক্ৰীণ**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS ইয়াত আছে কাৰণ টাচস্ক্ৰীণ Mac 2026 ৰ নৱেম্বৰত বিক্ৰী আৰম্ভ হৈছিল; আন Mac ত এই শাৰীবোৰে Sidecar ৰ যোগেদি iPad বিচাৰে। উৎস: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos)।

**কীবোৰ্ড, পাঠ আৰু clipboard**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

এপৰ ভিতৰৰ শ্বৰ্টকাট iPhone, iPad আৰু Android তো ভৌতিক কীবোৰ্ডৰ সৈতে কাম কৰে। গ্ল'বেল শ্বৰ্টকাট, যিয়ে আন এপ আগত থাকোঁতেও কাম কৰে, ডেস্কটপ বৈশিষ্ট্য: আমি ইয়াৰ বাবে কোনো iOS কল নাপালোঁ, আৰু Android ত কেৱল এক্সেচিবিলিটী সেৱাইহে আন এপৰ কী দেখে। উৎস: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, কীবোৰ্ড শ্বৰ্টকাট](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html)।

**ফৰ্ম ফিল্ড**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**স্ক্ৰ'লিং আৰু বিন্যাস**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**মেনু, ডায়লগ আৰু পপআপ**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**সাজু উপাদান**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**ৰূপ, মিডিয়া আৰু গতি**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**এক্সেচিবিলিটী আৰু ভাষা**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**উপাদান**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**চিগনেল আৰু অৱস্থা**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**এছিংক্ৰনাছ কাম আৰু টাইমাৰ**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**পৃষ্ঠা আৰু routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**ৱেবছাইট**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**ছাৰ্ভাৰ সেৱা**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**ডেস্কটপ বা ফোন এপ**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad আৰু Android এও এটা এপৰ কেইবাটাও উইণ্ড' খোলে, আৰু iPadOS 26 ত এপৰ বাবে মেনু বাৰ আছে। কম্পনে ৱেব Vibration API (সকলো ব্ৰাউজাৰ নহয়), Mac trackpad আৰু থকা Windows ডিভাইচ সামৰে। উৎস: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics)।

**ডেভেলপাৰ সঁজুলি**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**আন্তঃগাঁথনি: চলোৱা আৰু deploy**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**আন্তঃগাঁথনি: ভঁৰাল, ডেটাবেছ, কিউ আৰু AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**আন্তঃগাঁথনি: কেৱল এটা প্ৰদানকাৰীয়ে দিয়ে**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**ছাইন-ইন, একাউণ্ট আৰু ক্লাউড ভঁৰাল**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a মানে প্ৰদানকাৰীৰ নিজা নথিত তেনে সেৱা নেদেখুৱায়। GitHub, Amazon আৰু X এ পৰিচয় টোকেন নিদিয়ে, সেয়ে Rattle এ কোনে ছাইন ইন কৰিছে তেওঁলোকৰ API ক সুধিব। Amazon আৰু LinkedIn এ এপে নিজৰ ছাইন-ইন বাতিল কৰাৰ উপায় নথিভুক্ত কৰা নাই। কাম #70 ত অনুসৰণ কৰা হয়। উৎস: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud)।

**চিপ, Python আৰু PyTorch: কম্পাইল আৰু চলোৱা**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

চমু বিন্দুবোৰে Rattle এ ব্যৱহাৰ কৰিবলগীয়া বিক্ৰেতাৰ সঁজুলিৰ নাম দিয়ে। Python আৰু PyTorch চিপ নহয়: সেইবোৰৰ স্তম্ভই কিবা এটা সেইবোৰৰ বাবে লিখা ক'ডলৈ কেনেকৈ যায় কয়। RISC-V প্ৰচেছৰ, সেয়ে প্ৰগ্ৰেম পোনপটীয়াকৈ চলে আৰু একো কপি কৰা নহয়। কাম GPU ৰ বাবে #22, TPU, Trainium আৰু Inferentia ৰ বাবে #24, RISC-V ৰ বাবে #14 আৰু Python আৰু PyTorch ৰ বাবে #26 ত অনুসৰণ কৰা হয়। উৎস: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html)।

**চিপ, Python আৰু PyTorch: গণনা, মডিউল আৰু বহু চিপ**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium আৰু Inferentia এ নিৰ্দেশনা গোট প্ৰকাশ নকৰে, সেয়ে Rattle এ StableHLO আৰু সেইবোৰৰ নিজা কম্পাইলাৰৰ যোগেদি সেইবোৰলৈ যায়। উৎস: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [Cloud TPU ত PyTorch](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu)।

**চিপ, Python আৰু PyTorch: সঁজুলি, পৰীক্ষা আৰু প্ৰমাণ**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

বিক্ৰেতাৰ কম্পাইলাৰ, driver আৰু চিপক বিশ্বাস কৰা হয়, প্ৰমাণ কৰা হোৱা নাই।

**সম্পূৰ্ণ ষ্টেকজুৰি**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**ভাষা: প্ৰতিটো কাৰ্য**

**সাজু**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**আহি আছে**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**পৰিকল্পিত নহয়**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**মূল লাইব্ৰেৰী: প্ৰতিটো কাৰ্য**

**সাজু**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**আহি আছে**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**কম্পাইলাৰ: প্ৰতিটো কাৰ্য**

**সাজু**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**আহি আছে**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**পৰিকল্পিত নহয়**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**প্ৰমাণ: প্ৰতিটো কাৰ্য**

**সাজু**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**আহি আছে**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**সঁজুলি: প্ৰতিটো কাৰ্য**

**সাজু**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**আহি আছে**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**বেকএণ্ড আৰু ছাৰ্ভাৰ: প্ৰতিটো কাৰ্য**

**সাজু**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**আহি আছে**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**ক্লাউড আৰু আন্তঃগাঁথনি: প্ৰতিটো কাৰ্য**

**সাজু**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**আহি আছে**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, accelerator আৰু Python: প্ৰতিটো কাৰ্য**

**সাজু**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**আহি আছে**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## সহায় কৰিবলৈ ভাল ঠাই

| ক্ষেত্ৰ | উদাহৰণ | Rattle নিৰ্মাণ লাগিবনে? |
|---|---|---|
| নথি | আখৰ ভুল, ভুল পদক্ষেপ, সহায়িকাত অধিক উদাহৰণ | নহয় |
| AnTT সঁজুলি | `antt-lsp`, formatter, ভুল বাৰ্তা | নহয়, AnTT Cargo ৰে নিৰ্মাণ হয় |
| Mac | Apple silicon ত AnTT নিৰ্মাণ আৰু cache কৰক: [কেনেকৈ](../../antt/docs/building-on-macos.md) | নহয় |
| প্ৰমাণ আৰু উদাহৰণ | [উদাহৰণ](../../rattle/examples) ত নতুন পৰীক্ষিত প্ৰগ্ৰেম | হয় |
| কম্পাইলাৰ আৰু লাইব্ৰেৰী | ভুল নিৰ্ণয়, চুক্তি থকা লাইব্ৰেৰী কাৰ্য | হয় |
| গৱেষণা | তলৰ [খোলা প্ৰশ্ন](../../README.md#open-questions) | প্ৰথমে সমস্যা খোলক |

Mac ত [AnTT](../../antt/docs/building-on-macos.md) ৰে আৰম্ভ কৰক: দহ মিনিটতকৈ কমত নিৰ্মাণ হয়। সম্পূৰ্ণ Rattle কম্পাইলাৰ x86-64 Linux ত নিৰ্মাণ হয় আৰু ঘণ্টা লাগে; Mac ত ভাৰ্চুৱেল মেচিনত x86-64 Linux এ কাম কৰে। লক্ষ্য Linux, macOS, Windows, iOS, Android, ৱেব, ARM64, RISC-V আৰু GPU। প্ৰতিটোৰ বাবে [ৰোডমেপত](../../ROADMAP.yaml) ট্ৰেকিং সমস্যা আছে।

## আমি কেনেকৈ কাম কৰো

- যিয়ে বা যিহেই লিখক, সকলো অৱদানক স্বাগতম। LLM এ সহায় কৰিলে কওক। PR ফৰ্মে সোধে।
- আপোনাৰ PR ৰ দায়িত্ব আপোনাৰ। ব্যাখ্যা কৰিবলৈ সাজু থাকক।
- AnTT এ প্ৰমাণ পৰীক্ষা কৰে, সেয়ে পাছ হোৱা প্ৰমাণ যেনেকৈ লিখা হওক শুদ্ধ।
- [বিশ্বস্ত ভিত্তি](../../CONTRIBUTING.yaml) ৰ পৰিৱৰ্তনে সাৱধানী মানৱ পৰ্যালোচনা পায়, কাৰণ তাত ভুল হ'লে মিছা প্ৰমাণ পাছ হ'ব পাৰে।
- দয়ালু হওক। ইয়াত বহু লোক আনুষ্ঠানিক যাচাইত নতুন। [সম্প্ৰদায়িক মানদণ্ড](../../.github/CODE_OF_CONDUCT.md) এ আমি কি চাব বিচাৰো, কি নিবিচাৰো, আৰু কিবা ভুল হ'লে কেনেকৈ জনাব কয়।

---

*এই README ৰ বাকী অংশ মূল প্ৰকল্পৰ পৰা আহিছে আৰু Anthropic এ প্ৰকাশ কৰা ধৰণে Rattle বৰ্ণনা কৰে।*

> [!WARNING]
> Rattle ৰ সুৰক্ষা পৰ্যালোচনা হোৱা নাই আৰু deployment বা অবিশ্বাসী বা ক্ষতিকাৰক ক'ড পৰীক্ষাৰ বাবে ব্যৱহাৰ কৰিব নালাগে।

Rattle হৈছে নিৰ্ভৰশীল প্ৰকাৰ থকা Rust ৰ দৰে ভাষা, তলৰ লক্ষ্যৰ সৈতে:

- **শুদ্ধতা**: Rattle এ সাধাৰণ প্ৰগ্ৰেমক আৰম্ভণিৰ পৰা শেষলৈকে, লক্ষ্য প্ৰচেছৰৰ কাৰ্যকৰী ফাইলৰ বাইটলৈকে যাচাই কৰিবলৈ দিয়ে। ই invariant ৰ যোগেদি মেম'ৰী সুৰক্ষা সামৰে, কিন্তু ডাঙৰ প্ৰগ্ৰেমৰ কাৰ্যগত শুদ্ধতা প্ৰমাণলৈকে বিস্তৃত, আৰু পৰিৱেশৰ বিষয়ে নিজৰ ধাৰণা স্পষ্টকৈ ঘোষণা কৰে।
- **দ্ৰুত কম্পাইল**: Rattle এ Rust তকৈ 10 গুণ দ্ৰুত debug build আৰু দ্ৰুত ক্ৰমবৰ্ধিত build লক্ষ্য কৰে, ক্ৰমবৰ্ধিত ম'ডত সম্পাদনাৰ পৰা binary লৈ 100ms ৰ তলত।
- **দ্ৰুত binary**: Rattle এ Rust ৰ দৰে যুক্তি প্ৰকাশ কৰিব পাৰে আৰু অপাৰেটিং চিষ্টেম kernel আৰু driver ৰ পৰা ভাষা ৰানটাইম আৰু বিতৰিত চিষ্টেমলৈকে নিম্ন-স্তৰৰ চিষ্টেম প্ৰগ্ৰেমিঙৰ বাবে উপযুক্ত। ইয়াৰ সম্পূৰ্ণ যাচাইকৃত নিজা O3 back end আছে যি LLVM O3 ৰ সৈতে প্ৰতিযোগিতা কৰে।

শক্তিশালী শুদ্ধতা নিশ্চয়তা আৰু সৰু বিশ্বস্ত ক'ড ভিত্তিৰ সৈতে ব্যৱহাৰিক সাধাৰণ চিষ্টেম নিৰ্মাণৰ বাবে Rattle নিৰ্মাণ কৰা হৈছে। ডাঙৰ ক'ড ভিত্তি আৰু মডেলৰ বাঢ়ি অহা সামৰ্থ্যলৈ বিস্তাৰ হ'বলৈ Rattle ডিজাইন কৰা হৈছে, য'ত বুদ্ধিমান মডেলে জটিল প্ৰয়োগ স্বয়ংক্ৰিয়ভাৱে প্ৰমাণ কৰাত সহায় কৰিব পাৰে। আমি বিশ্বাস কৰো যে LLM এ বেছিভাগ ক'ড লিখোঁতে, শুদ্ধ আৰু সুৰক্ষিত চিষ্টেম নিৰ্মাণৰ বাবে আনুষ্ঠানিক প্ৰগ্ৰেম যাচাই এক গুৰুত্বপূৰ্ণ প্ৰযুক্তি।

এই ভঁৰালত কেইবাটাও মূল অংশ আছে:

| ফোল্ডাৰ | বিষয়বস্তু |
|---|---|
| [`rattle/`](../../rattle/README.md) | Rattle ভাষা: কম্পাইলাৰ, প্ৰগ্ৰেম যুক্তি, মূল লাইব্ৰেৰী, উদাহৰণ |
| [`antt/`](../../antt/README.md) | AnTT, নিৰ্ভৰশীল প্ৰকাৰ যুক্তি আৰু বিৱৰণ আৰু প্ৰমাণ সহায়ক |
| [`x86-model/`](../../x86-model/README.md) | Lean আৰু AnTT ত x86 প্ৰচেছৰ আৰু Linux আন্তঃপৃষ্ঠৰ আনুষ্ঠানিক মডেল |

## অৱলোকন

Rattle কাৰ্যবোৰ AnTT ত ঘোষিত `requires` আৰু `ensures` চুক্তিৰে চিহ্নিত। উদাহৰণস্বৰূপে, এই [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) প্ৰৱেশ কাৰ্যই সীমা পৰীক্ষা নকৰে, কাৰণ প্ৰতিজন কলাৰে ইনডেক্স সীমাৰ ভিতৰত বুলি প্ৰমাণ কৰে।

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle ৰ MIR, কম্পাইলাৰৰ মধ্যৱৰ্তী উপস্থাপন, ত সম্পূৰ্ণ সংজ্ঞায়িত আনুষ্ঠানিক অৰ্থবিজ্ঞান আছে, আৰু কাৰ্যগত বিৱৰণ MIR ৰ প্ৰমাণ বাধ্যবাধকতালৈ উন্নীত হয়। তাৰ পিছত কম্পাইলাৰে যাচাইকৃত back end ৰ যোগেদি MIR ক x86 Linux binary লৈ নমায়, প্ৰতিটোৱে উৎস প্ৰগ্ৰেমৰ অৰ্থ ৰক্ষা হয় বুলি প্ৰমাণ কৰিব লাগে। পৃষ্ঠ ভাষাৰ এতিয়াও সংজ্ঞায়িত অৰ্থবিজ্ঞান নোহোৱাত, front end এ Rattle উৎস MIR লৈ কম্পাইল কৰে বুলি বিশ্বাস কৰা হয়।

কম্পাইলাৰ নিজে [পোনপটীয়াকৈ AnTT ৰ পৰা bootstrap কৰা](../../rattle/README.md#bootstrapping)। অধিক আমাৰ [ভাবুকি মডেল](../../rattle/docs/THREAT_MODEL.md) ত।

## প্ৰদৰ্শন

### Rattle

- সৰু অভিব্যক্তি ভাষাৰ পৰা x86 কাৰ্যকৰী ফাইললৈ [যাচাইকৃত কম্পাইলাৰ](../../rattle/examples/exprc/README.md)। ইয়াৰ বিৱৰণ এটা সৰল interpreter, আৰু ইয়াৰ উপপাদ্য এশাৰী: Linux এ উলিওৱা বাইট লোড কৰি চলালে, সিহঁতে interpreter এ ঘূৰাই দিয়াখিনি ছপা কৰে।
- সম্পূৰ্ণ ফাইল libdeflate তকৈ প্ৰায় 1.5 গুণ সোনকালে ডিকম্প্ৰেছ কৰা [যাচাইকৃত zlib](../../rattle/examples/zlib/README.md), যি আমাৰ প্ৰাৰম্ভিক বেঞ্চমাৰ্কত আটাইতকৈ দ্ৰুত অযাচাইকৃত লাইব্ৰেৰী। তিনিটা প্ৰয়োগে একে 500-শাৰীৰ বিৱৰণ পূৰণ কৰে, আৰু ইনলাইন AVX-512 assembly ও প্ৰমাণিত।
- [যাচাইকৃত ray tracer](../../rattle/examples/ray_tracer/README.md): বাস্তৱ সংখ্যাৰ পদাৰ্থ বিজ্ঞানৰ পৰা floating-point ভুল, SIMD আৰু thread লৈকে প্ৰমাণিত। ইয়াৰ বিৱৰণ সম্ভাৱনাগতভাৱে rendering সমীকৰণৰ ওচৰ চাপে, আৰু ইয়াৰ প্ৰয়োগে নিযুত আকৃতিৰ দৃশ্যত উদ্যোগ ray tracer ৰ সৈতে প্ৰতিযোগিতা কৰে (প্ৰাৰম্ভিক ফলাফল)।

### AnTT

- AnTT লাইব্ৰেৰী হিচাপে [প্ৰায় সম্পূৰ্ণ Lean Mathlib](../../antt/mathlib/README.md): 230,000 তকৈ অধিক উপপাদ্য অনুবাদ আৰু পৰীক্ষা কৰা হৈছে।
- [বিস্তৃত ৰীমান অনুমানৰ বৰ্তমানৰ এটা Lean প্ৰমাণ](../../antt/mathlib/README.md), Levent Alpöge ৰ প্ৰমাণৰ ওপৰত আধাৰিত, Claude ৰে আনুষ্ঠানিক কৰা, 1.4 GB AnTT প্ৰমাণ পদলৈ অনুবাদ আৰু পৰীক্ষা কৰা। আপোনাৰ Rattle প্ৰগ্ৰেম পৰীক্ষা কৰা সেই একে পৰীক্ষকে গৱেষণা গণিতলৈ বিস্তাৰ হয়। মন কৰিব যে এই প্ৰমাণে এতিয়াও সমনীয়া পৰ্যালোচনা পাৰ হোৱা নাই।

### x86 প্ৰচেছৰৰ আনুষ্ঠানিক মডেল

- [মডেলৰ ভিতৰত Linux boot হয়](../../x86-model/x86-examples/README.md), চাৰিটা প্ৰচেছৰত reset ৰ পৰা shell লৈ। আনকি ভাৰ্চুৱেল মেচিনত দ্বিতীয় Linux ও boot কৰিব পাৰে। মডেলটো কাৰ্যকৰী (Lean ত) আৰু আচল kernel চলাবলৈ যথেষ্ট সম্পূৰ্ণ।
- GCC, Python, JIT থকা Java, nginx আৰু Doom ৰ দৰে [সম্পূৰ্ণ userspace প্ৰগ্ৰেম](../../x86-model/x86-examples/README.md) কাম কৰে। আনকি Lean মডেলৰ ভিতৰত কাম কৰে আৰু মডেলটোৰ বিষয়ে প্ৰমাণ নিজে পৰীক্ষা কৰে।
- Rattle প্ৰদৰ্শনৰ Lean সমতুল্য, [Lean ত সৰু অভিব্যক্তি ভাষাৰ যাচাইকৃত কম্পাইলাৰ](../../x86-model/x86-demo/README.md), মডেলৰ বিপৰীতে প্ৰগ্ৰেম কেনেকৈ প্ৰমাণ হয় দেখুৱায়।

## আৰম্ভণি

- Rattle ত চিষ্টেম লিখিবলৈ [কম্পাইলাৰ নিৰ্মাণ](../../rattle/README.md#building-from-source) কৰক আৰু [সহায়িকা](../../rattle/docs/GUIDE.md) পঢ়ক।
- AnTT শিকিবলৈ [পৰিচয়](../../antt/docs/primer.md) পঢ়ক।
- AI মডেলৰ সৈতে কাম কৰিবলৈ তাক [skills](../../skills) দিয়ক। ইহঁতে Agent Skills মানদণ্ড অনুসৰণ কৰে, সেয়ে আপোনাৰ সঁজুলিৰ skills ফোল্ডাৰলৈ কপি কৰিব পাৰি।
- x86 প্ৰচেছৰ মডেলত binary চলাবলৈ [build নিৰ্দেশনা](../../x86-model/README.md#building) অনুসৰণ কৰক আৰু [demo প্ৰগ্ৰেম](../../x86-model/x86-examples/README.md) চাওক।

## সুৰক্ষা টোকা

[ভাবুকি মডেল](../../rattle/docs/THREAT_MODEL.md) এ বিশ্বস্ত ভিত্তি আৰু জ্ঞাত ফাঁক তালিকাভুক্ত কৰে। [AnTT README](../../antt/README.md#trusted-base) এ প্ৰমাণ পৰীক্ষকৰ বিশ্বস্ত ভিত্তি বৰ্ণনা কৰে।

- AnTT আৰু Rattle দুয়োটাৰে জ্ঞাত আৰু সম্ভৱতঃ আন ফাঁক আছে। অনুগ্ৰহ কৰি প্ৰডাকচনত ব্যৱহাৰ নকৰিব।
- Rattle ৰ বৰ্তমানৰ bootstrap toolchain অযাচাইকৃত AnTT ৰ ওপৰত নিৰ্ভৰ কৰে, যি Rust toolchain ৰ ওপৰত নিৰ্ভৰ কৰে। `rattle` কাৰ্যকৰী ফাইলে AnTT আৰু musl স্থিৰভাৱে লিংক কৰা বাবে, Rattle কম্পাইলাৰৰ উপপাদ্য ইয়াত হুবহু প্ৰযোজ্য নহয়।
- আমাৰ প্ৰমাণ x86 আৰু Linux ৰ মডেলত শেষ হয় যি প্ৰমাণিত নহয়, কেৱল আচলৰ প্ৰতি বিশ্বস্ত বুলি পৰীক্ষিত। ই পৰিৱেশৰ বিষয়ে এনে ধাৰণা কৰে যাক চলাওঁতে একোৱে পৰীক্ষা নকৰে। উদাহৰণস্বৰূপে, প্ৰচেছৰ আৰু kernel বাগমুক্ত, কোনো debugger সংলগ্ন নহয়, আৰু কোনেও (প্ৰগ্ৰেমকে ধৰি) `/proc` যোগেদি ইয়াৰ মেম'ৰীত নিলিখে বুলি ধৰে। [ভাবুকি মডেলৰ সাৰাংশ](../../rattle/docs/THREAT_MODEL.md#the-machine) আৰু [Linux](../../x86-model/x86-user/docs/CLAIM.md) আৰু [প্ৰচেছৰ](../../x86-model/x86/docs/CLAIM.md) ৰ সম্পূৰ্ণ ধাৰণা চাওক।
- যাচাইয়ে আপোনাক শত্ৰুতামূলক build ফাইল বা বিষাক্ত cache ৰ পৰা ৰক্ষা নকৰে। আপুনি বিশ্বাস নকৰা লোক বা কামৰ সৈতে AnTT বা Bazel cache ভাগ নকৰিব।
- প্ৰমাণ অবিহনে নিৰ্মাণ কৰা প্ৰগ্ৰেমৰ বিষয়ে Rattle এ কোনো নিশ্চয়তা নিদিয়ে।
- `tools` আৰু `tests` ৰ স্ক্ৰিপ্ট কেৱল বিশ্বস্ত ইনপুটৰ বাবে।

## খোলা প্ৰশ্ন

- **প্ৰভাৱ**: বিৱৰণে এটা কাৰ্যই কোন চিষ্টেম কল কৰে, আৰু panic বা শেষ নোহোৱা হ'ব পাৰে নেকি ক'ব পাৰে, কিন্তু প্ৰতিটো দাবীৰ নিজা ব্যৱস্থা আছে। পৃষ্ঠ ভাষাত প্ৰভাৱ ব্যৱস্থাই সেইবোৰ এক কৰিব পাৰিবনে?
- **বিৱৰণ পঠনযোগ্যতা**: AnTT নজনা পাঠকৰ বাবে বিৱৰণ কেনেকৈ বোধগম্য কৰিব? আৰু tactic গ্ৰহণৰ বাবে "সফলতাৰ গভীৰতা" কেনেকৈ ডিজাইন কৰিব?
- **stack আৰু heap আবণ্টনৰ সৈতে অচলাৱস্থা-মুক্তি প্ৰমাণ**: Rattle ৰ অৰ্থবিজ্ঞানে stack আৰু heap শেষ হোৱা মডেল কৰে, কিন্তু এতিয়াও ৰোধ কৰাৰ উপায় নিদিয়ে। সম্পদ সীমা বিৱৰণত কেনেকৈ দেখা দিয়া উচিত, আৰু optimizing back end লৈ কেনেকৈ যোৱা উচিত?
- **liveness আৰু স্থিৰ-সময় প্ৰমাণ**: সমাপ্তি প্ৰমাণ কৰিব পাৰি, কিন্তু সময় আৰু side channel স্পৰ্শ কৰা liveness বা সুৰক্ষা ধৰ্ম দেখুওৱা নাযায়।
- **FFI প্ৰমাণ**: C লৈ কলে axiom হিচাপে ঘোষিত বিৱৰণ পায়, আৰু কোনো উপপাদ্যই ফল binary নাসামৰে। ভাষাৰ মাজত উপপাদ্য যোগ কৰাৰ পাতল উপায় আছেনে?
- **kernel প্ৰগ্ৰেমিঙৰ বাবে Rattle**: Rattle বিশ্বস্ত kernel প্ৰগ্ৰেমিঙৰ বাবে উপযুক্ত, কিন্তু freestanding লক্ষ্য, হাৰ্ডৱেৰ মডেল, আৰু কলিং কনভেনচন অনুসৰণ নকৰা assembly অংশ লাগিব।
- **অধিক লক্ষ্য**: বহু build কনফিগাৰেচন আৰু অপাৰেটিং চিষ্টেমত আমি লাইব্ৰেৰী crate কেনেকৈ প্ৰমাণ কৰিম? আজি কেৱল glibc নথকা x86-64 Linux সমৰ্থিত।
- **যাচাই বিস্তাৰ**: আজি Rattle এ এটা Linux userspace প্ৰক্ৰিয়া যাচাই কৰে। ডাঙৰ বিতৰিত চিষ্টেমৰ উপপাদ্যলৈ আমি কেনেকৈ যাম?
- **ক্ৰমবৰ্ধিত গ্ৰহণ**: বৰ্তমানৰ Rust crate গ্ৰাফত, আৰু JavaScript, JVM আৰু .NET ৰ দৰে আন ইক'চিষ্টেমৰ পৰা Rattle ক্ৰমে গ্ৰহণ কেনেকৈ সহজ কৰিম?
- **সঁজুলি আৰু পেকেজ ব্যৱস্থাপনা**: Rattle এ বৰ্তমান Bazel এ পৰিচালনা কৰা monorepo ধৰণৰ বিন্যাস ধৰি লয় আৰু পেকেজ ৰেজিষ্ট্ৰি নাই।

## কৃতজ্ঞতা স্বীকাৰ

Rattle প্ৰগ্ৰেমিং ভাষা সম্প্ৰদায়ৰ দশক জোৰা কামৰ ওপৰত আধাৰিত। আমি আটাইতকৈ বেছি ঋণী:

- **Rust**: Rattle ৰ বাক্যবিন্যাস, প্ৰকাৰ ব্যৱস্থা, MIR আৰু মূল লাইব্ৰেৰীয়ে Rust অনুসৰণ কৰে, আৰু আমাৰ borrow checker এ Polonius অনুসৰণ কৰে। আমাৰ pinning ডিজাইন withoutboats ৰ লেখাৰ পৰা আহিছে, বিশেষকৈ Pinned Places (withoutboats, 2024)।
- **RustBelt আৰু ইয়াৰ উত্তৰসূৰী**: আমাৰ প্ৰগ্ৰেম যুক্তি Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) আৰু ইয়াৰ সম্প্ৰসাৰণ (Gäher et al., OOPSLA 2026), আৰু Nola (Matsushita et al., PLDI 2025) ৰ ওপৰত নিৰ্মিত।
- **অৰ্থবিজ্ঞান**: আমাৰ MIR অৰ্থবিজ্ঞান MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) আৰু VIP (Lepigre et al., POPL 2022) ৰ ওপৰত নিৰ্ভৰ কৰে।
- **সমাপ্তি আৰু অচলাৱস্থা-মুক্তি**: আমি Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) আৰু Ghost Signals (Reinhard et al., CAV 2021) অনুসৰণ কৰো।
- **যাচাইকৃত কম্পাইল**: আমাৰ back end প্ৰমাণে CompCert (Leroy, CACM 2009) আৰু Concurrent CompCert (Cuellar et al., Princeton TR 2020) প্ৰবন্ধ, আৰু Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022) অনুসৰণ কৰে।
- **কম্পাইলাৰ আৰু ৰানটাইম**: আমি generics ৰ বাবে Swift ৰ পদ্ধতি, বহু LLVM অপ্টিমাইজেচন, Zig কম্পাইলাৰৰ ডেটা-কেন্দ্ৰিক ডিজাইন আৰু Mimalloc allocator ডিজাইন (Leijen et al., APLAS 2019) গ্ৰহণ কৰিছো।
- **প্ৰকাৰ যুক্তি**: AnTT এ উচ্চ আগমনাত্মক প্ৰকাৰ (Cavallo et al., POPL 2019) সহ Cartesian cubical type theory (Angiuli et al., MSCS 2021) প্ৰয়োগ কৰে। ই cooltt, redtt, Agda, আৰু András Kovács ৰ cctt আৰু smalltt ৰ ওপৰত নিৰ্মিত, আৰু ইয়াৰ লাইব্ৰেৰীয়ে Lean আৰু Mathlib অনুসৰণ কৰে।
- **প্ৰচেছৰ আৰু মেম'ৰী মডেল**: আমি x86 প্ৰচেছৰ বৰ্ণনা কৰা মানক অনিৰ্ধাৰণাত্মক কাৰ্যগত অৰ্থবিজ্ঞান প্ৰয়োগ কৰো। নিৰ্দেশনাৰ অৰ্থবিজ্ঞান Intel আৰু AMD হাতপুথি, আৰু Stratified Synthesis (Heule et al., PLDI 2016) ৰ দৰে পৰ্যৱেক্ষিত পৰীক্ষা ডেটাৰ সংমিশ্ৰণত আধাৰিত। আমি x86-TSO মেম'ৰী মডেল কৰো (Sewell et al., CACM 2010)।

সম্পূৰ্ণ তালিকাৰ বাবে [Rattle ৰ সম্পৰ্কিত কাম](../../rattle/RELATED_WORK.md), [AnTT উল্লেখ](../../antt/docs/sources.md) আৰু [notice](../../NOTICE) চাওক।

## ধন্যবাদ

Open Rattle ক সমৰ্থন কৰাৰ বাবে ধন্যবাদ, [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) আৰু [Latchkey](https://latchkey.dev)।

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## অনুজ্ঞাপত্ৰ

Copyright 2026 Anthropic PBC

`NOTICE` বা কোনো ফাইল বা ফোল্ডাৰৰ অনুজ্ঞাপত্ৰই আন কিবা নক'লে, ক'ড [Apache License 2.0](../../LICENSE) ৰ অধীনত। [`NOTICE`](../../NOTICE) ত তৃতীয় পক্ষৰ কামৰ জাননী তালিকাভুক্ত।
