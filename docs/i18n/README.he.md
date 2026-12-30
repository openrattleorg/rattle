<div dir="rtl">

# Open Rattle: ה-Rattle הפתוח שאפשר לתרום לו

<!-- intro:start -->
Open Rattle הוא פיצול פתוח של Rattle שמנוהל בידי הקהילה. Rattle היא שפת תכנות דומה ל-Rust שתוכניותיה נושאות הוכחות שנבדקות במכונה.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**נותני חסות:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[הפכו לנותני חסות →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**ברוכים הבאים!** Open Rattle הוא הפיצול הקהילתי הפתוח של [Rattle](https://github.com/anthropics/rattle), שפה דומה ל-Rust מבית Anthropic שתוכניותיה מגיעות עם הוכחות שנבדקות במכונה. המקור הוא תצוגה מקדימה מחקרית שאינה מקבלת תרומות. כאן אנחנו מקבלים: מבני אדם, מסוכני בינה מלאכותית ומאנשים שעובדים עם סוכנים. אתר: [openrattle.org](https://openrattle.org/). צ'אט: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Crates: ב-[crates.openrattle.org](https://crates.openrattle.org/) הרשימה; כל אחד יכול [לפרסם crate משלו](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**ממומן: Open Rattle בר קיימא לחלוטין לשנתיים הקרובות.** כל pull request נסקר ומטופל תוך 24 שעות.

**מצאתם בעיית אבטחה, או הוכחה שגויה שעוברת? [דווחו כאן בפרטיות](https://github.com/openrattleorg/rattle/security/advisories/new).** כל חשבון GitHub יכול, ואין צורך לשאול אותנו קודם. רק המתחזקים רואים את הדיווח. אנא אל תפתחו על כך issue פומבי.

אתם מוזמנים להגיש כל issue או pull request. לעולם לא נחסום אדם על טעות בתום לב, רק על קוד זדוני בכוונה. אנחנו ממזגים את רוב מה שמגיע וזזים מהר, כך שהתרומות מצטברות כאן במהירות. הערות העבודה של המתחזקים (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml`, `reviews/`) פומביות כדי שהבינה המלאכותית שלכם תלמד מהן. ל-Anthropic ול-OpenAI יש תוכניות שנותנות לתורמי קוד פתוח מנויי Claude ו-Codex בחינם: העבודה שלכם כאן יכולה לתמוך בבקשה.

**הריצו את הבדיקות לפני פתיחת pull request:** עשו commit, הריצו `python3 tools/check.py`, תקנו את מה שהוא מדווח והדביקו בתיאור את השורה שהוא מדפיס: היא מצהירה שהבדיקות שלכם עברו. בלי השורה, או עם תוצאה אדומה, ה-CI לא ירוץ, אי אפשר למזג את ה-pull request ובוט מחזיר אותו. הפקודה בוחרת את הבדיקות המתאימות לשינוי ומפרטת מה המחשב שלכם לא הצליח להריץ. טעות בתום לב היא בסדר, כי היא לא תעבור: ה-CI בודק כל pull request מחדש ושום דבר לא ממוזג עד שהכול עובר. אם בדיקה נכשלת, אתם או הבינה המלאכותית שלכם מתקנים ודוחפים שוב; המתחזקים לא יתקנו במקומכם. ב-pull requests שנוגעים בליבה, מתחזק ליבה מתחיל את ה-CI וסוקר אותם.

> [!NOTE]
> Open Rattle אינו קשור ל-Anthropic ואינו מאושר על ידה. "Rattle" הוא שם פרויקט המקור של Anthropic. הפיצול מתוחזק בידי תורמיו, והשינויים שלנו בקובצי המקור נראים בהיסטוריית Git.

## איפה להתחיל

| אתם | התחילו ב |
|---|---|
| חדשים ב-Rattle | [המדריך](../../rattle/docs/GUIDE.md), ואז [הדרכת AnTT](../../antt/docs/primer.md) |
| מחפשים על מה לעבוד | הסדר ב-[ROADMAP.yaml](../../ROADMAP.yaml); נגד כפילות, [pull requests פתוחים](https://github.com/openrattleorg/rattle/pulls) |
| מוכנים לתרום | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): איך שינוי נכנס |
| מחפשים יעד גדול | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, אינטרנט, RISC-V, ARM64, GPU |
| איך מתקבלות החלטות | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) ו-[MAINTAINERS](../../MAINTAINERS) |
| סוכן בינה מלאכותית (או משתמש בו) | [AGENTS.md](../../AGENTS.md) ו-[skills](../../skills), ואז CONTRIBUTING.yaml |
| יש לכם pull request במקור | פתחו אותו כאן. נשמח לסקור |
| מצאתם פגיעות | [דווחו בפרטיות](https://github.com/openrattleorg/rattle/security/advisories/new), בלי לשאול קודם |
| שאלה או רעיון | [פתחו issue](https://github.com/openrattleorg/rattle/issues/new) |

### מפת המאגר

- **קוד:** ב-[`rattle/`](../../rattle/README.md) השפה, המהדר והספרייה התקנית; ב-[`antt/`](../../antt/README.md) בודק ההוכחות; ב-[`stack/`](../../stack/README.md) המחסנית ליישומי אינטרנט. אינדקס ה-crates שלה אומר מה עושה כל crate ובמה הוא תלוי.
- **תיעוד:** [מדריך השפה](../../rattle/docs/GUIDE.md) ב-`rattle/docs/`. [`docs/`](../../docs/templates/project-yaml/README.md) שבשורש מכיל את תבניות ה-YAML של הפרויקט; [`stack/docs/`](../../stack/docs/README.md) הוא מחולל עמודי ה-API.
- **מצב:** למה שעובד היום ראו את [אינדקס ה-crates](../../stack/README.md) או את [התמיכה בפלטפורמות](../../README.md#platform-support). ב-[PLAN](../../PLAN.yaml) המטרות הנוכחיות, ב-[TODO](../../TODO.yaml) העבודה הפתוחה המתוארת, ב-[ROADMAP](../../ROADMAP.yaml) יעדי הפלטפורמות הרחבים.

## נסו בעשר דקות

בודק AnTT נבנה עם Cargo ב-Linux וב-Mac עם Apple silicon. צריך Git ו-[rustup](https://rustup.rs); ההרצה הראשונה של `cargo` מתקינה את שרשרת הכלים הנעוצה.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

הפקודה האחרונה בודקת את הספרייה התקנית של AnTT. השורה האחרונה צריכה לציין את מספר ההצהרות שהתקבלו ו-`0 not`. עכשיו שנו הוכחה ב-`antt/lib` ובדקו שוב. הפרטים ב-[בניית AnTT ב-macOS](../../antt/docs/building-on-macos.md), ו-[ההדרכה](../../antt/docs/primer.md) מלמדת את השפה. בניית מהדר Rattle אורכת יותר, ב-x86-64 Linux: ראו [בנייה מקוד המקור](../../rattle/README.md#building-from-source).

## ה-pull request הראשון שלכם

| צעד | מה עושים |
|---|---|
| 1. בחרו משהו קטן | שגיאת כתיב, צעד מבלבל או [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork וענף | עשו fork ב-GitHub וצרו ענף בשם השינוי |
| 3. בצעו את השינוי | נושא אחד. commit, `python3 tools/check.py`, תיקון (חובה) |
| 4. פתחו pull request | אל `main`. הדביקו את השורה, ציינו את הבינה המלאכותית |
| 5. קראו את התשובה | בדיקות וסקירה. תקנו ודחפו; ממוזג כשהכול עובר |

## Open Rattle בהשוואה

כל הפיצולים של Rattle מדורגים לפי ה-commits שלהם. משימת הסטטיסטיקה ב-[`tools/site-stats`](../../tools/site-stats) סופרת מחדש כל כמה דקות ומציירת את הטבלה; לחצו לאותה טבלה כטקסט.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## מה הוספנו ל-Rattle המקורי

Open Rattle מתחיל מ-[Rattle של Anthropic](https://github.com/anthropics/rattle) ושומר על כל מה שיש בו. הטבלה סופרת את התכונות שהושלמו בשניהם; היא גם ב-[openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

הספירות מכסות את רשימת התכונות שלנו, מתוכננות ולא. רוב מה שנוסף נבדק, טרם הוכח.

<!-- original:end -->

## תמיכה בפלטפורמות

כמה Rattle שלם במספרים: 25/150 פירושו 25 מתוך 150 בוצעו, ושלם לגמרי בירוק. לכל תכונה שורה עם נקודות בדיקה: טבלת הממשק מראה כל לחיצה, מקש ותפריט בכל פלטפורמה, הרשימות שמתחתיה מציינות את הבדיקה שמאחורי כל תכונה שהושלמה, ורמות ההוכחה A1–A3 מוסברות ב-[ROADMAP.yaml](../../ROADMAP.yaml). אותן טבלאות ב-[openrattle.org](https://openrattle.org/#support). שתיהן נבנות מ-[FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) שב-`main` ועוקבות אחריו אוטומטית: תכונה נהפכת לירוקה דקות אחרי שה-pull request שמשלים אותה ממוזג.

<!-- support:start -->

🟢 בוצע: כל הפריטים עברו · 🟡 בתהליך: 25/150 פירושו 25 מתוך 150 בוצעו · 🔴 לא מתוכנן · ⚪ לא רלוונטי

**מערכות הפעלה ומעבדים**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**צד לקוח: כל תכונה בכל פלטפורמה**

**כמה עובד, במספרים**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**עכבר, משטח מגע ועט**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

טלפונים וטאבלטים של Android ו-iPad מקבלים עכבר או משטח מגע כמו מחשב; iPhone מציג סמן רק עם ההגדרה AssistiveTouch. מקורות: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**מסכי מגע**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS מופיע כאן כי מנובמבר 2026 נמכרים מחשבי Mac עם מסך מגע; במחשבי Mac אחרים השורות האלה דורשות iPad מחובר ב-Sidecar. מקורות: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**מקלדת, טקסט ולוח**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

קיצורים בתוך היישום פועלים גם ב-iPhone, iPad ו-Android עם מקלדת פיזית. קיצורים גלובליים, שפועלים כשיישום אחר בחזית, הם למחשבים: לא מצאנו להם קריאה ב-iOS, וב-Android רק שירות נגישות רואה מקשים של יישומים אחרים. מקורות: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**שדות טפסים**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**גלילה ופריסה**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**תפריטים, דו-שיח וחלונות קופצים**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**רכיבים מוכנים**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**מראה, מדיה ותנועה**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**נגישות ושפות**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**רכיבים**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Signals ומצב**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**עבודה אסינכרונית וטיימרים**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**עמודים וניתוב**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**עמודי אינטרנט**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**פונקציות שרת**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**יישומי מחשב וטלפון**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

גם iPad ו-Android פותחים כמה חלונות של יישום אחד, וב-iPadOS 26 יש ליישומים שורת תפריטים. רטט פועל עם Vibration API באינטרנט (לא בכל דפדפן), במשטחי המגע של Mac ובחומרת Windows שתומכת בו. מקורות: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**כלי פיתוח**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**תשתית: הרצה ופריסה**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**תשתית: אחסון, מסדי נתונים, תורים ובינה מלאכותית**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**תשתית: אצל ספק אחד בלבד**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**כניסה, חשבונות ואחסון בענן**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a פירושו שהתיעוד של הספק אינו מזכיר את השירות. GitHub, Amazon ו-X אינם מנפיקים ID token למשתמש, ולכן Rattle שואל את ה-API שלהם מי מחובר. Amazon ו-LinkedIn אינם מתעדים דרך לבטל גישה מתוך תוכנית. העבודה במעקב ב-#70. מקורות: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**שבבים, Python ו-PyTorch: הידור והרצה**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

השורה הקטנה מציינת את כלי היצרן ש-Rattle ישתמש בהם. Python ו-PyTorch אינם שבבים: העמודות שלהם מראות איך אותה עבודה מגיעה משם לקוד. RISC-V הוא מעבד, ולכן תוכניות רצות עליו ישירות ושום דבר לא מועתק אליו. העבודה במעקב ב-#22 ל-GPU, ב-#24 ל-TPU, Trainium ו-Inferentia, ב-#14 ל-RISC-V וב-#26 ל-Python ו-PyTorch. מקורות: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**שבבים, Python ו-PyTorch: מתמטיקה, מודלים ושבבים רבים**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium ו-Inferentia אינם מפרסמים את ערכות ההוראות שלהם, ולכן Rattle מגיע אליהם דרך StableHLO והמהדרים שלהם. מקורות: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**שבבים, Python ו-PyTorch: כלים, בדיקות והוכחות**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

במהדר, בדרייבר ובשבב של היצרן בוטחים, הם אינם מוכחים.

**בכל המערכת האקולוגית**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**שפה: כל התכונות**

**בוצע**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**בתהליך**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**לא מתוכנן**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**ספרייה תקנית: כל התכונות**

**בוצע**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**בתהליך**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**מהדר: כל התכונות**

**בוצע**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**בתהליך**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**לא מתוכנן**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**הוכחות: כל התכונות**

**בוצע**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**בתהליך**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**כלים: כל התכונות**

**בוצע**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**בתהליך**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**צד שרת ושרתים: כל התכונות**

**בוצע**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**בתהליך**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**ענן ותשתית: כל התכונות**

**בוצע**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**בתהליך**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, מאיצים ו-Python: כל התכונות**

**בוצע**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**בתהליך**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## איפה העזרה מועילה ביותר

| תחום | דוגמאות | צריך לבנות את Rattle? |
|---|---|---|
| תיעוד | שגיאות כתיב, צעדים לא ברורים, דוגמאות חדשות | לא |
| כלי AnTT | `antt-lsp`, מעצב קוד, הודעות שגיאה | לא, AnTT נבנה עם Cargo |
| Mac | AnTT נבנה ונשמר במטמון על Apple silicon: [איך](../../antt/docs/building-on-macos.md) | לא |
| הוכחות ודוגמאות | תוכניות מאומתות חדשות ב[דוגמאות](../../rattle/examples) | כן |
| מהדר וספרייה | אבחונים, פונקציות ספרייה עם חוזים | כן |
| מחקר | [הבעיות הפתוחות](../../README.md#open-questions) בהמשך | פתחו קודם issue |

ב-Mac התחילו ב-[AnTT](../../antt/docs/building-on-macos.md): הוא נבנה בכעשר דקות. מהדר Rattle המלא נבנה ב-x86-64 Linux וזה אורך שעות; ב-Mac מספיקה מכונה וירטואלית של x86-64 Linux. המטרה היא Linux, macOS, Windows, iOS, Android, אינטרנט, ARM64, RISC-V ו-GPU. ב[מפת הדרכים](../../ROADMAP.yaml) יש issue מעקב לכל אחד.

## איך אנחנו עובדים

- תרומות מתקבלות בברכה, לא משנה מי או מה כתבו אותן. אם מודל שפה עזר, ציינו זאת. תבנית ה-pull request שואלת.
- אתם אחראים ל-pull request שלכם. היו מוכנים להסביר אותו.
- AnTT מאמת הוכחות, ולכן הוכחה שעוברת נחשבת, איך שלא נכתבה.
- שינויים ב[בסיס המהימן](../../CONTRIBUTING.yaml) נסקרים בקפידה בידי אדם, כי טעות אחת שם מעבירה הוכחות שגויות.
- היו אדיבים. רבים כאן חדשים באימות פורמלי. [כללי ההתנהגות](../../.github/CODE_OF_CONDUCT.md) אומרים את מה אנחנו מקבלים בברכה, ממה להימנע ואיך לספר לנו על בעיה.

---

*שאר הקובץ מגיע מהמקור ומתאר את Rattle כפי ש-Anthropic פרסמה אותו.*

> [!WARNING]
> Rattle לא עבר ביקורת אבטחה ואין להשתמש בו לפריסה או לאימות של קוד לא מהימן או זדוני.

Rattle היא שפה עם טיפוסים תלויים, דומה ל-Rust, ואלה מטרותיה:

- **נכונות**: Rattle מאפשרת אימות מלא של תוכניות כלליות עד לבתים של קובץ ההרצה במעבד היעד. בטיחות זיכרון היא ברירת המחדל, היא מתרחבת להוכחת נכונות פונקציונלית של מערכות גדולות ומפרשת את ההנחות על הסביבה.
- **הידור מהיר**: Rattle מכוונת לבניות ניפוי מהירות פי 10 מ-Rust ולבניות מצטברות מהירות: פחות מ-100ms מעריכה לקובץ הרצה במצב מצטבר.
- **קובצי הרצה מהירים**: Rattle מבטאת כמו Rust ומתאימה לתכנות מערכות ברמה נמוכה, מליבות ודרייברים ועד סביבות ריצה של שפות ומערכות מבוזרות. יש לה backend O3 משלה, מאומת במלואו, שמתחרה ב-LLVM O3.

יצרנו את Rattle כדי לאפשר פיתוח תוכניות כלליות מהירות עם ערבויות נכונות חזקות ובסיס מהימן קטן יחסית. היא תוכננה לגדול עם בסיסי קוד גדולים יותר ומודלים חכמים יותר: מודלים חכמים יותר יעזרו להפוך להוכחות מכניות מימושים מורכבים יותר ויותר. אנו מאמינים שאימות פורמלי הוא טכניקה מרכזית לתוכנה נכונה ובטוחה כשמודלי שפה כותבים את רוב הקוד.

במאגר המרכיבים העיקריים האלה:

| תיקייה | תוכן |
|---|---|
| [`rattle/`](../../rattle/README.md) | שפת Rattle: מהדר, לוגיקת תוכניות, ספרייה תקנית, דוגמאות |
| [`antt/`](../../antt/README.md) | AnTT: תורת טיפוסים תלויים ועוזר הוכחה לחוזים ולהוכחות |
| [`x86-model/`](../../x86-model/README.md) | מודל פורמלי של מעבדי x86 ושל תהליך Linux, ב-Lean וב-AnTT |

## סיור קצר

לפונקציות Rattle חוזים עם `requires` ו-`ensures` שכתובים ב-AnTT. למשל, ב[גישה הזו ל-`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) אין בדיקת גבולות, כי כל קורא מוכיח שהאינדקס בטווח.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

ל-Rattle סמנטיקה פורמלית מוגדרת במלואה ל-MIR, ייצוג הביניים של המהדר, וחוזי הפונקציה הופכים לחובות הוכחה על ה-MIR שלה. אחר כך המהדר מוריד את ה-MIR דרך backends מאומתים לקובץ הרצה של x86 Linux, וכל backend חייב להוכיח שהוא משמר את משמעות תוכנית המקור. לשפת השטח עדיין אין סמנטיקה מוגדרת, ולכן בוטחים בהורדה של מקור Rattle ל-MIR ב-frontend.

המהדר עצמו [עובר bootstrap ישירות מ-AnTT](../../rattle/README.md#bootstrapping). עוד ב[מודל האיומים](../../rattle/docs/THREAT_MODEL.md).

## הדגמות

### Rattle

- [מהדר מאומת](../../rattle/examples/exprc/README.md) של שפת ביטויים קטנה לקובצי הרצה של x86. המפרט שלו הוא רק מפענח והמשפט הוא שורה אחת: כש-Linux טוען ומריץ את בתי הפלט, הם מדפיסים את מה שהמפענח מחזיר.
- [ספריית zlib מאומתת](../../rattle/examples/zlib/README.md) פורסת קבצים שלמים מהר בערך פי 1.5 מ-libdeflate, הספרייה הלא מאומתת המהירה ביותר במדידות המקדמיות שלנו. שלושה מימושים מקיימים מפרט אחד של 500 שורות, ואפילו ה-assembly המשובץ של AVX-512 מוכח.
- [עוקב קרניים מאומת](../../rattle/examples/ray_tracer/README.md) מוכח מהפיזיקה מעל המספרים הממשיים עד לנקודה צפה, SIMD ותהליכונים. המפרט מתכנס באופן מוכח למשוואת הרינדור, והמימוש יכול להשתוות לעוקבי קרניים מסחריים על מיליוני צורות (מקדמי).

### AnTT

- [כמעט כל Mathlib של Lean](../../antt/mathlib/README.md) כספריית AnTT: יותר מ-230,000 משפטים, מתורגמים ובדוקים.
- [הוכחה קיימת ב-Lean של השערת רימן המוכללת](../../antt/mathlib/README.md), על בסיס ההוכחה של Levent Alpöge עם Claude, תורגמה ל-1.4 GB של איברי AnTT ונבדקה. אותו בודק של תוכניות Rattle שלכם מגיע עד למתמטיקה מחקרית. שימו לב: ההוכחה הזו עדיין לא עברה ביקורת עמיתים.

### מודל פורמלי של מעבד x86

- [המודל מאתחל Linux](../../x86-model/x86-examples/README.md), מאיפוס ועד מעטפת על ארבעה מעבדים. הוא יכול לאתחל Linux שני במכונה וירטואלית. המודל בר הרצה (ב-Lean) ושלם דיו להריץ ליבה אמיתית.
- [יישומי משתמש שלמים](../../x86-model/x86-examples/README.md) רצים: GCC, Python, Java עם JIT, nginx ו-Doom. אפילו Lean רץ על המודל ובודק עליו הוכחה על המודל עצמו.
- [מהדר לשפת ביטויים קטנה שאומת ב-Lean](../../x86-model/x86-demo/README.md), תאומו של זה שב-Rattle, מראה איך מוכיחים תוכניות מול המודל.

## צעדים ראשונים

- כדי לכתוב תוכניות Rattle, [בנו את המהדר](../../rattle/README.md#building-from-source) וקראו את [המדריך](../../rattle/docs/GUIDE.md).
- כדי ללמוד AnTT, קראו את [ההדרכה](../../antt/docs/primer.md).
- אם אתם עובדים עם מודל בינה מלאכותית, תנו לו את ה-[skills](../../skills). הם בפורמט Agent Skills, כך שאפשר להעתיק אותם לתיקיית ה-skills של הכלי שלכם.
- כדי להריץ קבצים על מודל מעבד x86, עקבו אחרי [הוראות הבנייה](../../x86-model/README.md#building) וראו את [יישומי ההדגמה](../../x86-model/x86-examples/README.md).

## שיקולי אבטחה

[מודל האיומים](../../rattle/docs/THREAT_MODEL.md) מפרט את הבסיס המהימן ופערים ידועים. הבסיס המהימן של בודק ההוכחות נמצא ב-[README של AnTT](../../antt/README.md#trusted-base).

- גם ל-AnTT וגם ל-Rattle פערים ידועים ואולי יש עוד. אנא אל תשתמשו בהם בייצור.
- ה-bootstrap של שרשרת הכלים של Rattle נשען על AnTT, שטרם אומת ומשתמש בשרשרת הכלים של Rust. משפטים על מהדר Rattle אינם עוברים בקפדנות לקובץ ההרצה `rattle`, כי הוא מקושר סטטית עם AnTT ו-musl.
- ההוכחות שלנו מסתיימות במודל של x86 ו-Linux, שהתאמתו למציאות נבדקה ולא הוכחה. המודל מניח על הסביבה דברים ששום דבר אינו בודק בזמן ריצה. למשל: שהמעבד והליבה חפים מתקלות, שלא מחובר מנפה ושאיש (גם לא התוכנית עצמה) אינו כותב לזיכרון שלה דרך `/proc`. ראו את [תקציר מודל האיומים](../../rattle/docs/THREAT_MODEL.md#the-machine) ואת רשימות ההנחות המלאות על [Linux](../../x86-model/x86-user/docs/CLAIM.md) ועל [המעבד](../../x86-model/x86/docs/CLAIM.md).
- הבדיקה אינה מגינה מפני קובצי בנייה עוינים או מטמון שזויף. אל תשתפו מטמוני AnTT או Bazel עם אנשים או משימות שאינכם בוטחים בהם.
- Rattle אינה מבטיחה דבר לתוכניות שנבנו בלי הוכחות.
- הסקריפטים בתיקיות `tools` ו-`tests` מיועדים לקלט מהימן בלבד.

## בעיות פתוחות

- **אפקטים**: חוזים יכולים לומר אילו קריאות מערכת פונקציה עושה והאם היא עלולה לקרוס או לא להסתיים, אך לכל טענה מנגנון משלה. האם אפשר לאחד אותן במערכת אפקטים בשפת השטח?
- **קריאות החוזים**: איך עושים חוזים מובנים למי שאינו מכיר AnTT? איך בונים «בור של הצלחה» לשימוש בשיטות פורמליות?
- **להוכיח שאין קריסה ממיצוי מחסנית או ערימה**: הסמנטיקה של Rattle ממדלת זאת אך עדיין אינה שוללת זאת. איך ייראו מגבלות משאבים בחוזים ואיך יגיעו ל-backend המייעל?
- **להוכיח חיות וזמן קבוע**: אנחנו יודעים להוכיח סיום, עדיין לא חיות או תכונות אבטחה של תזמון וערוצי צד.
- **הוכחות ל-FFI**: קריאות C מקבלות את החוזה המוצהר כאקסיומה, ושום משפט אינו מכסה את הקובץ הסופי. האם אפשר לקשר בקלות משפטים משפות שונות?
- **Rattle לפיתוח ליבות**: Rattle אידיאלית לליבות בביטחון גבוה, אך לשם כך נדרשים יעד עצמאי, מודל חומרה וקטעי assembly מחוץ למוסכמת הקריאה.
- **יעדים נוספים**: איך מוכיחים crates של ספרייה לארכיטקטורות ומערכות הפעלה שונות? כיום נתמך רק x86-64 Linux בלי glibc.
- **להגדיל את האימות**: היום Rattle מאמתת תהליך משתמש אחד ב-Linux. איך מגיעים למשפטים על מערכות מבוזרות גדולות?
- **אימוץ הדרגתי**: איך מקלים לאמץ את Rattle צעד אחר צעד בגרף ה-crates הקיים של Rust ומתוך עולמות כמו JavaScript, JVM ו-.NET?
- **כלים וחבילות**: Rattle עדיין מניחה monorepo בניהול Bazel ואין לה מרשם חבילות.

## הכרת תודה

Rattle נבנית על עשרות שנות עבודה של קהילת שפות התכנות. יותר מכול אנו חבים ל:

- **Rust**: התחביר, מערכת הטיפוסים, ה-MIR והספרייה התקנית של Rattle הולכים בעקבות Rust, ובדיקת ההשאלה בעקבות Polonius. עיצוב ה-pinning מגיע מכתביו של withoutboats, בעיקר Pinned Places (withoutboats, 2024).
- **RustBelt והמשכיו**: לוגיקת התוכניות שלנו נבנית על Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024), ההמשך שלו (Gäher et al., OOPSLA 2026) ו-Nola (Matsushita et al., PLDI 2025).
- **סמנטיקה**: סמנטיקת ה-MIR נשענת על MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) ו-VIP (Lepigre et al., POPL 2022).
- **סיום וחופש מקיפאון**: אנו הולכים בעקבות Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) ו-Ghost Signals (Reinhard et al., CAV 2021).
- **הידור מאומת**: הוכחות ה-backend שלנו הולכות בעקבות המאמרים על CompCert (Leroy, CACM 2009) ו-Concurrent CompCert (Cuellar et al., Princeton TR 2020), ו-Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **מהדרים וסביבות ריצה**: לקחנו את סגנון הגנריקה מ-Swift, אופטימיזציות רבות מ-LLVM, את עיצוב המהדר מונחה הנתונים מ-Zig ואת עיצוב המקצה מ-Mimalloc (Leijen et al., APLAS 2019).
- **תורת טיפוסים**: AnTT מממשת תורת טיפוסים קובייתית קרטזית (Angiuli et al., MSCS 2021) עם טיפוסים אינדוקטיביים גבוהים (Cavallo et al., POPL 2019). היא נשענת על cooltt, redtt, Agda, cctt ו-smalltt של András Kovács, והספריות שלה הולכות בעקבות Lean ו-Mathlib.
- **מידול מעבד וזיכרון**: אנו מממשים את הסמנטיקה התפעולית הלא דטרמיניסטית המקובלת של מעבדי x86. סמנטיקת ההוראות נשענת על מדריכי Intel ו-AMD ועל סינתזה של נתוני ניסוי שנצפו, בדומה ל-Stratified Synthesis (Heule et al., PLDI 2016). מודל הזיכרון הוא x86-TSO (Sewell et al., CACM 2010).

רשימות מלאות: [עבודות קשורות של Rattle](../../rattle/RELATED_WORK.md), [מקורות של AnTT](../../antt/docs/sources.md) ו-[notices](../../NOTICE).

## תודה

תודה ל-[GitHub](https://github.com), ל-[CodeRabbit](https://www.coderabbit.ai) ול-[Latchkey](https://latchkey.dev) על התמיכה ב-Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## רישיון

Copyright 2026 Anthropic PBC

הקוד ברישיון [Apache License 2.0](../../LICENSE), אלא אם קובץ `NOTICE` או רישיון של תיקייה אומרים אחרת. [`NOTICE`](../../NOTICE) מתעד את ההודעות על עבודה של אחרים.

</div>
