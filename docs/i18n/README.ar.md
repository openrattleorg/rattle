<div dir="rtl">

# Open Rattle: النسخة المجتمعية المتفرّعة (fork) من Rattle التي يمكنك المساهمة فيها

<!-- intro:start -->
Open Rattle هو التفرّع المجتمعي (fork) من Rattle، وهي لغة برمجة تشبه Rust تحمل برامجها براهين مُتحقَّقًا منها آليًا.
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

**أهلًا بك!** Open Rattle هو التفرّع المجتمعي (fork) من [Rattle](https://github.com/anthropics/rattle)، اللغة التي طوّرتها Anthropic بأسلوب قريب من Rust، وتحمل برامجها براهين مُتحقَّقًا منها آليًا. المشروع الأصلي معاينة بحثية لا تقبل المساهمات، أما هنا فنرحّب بها من الجميع: من المطورين، ومن وكلاء الذكاء الاصطناعي، وممّن يستعينون بالوكلاء في عملهم. الموقع: [openrattle.org](https://openrattle.org/) · الدردشة: [Discord](https://discord.gg/gbQxNXMdR2) · Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/) · الحزم: تُعرَض في [crates.openrattle.org](https://crates.openrattle.org/)، ويمكن لأي شخص [نشر حزمته](../../tools/cargo-rattle/GUIDE.md#publish-a-package).

**التمويل مؤمَّن: مشروع Open Rattle مستدام بالكامل خلال العامين المقبلين.** يُفحَص كل طلب دمج (PR) ونردّ عليه بقرار خلال 24 ساعة.

**هل وجدت ثغرة أمنية، أو برهانًا خاطئًا يمرّ عبر المدقق؟ [أبلغ عنها بسرية هنا](https://github.com/openrattleorg/rattle/security/advisories/new).** يمكن لأي حساب GitHub إرسال بلاغ دون الحاجة إلى الاستئذان مسبقًا، ولا يطّلع عليه إلا المشرفون. يُرجى عدم فتح بلاغ علني لهذه الحالات.

لا تتردد في فتح أي بلاغ (issue) أو طلب دمج (PR). لا نحظر أحدًا بسبب خطأ غير مقصود، بل بسبب الكود الخبيث المتعمَّد فقط. ندمج معظم ما يصلنا بسرعة، لذلك تتراكم مساهماتك هنا بسهولة. ملاحظات عمل المشرفين (`MISTAKES.yaml` و`TODO.yaml` و`OPTIMIZE.yaml` و`reviews/`) متاحة علنًا ليتعلّم منها وكيل الذكاء الاصطناعي لديك. كما توفّر Anthropic وOpenAI برامج تمنح مساهمي المصادر المفتوحة خطط Claude وCodex مجانية؛ ويمكن لمساهماتك هنا دعم طلبك.

**شغّل الفحوص قبل فتح PR:** احفظ تعديلاتك (commit)، ثم شغّل `python3 tools/check.py`، وأصلح أي ملاحظات تظهر، وأدرج السطر الذي يطبعه الأمر في وصف الـ PR لإثبات نجاح الفحوص. من دون هذا السطر، أو عند ظهور نتيجة حمراء، لن يبدأ تشغيل CI، ولن يُدمج الـ PR، وسيرفضه البوت ويعيده إليك. يختار الأمر تلقائيًا الفحوص المناسبة لتعديلك ويسرد ما تعذّر تشغيله على جهازك. لا بأس بالأخطاء غير المقصودة لأنها لن تمرّ: يعيد CI فحص كل PR، ولا يُدمج أي تغيير قبل نجاح جميع الفحوص. وإذا فشل فحص ما، تتولّى أنت أو وكيلك إصلاحه ورفع التعديل (push) مجددًا، ولا يصلحه المشرفون نيابةً عنك. أما طلبات الدمج (PRs) التي تمس النواة، فيُشغّل مشرف النواة فحوص CI لها ويتولّى مراجعتها.

> [!NOTE]
> Open Rattle غير تابع لشركة Anthropic ولا مدعوم منها. "Rattle" هو اسم المشروع الأصلي لدى Anthropic. يدير هذا المشروعَ مساهموه، وتظهر جميع تعديلاتنا على الملفات الأصلية في سجل Git. Open Rattle لغة برمجة. ليست لها أي عملة مشفرة أو رمز رقمي. يعمل المترجم حاليًا على Linux x86-64 ويُبنى من الشيفرة المصدرية.

## من أين تبدأ

| من أنت؟ | من أين تبدأ |
|---|---|
| جديد على Rattle | [الدليل](../../rattle/docs/GUIDE.md)، ثم [مقدمة AnTT](../../antt/docs/primer.md) |
| تبحث عن مهمة للعمل عليها | راجع الترتيب في [ROADMAP.yaml](../../ROADMAP.yaml)، ولتجنّب تكرار العمل اطّلع على [طلبات الدمج المفتوحة (PRs)](https://github.com/openrattleorg/rattle/pulls) |
| جاهز للمساهمة | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): آلية قبول التعديلات |
| تبحث عن هدف كبير | [ROADMAP.yaml](../../ROADMAP.yaml): دعم Windows وmacOS وiOS وAndroid والويب وRISC-V وARM64 ومعالجات GPU |
| تريد معرفة كيف تُتخذ القرارات | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) و[MAINTAINERS](../../MAINTAINERS) |
| وكيل ذكاء اصطناعي (أو مَن يديره) | [AGENTS.md](../../AGENTS.md) و[skills](../../skills)، ثم CONTRIBUTING.yaml |
| لديك طلب دمج (PR) في المشروع الأصلي | افتحه هنا بدلًا من ذلك؛ يسعدنا مراجعته |
| وجدت ثغرة أمنية | [أبلغ عنها بسرية](https://github.com/openrattleorg/rattle/security/advisories/new)، دون الحاجة إلى الاستئذان |
| لديك سؤال أو فكرة | [افتح بلاغًا (issue)](https://github.com/openrattleorg/rattle/issues/new) |

### خريطة المستودع

- **الكود:** يضم [`rattle/`](../../rattle/README.md) اللغة والمترجم البرمجي (compiler) والمكتبة القياسية؛ ويضم [`antt/`](../../antt/README.md) مدقق البراهين؛ ويضم [`openrattleorg/stack`](https://github.com/openrattleorg/stack) حزمة تطبيقات الويب. يوضّح فهرس الحزم وظيفة كل حزمة واعتمادياتها.
- **التوثيق:** يوجد [دليل اللغة](../../rattle/docs/GUIDE.md) داخل `rattle/docs/`. كما يحتوي [`docs/`](../../docs/templates/project-yaml/README.md) في الجذر على قوالب YAML للمشروع، و[`docs`](https://github.com/openrattleorg/stack/blob/main/docs/README.md) على أداة توليد صفحات توثيق الواجهات البرمجية (API).
- **الحالة:** لمعرفة ما يعمل حاليًا، راجع [فهرس الحزم](https://github.com/openrattleorg/stack/blob/main/CRATES.md) أو قسم [دعم المنصات](../../README.md#platform-support). يسرد [PLAN](../../PLAN.yaml) الأهداف الحالية، و[TODO](../../TODO.yaml) المهام المفتوحة المحددة، و[ROADMAP](../../ROADMAP.yaml) أهداف المنصات بعيدة المدى.

## جرّبه في عشر دقائق

يُبنى مدقق البراهين AnTT باستخدام Cargo على Linux وعلى أجهزة Mac المزوّدة بمعالج Apple silicon. تحتاج إلى Git و[rustup](https://rustup.rs)؛ وسيثبّت أول تشغيل لـ `cargo` إصدار الأدوات المحدّد (toolchain) تلقائيًا.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

يفحص الأمر الأخير المكتبة القياسية لـ AnTT، ويجب أن يعرض سطره الأخير عدد التعريفات المقبولة (declarations) متبوعًا بـ `0 not`. يمكنك الآن تعديل أي برهان داخل `antt/lib` وإعادة الفحص. تجد التفاصيل في [بناء AnTT على macOS](../../antt/docs/building-on-macos.md)، ويمكنك تعلّم اللغة من [المقدمة](../../antt/docs/primer.md). يستغرق بناء مترجم Rattle وقتًا أطول ويعمل على x86-64 Linux؛ راجع [البناء من المصدر](../../rattle/README.md#building-from-source).

## أول طلب دمج (PR) لك

| الخطوة | المطلوب |
|---|---|
| 1. اختر تعديلًا صغيرًا | خطأ إملائي، أو خطوة غير واضحة في التوثيق، أو إحدى مهام [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. أنشئ fork وفرعًا | أنشئ نسخة متفرّعة (fork) من المستودع على GitHub، ثم افتح فرعًا (branch) باسم التعديل |
| 3. نفّذ التعديل | موضوع واحد فقط. احفظ التعديل (commit)، ثم شغّل `python3 tools/check.py` وأصلح أي ملاحظات (خطوة إلزامية) |
| 4. افتح طلب دمج (PR) | إلى الفرع `main`. ألصق السطر الذي طبعه أمر الفحص في وصف الـ PR، واذكر نموذج الذكاء الاصطناعي إن ساعدك |
| 5. تابع الرد | ستصل نتائج الفحوص والمراجعة. أصلح الملاحظات وارفع التحديث (push)؛ يُدمج الـ PR فور نجاح جميع الفحوص |

## مقارنة Open Rattle

جميع النسخ المتفرّعة (forks) من Rattle مرتّبة حسب تعديلاتها الخاصة (commits).

<!-- forks:start -->

<!-- table:forks -->

| # | Fork | Its&nbsp;own&nbsp;commits | People | Stars |
|--:|---|---|--:|--:|
| 1 | **[openrattleorg/rattle](https://github.com/openrattleorg/rattle)** | 🟩&nbsp;7,355 | 134 | 158 |
| 2 | [guizo-lang/guizo](https://github.com/guizo-lang/guizo) | 🟨&nbsp;1,129 | 47 | 11 |
| 3 | [ever-guild/rattle](https://github.com/ever-guild/rattle) | 🟨&nbsp;744 | 12 | 3 |
| 4 | [parasxos/rattle-arm64](https://github.com/parasxos/rattle-arm64) | 🟨&nbsp;671 | 2 | 3 |
| 5 | [lambda-world-zen/rattle-zen](https://github.com/lambda-world-zen/rattle-zen) | 🟨&nbsp;664 | 17 | 2 |
| 6 | [roscopeco/rattle](https://github.com/roscopeco/rattle) | 🟨&nbsp;558 | 1 | 0 |
| 7 | [by77er/rattle](https://github.com/by77er/rattle) | 🟨&nbsp;557 | 2 | 0 |
| 8 | [kixel-ai/rattle](https://github.com/kixel-ai/rattle) | 🟨&nbsp;513 | 2 | 0 |
| 9 | [springmin/rattle](https://github.com/springmin/rattle) | 🟨&nbsp;390 | 1 | 0 |
| 10 | [disturbing/rattled](https://github.com/disturbing/rattled) | 🟨&nbsp;348 | 4 | 1 |

<!-- /table -->

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## ما أضفناه إلى Rattle الأصلي

ينطلق Open Rattle من [Rattle من Anthropic](https://github.com/anthropics/rattle) ويحتفظ بكل ما فيه. يوضّح هذا الجدول عدد الميزات المكتملة في كليهما، وهو متاح أيضًا على [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

<!-- table:original -->

| Part | Original&nbsp;Rattle | Open&nbsp;Rattle |
|---|---|---|
| Language | 🟨&nbsp;65/79&nbsp;features | 🟨&nbsp;68/79&nbsp;features |
| Standard&nbsp;library | 🟨&nbsp;38/55&nbsp;features | 🟨&nbsp;48/55&nbsp;features |
| Compiler | 🟨&nbsp;6/19&nbsp;features | 🟨&nbsp;7/19&nbsp;features |
| Proofs | 🟨&nbsp;4/8&nbsp;features | 🟨&nbsp;4/8&nbsp;features |
| Developer&nbsp;tools | 🟨&nbsp;6/33&nbsp;features | 🟨&nbsp;24/33&nbsp;features |
| Front&nbsp;end&nbsp;and&nbsp;UI | 🟨&nbsp;0/180&nbsp;features | 🟨&nbsp;157/180&nbsp;features |
| Web&nbsp;server&nbsp;and&nbsp;databases | 🟨&nbsp;1/38&nbsp;features | 🟨&nbsp;32/38&nbsp;features |
| Cloud,&nbsp;deploy&nbsp;and&nbsp;sign-in | 🟨&nbsp;0/72&nbsp;features | 🟨&nbsp;15/72&nbsp;features |
| Systems&nbsp;it&nbsp;runs&nbsp;on | 🟨&nbsp;1/23&nbsp;features | 🟨&nbsp;3/23&nbsp;features |
| GPUs,&nbsp;AI&nbsp;chips&nbsp;and&nbsp;Python | 🟨&nbsp;0/52&nbsp;features | 🟨&nbsp;8/52&nbsp;features |
| Everything | 🟨&nbsp;121/559&nbsp;features | 🟨&nbsp;366/559&nbsp;features |
| Takes&nbsp;contributions | 🟥&nbsp;No | 🟩&nbsp;Yes |

<!-- /table -->

يعتمد هذا الإحصاء على قائمة ميزاتنا، سواء المخطط لها أم غير المخطط. معظم ما أُضيف مُختبَر برمجيًا، لكنه لم يُبرهَن بعد.

<!-- original:end -->

## دعم المنصات

نسبة إنجاز Rattle بالأرقام: تعني 25/150 أن 25 ميزة من أصل 150 مكتملة، وتظهر المكتملة بالكامل باللون الأخضر. لكل ميزة صف يضم نقاط فحصها: يعرض جدول الواجهة كل نقرة ومفتاح وقائمة على كل منصة، وتذكر القوائم أدناه الاختبار الذي يثبت كل ميزة مكتملة. أما مستويات البرهان من A1 إلى A3 فمشروحة في [ROADMAP.yaml](../../ROADMAP.yaml). تتوفّر الجداول نفسها على [openrattle.org](https://openrattle.org/#support).

<!-- support:start -->

🟩 مكتمل: اجتاز كل نقاط الفحص · 🟨 قيد العمل: 25/150 تعني اكتمال 25 من أصل 150 · 🟥 غير مخطط · ⬜ لا ينطبق

**أنظمة التشغيل والمعالجات**

<!-- table:platforms -->

|   | Linux&nbsp;x86-64 | Linux&nbsp;ARM64 | Linux&nbsp;RISC-V | macOS&nbsp;Apple&nbsp;silicon | Windows&nbsp;x86-64 | Windows&nbsp;ARM64 | iOS&nbsp;/&nbsp;iPadOS | Android | Web&nbsp;(Wasm) |
|---|---|---|---|---|---|---|---|---|---|
| AnTT&nbsp;proof&nbsp;checker&nbsp;runs&nbsp;on&nbsp;it | 🟨&nbsp;4/8&nbsp;features | 🟨&nbsp;4/8&nbsp;features | 🟨&nbsp;0/8&nbsp;features | 🟨&nbsp;4/8&nbsp;features | 🟨&nbsp;0/8&nbsp;features | 🟨&nbsp;0/8&nbsp;features | 🟥&nbsp;Not&nbsp;planned&nbsp;·&nbsp;check&nbsp;on&nbsp;a&nbsp;computer | 🟥&nbsp;Not&nbsp;planned&nbsp;·&nbsp;check&nbsp;on&nbsp;a&nbsp;computer | 🟥&nbsp;Not&nbsp;planned&nbsp;·&nbsp;check&nbsp;on&nbsp;a&nbsp;computer |
| Rattle&nbsp;compiler&nbsp;runs&nbsp;on&nbsp;it | 🟨&nbsp;32/52&nbsp;features | 🟨&nbsp;0/52&nbsp;features | 🟨&nbsp;0/52&nbsp;features | 🟨&nbsp;0/52&nbsp;features&nbsp;·&nbsp;use&nbsp;a&nbsp;Linux&nbsp;VM | 🟨&nbsp;0/52&nbsp;features | 🟨&nbsp;0/52&nbsp;features | 🟥&nbsp;Not&nbsp;planned&nbsp;·&nbsp;compile&nbsp;on&nbsp;a&nbsp;computer | 🟥&nbsp;Not&nbsp;planned&nbsp;·&nbsp;compile&nbsp;on&nbsp;a&nbsp;computer | 🟥&nbsp;Not&nbsp;planned&nbsp;·&nbsp;compile&nbsp;on&nbsp;a&nbsp;computer |
| Compiles&nbsp;programs&nbsp;for&nbsp;it | 🟨&nbsp;125/153&nbsp;features | 🟨&nbsp;0/153&nbsp;features | 🟨&nbsp;0/153&nbsp;features | 🟨&nbsp;0/153&nbsp;features | 🟨&nbsp;0/153&nbsp;features | 🟨&nbsp;0/153&nbsp;features | 🟨&nbsp;0/153&nbsp;features&nbsp;·&nbsp;libraries | 🟨&nbsp;0/153&nbsp;features&nbsp;·&nbsp;.so&nbsp;with&nbsp;JNI | 🟨&nbsp;0/153&nbsp;features&nbsp;·&nbsp;wasm32&nbsp;+&nbsp;WASI,&nbsp;2027 |
| Proofs&nbsp;reach | 🟨&nbsp;4/8&nbsp;features&nbsp;·&nbsp;machine&nbsp;code | 🟨&nbsp;0/8&nbsp;features&nbsp;·&nbsp;machine&nbsp;code | 🟨&nbsp;0/8&nbsp;features&nbsp;·&nbsp;machine&nbsp;code | 🟨&nbsp;0/8&nbsp;features&nbsp;·&nbsp;machine&nbsp;code,&nbsp;OS&nbsp;assumed | 🟨&nbsp;0/8&nbsp;features&nbsp;·&nbsp;up&nbsp;to&nbsp;the&nbsp;OS | 🟨&nbsp;0/8&nbsp;features&nbsp;·&nbsp;up&nbsp;to&nbsp;the&nbsp;OS | 🟨&nbsp;0/8&nbsp;features&nbsp;·&nbsp;the&nbsp;program | 🟨&nbsp;0/8&nbsp;features&nbsp;·&nbsp;up&nbsp;to&nbsp;the&nbsp;OS | 🟨&nbsp;0/8&nbsp;features&nbsp;·&nbsp;up&nbsp;to&nbsp;the&nbsp;OS |
| CI&nbsp;on&nbsp;every&nbsp;pull&nbsp;request | 🟩&nbsp;5/5&nbsp;checks | 🟨&nbsp;3/5&nbsp;checks&nbsp;·&nbsp;AnTT&nbsp;build | 🟨&nbsp;0/5&nbsp;checks | 🟨&nbsp;2/5&nbsp;checks&nbsp;·&nbsp;AnTT&nbsp;build | 🟨&nbsp;2/5&nbsp;checks | 🟨&nbsp;2/5&nbsp;checks | 🟨&nbsp;0/5&nbsp;checks | 🟨&nbsp;0/5&nbsp;checks | 🟨&nbsp;0/5&nbsp;checks |

<!-- /table -->

**الواجهة الأمامية: كل ميزة على كل منصة**

**نسبة العمل المنجز بالأرقام**

<!-- table:ui-all -->

| Feature | Shared&nbsp;code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Everything | 🟨&nbsp;157/168&nbsp;features | 🟨&nbsp;114/160&nbsp;features | 🟨&nbsp;8/157&nbsp;features | 🟨&nbsp;4/157&nbsp;features | 🟨&nbsp;1/156&nbsp;features | 🟨&nbsp;1/154&nbsp;features | 🟨&nbsp;1/153&nbsp;features |
| Mouse,&nbsp;trackpad&nbsp;and&nbsp;pen | 🟩&nbsp;9/9&nbsp;features | 🟨&nbsp;8/10&nbsp;features | 🟨&nbsp;1/10&nbsp;features | 🟨&nbsp;0/10&nbsp;features | 🟨&nbsp;0/10&nbsp;features | 🟨&nbsp;0/10&nbsp;features | 🟨&nbsp;0/10&nbsp;features |
| Touch&nbsp;screens | 🟩&nbsp;8/8&nbsp;features | 🟩&nbsp;8/8&nbsp;features | 🟨&nbsp;0/8&nbsp;features | 🟨&nbsp;0/8&nbsp;features | 🟨&nbsp;0/8&nbsp;features | 🟨&nbsp;0/8&nbsp;features | 🟨&nbsp;0/8&nbsp;features |
| Keyboard,&nbsp;text&nbsp;and&nbsp;clipboard | 🟩&nbsp;7/7&nbsp;features | 🟨&nbsp;5/7&nbsp;features | 🟨&nbsp;0/8&nbsp;features | 🟨&nbsp;0/8&nbsp;features | 🟨&nbsp;0/8&nbsp;features | 🟨&nbsp;0/7&nbsp;features | 🟨&nbsp;0/7&nbsp;features |
| Form&nbsp;fields | 🟩&nbsp;14/14&nbsp;features | 🟨&nbsp;11/14&nbsp;features | 🟨&nbsp;0/14&nbsp;features | 🟨&nbsp;0/14&nbsp;features | 🟨&nbsp;0/14&nbsp;features | 🟨&nbsp;0/14&nbsp;features | 🟨&nbsp;0/14&nbsp;features |
| Scrolling&nbsp;and&nbsp;layout | 🟨&nbsp;9/10&nbsp;features | 🟨&nbsp;7/10&nbsp;features | 🟨&nbsp;1/9&nbsp;features | 🟨&nbsp;1/9&nbsp;features | 🟨&nbsp;0/9&nbsp;features | 🟨&nbsp;0/9&nbsp;features | 🟨&nbsp;0/9&nbsp;features |
| Menus,&nbsp;dialogs&nbsp;and&nbsp;pop-ups | 🟩&nbsp;8/8&nbsp;features | 🟨&nbsp;3/8&nbsp;features | 🟨&nbsp;0/8&nbsp;features | 🟨&nbsp;0/8&nbsp;features | 🟨&nbsp;0/8&nbsp;features | 🟨&nbsp;0/8&nbsp;features | 🟨&nbsp;0/8&nbsp;features |
| Ready-made&nbsp;components | 🟩&nbsp;14/14&nbsp;features | 🟨&nbsp;11/14&nbsp;features | 🟨&nbsp;0/14&nbsp;features | 🟨&nbsp;0/14&nbsp;features | 🟨&nbsp;0/14&nbsp;features | 🟨&nbsp;0/14&nbsp;features | 🟨&nbsp;0/14&nbsp;features |
| Look,&nbsp;media&nbsp;and&nbsp;animation | 🟨&nbsp;10/11&nbsp;features | 🟨&nbsp;10/11&nbsp;features | 🟨&nbsp;0/11&nbsp;features | 🟨&nbsp;0/11&nbsp;features | 🟨&nbsp;0/11&nbsp;features | 🟨&nbsp;0/11&nbsp;features | 🟨&nbsp;0/11&nbsp;features |
| Accessibility&nbsp;and&nbsp;languages | 🟩&nbsp;3/3&nbsp;features | 🟩&nbsp;3/3&nbsp;features | 🟨&nbsp;0/3&nbsp;features | 🟨&nbsp;0/3&nbsp;features | 🟨&nbsp;0/3&nbsp;features | 🟨&nbsp;0/3&nbsp;features | 🟨&nbsp;0/3&nbsp;features |
| Components | 🟨&nbsp;11/12&nbsp;features | 🟨&nbsp;11/12&nbsp;features | 🟨&nbsp;0/12&nbsp;features | 🟨&nbsp;0/12&nbsp;features | 🟨&nbsp;0/12&nbsp;features | 🟨&nbsp;0/12&nbsp;features | 🟨&nbsp;0/12&nbsp;features |
| Signals&nbsp;and&nbsp;state | 🟩&nbsp;14/14&nbsp;features | 🟨&nbsp;13/14&nbsp;features | 🟨&nbsp;0/14&nbsp;features | 🟨&nbsp;0/14&nbsp;features | 🟨&nbsp;0/14&nbsp;features | 🟨&nbsp;0/14&nbsp;features | 🟨&nbsp;0/14&nbsp;features |
| Async&nbsp;work&nbsp;and&nbsp;timers | 🟩&nbsp;7/7&nbsp;features | 🟨&nbsp;2/7&nbsp;features | 🟨&nbsp;2/7&nbsp;features | 🟨&nbsp;0/7&nbsp;features | 🟨&nbsp;0/7&nbsp;features | 🟨&nbsp;0/7&nbsp;features | 🟨&nbsp;0/7&nbsp;features |
| Pages&nbsp;and&nbsp;routing | 🟨&nbsp;6/7&nbsp;features | 🟨&nbsp;6/7&nbsp;features | 🟨&nbsp;0/7&nbsp;features | 🟨&nbsp;0/7&nbsp;features | 🟨&nbsp;0/7&nbsp;features | 🟨&nbsp;0/7&nbsp;features | 🟨&nbsp;0/7&nbsp;features |
| Web&nbsp;pages | 🟩&nbsp;12/12&nbsp;features | 🟩&nbsp;12/12&nbsp;features | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Server&nbsp;functions | 🟩&nbsp;10/10&nbsp;features | 🟨&nbsp;1/10&nbsp;features | 🟨&nbsp;0/10&nbsp;features | 🟨&nbsp;0/10&nbsp;features | 🟨&nbsp;0/10&nbsp;features | 🟨&nbsp;0/10&nbsp;features | 🟨&nbsp;0/10&nbsp;features |
| Apps&nbsp;on&nbsp;a&nbsp;computer&nbsp;or&nbsp;phone | 🟨&nbsp;3/6&nbsp;features | 🟨&nbsp;3/6&nbsp;features | 🟨&nbsp;4/15&nbsp;features | 🟨&nbsp;3/15&nbsp;features | 🟨&nbsp;1/14&nbsp;features | 🟨&nbsp;1/13&nbsp;features | 🟨&nbsp;1/12&nbsp;features |
| Developer&nbsp;tools | 🟨&nbsp;12/16&nbsp;features | 🟨&nbsp;0/7&nbsp;features | 🟨&nbsp;0/7&nbsp;features | 🟨&nbsp;0/7&nbsp;features | 🟨&nbsp;0/7&nbsp;features | 🟨&nbsp;0/7&nbsp;features | 🟨&nbsp;0/7&nbsp;features |

<!-- /table -->

**الفأرة ولوحة اللمس والقلم**

<!-- table:ui-1 -->

| Feature | Shared&nbsp;code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Left&nbsp;click | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Right&nbsp;click&nbsp;(contextmenu&nbsp;event) | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Middle&nbsp;click&nbsp;and&nbsp;extra&nbsp;mouse&nbsp;buttons | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Double&nbsp;click | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Mouse&nbsp;hover:&nbsp;enter,&nbsp;move&nbsp;and&nbsp;leave | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Mouse&nbsp;wheel&nbsp;and&nbsp;trackpad&nbsp;scrolling | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Every&nbsp;DOM&nbsp;event:&nbsp;pointer,&nbsp;touch,&nbsp;wheel, drag,&nbsp;clipboard,&nbsp;media,&nbsp;animation, transition | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Pen&nbsp;and&nbsp;stylus,&nbsp;through&nbsp;pointer&nbsp;events | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Drag&nbsp;and&nbsp;drop,&nbsp;and&nbsp;file&nbsp;inputs&nbsp;that&nbsp;read file&nbsp;contents | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Trackpad&nbsp;gestures:&nbsp;pinch,&nbsp;rotate&nbsp;and&nbsp;swipe | ⬜&nbsp;n/a | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints |

<!-- /table -->

يدعم iPad وهواتف وأجهزة Android اللوحية الفأرة ولوحة اللمس كما في الحاسوب؛ أما iPhone فلا يُظهر المؤشر إلا عند تفعيل AssistiveTouch. المصادر: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions)، [Apple, iPhone pointers](https://support.apple.com/en-us/111775)، [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**الشاشات اللمسية**

<!-- table:ui-2 -->

| Feature | Shared&nbsp;code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Touch:&nbsp;start,&nbsp;move,&nbsp;end&nbsp;and&nbsp;cancel | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Tap&nbsp;with&nbsp;a&nbsp;finger | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Double&nbsp;tap | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Long&nbsp;press&nbsp;(tap&nbsp;and&nbsp;hold) | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Swipe&nbsp;with&nbsp;a&nbsp;finger | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Pinch&nbsp;to&nbsp;zoom&nbsp;and&nbsp;rotate&nbsp;with&nbsp;two&nbsp;fingers | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Scroll&nbsp;and&nbsp;fling&nbsp;with&nbsp;a&nbsp;finger | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Long-press&nbsp;menu | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |

<!-- /table -->

أُدرج macOS هنا لأن أجهزة Mac ذات الشاشات اللمسية تُباع منذ نوفمبر 2026؛ أما الأجهزة الأخرى فتحتاج في هذه الصفوف إلى iPad متصل عبر Sidecar. المصادر: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures)، [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**لوحة المفاتيح والنص والحافظة**

<!-- table:ui-3 -->

| Feature | Shared&nbsp;code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Event&nbsp;handlers&nbsp;on&nbsp;elements&nbsp;(click,&nbsp;input, submit,&nbsp;key) | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Key&nbsp;press&nbsp;and&nbsp;key&nbsp;release | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Keyboard&nbsp;shortcuts&nbsp;inside&nbsp;the&nbsp;app | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Focus&nbsp;and&nbsp;blur&nbsp;of&nbsp;a&nbsp;field | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Copy,&nbsp;cut&nbsp;and&nbsp;paste | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Text&nbsp;selection | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Arrow-key&nbsp;focus&nbsp;and&nbsp;typeahead&nbsp;in&nbsp;lists | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Global&nbsp;keyboard&nbsp;shortcuts,&nbsp;while&nbsp;another&nbsp;app is&nbsp;in&nbsp;front | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a |

<!-- /table -->

تعمل اختصارات التطبيق الداخلية أيضًا على iPhone وiPad وAndroid عند توصيل لوحة مفاتيح فعلية. أما الاختصارات العامة، التي تعمل بينما يكون تطبيق آخر في المقدمة، فتقتصر على أجهزة سطح المكتب: لم نجد واجهة لها في iOS، وفي Android لا تستطيع قراءة مفاتيح التطبيقات الأخرى سوى خدمة accessibility service. المصادر: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand)، [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands)، [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService)، [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey)، [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**حقول النماذج**

<!-- table:ui-4 -->

| Feature | Shared&nbsp;code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Controlled&nbsp;form&nbsp;inputs&nbsp;and&nbsp;validation | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Text&nbsp;box | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Text&nbsp;area&nbsp;(several&nbsp;lines) | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Checkbox | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Radio&nbsp;buttons | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Drop-down&nbsp;list&nbsp;(the&nbsp;platform's&nbsp;own) | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| An&nbsp;accessible&nbsp;select | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| An&nbsp;accessible&nbsp;switch | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| An&nbsp;accessible&nbsp;slider | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Drop-down&nbsp;with&nbsp;search&nbsp;(combobox) | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Number&nbsp;field&nbsp;with&nbsp;step&nbsp;buttons | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Date&nbsp;picker&nbsp;and&nbsp;calendar | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Colour&nbsp;picker | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Rich&nbsp;text&nbsp;editor | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |

<!-- /table -->

**التمرير والتخطيط**

<!-- table:ui-5 -->

| Feature | Shared&nbsp;code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Scroll&nbsp;position&nbsp;events | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Read&nbsp;an&nbsp;element's&nbsp;size&nbsp;and&nbsp;position,&nbsp;scroll it&nbsp;and&nbsp;focus&nbsp;it | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Resize&nbsp;and&nbsp;visibility&nbsp;observers&nbsp;on&nbsp;elements | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Styled&nbsp;scroll&nbsp;bar&nbsp;and&nbsp;scroll&nbsp;area | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Virtual&nbsp;list:&nbsp;only&nbsp;the&nbsp;visible&nbsp;rows&nbsp;are built | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Pull&nbsp;to&nbsp;refresh | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Split&nbsp;panels&nbsp;the&nbsp;user&nbsp;can&nbsp;resize | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Restore&nbsp;the&nbsp;scroll&nbsp;position&nbsp;when&nbsp;going&nbsp;back | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Signals&nbsp;for&nbsp;window&nbsp;size&nbsp;and&nbsp;media&nbsp;queries | 🟩&nbsp;1/1&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints |
| Safe&nbsp;areas&nbsp;and&nbsp;the&nbsp;on-screen&nbsp;keyboard | 🟨&nbsp;1/2&nbsp;checkpoints | 🟨&nbsp;1/2&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints |

<!-- /table -->

**القوائم والحوارات والنوافذ المنبثقة**

<!-- table:ui-6 -->

| Feature | Shared&nbsp;code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| An&nbsp;accessible&nbsp;tooltip | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| An&nbsp;accessible&nbsp;dropdown&nbsp;menu | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| An&nbsp;accessible&nbsp;popover | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Dialog&nbsp;(modal&nbsp;window)&nbsp;that&nbsp;keeps&nbsp;the&nbsp;focus inside | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Toasts&nbsp;that&nbsp;close&nbsp;on&nbsp;time&nbsp;and&nbsp;announce errors&nbsp;at&nbsp;once | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Right-click&nbsp;menu | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Hover&nbsp;card | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Alert&nbsp;dialog&nbsp;that&nbsp;must&nbsp;be&nbsp;answered | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |

<!-- /table -->

**المكوّنات الجاهزة**

<!-- table:ui-7 -->

| Feature | Shared&nbsp;code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| A&nbsp;first-party&nbsp;set&nbsp;of&nbsp;accessible&nbsp;primitive components&nbsp;(dialog,&nbsp;menu,&nbsp;tabs,&nbsp;slider) | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Accessible&nbsp;tabs | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| An&nbsp;accessible&nbsp;accordion | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Progress&nbsp;bar | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Loading&nbsp;spinner&nbsp;and&nbsp;skeleton | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Avatar&nbsp;and&nbsp;badge | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Breadcrumb | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Pagination | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Navigation&nbsp;menu&nbsp;and&nbsp;sidebar | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Toolbar&nbsp;and&nbsp;toggle&nbsp;group | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Table&nbsp;with&nbsp;sorting&nbsp;and&nbsp;filters | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Tree&nbsp;view | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Carousel | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Chart&nbsp;components | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |

<!-- /table -->

**المظهر والوسائط والحركة**

<!-- table:ui-8 -->

| Feature | Shared&nbsp;code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Styles:&nbsp;classes,&nbsp;inline&nbsp;styles&nbsp;and&nbsp;scoped CSS | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| SVG&nbsp;elements&nbsp;and&nbsp;attributes | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Scoped&nbsp;CSS&nbsp;modules&nbsp;with&nbsp;typed&nbsp;class&nbsp;names | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Utility-first&nbsp;CSS&nbsp;built&nbsp;in,&nbsp;with&nbsp;no&nbsp;Node install | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Styles&nbsp;for&nbsp;hover,&nbsp;focus&nbsp;and&nbsp;screen&nbsp;width | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Fonts&nbsp;and&nbsp;favicon&nbsp;bundled&nbsp;as&nbsp;assets | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Audio&nbsp;and&nbsp;video&nbsp;events:&nbsp;play,&nbsp;pause,&nbsp;time, ended | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| CSS&nbsp;animation&nbsp;and&nbsp;transition&nbsp;events | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Dark&nbsp;mode&nbsp;that&nbsp;follows&nbsp;the&nbsp;system | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Spring&nbsp;and&nbsp;keyframe&nbsp;animations&nbsp;from&nbsp;code | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Compile-time&nbsp;asset&nbsp;pipeline:&nbsp;hashed&nbsp;file names,&nbsp;image&nbsp;resizing&nbsp;and&nbsp;AVIF,&nbsp;minified&nbsp;CSS and&nbsp;JS | 🟨&nbsp;3/5&nbsp;checkpoints | 🟨&nbsp;3/5&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints |

<!-- /table -->

**إمكانية الوصول واللغات**

<!-- table:ui-9 -->

| Feature | Shared&nbsp;code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Accessible&nbsp;output:&nbsp;roles,&nbsp;labels,&nbsp;focus order | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Translations&nbsp;for&nbsp;apps&nbsp;in&nbsp;several&nbsp;languages | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Right-to-left&nbsp;languages | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |

<!-- /table -->

**المكوّنات**

<!-- table:ui-10 -->

| Feature | Shared&nbsp;code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| An&nbsp;element&nbsp;tree:&nbsp;tags,&nbsp;attributes,&nbsp;text&nbsp;and keyed&nbsp;children | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Diff&nbsp;two&nbsp;trees&nbsp;into&nbsp;patches;&nbsp;applying&nbsp;them gives&nbsp;the&nbsp;new&nbsp;tree | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| An&nbsp;app&nbsp;runtime:&nbsp;messages&nbsp;in,&nbsp;new&nbsp;view, patches&nbsp;out | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| A&nbsp;markup&nbsp;macro&nbsp;to&nbsp;write&nbsp;elements&nbsp;like&nbsp;HTML | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Components&nbsp;with&nbsp;props&nbsp;and&nbsp;children | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Stable&nbsp;callbacks&nbsp;passed&nbsp;as&nbsp;props&nbsp;without re-rendering&nbsp;children | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Mount&nbsp;and&nbsp;destroy&nbsp;hooks | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Lists&nbsp;and&nbsp;conditional&nbsp;rendering&nbsp;with&nbsp;stable keys | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Optional,&nbsp;default&nbsp;and&nbsp;generic&nbsp;props,&nbsp;and attribute&nbsp;spread | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Spread&nbsp;a&nbsp;caller's&nbsp;attributes&nbsp;onto&nbsp;a component's&nbsp;root | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Error&nbsp;boundaries:&nbsp;a&nbsp;failing&nbsp;component&nbsp;shows a&nbsp;fallback,&nbsp;the&nbsp;rest&nbsp;of&nbsp;the&nbsp;page&nbsp;lives | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Markup&nbsp;is&nbsp;escaped&nbsp;by&nbsp;default;&nbsp;raw&nbsp;HTML&nbsp;only by&nbsp;explicit&nbsp;opt-in | 🟨&nbsp;1/2&nbsp;checkpoints | 🟨&nbsp;1/2&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints |

<!-- /table -->

**الإشارات والحالة**

<!-- table:ui-11 -->

| Feature | Shared&nbsp;code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Signals:&nbsp;a&nbsp;write&nbsp;wakes&nbsp;exactly&nbsp;the&nbsp;readers of&nbsp;that&nbsp;value | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Effects&nbsp;and&nbsp;memos&nbsp;that&nbsp;rerun&nbsp;when&nbsp;their inputs&nbsp;change | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Context&nbsp;shared&nbsp;down&nbsp;the&nbsp;tree&nbsp;without&nbsp;props | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Provide&nbsp;a&nbsp;context&nbsp;at&nbsp;the&nbsp;root&nbsp;from&nbsp;anywhere in&nbsp;the&nbsp;tree | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Stores:&nbsp;fine-grained&nbsp;reactive&nbsp;state&nbsp;inside nested&nbsp;structs&nbsp;and&nbsp;lists | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Global&nbsp;signals&nbsp;and&nbsp;memos&nbsp;usable&nbsp;from&nbsp;any component | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Rerun&nbsp;a&nbsp;hook&nbsp;when&nbsp;a&nbsp;plain&nbsp;(non-signal)&nbsp;prop changes | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| A&nbsp;diamond&nbsp;of&nbsp;memos&nbsp;never&nbsp;shows&nbsp;a half-updated&nbsp;value | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Memos&nbsp;are&nbsp;read-only&nbsp;signals | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Derive&nbsp;a&nbsp;read-only&nbsp;view&nbsp;of&nbsp;part&nbsp;of&nbsp;a&nbsp;signal without&nbsp;copying&nbsp;it | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| A&nbsp;selector&nbsp;that&nbsp;wakes&nbsp;only&nbsp;the&nbsp;item&nbsp;whose key&nbsp;matches&nbsp;a&nbsp;value | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| A&nbsp;sorted&nbsp;view&nbsp;of&nbsp;a&nbsp;list&nbsp;signal&nbsp;that&nbsp;stays sorted&nbsp;on&nbsp;change | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Warn&nbsp;when&nbsp;a&nbsp;component&nbsp;writes&nbsp;a&nbsp;signal&nbsp;while it&nbsp;renders | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Signals&nbsp;shared&nbsp;across&nbsp;threads | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |

<!-- /table -->

**العمل غير المتزامن والمؤقتات**

<!-- table:ui-12 -->

| Feature | Shared&nbsp;code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Load&nbsp;data&nbsp;asynchronously&nbsp;and&nbsp;show&nbsp;it&nbsp;when ready | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Suspense:&nbsp;show&nbsp;a&nbsp;placeholder&nbsp;until&nbsp;async children&nbsp;are&nbsp;ready | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Run&nbsp;code&nbsp;once&nbsp;every&nbsp;suspended&nbsp;child&nbsp;has resolved | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Coroutines&nbsp;and&nbsp;background&nbsp;futures&nbsp;tied&nbsp;to&nbsp;a component's&nbsp;life | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Actions:&nbsp;run&nbsp;an&nbsp;async&nbsp;task&nbsp;on&nbsp;demand&nbsp;and read&nbsp;its&nbsp;pending,&nbsp;result&nbsp;and&nbsp;error | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Async&nbsp;closures&nbsp;as&nbsp;event&nbsp;handlers | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Intervals&nbsp;and&nbsp;timeouts&nbsp;owned&nbsp;by&nbsp;a&nbsp;component, stopped&nbsp;when&nbsp;it&nbsp;unmounts | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |

<!-- /table -->

**الصفحات والتوجيه**

<!-- table:ui-13 -->

| Feature | Shared&nbsp;code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Client-side&nbsp;routing&nbsp;with&nbsp;typed&nbsp;routes&nbsp;and history | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Nested&nbsp;layouts&nbsp;and&nbsp;outlets&nbsp;in&nbsp;the&nbsp;router | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Typed&nbsp;query&nbsp;and&nbsp;hash-fragment&nbsp;parameters&nbsp;in routes | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Links,&nbsp;programmatic&nbsp;navigation,&nbsp;back&nbsp;and forward,&nbsp;redirects | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| A&nbsp;not-found&nbsp;route&nbsp;and&nbsp;route-level&nbsp;error pages | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Redirect&nbsp;chains&nbsp;arrive&nbsp;and&nbsp;redirect&nbsp;loops stop | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Links&nbsp;that&nbsp;open&nbsp;the&nbsp;app | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints |

<!-- /table -->

**صفحات الويب**

<!-- table:ui-14 -->

| Feature | Shared&nbsp;code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Render&nbsp;the&nbsp;tree&nbsp;to&nbsp;HTML&nbsp;on&nbsp;the&nbsp;server, escaped | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Hydrate&nbsp;server-rendered&nbsp;HTML&nbsp;in&nbsp;the&nbsp;browser | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| A&nbsp;browser&nbsp;renderer:&nbsp;apply&nbsp;patches&nbsp;to&nbsp;the&nbsp;DOM from&nbsp;wasm | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Call&nbsp;JavaScript&nbsp;and&nbsp;the&nbsp;DOM&nbsp;from&nbsp;Rattle&nbsp;in the&nbsp;browser | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Run&nbsp;JavaScript&nbsp;and&nbsp;exchange&nbsp;messages&nbsp;with&nbsp;it | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Use&nbsp;custom&nbsp;elements&nbsp;and&nbsp;web&nbsp;components | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Set&nbsp;the&nbsp;page&nbsp;title,&nbsp;meta&nbsp;tags,&nbsp;links, scripts&nbsp;and&nbsp;stylesheets&nbsp;from&nbsp;components | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Static&nbsp;site&nbsp;generation&nbsp;and&nbsp;incremental regeneration | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Stream&nbsp;server-rendered&nbsp;HTML&nbsp;as&nbsp;suspense boundaries&nbsp;resolve | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Server-driven&nbsp;UI:&nbsp;the&nbsp;app&nbsp;runs&nbsp;on&nbsp;the&nbsp;server and&nbsp;drives&nbsp;the&nbsp;browser&nbsp;over&nbsp;a&nbsp;socket | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Installable&nbsp;progressive&nbsp;web&nbsp;app&nbsp;with&nbsp;offline service&nbsp;worker | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Split&nbsp;the&nbsp;wasm&nbsp;bundle&nbsp;and&nbsp;load&nbsp;parts&nbsp;lazily | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |

<!-- /table -->

**دوال الخادم**

<!-- table:ui-15 -->

| Feature | Shared&nbsp;code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Server&nbsp;functions&nbsp;called&nbsp;from&nbsp;the&nbsp;client&nbsp;like local&nbsp;ones | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Server-sent&nbsp;events&nbsp;from&nbsp;a&nbsp;server&nbsp;function | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| WebSockets&nbsp;between&nbsp;client&nbsp;and&nbsp;server functions | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Streamed&nbsp;request&nbsp;and&nbsp;response&nbsp;bodies,&nbsp;and streamed&nbsp;file&nbsp;upload | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Form&nbsp;and&nbsp;multipart&nbsp;submissions&nbsp;to&nbsp;server functions | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Headers,&nbsp;cookies,&nbsp;query&nbsp;and&nbsp;full&nbsp;request access&nbsp;in&nbsp;server&nbsp;functions | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Middleware&nbsp;and&nbsp;auth&nbsp;on&nbsp;server&nbsp;functions | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Pick&nbsp;the&nbsp;wire&nbsp;format:&nbsp;JSON,&nbsp;CBOR, MessagePack,&nbsp;postcard | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Shared&nbsp;server&nbsp;state&nbsp;and&nbsp;a&nbsp;custom&nbsp;server around&nbsp;the&nbsp;app | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Code&nbsp;marked&nbsp;to&nbsp;run&nbsp;only&nbsp;on&nbsp;the&nbsp;server | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |

<!-- /table -->

**تطبيقات الحاسوب والهاتف**

<!-- table:ui-16 -->

| Feature | Shared&nbsp;code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Vibration&nbsp;and&nbsp;haptics | ⬜&nbsp;n/a | 🟩&nbsp;3/3&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | ⬜&nbsp;n/a | 🟩&nbsp;3/3&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints |
| Render&nbsp;the&nbsp;same&nbsp;components&nbsp;in&nbsp;a&nbsp;terminal | 🟩&nbsp;2/2&nbsp;checkpoints | ⬜&nbsp;n/a | 🟩&nbsp;3/3&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Share&nbsp;sheet | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Print&nbsp;a&nbsp;page | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;3/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| A&nbsp;desktop&nbsp;renderer:&nbsp;a&nbsp;native&nbsp;window&nbsp;on macOS,&nbsp;Windows&nbsp;and&nbsp;Linux | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;0/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Multiple&nbsp;windows,&nbsp;popups,&nbsp;zoom&nbsp;and&nbsp;window events | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;1/2&nbsp;checkpoints | 🟨&nbsp;0/8&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints |
| Camera&nbsp;and&nbsp;microphone | 🟨&nbsp;1/2&nbsp;checkpoints | 🟨&nbsp;1/2&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints |
| Icon&nbsp;in&nbsp;the&nbsp;system&nbsp;tray&nbsp;or&nbsp;menu&nbsp;bar | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| App&nbsp;menu&nbsp;bar&nbsp;with&nbsp;your&nbsp;own&nbsp;menus | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | ⬜&nbsp;n/a |
| A&nbsp;mobile&nbsp;renderer&nbsp;for&nbsp;iOS&nbsp;and&nbsp;Android | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints |
| A&nbsp;GPU-drawn&nbsp;native&nbsp;renderer&nbsp;with&nbsp;no&nbsp;web&nbsp;view | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints |
| Embed&nbsp;the&nbsp;UI&nbsp;in&nbsp;a&nbsp;game&nbsp;engine&nbsp;or&nbsp;a&nbsp;WGPU surface | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints |
| Call&nbsp;platform&nbsp;APIs&nbsp;from&nbsp;components (Kotlin/JNI,&nbsp;Swift/Objective-C) | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints |
| Bundle&nbsp;signed&nbsp;installers:&nbsp;.app,&nbsp;.dmg,&nbsp;.msi, .deb,&nbsp;.apk,&nbsp;.ipa | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints |
| Push&nbsp;notifications | 🟨&nbsp;0/2&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints |
| Fingerprint&nbsp;and&nbsp;face&nbsp;sign-in | 🟨&nbsp;0/2&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints | 🟨&nbsp;0/3&nbsp;checkpoints |

<!-- /table -->

يتيح كل من iPad وAndroid أيضًا فتح عدة نوافذ للتطبيق نفسه، وفي iPadOS 26 تمتلك التطبيقات شريط قوائم. يعتمد الاهتزاز (haptics) على Vibration API في الويب (ليس في كل المتصفحات)، وعلى لوحات لمس Mac، وعلى أجهزة Windows التي تدعمه. المصادر: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction)، [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem)، [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode)، [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API)، [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager)، [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**أدوات المطور**

<!-- table:ui-17 -->

| Feature | Shared&nbsp;code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| A&nbsp;CLI&nbsp;to&nbsp;create,&nbsp;serve&nbsp;and&nbsp;bundle&nbsp;an&nbsp;app | 🟩&nbsp;2/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Hot&nbsp;reload&nbsp;of&nbsp;markup&nbsp;while&nbsp;the&nbsp;app&nbsp;runs | 🟩&nbsp;2/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Formatter&nbsp;for&nbsp;markup&nbsp;inside&nbsp;the&nbsp;macro | 🟩&nbsp;2/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Translate&nbsp;HTML&nbsp;into&nbsp;the&nbsp;markup&nbsp;macro | 🟩&nbsp;2/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Lint&nbsp;hook&nbsp;rules&nbsp;(no&nbsp;hooks&nbsp;in&nbsp;conditionals&nbsp;or loops) | 🟩&nbsp;2/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| A&nbsp;keyboard-accessible&nbsp;row&nbsp;of&nbsp;dropdown&nbsp;menus inside&nbsp;an&nbsp;app | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Heavy&nbsp;work&nbsp;in&nbsp;a&nbsp;browser&nbsp;worker,&nbsp;so&nbsp;the&nbsp;page stays&nbsp;responsive | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Islands:&nbsp;only&nbsp;the&nbsp;interactive&nbsp;parts&nbsp;of&nbsp;a page&nbsp;are&nbsp;shipped&nbsp;and&nbsp;hydrated | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Cached&nbsp;server&nbsp;data&nbsp;with&nbsp;refetch&nbsp;and invalidation | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Show&nbsp;a&nbsp;change&nbsp;at&nbsp;once&nbsp;and&nbsp;take&nbsp;it&nbsp;back&nbsp;when the&nbsp;server&nbsp;refuses&nbsp;it | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Search&nbsp;and&nbsp;run&nbsp;commands&nbsp;from&nbsp;a keyboard-accessible&nbsp;dialog | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Histograms&nbsp;of&nbsp;measurements | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;2/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints | 🟨&nbsp;1/3&nbsp;checkpoints |
| Developer&nbsp;tools:&nbsp;logging&nbsp;and&nbsp;a&nbsp;dev&nbsp;overlay | 🟨&nbsp;3/4&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Test&nbsp;components&nbsp;headless&nbsp;and&nbsp;end&nbsp;to&nbsp;end&nbsp;in&nbsp;a browser | 🟨&nbsp;1/3&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Hot-patch&nbsp;compiled&nbsp;code&nbsp;while&nbsp;the&nbsp;app&nbsp;runs, keeping&nbsp;state | 🟨&nbsp;0/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Fetch&nbsp;ready-made&nbsp;components&nbsp;into&nbsp;a&nbsp;project from&nbsp;the&nbsp;CLI | 🟨&nbsp;0/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |

<!-- /table -->

**البنية التحتية: التشغيل والنشر**

<!-- table:infra -->

|   | Google&nbsp;Cloud | AWS | Azure | Oracle&nbsp;Cloud | Cloudflare | Backblaze | GitHub |
|---|---|---|---|---|---|---|---|
| Run&nbsp;containers | 🟩&nbsp;2/2&nbsp;features&nbsp;·&nbsp;Cloud&nbsp;Run | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;ECS | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Container&nbsp;Apps | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;Container&nbsp;Instances | 🟨&nbsp;1/3&nbsp;checkpoints&nbsp;·&nbsp;Containers | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Kubernetes | 🟨&nbsp;1/2&nbsp;checkpoints&nbsp;·&nbsp;GKE,&nbsp;deploy&nbsp;file&nbsp;ready | 🟨&nbsp;1/2&nbsp;checkpoints&nbsp;·&nbsp;EKS,&nbsp;deploy&nbsp;file&nbsp;ready | 🟨&nbsp;1/2&nbsp;checkpoints&nbsp;·&nbsp;AKS,&nbsp;deploy&nbsp;file&nbsp;ready | 🟨&nbsp;1/2&nbsp;checkpoints&nbsp;·&nbsp;OKE,&nbsp;deploy&nbsp;file&nbsp;ready | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Serverless&nbsp;functions | 🟨&nbsp;1/2&nbsp;checkpoints&nbsp;·&nbsp;Cloud&nbsp;Run&nbsp;functions | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;Lambda | 🟨&nbsp;1/2&nbsp;checkpoints&nbsp;·&nbsp;Azure&nbsp;Functions | 🟨&nbsp;1/2&nbsp;checkpoints&nbsp;·&nbsp;OCI&nbsp;Functions | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Workers | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Functions&nbsp;beside&nbsp;the&nbsp;CDN | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Service&nbsp;Extensions | 🟨&nbsp;3/6&nbsp;checkpoints&nbsp;·&nbsp;Lambda@Edge | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Workers | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Scheduled&nbsp;jobs | 🟨&nbsp;1/2&nbsp;checkpoints&nbsp;·&nbsp;Cloud&nbsp;Scheduler | 🟨&nbsp;1/2&nbsp;checkpoints&nbsp;·&nbsp;EventBridge | 🟨&nbsp;1/2&nbsp;checkpoints&nbsp;·&nbsp;Logic&nbsp;Apps | 🟨&nbsp;0/1&nbsp;checkpoints&nbsp;·&nbsp;Resource&nbsp;Scheduler | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Cron&nbsp;Triggers | ⬜&nbsp;n/a | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Actions&nbsp;schedule |
| Static&nbsp;site&nbsp;and&nbsp;CDN | 🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;Cloud&nbsp;CDN | 🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;S3,&nbsp;CloudFront | 🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;Front&nbsp;Door | 🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;Object&nbsp;Storage | 🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;Workers,&nbsp;Pages | 🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;B2 | 🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;Pages |
| Container&nbsp;registry | 🟨&nbsp;2/4&nbsp;checkpoints&nbsp;·&nbsp;Artifact&nbsp;Registry | 🟨&nbsp;2/4&nbsp;checkpoints&nbsp;·&nbsp;ECR | 🟨&nbsp;2/4&nbsp;checkpoints&nbsp;·&nbsp;ACR | 🟨&nbsp;2/4&nbsp;checkpoints&nbsp;·&nbsp;OCIR | 🟨&nbsp;2/4&nbsp;checkpoints&nbsp;·&nbsp;Containers&nbsp;registry | ⬜&nbsp;n/a | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;ghcr.io |
| Logs&nbsp;and&nbsp;metrics | 🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;Cloud&nbsp;Monitoring | 🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;CloudWatch | 🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;Azure&nbsp;Monitor | 🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;OCI&nbsp;Monitoring | 🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;Workers&nbsp;Logs | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Build&nbsp;and&nbsp;test&nbsp;images&nbsp;in&nbsp;CI | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Actions,&nbsp;x86-64&nbsp;and ARM64 |
| Deploy&nbsp;from&nbsp;CI | 🟨&nbsp;2/4&nbsp;checkpoints&nbsp;·&nbsp;from&nbsp;Actions | 🟨&nbsp;2/4&nbsp;checkpoints&nbsp;·&nbsp;from&nbsp;Actions | 🟨&nbsp;2/4&nbsp;checkpoints&nbsp;·&nbsp;from&nbsp;Actions | 🟨&nbsp;2/4&nbsp;checkpoints&nbsp;·&nbsp;from&nbsp;Actions | 🟨&nbsp;2/4&nbsp;checkpoints&nbsp;·&nbsp;from&nbsp;Actions | ⬜&nbsp;n/a | 🟨&nbsp;2/4&nbsp;checkpoints&nbsp;·&nbsp;the&nbsp;action&nbsp;itself |
| Setup&nbsp;as&nbsp;code | 🟨&nbsp;2/4&nbsp;checkpoints | 🟨&nbsp;2/4&nbsp;checkpoints | 🟨&nbsp;2/4&nbsp;checkpoints | 🟨&nbsp;2/4&nbsp;checkpoints | 🟨&nbsp;2/4&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a |

<!-- /table -->

**البنية التحتية: التخزين وقواعد البيانات والطوابير والذكاء الاصطناعي**

<!-- table:infra-data -->

|   | Google&nbsp;Cloud | AWS | Azure | Oracle&nbsp;Cloud | Cloudflare | Backblaze | GitHub |
|---|---|---|---|---|---|---|---|
| Object&nbsp;storage | 🟨&nbsp;3/4&nbsp;checkpoints&nbsp;·&nbsp;Cloud&nbsp;Storage | 🟨&nbsp;3/4&nbsp;checkpoints&nbsp;·&nbsp;S3 | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Blob&nbsp;Storage | 🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;Object&nbsp;Storage | 🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;R2 | 🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;B2 | ⬜&nbsp;n/a |
| Managed&nbsp;Postgres | 🟨&nbsp;4/5&nbsp;checkpoints&nbsp;·&nbsp;Cloud&nbsp;SQL | 🟨&nbsp;4/5&nbsp;checkpoints&nbsp;·&nbsp;RDS,&nbsp;Aurora | 🟨&nbsp;4/5&nbsp;checkpoints&nbsp;·&nbsp;Azure&nbsp;Database | 🟨&nbsp;4/5&nbsp;checkpoints&nbsp;·&nbsp;OCI&nbsp;PostgreSQL | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Message&nbsp;queues | 🟨&nbsp;3/4&nbsp;checkpoints&nbsp;·&nbsp;Pub/Sub | 🟨&nbsp;3/4&nbsp;checkpoints&nbsp;·&nbsp;SQS | 🟨&nbsp;3/4&nbsp;checkpoints&nbsp;·&nbsp;Service&nbsp;Bus | 🟨&nbsp;3/4&nbsp;checkpoints&nbsp;·&nbsp;OCI&nbsp;Queue | 🟨&nbsp;3/4&nbsp;checkpoints&nbsp;·&nbsp;Queues | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Secrets | 🟨&nbsp;2/4&nbsp;checkpoints&nbsp;·&nbsp;Secret&nbsp;Manager | 🟨&nbsp;2/4&nbsp;checkpoints&nbsp;·&nbsp;Secrets&nbsp;Manager | 🟨&nbsp;2/4&nbsp;checkpoints&nbsp;·&nbsp;Key&nbsp;Vault | 🟨&nbsp;2/4&nbsp;checkpoints&nbsp;·&nbsp;OCI&nbsp;Vault | 🟨&nbsp;2/4&nbsp;checkpoints&nbsp;·&nbsp;Secrets&nbsp;Store | ⬜&nbsp;n/a | 🟨&nbsp;2/4&nbsp;checkpoints&nbsp;·&nbsp;Actions&nbsp;secrets |
| Document&nbsp;and&nbsp;key-value&nbsp;database | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Firestore | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;DynamoDB | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Cosmos&nbsp;DB | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;OCI&nbsp;NoSQL | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Workers&nbsp;KV | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Data&nbsp;warehouse | 🟨&nbsp;3/6&nbsp;checkpoints&nbsp;·&nbsp;BigQuery | 🟨&nbsp;3/6&nbsp;checkpoints&nbsp;·&nbsp;Redshift | 🟨&nbsp;3/6&nbsp;checkpoints&nbsp;·&nbsp;Synapse | 🟨&nbsp;3/6&nbsp;checkpoints&nbsp;·&nbsp;Autonomous&nbsp;Data Warehouse | 🟨&nbsp;3/6&nbsp;checkpoints&nbsp;·&nbsp;Basin&nbsp;SQL | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Hosted&nbsp;AI&nbsp;models | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;Vertex&nbsp;AI | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;Bedrock | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;Azure&nbsp;OpenAI | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;OCI&nbsp;Generative&nbsp;AI | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;Workers&nbsp;AI | ⬜&nbsp;n/a | ⬜&nbsp;n/a |

<!-- /table -->

**البنية التحتية: لدى مزود واحد فقط**

<!-- table:infra-own -->

|   | Google&nbsp;Cloud | AWS | Azure | Oracle&nbsp;Cloud | Cloudflare | Backblaze | GitHub |
|---|---|---|---|---|---|---|---|
| Spanner&nbsp;database | 🟨&nbsp;3/4&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Aurora&nbsp;DSQL&nbsp;database | ⬜&nbsp;n/a | 🟨&nbsp;0/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Autonomous&nbsp;Database | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&nbsp;0/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Durable&nbsp;Objects:&nbsp;state&nbsp;beside&nbsp;the&nbsp;code | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&nbsp;0/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| D1:&nbsp;SQLite&nbsp;as&nbsp;a&nbsp;service | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&nbsp;0/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Native&nbsp;B2&nbsp;API | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&nbsp;4/5&nbsp;checkpoints | ⬜&nbsp;n/a |
| Publish&nbsp;a&nbsp;release | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;Releases |

<!-- /table -->

**تسجيل الدخول والحسابات والحفظ السحابي**

<!-- table:sign-in -->

| Provider | Website&nbsp;sign-in | App&nbsp;sign-in | Auth:&nbsp;who&nbsp;it&nbsp;is | Name&nbsp;and&nbsp;email | Stay&nbsp;signed&nbsp;in | Revoke&nbsp;access | Cloud&nbsp;save | Game&nbsp;scores |
|---|---|---|---|---|---|---|---|---|
| Google | 🟨&nbsp;0/2&nbsp;checkpoints | 🟨&nbsp;0/2&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;ID&nbsp;token | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Drive,&nbsp;Play&nbsp;Games | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Play&nbsp;Games |
| Apple | 🟨&nbsp;0/2&nbsp;checkpoints | 🟨&nbsp;0/2&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;ID&nbsp;token | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;first&nbsp;time&nbsp;only | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;iCloud | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Game&nbsp;Center |
| Microsoft | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Entra&nbsp;ID | 🟨&nbsp;2/5&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;ID&nbsp;token | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;all&nbsp;sessions | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;OneDrive,&nbsp;Xbox | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Xbox |
| GitHub | 🟨&nbsp;0/2&nbsp;checkpoints | 🟨&nbsp;2/5&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;asks&nbsp;its&nbsp;API | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Facebook | 🟨&nbsp;0/2&nbsp;checkpoints | 🟨&nbsp;2/5&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;ID&nbsp;token | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;long-lived&nbsp;token | 🟩&nbsp;2/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Amazon | 🟨&nbsp;0/2&nbsp;checkpoints | 🟨&nbsp;2/5&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;asks&nbsp;its&nbsp;API | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| X | 🟨&nbsp;0/2&nbsp;checkpoints | 🟨&nbsp;2/5&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;asks&nbsp;its&nbsp;API | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Discord | 🟨&nbsp;0/2&nbsp;checkpoints | 🟨&nbsp;2/5&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;ID&nbsp;token | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| LinkedIn | 🟨&nbsp;0/2&nbsp;checkpoints | 🟨&nbsp;2/5&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;ID&nbsp;token | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;partners&nbsp;only | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| GitLab | 🟨&nbsp;0/2&nbsp;checkpoints | 🟨&nbsp;2/5&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;ID&nbsp;token | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Steam | 🟨&nbsp;0/2&nbsp;checkpoints | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;session&nbsp;ticket | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Steam&nbsp;ID | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;name&nbsp;only | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Steam&nbsp;Cloud | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Steamworks |
| Any&nbsp;other&nbsp;OpenID&nbsp;provider | 🟩&nbsp;2/2&nbsp;checkpoints | 🟨&nbsp;2/5&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;ID&nbsp;token | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Email&nbsp;and&nbsp;password | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;bearer&nbsp;token | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;our&nbsp;own&nbsp;token | ⬜&nbsp;n/a | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;session | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;ends&nbsp;sessions | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;your&nbsp;server | ⬜&nbsp;n/a |
| Passkey | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;signature | ⬜&nbsp;n/a | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;session | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;ends&nbsp;sessions | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Authenticator&nbsp;app&nbsp;code | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;second&nbsp;step | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;second&nbsp;step | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |

<!-- /table -->

تعني n/a أن توثيق المزوّد لا يذكر هذه الميزة. لا تُصدر GitHub وAmazon وX رمز ID token للمستخدم، لذا سيستعلم Rattle عبر واجهاتها البرمجية عن هوية مَن سجّل الدخول. كما لا توثّق Amazon وLinkedIn طريقة لإلغاء الصلاحية برمجيًا. يُتابَع العمل في #70. المصادر: [Google](https://developers.google.com/identity/openid-connect/openid-connect)، [Apple](https://developer.apple.com/documentation/signinwithapplerestapi)، [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc)، [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps)، [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html)، [Steam](https://partner.steamgames.com/doc/features/auth)، [Play Games saves](https://developer.android.com/games/pgs/savedgames)، [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account)، [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder)، [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage)، [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**الشرائح وPython وPyTorch: الترجمة والتشغيل**

<!-- table:chips-run -->

|   | NVIDIA | AMD | Intel | Apple | Google&nbsp;TPU | AWS&nbsp;Trainium&nbsp;/&nbsp;Inferentia | RISC-V | Python | PyTorch |
|---|---|---|---|---|---|---|---|---|---|
| Compile&nbsp;Rattle&nbsp;code&nbsp;for&nbsp;it | 🟨&nbsp;1/3&nbsp;checkpoints&nbsp;·&nbsp;PTX | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;GPU&nbsp;code&nbsp;object | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;SPIR-V | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;SPIR-V,&nbsp;translated | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;StableHLO | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;StableHLO | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Linux&nbsp;programs | 🟨&nbsp;1/4&nbsp;checkpoints&nbsp;·&nbsp;extension&nbsp;module | 🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;custom&nbsp;operator |
| Load&nbsp;a&nbsp;program&nbsp;and&nbsp;launch&nbsp;it | 🟨&nbsp;1/3&nbsp;checkpoints&nbsp;·&nbsp;CUDA&nbsp;driver | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;HIP | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Level&nbsp;Zero | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Metal | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;PJRT | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Neuron&nbsp;runtime | ⬜&nbsp;n/a | 🟨&nbsp;1/4&nbsp;checkpoints&nbsp;·&nbsp;import | 🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;torch.ops |
| One&nbsp;kernel&nbsp;source&nbsp;for&nbsp;every&nbsp;chip | 🟨&nbsp;0/2&nbsp;checkpoints | 🟨&nbsp;0/2&nbsp;checkpoints | 🟨&nbsp;0/2&nbsp;checkpoints | 🟨&nbsp;0/2&nbsp;checkpoints | 🟨&nbsp;0/2&nbsp;checkpoints | 🟨&nbsp;0/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;CPU&nbsp;and&nbsp;GPU |
| Hand-tuned&nbsp;kernels | 🟨&nbsp;1/2&nbsp;checkpoints&nbsp;·&nbsp;PTX | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;HIP | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;SYCL,&nbsp;SPIR-V | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Metal&nbsp;shaders | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Pallas | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;NKI | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Copy&nbsp;data&nbsp;in&nbsp;and&nbsp;out | 🟨&nbsp;1/3&nbsp;checkpoints&nbsp;·&nbsp;CUDA&nbsp;driver | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;HIP | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Level&nbsp;Zero | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Metal&nbsp;buffers | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;PJRT&nbsp;buffers | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Neuron&nbsp;runtime | ⬜&nbsp;n/a | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;buffer&nbsp;protocol | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;tensors |
| Share&nbsp;memory,&nbsp;no&nbsp;copy | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;managed&nbsp;memory | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;managed&nbsp;memory | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;shared&nbsp;USM | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;shared&nbsp;buffers | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;NumPy,&nbsp;DLPack | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;DLPack |
| Pinned&nbsp;memory&nbsp;for&nbsp;fast&nbsp;copies | 🟨&nbsp;1/3&nbsp;checkpoints&nbsp;·&nbsp;Rust&nbsp;host | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;HIP | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Level&nbsp;Zero | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;pin\_memory |
| Launch&nbsp;without&nbsp;waiting | 🟩&nbsp;3/3&nbsp;checkpoints&nbsp;·&nbsp;streams | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;streams | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;command&nbsp;lists | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;command&nbsp;queues | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;PJRT | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Neuron&nbsp;runtime | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;device&nbsp;streams |
| Wait&nbsp;for&nbsp;work&nbsp;and&nbsp;time&nbsp;it | 🟩&nbsp;3/3&nbsp;checkpoints&nbsp;·&nbsp;events | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;events | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;events | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;shared&nbsp;events | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;PJRT | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Neuron&nbsp;runtime | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;device&nbsp;events |
| Shared&nbsp;memory&nbsp;and&nbsp;barriers | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;thread&nbsp;blocks | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;work&nbsp;groups | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;work&nbsp;groups | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;thread&nbsp;groups | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Atomic&nbsp;operations | 🟩&nbsp;3/3&nbsp;checkpoints&nbsp;·&nbsp;model&nbsp;only | 🟨&nbsp;0/2&nbsp;checkpoints | 🟨&nbsp;0/2&nbsp;checkpoints | 🟨&nbsp;0/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;A&nbsp;extension | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Clear&nbsp;errors&nbsp;from&nbsp;the&nbsp;chip | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints | ⬜&nbsp;n/a | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;exceptions | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;exceptions |

<!-- /table -->

يشير الخط الصغير إلى أدوات الشركة المصنّعة التي سيعتمد عليها Rattle. لا تُعد Python وPyTorch شريحتين: بل يوضّح عموداهما كيف يصل الأمر نفسه إلى الكود هناك. أما RISC-V فمعالج، لذا تعمل البرامج عليه مباشرة دون الحاجة إلى نسخ أي شيء إليه. يُتابَع العمل في #22 لمعالجات GPU، وفي #24 لـ TPU وTrainium وInferentia، وفي #14 لـ RISC-V، وفي #26 لـ Python وPyTorch. المصادر: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html)، [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html)، [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events)، [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**الشرائح وPython وPyTorch: الرياضيات والنماذج وتعدد الشرائح**

<!-- table:chips-maths -->

|   | NVIDIA | AMD | Intel | Apple | Google&nbsp;TPU | AWS&nbsp;Trainium&nbsp;/&nbsp;Inferentia | RISC-V | Python | PyTorch |
|---|---|---|---|---|---|---|---|---|---|
| 32-bit&nbsp;floats | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;FP32 | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;FP32 | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;FP32 | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;FP32 | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;FP32 | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;FP32 | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;F&nbsp;extension | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;float32 | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;float32 |
| 16-bit&nbsp;floats | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;FP16 | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;FP16,&nbsp;BF16 | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;FP16,&nbsp;BF16 | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;FP16,&nbsp;BF16 | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;BF16 | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;FP16,&nbsp;BF16 | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;FP16,&nbsp;BF16 | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;float16 | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;both |
| 8-bit&nbsp;integers | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;INT8 | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;INT8 | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;INT8 | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;INT8 | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;INT8 | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;INT8 | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;INT8 | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;int8 | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;int8 |
| Vector&nbsp;instructions | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;vector&nbsp;extension | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Matrix&nbsp;hardware | 🟨&nbsp;1/2&nbsp;checkpoints&nbsp;·&nbsp;tensor&nbsp;cores | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;matrix&nbsp;cores | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;XMX | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Metal&nbsp;tensors | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;through&nbsp;XLA | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;through&nbsp;Neuron | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Maths&nbsp;library | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;cuBLAS | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;rocBLAS | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;oneMKL | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Performance&nbsp;Shaders | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;NumPy&nbsp;arrays | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;tensors |
| Neural&nbsp;network&nbsp;library | 🟨&nbsp;1/2&nbsp;checkpoints&nbsp;·&nbsp;cuDNN | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;MIOpen | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;oneDNN | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;MPSGraph | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;StableHLO | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;StableHLO | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Add&nbsp;up&nbsp;a&nbsp;whole&nbsp;array | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;sum | 🟨&nbsp;0/2&nbsp;checkpoints | 🟨&nbsp;0/2&nbsp;checkpoints | 🟨&nbsp;0/2&nbsp;checkpoints | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;StableHLO | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;StableHLO | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Run&nbsp;an&nbsp;exported&nbsp;model | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;through&nbsp;XLA | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;through&nbsp;XLA | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;through&nbsp;XLA | ⬜&nbsp;n/a | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;StableHLO | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;StableHLO | ⬜&nbsp;n/a | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;JAX | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;torch.export |
| Several&nbsp;chips&nbsp;in&nbsp;one&nbsp;machine | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints | 🟩&nbsp;2/2&nbsp;checkpoints | ⬜&nbsp;n/a | 🟨&nbsp;0/2&nbsp;checkpoints | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;NeuronLink | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;torch.distributed |
| Several&nbsp;machines | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;NCCL | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;RCCL | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;oneCCL | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;RDMA,&nbsp;Thunderbolt&nbsp;5 | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;TPU&nbsp;slices | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;UltraServers | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;torch.distributed |

<!-- /table -->

لا تنشر TPU وTrainium وInferentia مجموعات تعليماتها، لذلك يصل Rattle إليها عبر StableHLO ومترجماتها. المصادر: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html)، [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html)، [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html)، [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**الشرائح وPython وPyTorch: الأدوات والاختبارات والبراهين**

<!-- table:chips-checks -->

|   | NVIDIA | AMD | Intel | Apple | Google&nbsp;TPU | AWS&nbsp;Trainium&nbsp;/&nbsp;Inferentia | RISC-V | Python | PyTorch |
|---|---|---|---|---|---|---|---|---|---|
| Ready-made&nbsp;package | 🟨&nbsp;0/2&nbsp;checkpoints | 🟨&nbsp;0/2&nbsp;checkpoints | 🟨&nbsp;0/2&nbsp;checkpoints | 🟨&nbsp;0/2&nbsp;checkpoints | 🟨&nbsp;0/2&nbsp;checkpoints | 🟨&nbsp;0/2&nbsp;checkpoints | ⬜&nbsp;n/a | 🟨&nbsp;1/4&nbsp;checkpoints&nbsp;·&nbsp;wheel | 🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;wheel |
| Works&nbsp;in&nbsp;the&nbsp;maker's&nbsp;profiler | 🟩&nbsp;1/1&nbsp;checkpoints&nbsp;·&nbsp;Nsight | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;rocprofv3 | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;unitrace | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Instruments | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;XProf | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Neuron&nbsp;Explorer | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;torch.profiler |
| Works&nbsp;in&nbsp;the&nbsp;maker's&nbsp;debugger | 🟨&nbsp;1/2&nbsp;checkpoints&nbsp;·&nbsp;cuda-gdb | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;ROCgdb | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;gdb-oneapi | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Metal&nbsp;debugger | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;GDB | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Tests&nbsp;without&nbsp;the&nbsp;chip | 🟨&nbsp;1/2&nbsp;checkpoints&nbsp;·&nbsp;PTX&nbsp;model | 🟨&nbsp;0/2&nbsp;checkpoints | 🟨&nbsp;0/2&nbsp;checkpoints | 🟨&nbsp;0/2&nbsp;checkpoints | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;XLA&nbsp;on&nbsp;a&nbsp;CPU | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;XLA&nbsp;on&nbsp;a&nbsp;CPU | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;emulator | 🟨&nbsp;1/4&nbsp;checkpoints&nbsp;·&nbsp;pytest | 🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;pytest,&nbsp;CPU |
| Tests&nbsp;on&nbsp;the&nbsp;real&nbsp;chip&nbsp;in&nbsp;CI | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;run&nbsp;by&nbsp;hand | 🟨&nbsp;0/2&nbsp;checkpoints | 🟨&nbsp;0/2&nbsp;checkpoints | 🟨&nbsp;0/2&nbsp;checkpoints | 🟨&nbsp;0/2&nbsp;checkpoints | 🟨&nbsp;0/2&nbsp;checkpoints | 🟨&nbsp;0/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Formal&nbsp;model&nbsp;for&nbsp;proofs | 🟨&nbsp;3/5&nbsp;checkpoints&nbsp;·&nbsp;PTX | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;SPIR-V | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;SPIR-V | ⬜&nbsp;n/a | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;StableHLO | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;StableHLO | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;instruction&nbsp;set | ⬜&nbsp;n/a | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;StableHLO |
| No&nbsp;data&nbsp;races,&nbsp;checked | 🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;PTX&nbsp;model | 🟨&nbsp;0/2&nbsp;checkpoints | 🟨&nbsp;0/2&nbsp;checkpoints | 🟨&nbsp;0/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;no&nbsp;shared&nbsp;arrays | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;no&nbsp;shared&nbsp;arrays |
| Proof&nbsp;of&nbsp;the&nbsp;result | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;the&nbsp;kernel | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;the&nbsp;kernel | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;the&nbsp;kernel | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;the&nbsp;kernel | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;the&nbsp;program | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;the&nbsp;program | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;machine&nbsp;code | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;the&nbsp;Rattle&nbsp;code | 🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;the&nbsp;operator |

<!-- /table -->

مترجم الشركة المصنّعة ومشغّلها (driver) وشريحتها ضمن العناصر الموثوق بها، وليست مُبرهَنة.

**عبر المنظومة كلها**

<!-- table:stack-1 -->

| Part | Done | In&nbsp;development | All&nbsp;features |
|---|---|---|---|
| Everything | 🟨&nbsp;363/534&nbsp;features | 171 | 534 |
| Language | 🟨&nbsp;68/78&nbsp;features | 10 | 78 |
| Standard&nbsp;library | 🟨&nbsp;48/55&nbsp;features | 7 | 55 |
| Compiler | 🟨&nbsp;7/18&nbsp;features | 11 | 18 |
| Proofs | 🟨&nbsp;4/8&nbsp;features | 4 | 8 |
| Tools | 🟨&nbsp;24/33&nbsp;features | 9 | 33 |
| Front&nbsp;end&nbsp;and&nbsp;UI | 🟨&nbsp;157/180&nbsp;features | 23 | 180 |
| Backend&nbsp;and&nbsp;servers | 🟨&nbsp;32/38&nbsp;features | 6 | 38 |
| Cloud&nbsp;and&nbsp;infrastructure | 🟨&nbsp;15/72&nbsp;features | 57 | 72 |
| GPUs,&nbsp;accelerators&nbsp;and&nbsp;Python | 🟨&nbsp;8/52&nbsp;features | 44 | 52 |

<!-- /table -->

**اللغة: كل الميزات**

**مكتمل**

<!-- table:list-language-yes -->

| Feature | Status | Proved&nbsp;by,&nbsp;or&nbsp;what&nbsp;is&nbsp;missing | Done&nbsp;on | Issue |
|---|---|---|---|---|
| One&nbsp;owner&nbsp;per&nbsp;value,&nbsp;shared&nbsp;&amp;&nbsp;and&nbsp;exclusive &amp;mut&nbsp;borrows | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Structs,&nbsp;enums&nbsp;and&nbsp;pattern&nbsp;matching | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Generics&nbsp;and&nbsp;traits,&nbsp;with&nbsp;impl&nbsp;Trait&nbsp;and&nbsp;dyn | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Closures&nbsp;that&nbsp;capture&nbsp;by&nbsp;reference&nbsp;or&nbsp;by move | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| async&nbsp;fn,&nbsp;async&nbsp;blocks&nbsp;and&nbsp;await | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Macros&nbsp;by&nbsp;example&nbsp;(macro\_rules!) | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| #[derive]&nbsp;for&nbsp;the&nbsp;standard&nbsp;traits | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Threads,&nbsp;locks&nbsp;and&nbsp;atomics | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| static&nbsp;mut | 🟩&nbsp;2/2&nbsp;checkpoints | fn&nbsp;raw\_borrows | 2026-&#8288;12-&#8288;21 | #227 |
| include\_bytes!&nbsp;and&nbsp;include\_str! | 🟩&nbsp;2/2&nbsp;checkpoints | include\_bytes | 2026-&#8288;12-&#8288;22 | #231 |
| Call&nbsp;C&nbsp;functions,&nbsp;and&nbsp;be&nbsp;called&nbsp;from&nbsp;C | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Modules,&nbsp;use&nbsp;paths,&nbsp;glob&nbsp;imports&nbsp;and pub(crate)&nbsp;visibility | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| extern&nbsp;crate&nbsp;and&nbsp;paths&nbsp;into&nbsp;other&nbsp;crates | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Type&nbsp;aliases | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| const&nbsp;and&nbsp;static&nbsp;items | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Thread-local&nbsp;statics | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| const&nbsp;fn&nbsp;evaluated&nbsp;at&nbsp;compile&nbsp;time | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Inline&nbsp;const&nbsp;blocks | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Const&nbsp;generic&nbsp;parameters | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Default&nbsp;type&nbsp;parameters | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| where&nbsp;clauses&nbsp;and&nbsp;supertraits | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Associated&nbsp;types&nbsp;and&nbsp;constants | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Bounds&nbsp;on&nbsp;associated&nbsp;types&nbsp;in&nbsp;place | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Generic&nbsp;associated&nbsp;types | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Higher-ranked&nbsp;trait&nbsp;bounds | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| impl&nbsp;Trait&nbsp;in&nbsp;argument&nbsp;and&nbsp;return&nbsp;position | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Precise&nbsp;capturing&nbsp;of&nbsp;impl&nbsp;Trait | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| impl&nbsp;Trait&nbsp;and&nbsp;async&nbsp;fn&nbsp;in&nbsp;traits | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Trait&nbsp;objects&nbsp;and&nbsp;upcasting&nbsp;to&nbsp;a&nbsp;supertrait | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Any&nbsp;and&nbsp;downcasting | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| ?Sized&nbsp;bounds&nbsp;over&nbsp;slices,&nbsp;str&nbsp;and&nbsp;dyn | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Operator&nbsp;overloading&nbsp;with&nbsp;Add,&nbsp;Index,&nbsp;Deref and&nbsp;the&nbsp;rest | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| From,&nbsp;Into,&nbsp;TryFrom,&nbsp;FromStr,&nbsp;AsRef&nbsp;and Borrow | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Destructors&nbsp;and&nbsp;drop&nbsp;order | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Pinning | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| unsafe&nbsp;blocks,&nbsp;unsafe&nbsp;fn&nbsp;and&nbsp;unsafe&nbsp;traits | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| unsafe&nbsp;extern&nbsp;blocks | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Raw&nbsp;pointers&nbsp;and&nbsp;raw&nbsp;references | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Function&nbsp;pointers | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Functions&nbsp;that&nbsp;never&nbsp;return | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Importing&nbsp;a&nbsp;variadic&nbsp;C&nbsp;function | 🟩&nbsp;2/2&nbsp;checkpoints | fn&nbsp;printf | 2026-&#8288;12-&#8288;22 | #879 |
| let-else | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| let&nbsp;chains&nbsp;in&nbsp;if&nbsp;and&nbsp;while | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| while&nbsp;let&nbsp;loops | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Labeled&nbsp;loops&nbsp;and&nbsp;blocks,&nbsp;break&nbsp;with&nbsp;a&nbsp;value | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| The&nbsp;?&nbsp;operator&nbsp;on&nbsp;Result&nbsp;and&nbsp;Option | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| main&nbsp;returning&nbsp;a&nbsp;Result | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Struct&nbsp;update&nbsp;syntax | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Explicit&nbsp;enum&nbsp;discriminants&nbsp;and&nbsp;integer reprs | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Transparent&nbsp;newtypes | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Match&nbsp;guards&nbsp;and&nbsp;or-patterns | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| @&nbsp;bindings | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Slice&nbsp;patterns&nbsp;with&nbsp;rest | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Inclusive&nbsp;and&nbsp;exclusive&nbsp;range&nbsp;patterns | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Byte,&nbsp;raw,&nbsp;C-string&nbsp;and&nbsp;char&nbsp;literals | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Every&nbsp;integer&nbsp;width&nbsp;up&nbsp;to&nbsp;128&nbsp;bits,&nbsp;f32&nbsp;and f64 | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Local&nbsp;type&nbsp;inference | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Conditional&nbsp;compilation | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Unit&nbsp;tests&nbsp;and&nbsp;should\_panic | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| inline,&nbsp;cold,&nbsp;track\_caller,&nbsp;no\_mangle&nbsp;and export\_name | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Macro&nbsp;fragments&nbsp;and&nbsp;repetitions | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| env!,&nbsp;option\_env!,&nbsp;concat!,&nbsp;stringify!, include\_str!,&nbsp;offset\_of! | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| format!,&nbsp;println!,&nbsp;write!&nbsp;with&nbsp;{:?},&nbsp;{:#?}, widths&nbsp;and&nbsp;radixes | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Variables&nbsp;named&nbsp;inside&nbsp;format&nbsp;strings | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Tuples&nbsp;and&nbsp;parameter&nbsp;lists&nbsp;of&nbsp;any&nbsp;length | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Non-exhaustive&nbsp;types | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Several&nbsp;named&nbsp;impls&nbsp;of&nbsp;one&nbsp;trait&nbsp;for&nbsp;one type | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Linear&nbsp;types&nbsp;that&nbsp;must&nbsp;be&nbsp;used&nbsp;up | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |

<!-- /table -->

**قيد العمل**

<!-- table:list-language-dev -->

| Feature | Status | Proved&nbsp;by,&nbsp;or&nbsp;what&nbsp;is&nbsp;missing | Done&nbsp;on | Issue |
|---|---|---|---|---|
| Editions&nbsp;2015,&nbsp;2018&nbsp;and&nbsp;2021&nbsp;for&nbsp;.rs&nbsp;files | 🟨&nbsp;7/9&nbsp;checkpoints | Left:&nbsp;use&nbsp;\*&nbsp;for&nbsp;the&nbsp;root&nbsp;in&nbsp;2015;&nbsp;names&nbsp;of 2015&nbsp;that&nbsp;are&nbsp;keywords&nbsp;since |  | #1500 |
| async&nbsp;closures&nbsp;that&nbsp;lend&nbsp;their&nbsp;captures,&nbsp;and AsyncFn | 🟨&nbsp;0/2&nbsp;checkpoints | AsyncFn,&nbsp;AsyncFnMut&nbsp;and&nbsp;AsyncFnOnce&nbsp;bounds work&nbsp;(rattle/tests/dialect/async\_bounds). REFERENCE.md:&nbsp;an&nbsp;async&nbsp;closure&nbsp;can't&nbsp;lend its&nbsp;captures&nbsp;to&nbsp;its&nbsp;future&nbsp;yet,&nbsp;so&nbsp;one&nbsp;that changes&nbsp;a&nbsp;capture&nbsp;is&nbsp;only&nbsp;AsyncFnOnce. |  | #225 |
| Procedural&nbsp;macros&nbsp;(derive,&nbsp;attribute&nbsp;and function-like) | 🟨&nbsp;0/2&nbsp;checkpoints | REFERENCE.md&nbsp;lists&nbsp;procedural&nbsp;macros&nbsp;as missing.&nbsp;Needs&nbsp;a&nbsp;design&nbsp;(an&nbsp;RFC)&nbsp;first. |  | #226 |
| union&nbsp;types | 🟨&nbsp;0/2&nbsp;checkpoints | A&nbsp;union&nbsp;is&nbsp;defined,&nbsp;made&nbsp;from&nbsp;one&nbsp;field,&nbsp;and read&nbsp;and&nbsp;written&nbsp;by&nbsp;field&nbsp;in&nbsp;unsafe&nbsp;code (tests/dialect/unions).&nbsp;It&nbsp;can't&nbsp;be&nbsp;matched, held&nbsp;by&nbsp;a&nbsp;constant&nbsp;or&nbsp;passed&nbsp;to&nbsp;C&nbsp;by&nbsp;value, and&nbsp;fields&nbsp;of&nbsp;different&nbsp;types&nbsp;must&nbsp;have sizes&nbsp;known&nbsp;where&nbsp;it&nbsp;is&nbsp;declared. |  | #228 |
| repr(C)&nbsp;and&nbsp;repr(packed)&nbsp;layouts | 🟨&nbsp;0/2&nbsp;checkpoints | repr(C)&nbsp;works&nbsp;on&nbsp;structs&nbsp;and&nbsp;on&nbsp;enums,&nbsp;and repr(packed)&nbsp;and&nbsp;repr(packed(N))&nbsp;on&nbsp;structs, tested&nbsp;in&nbsp;rattle/tests/dialect/c\_layouts against&nbsp;rustc's&nbsp;sizes&nbsp;and&nbsp;offsets.&nbsp;A&nbsp;packed struct's&nbsp;field&nbsp;that&nbsp;needs&nbsp;more&nbsp;alignment than&nbsp;N&nbsp;is&nbsp;kept&nbsp;as&nbsp;bytes&nbsp;and&nbsp;copied&nbsp;in&nbsp;and out,&nbsp;which&nbsp;no&nbsp;contract&nbsp;covers.&nbsp;It&nbsp;has&nbsp;to&nbsp;be Copy&nbsp;and&nbsp;of&nbsp;a&nbsp;type&nbsp;that&nbsp;isn't&nbsp;generic,&nbsp;a tuple&nbsp;or&nbsp;pinned,&nbsp;N&nbsp;has&nbsp;to&nbsp;be&nbsp;under&nbsp;16,&nbsp;and no&nbsp;constant&nbsp;can&nbsp;hold&nbsp;the&nbsp;struct.&nbsp;Still refused:&nbsp;a&nbsp;repr(C)&nbsp;enum&nbsp;where&nbsp;a&nbsp;variant's first&nbsp;field&nbsp;needs&nbsp;less&nbsp;alignment&nbsp;than another&nbsp;variant's&nbsp;fields.&nbsp;MIR&nbsp;has&nbsp;no&nbsp;layout rule&nbsp;for&nbsp;it. |  | #229 |
| Inline&nbsp;assembly&nbsp;(asm!)&nbsp;and&nbsp;core::arch intrinsics | 🟨&nbsp;0/2&nbsp;checkpoints | REFERENCE.md&nbsp;lists&nbsp;both&nbsp;as&nbsp;missing. std::arch&nbsp;has&nbsp;a&nbsp;few&nbsp;x86-64&nbsp;functions&nbsp;in portable&nbsp;code,&nbsp;so&nbsp;that&nbsp;code&nbsp;with&nbsp;a&nbsp;path&nbsp;for them&nbsp;builds&nbsp;(#2077).&nbsp;SIMD&nbsp;and&nbsp;GPU&nbsp;work&nbsp;want core::arch. |  | #230 |
| Build&nbsp;scripts&nbsp;that&nbsp;run&nbsp;before&nbsp;a&nbsp;crate compiles | 🟨&nbsp;0/2&nbsp;checkpoints | REFERENCE.md&nbsp;lists&nbsp;build&nbsp;scripts&nbsp;as&nbsp;missing; tied&nbsp;to&nbsp;the&nbsp;package&nbsp;manager&nbsp;design (rfcs/0157-packages.md). |  | #232 |
| Overflow&nbsp;checks&nbsp;that&nbsp;do&nbsp;not&nbsp;stop&nbsp;loops&nbsp;from vectorizing | 🟨&nbsp;0/2&nbsp;checkpoints | Overflow&nbsp;checks&nbsp;keep&nbsp;a&nbsp;matmul&nbsp;loop&nbsp;scalar, 10-11x&nbsp;slower&nbsp;than&nbsp;Rust. |  | #108 |
| #[link],&nbsp;extern&nbsp;"system"&nbsp;and&nbsp;statics&nbsp;in extern&nbsp;blocks | 🟨&nbsp;0/2&nbsp;checkpoints | Statics&nbsp;in&nbsp;extern&nbsp;"C"&nbsp;blocks&nbsp;work&nbsp;on&nbsp;x86-64 Linux&nbsp;(tests/ffi/statics).&nbsp;REFERENCE.md lists&nbsp;#[link]&nbsp;and&nbsp;extern&nbsp;"system"&nbsp;as refused. |  | #886 |
| Volatile&nbsp;memory&nbsp;access&nbsp;and&nbsp;a&nbsp;custom&nbsp;global allocator | 🟨&nbsp;0/2&nbsp;checkpoints | Volatile&nbsp;reads&nbsp;and&nbsp;writes&nbsp;work (rattle/tests/dialect/volatile).&nbsp;GlobalAlloc is&nbsp;still&nbsp;refused. |  | #886 |

<!-- /table -->

**غير مخطط**

<!-- table:list-language-no -->

| Feature | Status | Proved&nbsp;by,&nbsp;or&nbsp;what&nbsp;is&nbsp;missing | Done&nbsp;on | Issue |
|---|---|---|---|---|
| Panics&nbsp;that&nbsp;unwind&nbsp;and&nbsp;run&nbsp;destructors | 🟥&nbsp;Not&nbsp;planned | By&nbsp;default&nbsp;a&nbsp;panic&nbsp;aborts&nbsp;and&nbsp;nothing unwinds,&nbsp;so&nbsp;proofs&nbsp;never&nbsp;need&nbsp;an&nbsp;unwind path,&nbsp;and&nbsp;catch\_unwind&nbsp;can't&nbsp;catch&nbsp;a&nbsp;panic. A&nbsp;program&nbsp;built&nbsp;with&nbsp;--unproved&nbsp;--panic unwind&nbsp;runs&nbsp;its&nbsp;destructors,&nbsp;and catch\_unwind,&nbsp;join&nbsp;and&nbsp;a&nbsp;poisoned&nbsp;lock&nbsp;work as&nbsp;in&nbsp;Rust&nbsp;(rfcs/2080-unwinding.md).&nbsp;The tests&nbsp;of&nbsp;stack/&nbsp;are&nbsp;built&nbsp;so.&nbsp;Four differences&nbsp;stay:&nbsp;a&nbsp;panic&nbsp;that&nbsp;leaves&nbsp;a destructor&nbsp;always&nbsp;ends&nbsp;that&nbsp;program,&nbsp;where Rust&nbsp;unwinds&nbsp;unless&nbsp;another&nbsp;panic&nbsp;runs&nbsp;the destructor,&nbsp;and&nbsp;so&nbsp;does&nbsp;one&nbsp;that&nbsp;leaves&nbsp;an async&nbsp;body,&nbsp;or&nbsp;some&nbsp;closures&nbsp;that&nbsp;own&nbsp;what they&nbsp;only&nbsp;read,&nbsp;and&nbsp;so&nbsp;do&nbsp;panic!&nbsp;and&nbsp;assert! in&nbsp;a&nbsp;crate&nbsp;that&nbsp;is&nbsp;not&nbsp;unconfined. |  |  |

<!-- /table -->

**المكتبة القياسية: كل الميزات**

**مكتمل**

<!-- table:list-library-yes -->

| Feature | Status | Proved&nbsp;by,&nbsp;or&nbsp;what&nbsp;is&nbsp;missing | Done&nbsp;on | Issue |
|---|---|---|---|---|
| Vec,&nbsp;String,&nbsp;HashMap,&nbsp;BTreeMap,&nbsp;VecDeque, BinaryHeap&nbsp;and&nbsp;sets | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Files&nbsp;and&nbsp;directories | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| TCP&nbsp;and&nbsp;UDP&nbsp;sockets,&nbsp;IP&nbsp;addresses,&nbsp;DNS lookup | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| mmap,&nbsp;mprotect&nbsp;and&nbsp;io\_uring&nbsp;on&nbsp;Linux | 🟩&nbsp;2/2&nbsp;checkpoints | a\_ring\_serves\_connections\_in\_the\_order\_in\_which\_they\_speak | 2027-&#8288;01-&#8288;01 | #239 |
| An&nbsp;async&nbsp;runtime:&nbsp;executor,&nbsp;timers&nbsp;and non-blocking&nbsp;sockets | 🟩&nbsp;2/2&nbsp;checkpoints | many\_streams\_progress\_at\_once\_on\_one\_thread | 2026-&#8288;12-&#8288;21 | #240 |
| Calendar&nbsp;dates,&nbsp;time&nbsp;zones&nbsp;and&nbsp;HTTP&nbsp;dates | 🟩&nbsp;2/2&nbsp;checkpoints | a\_zone\_file\_and\_its\_rule\_give\_the\_offset\_at\_each\_instant | 2026-&#8288;12-&#8288;20 | #241 |
| Monotonic&nbsp;and&nbsp;system&nbsp;clocks,&nbsp;durations | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Secure&nbsp;random&nbsp;numbers&nbsp;from&nbsp;the&nbsp;OS | 🟩&nbsp;2/2&nbsp;checkpoints | the\_real\_source\_gives\_fresh\_bytes\_for\_every\_size\_and\_past\_one\_read\_of\_the\_kernel | 2026-&#8288;12-&#8288;22 | #242 |
| SHA-2,&nbsp;HMAC&nbsp;and&nbsp;constant-time&nbsp;compare | 🟩&nbsp;2/2&nbsp;checkpoints | hmac\_known\_answers | 2026-&#8288;12-&#8288;20 | #243 |
| Option&nbsp;and&nbsp;Result&nbsp;with&nbsp;their&nbsp;combinators | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Iterator&nbsp;adapters:&nbsp;map,&nbsp;filter,&nbsp;zip,&nbsp;fold, flat\_map,&nbsp;peekable,&nbsp;step\_by,&nbsp;rev | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Slice&nbsp;methods:&nbsp;sort,&nbsp;binary\_search,&nbsp;chunks, windows | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| str&nbsp;and&nbsp;String:&nbsp;split,&nbsp;trim,&nbsp;parse,&nbsp;chars, char\_indices,&nbsp;UTF-8 | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| char&nbsp;methods&nbsp;and&nbsp;conversions | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Checked,&nbsp;wrapping&nbsp;and&nbsp;saturating&nbsp;arithmetic, bit&nbsp;counts,&nbsp;byte&nbsp;order | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Float&nbsp;math&nbsp;and&nbsp;constants | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Ordering,&nbsp;Reverse,&nbsp;Hash&nbsp;and&nbsp;Hasher | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Display&nbsp;and&nbsp;Debug,&nbsp;formatter&nbsp;builders | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| The&nbsp;Error&nbsp;trait&nbsp;and&nbsp;boxed&nbsp;errors | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Read,&nbsp;Write,&nbsp;BufRead,&nbsp;BufReader,&nbsp;BufWriter, Cursor,&nbsp;Seek,&nbsp;stdin&nbsp;and&nbsp;stdout | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Path,&nbsp;PathBuf,&nbsp;OsString,&nbsp;env::args&nbsp;and env::var | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| env::set\_var&nbsp;and&nbsp;env::remove\_var | 🟩&nbsp;2/2&nbsp;checkpoints | fn&nbsp;are\_listed | 2026-&#8288;12-&#8288;23 | #1152 |
| CString,&nbsp;CStr&nbsp;and&nbsp;OsStr | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Box,&nbsp;Rc,&nbsp;Arc,&nbsp;Weak&nbsp;and&nbsp;Cow | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Cell,&nbsp;RefCell,&nbsp;OnceCell | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Mutex,&nbsp;RwLock,&nbsp;Condvar,&nbsp;Barrier,&nbsp;Once, OnceLock,&nbsp;LazyLock | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Atomic&nbsp;integers&nbsp;and&nbsp;fences | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Channels&nbsp;between&nbsp;threads | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Scoped&nbsp;threads,&nbsp;park,&nbsp;sleep,&nbsp;yield, available\_parallelism | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Future,&nbsp;Waker&nbsp;and&nbsp;Context | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| mem::swap/take/replace,&nbsp;MaybeUninit, ManuallyDrop,&nbsp;NonNull,&nbsp;PhantomData | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Exit&nbsp;codes&nbsp;and&nbsp;panic&nbsp;hooks | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Portable&nbsp;SIMD&nbsp;vectors | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| IPv6&nbsp;addresses&nbsp;and&nbsp;DNS&nbsp;lookups | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Socket&nbsp;timeouts,&nbsp;non-blocking&nbsp;mode&nbsp;and shutdown | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Unix&nbsp;domain&nbsp;sockets:&nbsp;streams,&nbsp;listeners&nbsp;and datagrams | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite | 2026-&#8288;12-&#8288;23 |  |
| Directories,&nbsp;metadata,&nbsp;permissions,&nbsp;symlinks and&nbsp;canonical&nbsp;paths | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Telling&nbsp;whether&nbsp;a&nbsp;stream&nbsp;is&nbsp;a&nbsp;terminal | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Handling&nbsp;Unix&nbsp;signals | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Layouts&nbsp;and&nbsp;raw&nbsp;allocation | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Optimizer&nbsp;hints | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Array&nbsp;methods:&nbsp;map,&nbsp;from\_fn,&nbsp;iteration&nbsp;by value | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| The&nbsp;map&nbsp;entry&nbsp;API | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| VecDeque,&nbsp;BinaryHeap&nbsp;and&nbsp;LinkedList | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Regular&nbsp;expressions&nbsp;that&nbsp;search&nbsp;in&nbsp;time linear&nbsp;in&nbsp;the&nbsp;text | 🟩&nbsp;2/2&nbsp;checkpoints | the\_work\_grows\_with\_the\_text\_and\_not\_faster | 2027-&#8288;01-&#8288;01 | #2326 |
| Reading&nbsp;and&nbsp;writing&nbsp;XML | 🟩&nbsp;2/2&nbsp;checkpoints | the\_writer\_and\_reader\_round\_trip\_escaped\_utf8\_and\_child\_elements | 2027-&#8288;01-&#8288;01 | #2331 |
| Integers&nbsp;of&nbsp;any&nbsp;size&nbsp;and&nbsp;exact&nbsp;decimal numbers | 🟩&nbsp;2/2&nbsp;checkpoints | integer\_long\_division\_returns\_quotient\_and\_signed\_remainder | 2026-&#8288;12-&#8288;30 | #2334 |
| Writing&nbsp;PDF&nbsp;files | 🟩&nbsp;2/2&nbsp;checkpoints | the\_same\_pages\_and\_marks\_write\_the\_same\_bytes | 2027-&#8288;01-&#8288;01 | #2335 |

<!-- /table -->

**قيد العمل**

<!-- table:list-library-dev -->

| Feature | Status | Proved&nbsp;by,&nbsp;or&nbsp;what&nbsp;is&nbsp;missing | Done&nbsp;on | Issue |
|---|---|---|---|---|
| String,&nbsp;maps,&nbsp;Rc&nbsp;and&nbsp;Arc&nbsp;take&nbsp;an&nbsp;allocator | 🟨&nbsp;5/8&nbsp;checkpoints | Left:&nbsp;String;&nbsp;the&nbsp;maps;&nbsp;Arc |  | #238 |
| Every&nbsp;stable&nbsp;method&nbsp;of&nbsp;the&nbsp;usual&nbsp;std&nbsp;types | 🟨&nbsp;1/3&nbsp;checkpoints | Left:&nbsp;the&nbsp;rarer&nbsp;methods;&nbsp;an&nbsp;allocator&nbsp;for String&nbsp;and&nbsp;the&nbsp;maps&nbsp;and&nbsp;Arc |  | #881 |
| Parallel&nbsp;iterators&nbsp;over&nbsp;a&nbsp;pool&nbsp;of&nbsp;threads | 🟨&nbsp;3/5&nbsp;checkpoints | Left:&nbsp;lazy&nbsp;iterator&nbsp;adapters;&nbsp;a&nbsp;persistent work-stealing&nbsp;pool |  | #2328 |
| Reading&nbsp;and&nbsp;writing&nbsp;YAML | 🟨&nbsp;3/6&nbsp;checkpoints | Left:&nbsp;anchors&nbsp;and&nbsp;bounded&nbsp;alias&nbsp;expansion; block&nbsp;scalars;&nbsp;multiline&nbsp;flow&nbsp;and&nbsp;scalars |  | #2332 |
| Start&nbsp;a&nbsp;child&nbsp;process | 🟨&nbsp;0/2&nbsp;checkpoints | REFERENCE.md:&nbsp;the&nbsp;standard&nbsp;library&nbsp;can't start&nbsp;a&nbsp;process. |  | #237 |
| Backtraces&nbsp;that&nbsp;name&nbsp;the&nbsp;calls&nbsp;that&nbsp;led&nbsp;to&nbsp;a point | 🟨&nbsp;0/2&nbsp;checkpoints | On&nbsp;x86-64&nbsp;Linux&nbsp;it&nbsp;names&nbsp;the&nbsp;calls&nbsp;in&nbsp;every kind&nbsp;of&nbsp;build,&nbsp;without&nbsp;those&nbsp;that&nbsp;the optimizer&nbsp;inlined.&nbsp;It&nbsp;gives&nbsp;the&nbsp;file&nbsp;and line&nbsp;where&nbsp;each&nbsp;function&nbsp;is&nbsp;declared,&nbsp;if&nbsp;the program&nbsp;has&nbsp;debug&nbsp;information,&nbsp;but&nbsp;not&nbsp;yet the&nbsp;line&nbsp;of&nbsp;the&nbsp;call.&nbsp;Unsupported&nbsp;on Windows,&nbsp;macOS&nbsp;and&nbsp;in&nbsp;a&nbsp;browser. |  | #1494 |
| Semantic&nbsp;versions&nbsp;and&nbsp;their&nbsp;requirements | 🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;crate&nbsp;yet. |  | #2333 |

<!-- /table -->

**المترجم البرمجي: كل الميزات**

**مكتمل**

<!-- table:list-compiler-yes -->

| Feature | Status | Proved&nbsp;by,&nbsp;or&nbsp;what&nbsp;is&nbsp;missing | Done&nbsp;on | Issue |
|---|---|---|---|---|
| Compile&nbsp;a&nbsp;program&nbsp;to&nbsp;a&nbsp;native&nbsp;Linux&nbsp;x86-64 executable | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Error&nbsp;messages&nbsp;that&nbsp;name&nbsp;the&nbsp;cause&nbsp;and&nbsp;where | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Panic&nbsp;messages&nbsp;that&nbsp;say&nbsp;what&nbsp;went&nbsp;wrong (index&nbsp;and&nbsp;length) | 🟩&nbsp;2/2&nbsp;checkpoints | index&nbsp;out&nbsp;of&nbsp;bounds:&nbsp;the&nbsp;len&nbsp;is&nbsp;2&nbsp;but&nbsp;the index&nbsp;is&nbsp;2 | 2026-&#8288;12-&#8288;21 | #125 |
| Compile&nbsp;only&nbsp;the&nbsp;parts&nbsp;of&nbsp;a&nbsp;crate&nbsp;that changed | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite | 2026-&#8288;12-&#8288;23 |  |
| Optimized&nbsp;builds | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Run&nbsp;a&nbsp;program&nbsp;in&nbsp;an&nbsp;interpreter&nbsp;that&nbsp;checks undefined&nbsp;behavior | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Start&nbsp;a&nbsp;new&nbsp;crate&nbsp;from&nbsp;the&nbsp;command&nbsp;line | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |

<!-- /table -->

**قيد العمل**

<!-- table:list-compiler-dev -->

| Feature | Status | Proved&nbsp;by,&nbsp;or&nbsp;what&nbsp;is&nbsp;missing | Done&nbsp;on | Issue |
|---|---|---|---|---|
| A&nbsp;first&nbsp;hello&nbsp;world&nbsp;built&nbsp;and&nbsp;timed&nbsp;against Rust | 🟨&nbsp;2/5&nbsp;checkpoints | Left:&nbsp;built&nbsp;with&nbsp;a&nbsp;verified&nbsp;compiler;&nbsp;a check&nbsp;that&nbsp;fails&nbsp;when&nbsp;a&nbsp;number&nbsp;moves;&nbsp;the tutorial |  | #1371 |
| Cross-compile&nbsp;to&nbsp;iOS,&nbsp;Android&nbsp;and&nbsp;RISC-V through&nbsp;an&nbsp;LLVM&nbsp;backend&nbsp;(unproved) | 🟨&nbsp;1/6&nbsp;checkpoints | Left:&nbsp;L1&nbsp;integers&nbsp;on&nbsp;x86-64&nbsp;Linux;&nbsp;L2&nbsp;memory and&nbsp;structs;&nbsp;L3&nbsp;RISC-V&nbsp;Linux;&nbsp;L5&nbsp;iOS;&nbsp;L6 Android |  | #779 |
| Download&nbsp;a&nbsp;prebuilt&nbsp;compiler&nbsp;and&nbsp;checker | 🟨&nbsp;3/9&nbsp;checkpoints | Left:&nbsp;the&nbsp;release&nbsp;key&nbsp;set&nbsp;by&nbsp;the&nbsp;owner;&nbsp;the notices&nbsp;of&nbsp;everything&nbsp;linked&nbsp;into&nbsp;the compiler&nbsp;in&nbsp;the&nbsp;package;&nbsp;a&nbsp;published release;&nbsp;macOS&nbsp;-&nbsp;a&nbsp;package&nbsp;once&nbsp;the&nbsp;compiler runs&nbsp;there;&nbsp;the&nbsp;checker&nbsp;in&nbsp;the&nbsp;package; package&nbsp;managers |  | #1371 |
| Bootstrap&nbsp;the&nbsp;compiler&nbsp;from&nbsp;source&nbsp;and&nbsp;get the&nbsp;same&nbsp;bytes | 🟨&nbsp;0/2&nbsp;checkpoints | Two&nbsp;machines&nbsp;got&nbsp;the&nbsp;same&nbsp;bytes&nbsp;from&nbsp;source at&nbsp;163b03906 (rattle/docs/bootstrap-linux.md).&nbsp;The&nbsp;weekly bootstrap.yml&nbsp;now&nbsp;builds&nbsp;it&nbsp;twice&nbsp;and compares&nbsp;the&nbsp;bytes.&nbsp;It&nbsp;stays&nbsp;No&nbsp;until&nbsp;that has&nbsp;passed&nbsp;once. |  | #233 |
| Build&nbsp;a&nbsp;library&nbsp;that&nbsp;C&nbsp;can&nbsp;link:&nbsp;shared&nbsp;and static | 🟨&nbsp;0/2&nbsp;checkpoints | On&nbsp;x86-64&nbsp;Linux,&nbsp;rattle\_shared\_library&nbsp;makes a&nbsp;.so,&nbsp;and&nbsp;rattle\_static\_library&nbsp;or&nbsp;`rattle archive`&nbsp;an&nbsp;.a.&nbsp;There&nbsp;is&nbsp;no&nbsp;.dylib&nbsp;or&nbsp;.dll, and&nbsp;cargo-rattle&nbsp;can't&nbsp;ask&nbsp;for&nbsp;either. |  | #1363 |
| Link-time&nbsp;optimization&nbsp;across&nbsp;crates | 🟨&nbsp;0/2&nbsp;checkpoints | Each&nbsp;unit&nbsp;is&nbsp;optimized&nbsp;by&nbsp;itself. |  | #1364 |
| Profile-guided&nbsp;optimization | 🟨&nbsp;0/2&nbsp;checkpoints | There&nbsp;is&nbsp;no&nbsp;way&nbsp;to&nbsp;record&nbsp;a&nbsp;profile&nbsp;or&nbsp;to use&nbsp;one. |  | #1364 |
| Debug&nbsp;information:&nbsp;line&nbsp;tables&nbsp;and&nbsp;unwind tables | 🟨&nbsp;0/2&nbsp;checkpoints | REFERENCE.md:&nbsp;`rattle&nbsp;build&nbsp;--unproved&nbsp;-g` maps&nbsp;each&nbsp;function&nbsp;to&nbsp;the&nbsp;line&nbsp;of&nbsp;its&nbsp;`fn` and&nbsp;gives&nbsp;the&nbsp;types&nbsp;of&nbsp;its&nbsp;parameters&nbsp;and result,&nbsp;but&nbsp;does&nbsp;not&nbsp;map&nbsp;the&nbsp;statements inside&nbsp;or&nbsp;give&nbsp;local&nbsp;variables;&nbsp;no&nbsp;unwind tables,&nbsp;and&nbsp;proved&nbsp;builds&nbsp;have&nbsp;no&nbsp;line tables. |  | #234 |
| Machine-readable&nbsp;diagnostics&nbsp;for&nbsp;tools&nbsp;and agents | 🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;finished |  | #127 |
| Large&nbsp;return&nbsp;values&nbsp;as&nbsp;cheap&nbsp;as&nbsp;in&nbsp;Rust | 🟨&nbsp;0/2&nbsp;checkpoints | Large&nbsp;inline&nbsp;return&nbsp;values&nbsp;cost&nbsp;about&nbsp;2.5x in&nbsp;a&nbsp;router&nbsp;hot&nbsp;path. |  | #95 |
| Warnings&nbsp;and&nbsp;lint&nbsp;levels | 🟨&nbsp;0/2&nbsp;checkpoints | `rattle&nbsp;lint`&nbsp;finds&nbsp;unused&nbsp;variables, parameters,&nbsp;private&nbsp;items,&nbsp;imports&nbsp;and `mut`,&nbsp;and&nbsp;an&nbsp;unused&nbsp;Result&nbsp;or&nbsp;#[must\_use] of&nbsp;a&nbsp;function&nbsp;of&nbsp;the&nbsp;same&nbsp;crate,&nbsp;and&nbsp;a&nbsp;use of&nbsp;the&nbsp;crate's&nbsp;own&nbsp;deprecated&nbsp;items.&nbsp;It&nbsp;also finds&nbsp;code&nbsp;after&nbsp;a&nbsp;return,&nbsp;break&nbsp;or continue,&nbsp;needless&nbsp;parentheses&nbsp;and&nbsp;unusual names.&nbsp;It&nbsp;obeys&nbsp;allow,&nbsp;warn,&nbsp;deny,&nbsp;forbid and&nbsp;expect,&nbsp;and&nbsp;reports&nbsp;an&nbsp;unfulfilled #[expect]&nbsp;of&nbsp;unused\_variables&nbsp;and&nbsp;unused\_mut where&nbsp;it&nbsp;can&nbsp;be&nbsp;sure.&nbsp;Still&nbsp;missing: warnings&nbsp;from&nbsp;an&nbsp;ordinary&nbsp;build,&nbsp;an&nbsp;unused result&nbsp;or&nbsp;a&nbsp;deprecated&nbsp;item&nbsp;of&nbsp;another crate,&nbsp;#[must\_use]&nbsp;on&nbsp;a&nbsp;type,&nbsp;a&nbsp;deprecated field&nbsp;or&nbsp;method&nbsp;that&nbsp;needs&nbsp;types,&nbsp;code&nbsp;after a&nbsp;call&nbsp;that&nbsp;never&nbsp;returns,&nbsp;and&nbsp;an unfulfilled&nbsp;#[expect]&nbsp;of&nbsp;any&nbsp;other&nbsp;lint. |  | #878 |

<!-- /table -->

**غير مخطط**

<!-- table:list-compiler-no -->

| Feature | Status | Proved&nbsp;by,&nbsp;or&nbsp;what&nbsp;is&nbsp;missing | Done&nbsp;on | Issue |
|---|---|---|---|---|
| A&nbsp;stack&nbsp;overflow&nbsp;prints&nbsp;a&nbsp;message&nbsp;instead&nbsp;of a&nbsp;bare&nbsp;trap | 🟥&nbsp;Not&nbsp;planned | No&nbsp;write&nbsp;before&nbsp;the&nbsp;trap&nbsp;can&nbsp;be&nbsp;proved&nbsp;to come&nbsp;back,&nbsp;so&nbsp;the&nbsp;runtime&nbsp;stays&nbsp;silent&nbsp;(RFC 1309).&nbsp;`cargo&nbsp;rattle&nbsp;run`,&nbsp;`test`&nbsp;and `bench`&nbsp;say&nbsp;after&nbsp;the&nbsp;program&nbsp;what&nbsp;a&nbsp;trap without&nbsp;a&nbsp;panic&nbsp;message&nbsp;probably&nbsp;means. |  |  |

<!-- /table -->

**البراهين: كل الميزات**

**مكتمل**

<!-- table:list-proofs-yes -->

| Feature | Status | Proved&nbsp;by,&nbsp;or&nbsp;what&nbsp;is&nbsp;missing | Done&nbsp;on | Issue |
|---|---|---|---|---|
| Every&nbsp;program&nbsp;is&nbsp;proved&nbsp;free&nbsp;of&nbsp;undefined behavior | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Contracts:&nbsp;requires,&nbsp;ensures,&nbsp;invariants, total | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Proofs&nbsp;reach&nbsp;the&nbsp;machine&nbsp;code&nbsp;(assurance level&nbsp;A3) | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| AnTT,&nbsp;the&nbsp;small&nbsp;checker&nbsp;every&nbsp;proof&nbsp;goes through | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |

<!-- /table -->

**قيد العمل**

<!-- table:list-proofs-dev -->

| Feature | Status | Proved&nbsp;by,&nbsp;or&nbsp;what&nbsp;is&nbsp;missing | Done&nbsp;on | Issue |
|---|---|---|---|---|
| Contracts&nbsp;for&nbsp;the&nbsp;whole&nbsp;standard&nbsp;library | 🟨&nbsp;2/3&nbsp;checkpoints | Left:&nbsp;contracts&nbsp;for&nbsp;every&nbsp;module |  | #235 |
| A&nbsp;proved&nbsp;model&nbsp;of&nbsp;ARM64&nbsp;(A64)&nbsp;to&nbsp;carry proofs&nbsp;to&nbsp;ARM&nbsp;machine&nbsp;code | 🟨&nbsp;1/3&nbsp;checkpoints | Left:&nbsp;the&nbsp;rest&nbsp;of&nbsp;integer&nbsp;user&nbsp;mode;&nbsp;the same&nbsp;model&nbsp;in&nbsp;AnTT |  | #7 |
| Generated&nbsp;proofs&nbsp;that&nbsp;always&nbsp;check | 🟨&nbsp;0/2&nbsp;checkpoints | REFERENCE.md:&nbsp;some&nbsp;valid&nbsp;functions&nbsp;get&nbsp;'the proof&nbsp;generated&nbsp;doesn't&nbsp;check'. |  | #31 |
| Proofs&nbsp;of&nbsp;very&nbsp;large&nbsp;crates&nbsp;in&nbsp;one&nbsp;run | 🟨&nbsp;0/2&nbsp;checkpoints | REFERENCE.md:&nbsp;3,000&nbsp;generated&nbsp;functions&nbsp;take over&nbsp;half&nbsp;of&nbsp;AnTT's&nbsp;step&nbsp;limit. |  | #236 |

<!-- /table -->

**الأدوات: كل الميزات**

**مكتمل**

<!-- table:list-tooling-yes -->

| Feature | Status | Proved&nbsp;by,&nbsp;or&nbsp;what&nbsp;is&nbsp;missing | Done&nbsp;on | Issue |
|---|---|---|---|---|
| A&nbsp;source&nbsp;formatter&nbsp;whose&nbsp;output&nbsp;is&nbsp;proved&nbsp;to keep&nbsp;the&nbsp;program | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| A&nbsp;package&nbsp;manager:&nbsp;depend&nbsp;on&nbsp;other&nbsp;people's crates&nbsp;by&nbsp;version | 🟩&nbsp;2/2&nbsp;checkpoints | test\_a\_submitted\_package\_is\_found\_added\_by\_name\_and\_built\_into\_a\_program | 2027-&#8288;01-&#8288;01 | #1381 |
| A&nbsp;language&nbsp;server&nbsp;for&nbsp;AnTT&nbsp;proofs | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Syntax&nbsp;highlighting&nbsp;grammars&nbsp;(TextMate, tree-sitter) | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| antt&nbsp;check&nbsp;of&nbsp;a&nbsp;project&nbsp;writes&nbsp;the&nbsp;project YAML&nbsp;notes&nbsp;its&nbsp;repository&nbsp;lacks;&nbsp;they&nbsp;are mandatory | 🟩&nbsp;2/2&nbsp;checkpoints | a\_check\_of\_a\_project\_writes\_the\_missing\_notes | 2026-&#8288;12-&#8288;22 |  |
| Profiles&nbsp;that&nbsp;name&nbsp;inlined&nbsp;functions | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| One&nbsp;command&nbsp;that&nbsp;runs&nbsp;a&nbsp;crate's&nbsp;tests | 🟩&nbsp;2/2&nbsp;checkpoints | test\_runs\_every\_test\_target\_and\_sums\_the\_counts | 2026-&#8288;12-&#8288;22 | #245 |
| Tests,&nbsp;examples,&nbsp;benches&nbsp;and&nbsp;several programs&nbsp;in&nbsp;one&nbsp;package | 🟩&nbsp;2/2&nbsp;checkpoints | test\_bin\_and\_example\_each\_start\_the\_right\_program | 2026-&#8288;12-&#8288;23 | #1366 |
| API&nbsp;docs&nbsp;generated&nbsp;from&nbsp;doc&nbsp;comments | 🟩&nbsp;2/2&nbsp;checkpoints | each\_public\_module\_gets\_a\_page\_linked\_from\_its\_parent | 2026-&#8288;12-&#8288;21 | #246 |
| Doc&nbsp;links&nbsp;to&nbsp;enum&nbsp;variants&nbsp;and&nbsp;public&nbsp;named struct&nbsp;fields | 🟩&nbsp;2/2&nbsp;checkpoints | public\_type\_members\_have\_links\_on\_their\_types\_page | 2026-&#8288;12-&#8288;24 | #1801 |
| Benchmarks | 🟩&nbsp;2/2&nbsp;checkpoints | test\_a\_program\_is\_built\_with\_the\_library\_and\_timed\_and\_compared | 2026-&#8288;12-&#8288;23 | #880 |
| Code&nbsp;coverage&nbsp;reports | 🟩&nbsp;2/2&nbsp;checkpoints | test\_how\_often\_each\_line\_ran | 2026-&#8288;12-&#8288;24 | #880 |
| Fuzz&nbsp;testing&nbsp;of&nbsp;a&nbsp;user's&nbsp;crate | 🟩&nbsp;2/2&nbsp;checkpoints | test\_coverage\_leads\_to\_a\_panic\_behind\_five\_conditions | 2026-&#8288;12-&#8288;23 | #880 |
| Examples&nbsp;in&nbsp;doc&nbsp;comments&nbsp;run&nbsp;as&nbsp;tests | 🟩&nbsp;2/2&nbsp;checkpoints | test\_each\_example\_is\_built\_and\_run | 2026-&#8288;12-&#8288;23 | #880 |
| Hermetic&nbsp;builds&nbsp;of&nbsp;many&nbsp;crates | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Prove&nbsp;a&nbsp;program's&nbsp;largest&nbsp;stack&nbsp;depth | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Pack&nbsp;a&nbsp;package&nbsp;into&nbsp;an&nbsp;archive&nbsp;with&nbsp;its checksum | 🟩&nbsp;2/2&nbsp;checkpoints | test\_pack\_writes\_archive\_with\_manifest\_and\_sha256 | 2026-&#8288;12-&#8288;20 |  |
| Warn&nbsp;when&nbsp;a&nbsp;dependency&nbsp;has&nbsp;a&nbsp;known vulnerability | 🟩&nbsp;2/2&nbsp;checkpoints | test\_a\_known\_vulnerability\_in\_the\_lock\_exits\_nonzero | 2026-&#8288;12-&#8288;21 | #1156 |
| Add&nbsp;a&nbsp;dependency&nbsp;from&nbsp;the&nbsp;command&nbsp;line | 🟩&nbsp;2/2&nbsp;checkpoints | test\_add\_writes\_entry\_and\_rechecks\_sha256 | 2026-&#8288;12-&#8288;20 |  |
| Search&nbsp;the&nbsp;package&nbsp;index&nbsp;from&nbsp;the&nbsp;command line | 🟩&nbsp;2/2&nbsp;checkpoints | test\_an\_index\_address\_is\_searched\_through\_search\_json\_above\_index | 2027-&#8288;01-&#8288;01 | #1381 |
| Print&nbsp;the&nbsp;dependency&nbsp;graph | 🟩&nbsp;2/2&nbsp;checkpoints | test\_the\_tree\_is\_drawn\_like\_cargo\_tree | 2026-&#8288;12-&#8288;22 |  |
| Copy&nbsp;every&nbsp;dependency's&nbsp;source&nbsp;into&nbsp;the&nbsp;repo | 🟩&nbsp;2/2&nbsp;checkpoints | test\_every\_package\_is\_copied\_into\_its\_folder\_and\_the\_paths\_are\_printed | 2026-&#8288;12-&#8288;22 |  |
| Machine-readable&nbsp;package&nbsp;and&nbsp;dependency&nbsp;data | 🟩&nbsp;2/2&nbsp;checkpoints | test\_format\_version\_and\_one\_line | 2026-&#8288;12-&#8288;22 |  |
| A&nbsp;command&nbsp;that&nbsp;runs&nbsp;again&nbsp;after&nbsp;each&nbsp;change | 🟩&nbsp;2/2&nbsp;checkpoints | test\_a\_save\_starts\_one\_more\_run | 2026-&#8288;12-&#8288;28 |  |

<!-- /table -->

**قيد العمل**

<!-- table:list-tooling-dev -->

| Feature | Status | Proved&nbsp;by,&nbsp;or&nbsp;what&nbsp;is&nbsp;missing | Done&nbsp;on | Issue |
|---|---|---|---|---|
| Try&nbsp;the&nbsp;language&nbsp;in&nbsp;a&nbsp;browser | 🟨&nbsp;0/2&nbsp;checkpoints | stack/playground&nbsp;is&nbsp;a&nbsp;page&nbsp;of&nbsp;recorded examples.&nbsp;Neither&nbsp;the&nbsp;compiler&nbsp;nor&nbsp;antt&nbsp;runs in&nbsp;the&nbsp;browser. |  | #1370 |
| A&nbsp;language&nbsp;server&nbsp;for&nbsp;Rattle&nbsp;source&nbsp;in editors | 🟨&nbsp;0/2&nbsp;checkpoints | stack/lsp&nbsp;shows&nbsp;the&nbsp;compiler's&nbsp;errors&nbsp;as&nbsp;you type&nbsp;and&nbsp;answers&nbsp;hover,&nbsp;go&nbsp;to&nbsp;definition, completion,&nbsp;references&nbsp;and&nbsp;document&nbsp;symbols by&nbsp;name&nbsp;and&nbsp;scope.&nbsp;With&nbsp;rattle&nbsp;analysis, hover&nbsp;and&nbsp;go&nbsp;to&nbsp;definition&nbsp;can&nbsp;use&nbsp;the compiler's&nbsp;choice&nbsp;of&nbsp;method.&nbsp;Rename&nbsp;still refuses&nbsp;ambiguous&nbsp;calls.&nbsp;Code&nbsp;actions&nbsp;are missing.&nbsp;antt-lsp&nbsp;serves&nbsp;AnTT&nbsp;files. |  | #1163 |
| Editor&nbsp;help&nbsp;that&nbsp;knows&nbsp;types:&nbsp;methods,&nbsp;code actions,&nbsp;inlay&nbsp;hints&nbsp;and&nbsp;signature&nbsp;help | 🟨&nbsp;0/2&nbsp;checkpoints | With&nbsp;rattle&nbsp;analysis,&nbsp;stack/lsp&nbsp;can&nbsp;use&nbsp;the compiler's&nbsp;choice&nbsp;of&nbsp;method&nbsp;for&nbsp;hover&nbsp;and&nbsp;go to&nbsp;definition,&nbsp;and&nbsp;shows&nbsp;inferred&nbsp;scalar types.&nbsp;Signature&nbsp;help&nbsp;goes&nbsp;by&nbsp;names,&nbsp;and appears&nbsp;only&nbsp;where&nbsp;one&nbsp;function&nbsp;is&nbsp;certain. Code&nbsp;actions&nbsp;are&nbsp;missing. |  | #1365 |
| An&nbsp;agent&nbsp;toolkit&nbsp;for&nbsp;proofs&nbsp;(MCP&nbsp;server,&nbsp;CI action,&nbsp;benchmark) | 🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;finished |  | #128 |
| A&nbsp;linter&nbsp;with&nbsp;style&nbsp;and&nbsp;correctness&nbsp;checks | 🟨&nbsp;0/2&nbsp;checkpoints | Besides&nbsp;the&nbsp;compiler's&nbsp;own&nbsp;lints&nbsp;(see compiler-warnings),&nbsp;`rattle&nbsp;lint`&nbsp;has&nbsp;eleven of&nbsp;Clippy's&nbsp;by&nbsp;the&nbsp;same&nbsp;names:&nbsp;eq\_op, never\_loop,&nbsp;self\_assignment,&nbsp;collapsible\_if, collapsible\_else\_if,&nbsp;needless\_bool, needless\_return,&nbsp;redundant\_field\_names, redundant\_static\_lifetimes,&nbsp;unused\_unit&nbsp;and wildcard\_in\_or\_patterns,&nbsp;and&nbsp;the&nbsp;groups clippy::all,&nbsp;style,&nbsp;complexity&nbsp;and correctness.&nbsp;Clippy&nbsp;has&nbsp;several&nbsp;hundred.&nbsp;It also&nbsp;suggests&nbsp;loop&nbsp;for&nbsp;while&nbsp;true.&nbsp;It&nbsp;knows no&nbsp;types,&nbsp;so&nbsp;every&nbsp;lint&nbsp;that&nbsp;needs&nbsp;one&nbsp;is missing. |  | #878 |
| Workspaces,&nbsp;feature&nbsp;flags&nbsp;and&nbsp;a&nbsp;lock&nbsp;file | 🟨&nbsp;0/2&nbsp;checkpoints | cargo&nbsp;rattle&nbsp;supports&nbsp;workspaces&nbsp;and&nbsp;a shared&nbsp;Rattle.lock.json,&nbsp;but&nbsp;manifest feature&nbsp;flags&nbsp;are&nbsp;still&nbsp;missing. |  | #897 |
| Publish&nbsp;a&nbsp;package&nbsp;to&nbsp;a&nbsp;shared&nbsp;index | 🟨&nbsp;0/2&nbsp;checkpoints | `cargo&nbsp;rattle&nbsp;publish&nbsp;--submit`&nbsp;opens&nbsp;the pull&nbsp;request&nbsp;that&nbsp;adds&nbsp;a&nbsp;package&nbsp;to&nbsp;the index,&nbsp;tested&nbsp;with&nbsp;a&nbsp;stand-in&nbsp;for&nbsp;GitHub. The&nbsp;index&nbsp;is&nbsp;online&nbsp;and&nbsp;has&nbsp;its&nbsp;first packages.&nbsp;Its&nbsp;bot&nbsp;isn't&nbsp;switched&nbsp;on&nbsp;yet,&nbsp;so a&nbsp;person&nbsp;lands&nbsp;each&nbsp;one. |  | #1381 |
| Build&nbsp;and&nbsp;install&nbsp;a&nbsp;binary&nbsp;package | 🟨&nbsp;0/2&nbsp;checkpoints | `cargo&nbsp;rattle&nbsp;install`&nbsp;builds&nbsp;a&nbsp;program&nbsp;in&nbsp;a local&nbsp;module&nbsp;with&nbsp;Bazel&nbsp;and&nbsp;copies&nbsp;it;&nbsp;it cannot&nbsp;install&nbsp;a&nbsp;package&nbsp;by&nbsp;name&nbsp;yet. |  | #897 |
| Move&nbsp;dependencies&nbsp;to&nbsp;newer&nbsp;versions&nbsp;within their&nbsp;bounds | 🟨&nbsp;0/2&nbsp;checkpoints | `cargo&nbsp;rattle&nbsp;update`&nbsp;works&nbsp;with&nbsp;an&nbsp;index folder&nbsp;and&nbsp;with&nbsp;the&nbsp;public&nbsp;index.&nbsp;That&nbsp;one has&nbsp;only&nbsp;one&nbsp;version&nbsp;of&nbsp;each&nbsp;package&nbsp;so&nbsp;far, so&nbsp;nobody&nbsp;has&nbsp;moved&nbsp;to&nbsp;a&nbsp;newer&nbsp;one&nbsp;there yet. |  | #897 |

<!-- /table -->

**الخلفية والخوادم: كل الميزات**

**مكتمل**

<!-- table:list-backend-yes -->

| Feature | Status | Proved&nbsp;by,&nbsp;or&nbsp;what&nbsp;is&nbsp;missing | Done&nbsp;on | Issue |
|---|---|---|---|---|
| Parse&nbsp;HTTP/1.1&nbsp;request&nbsp;heads&nbsp;strictly, refusing&nbsp;smuggling&nbsp;tricks | 🟩&nbsp;2/2&nbsp;checkpoints | malformed\_heads\_are\_refused | 2026-&#8288;12-&#8288;20 |  |
| Parse&nbsp;a&nbsp;head&nbsp;that&nbsp;arrives&nbsp;in&nbsp;pieces | 🟩&nbsp;2/2&nbsp;checkpoints | every\_prefix\_of\_a\_head\_is\_incomplete\_never\_refused | 2026-&#8288;12-&#8288;20 |  |
| An&nbsp;HTTP&nbsp;parser&nbsp;proved&nbsp;against&nbsp;a&nbsp;written grammar | 🟩&nbsp;2/2&nbsp;checkpoints | test\_this\_tree\_passes | 2026-&#8288;12-&#8288;22 | #151 |
| Build&nbsp;responses&nbsp;that&nbsp;carry&nbsp;the&nbsp;real&nbsp;length and&nbsp;refuse&nbsp;header&nbsp;injection | 🟩&nbsp;2/2&nbsp;checkpoints | responses\_carry\_the\_real\_length\_and\_refuse\_split\_headers | 2026-&#8288;12-&#8288;20 |  |
| A&nbsp;router&nbsp;with&nbsp;path&nbsp;parameters&nbsp;and&nbsp;405&nbsp;with Allow | 🟩&nbsp;2/2&nbsp;checkpoints | a\_path\_with\_other\_methods\_lists\_them | 2026-&#8288;12-&#8288;20 |  |
| JSON:&nbsp;strict&nbsp;decode,&nbsp;compact&nbsp;encode,&nbsp;round trip | 🟩&nbsp;2/2&nbsp;checkpoints | decode\_reads\_back\_what\_encode\_wrote | 2026-&#8288;12-&#8288;20 |  |
| Turn&nbsp;structs&nbsp;to&nbsp;and&nbsp;from&nbsp;JSON&nbsp;without hand-written&nbsp;code | 🟩&nbsp;2/2&nbsp;checkpoints | a\_record\_writes\_its\_fields\_in\_order\_and\_reads\_them\_back | 2026-&#8288;12-&#8288;20 | #267 |
| Serve&nbsp;HTTP&nbsp;over&nbsp;TCP&nbsp;with&nbsp;limits&nbsp;on&nbsp;body&nbsp;size and&nbsp;connections | 🟩&nbsp;2/2&nbsp;checkpoints | the\_server\_answers\_over\_a\_real\_socket\_and\_survives\_a\_panic | 2026-&#8288;12-&#8288;20 |  |
| Answer&nbsp;503&nbsp;past&nbsp;the&nbsp;connection&nbsp;limit&nbsp;instead of&nbsp;falling&nbsp;over | 🟩&nbsp;2/2&nbsp;checkpoints | past\_the\_connection\_limit\_a\_new\_connection\_gets\_503 | 2026-&#8288;12-&#8288;20 |  |
| A&nbsp;handler&nbsp;that&nbsp;panics&nbsp;gets&nbsp;500&nbsp;and&nbsp;the server&nbsp;keeps&nbsp;running | 🟩&nbsp;2/2&nbsp;checkpoints | a\_panicking\_handler\_gets\_500 | 2026-&#8288;12-&#8288;20 |  |
| An&nbsp;example&nbsp;app:&nbsp;accounts,&nbsp;a&nbsp;page&nbsp;and&nbsp;a&nbsp;JSON API&nbsp;from&nbsp;the&nbsp;whole&nbsp;stack | 🟩&nbsp;2/2&nbsp;checkpoints | a\_person\_signs\_up\_and\_keeps\_notes\_through\_the\_api | 2026-&#8288;12-&#8288;20 |  |
| Keep-alive:&nbsp;many&nbsp;requests&nbsp;on&nbsp;one&nbsp;connection | 🟩&nbsp;2/2&nbsp;checkpoints | two\_requests\_share\_one\_connection\_until\_one\_asks\_to\_close | 2026-&#8288;12-&#8288;19 |  |
| Chunked&nbsp;transfer&nbsp;encoding&nbsp;and&nbsp;streamed bodies | 🟩&nbsp;2/2&nbsp;checkpoints | a\_streamed\_response\_is\_chunked\_for\_http\_1\_1\_and\_until\_close\_for\_http\_1\_0 | 2026-&#8288;12-&#8288;19 |  |
| An&nbsp;async&nbsp;server&nbsp;instead&nbsp;of&nbsp;a&nbsp;thread&nbsp;per connection | 🟩&nbsp;2/2&nbsp;checkpoints | a\_slow\_reader\_does\_not\_hold\_the\_event\_loop | 2026-&#8288;12-&#8288;22 | #270 |
| HTTP/3&nbsp;over&nbsp;QUIC | 🟩&nbsp;2/2&nbsp;checkpoints | a\_client\_gets\_the\_answers\_that\_it\_would\_get\_over\_http\_2 | 2026-&#8288;12-&#8288;22 | #273 |
| WebSockets | 🟩&nbsp;2/2&nbsp;checkpoints | three\_messages\_come\_back\_in\_order\_and\_the\_close\_is\_clean | 2026-&#8288;12-&#8288;20 | #274 |
| Serve&nbsp;static&nbsp;files&nbsp;with&nbsp;ETag&nbsp;and&nbsp;Range | 🟩&nbsp;2/2&nbsp;checkpoints | files\_are\_served\_over\_a\_real\_socket\_with\_etag\_range\_and\_conditions | 2026-&#8288;12-&#8288;20 |  |
| Middleware:&nbsp;logging,&nbsp;timeouts,&nbsp;CORS, compression | 🟩&nbsp;2/2&nbsp;checkpoints | text\_is\_compressed\_for\_a\_client\_that\_accepts\_gzip | 2026-&#8288;12-&#8288;20 | #276 |
| Limit&nbsp;how&nbsp;many&nbsp;requests&nbsp;a&nbsp;client&nbsp;may&nbsp;make | 🟩&nbsp;2/2&nbsp;checkpoints | a\_burst\_passes\_and\_the\_next\_is\_refused\_with\_the\_time\_to\_wait | 2026-&#8288;12-&#8288;23 |  |
| Refuse&nbsp;requests&nbsp;that&nbsp;another&nbsp;site&nbsp;makes&nbsp;with a&nbsp;user's&nbsp;cookies | 🟩&nbsp;2/2&nbsp;checkpoints | cross\_site\_same\_site\_and\_unknown\_values\_are\_refused | 2026-&#8288;12-&#8288;23 |  |
| Cookies&nbsp;and&nbsp;signed&nbsp;sessions | 🟩&nbsp;2/2&nbsp;checkpoints | a\_session\_goes\_through\_the\_server\_and\_back | 2026-&#8288;12-&#8288;19 |  |
| Authentication:&nbsp;password&nbsp;hashing&nbsp;and&nbsp;bearer tokens | 🟩&nbsp;2/2&nbsp;checkpoints | the\_hs256\_example\_of\_rfc\_7515\_verifies | 2026-&#8288;12-&#8288;20 | #278 |
| Graceful&nbsp;shutdown&nbsp;on&nbsp;SIGTERM:&nbsp;finish&nbsp;open requests,&nbsp;then&nbsp;stop | 🟩&nbsp;2/2&nbsp;checkpoints | a\_signal\_finishes\_the\_request\_in\_flight\_and\_then\_serve\_returns | 2026-&#8288;12-&#8288;27 | #279 |
| An&nbsp;HTTP&nbsp;client | 🟩&nbsp;2/2&nbsp;checkpoints | the\_client\_talks\_to\_the\_stack\_server | 2026-&#8288;12-&#8288;19 | #280 |
| An&nbsp;embedded&nbsp;SQL&nbsp;database | 🟩&nbsp;2/2&nbsp;checkpoints | what\_committed\_is\_there\_when\_it\_opens\_again | 2026-&#8288;12-&#8288;21 |  |
| A&nbsp;Postgres&nbsp;client | 🟩&nbsp;2/2&nbsp;checkpoints | a\_session\_signs\_in\_with\_scram\_asks\_and\_ends\_in\_order | 2026-&#8288;12-&#8288;20 |  |
| An&nbsp;ORM:&nbsp;tables&nbsp;as&nbsp;structs,&nbsp;and&nbsp;queries&nbsp;that the&nbsp;compiler&nbsp;checks | 🟩&nbsp;2/2&nbsp;checkpoints | the\_embedded\_database\_passes\_the\_suite | 2026-&#8288;12-&#8288;23 | #69 |
| Structured&nbsp;logs&nbsp;and&nbsp;traces | 🟩&nbsp;2/2&nbsp;checkpoints | a\_line\_is\_time\_level\_message\_then\_the\_fields | 2026-&#8288;12-&#8288;20 |  |
| Configuration&nbsp;from&nbsp;the&nbsp;environment&nbsp;and arguments | 🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Background&nbsp;jobs&nbsp;and&nbsp;scheduled&nbsp;tasks | 🟩&nbsp;2/2&nbsp;checkpoints | a\_queue\_retries\_failures\_with\_doubling\_waits\_and\_shuts\_down\_gracefully | 2026-&#8288;12-&#8288;20 | #284 |
| One-time&nbsp;codes&nbsp;from&nbsp;an&nbsp;authenticator&nbsp;app (TOTP&nbsp;and&nbsp;HOTP) | 🟩&nbsp;2/2&nbsp;checkpoints | totp\_gives\_the\_values\_of\_rfc\_6238\_appendix\_b\_for\_the\_three\_hashes | 2026-&#8288;12-&#8288;21 |  |
| A&nbsp;MySQL&nbsp;client,&nbsp;in&nbsp;Rattle | 🟩&nbsp;2/2&nbsp;checkpoints | recorded\_mysql\_session\_checks\_each\_client\_frame | 2027-&#8288;01-&#8288;01 | #2324 |

<!-- /table -->

**قيد العمل**

<!-- table:list-backend-dev -->

| Feature | Status | Proved&nbsp;by,&nbsp;or&nbsp;what&nbsp;is&nbsp;missing | Done&nbsp;on | Issue |
|---|---|---|---|---|
| HTTPS&nbsp;(TLS&nbsp;1.3) | 🟨&nbsp;2/4&nbsp;checkpoints | Left:&nbsp;runs&nbsp;against&nbsp;more&nbsp;clients;&nbsp;an&nbsp;outside review |  | #271 |
| HTTP/2 | 🟨&nbsp;5/6&nbsp;checkpoints | Left:&nbsp;runs&nbsp;against&nbsp;more&nbsp;clients |  | #272 |
| A&nbsp;GraphQL&nbsp;server | 🟨&nbsp;2/6&nbsp;checkpoints | Left:&nbsp;type-system&nbsp;extensions;&nbsp;schema&nbsp;and query&nbsp;validation;&nbsp;variable&nbsp;coercion&nbsp;and resolver&nbsp;execution;&nbsp;HTTP&nbsp;and&nbsp;JSON integration |  | #2330 |
| A&nbsp;MongoDB&nbsp;client,&nbsp;in&nbsp;Rattle | 🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;client&nbsp;yet. |  | #2325 |
| Protocol&nbsp;Buffers&nbsp;and&nbsp;gRPC | 🟨&nbsp;0/2&nbsp;checkpoints | stack/protobuf&nbsp;reads&nbsp;and&nbsp;writes&nbsp;Protocol Buffers&nbsp;messages.&nbsp;stack/grpc&nbsp;has&nbsp;what&nbsp;both sides&nbsp;of&nbsp;a&nbsp;gRPC&nbsp;call&nbsp;write&nbsp;and&nbsp;read,&nbsp;and nothing&nbsp;that&nbsp;runs&nbsp;one&nbsp;yet. |  | #2327 |
| A&nbsp;Kafka&nbsp;client | 🟨&nbsp;0/2&nbsp;checkpoints | stack/kafka&nbsp;encodes&nbsp;five&nbsp;request&nbsp;types&nbsp;and decodes&nbsp;their&nbsp;responses&nbsp;and&nbsp;uncompressed record&nbsp;batches.&nbsp;Connections&nbsp;and&nbsp;consumer groups&nbsp;are&nbsp;still&nbsp;pending. |  | #2329 |

<!-- /table -->

**السحابة والبنية التحتية: كل الميزات**

**مكتمل**

<!-- table:list-cloud-yes -->

| Feature | Status | Proved&nbsp;by,&nbsp;or&nbsp;what&nbsp;is&nbsp;missing | Done&nbsp;on | Issue |
|---|---|---|---|---|
| A&nbsp;minimal&nbsp;container&nbsp;image:&nbsp;static&nbsp;binary, scratch&nbsp;base,&nbsp;non-root | 🟩&nbsp;2/2&nbsp;checkpoints | 65534 | 2026-&#8288;12-&#8288;20 |  |
| Deploy&nbsp;templates&nbsp;for&nbsp;common&nbsp;hosts&nbsp;(Fly, Cloud&nbsp;Run,&nbsp;Kubernetes) | 🟩&nbsp;2/2&nbsp;checkpoints | each\_file\_names\_the\_image\_port\_and\_health\_path | 2026-&#8288;12-&#8288;20 |  |
| Serverless&nbsp;functions | 🟩&nbsp;2/2&nbsp;checkpoints | the\_loop\_answers\_each\_invocation\_and\_reports\_a\_bad\_one | 2026-&#8288;12-&#8288;20 |  |
| Health&nbsp;checks&nbsp;and&nbsp;metrics&nbsp;endpoints | 🟩&nbsp;2/2&nbsp;checkpoints | the\_endpoints\_work\_over\_a\_real\_socket | 2026-&#8288;12-&#8288;19 |  |
| AWS:&nbsp;a&nbsp;deploy&nbsp;file&nbsp;for&nbsp;containers&nbsp;on&nbsp;ECS | 🟩&nbsp;2/2&nbsp;checkpoints | an\_ecs\_template\_has\_the\_service\_and\_its\_two\_roles | 2026-&#8288;12-&#8288;23 |  |
| Oracle&nbsp;Cloud:&nbsp;a&nbsp;deploy&nbsp;file&nbsp;for&nbsp;Container Instances | 🟩&nbsp;2/2&nbsp;checkpoints | an\_oracle\_instance\_runs\_without\_root\_on\_a\_read\_only\_root | 2026-&#8288;12-&#8288;23 |  |
| AI&nbsp;models&nbsp;hosted&nbsp;by&nbsp;a&nbsp;cloud,&nbsp;called&nbsp;from&nbsp;a server | 🟩&nbsp;2/2&nbsp;checkpoints | a\_recorded\_answer\_is\_read\_whole\_and\_streamed | 2026-&#8288;12-&#8288;23 | #1431 |
| GitHub:&nbsp;publish&nbsp;built&nbsp;programs&nbsp;as&nbsp;a&nbsp;release | 🟩&nbsp;2/2&nbsp;checkpoints | test\_every\_built\_file\_is\_published\_with\_its\_sum | 2026-&#8288;12-&#8288;23 | #1433 |
| Sign&nbsp;in&nbsp;with&nbsp;any&nbsp;OpenID&nbsp;Connect&nbsp;provider | 🟩&nbsp;2/2&nbsp;checkpoints | a\_person\_signs\_in | 2026-&#8288;12-&#8288;23 | #1408 |
| Check&nbsp;a&nbsp;provider's&nbsp;ID&nbsp;token&nbsp;(RS256&nbsp;and&nbsp;ES256 signatures) | 🟩&nbsp;2/2&nbsp;checkpoints | the\_examples\_of\_openid\_connect\_core\_verify | 2026-&#8288;12-&#8288;22 | #1375 |
| Read&nbsp;the&nbsp;signed-in&nbsp;person's&nbsp;name&nbsp;and&nbsp;email from&nbsp;the&nbsp;provider | 🟩&nbsp;2/2&nbsp;checkpoints | the\_name\_and\_the\_address\_come\_from\_the\_provider\_and\_may\_be\_missing | 2026-&#8288;12-&#8288;23 | #1414 |
| Stay&nbsp;signed&nbsp;in:&nbsp;renew&nbsp;a&nbsp;provider's&nbsp;token | 🟩&nbsp;2/2&nbsp;checkpoints | a\_renewal\_leaves\_the\_refresh\_token\_to\_use\_next | 2026-&#8288;12-&#8288;23 | #1414 |
| Sign&nbsp;out&nbsp;at&nbsp;the&nbsp;provider:&nbsp;revoke&nbsp;its&nbsp;token | 🟩&nbsp;2/2&nbsp;checkpoints | a\_token\_that\_was\_given\_back\_is\_dead | 2026-&#8288;12-&#8288;23 | #1414 |
| Sign&nbsp;in&nbsp;with&nbsp;a&nbsp;passkey&nbsp;(WebAuthn) | 🟩&nbsp;2/2&nbsp;checkpoints | a\_new\_passkey\_signs\_in\_and\_its\_state\_is\_kept | 2026-&#8288;12-&#8288;23 | #1415 |
| Cloud&nbsp;save&nbsp;on&nbsp;your&nbsp;own&nbsp;server | 🟩&nbsp;2/2&nbsp;checkpoints | two\_devices\_in\_conflict\_over\_the\_network | 2026-&#8288;12-&#8288;23 | #1434 |

<!-- /table -->

**قيد العمل**

<!-- table:list-cloud-dev -->

| Feature | Status | Proved&nbsp;by,&nbsp;or&nbsp;what&nbsp;is&nbsp;missing | Done&nbsp;on | Issue |
|---|---|---|---|---|
| Google&nbsp;Cloud:&nbsp;read&nbsp;and&nbsp;write&nbsp;Cloud&nbsp;Storage from&nbsp;a&nbsp;Rattle&nbsp;server | 🟨&nbsp;3/4&nbsp;checkpoints | Left:&nbsp;a&nbsp;run&nbsp;that&nbsp;stores&nbsp;and&nbsp;reads&nbsp;an&nbsp;object in&nbsp;a&nbsp;real&nbsp;bucket |  | #1417 |
| AWS:&nbsp;read&nbsp;and&nbsp;write&nbsp;S3&nbsp;with&nbsp;signed&nbsp;requests from&nbsp;a&nbsp;Rattle&nbsp;server | 🟨&nbsp;3/4&nbsp;checkpoints | Left:&nbsp;a&nbsp;run&nbsp;against&nbsp;AWS |  | #1416 |
| Oracle&nbsp;Cloud:&nbsp;read&nbsp;and&nbsp;write&nbsp;Object&nbsp;Storage | 🟨&nbsp;2/3&nbsp;checkpoints | Left:&nbsp;a&nbsp;run&nbsp;against&nbsp;Oracle&nbsp;Cloud |  | #1416 |
| Backblaze:&nbsp;read&nbsp;and&nbsp;write&nbsp;B2&nbsp;storage | 🟨&nbsp;2/3&nbsp;checkpoints | Left:&nbsp;a&nbsp;run&nbsp;against&nbsp;Backblaze |  | #1416 |
| The&nbsp;Kubernetes&nbsp;deploy&nbsp;file&nbsp;run&nbsp;on&nbsp;GKE,&nbsp;EKS, AKS&nbsp;and&nbsp;OKE | 🟨&nbsp;1/5&nbsp;checkpoints | Left:&nbsp;Google&nbsp;Cloud&nbsp;-&nbsp;a&nbsp;run&nbsp;on&nbsp;GKE;&nbsp;AWS&nbsp;-&nbsp;a run&nbsp;on&nbsp;EKS;&nbsp;Azure&nbsp;-&nbsp;a&nbsp;run&nbsp;on&nbsp;AKS;&nbsp;Oracle Cloud&nbsp;-&nbsp;a&nbsp;run&nbsp;on&nbsp;OKE |  | #1423 |
| Google&nbsp;Cloud:&nbsp;serverless&nbsp;functions | 🟨&nbsp;1/2&nbsp;checkpoints | Left:&nbsp;a&nbsp;run&nbsp;on&nbsp;Cloud&nbsp;Run |  | #1421 |
| Azure:&nbsp;serverless&nbsp;functions | 🟨&nbsp;1/2&nbsp;checkpoints | Left:&nbsp;a&nbsp;run&nbsp;in&nbsp;the&nbsp;Azure&nbsp;Functions&nbsp;host |  | #1421 |
| Oracle&nbsp;Cloud:&nbsp;serverless&nbsp;functions | 🟨&nbsp;1/2&nbsp;checkpoints | Left:&nbsp;a&nbsp;run&nbsp;on&nbsp;Oracle&nbsp;Cloud |  | #1421 |
| Managed&nbsp;Postgres&nbsp;on&nbsp;each&nbsp;cloud,&nbsp;over&nbsp;TLS | 🟨&nbsp;4/8&nbsp;checkpoints | Left:&nbsp;Google&nbsp;Cloud&nbsp;-&nbsp;a&nbsp;run&nbsp;against&nbsp;Cloud SQL;&nbsp;AWS&nbsp;-&nbsp;a&nbsp;run&nbsp;against&nbsp;RDS;&nbsp;Azure&nbsp;-&nbsp;a&nbsp;run against&nbsp;Azure&nbsp;Database;&nbsp;Oracle&nbsp;Cloud&nbsp;-&nbsp;a&nbsp;run against&nbsp;OCI&nbsp;PostgreSQL |  | #1422 |
| Push&nbsp;images&nbsp;to&nbsp;each&nbsp;cloud's&nbsp;own&nbsp;registry | 🟨&nbsp;2/4&nbsp;checkpoints | Left:&nbsp;a&nbsp;real&nbsp;run&nbsp;for&nbsp;each&nbsp;cloud&nbsp;that&nbsp;is linked&nbsp;in&nbsp;the&nbsp;pull&nbsp;request;&nbsp;Oracle&nbsp;Cloud |  | #1424 |
| Read&nbsp;secrets&nbsp;from&nbsp;each&nbsp;cloud's&nbsp;secret&nbsp;store | 🟨&nbsp;2/4&nbsp;checkpoints | Left:&nbsp;a&nbsp;run&nbsp;that&nbsp;reads&nbsp;a&nbsp;real&nbsp;secret&nbsp;in&nbsp;each cloud;&nbsp;keys&nbsp;and&nbsp;tokens&nbsp;from&nbsp;the&nbsp;metadata service |  | #1425 |
| Message&nbsp;queues:&nbsp;send&nbsp;and&nbsp;receive&nbsp;jobs | 🟨&nbsp;3/4&nbsp;checkpoints | Left:&nbsp;a&nbsp;run&nbsp;against&nbsp;a&nbsp;real&nbsp;queue&nbsp;in&nbsp;each cloud |  | #1426 |
| Run&nbsp;a&nbsp;job&nbsp;on&nbsp;a&nbsp;schedule&nbsp;from&nbsp;the&nbsp;cloud | 🟨&nbsp;3/7&nbsp;checkpoints | Left:&nbsp;Google&nbsp;Cloud&nbsp;-&nbsp;a&nbsp;run&nbsp;from&nbsp;a&nbsp;real schedule;&nbsp;Azure&nbsp;-&nbsp;a&nbsp;run&nbsp;from&nbsp;a&nbsp;real workflow;&nbsp;AWS&nbsp;-&nbsp;a&nbsp;run&nbsp;from&nbsp;a&nbsp;real&nbsp;schedule; Oracle&nbsp;Cloud&nbsp;-&nbsp;a&nbsp;scheduled&nbsp;call |  | #1426 |
| Publish&nbsp;a&nbsp;static&nbsp;site&nbsp;to&nbsp;storage&nbsp;behind&nbsp;a CDN | 🟨&nbsp;2/3&nbsp;checkpoints | Left:&nbsp;a&nbsp;run&nbsp;that&nbsp;publishes&nbsp;a&nbsp;site&nbsp;to&nbsp;a&nbsp;real bucket&nbsp;behind&nbsp;a&nbsp;CDN |  | #1427 |
| Send&nbsp;logs&nbsp;and&nbsp;metrics&nbsp;to&nbsp;each&nbsp;cloud's monitoring | 🟨&nbsp;2/3&nbsp;checkpoints | Left:&nbsp;a&nbsp;run&nbsp;against&nbsp;the&nbsp;monitoring&nbsp;of&nbsp;each cloud |  | #1428 |
| Deploy&nbsp;from&nbsp;GitHub&nbsp;Actions&nbsp;to&nbsp;each&nbsp;cloud | 🟨&nbsp;2/4&nbsp;checkpoints | Left:&nbsp;a&nbsp;real&nbsp;run&nbsp;for&nbsp;each&nbsp;cloud&nbsp;that&nbsp;is linked&nbsp;in&nbsp;the&nbsp;pull&nbsp;request;&nbsp;Oracle&nbsp;Cloud |  | #1424 |
| Describe&nbsp;the&nbsp;whole&nbsp;setup&nbsp;as&nbsp;code | 🟨&nbsp;2/4&nbsp;checkpoints | Left:&nbsp;a&nbsp;run&nbsp;that&nbsp;makes&nbsp;each&nbsp;setup&nbsp;in&nbsp;a&nbsp;real account;&nbsp;a&nbsp;setup&nbsp;for&nbsp;the&nbsp;other&nbsp;clouds |  | #1423 |
| Data&nbsp;warehouses:&nbsp;load&nbsp;rows&nbsp;and&nbsp;run&nbsp;queries | 🟨&nbsp;3/6&nbsp;checkpoints | Left:&nbsp;a&nbsp;run&nbsp;against&nbsp;BigQuery;&nbsp;a&nbsp;run&nbsp;against Redshift;&nbsp;a&nbsp;run&nbsp;against&nbsp;Snowflake |  | #1430 |
| Google&nbsp;Cloud:&nbsp;Spanner&nbsp;database | 🟨&nbsp;3/4&nbsp;checkpoints | Left:&nbsp;a&nbsp;run&nbsp;against&nbsp;PGAdapter&nbsp;and&nbsp;Spanner |  | #1432 |
| AWS:&nbsp;Lambda@Edge&nbsp;functions&nbsp;beside&nbsp;the&nbsp;CDN | 🟨&nbsp;3/6&nbsp;checkpoints | Left:&nbsp;a&nbsp;run&nbsp;on&nbsp;the&nbsp;real&nbsp;service;&nbsp;another bucket&nbsp;as&nbsp;the&nbsp;origin;&nbsp;the&nbsp;deploy&nbsp;file |  | #70 |
| Backblaze:&nbsp;the&nbsp;native&nbsp;B2&nbsp;API,&nbsp;beside&nbsp;the&nbsp;S3 one | 🟨&nbsp;4/5&nbsp;checkpoints | Left:&nbsp;a&nbsp;run&nbsp;that&nbsp;stores&nbsp;and&nbsp;reads&nbsp;a&nbsp;file&nbsp;in a&nbsp;real&nbsp;bucket |  | #70 |
| Sign&nbsp;in&nbsp;from&nbsp;an&nbsp;app&nbsp;through&nbsp;the&nbsp;system's browser | 🟨&nbsp;2/5&nbsp;checkpoints | Left:&nbsp;the&nbsp;browser&nbsp;opens&nbsp;by&nbsp;itself&nbsp;on&nbsp;Linux; a&nbsp;run&nbsp;on&nbsp;macOS;&nbsp;iOS&nbsp;and&nbsp;Android |  | #1413 |
| Cloudflare:&nbsp;read&nbsp;and&nbsp;write&nbsp;R2&nbsp;storage | 🟨&nbsp;2/3&nbsp;checkpoints | Left:&nbsp;a&nbsp;run&nbsp;against&nbsp;Cloudflare |  | #1416 |
| Cloudflare:&nbsp;a&nbsp;deploy&nbsp;file&nbsp;for&nbsp;Containers | 🟨&nbsp;1/3&nbsp;checkpoints | Left:&nbsp;a&nbsp;deploy&nbsp;to&nbsp;a&nbsp;real&nbsp;account;&nbsp;a&nbsp;check&nbsp;of the&nbsp;Worker&nbsp;in&nbsp;CI |  | #1420 |
| Build&nbsp;and&nbsp;smoke-test&nbsp;the&nbsp;image&nbsp;on&nbsp;x86-64&nbsp;and arm64&nbsp;in&nbsp;CI | 🟨&nbsp;0/2&nbsp;checkpoints | The&nbsp;image&nbsp;is&nbsp;built&nbsp;and&nbsp;smoke-tested&nbsp;on x86-64&nbsp;(.github/workflows/stack-cloud.yml). Rattle&nbsp;can't&nbsp;compile&nbsp;programs&nbsp;for&nbsp;Linux ARM64&nbsp;yet,&nbsp;so&nbsp;there&nbsp;is&nbsp;no&nbsp;arm64&nbsp;image. |  | #292 |
| Publish&nbsp;signed&nbsp;images&nbsp;to&nbsp;a&nbsp;registry | 🟨&nbsp;0/2&nbsp;checkpoints | Publishing&nbsp;needs&nbsp;the&nbsp;owner's&nbsp;approval; nothing&nbsp;is&nbsp;pushed&nbsp;today. |  | #285 |
| Azure:&nbsp;a&nbsp;deploy&nbsp;file&nbsp;for&nbsp;Container&nbsp;Apps | 🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;Azure&nbsp;deploy&nbsp;file&nbsp;yet. |  | #70 |
| Azure:&nbsp;read&nbsp;and&nbsp;write&nbsp;Blob&nbsp;Storage | 🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;Azure&nbsp;storage&nbsp;client&nbsp;yet. |  | #70 |
| Document&nbsp;and&nbsp;key-value&nbsp;databases&nbsp;of&nbsp;the clouds | 🟨&nbsp;0/2&nbsp;checkpoints | DynamoDB&nbsp;only&nbsp;(`stack/cloud-db`).&nbsp;Firestore and&nbsp;Cosmos&nbsp;DB&nbsp;are&nbsp;missing. |  | #1429 |
| AWS:&nbsp;Aurora&nbsp;DSQL&nbsp;database | 🟨&nbsp;0/2&nbsp;checkpoints | stack/postgres&nbsp;is&nbsp;the&nbsp;client&nbsp;and stack/db-token&nbsp;makes&nbsp;its&nbsp;signed&nbsp;sign-in tokens,&nbsp;which&nbsp;match&nbsp;the&nbsp;published&nbsp;examples. It&nbsp;has&nbsp;never&nbsp;run&nbsp;against&nbsp;a&nbsp;DSQL&nbsp;cluster&nbsp;with an&nbsp;account. |  | #1422 |
| Azure:&nbsp;sign&nbsp;in&nbsp;with&nbsp;Entra&nbsp;ID | 🟨&nbsp;0/2&nbsp;checkpoints | The&nbsp;settings&nbsp;are&nbsp;in&nbsp;stack/openid;&nbsp;nobody&nbsp;has signed&nbsp;in&nbsp;with&nbsp;a&nbsp;real&nbsp;account&nbsp;yet. |  | #1409 |
| Oracle&nbsp;Cloud:&nbsp;Autonomous&nbsp;Database | 🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;Oracle&nbsp;Database&nbsp;driver&nbsp;yet. |  | #70 |
| GitHub:&nbsp;sign&nbsp;in&nbsp;with&nbsp;GitHub | 🟨&nbsp;0/2&nbsp;checkpoints | stack/openid&nbsp;does&nbsp;it&nbsp;against&nbsp;a&nbsp;test provider;&nbsp;nobody&nbsp;has&nbsp;signed&nbsp;in&nbsp;with&nbsp;a&nbsp;real account&nbsp;yet. |  | #1411 |
| Sign&nbsp;in&nbsp;with&nbsp;Google&nbsp;on&nbsp;a&nbsp;website | 🟨&nbsp;0/2&nbsp;checkpoints | The&nbsp;settings&nbsp;are&nbsp;in&nbsp;stack/openid;&nbsp;nobody&nbsp;has signed&nbsp;in&nbsp;with&nbsp;a&nbsp;real&nbsp;account&nbsp;yet. |  | #1409 |
| Sign&nbsp;in&nbsp;with&nbsp;Apple&nbsp;on&nbsp;a&nbsp;website | 🟨&nbsp;0/2&nbsp;checkpoints | The&nbsp;settings&nbsp;are&nbsp;in&nbsp;stack/openid;&nbsp;nobody&nbsp;has signed&nbsp;in&nbsp;with&nbsp;a&nbsp;real&nbsp;account&nbsp;yet. |  | #1410 |
| Sign&nbsp;in&nbsp;with&nbsp;Facebook | 🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;client&nbsp;yet. |  | #1411 |
| Sign&nbsp;in&nbsp;with&nbsp;Amazon | 🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;client&nbsp;yet. |  | #1411 |
| Sign&nbsp;in&nbsp;with&nbsp;X | 🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;client&nbsp;yet. |  | #1411 |
| Sign&nbsp;in&nbsp;with&nbsp;Discord | 🟨&nbsp;0/2&nbsp;checkpoints | stack/openid&nbsp;does&nbsp;it&nbsp;against&nbsp;a&nbsp;test provider;&nbsp;nobody&nbsp;has&nbsp;signed&nbsp;in&nbsp;with&nbsp;a&nbsp;real account&nbsp;yet. |  | #1411 |
| Sign&nbsp;in&nbsp;with&nbsp;LinkedIn | 🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;client&nbsp;yet. |  | #1409 |
| Sign&nbsp;in&nbsp;with&nbsp;GitLab | 🟨&nbsp;0/2&nbsp;checkpoints | The&nbsp;settings&nbsp;are&nbsp;in&nbsp;stack/openid;&nbsp;nobody&nbsp;has signed&nbsp;in&nbsp;with&nbsp;a&nbsp;real&nbsp;account&nbsp;yet. |  | #1409 |
| Sign&nbsp;in&nbsp;with&nbsp;Steam:&nbsp;website,&nbsp;session tickets,&nbsp;player&nbsp;name | 🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;client&nbsp;yet. |  | #1412 |
| Sign&nbsp;in&nbsp;with&nbsp;Google&nbsp;from&nbsp;an&nbsp;app | 🟨&nbsp;0/2&nbsp;checkpoints | A&nbsp;test&nbsp;signs&nbsp;in&nbsp;against&nbsp;a&nbsp;stand-in&nbsp;shaped like&nbsp;Google.&nbsp;Nobody&nbsp;has&nbsp;signed&nbsp;in&nbsp;with&nbsp;a real&nbsp;desktop&nbsp;client&nbsp;ID&nbsp;yet. |  | #1413 |
| Sign&nbsp;in&nbsp;with&nbsp;Apple&nbsp;from&nbsp;an&nbsp;app,&nbsp;with&nbsp;the system's&nbsp;own&nbsp;sheet | 🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;client&nbsp;yet. |  | #1413 |
| Cloud&nbsp;save:&nbsp;Google&nbsp;Drive&nbsp;app&nbsp;folder&nbsp;and&nbsp;Play Games | 🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;client&nbsp;yet. |  | #1435 |
| Cloud&nbsp;save:&nbsp;iCloud&nbsp;and&nbsp;Game&nbsp;Center | 🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;client&nbsp;yet. |  | #1436 |
| Cloud&nbsp;save:&nbsp;OneDrive&nbsp;app&nbsp;folder&nbsp;and&nbsp;Xbox | 🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;client&nbsp;yet. |  | #1437 |
| Cloud&nbsp;save:&nbsp;Steam&nbsp;Cloud | 🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;client&nbsp;yet. |  | #1438 |
| Scores&nbsp;and&nbsp;achievements:&nbsp;Google&nbsp;Play&nbsp;Games | 🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;client&nbsp;yet. |  | #1435 |
| Scores&nbsp;and&nbsp;achievements:&nbsp;Game&nbsp;Center | 🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;client&nbsp;yet. |  | #1436 |
| Scores&nbsp;and&nbsp;achievements:&nbsp;Xbox | 🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;client&nbsp;yet. |  | #1437 |
| Scores&nbsp;and&nbsp;achievements:&nbsp;Steam | 🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;client&nbsp;yet. |  | #1438 |
| Cloudflare:&nbsp;serverless&nbsp;functions&nbsp;(Workers) | 🟨&nbsp;0/2&nbsp;checkpoints | Only&nbsp;the&nbsp;AWS&nbsp;Lambda&nbsp;loop&nbsp;exists (cloud-serverless);&nbsp;a&nbsp;Worker&nbsp;is&nbsp;a&nbsp;Wasm module. |  | #1419 |
| Google&nbsp;Cloud:&nbsp;Service&nbsp;Extensions&nbsp;plugins beside&nbsp;the&nbsp;CDN | 🟨&nbsp;0/2&nbsp;checkpoints | Nothing&nbsp;builds&nbsp;a&nbsp;Proxy-Wasm&nbsp;plugin&nbsp;yet. |  | #70 |
| Cloudflare:&nbsp;Workers&nbsp;in&nbsp;front&nbsp;of&nbsp;the&nbsp;CDN cache | 🟨&nbsp;0/2&nbsp;checkpoints | Needs&nbsp;infra-functions-cloudflare&nbsp;first. |  | #1419 |
| Cloudflare:&nbsp;D1,&nbsp;SQLite&nbsp;as&nbsp;a&nbsp;service | 🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;client&nbsp;yet. |  | #1420 |
| Cloudflare:&nbsp;Durable&nbsp;Objects,&nbsp;state&nbsp;kept beside&nbsp;the&nbsp;code | 🟨&nbsp;0/2&nbsp;checkpoints | Needs&nbsp;infra-functions-cloudflare&nbsp;first. |  | #1420 |

<!-- /table -->

**معالجات GPU والمسرّعات وPython: كل الميزات**

**مكتمل**

<!-- table:list-compute-yes -->

| Feature | Status | Proved&nbsp;by,&nbsp;or&nbsp;what&nbsp;is&nbsp;missing | Done&nbsp;on | Issue |
|---|---|---|---|---|
| NVIDIA:&nbsp;call&nbsp;cuBLAS | 🟩&nbsp;2/2&nbsp;checkpoints | cublas\_multiplies\_packed\_rectangular\_matrices | 2026-&#8288;12-&#8288;29 | #297 |
| Use&nbsp;several&nbsp;devices&nbsp;at&nbsp;once | 🟩&nbsp;2/2&nbsp;checkpoints | devices\_get\_balanced\_parts\_in\_order | 2026-&#8288;12-&#8288;27 | #1440 |
| A&nbsp;formal&nbsp;model&nbsp;of&nbsp;SPIR-V,&nbsp;for&nbsp;proofs&nbsp;about kernels | 🟩&nbsp;2/2&nbsp;checkpoints | test\_vector\_vulkan | 2026-&#8288;12-&#8288;25 | #1441 |
| A&nbsp;failed&nbsp;launch&nbsp;or&nbsp;copy&nbsp;comes&nbsp;back&nbsp;as&nbsp;a Rattle&nbsp;error | 🟩&nbsp;2/2&nbsp;checkpoints | launch\_and\_copy\_errors\_keep\_the\_driver\_call\_and\_code | 2026-&#8288;12-&#8288;29 | #1443 |
| 32-bit&nbsp;float&nbsp;maths&nbsp;in&nbsp;kernels | 🟩&nbsp;2/2&nbsp;checkpoints | compare | 2026-&#8288;12-&#8288;25 | #1445 |
| 16-bit&nbsp;float&nbsp;maths&nbsp;in&nbsp;kernels&nbsp;(FP16&nbsp;and BF16) | 🟩&nbsp;2/2&nbsp;checkpoints | native\_arithmetic | 2026-&#8288;12-&#8288;25 | #1445 |
| 8-bit&nbsp;integer&nbsp;maths&nbsp;in&nbsp;kernels | 🟩&nbsp;2/2&nbsp;checkpoints | compare | 2026-&#8288;12-&#8288;25 | #1445 |
| Use&nbsp;the&nbsp;chips&nbsp;of&nbsp;several&nbsp;machines&nbsp;together | 🟩&nbsp;2/2&nbsp;checkpoints | remote\_parts\_return\_to\_their\_own\_places | 2026-&#8288;12-&#8288;27 | #1440 |

<!-- /table -->

**قيد العمل**

<!-- table:list-compute-dev -->

| Feature | Status | Proved&nbsp;by,&nbsp;or&nbsp;what&nbsp;is&nbsp;missing | Done&nbsp;on | Issue |
|---|---|---|---|---|
| Run&nbsp;kernels&nbsp;on&nbsp;NVIDIA&nbsp;GPUs&nbsp;(CUDA-compatible PTX,&nbsp;not&nbsp;a&nbsp;CUDA&nbsp;clone) | 🟨&nbsp;1/3&nbsp;checkpoints | Left:&nbsp;a&nbsp;run&nbsp;on&nbsp;Linux;&nbsp;PTX&nbsp;made&nbsp;from&nbsp;Rattle code |  | #297 |
| Write&nbsp;Python&nbsp;extension&nbsp;modules&nbsp;and&nbsp;ship wheels | 🟨&nbsp;1/4&nbsp;checkpoints | Left:&nbsp;C&nbsp;layout&nbsp;for&nbsp;structs;&nbsp;an&nbsp;extension module;&nbsp;a&nbsp;wheel |  | #302 |
| PyTorch&nbsp;operators&nbsp;written&nbsp;in&nbsp;Rattle (torch.library) | 🟨&nbsp;2/3&nbsp;checkpoints | Left:&nbsp;the&nbsp;test&nbsp;run&nbsp;against&nbsp;the&nbsp;joined library |  | #303 |
| NVIDIA:&nbsp;load&nbsp;a&nbsp;kernel,&nbsp;copy&nbsp;memory&nbsp;and launch&nbsp;it | 🟨&nbsp;1/3&nbsp;checkpoints | Left:&nbsp;a&nbsp;run&nbsp;on&nbsp;Linux;&nbsp;the&nbsp;same&nbsp;from&nbsp;a&nbsp;Rattle program |  | #297 |
| A&nbsp;formal&nbsp;model&nbsp;of&nbsp;PTX,&nbsp;for&nbsp;proofs&nbsp;about kernels | 🟨&nbsp;3/5&nbsp;checkpoints | Left:&nbsp;the&nbsp;rest&nbsp;of&nbsp;PTX;&nbsp;the&nbsp;weaker&nbsp;order&nbsp;of memory |  | #22 |
| Hand-tuned&nbsp;kernels&nbsp;in&nbsp;each&nbsp;chip&nbsp;maker's&nbsp;own kernel&nbsp;language | 🟨&nbsp;1/3&nbsp;checkpoints | Left:&nbsp;NVIDIA&nbsp;-&nbsp;the&nbsp;same&nbsp;from&nbsp;Rattle&nbsp;code; Other&nbsp;chips&nbsp;-&nbsp;the&nbsp;same&nbsp;for&nbsp;the&nbsp;other&nbsp;makers |  | #1442 |
| Copy&nbsp;data&nbsp;to&nbsp;a&nbsp;chip&nbsp;and&nbsp;back | 🟨&nbsp;1/4&nbsp;checkpoints | Left:&nbsp;NVIDIA&nbsp;-&nbsp;a&nbsp;run&nbsp;on&nbsp;Linux;&nbsp;NVIDIA&nbsp;-&nbsp;the same&nbsp;from&nbsp;a&nbsp;Rattle&nbsp;program;&nbsp;Other&nbsp;chips&nbsp;- the&nbsp;same&nbsp;for&nbsp;the&nbsp;other&nbsp;makers |  | #22 |
| Pinned&nbsp;host&nbsp;memory,&nbsp;for&nbsp;faster&nbsp;copies&nbsp;to&nbsp;a GPU | 🟨&nbsp;1/4&nbsp;checkpoints | Left:&nbsp;NVIDIA&nbsp;-&nbsp;a&nbsp;run&nbsp;on&nbsp;Linux;&nbsp;NVIDIA&nbsp;-&nbsp;the same&nbsp;from&nbsp;a&nbsp;Rattle&nbsp;program;&nbsp;Other&nbsp;chips&nbsp;- the&nbsp;same&nbsp;for&nbsp;the&nbsp;other&nbsp;makers |  | #22 |
| Start&nbsp;work&nbsp;on&nbsp;a&nbsp;chip&nbsp;and&nbsp;go&nbsp;on&nbsp;without waiting&nbsp;for&nbsp;it | 🟨&nbsp;3/4&nbsp;checkpoints | Left:&nbsp;Other&nbsp;chips&nbsp;-&nbsp;the&nbsp;same&nbsp;for&nbsp;the&nbsp;other makers |  | #1443 |
| Wait&nbsp;for&nbsp;work&nbsp;on&nbsp;a&nbsp;chip&nbsp;to&nbsp;finish,&nbsp;and&nbsp;time it | 🟨&nbsp;3/4&nbsp;checkpoints | Left:&nbsp;Other&nbsp;chips&nbsp;-&nbsp;the&nbsp;same&nbsp;for&nbsp;the&nbsp;other makers |  | #1443 |
| Memory&nbsp;and&nbsp;barriers&nbsp;shared&nbsp;by&nbsp;a&nbsp;group&nbsp;of&nbsp;GPU threads | 🟨&nbsp;2/3&nbsp;checkpoints | Left:&nbsp;Other&nbsp;chips&nbsp;-&nbsp;the&nbsp;same&nbsp;for&nbsp;the&nbsp;other makers |  | #1444 |
| Atomic&nbsp;operations&nbsp;inside&nbsp;a&nbsp;kernel | 🟨&nbsp;3/4&nbsp;checkpoints | Left:&nbsp;Other&nbsp;chips&nbsp;-&nbsp;the&nbsp;same&nbsp;for&nbsp;the&nbsp;other makers |  | #1444 |
| Use&nbsp;the&nbsp;matrix&nbsp;units&nbsp;of&nbsp;a&nbsp;chip | 🟨&nbsp;1/3&nbsp;checkpoints | Left:&nbsp;NVIDIA&nbsp;-&nbsp;the&nbsp;same&nbsp;from&nbsp;Rattle&nbsp;code; Other&nbsp;chips&nbsp;-&nbsp;the&nbsp;same&nbsp;for&nbsp;the&nbsp;other&nbsp;makers |  | #1446 |
| Call&nbsp;the&nbsp;chip&nbsp;makers'&nbsp;neural&nbsp;network libraries | 🟨&nbsp;1/3&nbsp;checkpoints | Left:&nbsp;NVIDIA&nbsp;-&nbsp;the&nbsp;same&nbsp;from&nbsp;Rattle&nbsp;code; Other&nbsp;chips&nbsp;-&nbsp;the&nbsp;same&nbsp;for&nbsp;the&nbsp;other&nbsp;makers |  | #1446 |
| Reductions:&nbsp;one&nbsp;result&nbsp;from&nbsp;a&nbsp;whole&nbsp;array | 🟨&nbsp;2/3&nbsp;checkpoints | Left:&nbsp;Other&nbsp;chips&nbsp;-&nbsp;the&nbsp;same&nbsp;for&nbsp;the&nbsp;other makers |  | #1447 |
| Rattle&nbsp;kernels&nbsp;show&nbsp;up&nbsp;in&nbsp;the&nbsp;chip&nbsp;maker's profiler | 🟨&nbsp;1/2&nbsp;checkpoints | Left:&nbsp;Other&nbsp;chips&nbsp;-&nbsp;check&nbsp;names&nbsp;in&nbsp;their profilers |  | #1448 |
| Step&nbsp;through&nbsp;a&nbsp;Rattle&nbsp;kernel&nbsp;in&nbsp;the&nbsp;chip maker's&nbsp;debugger | 🟨&nbsp;1/3&nbsp;checkpoints | Left:&nbsp;NVIDIA&nbsp;-&nbsp;step&nbsp;through&nbsp;individual Rattle&nbsp;statements;&nbsp;Other&nbsp;chips&nbsp;-&nbsp;check&nbsp;their debuggers |  | #1448 |
| Test&nbsp;a&nbsp;kernel&nbsp;on&nbsp;a&nbsp;computer&nbsp;without&nbsp;the&nbsp;chip | 🟨&nbsp;1/3&nbsp;checkpoints | Left:&nbsp;NVIDIA&nbsp;-&nbsp;the&nbsp;rest&nbsp;of&nbsp;PTX;&nbsp;Other&nbsp;chips -&nbsp;the&nbsp;same&nbsp;for&nbsp;the&nbsp;other&nbsp;makers |  | #1449 |
| A&nbsp;kernel&nbsp;is&nbsp;checked&nbsp;to&nbsp;have&nbsp;no&nbsp;data&nbsp;races | 🟨&nbsp;2/3&nbsp;checkpoints | Left:&nbsp;Other&nbsp;chips&nbsp;-&nbsp;the&nbsp;same&nbsp;for&nbsp;the&nbsp;other makers |  | #1449 |
| Run&nbsp;kernels&nbsp;on&nbsp;AMD&nbsp;GPUs&nbsp;(ROCm&nbsp;/&nbsp;HIP) | 🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;finished |  | #298 |
| Run&nbsp;kernels&nbsp;through&nbsp;Vulkan&nbsp;or&nbsp;OpenCL (SPIR-V) | 🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;finished |  | #299 |
| Run&nbsp;kernels&nbsp;on&nbsp;Apple&nbsp;GPUs&nbsp;(Metal) | 🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;finished |  | #300 |
| Run&nbsp;on&nbsp;Google&nbsp;TPU&nbsp;and&nbsp;AWS&nbsp;Trainium&nbsp;/ Inferentia&nbsp;through&nbsp;StableHLO | 🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;finished |  | #24 |
| Portable&nbsp;SIMD&nbsp;on&nbsp;the&nbsp;CPU | 🟨&nbsp;0/2&nbsp;checkpoints | core::arch&nbsp;is&nbsp;missing&nbsp;(lang-inline-asm). |  | #301 |
| AMD:&nbsp;load&nbsp;a&nbsp;kernel,&nbsp;copy&nbsp;memory&nbsp;and&nbsp;launch it | 🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;built&nbsp;yet. |  | #298 |
| Vulkan&nbsp;and&nbsp;OpenCL:&nbsp;load&nbsp;a&nbsp;kernel,&nbsp;copy memory&nbsp;and&nbsp;launch&nbsp;it | 🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;built&nbsp;yet. |  | #299 |
| Apple&nbsp;Metal:&nbsp;load&nbsp;a&nbsp;kernel,&nbsp;copy&nbsp;memory&nbsp;and launch&nbsp;it | 🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;built&nbsp;yet. |  | #300 |
| TPU&nbsp;and&nbsp;Trainium:&nbsp;hand&nbsp;a&nbsp;program&nbsp;to&nbsp;the runtime&nbsp;and&nbsp;run&nbsp;it | 🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;built&nbsp;yet. |  | #24 |
| AMD:&nbsp;call&nbsp;rocBLAS | 🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;built&nbsp;yet. |  | #298 |
| Apple:&nbsp;call&nbsp;Metal&nbsp;Performance&nbsp;Shaders | 🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;built&nbsp;yet. |  | #300 |
| Share&nbsp;arrays&nbsp;with&nbsp;Python&nbsp;without&nbsp;copying (NumPy,&nbsp;DLPack) | 🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;built&nbsp;yet. |  | #26 |
| Use&nbsp;several&nbsp;TPU&nbsp;or&nbsp;Trainium&nbsp;chips&nbsp;at&nbsp;once | 🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;built&nbsp;yet. |  | #24 |
| Test&nbsp;on&nbsp;real&nbsp;GPUs&nbsp;in&nbsp;CI | 🟨&nbsp;0/2&nbsp;checkpoints | CI&nbsp;has&nbsp;no&nbsp;GPU&nbsp;runner;&nbsp;the&nbsp;hardware&nbsp;test&nbsp;of rattle/examples/ptx-host&nbsp;is&nbsp;run&nbsp;by&nbsp;hand. |  | #22 |
| Test&nbsp;on&nbsp;real&nbsp;TPU&nbsp;and&nbsp;Trainium&nbsp;in&nbsp;CI | 🟨&nbsp;0/2&nbsp;checkpoints | CI&nbsp;has&nbsp;no&nbsp;such&nbsp;runner. |  | #24 |
| A&nbsp;formal&nbsp;model&nbsp;of&nbsp;StableHLO,&nbsp;for&nbsp;proofs about&nbsp;programs | 🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;built&nbsp;yet. |  | #24 |
| Intel:&nbsp;load&nbsp;a&nbsp;kernel,&nbsp;copy&nbsp;memory&nbsp;and&nbsp;launch it | 🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;built&nbsp;yet. |  | #1439 |
| Write&nbsp;a&nbsp;kernel&nbsp;once&nbsp;and&nbsp;compile&nbsp;it&nbsp;for&nbsp;every GPU | 🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;built&nbsp;yet. |  | #1442 |
| Memory&nbsp;shared&nbsp;by&nbsp;the&nbsp;processor&nbsp;and&nbsp;the&nbsp;GPU, with&nbsp;no&nbsp;copy | 🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;built&nbsp;yet. |  | #300 |
| Intel:&nbsp;call&nbsp;oneMKL | 🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;built&nbsp;yet. |  | #1439 |
| Read&nbsp;a&nbsp;model&nbsp;as&nbsp;StableHLO,&nbsp;check&nbsp;facts&nbsp;about it&nbsp;and&nbsp;run&nbsp;it | 🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;built&nbsp;yet. |  | #24 |
| A&nbsp;ready-made&nbsp;package&nbsp;for&nbsp;GPUs&nbsp;and accelerators | 🟨&nbsp;0/2&nbsp;checkpoints | Planned&nbsp;as&nbsp;stack/gpu;&nbsp;see rfcs/0993-ptx-backend.md. |  | #22 |
| Test&nbsp;on&nbsp;real&nbsp;RISC-V&nbsp;hardware&nbsp;in&nbsp;CI | 🟨&nbsp;0/2&nbsp;checkpoints | CI&nbsp;has&nbsp;no&nbsp;such&nbsp;runner. |  | #14 |
| A&nbsp;proof&nbsp;that&nbsp;a&nbsp;kernel&nbsp;or&nbsp;operator&nbsp;gives&nbsp;the right&nbsp;result | 🟨&nbsp;0/2&nbsp;checkpoints | ptx-model&nbsp;has&nbsp;theorems&nbsp;about&nbsp;the&nbsp;PTX&nbsp;of&nbsp;some kernels&nbsp;written&nbsp;in&nbsp;Rattle,&nbsp;vector\_add&nbsp;and block\_sums&nbsp;among&nbsp;them,&nbsp;for&nbsp;every&nbsp;length&nbsp;and every&nbsp;order&nbsp;of&nbsp;their&nbsp;threads&nbsp;(block\_sums with&nbsp;blocks&nbsp;of&nbsp;a&nbsp;power&nbsp;of&nbsp;two).&nbsp;How&nbsp;floats round&nbsp;isn't&nbsp;part&nbsp;of&nbsp;them.&nbsp;Nothing&nbsp;for&nbsp;the other&nbsp;makers&nbsp;yet. |  | #1449 |
| A&nbsp;formal&nbsp;model&nbsp;of&nbsp;RISC-V,&nbsp;for&nbsp;proofs&nbsp;about its&nbsp;machine&nbsp;code | 🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;finished. |  | #14 |

<!-- /table -->

<!-- support:end -->

## أين تفيد المساعدة أكثر

| المجال | أمثلة | هل يلزم بناء Rattle؟ |
|---|---|---|
| التوثيق | تصحيح الأخطاء الإملائية، توضيح الخطوات الغامضة، إضافة أمثلة جديدة في الدليل | لا |
| أدوات AnTT | تطوير `antt-lsp`، ومنسّق الكود، ورسائل الأخطاء | لا، تُبنى AnTT عبر Cargo |
| أجهزة Mac | بناء AnTT مع التخزين المؤقت (cache) على Apple silicon: [التعليمات](../../antt/docs/building-on-macos.md) | لا |
| براهين وأمثلة | كتابة برامج مُتحقَّق منها جديدة ضمن [الأمثلة](../../rattle/examples) | نعم |
| المترجم والمكتبة | تحسين رسائل التشخيص، وإضافة دوال مكتبة بعقود صورية | نعم |
| البحث | [المسائل المفتوحة](../../README.md#open-questions) أدناه | افتح بلاغًا أولًا |

على أجهزة Mac ابدأ بـ [AnTT](../../antt/docs/building-on-macos.md)، إذ يُبنى في نحو عشر دقائق. أما مترجم Rattle الكامل فيُبنى على x86-64 Linux ويستغرق ساعات عدة؛ وعلى Mac يمكن استخدام آلة افتراضية تعمل بـ x86-64 Linux. نستهدف دعم Linux وmacOS وWindows وiOS وAndroid والويب وARM64 وRISC-V ومعالجات GPU، ولكل منها بلاغ متابعة (issue) في [خارطة الطريق](../../ROADMAP.yaml).

## كيف نعمل

- نرحّب بالمساهمات أيًا كان من كتبها، إنسانًا أو أداة. يُرجى توضيح ما إذا ساعدك نموذج لغوي في قالب طلب الدمج (PR).
- أنت مسؤول عن الـ PR الذي تقدّمه، فكن مستعدًا لشرحه ومناقشته.
- تتحقّق AnTT من صحة البراهين آليًا، لذلك يُقبَل البرهان الناجح بغض النظر عن طريقة كتابته.
- تخضع التعديلات في [القاعدة الموثوقة (trusted base)](../../CONTRIBUTING.yaml) لمراجعة بشرية دقيقة، لأن خطأً واحدًا فيها قد يسمح بمرور براهين خاطئة.
- التزم بالاحترام واللطف؛ فكثير من المساهمين جدد على التحقق الصوري. توضّح [مدونة السلوك](../../.github/CODE_OF_CONDUCT.md) ما نرحّب به، وما ينبغي تجنّبه، وكيفية الإبلاغ عن أي مشكلة.

---

*بقية هذا الملف مأخوذة من المستودع الأصلي وتصف Rattle كما أصدرته Anthropic.*

> [!WARNING]
> لم يخضع Rattle لتدقيق أمني بعد، لذلك لا ينبغي استخدامه لنشر أو التحقق من كود غير موثوق أو خبيث.

Rattle لغة برمجة تعتمد على الأنواع التابعة (dependent types) وتشبه Rust، وتهدف إلى:

- **الصحة:** يتيح Rattle التحقق الكامل من البرامج العامة وصولًا إلى بايتات الملف التنفيذي على المعالج المستهدف. سلامة الذاكرة مفعّلة افتراضيًا، وتدعم اللغة براهين الصحة الوظيفية للأنظمة الكبيرة مع التصريح الواضح بافتراضاتها عن البيئة.
- **سرعة الترجمة:** يستهدف Rattle بناءً للتنقيح (debug build) أسرع من Rust بـ 10 أضعاف، وبناءً تزايديًا سريعًا يستغرق أقل من 100ms من التعديل إلى إنتاج الملف الثنائي.
- **أداء الملفات الثنائية:** يتمتّع Rattle بقوة تعبير Rust ويلائم برمجة الأنظمة منخفضة المستوى، بدءًا من أنوية أنظمة التشغيل (kernels) ومشغّلاتها وصولًا إلى بيئات تشغيل اللغات والأنظمة الموزّعة، مع خلفية تحسين O3 (optimizing backend) مستقلة ومُتحقَّق منها بالكامل تنافس LLVM O3.

صُمّم Rattle لإتاحة تطوير برمجيات عامة عالية الأداء بضمانات صحة قوية وقاعدة كود موثوقة صغيرة نسبيًا، وليتكيّف مع قواعد الكود الضخمة وتطوّر قدرات النماذج الذكية؛ إذ تساعد النماذج الأقوى على أتمتة براهين لتطبيقات (implementations) أكثر تعقيدًا. ونؤمن بأن التحقق الصوري تقنية أساسية لبناء برمجيات صحيحة وآمنة حين تتولّى النماذج اللغوية كتابة معظم الكود.

ينقسم المستودع إلى ثلاثة أجزاء رئيسية:

| المجلد | المحتوى |
|---|---|
| [`rattle/`](../../rattle/README.md) | لغة Rattle: المترجم البرمجي، ومنطق البرامج، والمكتبة القياسية، والأمثلة |
| [`antt/`](../../antt/README.md) | AnTT: نظرية أنواع تابعة ومساعد برهان للعقود والبراهين |
| [`x86-model/`](../../x86-model/README.md) | نموذج صوري لمعالجات x86 وعمليات Linux مكتوب بـ Lean وAnTT |

## جولة سريعة

تُزوَّد دوال Rattle بشروط مسبقة (`requires`) وشروط لاحقة (`ensures`) مكتوبة بـ AnTT. على سبيل المثال، لا تحتوي [دالة الوصول هذه في `Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) على أي فحص للحدود وقت التشغيل، لأن كل مستدعٍ يُثبت برهانيًا أن الفهرس يقع ضمن المدى الصحيح.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

يمتلك Rattle دلالة صورية معرّفة بالكامل لـ MIR (التمثيل الوسيط للمترجم)، وتتحوّل عقود كل دالة إلى التزامات برهان على تمثيل MIR المقابل لها. بعد ذلك، يحوّل المترجم MIR إلى ملف تنفيذي لنظام x86 Linux عبر خلفيات ترجمة (backends) مُتحقَّق منها، ويجب على كل خلفية أن تُثبت أنها تحافظ على دلالة البرنامج المصدري. لم تُعرَّف بعد دلالة صورية للغة السطحية، لذلك نثق حاليًا بترجمة الواجهة الأمامية (frontend) من كود Rattle المصدري إلى MIR دون برهان عليها.

يُبنى المترجم نفسه ذاتيًا (bootstrapped) [انطلاقًا من AnTT](../../rattle/README.md#bootstrapping). للمزيد من التفاصيل، راجع [نموذج التهديد](../../rattle/docs/THREAT_MODEL.md).

## عروض توضيحية

### Rattle

- [مترجم مُتحقَّق منه](../../rattle/examples/exprc/README.md) يحوّل لغة تعبيرات صغيرة إلى ملفات تنفيذية لـ x86. مواصفته مجرد مفسّر بسيط، ونظريته سطر واحد: حين يحمّل Linux البايتات الناتجة ويشغّلها، تطبع المخرجات نفسها التي يعيدها المفسّر.
- [مكتبة zlib مُتحقَّق منها](../../rattle/examples/zlib/README.md) تفك ضغط الملفات كاملةً أسرع بنحو 1.5× من libdeflate، وهي أسرع مكتبة غير مُتحقَّق منها في قياساتنا الأولية. تحقّق ثلاثة تطبيقات (implementations) مواصفة واحدة من 500 سطر، وحتى كود التجميع (AVX-512) المضمَّن مُبرهَن.
- [متتبّع أشعة مُتحقَّق منه](../../rattle/examples/ray_tracer/README.md) مُبرهَن انطلاقًا من الفيزياء على الأعداد الحقيقية وصولًا إلى حسابات الفاصلة العائمة وتعليمات SIMD وتعدّد الخيوط. ثبت أن مواصفته تتقارب رياضيًا نحو معادلة التصيير (rendering equation)، وينافس تنفيذه متتبّعات الإنتاج على ملايين الأشكال (نتائج أولية).

### AnTT

- [معظم مكتبة Mathlib في Lean](../../antt/mathlib/README.md) متاحة كمكتبة AnTT: أكثر من 230,000 نظرية مُترجَمة ومفحوصة.
- [برهان Lean موجود لفرضية ريمان المعمّمة](../../antt/mathlib/README.md)، مبني على برهان Levent Alpöge بالتعاون مع Claude، تُرجِم إلى 1.4 GB من تعبيرات AnTT (terms) وفُحص بنجاح. ويُظهر ذلك أن المدقق نفسه الذي يفحص برامج Rattle قادر على التعامل مع رياضيات البحث المتقدم. مع ملاحظة أن هذا البرهان لم يخضع بعد لمراجعة الأقران.

### نموذج صوري لمعالج x86

- [يُقلع Linux على النموذج](../../x86-model/x86-examples/README.md) من لحظة إعادة الضبط حتى تشغيل سطر الأوامر (shell) على أربعة معالجات، كما يستطيع إقلاع نظام Linux ثانٍ داخل آلة افتراضية. النموذج قابل للتنفيذ في Lean، ومكتمل بما يكفي لتشغيل نواة حقيقية.
- تعمل [تطبيقات مستخدم كاملة](../../x86-model/x86-examples/README.md): GCC وPython وJava مع JIT وnginx وDoom، بل إن Lean نفسه يعمل على النموذج ويفحص برهانًا عن النموذج ذاته.
- يوضّح [مترجم مُتحقَّق منه للغة تعبيرات صغيرة مكتوب بـ Lean](../../x86-model/x86-demo/README.md)، المشابه لمترجم Rattle، كيفية برهنة البرامج مقابل النموذج.

## البدء

- لكتابة برامج Rattle، [ابنِ المترجم](../../rattle/README.md#building-from-source) واقرأ [الدليل](../../rattle/docs/GUIDE.md).
- لتعلّم AnTT، اقرأ [المقدمة](../../antt/docs/primer.md).
- للعمل مع وكيل ذكاء اصطناعي، زوّده بملفات [skills](../../skills). وهي بصيغة Agent Skills القياسية، ويمكنك نسخها مباشرةً إلى مجلد المهارات في أداتك.
- لتشغيل الملفات الثنائية على نموذج معالج x86، اتبع [تعليمات البناء](../../x86-model/README.md#building) واطّلع على [التطبيقات التجريبية](../../x86-model/x86-examples/README.md).

## اعتبارات أمنية

يسرد [نموذج التهديد](../../rattle/docs/THREAT_MODEL.md) القاعدة الموثوقة والثغرات المعروفة، بينما يصف [ملف README لمشروع AnTT](../../antt/README.md#trusted-base) القاعدة الموثوقة لمدقق البراهين.

- توجد ثغرات معروفة في كل من AnTT وRattle، وقد توجد ثغرات أخرى لم تُكتشف بعد. يُرجى عدم استخدامهما في بيئات الإنتاج.
- يعتمد البناء الذاتي (bootstrap) لأدوات Rattle على AnTT، وهي لم تخضع للتحقق الصوري بعد وتعتمد على أدوات Rust. لا تنتقل النظريات الخاصة بمترجم Rattle بصرامة كاملة إلى الملف التنفيذي `rattle` لأنه يرتبط ربطًا ساكنًا (statically linked) مع AnTT وmusl.
- تتوقف براهيننا عند نموذج x86 وLinux، وقد اختبرنا مطابقته للواقع، وليست مُبرهَنة. يفترض النموذج شروطًا عن البيئة لا يفحصها أحد وقت التشغيل، مثل خلوّ المعالج والنواة من الأخطاء، وعدم اتصال أي مصحّح أخطاء (debugger)، وعدم كتابة أي جهة (ولا حتى البرنامج نفسه) في ذاكرته عبر `/proc`. راجع [ملخص نموذج التهديد](../../rattle/docs/THREAT_MODEL.md#the-machine) وقائمتي الافتراضات الكاملتين لـ [Linux](../../x86-model/x86-user/docs/CLAIM.md) و[المعالج](../../x86-model/x86/docs/CLAIM.md).
- لا يحمي الفحص من ملفات البناء الخبيثة أو ذاكرة التخزين المؤقت المزوّرة؛ لا تشارك التخزين المؤقت (cache) في AnTT أو Bazel مع جهات أو مهام لا تثق بها.
- لا يقدّم Rattle أي ضمانات للبرامج المبنية من دون براهين.
- السكربتات في `tools` و`tests` مخصّصة للمدخلات الموثوقة فقط.

## مسائل مفتوحة

- **التأثيرات (effects):** تستطيع العقود حاليًا بيان استدعاءات النظام التي تنفّذها الدالة، وما إذا كانت قد تنهار أو لا تنتهي، لكن لكل واحدة آليتها الخاصة. هل يمكن توحيد ذلك ضمن نظام تأثيرات في اللغة السطحية؟
- **وضوح العقود:** كيف نجعل العقود مفهومة لقارئ لا يتقن AnTT؟ وكيف نصمّم المسار الأسهل والأضمن لتبنّي الأساليب الصورية دون تعقيد؟
- **منع التوقّف المفاجئ بسبب تجاوز سعة المكدّس أو الكومة:** تنمذج دلالة Rattle تجاوز سعة المكدّس (stack) والكومة (heap)، لكنها لا تستبعده بعد. كيف ينبغي تمثيل حدود الموارد في العقود وتمريرها إلى خلفية التحسين (optimizing backend)؟
- **برهنة الاستمرارية (liveness) والتنفيذ بزمن ثابت:** نستطيع حاليًا برهنة الانتهاء (termination)، لكننا لم نتمكن بعد من برهنة خاصية الاستمرارية أو خصائص الأمان المتعلقة بالتوقيت والقنوات الجانبية (side channels).
- **براهين واجهة الدوال الخارجية (FFI):** تُعامَل استدعاءات C على أن عقدها المعلَن صحيح افتراضيًا دون برهان (axiom)، ولا تغطّي أي نظرية الملف التنفيذي النهائي. هل يمكن ربط هذه النظريات بين اللغات المختلفة بسهولة؟
- **استخدام Rattle في تطوير أنوية الأنظمة (kernels):** يناسب Rattle تطوير الأنوية عالية الموثوقية، لكنه يحتاج إلى هدف مستقل (freestanding)، ونموذج للعتاد، ومقاطع بلغة التجميع (assembly) خارج اتفاقية الاستدعاء القياسية (calling convention).
- **دعم أهداف أكثر:** كيف يمكن برهنة حزم المكتبات عبر معماريات وأنظمة تشغيل متعددة؟ لا ندعم حاليًا سوى x86-64 Linux دون glibc.
- **توسيع نطاق التحقق:** يتحقق Rattle اليوم من عملية مستخدم واحدة على Linux. كيف يمكن توسيع ذلك ليشمل براهين لأنظمة موزّعة كبيرة؟
- **التبنّي التدريجي:** كيف نسهّل إدخال Rattle تدريجيًا ضمن شجرة حزم Rust الحالية (crate graph)، ومن منظومات لغوية أخرى مثل JavaScript وJVM و.NET؟
- **الأدوات وإدارة الحزم:** لا يزال Rattle يفترض مستودعًا موحّدًا (monorepo) يُدار بـ Bazel ولا يوفّر سجل حزم.

## شكر وتقدير

يبني Rattle على عقود من أبحاث مجتمع لغات البرمجة، ونَدين بالكثير إلى:

- **Rust:** تستند صياغة Rattle ونظام أنواعها وتمثيل MIR ومكتبتها القياسية إلى Rust، بينما يتّبع مدقّق الاستعارة (borrow checker) تصميم Polonius. ويستمدّ تصميم التثبيت في الذاكرة (pinning) أفكاره من مقالات withoutboats، وخصوصًا Pinned Places (withoutboats, 2024).
- **RustBelt وما تلاه:** يقوم منطق البرامج لدينا على Iris (Jung et al., JFP 2018) وRustBelt (Jung et al., POPL 2018) وRustBelt Meets Relaxed Memory (Dang et al., POPL 2020) وRustHornBelt (Matsushita et al., PLDI 2022) وRefinedRust (Gäher et al., PLDI 2024) والورقة المكمّلة له (Gäher et al., OOPSLA 2026) وNola (Matsushita et al., PLDI 2025).
- **الدلالات الصورية:** تستفيد دلالة MIR من MiniRust وMiri (Jung et al., POPL 2026) وInteraction Trees (Xia et al., POPL 2020) وChoice Trees (Chappe et al., POPL 2023) وVIP (Lepigre et al., POPL 2022).
- **الانتهاء والخلوّ من الجمود:** نتّبع أعمال Deadlock-Free Channels and Locks (Leino et al., ESOP 2010) وModular Termination Verification (Jacobs et al., ECOOP 2015) وGhost Signals (Reinhard et al., CAV 2021).
- **الترجمة المُتحقَّق منها:** تسير براهين خلفية الترجمة (backend) على نهج أوراق CompCert (Leroy, CACM 2009) وConcurrent CompCert (Cuellar et al., Princeton TR 2020) وSequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **المترجمات وبيئات التشغيل:** استلهمنا أسلوب الأنواع العامة من Swift، وكثيرًا من التحسينات من LLVM، وتصميم المترجم الموجَّه بالبيانات من Zig، وتصميم مخصّص الذاكرة (allocator) من Mimalloc (Leijen et al., APLAS 2019).
- **نظرية الأنواع:** تطبّق AnTT نظرية الأنواع المكعبية الديكارتية (Cartesian cubical type theory) (Angiuli et al., MSCS 2021) مع الأنواع الاستقرائية العليا (Cavallo et al., POPL 2019). وتستفيد من cooltt وredtt وAgda وcctt وsmalltt لـ András Kovács، بينما تتبع مكتباتها نهج Lean وMathlib.
- **نمذجة المعالج والذاكرة:** نطبّق الدلالة التشغيلية غير الحتمية القياسية لمعالجات x86. تستند دلالة التعليمات إلى أدلة Intel وAMD وإلى استخلاص السلوك من بيانات تجريبية مرصودة على غرار Stratified Synthesis (Heule et al., PLDI 2016)، ونعتمد نموذج الذاكرة x86-TSO (Sewell et al., CACM 2010).

القوائم الكاملة في [الأعمال ذات الصلة بـ Rattle](../../rattle/RELATED_WORK.md)، و[مراجع AnTT](../../antt/docs/sources.md)، و[الإشعارات](../../NOTICE).

## شكرًا

شكرًا لـ [GitHub](https://github.com) و[CodeRabbit](https://www.coderabbit.ai) و[Latchkey](https://latchkey.dev) على دعم Open Rattle.

## الرخصة

Copyright 2026 Anthropic PBC

الكود مرخَّص برخصة [Apache License 2.0](../../LICENSE) ما لم ينص ملف `NOTICE` أو رخصة مجلد على خلاف ذلك. ويسرد [`NOTICE`](../../NOTICE) إشعارات أعمال الآخرين.

</div>
