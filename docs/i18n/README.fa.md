<div dir="rtl">

# Open Rattle: همان Rattle باز که می‌توانید در آن مشارکت کنید

<!-- intro:start -->
Open Rattle انشعاب باز Rattle است که جامعه اداره‌اش می‌کند. Rattle زبان برنامه‌نویسی شبیه Rust است که برنامه‌هایش اثبات‌های بررسی‌شده توسط ماشین دارند.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**حامیان:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[حامی شوید →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**خوش آمدید!** Open Rattle انشعاب باز و مردمی [Rattle](https://github.com/anthropics/rattle) است، زبان شبیه Rust از Anthropic که برنامه‌هایش همراه اثبات‌های بررسی‌شده توسط ماشین‌اند. اصلِ آن پیش‌نمایشی پژوهشی است که مشارکت نمی‌پذیرد. ما اینجا می‌پذیریم: از انسان‌ها، از عامل‌های هوش مصنوعی و از کسانی که با عامل‌ها کار می‌کنند. وب‌گاه: [openrattle.org](https://openrattle.org/). گفتگو: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Crateها: [crates.openrattle.org](https://crates.openrattle.org/) فهرستشان می‌کند؛ هر کسی می‌تواند [crate خودش را منتشر کند](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**تأمین بودجه‌شده: Open Rattle برای دو سال آینده کاملاً پایدار است.** هر pull request ظرف ۲۴ ساعت بازبینی و رسیدگی می‌شود.

**مشکل امنیتی یافته‌اید، یا اثبات نادرستی که قبول می‌شود؟ [محرمانه همین‌جا گزارش دهید](https://github.com/openrattleorg/rattle/security/advisories/new).** هر حساب GitHub می‌تواند این کار را بکند و لازم نیست اول از ما بپرسید. گزارش را فقط نگه‌دارندگان می‌بینند. لطفاً برایش issue همگانی باز نکنید.

هر issue یا pull requestی را راحت بفرستید. هیچ‌کس را برای اشتباه صادقانه محروم نمی‌کنیم، فقط برای کد عمداً مخرب. بیشتر چیزهایی را که می‌رسد ادغام می‌کنیم و سریع پیش می‌رویم، پس مشارکت‌ها اینجا زود جمع می‌شوند. یادداشت‌های کاری نگه‌دارندگان (`MISTAKES.yaml`، `TODO.yaml`، `OPTIMIZE.yaml`، `reviews/`) همگانی‌اند تا هوش مصنوعی‌تان از آنها بیاموزد. Anthropic و OpenAI برنامه‌هایی دارند که به مشارکت‌کنندگان متن‌باز اشتراک رایگان Claude و Codex می‌دهند: کارتان اینجا می‌تواند پشتوانه درخواستتان باشد.

**پیش از باز کردن pull request بررسی‌ها را اجرا کنید:** commit کنید، `python3 tools/check.py` را اجرا کنید، آنچه گزارش می‌کند را درست کنید و خط چاپ‌شده را در توضیحات بچسبانید: آن خط اعلام می‌کند بررسی‌هایتان قبول شده‌اند. بدون آن خط، یا با نتیجه قرمز، CI اجرا نمی‌شود، pull request ادغام‌شدنی نیست و ربات آن را برمی‌گرداند. دستور بررسی‌های متناسب با تغییرتان را برمی‌گزیند و آنچه دستگاهتان نتوانست اجرا کند را فهرست می‌کند. اشتباه صادقانه اشکالی ندارد چون رد نمی‌شود: CI هر pull request را دوباره بررسی می‌کند و تا همه قبول نشوند چیزی ادغام نمی‌شود. اگر بررسی‌ای شکست خورد، شما یا هوش مصنوعی‌تان درستش می‌کنید و دوباره push می‌کنید؛ نگه‌دارندگان به جای شما درستش نمی‌کنند. برای pull requestهایی که به هسته دست می‌زنند، نگه‌دارنده هسته CI را آغاز و آنها را بازبینی می‌کند.

> [!NOTE]
> Open Rattle وابسته به Anthropic یا مورد تأیید آن نیست. "Rattle" نام پروژه بالادستی Anthropic است. انشعاب را مشارکت‌کنندگانش نگه می‌دارند و تغییرهای ما در فایل‌های بالادست در تاریخچه Git دیده می‌شوند.

## از کجا آغاز کنیم

| شما | آغاز از |
|---|---|
| تازه‌کار در Rattle | [راهنما](../../rattle/docs/GUIDE.md)، سپس [آموزش AnTT](../../antt/docs/primer.md) |
| دنبال کاری برای انجام | ترتیب [ROADMAP.yaml](../../ROADMAP.yaml)؛ برای پرهیز از دوباره‌کاری، [pull requestهای باز](https://github.com/openrattleorg/rattle/pulls) |
| آماده مشارکت | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): تغییر چگونه وارد می‌شود |
| دنبال هدفی بزرگ | [ROADMAP.yaml](../../ROADMAP.yaml): Windows، macOS، iOS، Android، وب، RISC-V، ARM64، GPU |
| تصمیم‌ها چگونه گرفته می‌شوند | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) و [MAINTAINERS](../../MAINTAINERS) |
| عامل هوش مصنوعی (یا کاربرش) | [AGENTS.md](../../AGENTS.md) و [skills](../../skills)، سپس CONTRIBUTING.yaml |
| pull requestی در بالادست دارید | همین‌جا بازش کنید. با خوشحالی بازبینی می‌کنیم |
| آسیب‌پذیری یافته‌اید | [محرمانه گزارش دهید](https://github.com/openrattleorg/rattle/security/advisories/new)، بی‌آنکه اول بپرسید |
| پرسش یا ایده دارید | [یک issue باز کنید](https://github.com/openrattleorg/rattle/issues/new) |

### نقشه مخزن

- **کد:** [`rattle/`](../../rattle/README.md) زبان، کامپایلر و کتابخانه استاندارد را دارد؛ [`antt/`](../../antt/README.md) بررسی‌کننده اثبات را؛ [`stack/`](../../stack/README.md) پشته برنامه‌های وب را. فهرست crateهای آن می‌گوید هر crate چه می‌کند و به چه وابسته است.
- **مستندات:** [راهنمای زبان](../../rattle/docs/GUIDE.md) در `rattle/docs/` است. [`docs/`](../../docs/templates/project-yaml/README.md) در ریشه قالب‌های YAML پروژه را دارد؛ [`stack/docs/`](../../stack/docs/README.md) سازنده صفحه‌های API است.
- **وضعیت:** برای آنچه امروز کار می‌کند [فهرست crateها](../../stack/README.md) یا [پشتیبانی سکوها](../../README.md#platform-support) را ببینید. [PLAN](../../PLAN.yaml) هدف‌های کنونی، [TODO](../../TODO.yaml) کارهای بازِ شرح‌داده‌شده و [ROADMAP](../../ROADMAP.yaml) هدف‌های بزرگ‌تر سکوها را دارد.

## در ده دقیقه بیازمایید

بررسی‌کننده AnTT با Cargo روی Linux و روی Mac با Apple silicon ساخته می‌شود. به Git و [rustup](https://rustup.rs) نیاز دارید؛ نخستین اجرای `cargo` ابزارزنجیر تعیین‌شده را نصب می‌کند.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

دستور آخر کتابخانه استاندارد AnTT را بررسی می‌کند. خط پایانی باید شمار اعلان‌های پذیرفته‌شده و `0 not` را بگوید. اکنون اثباتی را در `antt/lib` تغییر دهید و دوباره بررسی کنید. جزئیات در [ساختن AnTT روی macOS](../../antt/docs/building-on-macos.md) است و [آموزش](../../antt/docs/primer.md) زبان را یاد می‌دهد. ساختن کامپایلر Rattle روی x86-64 Linux بیشتر طول می‌کشد: [ساخت از کد منبع](../../rattle/README.md#building-from-source) را ببینید.

## نخستین pull request شما

| گام | چه می‌کنید |
|---|---|
| ۱. چیز کوچکی برگزینید | غلط املایی، گام گیج‌کننده یا [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| ۲. Fork و شاخه | در GitHub fork کنید و شاخه‌ای به نام تغییر بسازید |
| ۳. تغییر را انجام دهید | یک موضوع. commit، `python3 tools/check.py`، رفع (الزامی) |
| ۴. pull request باز کنید | به `main`. خط چاپ‌شده را بچسبانید و هوش مصنوعی را نام ببرید |
| ۵. پاسخ را بخوانید | بررسی و بازبینی. رفع و push؛ با قبولی همه ادغام می‌شود |

## مقایسه Open Rattle

همه انشعاب‌های Rattle بر پایه commitهای خودشان. کار آمار در [`tools/site-stats`](../../tools/site-stats) هر چند دقیقه دوباره می‌شمارد و این جدول را می‌کشد؛ برای همان جدول به صورت متن کلیک کنید.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## آنچه به Rattle اصلی افزوده‌ایم

Open Rattle از [Rattle متعلق به Anthropic](https://github.com/anthropics/rattle) آغاز می‌شود و همه چیزش را نگه می‌دارد. جدول قابلیت‌های تکمیل‌شده در هر دو را می‌شمارد؛ در [openrattle.org](https://openrattle.org/#original) هم هست.

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

شمارش‌ها فهرست قابلیت ما را پوشش می‌دهند، برنامه‌ریزی‌شده و نشده. بیشترِ افزوده‌ها آزموده شده‌اند، هنوز اثبات نشده‌اند.

<!-- original:end -->

## پشتیبانی سکوها

میزان کامل بودن Rattle به عدد: 25/150 یعنی ۲۵ از ۱۵۰ انجام شده و تکمیل کامل سبز است. هر قابلیت ردیفی با موارد وارسی دارد: جدول رابط کاربری هر کلیک، کلید و منو را روی هر سکو نشان می‌دهد، فهرست‌های زیر آن آزمون پشت هر قابلیت تکمیل‌شده را نام می‌برند و سطح‌های اثبات A1–A3 در [ROADMAP.yaml](../../ROADMAP.yaml) توضیح داده شده‌اند. همین جدول‌ها در [openrattle.org](https://openrattle.org/#support) هستند. هر دو از [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) روی `main` ساخته می‌شوند و خودکار از آن پیروی می‌کنند: قابلیت چند دقیقه پس از ادغام pull request تکمیل‌کننده‌اش سبز می‌شود.

<!-- support:start -->

🟢 انجام‌شده: همه موارد قبول · 🟡 در حال انجام: 25/150 یعنی ۲۵ از ۱۵۰ انجام شده · 🔴 برنامه‌ریزی‌نشده · ⚪ بی‌ربط

**سیستم‌عامل‌ها و پردازنده‌ها**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**فرانت‌اند: هر قابلیت روی هر سکو**

**چقدر کار می‌کند، به عدد**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**موشواره، لمسی و قلم**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

گوشی‌ها و تبلت‌های Android و iPad مانند رایانه موشواره یا صفحه لمسی می‌پذیرند؛ iPhone تنها با تنظیم AssistiveTouch نشانگر نشان می‌دهد. منابع: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions)، [Apple, iPhone pointers](https://support.apple.com/en-us/111775)، [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**صفحه‌های لمسی**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS اینجا فهرست شده چون از نوامبر ۲۰۲۶ Macهای صفحه‌لمسی فروخته می‌شوند؛ روی Macهای دیگر این ردیف‌ها به iPad متصل با Sidecar نیاز دارند. منابع: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures)، [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**صفحه‌کلید، متن و بریده‌دان**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

میان‌برهای درون‌برنامه روی iPhone، iPad و Android با صفحه‌کلید سخت‌افزاری هم کار می‌کنند. میان‌برهای سراسری که هنگام جلو بودن برنامه دیگر عمل می‌کنند ویژه رایانه‌اند: فراخوانی iOS برایشان نیافتیم و در Android تنها سرویس دسترس‌پذیری کلیدهای برنامه‌های دیگر را می‌بیند. منابع: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand)، [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands)، [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService)، [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey)، [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**فیلدهای فرم**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**پیمایش و چیدمان**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**منوها، گفتگوها و پنجره‌های بازشو**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**اجزای آماده**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**ظاهر، رسانه و حرکت**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**دسترس‌پذیری و زبان‌ها**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**مؤلفه‌ها**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**سیگنال‌ها و وضعیت**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**کار ناهمگام و زمان‌سنج‌ها**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**صفحه‌ها و مسیریابی**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**صفحه‌های وب**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**تابع‌های سرور**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**برنامه‌های رایانه و گوشی**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad و Android هم چند پنجره از یک برنامه باز می‌کنند و در iPadOS 26 برنامه‌ها نوار منو دارند. لرزش با Vibration API در وب (نه در همه مرورگرها)، روی صفحه لمسی Mac و روی سخت‌افزار پشتیبان Windows کار می‌کند. منابع: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction)، [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem)، [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode)، [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API)، [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager)، [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**ابزارهای توسعه**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**زیرساخت: اجرا و استقرار**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**زیرساخت: ذخیره‌سازی، پایگاه داده، صف و هوش مصنوعی**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**زیرساخت: تنها نزد یک ارائه‌دهنده**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**ورود، حساب‌ها و ذخیره ابری**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a یعنی مستندات ارائه‌دهنده نامی از آن خدمت نمی‌برد. GitHub، Amazon و X توکن هویت (ID token) برای کاربر صادر نمی‌کنند، پس Rattle از API آنها می‌پرسد چه کسی وارد شده. Amazon و LinkedIn راهی برای لغو دسترسی از درون برنامه مستند نکرده‌اند. کار در #70 پیگیری می‌شود. منابع: [Google](https://developers.google.com/identity/openid-connect/openid-connect)، [Apple](https://developer.apple.com/documentation/signinwithapplerestapi)، [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc)، [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps)، [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html)، [Steam](https://partner.steamgames.com/doc/features/auth)، [Play Games saves](https://developer.android.com/games/pgs/savedgames)، [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account)، [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder)، [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage)، [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**تراشه‌ها، Python و PyTorch: کامپایل و اجرا**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

خط کوچک ابزارهای سازنده را که Rattle به کار خواهد برد نام می‌برد. Python و PyTorch تراشه نیستند: ستون‌هایشان نشان می‌دهد همان کار از آنجا چگونه به کد می‌رسد. RISC-V پردازنده است، پس برنامه‌ها مستقیم رویش اجرا می‌شوند و چیزی به آن کپی نمی‌شود. کار برای GPU در #22، برای TPU، Trainium و Inferentia در #24، برای RISC-V در #14 و برای Python و PyTorch در #26 پیگیری می‌شود. منابع: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html)، [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html)، [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events)، [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**تراشه‌ها، Python و PyTorch: ریاضی، مدل‌ها و تراشه‌های پرشمار**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU، Trainium و Inferentia مجموعه دستور خود را منتشر نمی‌کنند، پس Rattle از راه StableHLO و کامپایلرهایشان به آنها می‌رسد. منابع: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html)، [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html)، [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html)، [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**تراشه‌ها، Python و PyTorch: ابزارها، آزمون‌ها و اثبات‌ها**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

به کامپایلر، راه‌انداز و تراشه سازنده اعتماد می‌شود، اثبات نشده‌اند.

**در سراسر زیست‌بوم**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**زبان: همه قابلیت‌ها**

**انجام‌شده**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**در حال انجام**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**برنامه‌ریزی‌نشده**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**کتابخانه استاندارد: همه قابلیت‌ها**

**انجام‌شده**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**در حال انجام**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**کامپایلر: همه قابلیت‌ها**

**انجام‌شده**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**در حال انجام**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**برنامه‌ریزی‌نشده**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**اثبات‌ها: همه قابلیت‌ها**

**انجام‌شده**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**در حال انجام**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**ابزارها: همه قابلیت‌ها**

**انجام‌شده**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**در حال انجام**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**بک‌اند و سرورها: همه قابلیت‌ها**

**انجام‌شده**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**در حال انجام**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**ابر و زیرساخت: همه قابلیت‌ها**

**انجام‌شده**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**در حال انجام**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU، شتاب‌دهنده‌ها و Python: همه قابلیت‌ها**

**انجام‌شده**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**در حال انجام**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## کمک کجا بیش از همه به کار می‌آید

| حوزه | نمونه‌ها | ساخت Rattle لازم است؟ |
|---|---|---|
| مستندات | غلط‌ها، گام‌های نامشخص، نمونه‌های تازه | خیر |
| ابزارهای AnTT | `antt-lsp`، قالب‌بند، پیام‌های خطا | خیر، AnTT با Cargo ساخته می‌شود |
| Mac | AnTT روی Apple silicon ساخته و نهان می‌شود: [چگونه](../../antt/docs/building-on-macos.md) | خیر |
| اثبات‌ها و نمونه‌ها | برنامه‌های درستی‌سنجی‌شده تازه در [نمونه‌ها](../../rattle/examples) | بله |
| کامپایلر و کتابخانه | پیام‌های تشخیصی، تابع‌های کتابخانه با قرارداد | بله |
| پژوهش | [مسئله‌های باز](../../README.md#open-questions) در پایین | اول issue باز کنید |

روی Mac با [AnTT](../../antt/docs/building-on-macos.md) آغاز کنید: در حدود ده دقیقه ساخته می‌شود. کامپایلر کامل Rattle روی x86-64 Linux ساخته می‌شود و ساعت‌ها طول می‌کشد؛ روی Mac یک ماشین مجازی x86-64 Linux کافی است. هدف Linux، macOS، Windows، iOS، Android، وب، ARM64، RISC-V و GPU است. [نقشه راه](../../ROADMAP.yaml) برای هر کدام یک issue پیگیری دارد.

## چگونه کار می‌کنیم

- از مشارکت استقبال می‌شود، هر کس یا هر چیز نوشته باشدش. اگر مدل زبانی کمک کرد بگویید. قالب pull request می‌پرسد.
- مسئول pull request خود شمایید. آماده توضیح دادنش باشید.
- AnTT اثبات‌ها را درستی‌سنجی می‌کند، پس اثباتی که قبول شود پذیرفته است، هرگونه که نوشته شده باشد.
- تغییرهای [پایه مورد اعتماد](../../CONTRIBUTING.yaml) را انسان با دقت بازبینی می‌کند، زیرا یک خطا در آنجا اثبات‌های نادرست را عبور می‌دهد.
- مهربان باشید. بسیاری اینجا در درستی‌سنجی صوری تازه‌کارند. [آیین رفتار](../../.github/CODE_OF_CONDUCT.md) می‌گوید از چه استقبال می‌کنیم، از چه بپرهیزید و مشکل را چگونه به ما بگویید.

---

*باقی این فایل از بالادست می‌آید و Rattle را چنان‌که Anthropic منتشرش کرد شرح می‌دهد.*

> [!WARNING]
> Rattle ممیزی امنیتی نشده و نباید برای استقرار یا درستی‌سنجی کد نامطمئن یا مخرب به کار رود.

Rattle زبانی شبیه Rust با نوع‌های وابسته و این هدف‌هاست:

- **درستی**: Rattle درستی‌سنجی کامل برنامه‌های همه‌منظوره را تا بایت‌های فایل اجرایی روی پردازنده هدف ممکن می‌کند. ایمنی حافظه را به‌طور پیش‌فرض دارد، تا اثبات درستی کارکردی سیستم‌های بزرگ مقیاس می‌پذیرد و فرض‌های محیطی را آشکار می‌کند.
- **کامپایل سریع**: Rattle ساخت اشکال‌زدایی ۱۰ برابر سریع‌تر از Rust و ساخت افزایشی سریع را هدف دارد: کمتر از ۱۰۰ میلی‌ثانیه از ویرایش تا فایل اجرایی در حالت افزایشی.
- **فایل‌های اجرایی سریع**: Rattle به اندازه Rust بیانگر و مناسب برنامه‌نویسی سیستمی سطح پایین است، از هسته و راه‌انداز تا محیط اجرای زبان‌ها و سیستم‌های توزیع‌شده. بک‌اند O3 کاملاً درستی‌سنجی‌شده خود را دارد که با LLVM O3 رقابت‌پذیر است.

Rattle را ساختیم تا بتوان برنامه‌های سریع همه‌منظوره را با تضمین‌های قوی درستی و پایه مورد اعتمادی نسبتاً کوچک ساخت. طراحی شده تا با پایگاه‌های کد بزرگ‌تر و مدل‌های هوشمندتر مقیاس یابد: مدل‌های هوشمندتر به ماشینی کردن اثبات پیاده‌سازی‌های پیچیده‌تر کمک می‌کنند. ما باور داریم درستی‌سنجی صوری فناوری بنیادین برای نرم‌افزار درست و امن است وقتی مدل‌های زبانی بیشتر کد را می‌نویسند.

مخزن این بخش‌های اصلی را دارد:

| پوشه | محتوا |
|---|---|
| [`rattle/`](../../rattle/README.md) | زبان Rattle: کامپایلر، منطق برنامه، کتابخانه استاندارد، نمونه‌ها |
| [`antt/`](../../antt/README.md) | AnTT: نظریه نوع وابسته و دستیار اثبات برای قراردادها و اثبات‌ها |
| [`x86-model/`](../../x86-model/README.md) | مدل صوری پردازنده x86 و فرایند Linux، در Lean و AnTT |

## گشتی کوتاه

تابع‌های Rattle قراردادهایی با `requires` و `ensures` دارند که در AnTT نوشته می‌شوند. برای نمونه، [این دسترس‌دهنده `Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) بررسی مرز ندارد، چون هر فراخواننده اثبات می‌کند اندیس در محدوده است.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle برای MIR، نمایش میانی کامپایلر، معناشناسی صوری کاملاً تعریف‌شده‌ای دارد و قراردادهای تابع به تعهدهای اثبات روی MIR آن بدل می‌شوند. سپس کامپایلر از راه بک‌اندهای درستی‌سنجی‌شده MIR را به فایل اجرایی x86 Linux پایین می‌آورد و هر بک‌اند باید حفظ معنای برنامه منبع را اثبات کند. زبان سطحی هنوز معناشناسی تعریف‌شده ندارد، پس به پایین‌آوری منبع Rattle به MIR در فرانت‌اند اعتماد می‌شود.

خود کامپایلر [مستقیم از AnTT راه‌اندازی می‌شود](../../rattle/README.md#bootstrapping). در [مدل تهدید](../../rattle/docs/THREAT_MODEL.md) بیشتر بخوانید.

## نمایش‌ها

### Rattle

- یک [کامپایلر درستی‌سنجی‌شده](../../rattle/examples/exprc/README.md) از زبان کوچک عبارت‌ها به فایل اجرایی x86. مشخصه‌اش تنها یک مفسر است و قضیه یک خط: وقتی Linux بایت‌های خروجی را بارگذاری و اجرا کند، همان چیزی را چاپ می‌کنند که مفسر برمی‌گرداند.
- یک [کتابخانه zlib درستی‌سنجی‌شده](../../rattle/examples/zlib/README.md) فایل‌های کامل را حدود ۱٫۵ برابر سریع‌تر از libdeflate، سریع‌ترین کتابخانه درستی‌سنجی‌نشده در سنجش‌های مقدماتی ما، باز می‌کند. سه پیاده‌سازی یک مشخصه ۵۰۰ خطی را برآورده می‌کنند و حتی اسمبلی درون‌خطی AVX-512 اثبات شده است.
- یک [پرتویاب درستی‌سنجی‌شده](../../rattle/examples/ray_tracer/README.md) از فیزیک روی اعداد حقیقی تا ممیز شناور، SIMD و رشته‌ها اثبات شده. مشخصه به‌طور اثبات‌شده به معادله رندر همگرا می‌شود و پیاده‌سازی می‌تواند روی میلیون‌ها شکل پا به پای پرتویاب‌های تولیدی برود (مقدماتی).

### AnTT

- [تقریباً همه Mathlib متعلق به Lean](../../antt/mathlib/README.md) به صورت کتابخانه AnTT: بیش از ۲۳۰٬۰۰۰ قضیه، ترجمه و بررسی‌شده.
- یک [اثبات موجود Lean از فرضیه ریمان تعمیم‌یافته](../../antt/mathlib/README.md)، بر پایه اثبات Levent Alpöge با Claude، به ۱٫۴ گیگابایت جمله AnTT ترجمه و بررسی شده است. همان بررسی‌کننده برنامه‌های Rattle شما تا ریاضیات پژوهشی می‌رسد. توجه: این اثبات هنوز داوری همتا نشده است.

### مدلی صوری از پردازنده x86

- [مدل، Linux را بوت می‌کند](../../x86-model/x86-examples/README.md)، از بازنشانی تا پوسته روی چهار CPU. می‌تواند Linux دومی را در ماشین مجازی بوت کند. مدل اجراپذیر است (در Lean) و آن‌قدر کامل که هسته‌ای واقعی را اجرا کند.
- [برنامه‌های کامل کاربر](../../x86-model/x86-examples/README.md) اجرا می‌شوند: GCC، Python، Java با JIT، nginx و Doom. حتی Lean روی مدل اجرا می‌شود و اثباتی درباره خود مدل را رویش بررسی می‌کند.
- یک [کامپایلر درستی‌سنجی‌شده در Lean برای زبان کوچک عبارت‌ها](../../x86-model/x86-demo/README.md)، همزاد آنچه در Rattle است، نشان می‌دهد برنامه‌ها چگونه در برابر مدل اثبات می‌شوند.

## شروع کنید

- برای نوشتن برنامه Rattle، [کامپایلر را بسازید](../../rattle/README.md#building-from-source) و [راهنما](../../rattle/docs/GUIDE.md) را بخوانید.
- برای یادگیری AnTT، [آموزش](../../antt/docs/primer.md) را بخوانید.
- اگر با مدل هوش مصنوعی کار می‌کنید، [skills](../../skills) را به آن بدهید. قالب Agent Skills دارند، پس می‌توانید در پوشه skills ابزارتان کپی‌شان کنید.
- برای اجرای فایل‌ها روی مدل پردازنده x86، [دستور ساخت](../../x86-model/README.md#building) را دنبال کنید و [برنامه‌های نمایشی](../../x86-model/x86-examples/README.md) را ببینید.

## ملاحظات امنیتی

[مدل تهدید](../../rattle/docs/THREAT_MODEL.md) پایه مورد اعتماد و کاستی‌های شناخته‌شده را فهرست می‌کند. پایه مورد اعتماد بررسی‌کننده اثبات در [README متعلق به AnTT](../../antt/README.md#trusted-base) است.

- AnTT و Rattle هر دو کاستی‌های شناخته‌شده دارند و شاید بیشتر هم باشد. لطفاً در تولید به کارشان نبرید.
- راه‌اندازی ابزارزنجیر Rattle به AnTT تکیه دارد که هنوز درستی‌سنجی نشده و ابزارزنجیر Rust را به کار می‌برد. قضیه‌های درباره کامپایلر Rattle دقیقاً به فایل اجرایی `rattle` منتقل نمی‌شوند، چون ایستا با AnTT و musl پیوند خورده است.
- اثبات‌های ما به مدلی از x86 و Linux ختم می‌شوند که تطابقش با واقعیت آزموده شده، نه اثبات. مدل چیزهایی درباره محیط فرض می‌کند که هنگام اجرا چیزی بررسی‌شان نمی‌کند. برای نمونه: پردازنده و هسته بی‌اشکال‌اند، اشکال‌زدایی متصل نیست و هیچ‌کس (حتی خود برنامه) از راه `/proc` در حافظه‌اش نمی‌نویسد. [خلاصه مدل تهدید](../../rattle/docs/THREAT_MODEL.md#the-machine) و فهرست کامل فرض‌ها برای [Linux](../../x86-model/x86-user/docs/CLAIM.md) و [پردازنده](../../x86-model/x86/docs/CLAIM.md) را ببینید.
- بررسی در برابر فایل‌های ساخت خصمانه یا حافظه نهان دستکاری‌شده محافظت نمی‌کند. حافظه نهان AnTT یا Bazel را با افراد یا کارهایی که به آنها اعتماد ندارید به اشتراک نگذارید.
- Rattle برای برنامه‌های ساخته‌شده بدون اثبات هیچ تضمینی نمی‌دهد.
- اسکریپت‌های پوشه‌های `tools` و `tests` تنها برای ورودی مورد اعتمادند.

## مسئله‌های باز

- **اثرها**: قراردادها می‌توانند بگویند تابع کدام فراخوانی سیستمی را می‌کند و آیا ممکن است panic کند یا پایان نیابد، اما هر ادعا سازوکار خودش را دارد. آیا می‌توان آنها را با دستگاه اثر در زبان سطحی یکی کرد؟
- **خوانایی قرارداد**: چگونه قراردادها را برای ناآشنایان با AnTT فهمیدنی کنیم؟ چگونه برای به کار بردن روش‌های صوری «گودال موفقیت» بسازیم؟
- **اثبات اینکه پشته یا هیپ از کمبود سقوط نمی‌کند**: معناشناسی Rattle آن را مدل می‌کند ولی هنوز منتفی‌اش نمی‌کند. محدودیت منابع در قراردادها چگونه باشد و چگونه به بک‌اند بهینه‌ساز برسد؟
- **اثبات زنده‌بودن و زمان ثابت**: پایان‌پذیری را می‌توانیم اثبات کنیم، زنده‌بودن یا ویژگی‌های امنیتیِ زمان‌بندی و کانال جانبی را هنوز نه.
- **اثبات برای FFI**: فراخوانی‌های C قرارداد اعلام‌شده را اصل موضوع می‌گیرند و هیچ قضیه‌ای فایل اجرایی نهایی را پوشش نمی‌دهد. آیا می‌توان قضیه‌های زبان‌های گوناگون را به‌آسانی پیوند داد؟
- **Rattle برای توسعه هسته**: Rattle برای هسته‌های با اطمینان بالا آرمانی است، ولی به هدف مستقل، مدل سخت‌افزار و تکه‌های اسمبلی بیرون از قرارداد فراخوانی نیاز دارد.
- **هدف‌های بیشتر**: crateهای کتابخانه را چگونه برای معماری‌ها و سیستم‌عامل‌های گوناگون اثبات کنیم؟ اکنون تنها x86-64 Linux بدون glibc پشتیبانی می‌شود.
- **مقیاس‌دهی درستی‌سنجی**: امروز Rattle یک فرایند کاربر Linux را درستی‌سنجی می‌کند. چگونه به قضیه‌هایی درباره سیستم‌های توزیع‌شده بزرگ برسیم؟
- **پذیرش تدریجی**: چگونه پذیرش گام‌به‌گام Rattle را در گراف crateهای موجود Rust و از زیست‌بوم‌هایی چون JavaScript، JVM و .NET آسان کنیم؟
- **ابزارها و بسته‌ها**: Rattle هنوز مخزن یکپارچه زیر Bazel را فرض می‌کند و فهرست بسته ندارد.

## قدردانی

Rattle بر دهه‌ها کار جامعه زبان‌های برنامه‌نویسی بنا شده است. بیش از همه وامدار اینهاییم:

- **Rust**: نحو، دستگاه نوع، MIR و کتابخانه استاندارد Rattle از Rust پیروی می‌کنند و بررسی وام‌گیری از Polonius. طرح سنجاق‌کردن از نوشته‌های withoutboats می‌آید، به‌ویژه Pinned Places (withoutboats, 2024).
- **RustBelt و دنباله‌هایش**: منطق برنامه ما بر Iris (Jung et al., JFP 2018)، RustBelt (Jung et al., POPL 2018)، RustBelt Meets Relaxed Memory (Dang et al., POPL 2020)، RustHornBelt (Matsushita et al., PLDI 2022)، RefinedRust (Gäher et al., PLDI 2024)، دنباله آن (Gäher et al., OOPSLA 2026) و Nola (Matsushita et al., PLDI 2025) بنا شده است.
- **معناشناسی**: معناشناسی MIR بر MiniRust، Miri (Jung et al., POPL 2026)، Interaction Trees (Xia et al., POPL 2020)، Choice Trees (Chappe et al., POPL 2023) و VIP (Lepigre et al., POPL 2022) تکیه دارد.
- **پایان‌پذیری و نبود بن‌بست**: از Deadlock-Free Channels and Locks (Leino et al., ESOP 2010)، Modular Termination Verification (Jacobs et al., ECOOP 2015) و Ghost Signals (Reinhard et al., CAV 2021) پیروی می‌کنیم.
- **کامپایل درستی‌سنجی‌شده**: اثبات‌های بک‌اند ما از مقاله‌های CompCert (Leroy, CACM 2009) و Concurrent CompCert (Cuellar et al., Princeton TR 2020) و Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022) پیروی می‌کنند.
- **کامپایلرها و محیط‌های اجرا**: سبک generic را از Swift، بهینه‌سازی‌های بسیاری از LLVM، طرح کامپایلر داده‌محور را از Zig و طرح تخصیص‌دهنده را از Mimalloc (Leijen et al., APLAS 2019) گرفتیم.
- **نظریه نوع**: AnTT نظریه نوع مکعبی دکارتی (Angiuli et al., MSCS 2021) را با نوع‌های استقرایی بالاتر (Cavallo et al., POPL 2019) پیاده می‌کند. بر cooltt، redtt، Agda، cctt و smalltt از András Kovács تکیه دارد و کتابخانه‌هایش از Lean و Mathlib پیروی می‌کنند.
- **مدل‌سازی پردازنده و حافظه**: معناشناسی عملیاتی نامعین استاندارد پردازنده x86 را پیاده می‌کنیم. معناشناسی دستورها بر راهنماهای Intel و AMD و بر ترکیب داده‌های تجربی مشاهده‌شده تکیه دارد، همانند Stratified Synthesis (Heule et al., PLDI 2016). مدل حافظه x86-TSO است (Sewell et al., CACM 2010).

فهرست‌های کامل: [کارهای مرتبط Rattle](../../rattle/RELATED_WORK.md)، [ارجاع‌های AnTT](../../antt/docs/sources.md) و [notices](../../NOTICE).

## سپاس

سپاس از [GitHub](https://github.com)، [CodeRabbit](https://www.coderabbit.ai) و [Latchkey](https://latchkey.dev) برای حمایت از Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## مجوز

Copyright 2026 Anthropic PBC

کد تحت [Apache License 2.0](../../LICENSE) است، مگر آنکه فایل `NOTICE` یا مجوز یک پوشه چیز دیگری بگوید. [`NOTICE`](../../NOTICE) اعلان‌های مربوط به کار دیگران را ثبت می‌کند.

</div>
