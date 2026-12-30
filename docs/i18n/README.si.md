# Open Rattle: ඔබට දායක විය හැකි විවෘත මූලාශ්‍ර Rattle

<!-- intro:start -->
Open Rattle යනු Rattle හි විවෘත මූලාශ්‍ර ප්‍රජා fork එකයි. Rattle යනු යන්ත්‍රයෙන් පරීක්ෂා කළ සාධන රැගෙන යන ක්‍රමලේඛ සහිත Rust වැනි ක්‍රමලේඛන භාෂාවකි.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**අනුග්‍රාහකයෝ:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[අනුග්‍රාහකයෙකු වන්න →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**සාදරයෙන් පිළිගනිමු!** Open Rattle යනු [Rattle](https://github.com/anthropics/rattle) හි විවෘත මූලාශ්‍ර ප්‍රජා fork එකයි; Anthropic හි Rust වැනි භාෂාවක් වන එහි ක්‍රමලේඛ යන්ත්‍රයෙන් පරීක්ෂා කළ සාධන සමඟ පැමිණේ. මුල් ගබඩාව දායකත්ව භාර නොගන්නා පර්යේෂණ පෙරදසුනකි. මෙහිදී අපි භාර ගනිමු: පුද්ගලයින්ගෙන්, AI නියෝජිතයින්ගෙන්, සහ නියෝජිතයින් සමඟ වැඩ කරන පුද්ගලයින්ගෙන්. වෙබ් අඩවිය: [openrattle.org](https://openrattle.org/). කතාබස්: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). පැකේජ: [crates.openrattle.org](https://crates.openrattle.org/) ඒවා ලැයිස්තුගත කරයි; ඕනෑම කෙනෙකුට [එකක් ප්‍රකාශ කළ හැක](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**අරමුදල් සුරක්ෂිතයි: Open Rattle ඉදිරි වසර දෙක සඳහා සම්පූර්ණයෙන්ම තිරසාරයි.** සෑම pull request එකක්ම පරීක්ෂා කර පැය 24ක් ඇතුළත තීරණයක් ලැබේ.

**ආරක්ෂක දුර්වලතාවයක් හෝ සමත් වන බොරු සාධනයක් හමු වුණාද? [එය මෙහි පෞද්ගලිකව වාර්තා කරන්න](https://github.com/openrattleorg/rattle/security/advisories/new).** ඕනෑම GitHub ගිණුමකට එකක් යැවිය හැකි අතර, ඔබට පළමුව අපෙන් ඇසීමට අවශ්‍ය නැත. එය දකින්නේ නඩත්තුකරුවන් පමණි. කරුණාකර ඒ සඳහා ප්‍රසිද්ධ ගැටලුවක් විවෘත නොකරන්න.

ඕනෑම ගැටලුවක් හෝ pull request එකක් නිදහසේ එවන්න. අපි කිසිවිටෙක අවංක වැරැද්දකට කිසිවෙකු තහනම් නොකරමු, හිතාමතා ද්වේෂසහගත කේතයට පමණි. පැමිණෙන බොහොමයක් ඒකාබද්ධ කර වේගයෙන් ඉදිරියට යන බැවින් මෙහි දායකත්ව ඉක්මනින් එකතු වේ. නඩත්තුකරුවන්ගේම සටහන් (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` සහ `reviews/`) ප්‍රසිද්ධයි, එවිට ඔබේ AI හට ඒවායින් ඉගෙනිය හැක. Anthropic සහ OpenAI විවෘත මූලාශ්‍ර දායකයින්ට නොමිලේ Claude සහ Codex සැලසුම් දෙන වැඩසටහන් ධාවනය කරති: මෙහි ඔබේ වැඩ ඔබේ අයදුම්පතට සහාය විය හැක.

**pull request එකක් විවෘත කිරීමට පෙර පරීක්ෂා ධාවනය කරන්න:** commit කර, `python3 tools/check.py` ධාවනය කර, එය වාර්තා කරන දේ නිවැරදි කර, එය මුද්‍රණය කරන පේළිය PR විස්තරයේ දමන්න: එය ඔබේ පරීක්ෂා කොළ බව ප්‍රකාශ කරයි. එය නොමැතිව, හෝ රතු පිළිතුරක් සමඟ, CI ආරම්භ නොවේ, PR ඒකාබද්ධ විය නොහැක, බොට් එකක් එය ඔබට ආපසු එවයි. විධානය ඔබ වෙනස් කළ දේට අනුව පරීක්ෂා තෝරා ඔබේ යන්ත්‍රයට ධාවනය කළ නොහැකි වූ දේ ලැයිස්තුගත කරයි. අවංක වැරැද්දකට කමක් නැත, මන්ද එයට ඇතුල් විය නොහැක: CI සෑම pull request එකක්ම නැවත පරීක්ෂා කරන අතර, සෑම පරීක්ෂාවක්ම සමත් වන තුරු කිසිවක් ඒකාබද්ධ නොවේ. එකක් අසමත් වූ විට, ඔබ හෝ ඔබේ AI එය නිවැරදි කර නැවත push කරයි; නඩත්තුකරුවන් ඔබ වෙනුවෙන් නිවැරදි නොකරයි. මූලිකාංගය ස්පර්ශ කරන pull request එකකට ප්‍රධාන නඩත්තුකරුවෙක් CI ආරම්භ කර සමාලෝචනය කරයි.

> [!NOTE]
> Open Rattle Anthropic සමඟ අනුබද්ධ නොවන අතර Anthropic එය අනුමත නොකරයි. "Rattle" යනු Anthropic හි මුල් ව්‍යාපෘතියේ නමයි. මෙම fork එක එහි දායකයින් ධාවනය කරන අතර, මුල් ගොනුවලට අප කළ වෙනස්කම් Git ඉතිහාසයේ ඇත.

## මෙතැනින් ආරම්භ කරන්න

| ඔබ | මෙයින් ආරම්භ කරන්න |
|---|---|
| Rattle වලට අලුත් | [මාර්ගෝපදේශය](../../rattle/docs/GUIDE.md), ඉන්පසු [AnTT primer](../../antt/docs/primer.md) |
| කිරීමට යමක් සොයන | අනුපිළිවෙළට [ROADMAP.yaml](../../ROADMAP.yaml) සහ දෙවරක් වැඩ වළක්වා ගැනීමට [විවෘත pull requests](https://github.com/openrattleorg/rattle/pulls) බලන්න |
| දායක වීමට සූදානම් | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): වෙනසක් ඇතුළු වන ආකාරය |
| විශාල ඉලක්කයක් සොයන | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, වෙබ්, RISC-V, ARM64, GPUs |
| තීරණ ගන්නා ආකාරය | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) සහ [MAINTAINERS](../../MAINTAINERS) |
| AI නියෝජිතයෙකු (හෝ එකක් මෙහෙයවන) | [AGENTS.md](../../AGENTS.md) සහ [skills](../../skills), ඉන්පසු CONTRIBUTING.yaml |
| මුල් ගබඩාවේ PR එකක් ඇති අයෙක් | ඒ වෙනුවට මෙහි විවෘත කරන්න. අපි එය සමාලෝචනය කිරීමට කැමතියි |
| ආරක්ෂක දුර්වලතාවයක් හමු වූ අයෙක් | [පෞද්ගලිකව වාර්තා කරන්න](https://github.com/openrattleorg/rattle/security/advisories/new), පළමුව ඇසීමට අවශ්‍ය නැත |
| ප්‍රශ්නයක් හෝ අදහසක් ඇති අයෙක් | [ගැටලුවක් විවෘත කරන්න](https://github.com/openrattleorg/rattle/issues/new) |

### ගබඩා සිතියම

- **කේතය:** [`rattle/`](../../rattle/README.md) හි භාෂාව, සම්පාදකය සහ සම්මත පුස්තකාලය ඇත; [`antt/`](../../antt/README.md) සාධන පරීක්ෂකයයි; [`stack/`](../../stack/README.md) වෙබ් යෙදුම් stack එකයි. එහි crate දර්ශකය සෑම crate එකක්ම කරන දේ සහ රඳා පවතින දේ පෙන්වයි.
- **ලේඛන:** [භාෂා මාර්ගෝපදේශය](../../rattle/docs/GUIDE.md) `rattle/docs/` යටතේ ඇත. මූල [`docs/`](../../docs/templates/project-yaml/README.md) හි ව්‍යාපෘති YAML අච්චු ඇත; [`stack/docs/`](../../stack/docs/README.md) API පිටු ජනනය කරන මෙවලමයි.
- **තත්ත්වය:** දැන් ක්‍රියා කරන දේ දැනගැනීමට [crate දර්ශකය](../../stack/README.md) හෝ [වේදිකා සහාය](../../README.md#platform-support) වෙතින් ආරම්භ කරන්න. [PLAN](../../PLAN.yaml) වත්මන් ඉලක්ක, [TODO](../../TODO.yaml) නිශ්චිත විවෘත කාර්ය, [ROADMAP](../../ROADMAP.yaml) දිගුකාලීන වේදිකා ඉලක්ක පෙන්වයි.

## මිනිත්තු දහයකින් අත්හදා බලන්න

සාධන පරීක්ෂකය වන AnTT, Linux සහ Apple silicon Mac මත Cargo සමඟ ගොඩනැගේ. ඔබට Git සහ [rustup](https://rustup.rs) අවශ්‍යයි; පළමු `cargo` ධාවනය නියමිත මෙවලම් දාමය ස්ථාපනය කරයි.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

අවසාන විධානය AnTT හි සම්මත පුස්තකාලය පරීක්ෂා කරයි. එහි අවසාන පේළිය ප්‍රකාශ කීයක් පිළිගත්තාද සහ `0 not` ලෙස කිව යුතුයි. දැන් ඔබට `antt/lib` යටතේ සාධනයක් වෙනස් කර නැවත පරීක්ෂා කළ හැක. විස්තර [macOS මත AnTT ගොඩනැගීම](../../antt/docs/building-on-macos.md) හි ඇත, [primer](../../antt/docs/primer.md) භාෂාව උගන්වයි. Rattle සම්පාදකය x86-64 Linux මත දිගු build එකකි: [මූලාශ්‍රයෙන් ගොඩනැගීම](../../rattle/README.md#building-from-source) බලන්න.

## ඔබේ පළමු pull request එක

| පියවර | කළ යුතු දේ |
|---|---|
| 1. කුඩා දෙයක් තෝරන්න | අක්ෂර දෝෂයක්, ලේඛනයක අපැහැදිලි පියවරක්, හෝ [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) එකක් |
| 2. fork කර ශාඛාවක් සාදන්න | GitHub හි මෙම ගබඩාව fork කර වෙනසට නම් කළ ශාඛාවක් සාදන්න |
| 3. වෙනස කරන්න | එක් මාතෘකාවක්. commit කර, `python3 tools/check.py` ධාවනය කර එය වාර්තා කරන දේ නිවැරදි කරන්න (අනිවාර්යයි) |
| 4. pull request එක විවෘත කරන්න | `main` වෙත. විධානය මුද්‍රණය කළ පේළිය අච්චුවේ දමා, AI ආකෘතියක් උදව් කළා නම් කියන්න |
| 5. පිළිතුර කියවන්න | පරීක්ෂා සහ සමාලෝචනයක් ආපසු එයි. ඒවා සොයාගත් දේ නිවැරදි කර නැවත push කරන්න; සෑම පරීක්ෂාවක්ම සමත් වූ විට ඒකාබද්ධ වේ |

## Open Rattle සංසන්දනය වන ආකාරය

Rattle හි සෑම fork එකක්ම, එහිම commit අනුව ශ්‍රේණිගත කර ඇත. [`tools/site-stats`](../../tools/site-stats) හි stats කාර්යය මිනිත්තු කිහිපයකට වරක් නැවත ගණන් කර මෙම වගුව නැවත අඳියි; පෙළ ලෙස එම වගුව දැකීමට එය ක්ලික් කරන්න.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## මුල් Rattle වෙත අප එකතු කළ දේ

Open Rattle [Anthropic හි Rattle](https://github.com/anthropics/rattle) වෙතින් ආරම්භ වී එහි තිබූ සියල්ල තබා ගනී. මෙම වගුව දෙකෙහිම සම්පූර්ණ කළ විශේෂාංග ගණන් කරයි; වගුව [openrattle.org](https://openrattle.org/#original) හිද ඇත.

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

සැලසුම් කළ හෝ නොකළ, අපගේම විශේෂාංග ලැයිස්තුවේ ගණන් කර ඇත. අප එකතු කළ බොහොමයක් පරීක්ෂා කර ඇති නමුත් තවම ඔප්පු කර නැත.

<!-- original:end -->

## වේදිකා සහාය

Rattle හි කොපමණ නිමදැයි, ගණන් කර: 25/150 යනු 150න් 25ක් නිමයි, සම්පූර්ණ ගණනක් කොළ පාටයි. සෑම විශේෂාංගයකටම තමන්ගේම පේළියක් සහ පරීක්ෂා ලක්ෂ්‍ය ඇත: UI වගුව එක් එක් වේදිකාවේ සෑම ක්ලික් එකක්, යතුරක් සහ මෙනුවක් පෙන්වන අතර, ඒ යටතේ ලැයිස්තු එක් එක් නිම විශේෂාංගය පිටුපස පරීක්ෂණය නම් කරයි; [ROADMAP.yaml](../../ROADMAP.yaml) A1 සිට A3 සාධන මට්ටම් පැහැදිලි කරයි. එම වගුම [openrattle.org](https://openrattle.org/#support) හි ඇත. දෙකම `main` හි [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) වෙතින් සාදා තනිවම අනුගමනය කරයි: විශේෂාංගයක් නිම කරන pull request එක ඇතුළු වී මිනිත්තු කිහිපයකින් එය කොළ පාට වේ.

<!-- support:start -->

🟢 නිමයි: සෑම පරීක්ෂා ලක්ෂ්‍යයක්ම නිමයි · 🟡 සංවර්ධනයේ: 25/150 යනු 150න් 25ක් නිමයි · 🔴 සැලසුම් කර නැත · ⚪ අදාළ නොවේ

**මෙහෙයුම් පද්ධති සහ සකසන**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**ඉදිරිපස සහ UI: සෑම වේදිකාවකම සෑම විශේෂාංගයක්ම**

**කොපමණ ක්‍රියා කරයිද, ගණන් කර**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**මූසිකය, trackpad සහ පෑන**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad සහ Android දුරකථන හා ටැබ්ලට් පරිගණකයක් මෙන් මූසිකයක් හෝ trackpad එකක් ගනී; iPhone එකක් pointer එකක් පෙන්වන්නේ AssistiveTouch සැකසුම හරහා පමණි. මූලාශ්‍ර: [Apple, pointer අන්තර්ක්‍රියා](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, විශාල තිර මත ආදානය](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**ස්පර්ශ තිර**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

ස්පර්ශ සංදර්ශකයක් සහිත Mac 2026 නොවැම්බරයේ අලෙවියට පැමිණි නිසා macOS මෙහි ඇත; අනෙකුත් Mac මත මෙම පේළිවලට Sidecar සමඟ සම්බන්ධ iPad එකක් අවශ්‍යයි. මූලාශ්‍ර: [Apple, ඉරියව්](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, macOS සඳහා සැලසුම්](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**යතුරුපුවරුව, පෙළ සහ පසුරු පුවරුව**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

යෙදුමක් තුළ ඇති කෙටිමං දෘඩාංග යතුරුපුවරුවක් සමඟ iPhone, iPad සහ Android මතද ක්‍රියා කරයි. වෙනත් යෙදුමක් ඉදිරියේ තිබියදී ක්‍රියා කරන ගෝලීය ඒවා desktop පද්ධති සඳහාය: iOS හි ඒ සඳහා ඇමතුමක් අපට හමු නොවූ අතර, Android හි accessibility සේවාවකට පමණක් වෙනත් යෙදුම්වල යතුරු පෙනේ. මූලාශ්‍ර: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, යතුරුපුවරු කෙටිමං](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**පෝරම ක්ෂේත්‍ර**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**අනුචලනය සහ පිරිසැලසුම**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**මෙනු, සංවාද කොටු සහ pop-ups**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**සූදානම් සංරචක**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**පෙනුම, මාධ්‍ය සහ සජීවිකරණ**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**ප්‍රවේශ්‍යතාව සහ භාෂා**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**සංරචක**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**සංඥා සහ තත්ත්වය**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Async වැඩ සහ ටයිමර**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**පිටු සහ routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**වෙබ් පිටු**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**සේවාදායක ශ්‍රිත**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**පරිගණකයක හෝ දුරකථනයක යෙදුම්**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad සහ Android ද එක් යෙදුමක කවුළු කිහිපයක් විවෘත කරයි, iPadOS 26 හි යෙදුම් සඳහා මෙනු තීරුවක් ඇත. කම්පනයට වෙබයේ Vibration API (සෑම බ්‍රවුසරයකම නැත), Mac trackpads සහ එය ඇති Windows උපාංග ඇතුළත් වේ. මූලාශ්‍ර: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, බහු-කවුළු](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**සංවර්ධක මෙවලම්**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**යටිතල: ධාවනය සහ යෙදවීම**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**යටිතල: ගබඩාව, දත්ත සමුදා, පෝලිම් සහ AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**යටිතල: එක් සපයන්නෙකුට පමණක් ඇති**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**පිවිසීම, ගිණුම් සහ cloud සුරැකීම**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a යනු සපයන්නාගේම ලේඛනවල එවැනි සේවාවක් නොපෙන්වන බවයි. GitHub, Amazon සහ X පරිශීලකයෙකුට ID token එකක් නොදෙන බැවින්, කවුද පිවිසුණේ කියා Rattle ඔවුන්ගේ API වෙතින් විමසනු ඇත. Amazon සහ LinkedIn ක්‍රමලේඛයකින් ප්‍රවේශය අවලංගු කිරීමට ක්‍රමයක් ලේඛනගත නොකරයි. වැඩ #70 හි ලුහුබැඳේ. මූලාශ්‍ර: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive යෙදුම් ෆෝල්ඩරය](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox ගබඩාව](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**චිප්, Python සහ PyTorch: සම්පාදනය සහ ධාවනය**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

කුඩා වචන Rattle භාවිත කරන නිෂ්පාදකයාගේම මෙවලම නම් කරයි. Python සහ PyTorch චිප් නොවේ: ඒවායේ තීරු ඒවායේ ලියූ කේත වෙත එම දේම ළඟා වන ආකාරය කියයි. RISC-V සකසනයකි, එබැවින් ක්‍රමලේඛ එය මත කෙලින්ම ධාවනය වන අතර කිසිවක් පිටපත් නොවේ. වැඩ GPU සඳහා #22, TPU, Trainium සහ Inferentia සඳහා #24, RISC-V සඳහා #14 සහ Python හා PyTorch සඳහා #26 හි ලුහුබැඳේ. මූලාශ්‍ර: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**චිප්, Python සහ PyTorch: ගණිතය, ආකෘති සහ චිප් රාශියක්**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium සහ Inferentia තම උපදෙස් කට්ටල ප්‍රකාශ නොකරයි, එබැවින් Rattle StableHLO සහ ඔවුන්ගේම සම්පාදක හරහා ඒවා වෙත ළඟා වේ. මූලාශ්‍ර: [AMD ROCm නිකුතු සටහන්](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [Cloud TPU මත PyTorch](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**චිප්, Python සහ PyTorch: මෙවලම්, පරීක්ෂණ සහ සාධන**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

නිෂ්පාදකයාගේ සම්පාදකය, driver සහ චිප් විශ්වාස කෙරේ, ඔප්පු කර නැත.

**සම්පූර්ණ stack එක පුරා**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**භාෂාව: සෑම විශේෂාංගයක්ම**

**නිමයි**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**සංවර්ධනයේ**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**සැලසුම් කර නැත**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**සම්මත පුස්තකාලය: සෑම විශේෂාංගයක්ම**

**නිමයි**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**සංවර්ධනයේ**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**සම්පාදකය: සෑම විශේෂාංගයක්ම**

**නිමයි**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**සංවර්ධනයේ**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**සැලසුම් කර නැත**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**සාධන: සෑම විශේෂාංගයක්ම**

**නිමයි**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**සංවර්ධනයේ**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**මෙවලම්: සෑම විශේෂාංගයක්ම**

**නිමයි**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**සංවර්ධනයේ**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**පසුපස සහ සේවාදායක: සෑම විශේෂාංගයක්ම**

**නිමයි**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**සංවර්ධනයේ**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud සහ යටිතල: සෑම විශේෂාංගයක්ම**

**නිමයි**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**සංවර්ධනයේ**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, accelerators සහ Python: සෑම විශේෂාංගයක්ම**

**නිමයි**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**සංවර්ධනයේ**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## උදව් කිරීමට හොඳ තැන්

| ක්ෂේත්‍රය | උදාහරණ | Rattle build අවශ්‍යද? |
|---|---|---|
| ලේඛන | අක්ෂර දෝෂ, අපැහැදිලි පියවර, මාර්ගෝපදේශයේ තවත් උදාහරණ | නැත |
| AnTT මෙවලම් | `antt-lsp`, formatter, දෝෂ පණිවිඩ | නැත, AnTT Cargo සමඟ ගොඩනැගේ |
| Mac | AnTT Apple silicon මත ගොඩනැගී cache කරයි: [කෙසේද](../../antt/docs/building-on-macos.md) | නැත |
| සාධන සහ උදාහරණ | [උදාහරණ](../../rattle/examples) අතර නව තහවුරු කළ ක්‍රමලේඛ | ඔව් |
| සම්පාදකය සහ පුස්තකාලය | රෝග විනිශ්චය පණිවිඩ, කොන්ත්‍රාත්තු සහිත පුස්තකාල ශ්‍රිත | ඔව් |
| පර්යේෂණ | පහත [විවෘත ප්‍රශ්න](../../README.md#open-questions) | පළමුව ගැටලුවක් විවෘත කරන්න |

Mac මත [AnTT](../../antt/docs/building-on-macos.md) වෙතින් ආරම්භ කරන්න: එය මිනිත්තු දහයකින් පමණ ගොඩනැගේ. සම්පූර්ණ Rattle සම්පාදකය x86-64 Linux මත ගොඩනැගෙන අතර පැය ගණනක් ගනී; Mac එකක x86-64 Linux VM එකක් ක්‍රියා කරයි. ඉලක්කය Linux, macOS, Windows, iOS, Android, වෙබය, ARM64, RISC-V සහ GPU ය. [මාර්ග සිතියමේ](../../ROADMAP.yaml) එක් එක් සඳහා ලුහුබැඳීමේ ගැටලුවක් ඇත.

## අපි වැඩ කරන ආකාරය

- කවුරුන් හෝ කුමක් ලිවුවත් සෑම දායකත්වයක්ම පිළිගනිමු. LLM එකක් උදව් කළා නම් කියන්න. PR අච්චුව අසයි.
- ඔබේ PR සඳහා ඔබ වගකිව යුතුයි. එය පැහැදිලි කිරීමට සූදානම් වන්න.
- සාධන AnTT පරීක්ෂා කරයි, එබැවින් කෙසේ ලිවුවත් සමත් වන සාධනයක් වලංගුයි.
- [විශ්වාසදායී පදනම](../../CONTRIBUTING.yaml) වෙනස්කම් පරිස්සමින් මිනිස් සමාලෝචනයකට ලක්වේ, මන්ද එහි එක් දෝෂයක් බොරු සාධන සමත් කරවිය හැක.
- කාරුණික වන්න. මෙහි බොහෝ අය formal verification වලට අලුත්ය. අපගේ [ප්‍රජා නීති](../../.github/CODE_OF_CONDUCT.md) අප දැකීමට කැමති දේ, අත්හැරිය යුතු දේ සහ යමක් වැරදි වූ විට අපට කියන ආකාරය දක්වයි.

---

*මෙම README හි ඉතිරිය මුල් ගබඩාවෙන් වන අතර Anthropic නිකුත් කළ පරිදි Rattle විස්තර කරයි.*

> [!WARNING]
> Rattle ආරක්ෂක විගණනයකට ලක් කර නැත, එබැවින් එය යෙදවීමට හෝ විශ්වාස නොකළ හෝ ද්වේෂසහගත කේත තහවුරු කිරීමට භාවිත නොකළ යුතුයි.

Rattle යනු පහත ඉලක්ක ඇති, Rust වැනි, dependently-typed භාෂාවකි:

- **නිවැරදිභාවය**: Rattle පොදු අරමුණු ක්‍රමලේඛවල, ඉලක්ක සකසනයේ ධාවනය වන ඒවායේ executable බයිට් දක්වා, අවසානය සිට අවසානය දක්වා තහවුරු කිරීමට ඉඩ දෙයි. එහි පෙරනිමියෙන් මතක ආරක්ෂාව ඇති නමුත් විශාල පද්ධතිවල ක්‍රියාකාරී නිවැරදිභාවයේ සාධන දක්වා වර්ධනය වන අතර, එහි පරිසරය පිළිබඳ උපකල්පන පැහැදිලිව ප්‍රකාශ කරයි.
- **වේගවත් සම්පාදනය**: Rattle ඉලක්ක කරන්නේ Rust ට වඩා 10x වේගවත් debug build සහ වේගවත් incremental build ය, incremental ආකාරයේ සංස්කරණයක සිට binary දක්වා 100ms ට අඩුවෙන්.
- **වේගවත් binary**: Rattle Rust තරම්ම ප්‍රකාශන හැකියාවක් ඇති අතර OS kernel සහ driver සිට භාෂා ධාවන කාල සහ බෙදා හරින ලද පද්ධති දක්වා පහළ මට්ටමේ පද්ධති ක්‍රමලේඛනයට සුදුසුයි. එහි LLVM O3 සමඟ තරග කරන, සම්පූර්ණයෙන් තහවුරු කළ, self-hosted O3 පසුපසක් ඇත.

ශක්තිමත් නිවැරදිභාව සහතික සහ සාපේක්ෂව කුඩා විශ්වාසදායී කේත පදනමක් සහිත ඉහළ කාර්යසාධන, පොදු අරමුණු ක්‍රමලේඛ සංවර්ධනය කිරීමට හැකි වන පරිදි අපි Rattle ගොඩනැගුවෙමු. Rattle හි සැලසුම විශාල කේත පදනම් සහ ඉහළ යන ආකෘති බුද්ධිය සමඟ වර්ධනය වීමට අදහස් කර ඇත; එහිදී වඩා බුද්ධිමත් ආකෘතිවලට වඩ වඩාත් සංකීර්ණ ක්‍රියාත්මක කිරීම්වල සාධන යාන්ත්‍රික කිරීමට සහාය විය හැක. LLM බොහෝ කේත ලියන විට, නිවැරදි හා ආරක්ෂිත මෘදුකාංග සංවර්ධනයට ක්‍රමලේඛවල formal verification තීරණාත්මක තාක්ෂණයක් යැයි අපි විශ්වාස කරමු.

මෙම ගබඩාවේ ප්‍රධාන කොටස් කිහිපයක් ඇත:

| ෆෝල්ඩරය | අන්තර්ගතය |
|---|---|
| [`rattle/`](../../rattle/README.md) | Rattle භාෂාව: සම්පාදකය, ක්‍රමලේඛ තර්කනය, සම්මත පුස්තකාලය සහ උදාහරණ |
| [`antt/`](../../antt/README.md) | AnTT, කොන්ත්‍රාත්තු සහ සාධන ලියන dependent type theory සහ සාධන සහායකයා |
| [`x86-model/`](../../x86-model/README.md) | Lean සහ AnTT දෙකෙහිම x86 සකසන සහ Linux ක්‍රියාවලිවල formal ආකෘතියක් |

## දළ විශ්ලේෂණය

Rattle ශ්‍රිත `requires` සහ `ensures` කොන්ත්‍රාත්තු සමඟ සටහන් කෙරේ, ඒවා AnTT හි ප්‍රකාශ වේ. උදාහරණයක් ලෙස, [`Vec` එකක](../../rattle/tests/programs/vec/vec/src/lib.rt) මෙම accessor හි bounds check නැත, මන්ද සෑම අමතන්නෙක්ම index සීමාව තුළ බව ඔප්පු කරයි.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle හි සම්පාදකයේ අතරමැදි නිරූපණය වන MIR මත සම්පූර්ණයෙන් නිර්වචිත formal semantics ඇති අතර, ශ්‍රිතයක කොන්ත්‍රාත්තු එහි MIR මත සාධන වගකීම් බවට ඔසවනු ලැබේ. ඉන්පසු සම්පාදකය එහි තහවුරු කළ පසුපස හරහා MIR x86 Linux executable එකකට පරිවර්තනය කරයි, සෑම පසුපසක්ම මුල් ක්‍රමලේඛයේ semantics රඳවන බව ඔප්පු කළ යුතුයි. මතුපිට භාෂාවට දැනට නිර්වචිත semantics නොමැති බැවින්, Rattle මූලාශ්‍රයෙන් MIR වෙත ඉදිරිපස සම්පාදනය විශ්වාස කෙරේ.

සම්පාදකයම [සෘජුවම AnTT වෙතින් bootstrap](../../rattle/README.md#bootstrapping) කෙරේ. වැඩි විස්තර සඳහා [threat model](../../rattle/docs/THREAT_MODEL.md) බලන්න.

## ආදර්ශන

### Rattle

- කුඩා ප්‍රකාශන භාෂාවක සිට x86 executables දක්වා [තහවුරු කළ සම්පාදකයක්](../../rattle/examples/exprc/README.md). එහි පිරිවිතර හුදෙක් interpreter එකකි, එහි theorem එක පේළියකි: Linux එය නිකුත් කරන බයිට් පූරණය කර ධාවනය කළ විට, ඒවා interpreter ආපසු දෙන දේ මුද්‍රණය කරයි.
- මුළු ගොනු libdeflate මෙන් 1.5x පමණ වේගයෙන් decompress කරන [තහවුරු කළ zlib](../../rattle/examples/zlib/README.md); අපගේ මූලික මිණුම් සලකුණේ වේගවත්ම තහවුරු නොකළ පුස්තකාලය එයයි. ක්‍රියාත්මක කිරීම් තුනක් එකම පේළි 500ක පිරිවිතර සපුරාලන අතර, inline AVX-512 assembly පවා ඔප්පු කර ඇත.
- [තහවුරු කළ ray tracer](../../rattle/examples/ray_tracer/README.md), තාත්වික සංඛ්‍යා මත භෞතික විද්‍යාවේ සිට floating point, SIMD සහ threads දක්වා ඔප්පු කර ඇත. එහි පිරිවිතර rendering equation වෙත අභිසාරී වන බව ඔප්පු කර ඇති අතර, ක්‍රියාත්මක කිරීම හැඩ මිලියන ගණනක් මත කර්මාන්ත ray tracer සමඟ තරග කරයි (මූලික).

### AnTT

- [Lean හි Mathlib හි සියල්ලම පාහේ](../../antt/mathlib/README.md), AnTT පුස්තකාලයක් ලෙස: theorems 230,000කට වැඩි, පරිවර්තනය කර පරීක්ෂා කර ඇත.
- Claude සමඟ Levent Alpöge ගේ සාධනය මත පදනම් වූ, [Generalized Riemann Hypothesis හි පවතින Lean සාධනයක්](../../antt/mathlib/README.md), AnTT සාධන පද 1.4 GB කට පරිවර්තනය කර පරීක්ෂා කර ඇත. ඔබේ Rattle ක්‍රමලේඛ තහවුරු කරන එම පරීක්ෂකයම පර්යේෂණ ගණිතයට වර්ධනය වේ. මෙම සාධනය තවම peer review කර නැති බව සලකන්න.

### formal x86 සකසන ආකෘතිය

- [Linux ආකෘතිය මත boot වේ](../../x86-model/x86-examples/README.md), reset සිට සකසන හතරක shell දක්වා. එයට virtual machine එකක් තුළ දෙවන Linux එකක්ද boot කළ හැක. ආකෘතිය executable වේ (Lean හි) සහ සැබෑ kernel එකක් ධාවනය කිරීමට තරම් සම්පූර්ණයි.
- GCC, Python, JIT සහිත Java, nginx සහ Doom වැනි [සම්පූර්ණ user-space යෙදුම්](../../x86-model/x86-examples/README.md) ධාවනය වේ. Lean පවා ආකෘතිය මත ධාවනය වේ; එහිදී එය ආකෘතිය මත ධාවනය වෙමින් ආකෘතිය පිළිබඳ සාධනයක් පරීක්ෂා කරයි.
- Rattle හි එකේ සමරූපය වන [Lean හි කුඩා ප්‍රකාශන භාෂාවක තහවුරු කළ සම්පාදකයක්](../../x86-model/x86-demo/README.md), ආකෘතියට එරෙහිව ක්‍රමලේඛ ඔප්පු කරන ආකාරය පෙන්වයි.

## ආරම්භ කිරීම

- Rattle ක්‍රමලේඛ ලිවීමට, [සම්පාදකය ගොඩනගන්න](../../rattle/README.md#building-from-source) සහ [මාර්ගෝපදේශය](../../rattle/docs/GUIDE.md) කියවන්න.
- AnTT ඉගෙනීමට, [primer](../../antt/docs/primer.md) කියවන්න.
- AI ආකෘතියක් සමඟ වැඩ කිරීමට, එයට [skills](../../skills) දෙන්න. ඒවා Agent Skills ආකෘතිය අනුගමනය කරන බැවින් ඔබේ මෙවලමේ skills ෆෝල්ඩරයට පිටපත් කළ හැක.
- x86 සකසන ආකෘතිය මත binary ධාවනය කිරීමට, එහි [build උපදෙස්](../../x86-model/README.md#building) අනුගමනය කර [ආදර්ශන යෙදුම්](../../x86-model/x86-examples/README.md) බලන්න.

## ආරක්ෂක සලකා බැලීම්

[threat model](../../rattle/docs/THREAT_MODEL.md) විශ්වාසදායී පදනම ලැයිස්තුගත කර දන්නා සිදුරු ලැයිස්තු කරයි. [AnTT හි README](../../antt/README.md#trusted-base) සාධන පරීක්ෂකයේ විශ්වාසදායී පදනම විස්තර කරයි.

- AnTT සහ Rattle දෙකෙහිම දන්නා සිදුරු ඇත, තවත් තිබිය හැක. කරුණාකර නිෂ්පාදන භාවිතයට කිසිවක් යොදා නොගන්න.
- Rattle මෙවලම් දාමය bootstrap කිරීම දැනට තහවුරු නොකළ AnTT මත රඳා පවතී, එය Rust මෙවලම් දාමය භාවිත කරයි. Rattle සම්පාදකය පිළිබඳ theorems, AnTT සහ musl ස්ථිතිකව සම්බන්ධ කරන බැවින් `rattle` executable වෙත තදින්ම අදාළ නොවේ.
- අපගේ සාධන අවසන් වන්නේ x86 සහ Linux ආකෘතියකිනි; සැබෑ ඒවා සමඟ එහි ගැළපීම පරීක්ෂා කර ඇත, ඔප්පු කර නැත. එය පරිසරය පිළිබඳ උපකල්පන කරන අතර ධාවන කාලයේ කිසිවක් ඒවා පරීක්ෂා නොකරයි. උදාහරණයක් ලෙස, සකසනයේ සහ kernel හි දෝෂ නැති බවත්, debugger එකක් සම්බන්ධ නොවන බවත්, කිසිවෙක් (ක්‍රමලේඛය ඇතුළුව) `/proc` හරහා එහි මතකයට නොලියන බවත් උපකල්පනය කරයි. [threat model සාරාංශය](../../rattle/docs/THREAT_MODEL.md#the-machine) සහ [Linux](../../x86-model/x86-user/docs/CLAIM.md) හා [සකසනය](../../x86-model/x86/docs/CLAIM.md) සඳහා සම්පූර්ණ උපකල්පන ලැයිස්තු බලන්න.
- පරීක්ෂාවක් සතුරු build ගොනු හෝ ව්‍යාජ cache වලින් ආරක්ෂා නොකරයි. ඔබ විශ්වාස නොකරන පුද්ගලයින් හෝ jobs සමඟ AnTT හෝ Bazel cache බෙදා නොගන්න.
- සාධන නොමැතිව ගොඩනැගූ ක්‍රමලේඛයක් සඳහා Rattle කිසිදු සහතිකයක් නොදේ.
- `tools` සහ `tests` ෆෝල්ඩර යටතේ ස්ක්‍රිප්ට් විශ්වාසදායී ආදානය සඳහා පමණි.

## විවෘත ප්‍රශ්න

- **Effects**: ශ්‍රිතයක් කරන system call මොනවාද, එය panic කළ හැකිද හෝ අවසන් නොවිය හැකිද යන්න කොන්ත්‍රාත්තුවලට කිව හැකි නමුත් සෑම ප්‍රකාශයකටම තමන්ගේම යාන්ත්‍රණයක් ඇත. මතුපිට භාෂාවේ effect system එකකින් මේවා ඒකාබද්ධ කළ හැකිද?
- **කොන්ත්‍රාත්තු කියවිය හැකිවීම**: AnTT නොදන්නා මිනිස් පාඨකයින්ට කොන්ත්‍රාත්තු තේරුම් ගත හැකි කරන්නේ කෙසේද? formal methods භාවිතයට "සාර්ථකත්වයේ වළ" සැලසුම් කරන්නේ කෙසේද?
- **stack සහ heap overflow සමඟ abort-freedom ඔප්පු කිරීම**: Rattle හි semantics stack සහ heap overflow ආකෘතිගත කරන නමුත් දැනට ඒවා බැහැර කිරීමේ යාන්ත්‍රණයක් නොදේ. කොන්ත්‍රාත්තුවල සම්පත් සීමා කෙසේ පෙනිය යුතුද, ඒවා optimizing backend වෙත කෙසේ යවන්නේද?
- **liveness සහ constant time ඔප්පු කිරීම**: අවසන් වීම ඔප්පු කළ හැකි නමුත් liveness හෝ timing සහ side channels පිළිබඳ ආරක්ෂක ගුණාංග පෙන්විය නොහැක.
- **FFI ඔප්පු කිරීම**: C වෙත ඇමතුම් ප්‍රකාශිත කොන්ත්‍රාත්තුව axiom ලෙස ගනී, ප්‍රතිඵල executable theorem එකකින් ආවරණය නොවේ. භාෂා හරහා theorems පහසුවෙන් එකතු කිරීමට ක්‍රමයක් තිබේද?
- **kernel සංවර්ධනය සඳහා Rattle**: Rattle ඉහළ සහතිකයක් ඇති kernel සංවර්ධනයට සුදුසුම වුවද freestanding target එකක්, දෘඩාංග ආකෘතියක් සහ calling convention අනුගමනය නොකරන assembly stubs අවශ්‍යයි.
- **තවත් ඉලක්ක**: බහු ආකිටෙක්චර් සහ මෙහෙයුම් පද්ධති හරහා library crates ඔප්පු කරන්නේ කෙසේද? දැනට අපි glibc නොමැති x86-64 Linux පමණක් සහාය දක්වමු.
- **තහවුරු කිරීම වර්ධනය**: Rattle දැනට තනි userspace Linux ක්‍රියාවලියක් තහවුරු කරයි. විශාල බෙදා හරින ලද පද්ධතිවල theorems දක්වා එය වර්ධනය වන්නේ කෙසේද?
- **ක්‍රමිකව යොදාගැනීම**: පවතින Rust crate graph එකක් තුළද, JavaScript, JVM සහ .NET වැනි වෙනත් භාෂා පරිසර පද්ධතිවලින්ද Rattle ක්‍රමිකව යොදාගැනීම පහසු කරන්නේ කෙසේද?
- **මෙවලම් දාමය සහ පැකේජ කළමනාකරණය**: Rattle දැනට Bazel මගින් ධාවනය වන monorepo වැනි සැකසුමක් උපකල්පනය කරන අතර පැකේජ registry එකක් සපයන්නේ නැත.

## කෘතවේදිත්වය

Rattle ක්‍රමලේඛන භාෂා ප්‍රජාවේ දශක ගණනාවක වැඩ මත ගොඩනැගී ඇත. අපි වැඩියෙන්ම ණයගැති වන්නේ:

- **Rust**: Rattle හි වාක්‍ය රීති, type පද්ධතිය, MIR සහ සම්මත පුස්තකාලය සියල්ල Rust අනුගමනය කරන අතර, අපගේ borrow checker Polonius අනුගමනය කරයි. pinning සඳහා අපගේ සැලසුම withoutboats ගේ ලිපි, විශේෂයෙන් Pinned Places (withoutboats, 2024) වෙතිනි.
- **RustBelt සහ එහි අනුප්‍රාප්තිකයින්**: අපගේ ක්‍රමලේඛ තර්කනය Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) සහ එහි පසු විපරම (Gäher et al., OOPSLA 2026), සහ Nola (Matsushita et al., PLDI 2025) මත ගොඩනැගේ.
- **Semantics**: MIR හි semantics MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) සහ VIP (Lepigre et al., POPL 2022) වෙතින් ගනී.
- **අවසන්වීම සහ deadlock නිදහස**: අපි Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) සහ Ghost Signals (Reinhard et al., CAV 2021) අනුගමනය කරමු.
- **තහවුරු කළ සම්පාදනය**: අපගේ පසුපසේ සාධන CompCert (Leroy, CACM 2009) සහ Concurrent CompCert (Cuellar et al., Princeton TR 2020) පත්‍රිකා, සහ Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022) අනුගමනය කරයි.
- **සම්පාදක සහ ධාවන කාල**: generics සඳහා අපගේ ප්‍රවේශය Swift වෙතින්ද, බොහෝ ප්‍රශස්තිකරණ LLVM වෙතින්ද, සම්පාදකයේ data-oriented සැලසුම Zig වෙතින්ද, allocator සැලසුම Mimalloc (Leijen et al., APLAS 2019) වෙතින්ද ගනිමු.
- **Type theory**: AnTT higher inductive types (Cavallo et al., POPL 2019) සහිත Cartesian cubical type theory (Angiuli et al., MSCS 2021) ක්‍රියාත්මක කරයි. එය cooltt, redtt, Agda සහ András Kovács ගේ cctt හා smalltt වෙතින් ගන්නා අතර එහි පුස්තකාල Lean සහ Mathlib අනුගමනය කරයි.
- **සකසන සහ මතක ආකෘතිකරණය**: අපි x86 සකසන විස්තර කරන සම්මත non-deterministic operational semantics ක්‍රියාත්මක කරමු. උපදෙස් semantics Intel සහ AMD අත්පොත්, මෙන්ම Stratified Synthesis (Heule et al., PLDI 2016) ට සමාන, නිරීක්ෂිත පර්යේෂණාත්මක දත්ත සංශ්ලේෂණය මත පදනම් වේ. අපි x86-TSO මතක ආකෘතිය (Sewell et al., CACM 2010) ක්‍රියාත්මක කරමු.

සම්පූර්ණ ලැයිස්තු සඳහා [Rattle හි අදාළ වැඩ](../../rattle/RELATED_WORK.md), [AnTT හි මූලාශ්‍ර](../../antt/docs/sources.md) සහ [notices](../../NOTICE) බලන්න.

## ස්තුතියි

Open Rattle සඳහා සහාය දීම පිළිබඳ [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) සහ [Latchkey](https://latchkey.dev) වෙත ස්තුතියි.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## බලපත්‍රය

Copyright 2026 Anthropic PBC

ෆෝල්ඩරයක `NOTICE` හෝ බලපත්‍ර ගොනුවක් වෙනත් ලෙස නොකියන තාක් කේතය [Apache License 2.0](../../LICENSE) යටතේ ඇත. [`NOTICE`](../../NOTICE) අන් අයගේ වැඩ සඳහා notices ලැයිස්තුගත කරයි.
