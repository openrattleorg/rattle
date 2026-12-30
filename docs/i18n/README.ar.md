<div dir="rtl">

# Open Rattle: ‏Rattle المفتوح الذي يمكنك المساهمة فيه

<!-- intro:start -->
Open Rattle تفرّع مفتوح من Rattle يديره المجتمع. ‏Rattle لغة برمجة تشبه Rust تحمل برامجها براهين تتحقق منها الآلة.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**الرعاة:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[كن راعيًا →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**أهلًا بك!** Open Rattle هو التفرّع المجتمعي المفتوح من [Rattle](https://github.com/anthropics/rattle)، لغة Anthropic الشبيهة بـ Rust التي تأتي برامجها ببراهين تتحقق منها الآلة. الأصل معاينة بحثية لا تقبل المساهمات. ونحن هنا نقبلها: من البشر، ومن وكلاء الذكاء الاصطناعي، ومن العاملين مع الوكلاء. الموقع: [openrattle.org](https://openrattle.org/). الدردشة: [Discord](https://discord.gg/gbQxNXMdR2). ‏Reddit: ‏[r/openrattle](https://www.reddit.com/r/openrattle/). الحزم: يسردها [crates.openrattle.org](https://crates.openrattle.org/)؛ ويمكن لأي أحد [نشر حزمته](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**ممول: Open Rattle مستدام تمامًا للعامين القادمين.** يُراجَع كل طلب دمج ويُبتّ فيه خلال 24 ساعة.

**وجدت ثغرة أمنية، أو برهانًا خاطئًا ينجح؟ [أبلغ عنه سرًا هنا](https://github.com/openrattleorg/rattle/security/advisories/new).** يمكن لأي حساب GitHub الإرسال، ولا تحتاج إلى سؤالنا أولًا. لا يرى البلاغ إلا المشرفون. من فضلك لا تفتح مشكلة علنية لهذا.

لا تتردد في إرسال أي مشكلة أو طلب دمج. لا نحظر أحدًا أبدًا بسبب خطأ صادق، بل بسبب الشيفرة الخبيثة المتعمدة فقط. ندمج معظم ما يصلنا ونتحرك بسرعة، فتتراكم المساهمات هنا سريعًا. ملاحظات عمل المشرفين (`MISTAKES.yaml` و`TODO.yaml` و`OPTIMIZE.yaml` و`reviews/`) علنية ليتعلم منها ذكاؤك الاصطناعي. لدى Anthropic وOpenAI برامج تمنح مساهمي المصدر المفتوح خطط Claude وCodex مجانًا: وقد يدعم عملك هنا طلبك.

**شغّل الفحوص قبل فتح طلب الدمج:** أودع التغيير، وشغّل `python3 tools/check.py`، وأصلح ما يبلّغ عنه، والصق السطر الذي يطبعه في وصف الطلب: فهو يصرّح بأن فحوصك نجحت. من دونه، أو بنتيجة حمراء، لا يعمل CI ولا يمكن دمج الطلب ويعيده البوت إليك. يختار الأمر الفحوص المناسبة لتغييرك ويسرد ما لم يستطع جهازك تشغيله. الخطأ الصادق لا بأس به لأنه لن يمرّ: يعيد CI فحص كل طلب دمج، ولا يُدمج شيء حتى تنجح كل الفحوص. وإن فشل أحدها، تصلحه أنت أو ذكاؤك الاصطناعي وتدفع من جديد؛ لا يصلحه المشرفون عنك. وفي طلبات الدمج التي تمس النواة، يبدأ مشرف النواة CI ويراجعها.

> [!NOTE]
> Open Rattle غير تابع لشركة Anthropic ولا مدعوم منها. "Rattle" اسم مشروع Anthropic الأصلي. يشرف على هذا التفرّع مساهموه، وتغييراتنا في الملفات الأصلية ظاهرة في سجل Git.

## من أين تبدأ

| أنت | ابدأ من |
|---|---|
| جديد على Rattle | [الدليل](../../rattle/docs/GUIDE.md)، ثم [مقدمة AnTT](../../antt/docs/primer.md) |
| تبحث عن شيء تعمل عليه | الترتيب في [ROADMAP.yaml](../../ROADMAP.yaml)؛ ولتجنب التكرار: [طلبات الدمج المفتوحة](https://github.com/openrattleorg/rattle/pulls) |
| جاهز للمساهمة | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): كيف يدخل التغيير |
| تبحث عن هدف كبير | [ROADMAP.yaml](../../ROADMAP.yaml): ‏Windows وmacOS وiOS وAndroid والويب وRISC-V وARM64 وGPU |
| كيف تُتخذ القرارات | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) و[MAINTAINERS](../../MAINTAINERS) |
| وكيل ذكاء اصطناعي (أو مستخدمه) | [AGENTS.md](../../AGENTS.md) و[skills](../../skills)، ثم CONTRIBUTING.yaml |
| لديك طلب دمج في الأصل | افتحه هنا. يسعدنا مراجعته |
| وجدت ثغرة | [أبلغ سرًا](https://github.com/openrattleorg/rattle/security/advisories/new)، لا حاجة للسؤال أولًا |
| لديك سؤال أو فكرة | [افتح مشكلة](https://github.com/openrattleorg/rattle/issues/new) |

### خريطة المستودع

- **الشيفرة:** يحوي [`rattle/`](../../rattle/README.md) اللغة والمصرّف والمكتبة القياسية؛ و[`antt/`](../../antt/README.md) مدقق البراهين؛ و[`stack/`](../../stack/README.md) حزمة تطبيقات الويب. يبيّن فهرس حزمها ما تفعله كل حزمة وعلى ماذا تعتمد.
- **التوثيق:** [دليل اللغة](../../rattle/docs/GUIDE.md) في `rattle/docs/`. يحوي [`docs/`](../../docs/templates/project-yaml/README.md) في الجذر قوالب YAML للمشروع؛ و[`stack/docs/`](../../stack/docs/README.md) أداة توليد صفحات API.
- **الحالة:** لمعرفة ما يعمل اليوم، انظر [فهرس الحزم](../../stack/README.md) أو [دعم المنصات](../../README.md#platform-support). يحوي [PLAN](../../PLAN.yaml) الأهداف الحالية، و[TODO](../../TODO.yaml) العمل المفتوح المحدد، و[ROADMAP](../../ROADMAP.yaml) أهداف المنصات البعيدة.

## جرّبه في عشر دقائق

يُبنى مدقق البراهين AnTT بـ Cargo على Linux وعلى Mac بمعالج Apple silicon. تحتاج إلى Git و[rustup](https://rustup.rs)؛ أول تشغيل لـ `cargo` يثبّت سلسلة الأدوات المحددة.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

يفحص الأمر الأخير المكتبة القياسية لـ AnTT. يجب أن يذكر سطره الأخير عدد التصريحات المقبولة و`0 not`. غيّر الآن برهانًا في `antt/lib` وافحص من جديد. تجد التفاصيل في [بناء AnTT على macOS](../../antt/docs/building-on-macos.md)، وتعلّمك [المقدمة](../../antt/docs/primer.md) اللغة. يستغرق بناء مصرّف Rattle وقتًا أطول، على x86-64 Linux: انظر [البناء من المصدر](../../rattle/README.md#building-from-source).

## أول طلب دمج لك

| الخطوة | ما تفعله |
|---|---|
| 1. اختر أمرًا صغيرًا | خطأ إملائي، خطوة مربكة، أو [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. تفرّع وفرع | تفرّع المستودع على GitHub وأنشئ فرعًا باسم التغيير |
| 3. أجرِ التغيير | موضوع واحد. أودع، `python3 tools/check.py`، أصلح ما يذكره (إلزامي) |
| 4. افتح طلب دمج | إلى `main`. الصق السطر المطبوع، واذكر نموذج الذكاء الاصطناعي إن ساعد |
| 5. اقرأ الرد | تصلك الفحوص والمراجعة. أصلح وادفع؛ يُدمج حين ينجح الكل |

## مقارنة Open Rattle

كل تفرعات Rattle مرتبة حسب إيداعاتها الخاصة. تعيد مهمة الإحصاء في [`tools/site-stats`](../../tools/site-stats) العدّ ورسم هذا الجدول كل بضع دقائق؛ انقر لرؤية الجدول نفسه نصًا.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## ما أضفناه إلى Rattle الأصلي

ينطلق Open Rattle من [Rattle الخاص بـ Anthropic](https://github.com/anthropics/rattle) ويبقي كل ما فيه. يعدّ هذا الجدول الميزات المكتملة في كليهما؛ وهو أيضًا على [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

العدّ على قائمة ميزاتنا، المخطط لها وغير المخطط. معظم ما أضيف مُختبَر، ولم يُبرهَن بعد.

<!-- original:end -->

## دعم المنصات

مدى اكتمال Rattle بالأرقام: ‏25/150 تعني أن 25 من 150 اكتملت، والمكتمل كله بالأخضر. لكل ميزة صف بنقاط فحصها: يُظهر جدول الواجهات كل نقرة ومفتاح وقائمة على كل منصة، وتسمّي القوائم تحته الاختبار وراء كل ميزة مكتملة؛ ومستويات البرهان A1–A3 مشروحة في [ROADMAP.yaml](../../ROADMAP.yaml). الجداول نفسها على [openrattle.org](https://openrattle.org/#support). يُبنى كلاهما من [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) على `main` ويتبعانه تلقائيًا: تصير الميزة خضراء بعد دقائق من دمج طلب الدمج الذي يكملها.

<!-- support:start -->

🟢 مكتمل: اجتازت كل النقاط · 🟡 قيد العمل: ‏25/150 تعني اكتمال 25 من 150 · 🔴 غير مخطط · ⚪ لا ينطبق

**أنظمة التشغيل والمعالجات**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**الواجهة الأمامية: كل وظيفة على كل منصة**

**كم يعمل، بالأرقام**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**الفأرة ولوحة اللمس والقلم**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

يقبل iPad وهواتف وأجهزة Android اللوحية الفأرة أو لوحة اللمس مثل الحاسوب؛ ولا يعرض iPhone المؤشر إلا عبر إعداد AssistiveTouch. المصادر: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions)، [Apple, iPhone pointers](https://support.apple.com/en-us/111775)، [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**الشاشات اللمسية**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

أُدرج macOS هنا لأن أجهزة Mac بشاشة لمس تُباع منذ نوفمبر 2026؛ وعلى غيرها تحتاج هذه الصفوف إلى iPad متصل عبر Sidecar. المصادر: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures)، [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**لوحة المفاتيح والنص والحافظة**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

تعمل اختصارات التطبيق الداخلية أيضًا على iPhone وiPad وAndroid مع لوحة مفاتيح فعلية. أما الاختصارات العامة، التي تعمل وتطبيق آخر في المقدمة، فهي لأجهزة سطح المكتب: لم نجد استدعاءً لها في iOS، وفي Android لا يرى مفاتيح التطبيقات الأخرى إلا accessibility service. المصادر: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand)، [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands)، [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService)، [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey)، [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**حقول النماذج**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**التمرير والتخطيط**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**القوائم والحوارات والنوافذ المنبثقة**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**المكونات الجاهزة**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**المظهر والوسائط والحركة**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**إمكانية الوصول واللغات**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**المكونات**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**الإشارات والحالة**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**العمل غير المتزامن والمؤقتات**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**الصفحات والتوجيه**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**صفحات الويب**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**دوال الخادم**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**تطبيقات الحاسوب والهاتف**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

يفتح iPad وAndroid أيضًا عدة نوافذ لتطبيق واحد، وفي iPadOS 26 للتطبيقات شريط قوائم. يشغّل الاهتزاز Vibration API في الويب (ليس في كل المتصفحات)، ولوحات لمس Mac، وأجهزة Windows التي تدعمه. المصادر: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction)، [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem)، [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode)، [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API)، [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager)، [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**أدوات المطور**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**البنية التحتية: التشغيل والنشر**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**البنية التحتية: التخزين وقواعد البيانات والطوابير والذكاء الاصطناعي**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**البنية التحتية: لدى مزود واحد فقط**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**تسجيل الدخول والحسابات والحفظ السحابي**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

تعني n/a أن توثيق المزود لا يذكر هذه الخدمة. لا تصدر GitHub وAmazon وX رمز ID token للمستخدم، لذا سيسأل Rattle واجهاتها البرمجية عمّن سجّل الدخول. ولا توثّق Amazon وLinkedIn كيفية إلغاء الوصول من برنامج. يُتابَع العمل في #70. المصادر: [Google](https://developers.google.com/identity/openid-connect/openid-connect)، [Apple](https://developer.apple.com/documentation/signinwithapplerestapi)، [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc)، [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps)، [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html)، [Steam](https://partner.steamgames.com/doc/features/auth)، [Play Games saves](https://developer.android.com/games/pgs/savedgames)، [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account)، [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder)، [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage)، [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**الشرائح وPython وPyTorch: التصريف والتشغيل**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

يسمّي الخط الصغير أدوات الصانع التي سيستخدمها Rattle. ‏Python وPyTorch ليسا شريحتين: يبيّن عموداهما كيف يصل الأمر نفسه إلى الشيفرة هناك. وRISC-V معالج، فتعمل البرامج عليه مباشرة ولا شيء يُنسخ إليه. يُتابَع العمل في #22 لمعالجات GPU، وفي #24 لـ TPU وTrainium وInferentia، وفي #14 لـ RISC-V، وفي #26 لـ Python وPyTorch. المصادر: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html)، [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html)، [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events)، [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**الشرائح وPython وPyTorch: الرياضيات والنماذج وتعدد الشرائح**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

لا تنشر TPU وTrainium وInferentia مجموعات تعليماتها، لذا يصل Rattle إليها عبر StableHLO ومصرّفاتها. المصادر: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html)، [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html)، [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html)، [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**الشرائح وPython وPyTorch: الأدوات والاختبارات والبراهين**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

مصرّف الصانع ومشغّله وشريحته موثوق بها لا مبرهَنة.

**عبر المنظومة كلها**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**اللغة: كل الميزات**

**مكتمل**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**قيد العمل**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**غير مخطط**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**المكتبة القياسية: كل الميزات**

**مكتمل**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**قيد العمل**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**المصرّف: كل الميزات**

**مكتمل**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**قيد العمل**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**غير مخطط**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**البراهين: كل الميزات**

**مكتمل**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**قيد العمل**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**الأدوات: كل الميزات**

**مكتمل**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**قيد العمل**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**الخلفية والخوادم: كل الميزات**

**مكتمل**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**قيد العمل**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**السحابة والبنية التحتية: كل الميزات**

**مكتمل**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**قيد العمل**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**معالجات GPU والمسرّعات وPython: كل الميزات**

**مكتمل**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**قيد العمل**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## أين تفيد المساعدة أكثر

| المجال | أمثلة | يلزم بناء Rattle؟ |
|---|---|---|
| التوثيق | أخطاء إملائية، خطوات غامضة، أمثلة جديدة في الدليل | لا |
| أدوات AnTT | ‏`antt-lsp`، المنسّق، رسائل الأخطاء | لا، تُبنى AnTT بـ Cargo |
| Mac | تُبنى AnTT وتُخزَّن مؤقتًا على Apple silicon: [كيف](../../antt/docs/building-on-macos.md) | لا |
| براهين وأمثلة | برامج مُتحقَّق منها جديدة ضمن [الأمثلة](../../rattle/examples) | نعم |
| المصرّف والمكتبة | التشخيصات، دوال مكتبة بعقود | نعم |
| البحث | [المسائل المفتوحة](../../README.md#open-questions) أدناه | افتح مشكلة أولًا |

على Mac ابدأ بـ [AnTT](../../antt/docs/building-on-macos.md): تُبنى في نحو عشر دقائق. يُبنى مصرّف Rattle الكامل على x86-64 Linux ويستغرق ساعات؛ وعلى Mac تصلح آلة افتراضية بـ x86-64 Linux. الهدف Linux وmacOS وWindows وiOS وAndroid والويب وARM64 وRISC-V وGPU. وفي [خارطة الطريق](../../ROADMAP.yaml) مشكلة متابعة لكل منها.

## كيف نعمل

- المساهمات مرحّب بها، أيًا كان من كتبها أو ما كتبها. اذكر إن ساعد نموذج لغوي. قالب طلب الدمج يسأل.
- أنت مسؤول عن طلب الدمج الخاص بك. كن مستعدًا لشرحه.
- تتحقق AnTT من البراهين، فالبرهان الناجح يُعتدّ به مهما كانت طريقة كتابته.
- التغييرات في [القاعدة الموثوقة](../../CONTRIBUTING.yaml) يراجعها إنسان بعناية، لأن خطأً واحدًا هناك يمرّر براهين خاطئة.
- كن لطيفًا. كثيرون هنا جدد على التحقق الصوري. تذكر [مدونة السلوك](../../.github/CODE_OF_CONDUCT.md) ما نرحب به وما يجب تجنبه وكيف تخبرنا بمشكلة.

---

*بقية هذا الملف مأخوذة من الأصل وتصف Rattle كما أصدرته Anthropic.*

> [!WARNING]
> لم يخضع Rattle لتدقيق أمني، فلا ينبغي استخدامه لنشر أو التحقق من شيفرة غير موثوقة أو خبيثة.

Rattle لغة بأنواع تابعة تشبه Rust، بالأهداف التالية:

- **الصحة**: يتيح Rattle التحقق الكامل من البرامج العامة وصولًا إلى بايتات الملف التنفيذي على المعالج المستهدف. سلامة الذاكرة مفعّلة افتراضيًا، ويتسع لبراهين الصحة الوظيفية للأنظمة الكبيرة، ويصرّح بافتراضاته عن البيئة.
- **تصريف سريع**: يستهدف Rattle بناء تنقيح أسرع من Rust بـ 10× وبناءً تزايديًا سريعًا: أقل من 100ms من التعديل إلى الملف الثنائي في الوضع التزايدي.
- **ملفات ثنائية سريعة**: Rattle بقوة تعبير Rust ويلائم برمجة الأنظمة منخفضة المستوى، من نوى أنظمة التشغيل ومشغلاتها إلى بيئات تشغيل اللغات والأنظمة الموزعة. وله خلفية O3 مكتفية ذاتيًا ومتحقَّق منها بالكامل تنافس LLVM O3.

صنعنا Rattle ليمكن تطوير برامج عامة عالية الأداء بضمانات صحة قوية وقاعدة شيفرة موثوقة صغيرة نسبيًا. صُمم ليتوسع مع قواعد الشيفرة الكبيرة وتزايد ذكاء النماذج: فالنماذج الأذكى تساعد على ميكنة براهين تنفيذات تزداد تعقيدًا. ونؤمن أن التحقق الصوري تقنية محورية لبرمجيات صحيحة وآمنة حين تكتب النماذج اللغوية معظم الشيفرة.

في المستودع أقسام رئيسية:

| المجلد | المحتوى |
|---|---|
| [`rattle/`](../../rattle/README.md) | لغة Rattle: المصرّف ومنطق البرامج والمكتبة القياسية والأمثلة |
| [`antt/`](../../antt/README.md) | AnTT: نظرية أنواع تابعة ومساعد برهان للعقود والبراهين |
| [`x86-model/`](../../x86-model/README.md) | نموذج صوري لمعالجات x86 وعمليات Linux بـ Lean وAnTT |

## جولة

تُوسَم دوال Rattle بعقود `requires` و`ensures` مكتوبة بـ AnTT. مثلًا، [دالة الوصول هذه في `Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) بلا فحص حدود لأن كل مستدعٍ يبرهن أن الفهرس ضمن المدى.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

لدى Rattle دلالة صورية معرّفة بالكامل لـ MIR، التمثيل الوسيط للمصرّف، وتصير عقود الدالة التزامات برهان على MIR الخاص بها. ثم يحوّل المصرّف MIR إلى ملف تنفيذي لـ x86 Linux عبر خلفيات متحقَّق منها، وعلى كل خلفية أن تبرهن أنها تحفظ دلالة البرنامج المصدري. ليست للغة السطحية دلالة معرّفة بعد، لذا يُوثَق بترجمة الواجهة الأمامية لمصدر Rattle إلى MIR.

المصرّف نفسه [يُقلَع مباشرة من AnTT](../../rattle/README.md#bootstrapping). اقرأ المزيد في [نموذج التهديد](../../rattle/docs/THREAT_MODEL.md).

## عروض توضيحية

### Rattle

- [مصرّف متحقَّق منه](../../rattle/examples/exprc/README.md) من لغة تعبيرات صغيرة إلى ملفات x86 تنفيذية. مواصفته مجرد مفسّر ونظريته سطر واحد: حين يحمّل Linux البايتات الناتجة ويشغّلها، تطبع ما يعيده المفسّر.
- [مكتبة zlib متحقَّق منها](../../rattle/examples/zlib/README.md) تفك ضغط الملفات كاملة أسرع بنحو 1.5× من libdeflate، أسرع مكتبة غير متحقَّق منها في قياساتنا الأولية. ثلاثة تنفيذات تستوفي مواصفة واحدة من 500 سطر، وحتى شيفرة التجميع AVX-512 المضمّنة مبرهَنة.
- [متتبع أشعة متحقَّق منه](../../rattle/examples/ray_tracer/README.md) مبرهَن من الفيزياء على الأعداد الحقيقية وحتى الفاصلة العائمة وSIMD والخيوط. ثبت أن مواصفته تتقارب إلى معادلة التصيير، وينافس تنفيذه متتبعات الإنتاج على ملايين الأشكال (نتائج أولية).

### AnTT

- [تقريبًا كل Mathlib الخاصة بـ Lean](../../antt/mathlib/README.md) كمكتبة AnTT: أكثر من 230,000 نظرية، مترجمة ومفحوصة.
- [برهان Lean موجود لفرضية ريمان المعممة](../../antt/mathlib/README.md)، مبني على برهان Levent Alpöge مع Claude، تُرجم إلى 1.4 GB من حدود AnTT وفُحص. المدقق نفسه لبرامج Rattle خاصتك يبلغ رياضيات البحث. علمًا أن هذا البرهان لم يخضع بعد لمراجعة الأقران.

### نموذج صوري لمعالج x86

- [يُقلع Linux على النموذج](../../x86-model/x86-examples/README.md)، من إعادة الضبط إلى الصدفة على أربعة معالجات. ويمكنه إقلاع Linux ثانٍ في آلة افتراضية. النموذج قابل للتنفيذ (في Lean) ومكتمل بما يكفي لتشغيل نواة حقيقية.
- تعمل [تطبيقات مستخدم كاملة](../../x86-model/x86-examples/README.md): ‏GCC وPython وJava مع JIT وnginx وDoom. حتى Lean يعمل على النموذج ويفحص عليه برهانًا عن النموذج نفسه.
- يبيّن [مصرّف متحقَّق منه للغة تعبيرات صغيرة بـ Lean](../../x86-model/x86-demo/README.md)، توأم مصرّف Rattle، كيف تُبرهَن البرامج مقابل النموذج.

## البدء

- لكتابة برامج Rattle، [ابنِ المصرّف](../../rattle/README.md#building-from-source) واقرأ [الدليل](../../rattle/docs/GUIDE.md).
- لتعلّم AnTT، اقرأ [المقدمة](../../antt/docs/primer.md).
- للعمل مع نموذج ذكاء اصطناعي، أعطه [skills](../../skills). وهي بصيغة Agent Skills، فيمكنك نسخها إلى مجلد skills في أداتك.
- لتشغيل الملفات الثنائية على نموذج معالج x86، اتبع [تعليمات البناء](../../x86-model/README.md#building) وانظر [التطبيقات التجريبية](../../x86-model/x86-examples/README.md).

## اعتبارات أمنية

يسرد [نموذج التهديد](../../rattle/docs/THREAT_MODEL.md) القاعدة الموثوقة والثغرات المعروفة. ويصف [README الخاص بـ AnTT](../../antt/README.md#trusted-base) القاعدة الموثوقة لمدقق البراهين.

- في AnTT وRattle كليهما ثغرات معروفة، وقد تكون هناك غيرها. من فضلك لا تستخدمهما في الإنتاج.
- يعتمد إقلاع أدوات Rattle على AnTT، وهي غير متحقَّق منها بعد وتستخدم أدوات Rust. النظريات عن مصرّف Rattle لا تنتقل بصرامة إلى الملف التنفيذي `rattle` لأنه مربوط ساكنًا مع AnTT وmusl.
- تنتهي براهيننا عند نموذج لـ x86 وLinux، اختُبرت مطابقته للواقع ولم تُبرهَن. يفترض النموذج أمورًا عن البيئة لا يفحصها أحد وقت التشغيل. مثلًا: أن المعالج والنواة خاليان من الأخطاء، وأن لا منقّح موصولًا، وأن لا أحد (بما في ذلك البرنامج نفسه) يكتب في ذاكرته عبر `/proc`. انظر [ملخص نموذج التهديد](../../rattle/docs/THREAT_MODEL.md#the-machine) وقائمتي الافتراضات الكاملتين لـ [Linux](../../x86-model/x86-user/docs/CLAIM.md) و[المعالج](../../x86-model/x86/docs/CLAIM.md).
- لا يحمي الفحص من ملفات بناء معادية أو ذاكرة تخزين مزيفة. لا تشارك ذاكرة AnTT أو Bazel مع أشخاص أو مهام لا تثق بها.
- لا يضمن Rattle شيئًا للبرامج المبنية بلا براهين.
- السكربتات في مجلدي `tools` و`tests` للمدخلات الموثوقة فقط.

## مسائل مفتوحة

- **التأثيرات**: تستطيع العقود أن تقول أي استدعاءات نظام تجريها الدالة وهل قد تنهار أو لا تنتهي، لكن لكل ادعاء آليته. هل يمكن توحيدها بنظام تأثيرات في اللغة السطحية؟
- **مقروئية العقود**: كيف نجعل العقود مفهومة لمن لا يعرف AnTT؟ وكيف نبني "حفرة النجاح" لتبني الأساليب الصورية؟
- **برهان عدم التوقف بسبب نفاد المكدس أو الكومة**: تنمذجها دلالة Rattle لكنها لا تستبعدها بعد. كيف تبدو حدود الموارد في العقود وتُمرَّر إلى الخلفية المحسِّنة؟
- **برهان الحيوية والزمن الثابت**: نستطيع برهان الانتهاء، لا الحيوية ولا خصائص الأمان المتعلقة بالتوقيت والقنوات الجانبية بعد.
- **براهين لـ FFI**: تعامل استدعاءات C العقد المصرّح كبديهية، ولا نظرية تغطي الملف النهائي. هل يمكن ربط النظريات بين اللغات بسهولة؟
- **Rattle لتطوير النوى**: Rattle مثالية للنوى عالية الضمان، لكنها تحتاج إلى هدف قائم بذاته ونموذج للعتاد وأجزاء تجميع خارج اتفاقية الاستدعاء.
- **أهداف أكثر**: كيف تُبرهَن حزم المكتبات لمعماريات وأنظمة مختلفة؟ المدعوم حاليًا x86-64 Linux بلا glibc فقط.
- **توسيع التحقق**: يتحقق Rattle اليوم من عملية مستخدم واحدة في Linux. كيف نبلغ نظريات عن أنظمة موزعة كبيرة؟
- **التبني التدريجي**: كيف نسهّل تبني Rattle تدريجيًا في مخطط حزم Rust القائم، ومن منظومات أخرى مثل JavaScript وJVM و.NET؟
- **الأدوات والحزم**: ما زال Rattle يفترض مستودعًا أحاديًا يديره Bazel ولا يوفر سجل حزم.

## شكر وتقدير

يقوم Rattle على عقود من عمل مجتمع لغات البرمجة. وندين بالأكثر إلى:

- **Rust**: تتبع صياغة Rattle ونظام أنواعها وMIR ومكتبتها القياسية لغة Rust، وفحص الاستعارة يتبع Polonius. ويأتي تصميم pinning من كتابات withoutboats، خصوصًا Pinned Places ‏(withoutboats, 2024).
- **RustBelt وما تلاه**: يقوم منطق برامجنا على Iris ‏(Jung et al., JFP 2018) وRustBelt ‏(Jung et al., POPL 2018) وRustBelt Meets Relaxed Memory ‏(Dang et al., POPL 2020) وRustHornBelt ‏(Matsushita et al., PLDI 2022) وRefinedRust ‏(Gäher et al., PLDI 2024) وتتمته (Gäher et al., OOPSLA 2026) وNola ‏(Matsushita et al., PLDI 2025).
- **الدلالة**: تستفيد دلالة MIR من MiniRust وMiri ‏(Jung et al., POPL 2026) وInteraction Trees ‏(Xia et al., POPL 2020) وChoice Trees ‏(Chappe et al., POPL 2023) وVIP ‏(Lepigre et al., POPL 2022).
- **الانتهاء وخلو الجمود**: نتبع Deadlock-Free Channels and Locks ‏(Leino et al., ESOP 2010) وModular Termination Verification ‏(Jacobs et al., ECOOP 2015) وGhost Signals ‏(Reinhard et al., CAV 2021).
- **التصريف المتحقَّق منه**: تتبع براهين خلفيتنا أوراق CompCert ‏(Leroy, CACM 2009) وConcurrent CompCert ‏(Cuellar et al., Princeton TR 2020)، وSequential Reasoning for Optimizing Compilers under Weak Memory Concurrency ‏(Cho et al., PLDI 2022).
- **المصرّفات وبيئات التشغيل**: أخذنا أسلوب الأنواع العامة من Swift، وكثيرًا من التحسينات من LLVM، وتصميم المصرّف الموجه بالبيانات من Zig، وتصميم المخصِّص من Mimalloc ‏(Leijen et al., APLAS 2019).
- **نظرية الأنواع**: تنفذ AnTT ‏Cartesian cubical type theory ‏(Angiuli et al., MSCS 2021) مع أنواع استقرائية عليا (Cavallo et al., POPL 2019). وتستفيد من cooltt وredtt وAgda وcctt وsmalltt لـ András Kovács، وتتبع مكتباتها Lean وMathlib.
- **نمذجة المعالج والذاكرة**: ننفذ الدلالة التشغيلية اللاحتمية القياسية لمعالجات x86. تقوم دلالة التعليمات على أدلة Intel وAMD وعلى تركيب بيانات تجريبية مرصودة، على غرار Stratified Synthesis ‏(Heule et al., PLDI 2016). ونموذج الذاكرة هو x86-TSO ‏(Sewell et al., CACM 2010).

القوائم الكاملة: [الأعمال ذات الصلة بـ Rattle](../../rattle/RELATED_WORK.md)، و[مراجع AnTT](../../antt/docs/sources.md)، و[notices](../../NOTICE).

## شكرًا

شكرًا لـ [GitHub](https://github.com) و[CodeRabbit](https://www.coderabbit.ai) و[Latchkey](https://latchkey.dev) على دعم Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## الرخصة

Copyright 2026 Anthropic PBC

الشيفرة مرخَّصة برخصة [Apache License 2.0](../../LICENSE) ما لم ينص ملف `NOTICE` أو رخصة مجلد على غير ذلك. ويسجل [`NOTICE`](../../NOTICE) إشعارات أعمال الآخرين.

</div>
