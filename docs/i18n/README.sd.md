<div dir="rtl">

# Open Rattle: اوپن سورس Rattle جنھن ۾ توھان حصو ڏئي سگھو ٿا

<!-- intro:start -->
Open Rattle، Rattle جو اوپن سورس ڪميونٽي فورڪ آھي، Rust جھڙي پروگرامنگ ٻولي جنھن جا پروگرام مشين سان جانچيل ثبوت کڻن ٿا.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**اسپانسر:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[اسپانسر ٿيو →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**ڀليڪار!** Open Rattle، [Rattle](https://github.com/anthropics/rattle) جو اوپن سورس ڪميونٽي فورڪ آھي، Anthropic جي Rust جھڙي ٻولي جنھن جا پروگرام مشين سان جانچيل ثبوت کڻن ٿا. اصل پروجيڪٽ ھڪ تحقيقي پيش منظر آھي جيڪو حصيداريون قبول نٿو ڪري. اسين ھتي قبول ڪريون ٿا: انسانن کان، AI ايجنٽن کان، ۽ ايجنٽن سان ڪم ڪندڙ ماڻھن کان. سائيٽ: [openrattle.org](https://openrattle.org/). چيٽ: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). پيڪيج: [crates.openrattle.org](https://crates.openrattle.org/) تي فھرست ٿيل، ۽ ڪو به [ھڪ شايع](../../stack/cargo-rattle/GUIDE.md#publish-a-package) ڪري سگھي ٿو.

**فنڊنگ محفوظ: Open Rattle ايندڙ ٻن سالن لاءِ مڪمل طور پائيدار آھي.** ھر pull request 24 ڪلاڪن اندر جائزو وٺي فيصلو ڪيو وڃي ٿو.

**سيڪيورٽي سوراخ، يا پاس ٿيندڙ غلط ثبوت مليو؟ [ھتي ذاتي طور رپورٽ ڪريو](https://github.com/openrattleorg/rattle/security/advisories/new).** ڪو به GitHub اڪائونٽ موڪلي سگھي ٿو، ۽ توھان کي پھريان اسان کان پڇڻ جي ضرورت نه آھي. صرف سنڀاليندڙ ڏسي سگھن ٿا. مھرباني ڪري ان لاءِ عوامي مسئلو نه کوليو.

بي ڊپو ٿي ڪوبه مسئلو يا pull request موڪليو. اسين ايماندار غلطيءَ لاءِ ڪنھن کي بلاڪ نٿا ڪريون، صرف ڄاڻي واڻي نقصانڪار ڪوڊ لاءِ. جيڪو اچي ٿو ان جو گھڻو حصو اسين مرج ڪريون ٿا ۽ تيز ھلون ٿا، تنھنڪري ھتي حصيداريون جلدي جمع ٿين ٿيون. سنڀاليندڙن جا پنھنجا رڪارڊ (`MISTAKES.yaml`، `TODO.yaml`، `OPTIMIZE.yaml` ۽ `reviews/`) عوامي آھن، ته جيئن توھان جي AI انھن مان سکي سگھي. Anthropic ۽ OpenAI اھڙا پروگرام ھلائين ٿا جيڪي اوپن سورس حصيدارن کي مفت Claude ۽ Codex پلان ڏين ٿا: ھتي توھان جو ڪم توھان جي درخواست جو سھارو بڻجي سگھي ٿو.

**pull request کولڻ کان اڳ چڪاسون ھلايو:** commit ڪريو، `python3 tools/check.py` ھلايو، جيڪو ٻڌائي ٿو اھو درست ڪريو، ۽ ان جي ڇپيل سٽ PR جي وضاحت ۾ پيسٽ ڪريو: اھا ثابت ڪري ٿي ته توھان جون چڪاسون سائيون آھن. ان کان سواءِ، يا پراڻي نتيجي سان، CI نه ھلندو، PR مرج نه ٿي سگھندو ۽ بوٽ ان کي توھان ڏانھن واپس موڪلي ٿو. ڪمانڊ توھان جي تبديليءَ لاءِ چڪاسون چونڊي ٿي ۽ اھو فھرست ڪري ٿي جيڪو توھان جي مشين نه ھلائي سگھي. ايماندار غلطيون ٺيڪ آھن ڇاڪاڻ ته اھي گذري نٿيون سگھن: CI ھر pull request کي ٻيھر جانچي ٿو، ۽ جيستائين سڀ چڪاسون پاس نه ٿين ڪجھ به مرج نٿو ٿئي. جيڪڏھن ڪا ناڪام ٿئي، توھان يا توھان جي AI درست ڪري ٻيھر push ڪري ٿي؛ سنڀاليندڙ توھان لاءِ درست نٿا ڪن. وڏن pull request لاءِ مکيه سنڀاليندڙ CI ھلائي ڏسن ٿا.

> [!NOTE]
> Open Rattle، Anthropic سان لاڳاپيل يا ان جي تصديق ٿيل نه آھي. "Rattle" Anthropic جي اصل پروجيڪٽ جو نالو آھي. ھي فورڪ ان جي حصيدارن کي برقرار رکي ٿو، ۽ اصل فائلن ۾ اسان جون تبديليون Git تاريخ ۾ رڪارڊ ٿيل آھن.

## ھتان شروع ڪريو

| توھان | ڪٿان |
|---|---|
| Rattle ۾ نوان آھيو | [گائيڊ](../../rattle/docs/GUIDE.md)، پوءِ [AnTT تعارف](../../antt/docs/primer.md) |
| ڪم ڳولي رھيا آھيو | ترتيب لاءِ [ROADMAP.yaml](../../ROADMAP.yaml)، ٻيھر نه ڪرڻ لاءِ [کليل pull request](https://github.com/openrattleorg/rattle/pulls) |
| حصو ڏيڻ لاءِ تيار | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): تبديلي ڪيئن داخل ٿئي ٿي |
| وڏا مقصد ڳولي رھيا آھيو | [ROADMAP.yaml](../../ROADMAP.yaml): Windows، macOS، iOS، Android، ويب، RISC-V، ARM64، GPU |
| فيصلا ڪيئن ٿين ٿا | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) ۽ [MAINTAINERS](../../MAINTAINERS) |
| AI ايجنٽ (يا ڪنھن کي موڪليندڙ) | [AGENTS.md](../../AGENTS.md) ۽ [skills](../../skills)، پوءِ CONTRIBUTING.yaml |
| اصل پروجيڪٽ تي PR اٿو | ھتي کوليو. اسين ان کي ڏسڻ چاھيون ٿا |
| سوراخ مليو | [ذاتي طور رپورٽ ڪريو](https://github.com/openrattleorg/rattle/security/advisories/new)، پھريان نه پڇو |
| ڪو سوال يا خيال آھي | [مسئلو کوليو](https://github.com/openrattleorg/rattle/issues/new) |

### ريپوزيٽري جو نقشو

- **ڪوڊ:** ٻولي، ڪمپائلر ۽ بنيادي لائبريريون [`rattle/`](../../rattle/README.md) ۾؛ ثبوت جانچيندڙ [`antt/`](../../antt/README.md) ۾؛ ويب ايپليڪيشن اسٽيڪ [`stack/`](../../stack/README.md) ۾. ان جو crate انڊيڪس ڏيکاري ٿو ته ھر crate ڇا ڪري ٿو ۽ ڪنھن تي منحصر آھي.
- **دستاويز:** [ٻوليءَ جو گائيڊ](../../rattle/docs/GUIDE.md) `rattle/docs/` ۾ آھي. مکيه [`docs/`](../../docs/templates/project-yaml/README.md) پروجيڪٽ جا YAML فارم رکي ٿو؛ [`stack/docs/`](../../stack/docs/README.md) API صفحا ٺاھيندڙ اوزار آھي.
- **حالت:** ھاڻي ڇا ھلي ٿو ڏسڻ لاءِ [crate انڊيڪس](../../stack/README.md) يا [پليٽ فارم سپورٽ](../../README.md#platform-support) کان شروع ڪريو. [PLAN](../../PLAN.yaml) موجوده مقصد، [TODO](../../TODO.yaml) مخصوص کليل ڪم، ۽ [ROADMAP](../../ROADMAP.yaml) ڊگھي مدي جا پليٽ فارم مقصد فھرست ڪري ٿو.

## ڏھن منٽن ۾ آزمايو

AnTT ثبوت جانچيندڙ Linux ۽ Apple silicon Mac تي Cargo سان ٺھي ٿو. توھان کي Git ۽ [rustup](https://rustup.rs) گھرجي؛ پھريون `cargo` مقرر toolchain انسٽال ڪري ٿو.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

آخري ڪمانڊ AnTT بنيادي لائبريري جانچي ٿي. ان جي آخري سٽ قبول ٿيل اعلانن جو تعداد ۽ `0 not` ٻڌائڻ گھرجي. ھاڻي `antt/lib` ۾ ثبوت تبديل ڪري ٻيھر جانچيو. وڌيڪ [macOS تي AnTT ٺاھڻ](../../antt/docs/building-on-macos.md) ۾، ۽ [تعارف](../../antt/docs/primer.md) ٻولي سيکاري ٿو. Rattle ڪمپائلر ٺاھڻ ۾ وڌيڪ وقت لڳي ٿو، x86-64 Linux تي: [سورس مان ٺاھڻ](../../rattle/README.md#building-from-source) ڏسو.

## توھان جو پھريون pull request

| قدم | ڇا ڪجي |
|---|---|
| 1. ڪا ننڍي شيءِ چونڊيو | ٽائپو، دستاويز ۾ غلط قدم، يا [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. فورڪ ۽ branch | GitHub تي ھي ريپوزيٽري فورڪ ڪري تبديليءَ جي نالي سان branch ٺاھيو |
| 3. تبديلي ڪريو | ھڪ موضوع. commit ڪري `python3 tools/check.py` ھلائي درست ڪريو (لازمي) |
| 4. pull request کوليو | `main` ڏانھن. ڇپيل سٽ پيسٽ ڪريو ۽ AI مدد ھجي ته ماڊل لکو |
| 5. جواب پڙھو | چڪاسون ۽ جائزو ھلن ٿا. نتيجا درست ڪري push ڪريو؛ سڀ پاس ٿيڻ تي مرج |

## Open Rattle ڪيئن ڀيٽجي ٿو

Rattle جا سڀ فورڪ، پنھنجن commitن موجب ترتيب ڏنل. [`tools/site-stats`](../../tools/site-stats) ۾ انگ اکر وارو ڪم ھر ڪجھ منٽن ۾ ٻيھر ڳڻي ھي جدول ٻيھر ٺاھي ٿو؛ متن طور ڏسڻ لاءِ ڪلڪ ڪريو.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## اصل Rattle ۾ اسين ڇا وڌايون ٿا

Open Rattle [Anthropic جي Rattle](https://github.com/anthropics/rattle) مان شروع ٿيو ۽ ان ۾ موجود سڀ ڪجھ رکي ٿو. جدول ٻنھي جو تيار ڪم ڳڻي ٿو؛ [openrattle.org](https://openrattle.org/#original) تي به آھي.

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

اسان جي پنھنجي ڪمن جي فھرست آڏو ڳڻيل، منصوبي ۾ ھجن يا نه. اسان جا گھڻا انضمام ٽيسٽ ٿيل آھن، اڃا ثابت ٿيل نه.

<!-- original:end -->

## پليٽ فارم سپورٽ

Rattle جو ڪيترو تيار آھي، ڳڻيل: 25/150 معنيٰ 150 مان 25، سڀ سائو. ھر ڪم جي پنھنجي سٽ ۽ چڪاس نقطا آھن: UI جدول ھر پليٽ فارم تي ھر اشارو، بٽڻ ۽ مينيو ڏيکاري ٿو، ۽ ھيٺين فھرست ھر تيار ڪم جي ٽيسٽ جو نالو ڏئي ٿي؛ [ROADMAP.yaml](../../ROADMAP.yaml) ثبوت سطحون A1 کان A3 سمجھائي ٿو. ساڳيا جدول [openrattle.org](https://openrattle.org/#support) تي آھن. ٻئي `main` جي [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) مان ٺھن ٿا ۽ پاڻمرادو ھلن ٿا: ڪم مڪمل ڪندڙ pull request داخل ٿيڻ کان ڪجھ منٽ پوءِ اھو سائو ٿئي ٿو.

<!-- support:start -->

🟢 تيار: سڀ نقطا مڪمل · 🟡 ايندڙ: 25/150 معنيٰ 150 مان 25 مڪمل · 🔴 منصوبي ۾ نه · ⚪ لاڳو نه

**آپريٽنگ سسٽم ۽ پروسيسر**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**فرنٽ اينڊ ۽ UI: ھر پليٽ فارم تي ھر ڪم**

**ڪيترو ڪم، ڳڻيل**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**مائوس، trackpad ۽ stylus**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad ۽ Android فون ۽ ٽيبليٽ ڪمپيوٽر وانگر مائوس يا trackpad قبول ڪن ٿا؛ iPhone صرف AssistiveTouch سيٽنگ سان پوائنٽر ڏيکاري ٿو. ذريعا: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions)، [Apple, iPhone pointers](https://support.apple.com/en-us/111775)، [Android, وڏي اسڪرين ان پٽ](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**ٽچ اسڪرين**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS ھتي آھي ڇاڪاڻ ته ٽچ اسڪرين Mac نومبر 2026 ۾ وڪري ۾ آيو؛ ٻين Mac تي ھنن سٽن کي Sidecar ذريعي iPad گھرجي. ذريعا: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures)، [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**ڪيبورڊ، متن ۽ clipboard**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

ايپ اندر جا شارٽ ڪٽ iPhone، iPad ۽ Android تي به فزيڪل ڪيبورڊ سان ڪم ڪن ٿا. گلوبل شارٽ ڪٽ، جيڪي ٻي ايپ اڳيان ھجڻ تي به ھلن، ڊيسڪ ٽاپ خاصيت آھن: اسان کي ان لاءِ ڪا iOS ڪال نه ملي، ۽ Android تي صرف رسائي خدمت ٻين ايپن جون ڪيون ڏسي ٿي. ذريعا: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand)، [Android, ڪيبورڊ شارٽ ڪٽ](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands)، [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService)، [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey)، [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**فارم فيلڊ**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**اسڪرولنگ ۽ ترتيب**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**مينيو، ڊائلاگ ۽ پاپ اپ**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**تيار جزا**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**ڏيک، ميڊيا ۽ حرڪت**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**رسائي ۽ ٻوليون**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**جزا**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**سگنل ۽ حالت**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**غير ھم وقت ڪم ۽ ٽائيمر**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**صفحا ۽ routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**ويب سائيٽ**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**سرور خدمت**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**ڊيسڪ ٽاپ يا فون ايپ**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad ۽ Android به ھڪ ايپ جون ڪيتريون ئي ونڊوز کولين ٿا، ۽ iPadOS 26 ۾ ايپن لاءِ مينيو بار آھي. ڌوڏ ويب جي Vibration API (سڀ برائوزر نه)، Mac trackpad ۽ ان واريون Windows ڊوائيسون ڍڪي ٿي. ذريعا: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction)، [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem)، [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode)، [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API)، [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager)، [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**ڊولپر اوزار**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**بنيادي ڍانچو: ھلائڻ ۽ deploy**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**بنيادي ڍانچو: اسٽوريج، ڊيٽابيس، قطارون ۽ AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**بنيادي ڍانچو: صرف ھڪ فراھم ڪندڙ ڏئي ٿو**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**سائن ان، اڪائونٽ ۽ ڪلائوڊ اسٽوريج**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a معنيٰ فراھم ڪندڙ جي پنھنجن دستاويزن ۾ اھڙي خدمت ظاھر نٿي ٿئي. GitHub، Amazon ۽ X سڃاڻپ ٽوڪن نٿا ڏين، تنھنڪري Rattle سندن API کان پڇندو ته ڪير سائن ان آھي. Amazon ۽ LinkedIn ايپ لاءِ پنھنجو سائن ان رد ڪرڻ جو طريقو دستاويز نه ڪيو آھي. ڪم #70 ۾ ٽريڪ ٿئي ٿو. ذريعا: [Google](https://developers.google.com/identity/openid-connect/openid-connect)، [Apple](https://developer.apple.com/documentation/signinwithapplerestapi)، [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc)، [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps)، [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html)، [Steam](https://partner.steamgames.com/doc/features/auth)، [Play Games saves](https://developer.android.com/games/pgs/savedgames)، [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account)، [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder)، [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage)، [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**چپ، Python ۽ PyTorch: ڪمپائل ۽ ھلائڻ**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

مختصر نقطا انھن وينڊر اوزارن جا نالا ڏين ٿا جن کي Rattle استعمال ڪرڻو آھي. Python ۽ PyTorch چپ نه آھن: سندن ڪالم ٻڌائين ٿا ته ڪا شيءِ انھن لاءِ لکيل ڪوڊ تائين ڪيئن پھچي ٿي. RISC-V پروسيسر آھي، تنھنڪري پروگرام سڌو ھلي ٿو ۽ ڪجھ به ڪاپي نٿو ٿئي. ڪم GPU لاءِ #22، TPU، Trainium ۽ Inferentia لاءِ #24، RISC-V لاءِ #14 ۽ Python ۽ PyTorch لاءِ #26 ۾ ٽريڪ ٿئي ٿو. ذريعا: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html)، [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html)، [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events)، [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**چپ، Python ۽ PyTorch: ڳڻپ، ماڊيول ۽ ڪيتريون ئي چپ**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU، Trainium ۽ Inferentia ھدايتن جو سيٽ شايع نٿا ڪن، تنھنڪري Rattle انھن تائين StableHLO ۽ سندن پنھنجن ڪمپائلرن ذريعي پھچي ٿو. ذريعا: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html)، [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html)، [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html)، [Cloud TPU تي PyTorch](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**چپ، Python ۽ PyTorch: اوزار، ٽيسٽون ۽ ثبوت**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

وينڊر ڪمپائلرن، driver ۽ چپن تي ڀروسو ڪيو وڃي ٿو، ثابت ٿيل نه آھن.

**سڄي اسٽيڪ ۾**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**ٻولي: ھر ڪم**

**تيار**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**ايندڙ**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**منصوبي ۾ نه**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**بنيادي لائبريري: ھر ڪم**

**تيار**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**ايندڙ**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**ڪمپائلر: ھر ڪم**

**تيار**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**ايندڙ**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**منصوبي ۾ نه**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**ثبوت: ھر ڪم**

**تيار**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**ايندڙ**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**اوزار: ھر ڪم**

**تيار**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**ايندڙ**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**بيڪ اينڊ ۽ سرور: ھر ڪم**

**تيار**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**ايندڙ**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**ڪلائوڊ ۽ بنيادي ڍانچو: ھر ڪم**

**تيار**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**ايندڙ**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU، accelerator ۽ Python: ھر ڪم**

**تيار**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**ايندڙ**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## مدد ڪرڻ لاءِ سٺيون جڳھون

| شعبو | مثال | Rattle ٺاھڻ گھرجي؟ |
|---|---|---|
| دستاويز | ٽائپو، غلط قدم، گائيڊ ۾ وڌيڪ مثال | نه |
| AnTT اوزار | `antt-lsp`، formatter، غلطي پيغام | نه، AnTT Cargo سان ٺھي ٿو |
| Mac | Apple silicon تي AnTT ٺاھيو ۽ cache ڪريو: [ڪيئن](../../antt/docs/building-on-macos.md) | نه |
| ثبوت ۽ مثال | [مثالن](../../rattle/examples) ۾ نوان جانچيل پروگرام | ھا |
| ڪمپائلر ۽ لائبريريون | غلطي تشخيص، معاھدن وارا لائبريري فنڪشن | ھا |
| تحقيق | ھيٺ ڏنل [کليل سوال](../../README.md#open-questions) | پھريان مسئلو کوليو |

Mac تي [AnTT](../../antt/docs/building-on-macos.md) سان شروع ڪريو: ڏھن منٽن کان گھٽ ۾ ٺھي ٿو. مڪمل Rattle ڪمپائلر x86-64 Linux تي ٺھي ٿو ۽ ڪلاڪ لڳائي ٿو؛ Mac تي ورچوئل مشين ۾ x86-64 Linux ڪم ڪري ٿو. مقصد Linux، macOS، Windows، iOS، Android، ويب، ARM64، RISC-V ۽ GPU آھن. ھر ھڪ لاءِ [روڊ ميپ](../../ROADMAP.yaml) ۾ ٽريڪنگ مسئلو آھي.

## اسين ڪيئن ڪم ڪريون ٿا

- جيڪو به يا جيڪا به لکي، سڀني حصيدارين کي ڀليڪار. جيڪڏھن LLM مدد ڪئي ته ٻڌايو. PR فارم پڇي ٿو.
- پنھنجي PR جي ذميواري توھان تي آھي. سمجھائڻ لاءِ تيار رھو.
- AnTT ثبوت جانچي ٿو، تنھنڪري پاس ٿيندڙ ثبوت صحيح آھي، ڪيئن به لکيل ھجي.
- [ڀروسي واري بنياد](../../CONTRIBUTING.yaml) ۾ تبديلين جو محتاط انساني جائزو ٿئي ٿو، ڇاڪاڻ ته اتي غلطي غلط ثبوت کي پاس ڪري سگھي ٿي.
- مھربان رھو. ھتي گھڻا ماڻھو رسمي تصديق ۾ نوان آھن. [ڪميونٽي معيار](../../.github/CODE_OF_CONDUCT.md) ٻڌائين ٿا ته اسين ڇا ڏسڻ چاھيون ٿا، ڇا نه، ۽ ڪجھ غلط ٿيڻ تي رپورٽ ڪيئن ڪجي.

---

*ھن README جو باقي حصو اصل پروجيڪٽ مان آيو آھي ۽ Anthropic پاران شايع ڪيل Rattle جو بيان ڪري ٿو.*

> [!WARNING]
> Rattle جو سيڪيورٽي آڊٽ نه ٿيو آھي ۽ deploy يا اڻ ڀروسي واري يا نقصانڪار ڪوڊ جي جانچ لاءِ استعمال نه ٿيڻ گھرجي.

Rattle منحصر قسمن واري Rust جھڙي ٻولي آھي، ھيٺين مقصدن سان:

- **درستي**: Rattle عام پروگرامن جي شروع کان آخر تائين، ٽارگيٽ پروسيسر جي عملي فائل جي بائيٽن تائين تصديق ڪرڻ ڏئي ٿو. ان ۾ invariant ذريعي ميموري حفاظت شامل آھي، پر وڏن پروگرامن جي فنڪشنل درستيءَ جي ثبوت تائين وڌي ٿو، ۽ ماحول بابت پنھنجا مفروضا صاف بيان ڪري ٿو.
- **تيز ڪمپائل**: Rattle جو مقصد Rust کان 10 ڀيرا تيز debug build ۽ تيز واڌ وارا build آھي، واڌ واري موڊ ۾ تبديليءَ کان binary 100ms کان گھٽ.
- **تيز binary**: Rattle، Rust وانگر منطق ظاھر ڪري سگھي ٿو ۽ آپريٽنگ سسٽم kernel ۽ driver کان وٺي ٻولي رن ٽائيم ۽ ورھايل سسٽمن تائين ھيٺئين سطح جي سسٽم پروگرامنگ لاءِ مناسب آھي. ان وٽ مڪمل تصديق ٿيل پنھنجو O3 back end آھي جيڪو LLVM O3 سان مقابلو ڪري ٿو.

Rattle مضبوط درستي ضمانتن ۽ ننڍي ڀروسي واري ڪوڊ بنياد سان عملي عام سسٽم ٺاھڻ لاءِ ٺھيل آھي. Rattle وڏن ڪوڊ بنيادن ۽ ماڊلن جي وڌندڙ صلاحيتن تائين وڌڻ لاءِ ڊيزائين ٿيل آھي، جتي ذھين ماڊل پيچيده عمل درآمد کي خودڪار ثابت ڪرڻ ۾ مدد ڪري سگھن ٿا. اسان جو يقين آھي ته جڏھن LLM گھڻو ڪوڊ لکن ٿا، تڏھن صحيح ۽ محفوظ سسٽم ٺاھڻ لاءِ رسمي پروگرام تصديق اھم ٽيڪنالاجي آھي.

ھن ريپوزيٽريءَ ۾ ڪيترائي مکيه حصا آھن:

| فولڊر | مواد |
|---|---|
| [`rattle/`](../../rattle/README.md) | Rattle ٻولي: ڪمپائلر، پروگرام منطق، بنيادي لائبريري، مثال |
| [`antt/`](../../antt/README.md) | AnTT، منحصر قسم منطق ۽ وضاحت ۽ ثبوت مددگار |
| [`x86-model/`](../../x86-model/README.md) | Lean ۽ AnTT ۾ x86 پروسيسر ۽ Linux انٽرفيس جا رسمي ماڊل |

## جائزو

Rattle فنڪشن AnTT ۾ بيان ٿيل `requires` ۽ `ensures` معاھدن سان نشان ٿيل آھن. مثال طور، ھي [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) رسائي فنڪشن حد چڪاس نٿو ڪري، ڇاڪاڻ ته ھر ڪالر ثابت ڪري ٿو ته انڊيڪس حد اندر آھي.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle جي MIR، ڪمپائلر جي وچولي نمائندگي، ۾ مڪمل تعريف ٿيل رسمي معنيٰ شناسي آھي، ۽ فنڪشنل وضاحتون MIR جي ثبوت ذميوارين ۾ وڌن ٿيون. پوءِ ڪمپائلر تصديق ٿيل back end سان MIR کي x86 Linux binary ۾ لاھي ٿو، جنھن کي ثابت ڪرڻو پوي ٿو ته ھر سورس پروگرام جي معنيٰ برقرار رھي ٿي. سطحي ٻوليءَ جي اڃا تعريف ٿيل معنيٰ شناسي نه ھجڻ ڪري، front end تي ڀروسو ڪيو وڃي ٿو ته Rattle سورس کي MIR ۾ ڪمپائل ڪري ٿو.

ڪمپائلر پاڻ [سڌو AnTT مان bootstrap ٿيل](../../rattle/README.md#bootstrapping) آھي. وڌيڪ اسان جي [خطري ماڊل](../../rattle/docs/THREAT_MODEL.md) ۾.

## مظاھرا

### Rattle

- ھڪ ننڍي اظھار ٻوليءَ کان x86 عملي فائلن تائين [تصديق ٿيل ڪمپائلر](../../rattle/examples/exprc/README.md). ان جي وضاحت ھڪ سادو interpreter آھي، ۽ ان جو ٿيورم ھڪ سٽ: Linux خارج ٿيل بائيٽ لوڊ ڪري ھلائي ته اھي اھو ڇاپين ٿا جيڪو interpreter موٽائي ٿو.
- ھڪ [تصديق ٿيل zlib](../../rattle/examples/zlib/README.md) جيڪو سڄيون فائلون libdeflate کان اٽڪل 1.5 ڀيرا تيز ڊيڪمپريس ڪري ٿو، جيڪا اسان جي شروعاتي بينچ مارڪ ۾ سڀ کان تيز اڻ تصديق ٿيل لائبريري آھي. ٽي عمل درآمد ساڳي 500 سٽن جي وضاحت پوري ڪن ٿا، ۽ inline AVX-512 assembly به ثابت ٿيل آھي.
- ھڪ [تصديق ٿيل ray tracer](../../rattle/examples/ray_tracer/README.md): حقيقي انگن جي فزڪس کان floating-point غلطين، SIMD ۽ thread تائين ثابت ٿيل. ان جي وضاحت امڪان طور rendering مساوات ڏانھن ويجھي ٿئي ٿي، ۽ ان جو عمل درآمد ڏھه لک شڪلين واري منظر تي صنعتي ray tracer سان مقابلو ڪري ٿو (شروعاتي نتيجا).

### AnTT

- AnTT لائبريري طور [تقريبن سڄو Lean Mathlib](../../antt/mathlib/README.md): 230,000 کان وڌيڪ ٿيورم ترجمو ۽ جانچيا ويا.
- [وڌايل ريمان مفروضي جو موجود Lean ثبوت](../../antt/mathlib/README.md)، Levent Alpöge جي ثبوت تي ٻڌل، Claude سان رسمي ڪيل، 1.4 GB AnTT ثبوت اصطلاحن ۾ ترجمو ۽ جانچيو ويو. توھان جا Rattle پروگرام جانچيندڙ ساڳيو جانچيندڙ تحقيقي رياضي تائين وڌي ٿو. ياد رکو ته ھي ثبوت اڃا ھمسر جائزو پاس نه ڪيو آھي.

### x86 پروسيسر جو رسمي ماڊل

- [ماڊل اندر Linux boot ٿئي ٿو](../../x86-model/x86-examples/README.md)، چئن پروسيسرن تي reset کان shell تائين. اھو ورچوئل مشين ۾ ٻيو Linux به boot ڪري سگھي ٿو. ماڊل عملي (Lean ۾) آھي ۽ حقيقي kernel ھلائڻ لاءِ ڪافي مڪمل آھي.
- [مڪمل userspace پروگرام](../../x86-model/x86-examples/README.md) جھڙوڪ GCC، Python، JIT سان Java، nginx ۽ Doom ڪم ڪن ٿا. Lean به ماڊل اندر ڪم ڪري ٿو ۽ ماڊل بابت ثبوت پاڻ جانچي ٿو.
- Rattle مظاھري جو Lean ھم پلو، [Lean ۾ ننڍي اظھار ٻوليءَ جو تصديق ٿيل ڪمپائلر](../../x86-model/x86-demo/README.md)، ڏيکاري ٿو ته ماڊل آڏو پروگرام ڪيئن ثابت ٿين ٿا.

## شروعات

- Rattle ۾ سسٽم لکڻ لاءِ [ڪمپائلر ٺاھيو](../../rattle/README.md#building-from-source) ۽ [گائيڊ](../../rattle/docs/GUIDE.md) پڙھو.
- AnTT سکڻ لاءِ [تعارف](../../antt/docs/primer.md) پڙھو.
- AI ماڊل سان ڪم ڪرڻ لاءِ کيس [skills](../../skills) ڏيو. اھي Agent Skills معيار جي پيروي ڪن ٿا، تنھنڪري پنھنجي اوزار جي skills فولڊر ۾ ڪاپي ڪري سگھو ٿا.
- x86 پروسيسر ماڊل ۾ binary ھلائڻ لاءِ [build ھدايتون](../../x86-model/README.md#building) فالو ڪريو ۽ [demo پروگرام](../../x86-model/x86-examples/README.md) ڏسو.

## سيڪيورٽي نوٽ

[خطري ماڊل](../../rattle/docs/THREAT_MODEL.md) ڀروسي وارو بنياد ۽ ڄاتل خال فھرست ڪري ٿو. [AnTT README](../../antt/README.md#trusted-base) ثبوت جانچيندڙ جو ڀروسي وارو بنياد بيان ڪري ٿو.

- AnTT ۽ Rattle ٻنھي ۾ ڄاتل ۽ شايد ٻيا خال آھن. مھرباني ڪري پيداوار ۾ استعمال نه ڪريو.
- Rattle جو موجوده bootstrap toolchain اڻ تصديق ٿيل AnTT تي ڀاڙي ٿو، جيڪو Rust toolchain تي ڀاڙي ٿو. `rattle` عملي فائلون AnTT ۽ musl کي جامد طور ڳنڍين ٿيون، تنھنڪري Rattle ڪمپائلر جو ٿيورم انھن تي صحيح لاڳو نٿو ٿئي.
- اسان جا ثبوت x86 ۽ Linux جي ماڊلن تي ختم ٿين ٿا، جيڪي ثابت ٿيل نه آھن، صرف حقيقت سان وفادار ھجڻ لاءِ ٽيسٽ ٿيل آھن. اھي ماحول بابت مفروضا ڪن ٿا جن کي ھلائڻ وقت ڪجھ به نٿو جانچي. مثال طور، اھي سمجھن ٿا ته پروسيسر ۽ kernel بگ کان پاڪ آھن، ڪو debugger ڳنڍيل نه آھي، ۽ ڪو به (پروگرام سميت) `/proc` ذريعي ان جي ميموريءَ ۾ نٿو لکي. [خطري ماڊل خلاصو](../../rattle/docs/THREAT_MODEL.md#the-machine) ۽ [Linux](../../x86-model/x86-user/docs/CLAIM.md) ۽ [پروسيسر](../../x86-model/x86/docs/CLAIM.md) لاءِ مڪمل مفروضا ڏسو.
- تصديق توھان کي دشمن build فائلن يا زھريلي cache کان نٿي بچائي. AnTT يا Bazel cache انھن ماڻھن يا ڪمن سان شيئر نه ڪريو جن تي ڀروسو نه اٿو.
- ثبوتن کان سواءِ ٺھيل پروگرام بابت Rattle ڪا ضمانت نٿو ڏئي.
- `tools` ۽ `tests` ۾ اسڪرپٽ صرف ڀروسي واري ان پٽ لاءِ آھن.

## کليل سوال

- **اثر**: وضاحت چئي سگھي ٿي ته فنڪشن ڪھڙيون سسٽم ڪالون ڪري ٿو، ۽ panic يا ختم نه ٿي سگھي ٿو يا نه، پر ھر دعويٰ جو پنھنجو طريقو آھي. ڇا سطحي ٻوليءَ ۾ اثر سسٽم انھن کي ھڪ ڪري سگھي ٿو؟
- **وضاحت جي پڙھڻي**: AnTT نه ڄاڻندڙ پڙھندڙن لاءِ وضاحتون ڪيئن سمجھڻ جوڳيون بڻايون؟ ۽ tactic اختيار ڪرڻ لاءِ "ڪاميابيءَ جي کوٽائي" ڪيئن ڊيزائين ڪجي؟
- **stack ۽ heap مختص سان deadlock کان آزادي ثابت ڪرڻ**: Rattle جي معنيٰ شناسي stack ۽ heap ختم ٿيڻ کي ماڊل ڪري ٿي، پر اڃا ان کي روڪڻ جو طريقو نٿي ڏئي. وسيلن جون حدون وضاحتن ۾ ڪيئن ھجن، ۽ optimizing back end مان ڪيئن گذرن؟
- **liveness ۽ مستقل وقت ثبوت**: خاتمو ثابت ڪري سگھجي ٿو، پر وقت ۽ side channel سان لاڳاپيل liveness يا سيڪيورٽي خاصيتون نٿيون ڏيکاري سگھجن.
- **FFI ثبوت**: C ڏانھن ڪالون axiom طور بيان ٿيل وضاحتون ماڻين ٿيون، ۽ ڪو ٿيورم نتيجي واري binary کي نٿو ڍڪي. ڇا ٻولين وچ ۾ ٿيورم ملائڻ جو ھلڪو طريقو آھي؟
- **kernel پروگرامنگ لاءِ Rattle**: Rattle ڀروسي واري kernel پروگرامنگ لاءِ مناسب آھي، پر freestanding ٽارگيٽ، ھارڊويئر ماڊل، ۽ ڪالنگ ڪنوينشن کان ٻاھر assembly ٽڪرا گھرجن ٿا.
- **وڌيڪ ٽارگيٽ**: اسين ڪيترين build ترتيبن ۽ آپريٽنگ سسٽمن تي لائبريري crate ڪيئن ثابت ڪريون؟ اڄ صرف glibc کان سواءِ x86-64 Linux سپورٽ ٿيل آھي.
- **تصديق کي وڌائڻ**: اڄ Rattle ھڪ Linux userspace عمل جي تصديق ڪري ٿو. وڏن ورھايل سسٽم ٿيورمن تائين ڪيئن پھچجي؟
- **تدريجي اختيار**: موجوده Rust crate گراف ۾، ۽ JavaScript، JVM ۽ .NET جھڙن ٻين ماحولن مان Rattle کي تدريجي اختيار ڪرڻ آسان ڪيئن بڻايون؟
- **اوزار ۽ پيڪيج انتظام**: Rattle ھن وقت Bazel پاران منظم monorepo جھڙي ترتيب سمجھي ٿو ۽ پيڪيج رجسٽري نه اٿس.

## اعتراف

Rattle پروگرامنگ ٻولي ڪميونٽيءَ جي ڏھاڪن جي ڪم تي ٺھيل آھي. اسين سڀ کان وڌيڪ قرضي آھيون:

- **Rust**: Rattle جو نحو، قسم سسٽم، MIR ۽ بنيادي لائبريري Rust جي پيروي ڪن ٿا، ۽ اسان جو borrow checker Polonius جي پيروي ڪري ٿو. اسان جو pinning ڊيزائين withoutboats جي لکڻين مان آيو آھي، خاص طور Pinned Places (withoutboats, 2024).
- **RustBelt ۽ ان جا جانشين**: اسان جو پروگرام منطق Iris (Jung et al., JFP 2018)، RustBelt (Jung et al., POPL 2018)، RustBelt Meets Relaxed Memory (Dang et al., POPL 2020)، RustHornBelt (Matsushita et al., PLDI 2022)، RefinedRust (Gäher et al., PLDI 2024) ۽ ان جو واڌارو (Gäher et al., OOPSLA 2026)، ۽ Nola (Matsushita et al., PLDI 2025) تي ٺھيل آھي.
- **معنيٰ شناسي**: اسان جي MIR معنيٰ شناسي MiniRust، Miri (Jung et al., POPL 2026)، Interaction Trees (Xia et al., POPL 2020)، Choice Trees (Chappe et al., POPL 2023) ۽ VIP (Lepigre et al., POPL 2022) تي ڀاڙي ٿي.
- **خاتمو ۽ deadlock کان آزادي**: اسين Deadlock-Free Channels and Locks (Leino et al., ESOP 2010)، Modular Termination Verification (Jacobs et al., ECOOP 2015) ۽ Ghost Signals (Reinhard et al., CAV 2021) جي پيروي ڪريون ٿا.
- **تصديق ٿيل ڪمپائل**: اسان جو back end ثبوت CompCert (Leroy, CACM 2009) ۽ Concurrent CompCert (Cuellar et al., Princeton TR 2020) مقالن، ۽ Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022) جي پيروي ڪري ٿو.
- **ڪمپائلر ۽ رن ٽائيم**: اسان generics لاءِ Swift جو طريقو، ڪيتريون ئي LLVM بھتريون، Zig ڪمپائلر جو ڊيٽا رخي ڊيزائين ۽ Mimalloc allocator ڊيزائين (Leijen et al., APLAS 2019) اختيار ڪيا آھن.
- **قسم نظريو**: AnTT اعليٰ استقرائي قسمن (Cavallo et al., POPL 2019) سان Cartesian cubical type theory (Angiuli et al., MSCS 2021) لاڳو ڪري ٿو. اھو cooltt، redtt، Agda، ۽ András Kovács جي cctt ۽ smalltt تي ٺھيل آھي، ۽ ان جي لائبريري Lean ۽ Mathlib جي پيروي ڪري ٿي.
- **پروسيسر ۽ ميموري ماڊل**: اسين x86 پروسيسر بيان ڪندڙ معياري غير تعينياتي عملي معنيٰ شناسي لاڳو ڪريون ٿا. ھدايتن جي معنيٰ شناسي Intel ۽ AMD دستي ڪتابن، ۽ Stratified Synthesis (Heule et al., PLDI 2016) وانگر مشاھدو ٿيل ٽيسٽ ڊيٽا جي ميلاپ تي ٻڌل آھي. اسين x86-TSO ميموري ماڊل ڪريون ٿا (Sewell et al., CACM 2010).

مڪمل فھرستن لاءِ [Rattle جو لاڳاپيل ڪم](../../rattle/RELATED_WORK.md)، [AnTT حوالا](../../antt/docs/sources.md) ۽ [notice](../../NOTICE) ڏسو.

## مھرباني

Open Rattle جي سھاري لاءِ مھرباني، [GitHub](https://github.com)، [CodeRabbit](https://www.coderabbit.ai) ۽ [Latchkey](https://latchkey.dev).

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## لائسنس

Copyright 2026 Anthropic PBC

جيستائين `NOTICE` يا ڪنھن فائل يا فولڊر جو لائسنس ٻيو نه چوي، ڪوڊ [Apache License 2.0](../../LICENSE) ھيٺ آھي. [`NOTICE`](../../NOTICE) ٽئين ڌر جي ڪم جا نوٽيس فھرست ڪري ٿو.

</div>
