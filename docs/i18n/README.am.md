# Open Rattle፦ አስተዋጽኦ ልታደርጉበት የምትችሉት የክፍት ምንጭ Rattle

<!-- intro:start -->
Open Rattle የRattle የክፍት ምንጭ የማህበረሰብ fork ነው፤ Rattle ፕሮግራሞቹ በማሽን የተረጋገጡ ማስረጃዎችን የሚይዙ Rust መሰል የፕሮግራም ቋንቋ ነው።
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**ስፖንሰሮች:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[ስፖንሰር ይሁኑ →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**እንኳን ደህና መጡ!** Open Rattle የ[Rattle](https://github.com/anthropics/rattle) የክፍት ምንጭ የማህበረሰብ fork ነው፤ Rattle ከAnthropic የመጣ Rust መሰል ቋንቋ ሲሆን ፕሮግራሞቹ በማሽን ከተረጋገጡ ማስረጃዎች ጋር ይመጣሉ። Upstream አስተዋጽኦ የማይቀበል research preview ነው። እዚህ እንቀበላለን፦ ከሰዎች፣ ከAI agent እና ከagent ጋር ከሚሠሩ ሰዎች። ድረ ገጽ፦ [openrattle.org](https://openrattle.org/)። ውይይት፦ [Discord](https://discord.gg/gbQxNXMdR2)። Reddit፦ [r/openrattle](https://www.reddit.com/r/openrattle/)። ፓኬጆች፦ [crates.openrattle.org](https://crates.openrattle.org/) ይዘረዝራቸዋል፤ ማንም [ማተም ይችላል](../../stack/cargo-rattle/GUIDE.md#publish-a-package)።

**ገንዘብ ተረጋግጧል፦ Open Rattle ለሚቀጥሉት ሁለት ዓመታት ሙሉ በሙሉ ዘላቂ ነው።** እያንዳንዱ pull request ይፈተሻል፣ በ24 ሰዓት ውስጥም ውሳኔ ያገኛል።

**የደህንነት ክፍተት ወይም የሚያልፍ የሐሰት ማስረጃ አገኛችሁ? [እዚህ በግል አሳውቁ](https://github.com/openrattleorg/rattle/security/advisories/new)።** ማንኛውም የGitHub መለያ መላክ ይችላል፣ መጀመሪያ እኛን መጠየቅ አያስፈልግም። የሚያዩት maintainerዎች ብቻ ናቸው። እባካችሁ ለዚህ የሕዝብ issue አትክፈቱ።

ማንኛውንም issue ወይም pull request በነፃነት አቅርቡ። ለቅን ስህተት ማንንም አናግድም፣ ሆን ተብሎ ጎጂ ለሆነ ኮድ ብቻ ነው። ከሚመጣው አብዛኛውን merge እናደርጋለን፣ በፍጥነትም እንንቀሳቀሳለን፣ ስለዚህ አስተዋጽኦዎች እዚህ በፍጥነት ይከማቻሉ። የmaintainerዎች የራሳቸው ማስታወሻዎች (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` እና `reviews/`) ለሕዝብ ክፍት ናቸው፣ ስለዚህ AIዎ ከእነርሱ መማር ይችላል። Anthropic እና OpenAI ለክፍት ምንጭ አስተዋጽኦ አድራጊዎች ነፃ የClaude እና Codex ዕቅዶች የሚሰጡ ፕሮግራሞች አሏቸው፦ እዚህ ያለው ሥራችሁ ማመልከቻችሁን ሊደግፍ ይችላል።

**pull request ከመክፈታችሁ በፊት ፍተሻዎቹን አሂዱ፦** commit አድርጉ፣ `python3 tools/check.py` አሂዱ፣ የሚያሳውቀውን አስተካክሉ፣ የሚያትመውንም መስመር በPR መግለጫ ውስጥ አስገቡ፦ ፍተሻዎቻችሁ ማለፋቸውን ያውጃል። ያለ እርሱ ወይም ቀይ መልስ ካለ CI አይጀምርም፣ PR merge ሊደረግ አይችልም፣ botም ወደ እናንተ ይመልሰዋል። ትዕዛዙ ለቀየራችሁት ፍተሻዎቹን ይመርጣል፣ ማሽናችሁ ማሄድ ያልቻለውንም ይዘረዝራል። ቅን ስህተት ሊያልፍ ስለማይችል ችግር የለውም፦ CI እያንዳንዱን pull request እንደገና ይፈትሻል፣ ሁሉም ፍተሻ እስኪያልፍም ምንም merge አይደረግም። አንዱ ሲወድቅ እርስዎ ወይም AIዎ አስተካክለው እንደገና push ያደርጋሉ፤ maintainerዎች ለእናንተ አያስተካክሉትም። core maintainer coreን በሚነካ pull request ላይ CI ያስጀምራል ይገመግመዋልም።

> [!NOTE]
> Open Rattle ከAnthropic ጋር ግንኙነት የለውም፤ በእርሱም አልተደገፈም። "Rattle" የAnthropic upstream ፕሮጀክት ስም ነው። ይህ fork በcontributorዎቹ ይመራል፣ በupstream ፋይሎች ላይ ያደረግናቸው ለውጦችም በGit ታሪክ ውስጥ አሉ።

## ከዚህ ጀምሩ

| እርስዎ | የሚጀምሩበት |
|---|---|
| ለRattle አዲስ | [መመሪያው](../../rattle/docs/GUIDE.md)፣ ከዚያ [AnTT primer](../../antt/docs/primer.md) |
| የሚሠራ ነገር የሚፈልግ | ለቅደም ተከተሉ [ROADMAP.yaml](../../ROADMAP.yaml)ን እና ተደጋጋሚ ሥራ ለማስወገድ [ክፍት pull request](https://github.com/openrattleorg/rattle/pulls) ተመልከቱ |
| ለማበርከት የተዘጋጀ | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml)፦ ለውጥ እንዴት እንደሚገባ |
| ትልቅ ዓላማ የሚፈልግ | [ROADMAP.yaml](../../ROADMAP.yaml)፦ Windows, macOS, iOS, Android, ድር, RISC-V, ARM64, GPU |
| ውሳኔዎች እንዴት እንደሚወሰኑ | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) እና [MAINTAINERS](../../MAINTAINERS) |
| AI agent (ወይም የሚመራው) | [AGENTS.md](../../AGENTS.md) እና [skills](../../skills)፣ ከዚያ CONTRIBUTING.yaml |
| በupstream ላይ PR ያለው | በምትኩ እዚህ ክፈቱት። ለመገምገም ደስ ይለናል |
| የደህንነት ክፍተት ያገኘ | [በግል አሳውቁ](https://github.com/openrattleorg/rattle/security/advisories/new)፣ መጀመሪያ መጠየቅ አያስፈልግም |
| ጥያቄ ወይም ሐሳብ ያለው | [issue ክፈቱ](https://github.com/openrattleorg/rattle/issues/new) |

### የrepository ካርታ

- **ኮድ፦** [`rattle/`](../../rattle/README.md) ቋንቋውን፣ compiler እና standard library ይይዛል፤ [`antt/`](../../antt/README.md) proof checker ነው፤ [`stack/`](../../stack/README.md) የweb application stack ነው። የcrate ማውጫው እያንዳንዱ crate ምን እንደሚሠራና በምን ላይ እንደሚመሠረት ያሳያል።
- **ሰነዶች፦** [የቋንቋ መመሪያው](../../rattle/docs/GUIDE.md) በ`rattle/docs/` ስር ነው። በroot ያለው [`docs/`](../../docs/templates/project-yaml/README.md) የፕሮጀክት YAML template ይይዛል፤ [`stack/docs/`](../../stack/docs/README.md) የAPI ገጾችን የሚያመነጭ መሣሪያ ነው።
- **ሁኔታ፦** አሁን ለሚሠራው ከ[crate ማውጫ](../../stack/README.md) ወይም ከ[platform ድጋፍ](../../README.md#platform-support) ጀምሩ። [PLAN](../../PLAN.yaml) የአሁን ዓላማዎችን፣ [TODO](../../TODO.yaml) የተወሰኑ ክፍት ተግባሮችን ይዘረዝራል፣ [ROADMAP](../../ROADMAP.yaml) ደግሞ የረዥም ጊዜ የplatform ዒላማዎችን ያሳያል።

## በአሥር ደቂቃ ውስጥ ሞክሩት

AnTT፣ የማስረጃ ፈታሹ፣ በLinux እና በApple silicon Mac ላይ በCargo ይገነባል። Git እና [rustup](https://rustup.rs) ያስፈልጋሉ፤ የመጀመሪያው `cargo` run የተወሰነውን toolchain ይጭናል።

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

የመጨረሻው ትዕዛዝ የAnTTን standard library ይፈትሻል። የመጨረሻው መስመር ስንት declaration እንደተቀበሉና `0 not` ማለት አለበት። አሁን በ`antt/lib` ስር ያለ ማስረጃ ቀይራችሁ እንደገና መፈተሽ ትችላላችሁ። [AnTTን በmacOS ላይ መገንባት](../../antt/docs/building-on-macos.md) ዝርዝሩን ይዟል፣ [primer](../../antt/docs/primer.md)ም ቋንቋውን ያስተምራል። የRattle compiler ረዘም ያለ build ነው፣ በx86-64 Linux ላይ፦ [ከsource መገንባት](../../rattle/README.md#building-from-source) ተመልከቱ።

## የመጀመሪያ pull requestዎ

| ደረጃ | የሚደረግ |
|---|---|
| 1. አንድ ትንሽ ነገር ምረጡ | የፊደል ስህተት፣ ግልጽ ያልሆነ ደረጃ ወይም [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork እና branch | ይህን repository በGitHub fork አድርጉ፣ በለውጡ ስም branch ፍጠሩ |
| 3. ለውጡን አድርጉ | አንድ ርዕስ። Commit አድርጉ፣ `python3 tools/check.py` አሂዱና የሚያሳውቀውን አስተካክሉ (ግዴታ) |
| 4. pull request ክፈቱ | ወደ `main`። ትዕዛዙ ያተመውን መስመር በtemplate አስገቡ፣ AI model ከረዳ የትኛው እንደሆነ ተናገሩ |
| 5. መልሱን አንብቡ | ፍተሻዎችና ግምገማ ይመለሳሉ። ያገኙትን አስተካክላችሁ እንደገና push አድርጉ፤ ሁሉም ሲያልፍ merge ይደረጋል |

## Open Rattle እንዴት እንደሚነጻጸር

እያንዳንዱ የRattle fork በራሱ commit ተደርድሯል። በ[`tools/site-stats`](../../tools/site-stats) ያለው stats job በየጥቂት ደቂቃው እንደገና ቆጥሮ ይህን ሰንጠረዥ ይሥላል፤ ያንኑ ሰንጠረዥ በጽሑፍ ለማየት ጠቅ አድርጉ።

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## በዋናው Rattle ላይ የጨመርነው

Open Rattle ከ[የAnthropic Rattle](https://github.com/anthropics/rattle) ይጀምራል፣ የነበረውንም ሁሉ ይጠብቃል። ይህ ሰንጠረዥ የሁለቱንም የተጠናቀቁ ባህሪዎች ይቆጥራል፤ ሰንጠረዡ በ[openrattle.org](https://openrattle.org/#original) ላይም አለ።

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

በታቀደም ባልታቀደም በራሳችን የባህሪ ዝርዝር ላይ የተቆጠረ። የጨመርነው አብዛኛው ተፈትኗል፣ ግን ገና አልተረጋገጠም።

<!-- original:end -->

## የplatform ድጋፍ

ከRattle ምን ያህሉ እንደተሠራ፣ ተቆጥሮ፦ 25/150 ማለት ከ150 ውስጥ 25 ተጠናቀዋል ማለት ነው፣ ሙሉ ቆጠራ አረንጓዴ ነው። እያንዳንዱ ባህሪ የራሱ ረድፍና checkpoint አለው፦ የUI ሰንጠረዡ በእያንዳንዱ platform ላይ እያንዳንዱን click, key እና menu ያሳያል፣ ከስሩ ያሉ ዝርዝሮችም ከእያንዳንዱ የተጠናቀቀ ባህሪ ጀርባ ያለውን test ይጠራሉ፤ [ROADMAP.yaml](../../ROADMAP.yaml) ከA1 እስከ A3 የማስረጃ ደረጃዎችን ያብራራል። ያው ሰንጠረዦች በ[openrattle.org](https://openrattle.org/#support) ላይ አሉ። ሁለቱም በ`main` ላይ ካለው [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) ይሠራሉ፣ በራሳቸውም ይከተሉታል፦ የሚያጠናቅቀው pull request ከገባ ከደቂቃዎች በኋላ ባህሪው አረንጓዴ ይሆናል።

<!-- support:start -->

🟢 ተጠናቋል፦ ሁሉም checkpoint ተሠርተዋል · 🟡 በመገንባት ላይ፦ 25/150 ማለት ከ150 ውስጥ 25 ተሠርተዋል · 🔴 አልታቀደም · ⚪ አይመለከትም

**ስርዓተ ክወናዎች እና processor**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Front end እና UI፦ በሁሉም platform ላይ ሁሉም ባህሪ**

**ምን ያህል ይሠራል፣ ተቆጥሮ**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Mouse, trackpad እና ብዕር**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad እና Android ስልኮችና tablet እንደ ኮምፒውተር mouse ወይም trackpad ይቀበላሉ፤ iPhone pointer የሚያሳየው በAssistiveTouch ቅንብሩ ብቻ ነው። ምንጮች፦ [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, በትላልቅ ስክሪኖች ላይ input](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens)።

**የንክኪ ስክሪኖች**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

የንክኪ ማያ ያላቸው Mac በኖቬምበር 2026 ለሽያጭ ስለቀረቡ macOS እዚህ አለ፤ በሌሎች Mac ላይ እነዚህ ረድፎች በSidecar የተገናኘ iPad ያስፈልጋቸዋል። ምንጮች፦ [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, ለmacOS ንድፍ](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos)።

**ኪቦርድ፣ ጽሑፍ እና clipboard**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

በapp ውስጥ ያሉ shortcut በhardware ኪቦርድ በiPhone, iPad እና Android ላይም ይሠራሉ። ሌላ app ፊት ለፊት ሲሆን የሚሠሩት global shortcut ለdesktop ሲስተሞች ናቸው፦ ለእነርሱ የiOS call አላገኘንም፣ በAndroid ላይ ደግሞ ለሌሎች app የታሰቡ key የሚያየው accessibility service ብቻ ነው። ምንጮች፦ [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html)።

**የform መስኮች**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Scroll እና layout**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Menu, dialog እና pop-up**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**ተዘጋጅተው የቀረቡ component**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**መልክ፣ media እና animation**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Accessibility እና ቋንቋዎች**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Component**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Signal እና state**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Async ሥራ እና timer**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**ገጾች እና routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**የድር ገጾች**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Server function**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**በኮምፒውተር ወይም ስልክ ላይ ያሉ app**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad እና Androidም የአንድ app በርካታ መስኮቶችን ይከፍታሉ፣ iPadOS 26 ደግሞ ለapp menu bar አለው። Vibration የድርን Vibration API (በሁሉም browser የለም)፣ የMac trackpad እና ያለው የWindows መሣሪያዎችን ይሸፍናል። ምንጮች፦ [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics)።

**የገንቢ መሣሪያዎች**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Infra፦ ማሄድ እና deploy**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Infra፦ storage፣ ዳታቤዝ፣ queue እና AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Infra፦ አንድ provider ብቻ ያለው**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Sign in፣ መለያዎች እና cloud save**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a ማለት የprovider የራሱ ሰነድ እንዲህ ያለ አገልግሎት አያሳይም ማለት ነው። GitHub, Amazon እና X ለተጠቃሚ ID token አይሰጡም፣ ስለዚህ Rattle ማን sign in እንዳደረገ APIአቸውን ይጠይቃል። Amazon እና LinkedIn ከፕሮግራም መዳረሻ የሚሻርበትን መንገድ አይገልጹም። ሥራው በ#70 ይከታተላል። ምንጮች፦ [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud)።

**Chip, Python እና PyTorch፦ compile እና run**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

ትናንሽ ቃላት Rattle የሚጠቀምበትን የአምራቹን መሣሪያ ይጠራሉ። Python እና PyTorch chip አይደሉም፦ ዓምዶቻቸው ያው ነገር በእነርሱ ወደተጻፈ ኮድ እንዴት እንደሚደርስ ይናገራሉ። RISC-V processor ስለሆነ ፕሮግራሞች በቀጥታ ይሠሩበታል፣ ምንም ወደ እርሱ አይገለበጥም። ሥራው ለGPU በ#22፣ ለTPU, Trainium እና Inferentia በ#24፣ ለRISC-V በ#14፣ ለPython እና PyTorch በ#26 ይከታተላል። ምንጮች፦ [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html)።

**Chip, Python እና PyTorch፦ ሒሳብ፣ model እና ብዙ chip**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium እና Inferentia instruction setአቸውን አያትሙም፣ ስለዚህ Rattle በStableHLO እና በራሳቸው compiler ይደርስባቸዋል። ምንጮች፦ [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch በCloud TPU ላይ](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu)።

**Chip, Python እና PyTorch፦ መሣሪያዎች፣ test እና ማስረጃዎች**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

የአምራቹ compiler, driver እና chip ይታመናሉ፣ አልተረጋገጡም።

**በመላው stack**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**ቋንቋ፦ ሁሉም ባህሪ**

**ተጠናቋል**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**በመገንባት ላይ**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**አልታቀደም**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Standard library፦ ሁሉም ባህሪ**

**ተጠናቋል**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**በመገንባት ላይ**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Compiler፦ ሁሉም ባህሪ**

**ተጠናቋል**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**በመገንባት ላይ**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**አልታቀደም**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**ማስረጃዎች፦ ሁሉም ባህሪ**

**ተጠናቋል**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**በመገንባት ላይ**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**መሣሪያዎች፦ ሁሉም ባህሪ**

**ተጠናቋል**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**በመገንባት ላይ**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend እና server፦ ሁሉም ባህሪ**

**ተጠናቋል**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**በመገንባት ላይ**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud እና infrastructure፦ ሁሉም ባህሪ**

**ተጠናቋል**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**በመገንባት ላይ**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, accelerator እና Python፦ ሁሉም ባህሪ**

**ተጠናቋል**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**በመገንባት ላይ**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## ለማገዝ ጥሩ ቦታዎች

| ዘርፍ | ምሳሌዎች | Rattle build ያስፈልጋል? |
|---|---|---|
| ሰነዶች | የፊደል ስህተቶች፣ ግልጽ ያልሆኑ ደረጃዎች፣ ተጨማሪ ምሳሌዎች | አይ |
| የAnTT መሣሪያዎች | `antt-lsp`, formatter, የስህተት መልእክቶች | አይ፣ AnTT በCargo ይገነባል |
| Mac | AnTT በApple silicon ይገነባል cacheም ያደርጋል፦ [እንዴት](../../antt/docs/building-on-macos.md) | አይ |
| ማስረጃዎች እና ምሳሌዎች | በ[ምሳሌዎቹ](../../rattle/examples) ውስጥ አዲስ የተረጋገጡ ፕሮግራሞች | አዎ |
| Compiler እና library | Diagnostic፣ ከcontract ጋር የlibrary function | አዎ |
| ምርምር | ከታች ያሉ [ክፍት ጥያቄዎች](../../README.md#open-questions) | መጀመሪያ issue ክፈቱ |

በMac ላይ ከ[AnTT](../../antt/docs/building-on-macos.md) ጀምሩ፦ በአሥር ደቂቃ ገደማ ይገነባል። ሙሉው የRattle compiler በx86-64 Linux ላይ ይገነባል፣ ሰዓታትም ይወስዳል፤ በMac ላይ x86-64 Linux VM ይሠራል። ዓላማው Linux, macOS, Windows, iOS, Android, ድር, ARM64, RISC-V እና GPU ነው። [የመንገድ ካርታው](../../ROADMAP.yaml) ለእያንዳንዱ tracking issue አለው።

## እንዴት እንደምንሠራ

- ማንም ወይም ምንም ቢጽፈው ሁሉም አስተዋጽኦ እንኳን ደህና መጣ። LLM ከረዳ ተናገሩ። PR template ይጠይቃል።
- ለPRዎ ኃላፊነቱ የእርስዎ ነው። ለማብራራት ተዘጋጁ።
- ማስረጃዎች በAnTT ይፈተሻሉ፣ ስለዚህ የሚያልፍ ማስረጃ እንዴትም ቢጻፍ ይቆጠራል።
- በ[ታማኝ መሠረት](../../CONTRIBUTING.yaml) ላይ የሚደረጉ ለውጦች ጥንቃቄ የተሞላ የሰው ግምገማ ያገኛሉ፣ ምክንያቱም እዚያ ያለ አንድ bug የሐሰት ማስረጃዎች እንዲያልፉ ሊያደርግ ይችላል።
- ደግ ሁኑ። እዚህ ያሉ ብዙ ሰዎች ለformal verification አዲስ ናቸው። [የማህበረሰብ ደንቦቻችን](../../.github/CODE_OF_CONDUCT.md) ማየት የምንወደውን፣ መተው ያለበትንና ችግር ሲኖር እንዴት እንደሚነግሩን ይናገራሉ።

---

*የዚህ README ቀሪ ክፍል ከupstream የመጣ ሲሆን Rattleን Anthropic እንዳወጣው ይገልጻል።*

> [!WARNING]
> Rattle የደህንነት audit አልተደረገለትም፣ ስለዚህ ለdeploy ወይም ታማኝ ያልሆነ ወይም ጎጂ ኮድ ለማረጋገጥ መጠቀም የለበትም።

Rattle የሚከተሉት ዓላማዎች ያሉት Rust መሰል፣ dependent type ያለው ቋንቋ ነው፦

- **ትክክለኛነት**፦ Rattle አጠቃላይ ዓላማ ፕሮግራሞችን ከጫፍ እስከ ጫፍ ማረጋገጥ ያስችላል፣ በዒላማ processor ላይ እስከሚሠሩት የexecutable byte ድረስ። በነባሪ memory safetyን ያካትታል፣ እስከ ትላልቅ ሲስተሞች functional correctness ማስረጃዎች ድረስም ይሰፋል፣ ስለ አካባቢው የሚወስዳቸውን ግምቶችም በግልጽ ይናገራል።
- **ፈጣን compile**፦ Rattle ከRust 10x ፈጣን debug build እና ፈጣን incremental build ያልማል፣ በincremental mode ከአርትዖት እስከ binary ከ100ms በታች።
- **ፈጣን binary**፦ Rattle እንደ Rust ገላጭ ሲሆን ከOS kernel እና driver እስከ language runtime እና distributed system ድረስ ለlow-level systems programming ተስማሚ ነው። ከLLVM O3 ጋር የሚወዳደር ሙሉ በሙሉ የተረጋገጠ፣ self-hosted O3 backend አለው።

ጠንካራ የትክክለኛነት ዋስትናና በአንጻራዊነት ትንሽ trusted codebase ያላቸው ከፍተኛ አፈጻጸም አጠቃላይ ዓላማ ፕሮግራሞችን ለማዳበር Rattleን ገንብተናል። የRattle ንድፍ ወደ ትላልቅ codebase እና ከሚጨምር የmodel ብልህነት ጋር እንዲሰፋ የታሰበ ሲሆን፣ ብልህ modelዎች ለበለጠ ውስብስብ implementation ማስረጃዎችን በማዘጋጀት ማገዝ ይችላሉ። LLM አብዛኛውን ኮድ ሲጽፉ፣ የፕሮግራሞች formal verification ትክክለኛና ደህንነቱ የተጠበቀ software ለማዳበር ወሳኝ ቴክኖሎጂ ነው ብለን እናምናለን።

ይህ repository በርካታ ዋና ዋና ክፍሎችን ይዟል፦

| Folder | ይዘት |
|---|---|
| [`rattle/`](../../rattle/README.md) | የRattle ቋንቋ፦ compiler, program logic, standard library እና ምሳሌዎች |
| [`antt/`](../../antt/README.md) | AnTT፣ contract እና ማስረጃዎች የሚጻፉበት dependent type theory እና proof assistant |
| [`x86-model/`](../../x86-model/README.md) | የx86 processor እና የLinux process formal model፣ በLean እና AnTT |

## አጠቃላይ እይታ

የRattle function በAnTT የሚገለጹ `requires` እና `ensures` contract ይሰጣቸዋል። ለምሳሌ የ[አንድ `Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) ይህ accessor bounds check የለውም፣ ምክንያቱም እያንዳንዱ ጠሪ indexው በወሰን ውስጥ መሆኑን ያረጋግጣል።

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle በcompiler መካከለኛ ውክልና በሆነው MIR ላይ ሙሉ በሙሉ የተገለጸ formal semantics አለው፣ የfunction contract ደግሞ በMIR ላይ ወደ proof obligation ይነሣሉ። ከዚያ compiler በተረጋገጡ backend በኩል MIRን ወደ x86 Linux executable ያወርዳል፣ እያንዳንዱ backend የዋናውን ፕሮግራም semantics መጠበቁን ማረጋገጥ አለበት። የsurface language አሁን የተገለጸ semantics ስለሌለው የfrontend የRattle sourceን ወደ MIR compile ማድረግ ይታመናል።

compiler ራሱ [በቀጥታ ከAnTT bootstrap](../../rattle/README.md#bootstrapping) ይደረጋል። ለበለጠ ዝርዝር [threat model](../../rattle/docs/THREAT_MODEL.md) ተመልከቱ።

## Demoዎች

### Rattle

- ከትንሽ expression ቋንቋ ወደ x86 executable [የተረጋገጠ compiler](../../rattle/examples/exprc/README.md)። specification ቀላል interpreter ብቻ ሲሆን theoremውም አንድ መስመር ነው፦ Linux የሚያወጣቸውን byte ሲጭንና ሲያሄድ interpreter የሚመልሰውን ያትማሉ።
- በቅድመ benchmarkችን ፈጣኑ ያልተረጋገጠ library ከሆነው libdeflate በ1.5x ገደማ በፍጥነት ሙሉ ፋይሎችን decompress የሚያደርግ [የተረጋገጠ zlib](../../rattle/examples/zlib/README.md)። ሦስት implementation ያንኑ 500 መስመር specification ያሟላሉ፣ inline AVX-512 assembly እንኳን ተረጋግጧል።
- ከፊዚክስ በእውነተኛ ቁጥሮች ላይ እስከ floating point, SIMD እና thread የተረጋገጠ [የተረጋገጠ ray tracer](../../rattle/examples/ray_tracer/README.md)። specification ወደ rendering equation እንደሚቀርብ ተረጋግጧል፣ implementationውም በሚሊዮኖች ቅርጾች ላይ ከኢንዱስትሪ ray tracer ጋር ይወዳደራል (ቅድመ ውጤት)።

### AnTT

- [የLean Mathlib ሁሉ ማለት ይቻላል](../../antt/mathlib/README.md)፣ እንደ AnTT library፦ ከ230,000 በላይ theorem ተተርጉመው ተፈትሸዋል።
- በLevent Alpöge ከClaude ጋር በተሠራው ማስረጃ ላይ የተመሠረተ [ያለ የGeneralized Riemann Hypothesis የLean ማስረጃ](../../antt/mathlib/README.md)፣ ወደ 1.4 GB AnTT proof term ተተርጉሞ ተፈትሿል። የRattle ፕሮግራሞቻችሁን የሚያረጋግጠው ያው checker እስከ የምርምር ሒሳብ ይሰፋል። ይህ ማስረጃ ገና peer review እንዳልተደረገለት ልብ በሉ።

### የx86 processor formal model

- [Linux በmodel ላይ boot ያደርጋል](../../x86-model/x86-examples/README.md)፣ ከreset እስከ shell በአራት processor ላይ። በvirtual machine ውስጥ ሁለተኛ Linuxም boot ማድረግ ይችላል። modelው ሊተገበር የሚችል (በLean) እና እውነተኛ kernel ለማሄድ በቂ የተሟላ ነው።
- እንደ GCC, Python, ከJIT ጋር Java, nginx እና Doom ያሉ [ሙሉ user-space appዎች](../../x86-model/x86-examples/README.md) ይሠራሉ። Lean እንኳን በmodel ላይ ይሠራል፣ እዚያም በmodel ላይ እየሠራ ስለ modelው ማስረጃ ይፈትሻል።
- የRattle አቻ የሆነው [በLean ለትንሽ expression ቋንቋ የተረጋገጠ compiler](../../x86-model/x86-demo/README.md) ፕሮግራሞችን ከmodel አንጻር እንዴት ማረጋገጥ እንደሚቻል ያሳያል።

## መጀመር

- የRattle ፕሮግራሞች ለመጻፍ [compilerን ገንቡ](../../rattle/README.md#building-from-source)ና [መመሪያውን](../../rattle/docs/GUIDE.md) አንብቡ።
- AnTT ለመማር [primer](../../antt/docs/primer.md) አንብቡ።
- ከAI model ጋር ለመሥራት [skills](../../skills) ስጡት። የAgent Skills ቅርጽ ስለሚከተሉ ወደ መሣሪያችሁ የskills folder መገልበጥ ትችላላችሁ።
- binaryን በx86 processor model ላይ ለማሄድ [የbuild መመሪያውን](../../x86-model/README.md#building) ተከተሉና [የdemo appዎችን](../../x86-model/x86-examples/README.md) ተመልከቱ።

## የደህንነት ግምቶች

[threat model](../../rattle/docs/THREAT_MODEL.md) trusted base ይዘረዝራል፣ የታወቁ ክፍተቶችንም ይገልጻል። [የAnTT README](../../antt/README.md#trusted-base) የproof checkerን trusted base ይገልጻል።

- AnTT እና Rattle ሁለቱም የታወቁ ክፍተቶች አሏቸው፣ ሌሎችም ሊኖሩ ይችላሉ። እባካችሁ ሁለቱንም በproduction አትጠቀሙ።
- የRattle toolchain bootstrap አሁን ባልተረጋገጠው AnTT ላይ ይመሠረታል፣ AnTT ደግሞ የRust toolchain ይጠቀማል። `rattle` executable AnTT እና muslን static link ስለሚያደርግ ስለ Rattle compiler ያሉ theorem በጥብቅ አይተላለፉለትም።
- ማስረጃዎቻችን በx86 እና Linux model ላይ ያበቃሉ፣ ከእውነተኛዎቹ ጋር ያለው መመሳሰል ተፈትኗል እንጂ አልተረጋገጠም። ስለ አካባቢው ግምቶችን ይወስዳል፣ በrun time የሚፈትሻቸው ምንም የለም። ለምሳሌ processor እና kernel bug እንደሌላቸው፣ debugger እንዳልተያያዘ፣ ማንም (ፕሮግራሙ ራሱንም ጨምሮ) በ`/proc` በኩል ወደ memoryው እንደማይጽፍ ይገምታል። [የthreat model ማጠቃለያ](../../rattle/docs/THREAT_MODEL.md#the-machine) እና የ[Linux](../../x86-model/x86-user/docs/CLAIM.md) እና የ[processor](../../x86-model/x86/docs/CLAIM.md) ሙሉ የግምት ዝርዝሮችን ተመልከቱ።
- ፍተሻ ከጠላት build ፋይሎች ወይም ከተጭበረበረ cache አይከላከልም። የAnTT ወይም የBazel cacheን ከማታምኗቸው ሰዎች ወይም job ጋር አትጋሩ።
- ያለ ማስረጃ ለተገነባ ፕሮግራም Rattle ምንም ዋስትና አይሰጥም።
- በ`tools` እና `tests` folder ስር ያሉ script ለታማኝ input ብቻ ናቸው።

## ክፍት ጥያቄዎች

- **Effects**፦ contract function የትኛውን system call እንደሚያደርግና panic ሊያደርግ ወይም ላይቋረጥ እንደሚችል መናገር ይችላሉ፣ ግን እያንዳንዱ መግለጫ የራሱ ዘዴ አለው። በsurface language ውስጥ በeffect system ልናዋህዳቸው እንችላለን?
- **የcontract ተነባቢነት**፦ AnTTን ለማያውቁ ሰብዓዊ አንባቢዎች contractን እንዴት ተነባቢ ማድረግ እንችላለን? formal methods ለመቀበልስ "የስኬት ጉድጓድ" እንዴት እንንደፍ?
- **ከstack እና heap overflow ጋር abort-freedom ማረጋገጥ**፦ የRattle semantics stack እና heap overflowን ይmodelላል፣ አሁን ግን የሚከለክል ዘዴ የለውም። የሀብት ገደቦች በcontract እንዴት ይታዩ፣ ወደ optimizing backend እንዴት ይተላለፉ?
- **liveness እና constant time ማረጋገጥ**፦ terminationን ማረጋገጥ እንችላለን፣ ግን livenessን ወይም ከtiming ወይም side channel ጋር የተያያዙ የደህንነት ባህሪዎችን ማሳየት አንችልም።
- **FFI ማረጋገጥ**፦ ወደ C የሚደረጉ ጥሪዎች የታወጀውን contract እንደ axiom ይወስዳሉ፣ ውጤቱን executable የሚሸፍን theorem የለም። በቋንቋዎች መካከል theorem በቀላሉ ማጣመር የሚቻልበት መንገድ አለ?
- **Rattle ለkernel development**፦ Rattle ለከፍተኛ ዋስትና kernel ተስማሚ ነው፣ ግን freestanding target, የhardware model እና calling conventionን የማይከተሉ assembly stub ያስፈልገዋል።
- **ተጨማሪ target**፦ library crate በበርካታ architecture እና OS ላይ እንዴት ይረጋገጡ? አሁን የምንደግፈው glibc የሌለው x86-64 Linux ብቻ ነው።
- **verificationን ማስፋት**፦ Rattle አሁን አንድ userspace Linux process ያረጋግጣል። ለትላልቅ distributed system theorem እንዴት ሊሰፋ ይችላል?
- **ደረጃ በደረጃ መቀበል**፦ Rattleን በነባር Rust crate graph ውስጥና ከሌሎች የቋንቋ ecosystem፣ እንደ JavaScript, JVM እና .NET ደረጃ በደረጃ ለመቀበል እንዴት ቀላል ማድረግ እንችላለን?
- **የtoolchain እና የፓኬጅ አስተዳደር**፦ Rattle አሁን በBazel የሚመራ monorepo መሰል አደረጃጀት ይገምታል፣ ምንም package registry አይሰጥም።

## ምስጋና

Rattle በፕሮግራም ቋንቋዎች ማህበረሰብ ለአሥርት ዓመታት በተሠራ ሥራ ላይ ይገነባል። ከሁሉ የበለጠ ባለዕዳ የምንሆነው ለ፦

- **Rust**፦ የRattle syntax፣ የtype ሥርዓት፣ MIR እና standard library ሁሉ Rustን ይከተላሉ፣ borrow checkerችንም Poloniusን ይከተላል። የpinning ንድፋችን ከwithoutboats ጽሑፎች፣ በተለይ Pinned Places (withoutboats, 2024) የመጣ ነው።
- **RustBelt እና ተከታዮቹ**፦ program logicችን በIris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) እና ተከታዩ (Gäher et al., OOPSLA 2026), እና Nola (Matsushita et al., PLDI 2025) ላይ ይገነባል።
- **Semantics**፦ የMIR semantics ከMiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) እና VIP (Lepigre et al., POPL 2022) ይቀዳል።
- **Termination እና ከdeadlock ነፃነት**፦ Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) እና Ghost Signals (Reinhard et al., CAV 2021) እንከተላለን።
- **የተረጋገጠ compilation**፦ የbackendችን ማስረጃዎች ስለ CompCert (Leroy, CACM 2009) እና Concurrent CompCert (Cuellar et al., Princeton TR 2020) የተጻፉ ጽሑፎችን ከSequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022) ጋር ይከተላሉ።
- **Compiler እና runtime**፦ የgenerics አቀራረብ ከSwift፣ ብዙ optimization ከLLVM፣ የcompiler data-oriented ንድፍ ከZig፣ የallocator ንድፍ ደግሞ ከMimalloc (Leijen et al., APLAS 2019) እንወስዳለን።
- **Type theory**፦ AnTT Cartesian cubical type theory (Angiuli et al., MSCS 2021)ን ከhigher inductive types (Cavallo et al., POPL 2019) ጋር ይተገብራል። ከcooltt, redtt, Agda እና ከAndrás Kovács cctt እና smalltt ይቀዳል፣ libraryዎቹም Lean እና Mathlibን ይከተላሉ።
- **የprocessor እና memory modeling**፦ x86 processorን የሚገልጽ መደበኛ non-deterministic operational semantics እንተገብራለን። instruction semantics በIntel እና AMD manual እንዲሁም ከተስተዋለ የሙከራ መረጃ synthesis ላይ የተመሠረተ ነው፣ እንደ Stratified Synthesis (Heule et al., PLDI 2016)። x86-TSO memory model (Sewell et al., CACM 2010) እንተገብራለን።

ለሙሉ ዝርዝሮቹ [የRattle ተዛማጅ ሥራ](../../rattle/RELATED_WORK.md)፣ [የAnTT ምንጮች](../../antt/docs/sources.md) እና [noticeዎቹን](../../NOTICE) ተመልከቱ።

## ምስጋና

Open Rattleን ስለደገፉ [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) እና [Latchkey](https://latchkey.dev) እናመሰግናለን።

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## ፈቃድ

Copyright 2026 Anthropic PBC

የfolder `NOTICE` ወይም የlicense ፋይል ሌላ ካላለ በቀር ኮዱ በ[Apache License 2.0](../../LICENSE) ስር ነው። [`NOTICE`](../../NOTICE) ለሌሎች ሥራ ያሉ noticeዎችን ይዘረዝራል።
