# Open Rattle: উন্মুক্ত Rattle, যাতে আপনি অবদান রাখতে পারেন

<!-- intro:start -->
Open Rattle হলো কমিউনিটি পরিচালিত Rattle-এর একটি উন্মুক্ত ফর্ক। Rattle একটি Rust-সদৃশ প্রোগ্রামিং ভাষা, যার প্রোগ্রাম যন্ত্রে যাচাই করা প্রমাণ বহন করে।
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**স্পনসর:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[স্পনসর হোন →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**স্বাগতম!** Open Rattle হলো [Rattle](https://github.com/anthropics/rattle)-এর উন্মুক্ত কমিউনিটি ফর্ক, Anthropic-এর Rust-সদৃশ ভাষা যার প্রোগ্রাম যন্ত্রে যাচাই করা প্রমাণসহ আসে। মূলটি গবেষণা প্রিভিউ, যা অবদান নেয় না। আমরা এখানে নিই: মানুষ থেকে, AI এজেন্ট থেকে, আর এজেন্ট নিয়ে কাজ করা মানুষ থেকে। ওয়েবসাইট: [openrattle.org](https://openrattle.org/)। চ্যাট: [Discord](https://discord.gg/gbQxNXMdR2)। Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/)। ক্রেট: [crates.openrattle.org](https://crates.openrattle.org/) তালিকা দেয়; যে কেউ [নিজের ক্রেট প্রকাশ](../../stack/cargo-rattle/GUIDE.md#publish-a-package) করতে পারেন।

**অর্থায়িত: Open Rattle আগামী দুই বছরের জন্য পুরোপুরি টেকসই।** প্রতিটি পুল রিকোয়েস্ট ২৪ ঘণ্টার মধ্যে পর্যালোচনা ও নিষ্পত্তি করা হয়।

**কোনো নিরাপত্তা ত্রুটি, বা পাস হয়ে যাওয়া ভুয়া প্রমাণ পেয়েছেন? [এখানে গোপনে জানান](https://github.com/openrattleorg/rattle/security/advisories/new)।** যেকোনো GitHub অ্যাকাউন্ট জানাতে পারে, আগে জিজ্ঞেস করার দরকার নেই। রিপোর্ট শুধু রক্ষণাবেক্ষকরা দেখেন। অনুগ্রহ করে এর জন্য প্রকাশ্য ইস্যু খুলবেন না।

নির্দ্বিধায় যেকোনো ইস্যু বা পুল রিকোয়েস্ট জমা দিন। সৎ ভুলের জন্য আমরা কাউকে কখনো নিষিদ্ধ করি না, কেবল ইচ্ছাকৃত ক্ষতিকর কোডের জন্য। যা আসে তার বেশিরভাগ আমরা মার্জ করি ও দ্রুত এগোই, তাই এখানে অবদান তাড়াতাড়ি জমে। রক্ষণাবেক্ষকদের কাজের নোট (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml`, `reviews/`) প্রকাশ্য, যাতে আপনার AI তা থেকে শিখতে পারে। Anthropic ও OpenAI-এর প্রোগ্রাম ওপেন সোর্স অবদানকারীদের বিনামূল্যে Claude ও Codex প্ল্যান দেয়: এখানে আপনার কাজ আবেদনে সহায়ক হতে পারে।

**পুল রিকোয়েস্ট খোলার আগে পরীক্ষা চালান:** কমিট করুন, `python3 tools/check.py` চালান, যা জানায় তা ঠিক করুন, আর যে লাইন ছাপায় তা বিবরণে পেস্ট করুন: এটি জানায় আপনার পরীক্ষা পাস করেছে। এটি ছাড়া বা লাল ফলসহ CI চলে না, পুল রিকোয়েস্ট মার্জ করা যায় না এবং বট তা আপনার কাছে ফেরত পাঠায়। কমান্ডটি আপনার পরিবর্তনের উপযুক্ত পরীক্ষা বেছে নেয় এবং আপনার যন্ত্র যা চালাতে পারেনি তার তালিকা দেয়। সৎ ভুল ঠিক আছে কারণ তা পার পাবে না: CI প্রতিটি পুল রিকোয়েস্ট আবার যাচাই করে, আর সব পাস না করা পর্যন্ত কিছু মার্জ হয় না। কোনো পরীক্ষা ব্যর্থ হলে আপনি বা আপনার AI ঠিক করে আবার পুশ করবেন; রক্ষণাবেক্ষকরা আপনার হয়ে ঠিক করেন না। কার্নেল স্পর্শ করা পুল রিকোয়েস্টে কার্নেল রক্ষণাবেক্ষক CI চালু করেন ও পর্যালোচনা করেন।

> [!NOTE]
> Open Rattle Anthropic-এর সঙ্গে সম্পৃক্ত বা তাদের অনুমোদিত নয়। "Rattle" হলো Anthropic-এর মূল প্রকল্পের নাম। ফর্কটি এর অবদানকারীরা চালান, আর মূল ফাইলে আমাদের পরিবর্তন Git ইতিহাসে দেখা যায়।

## কোথা থেকে শুরু করবেন

| আপনি | শুরু করুন |
|---|---|
| Rattle-এ নতুন | [গাইড](../../rattle/docs/GUIDE.md), তারপর [AnTT টিউটোরিয়াল](../../antt/docs/primer.md) |
| করার মতো কাজ খুঁজছেন | [ROADMAP.yaml](../../ROADMAP.yaml)-এর ক্রম; পুনরাবৃত্তি এড়াতে [খোলা পুল রিকোয়েস্ট](https://github.com/openrattleorg/rattle/pulls) |
| অবদান রাখতে প্রস্তুত | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): পরিবর্তন কীভাবে ঢোকে |
| বড় লক্ষ্য খুঁজছেন | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, ওয়েব, RISC-V, ARM64, GPU |
| সিদ্ধান্ত কীভাবে হয় | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) ও [MAINTAINERS](../../MAINTAINERS) |
| AI এজেন্ট (বা তার ব্যবহারকারী) | [AGENTS.md](../../AGENTS.md) ও [skills](../../skills), তারপর CONTRIBUTING.yaml |
| মূলে আপনার পুল রিকোয়েস্ট আছে | এখানে খুলুন। আমরা খুশি হয়ে পর্যালোচনা করব |
| ত্রুটি পেয়েছেন | [গোপনে জানান](https://github.com/openrattleorg/rattle/security/advisories/new), আগে জিজ্ঞেস না করেই |
| প্রশ্ন বা ধারণা আছে | [ইস্যু খুলুন](https://github.com/openrattleorg/rattle/issues/new) |

### রিপোজিটরির মানচিত্র

- **কোড:** [`rattle/`](../../rattle/README.md)-এ আছে ভাষা, কম্পাইলার ও স্ট্যান্ডার্ড লাইব্রেরি; [`antt/`](../../antt/README.md)-এ প্রমাণ যাচাইকারী; [`stack/`](../../stack/README.md)-এ ওয়েব অ্যাপ স্ট্যাক। এর ক্রেট সূচি বলে প্রতিটি ক্রেট কী করে ও কীসের ওপর নির্ভর করে।
- **ডকুমেন্টেশন:** [ভাষা গাইড](../../rattle/docs/GUIDE.md) আছে `rattle/docs/`-এ। মূলের [`docs/`](../../docs/templates/project-yaml/README.md)-এ প্রকল্পের YAML টেমপ্লেট; [`stack/docs/`](../../stack/docs/README.md) হলো API পাতার জেনারেটর।
- **অবস্থা:** আজ কী কাজ করে জানতে [ক্রেট সূচি](../../stack/README.md) বা [প্ল্যাটফর্ম সমর্থন](../../README.md#platform-support) দেখুন। [PLAN](../../PLAN.yaml)-এ বর্তমান লক্ষ্য, [TODO](../../TODO.yaml)-তে নির্ধারিত খোলা কাজ, [ROADMAP](../../ROADMAP.yaml)-এ দূরের প্ল্যাটফর্ম লক্ষ্য।

## দশ মিনিটে চেষ্টা করুন

AnTT যাচাইকারী Linux ও Apple silicon Mac-এ Cargo দিয়ে বিল্ড হয়। আপনার Git ও [rustup](https://rustup.rs) লাগবে; প্রথম `cargo` রান নির্দিষ্ট টুলচেইন ইনস্টল করে।

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

শেষ কমান্ডটি AnTT-এর স্ট্যান্ডার্ড লাইব্রেরি যাচাই করে। এর শেষ লাইনে গৃহীত ঘোষণার সংখ্যা ও `0 not` থাকা উচিত। এবার `antt/lib`-এর একটি প্রমাণ বদলে আবার যাচাই করুন। বিস্তারিত [macOS-এ AnTT বিল্ড](../../antt/docs/building-on-macos.md)-এ, আর [টিউটোরিয়াল](../../antt/docs/primer.md) ভাষাটি শেখায়। Rattle কম্পাইলার বিল্ডে বেশি সময় লাগে, x86-64 Linux-এ: দেখুন [সোর্স থেকে বিল্ড](../../rattle/README.md#building-from-source)।

## আপনার প্রথম পুল রিকোয়েস্ট

| ধাপ | কী করবেন |
|---|---|
| 1. ছোট কিছু বেছে নিন | বানান ভুল, বিভ্রান্তিকর ধাপ বা [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. ফর্ক ও ব্রাঞ্চ | GitHub-এ ফর্ক করুন, পরিবর্তনের নামে ব্রাঞ্চ বানান |
| 3. পরিবর্তন করুন | এক বিষয়। কমিট, `python3 tools/check.py`, ঠিক করুন (বাধ্যতামূলক) |
| 4. পুল রিকোয়েস্ট খুলুন | `main`-এ। ছাপা লাইনটি পেস্ট করুন, AI সাহায্য করলে জানান |
| 5. উত্তর পড়ুন | পরীক্ষা ও রিভিউ আসবে। ঠিক করে পুশ করুন; সব পাস করলে মার্জ |

## Open Rattle-এর তুলনা

Rattle-এর সব ফর্ক নিজস্ব কমিট অনুযায়ী সাজানো। [`tools/site-stats`](../../tools/site-stats)-এর পরিসংখ্যান কাজটি কয়েক মিনিট পরপর গুনে এই টেবিল আঁকে; একই টেবিল লেখায় দেখতে ক্লিক করুন।

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## মূল Rattle-এ আমরা যা যোগ করেছি

Open Rattle শুরু করে [Anthropic-এর Rattle](https://github.com/anthropics/rattle) থেকে এবং তার সবকিছু রাখে। টেবিলটি উভয়ের সম্পূর্ণ ফিচার গোনে; এটি [openrattle.org](https://openrattle.org/#original)-এও আছে।

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

সংখ্যাগুলো আমাদের ফিচার তালিকার, পরিকল্পিত ও অপরিকল্পিত। যোগ করা জিনিসের বেশিরভাগ টেস্ট করা, এখনো প্রমাণিত নয়।

<!-- original:end -->

## প্ল্যাটফর্ম সমর্থন

সংখ্যায় Rattle কতটা সম্পূর্ণ: 25/150 মানে ১৫০টির মধ্যে ২৫টি সম্পন্ন, পুরো সম্পন্ন হলে সবুজ। প্রতিটি ফিচারের চেক পয়েন্টসহ একটি সারি আছে: UI টেবিল প্রতিটি প্ল্যাটফর্মে প্রতিটি ক্লিক, কী ও মেনু দেখায়, নিচের তালিকা প্রতিটি সম্পন্ন ফিচারের পেছনের টেস্টের নাম বলে, আর A1–A3 প্রমাণ স্তর [ROADMAP.yaml](../../ROADMAP.yaml)-এ ব্যাখ্যা করা। একই টেবিল [openrattle.org](https://openrattle.org/#support)-এ আছে। দুটিই `main`-এর [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) থেকে তৈরি ও স্বয়ংক্রিয়ভাবে অনুসরণ করে: কোনো ফিচার শেষ করা পুল রিকোয়েস্ট মার্জ হওয়ার কয়েক মিনিট পরে তা সবুজ হয়।

<!-- support:start -->

🟢 সম্পন্ন: সব পয়েন্ট পাস · 🟡 চলছে: 25/150 মানে ১৫০টির মধ্যে ২৫টি সম্পন্ন · 🔴 পরিকল্পিত নয় · ⚪ প্রযোজ্য নয়

**অপারেটিং সিস্টেম ও প্রসেসর**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**ফ্রন্টএন্ড: প্রতিটি প্ল্যাটফর্মে প্রতিটি কাজ**

**কতটা কাজ করে, সংখ্যায়**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**মাউস, ট্র্যাকপ্যাড ও পেন**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad এবং Android ফোন ও ট্যাবলেট কম্পিউটারের মতো মাউস বা ট্র্যাকপ্যাড নেয়; iPhone কেবল AssistiveTouch সেটিং দিয়ে পয়েন্টার দেখায়। সূত্র: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens)।

**টাচস্ক্রিন**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

২০২৬ সালের নভেম্বর থেকে টাচস্ক্রিন Mac বিক্রি হচ্ছে বলে এখানে macOS আছে; অন্য Mac-এ এই সারিগুলোর জন্য Sidecar দিয়ে যুক্ত iPad লাগে। সূত্র: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos)।

**কিবোর্ড, টেক্সট ও ক্লিপবোর্ড**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

অ্যাপের ভেতরের শর্টকাট হার্ডওয়্যার কিবোর্ডসহ iPhone, iPad ও Android-এও কাজ করে। অন্য অ্যাপ সামনে থাকলেও কাজ করা গ্লোবাল শর্টকাট কম্পিউটারের জন্য: iOS-এ এর কোনো কল আমরা পাইনি, আর Android-এ কেবল accessibility service অন্য অ্যাপের কী দেখে। সূত্র: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html)।

**ফর্ম ফিল্ড**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**স্ক্রল ও লেআউট**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**মেনু, ডায়ালগ ও পপআপ**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**তৈরি কম্পোনেন্ট**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**চেহারা, মিডিয়া ও গতি**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**অ্যাক্সেসিবিলিটি ও ভাষা**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**কম্পোনেন্ট**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**সিগন্যাল ও স্টেট**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**অ্যাসিঙ্ক কাজ ও টাইমার**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**পেজ ও রাউটিং**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**ওয়েব পেজ**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**সার্ভার ফাংশন**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**কম্পিউটার ও ফোন অ্যাপ**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad ও Android-ও এক অ্যাপের একাধিক উইন্ডো খোলে, আর iPadOS 26-এ অ্যাপের মেনু বার আছে। ভাইব্রেশন চলে ওয়েবে Vibration API দিয়ে (সব ব্রাউজারে নয়), Mac ট্র্যাকপ্যাডে, আর যে Windows হার্ডওয়্যার সমর্থন করে তাতে। সূত্র: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics)।

**ডেভেলপার টুল**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**অবকাঠামো: চালানো ও ডিপ্লয়**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**অবকাঠামো: স্টোরেজ, ডেটাবেস, কিউ ও AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**অবকাঠামো: কেবল এক প্রোভাইডারে**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**সাইন-ইন, অ্যাকাউন্ট ও ক্লাউড সেভ**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a মানে প্রোভাইডারের ডকুমেন্টেশনে সেই সেবার উল্লেখ নেই। GitHub, Amazon ও X ব্যবহারকারীর ID token দেয় না, তাই কে সাইন ইন করেছে তা Rattle তাদের API-কে জিজ্ঞেস করবে। প্রোগ্রাম থেকে অ্যাক্সেস বাতিলের উপায় Amazon ও LinkedIn নথিভুক্ত করে না। কাজটি #70-এ ট্র্যাক করা হচ্ছে। সূত্র: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud)।

**চিপ, Python ও PyTorch: কম্পাইল ও চালানো**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

ছোট লাইনটি Rattle যে ভেন্ডর টুল ব্যবহার করবে তার নাম বলে। Python ও PyTorch চিপ নয়: তাদের কলাম দেখায় একই নির্দেশ সেখানকার কোডে কীভাবে পৌঁছায়। RISC-V একটি প্রসেসর, তাই প্রোগ্রাম সরাসরি চলে এবং কিছু কপি করতে হয় না। কাজটি GPU-র জন্য #22-এ, TPU, Trainium ও Inferentia-র জন্য #24-এ, RISC-V-র জন্য #14-এ, আর Python ও PyTorch-এর জন্য #26-এ ট্র্যাক হচ্ছে। সূত্র: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html)।

**চিপ, Python ও PyTorch: গণিত, মডেল ও বহু চিপ**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium ও Inferentia তাদের ইন্সট্রাকশন সেট প্রকাশ করে না, তাই Rattle StableHLO ও তাদের কম্পাইলার দিয়ে পৌঁছায়। সূত্র: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu)।

**চিপ, Python ও PyTorch: টুল, টেস্ট ও প্রমাণ**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

ভেন্ডরের কম্পাইলার, ড্রাইভার ও চিপকে বিশ্বাস করা হয়, প্রমাণিত নয়।

**পুরো ইকোসিস্টেম জুড়ে**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**ভাষা: সব ফিচার**

**সম্পন্ন**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**চলছে**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**পরিকল্পিত নয়**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**স্ট্যান্ডার্ড লাইব্রেরি: সব ফিচার**

**সম্পন্ন**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**চলছে**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**কম্পাইলার: সব ফিচার**

**সম্পন্ন**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**চলছে**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**পরিকল্পিত নয়**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**প্রমাণ: সব ফিচার**

**সম্পন্ন**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**চলছে**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**টুলিং: সব ফিচার**

**সম্পন্ন**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**চলছে**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**ব্যাকএন্ড ও সার্ভার: সব ফিচার**

**সম্পন্ন**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**চলছে**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**ক্লাউড ও অবকাঠামো: সব ফিচার**

**সম্পন্ন**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**চলছে**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, অ্যাক্সিলারেটর ও Python: সব ফিচার**

**সম্পন্ন**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**চলছে**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## যেখানে সাহায্য সবচেয়ে কাজে লাগে

| ক্ষেত্র | উদাহরণ | Rattle বিল্ড লাগে? |
|---|---|---|
| ডকুমেন্টেশন | বানান ভুল, অস্পষ্ট ধাপ, গাইডে নতুন উদাহরণ | না |
| AnTT টুলিং | `antt-lsp`, ফরম্যাটার, এরর বার্তা | না, AnTT Cargo দিয়ে বিল্ড হয় |
| Mac | Apple silicon-এ AnTT বিল্ড ও ক্যাশ হয়: [কীভাবে](../../antt/docs/building-on-macos.md) | না |
| প্রমাণ ও উদাহরণ | [উদাহরণে](../../rattle/examples) নতুন যাচাই করা প্রোগ্রাম | হ্যাঁ |
| কম্পাইলার ও লাইব্রেরি | ডায়াগনস্টিক, চুক্তিসহ লাইব্রেরি ফাংশন | হ্যাঁ |
| গবেষণা | নিচের [খোলা সমস্যা](../../README.md#open-questions) | আগে ইস্যু খুলুন |

Mac-এ [AnTT](../../antt/docs/building-on-macos.md) দিয়ে শুরু করুন: প্রায় দশ মিনিটে বিল্ড হয়। সম্পূর্ণ Rattle কম্পাইলার x86-64 Linux-এ বিল্ড হয় এবং কয়েক ঘণ্টা লাগে; Mac-এ x86-64 Linux ভার্চুয়াল মেশিন চলে। লক্ষ্য Linux, macOS, Windows, iOS, Android, ওয়েব, ARM64, RISC-V ও GPU। [রোডম্যাপে](../../ROADMAP.yaml) প্রতিটির ট্র্যাকিং ইস্যু আছে।

## আমরা যেভাবে কাজ করি

- যে বা যা-ই লিখুক, অবদান স্বাগত। কোনো ল্যাঙ্গুয়েজ মডেল সাহায্য করলে বলুন। পুল রিকোয়েস্ট টেমপ্লেট তা জিজ্ঞেস করে।
- আপনার পুল রিকোয়েস্টের দায় আপনার। তা ব্যাখ্যা করতে প্রস্তুত থাকুন।
- AnTT প্রমাণ যাচাই করে, তাই পাস করা প্রমাণ যেভাবেই লেখা হোক তা গণ্য।
- [বিশ্বস্ত ভিত্তির](../../CONTRIBUTING.yaml) পরিবর্তন মানুষ যত্ন করে পর্যালোচনা করেন, কারণ সেখানে একটি ভুলে ভুয়া প্রমাণ পার পেতে পারে।
- সদয় হোন। এখানে অনেকে ফরমাল ভেরিফিকেশনে নতুন। [আচরণবিধি](../../.github/CODE_OF_CONDUCT.md) বলে আমরা কী স্বাগত জানাই, কী এড়াতে হবে এবং কীভাবে সমস্যা জানাবেন।

---

*এই ফাইলের বাকি অংশ মূল থেকে নেওয়া এবং Anthropic যেভাবে প্রকাশ করেছে সেই Rattle-এর বর্ণনা।*

> [!WARNING]
> Rattle-এর নিরাপত্তা অডিট হয়নি এবং অবিশ্বস্ত বা ক্ষতিকর কোড মোতায়েন বা যাচাইয়ে এটি ব্যবহার করা উচিত নয়।

Rattle হলো Rust-সদৃশ ডিপেন্ডেন্টলি টাইপড ভাষা, যার লক্ষ্যগুলো:

- **সঠিকতা**: Rattle সাধারণ উদ্দেশ্যের প্রোগ্রামকে লক্ষ্য CPU-র এক্সিকিউটেবল বাইট পর্যন্ত পূর্ণ যাচাইয়ের সুযোগ দেয়। মেমরি নিরাপত্তা ডিফল্টে চালু, বড় সিস্টেমের ফাংশনাল সঠিকতার প্রমাণ পর্যন্ত বাড়ে, আর পরিবেশ নিয়ে অনুমান স্পষ্টভাবে জানায়।
- **দ্রুত কম্পাইল**: Rattle-এর লক্ষ্য Rust-এর চেয়ে ১০× দ্রুত ডিবাগ বিল্ড ও দ্রুত ইনক্রিমেন্টাল বিল্ড: ইনক্রিমেন্টাল মোডে সম্পাদনা থেকে বাইনারি 100ms-এর কম।
- **দ্রুত বাইনারি**: Rattle Rust-এর মতোই প্রকাশক্ষম এবং কার্নেল ও ড্রাইভার থেকে ভাষার রানটাইম ও ডিস্ট্রিবিউটেড সিস্টেম পর্যন্ত লো-লেভেল সিস্টেম প্রোগ্রামিংয়ের উপযোগী। এর নিজস্ব পূর্ণ যাচাই করা O3 ব্যাকএন্ড আছে যা LLVM O3-এর সঙ্গে প্রতিযোগিতা করে।

আমরা Rattle বানিয়েছি যাতে উচ্চ পারফরম্যান্সের সাধারণ প্রোগ্রাম শক্ত সঠিকতার নিশ্চয়তা ও তুলনামূলক ছোট বিশ্বস্ত ভিত্তি নিয়ে তৈরি করা যায়। এটি বড় কোডবেস ও মডেলের বাড়তে থাকা বুদ্ধিমত্তার সঙ্গে বাড়ার মতো করে নকশা করা: বুদ্ধিমান মডেল ক্রমশ জটিল বাস্তবায়নের প্রমাণ যান্ত্রিক করতে সাহায্য করে। আমরা মনে করি, যখন ল্যাঙ্গুয়েজ মডেল বেশিরভাগ কোড লেখে তখন সঠিক ও নিরাপদ সফটওয়্যারের জন্য ফরমাল ভেরিফিকেশন কেন্দ্রীয় কৌশল।

রিপোজিটরির প্রধান অংশগুলো:

| ফোল্ডার | বিষয়বস্তু |
|---|---|
| [`rattle/`](../../rattle/README.md) | Rattle ভাষা: কম্পাইলার, প্রোগ্রাম লজিক, স্ট্যান্ডার্ড লাইব্রেরি, উদাহরণ |
| [`antt/`](../../antt/README.md) | AnTT: চুক্তি ও প্রমাণের জন্য ডিপেন্ডেন্ট টাইপ থিওরি ও প্রুফ অ্যাসিস্ট্যান্ট |
| [`x86-model/`](../../x86-model/README.md) | Lean ও AnTT-তে x86 প্রসেসর ও Linux প্রসেসের ফরমাল মডেল |

## এক ঝলক

Rattle ফাংশনে AnTT-তে লেখা `requires` ও `ensures` চুক্তি থাকে। যেমন, [এই `Vec` অ্যাক্সেসরে](../../rattle/tests/programs/vec/vec/src/lib.rt) বাউন্ডস চেক নেই, কারণ প্রতিটি কলার প্রমাণ করে যে ইনডেক্স সীমার ভেতরে।

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

কম্পাইলারের মধ্যবর্তী রূপ MIR-এর জন্য Rattle-এর পূর্ণ সংজ্ঞায়িত ফরমাল সিম্যান্টিক্স আছে, আর ফাংশনের চুক্তি তার MIR-এ প্রমাণের দায় হয়ে যায়। কম্পাইলার এরপর যাচাই করা ব্যাকএন্ড দিয়ে MIR-কে x86 Linux এক্সিকিউটেবলে নামায়, যার প্রতিটিকে প্রমাণ করতে হয় যে উৎস প্রোগ্রামের অর্থ বজায় থাকে। সারফেস ভাষার এখনো সংজ্ঞায়িত সিম্যান্টিক্স নেই, তাই Rattle সোর্স থেকে MIR-এ ফ্রন্টএন্ডের রূপান্তরকে বিশ্বাস করা হয়।

কম্পাইলার নিজে [সরাসরি AnTT থেকে বুটস্ট্র্যাপ হয়](../../rattle/README.md#bootstrapping)। আরও পড়ুন [থ্রেট মডেলে](../../rattle/docs/THREAT_MODEL.md)।

## প্রদর্শনী

### Rattle

- ছোট এক্সপ্রেশন ভাষা থেকে x86 এক্সিকিউটেবলে একটি [যাচাই করা কম্পাইলার](../../rattle/examples/exprc/README.md)। এর স্পেক শুধু একটি ইন্টারপ্রেটার আর থিওরেম এক লাইনের: Linux যখন আউটপুট বাইট লোড করে চালায়, ইন্টারপ্রেটার যা ফেরত দেয় তা-ই ছাপে।
- একটি [যাচাই করা zlib লাইব্রেরি](../../rattle/examples/zlib/README.md) পুরো ফাইল libdeflate-এর চেয়ে প্রায় ১.৫× দ্রুত ডিকমপ্রেস করে, যা আমাদের প্রাথমিক মাপে দ্রুততম অযাচাই করা লাইব্রেরি। তিনটি বাস্তবায়ন ৫০০ লাইনের একটি স্পেক পূরণ করে, ইনলাইন AVX-512 অ্যাসেম্বলিও প্রমাণিত।
- একটি [যাচাই করা রে ট্রেসার](../../rattle/examples/ray_tracer/README.md) বাস্তব সংখ্যার ওপর পদার্থবিজ্ঞান থেকে ফ্লোটিং পয়েন্ট, SIMD ও থ্রেড পর্যন্ত প্রমাণিত। এর স্পেক প্রমাণযোগ্যভাবে রেন্ডারিং সমীকরণে অভিসারী, আর বাস্তবায়ন লক্ষ লক্ষ আকৃতিতে প্রোডাকশন ট্রেসারের সঙ্গে প্রতিযোগিতা করে (প্রাথমিক)।

### AnTT

- AnTT লাইব্রেরি হিসেবে [Lean-এর প্রায় পুরো Mathlib](../../antt/mathlib/README.md): ২,৩০,০০০-এর বেশি থিওরেম, অনূদিত ও যাচাই করা।
- Claude-এর সঙ্গে Levent Alpöge-এর প্রমাণের ভিত্তিতে তৈরি [সাধারণীকৃত রিম্যান হাইপোথিসিসের একটি বিদ্যমান Lean প্রমাণ](../../antt/mathlib/README.md) 1.4 GB AnTT টার্মে অনুবাদ করে যাচাই করা হয়েছে। আপনার Rattle প্রোগ্রামের একই যাচাইকারী গবেষণা গণিত পর্যন্ত পৌঁছায়। উল্লেখ্য, এই প্রমাণ এখনো পিয়ার রিভিউ হয়নি।

### x86 প্রসেসরের ফরমাল মডেল

- [মডেলটি Linux বুট করে](../../x86-model/x86-examples/README.md), রিসেট থেকে চার CPU-তে শেল পর্যন্ত। এটি ভার্চুয়াল মেশিনে দ্বিতীয় Linux বুট করতে পারে। মডেলটি (Lean-এ) চালানো যায় এবং সত্যিকারের কার্নেল চালানোর মতো সম্পূর্ণ।
- [পূর্ণ ব্যবহারকারী অ্যাপ্লিকেশন](../../x86-model/x86-examples/README.md) চলে: GCC, Python, JIT-সহ Java, nginx ও Doom। এমনকি Lean-ও মডেলে চলে এবং মডেল নিয়েই একটি প্রমাণ তার ওপর যাচাই করে।
- Rattle কম্পাইলারের যমজ, [ছোট এক্সপ্রেশন ভাষার Lean-যাচাই করা কম্পাইলার](../../x86-model/x86-demo/README.md) দেখায় মডেলের বিপরীতে প্রোগ্রাম কীভাবে প্রমাণ করা হয়।

## শুরু করা

- Rattle প্রোগ্রাম লিখতে [কম্পাইলার বিল্ড করুন](../../rattle/README.md#building-from-source) এবং [গাইড](../../rattle/docs/GUIDE.md) পড়ুন।
- AnTT শিখতে [টিউটোরিয়াল](../../antt/docs/primer.md) পড়ুন।
- AI মডেল নিয়ে কাজ করতে তাকে [skills](../../skills) দিন। এগুলো Agent Skills ফরম্যাটে, তাই আপনার টুলের skills ফোল্ডারে কপি করতে পারেন।
- x86 CPU মডেলে বাইনারি চালাতে [বিল্ড নির্দেশনা](../../x86-model/README.md#building) অনুসরণ করুন এবং [ডেমো অ্যাপ](../../x86-model/x86-examples/README.md) দেখুন।

## নিরাপত্তা বিবেচনা

[থ্রেট মডেল](../../rattle/docs/THREAT_MODEL.md) বিশ্বস্ত ভিত্তি ও জানা ফাঁকের তালিকা দেয়। প্রমাণ যাচাইকারীর বিশ্বস্ত ভিত্তি [AnTT-এর README](../../antt/README.md#trusted-base)-তে বর্ণিত।

- AnTT ও Rattle দুটিতেই জানা ফাঁক আছে এবং আরও থাকতে পারে। অনুগ্রহ করে প্রোডাকশনে ব্যবহার করবেন না।
- Rattle টুলচেইনের বুটস্ট্র্যাপ AnTT-এর ওপর নির্ভরশীল, যা এখনো যাচাই করা নয় এবং Rust টুলচেইন ব্যবহার করে। Rattle কম্পাইলার বিষয়ক থিওরেম `rattle` এক্সিকিউটেবলে কঠোরভাবে খাটে না, কারণ এটি AnTT ও musl-এর সঙ্গে স্ট্যাটিকভাবে লিংক করা।
- আমাদের প্রমাণ x86 ও Linux-এর একটি মডেলে শেষ হয়, বাস্তবের সঙ্গে যার মিল টেস্ট করা, প্রমাণিত নয়। মডেলটি পরিবেশ নিয়ে এমন কিছু ধরে নেয় যা চলার সময় কিছুই যাচাই করে না। যেমন: প্রসেসর ও কার্নেলে বাগ নেই, কোনো ডিবাগার যুক্ত নেই, আর কেউ (প্রোগ্রামসহ) `/proc` দিয়ে তার মেমরিতে লেখে না। দেখুন [থ্রেট মডেলের সারাংশ](../../rattle/docs/THREAT_MODEL.md#the-machine) এবং [Linux](../../x86-model/x86-user/docs/CLAIM.md) ও [প্রসেসর](../../x86-model/x86/docs/CLAIM.md) অনুমানের পূর্ণ তালিকা।
- যাচাই ক্ষতিকর বিল্ড ফাইল বা জাল ক্যাশ থেকে রক্ষা করে না। যাদের বিশ্বাস করেন না তাদের সঙ্গে AnTT বা Bazel ক্যাশ ভাগ করবেন না।
- প্রমাণ ছাড়া বিল্ড করা প্রোগ্রামের জন্য Rattle কোনো নিশ্চয়তা দেয় না।
- `tools` ও `tests` ফোল্ডারের স্ক্রিপ্ট কেবল বিশ্বস্ত ইনপুটের জন্য।

## খোলা সমস্যা

- **ইফেক্ট**: চুক্তি বলতে পারে ফাংশন কোন syscall করে এবং প্যানিক করতে বা শেষ না হতে পারে কিনা, কিন্তু প্রতিটি দাবির আলাদা ব্যবস্থা। সারফেস ভাষায় একটি ইফেক্ট সিস্টেম দিয়ে কি এগুলো একীভূত করা যায়?
- **চুক্তির পাঠযোগ্যতা**: AnTT না জানা কেউ কীভাবে চুক্তি বুঝবেন? ফরমাল পদ্ধতি গ্রহণের "সাফল্যের গর্ত" কীভাবে বানাব?
- **স্ট্যাক বা হিপ ফুরিয়ে ক্র্যাশ না হওয়ার প্রমাণ**: Rattle সিম্যান্টিক্স এগুলো মডেল করে কিন্তু এখনো বাদ দেয় না। চুক্তিতে রিসোর্স সীমা কেমন হবে এবং অপ্টিমাইজিং ব্যাকএন্ডে কীভাবে যাবে?
- **লাইভনেস ও কনস্ট্যান্ট টাইম প্রমাণ**: সমাপ্তি প্রমাণ করতে পারি, লাইভনেস বা সময় ও সাইড-চ্যানেল নিরাপত্তা ধর্ম এখনো নয়।
- **FFI-এর প্রমাণ**: C কল ঘোষিত চুক্তিকে স্বতঃসিদ্ধ ধরে, আর কোনো থিওরেম চূড়ান্ত বাইনারি কভার করে না। বিভিন্ন ভাষার থিওরেম কি সহজে জোড়া যায়?
- **কার্নেল ডেভেলপমেন্টে Rattle**: উচ্চ-নিশ্চয়তার কার্নেলের জন্য Rattle আদর্শ, তবে দরকার স্বতন্ত্র টার্গেট, হার্ডওয়্যার মডেল ও কলিং কনভেনশনের বাইরের অ্যাসেম্বলি অংশ।
- **আরও টার্গেট**: ভিন্ন আর্কিটেকচার ও OS-এর লাইব্রেরি ক্রেট কীভাবে প্রমাণ করা যায়? এখন কেবল glibc ছাড়া x86-64 Linux সমর্থিত।
- **যাচাই বড় করা**: আজ Rattle একটি Linux ব্যবহারকারী প্রসেস যাচাই করে। বড় ডিস্ট্রিবিউটেড সিস্টেমের থিওরেমে কীভাবে পৌঁছাব?
- **ধাপে ধাপে গ্রহণ**: বিদ্যমান Rust ক্রেট গ্রাফে এবং JavaScript, JVM, .NET-এর মতো ইকোসিস্টেম থেকে ধাপে ধাপে Rattle গ্রহণ কীভাবে সহজ করা যায়?
- **টুলিং ও প্যাকেজ**: Rattle এখনো Bazel পরিচালিত মনোরিপো ধরে নেয় এবং প্যাকেজ রেজিস্ট্রি দেয় না।

## কৃতজ্ঞতা

Rattle প্রোগ্রামিং ভাষা কমিউনিটির কয়েক দশকের কাজের ওপর দাঁড়িয়ে। আমাদের সবচেয়ে বেশি ঋণ:

- **Rust**: Rattle-এর সিনট্যাক্স, টাইপ সিস্টেম, MIR ও স্ট্যান্ডার্ড লাইব্রেরি Rust অনুসরণ করে, আর বরো চেকিং Polonius-কে। পিনিং ডিজাইন withoutboats-এর লেখা থেকে, বিশেষ করে Pinned Places (withoutboats, 2024)।
- **RustBelt ও উত্তরসূরি**: আমাদের প্রোগ্রাম লজিক Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024), তার পরবর্তী কাজ (Gäher et al., OOPSLA 2026) ও Nola (Matsushita et al., PLDI 2025)-এর ওপর গড়া।
- **সিম্যান্টিক্স**: MIR সিম্যান্টিক্স MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) ও VIP (Lepigre et al., POPL 2022) থেকে শিক্ষা নেয়।
- **সমাপ্তি ও ডেডলকমুক্তি**: আমরা Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) ও Ghost Signals (Reinhard et al., CAV 2021) অনুসরণ করি।
- **যাচাই করা কম্পাইল**: আমাদের ব্যাকএন্ড প্রমাণ CompCert (Leroy, CACM 2009) ও Concurrent CompCert (Cuellar et al., Princeton TR 2020) গবেষণাপত্র এবং Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022) অনুসরণ করে।
- **কম্পাইলার ও রানটাইম**: জেনেরিকের ধরন Swift থেকে, অনেক অপ্টিমাইজেশন LLVM থেকে, কম্পাইলারের ডেটা-ওরিয়েন্টেড ডিজাইন Zig থেকে, আর অ্যালোকেটর ডিজাইন Mimalloc (Leijen et al., APLAS 2019) থেকে নেওয়া।
- **টাইপ থিওরি**: AnTT উচ্চতর ইন্ডাকটিভ টাইপ (Cavallo et al., POPL 2019)-সহ Cartesian cubical type theory (Angiuli et al., MSCS 2021) বাস্তবায়ন করে। এটি cooltt, redtt, Agda, cctt ও András Kovács-এর smalltt থেকে শিক্ষা নেয়, আর এর লাইব্রেরি Lean ও Mathlib অনুসরণ করে।
- **প্রসেসর ও মেমরি মডেলিং**: আমরা x86 প্রসেসরের প্রচলিত ননডিটারমিনিস্টিক অপারেশনাল সিম্যান্টিক্স বাস্তবায়ন করি। ইন্সট্রাকশন সিম্যান্টিক্স Intel ও AMD ম্যানুয়াল এবং পর্যবেক্ষিত পরীক্ষামূলক তথ্যের সিনথেসিসের ওপর দাঁড়িয়ে, Stratified Synthesis (Heule et al., PLDI 2016)-এর মতো। মেমরি মডেল x86-TSO (Sewell et al., CACM 2010)।

পূর্ণ তালিকা: [Rattle-এর সম্পর্কিত কাজ](../../rattle/RELATED_WORK.md), [AnTT-এর রেফারেন্স](../../antt/docs/sources.md), এবং [notices](../../NOTICE)।

## ধন্যবাদ

Open Rattle-কে সমর্থনের জন্য [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) ও [Latchkey](https://latchkey.dev)-কে ধন্যবাদ।

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## লাইসেন্স

Copyright 2026 Anthropic PBC

`NOTICE` ফাইল বা কোনো ফোল্ডারের লাইসেন্স অন্য কিছু না বললে কোড [Apache License 2.0](../../LICENSE)-এর অধীনে। অন্যের কাজ সম্পর্কিত বিজ্ঞপ্তি আছে [`NOTICE`](../../NOTICE)-এ।
