<div dir="rtl">

# Open Rattle: اوپن سورس Rattle جس میں آپ تعاون کر سکتے ہیں

<!-- intro:start -->
Open Rattle، Rattle کا اوپن سورس کمیونٹی فورک ہے۔ Rattle ایک Rust جیسی پروگرامنگ زبان ہے جس کے پروگرام مشین سے جانچے گئے ثبوت رکھتے ہیں۔
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**اسپانسرز:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[اسپانسر بنیں →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**خوش آمدید!** Open Rattle، [Rattle](https://github.com/anthropics/rattle) کا اوپن سورس کمیونٹی فورک ہے، جو Anthropic کی Rust جیسی زبان ہے جس کے پروگرام مشین سے جانچے گئے ثبوتوں کے ساتھ آتے ہیں۔ اصل ذخیرہ ایک تحقیقی پیش نظارہ ہے جو شراکت قبول نہیں کرتا۔ یہاں ہم کرتے ہیں: لوگوں سے، AI ایجنٹس سے، اور ایجنٹس کے ساتھ کام کرنے والوں سے۔ ویب سائٹ: [openrattle.org](https://openrattle.org/)۔ گفتگو: [Discord](https://discord.gg/gbQxNXMdR2)۔ Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/)۔ پیکجز: [crates.openrattle.org](https://crates.openrattle.org/) ان کی فہرست دیتا ہے؛ کوئی بھی [ایک شائع کر سکتا ہے](../../stack/cargo-rattle/GUIDE.md#publish-a-package)۔

**فنڈنگ محفوظ: Open Rattle اگلے دو سال کے لیے مکمل طور پر پائیدار ہے۔** ہر پل ریکویسٹ جانچی جاتی ہے اور 24 گھنٹوں میں فیصلہ ملتا ہے۔

**کوئی سیکیورٹی خامی ملی، یا کوئی غلط ثبوت جو پاس ہو جاتا ہے؟ [یہاں نجی طور پر رپورٹ کریں](https://github.com/openrattleorg/rattle/security/advisories/new)۔** کوئی بھی GitHub اکاؤنٹ رپورٹ بھیج سکتا ہے، اور ہم سے پہلے پوچھنے کی ضرورت نہیں۔ اسے صرف مینٹینرز دیکھتے ہیں۔ براہ کرم اس کے لیے عوامی مسئلہ نہ کھولیں۔

بلا جھجھک کوئی بھی مسئلہ یا پل ریکویسٹ بھیجیں۔ ہم ایماندارانہ غلطی پر کبھی کسی پر پابندی نہیں لگاتے، صرف جان بوجھ کر بدنیتی والے کوڈ پر۔ ہم آنے والی زیادہ تر چیزیں ضم کرتے اور تیزی سے چلتے ہیں، اس لیے یہاں شراکتیں جلدی بڑھتی ہیں۔ مینٹینرز کے اپنے نوٹس (`MISTAKES.yaml`، `TODO.yaml`، `OPTIMIZE.yaml` اور `reviews/`) عوامی ہیں، تاکہ آپ کا AI ان سے سیکھ سکے۔ Anthropic اور OpenAI اوپن سورس شراکت داروں کو مفت Claude اور Codex پلان دینے والے پروگرام چلاتے ہیں: یہاں آپ کا کام آپ کی درخواست کو مضبوط کر سکتا ہے۔

**پل ریکویسٹ کھولنے سے پہلے جانچیں چلائیں:** کمٹ کریں، `python3 tools/check.py` چلائیں، جو وہ بتائے ٹھیک کریں، اور جو سطر وہ چھاپے اسے PR کی تفصیل میں ڈالیں: یہ اعلان ہے کہ آپ کی جانچیں سبز ہیں۔ اس کے بغیر، یا سرخ نتیجے کے ساتھ، CI شروع نہیں ہوتا، PR ضم نہیں ہو سکتی، اور بوٹ اسے آپ کو واپس بھیج دیتا ہے۔ کمانڈ آپ کی تبدیلی کے مطابق جانچیں چنتی ہے اور وہ چیزیں گنواتی ہے جو آپ کی مشین نہیں چلا سکی۔ ایماندارانہ غلطی ٹھیک ہے کیونکہ وہ اندر نہیں جا سکتی: CI ہر پل ریکویسٹ کو دوبارہ جانچتا ہے، اور جب تک ہر جانچ کامیاب نہ ہو، کچھ ضم نہیں ہوتا۔ جب کوئی ناکام ہو تو آپ یا آپ کا AI اسے ٹھیک کر کے دوبارہ پش کرتا ہے؛ مینٹینرز آپ کے لیے ٹھیک نہیں کرتے۔ مرکزی حصے کو چھونے والی پل ریکویسٹ پر CI کور مینٹینر شروع کرتا اور اس کا جائزہ لیتا ہے۔

> [!NOTE]
> Open Rattle کا Anthropic سے کوئی الحاق نہیں اور نہ ہی Anthropic اس کی توثیق کرتا ہے۔ "Rattle"، Anthropic کے اصل منصوبے کا نام ہے۔ یہ فورک اس کے شراکت دار چلاتے ہیں، اور اصل فائلوں میں ہماری تبدیلیاں Git تاریخ میں ہیں۔

## یہاں سے شروع کریں

| آپ ہیں | اس سے شروع کریں |
|---|---|
| Rattle میں نئے | [رہنما](../../rattle/docs/GUIDE.md)، پھر [AnTT کا ابتدائی سبق](../../antt/docs/primer.md) |
| کرنے کے کام کی تلاش میں | ترتیب کے لیے [ROADMAP.yaml](../../ROADMAP.yaml) اور دہرے کام سے بچنے کے لیے [کھلی پل ریکویسٹس](https://github.com/openrattleorg/rattle/pulls) دیکھیں |
| تعاون کے لیے تیار | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): تبدیلی کیسے شامل ہوتی ہے |
| کسی بڑے ہدف کی تلاش میں | [ROADMAP.yaml](../../ROADMAP.yaml): Windows، macOS، iOS، Android، ویب، RISC-V، ARM64، GPUs |
| فیصلے کیسے ہوتے ہیں | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) اور [MAINTAINERS](../../MAINTAINERS) |
| AI ایجنٹ (یا اسے چلانے والے) | [AGENTS.md](../../AGENTS.md) اور [skills](../../skills)، پھر CONTRIBUTING.yaml |
| جس کی PR اصل ذخیرے پر ہے | اسے یہاں کھولیں۔ ہمیں اس کا جائزہ لے کر خوشی ہوگی |
| جسے سیکیورٹی خامی ملی | [نجی طور پر رپورٹ کریں](https://github.com/openrattleorg/rattle/security/advisories/new)، پہلے پوچھنے کی ضرورت نہیں |
| جس کے پاس سوال یا خیال ہے | [مسئلہ کھولیں](https://github.com/openrattleorg/rattle/issues/new) |

### ذخیرے کا نقشہ

- **کوڈ:** [`rattle/`](../../rattle/README.md) میں زبان، کمپائلر اور معیاری لائبریری ہیں؛ [`antt/`](../../antt/README.md) پروف چیکر ہے؛ [`stack/`](../../stack/README.md) ویب ایپلیکیشن اسٹیک ہے۔ اس کا crate انڈیکس دکھاتا ہے کہ ہر crate کیا کرتا ہے اور کس پر منحصر ہے۔
- **دستاویزات:** [زبان کی رہنما](../../rattle/docs/GUIDE.md) `rattle/docs/` میں ہے۔ جڑ کا [`docs/`](../../docs/templates/project-yaml/README.md) منصوبے کے YAML ٹیمپلیٹس رکھتا ہے؛ [`stack/docs/`](../../stack/docs/README.md) وہ ٹول ہے جو API صفحات بناتا ہے۔
- **حالت:** ابھی کیا چلتا ہے، اس کے لیے [crate انڈیکس](../../stack/README.md) یا [پلیٹ فارم سپورٹ](../../README.md#platform-support) سے شروع کریں۔ [PLAN](../../PLAN.yaml) موجودہ اہداف، [TODO](../../TODO.yaml) مخصوص کھلے کام، اور [ROADMAP](../../ROADMAP.yaml) طویل مدتی پلیٹ فارم اہداف دکھاتا ہے۔

## دس منٹ میں آزمائیں

AnTT، یعنی پروف چیکر، Linux اور Apple silicon Mac پر Cargo سے بنتا ہے۔ آپ کو Git اور [rustup](https://rustup.rs) چاہیے؛ پہلی `cargo` رن مقررہ ٹول چین انسٹال کرتی ہے۔

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

آخری کمانڈ AnTT کی معیاری لائبریری جانچتی ہے۔ اس کی آخری سطر بتائے گی کہ کتنے اعلانات قبول ہوئے، اور `0 not`۔ اب آپ `antt/lib` میں کوئی ثبوت بدل کر دوبارہ جانچ سکتے ہیں۔ تفصیل [macOS پر AnTT بنانا](../../antt/docs/building-on-macos.md) میں ہے، اور [ابتدائی سبق](../../antt/docs/primer.md) زبان سکھاتا ہے۔ Rattle کمپائلر کا بلڈ x86-64 Linux پر زیادہ لمبا ہے: دیکھیں [سورس سے بنانا](../../rattle/README.md#building-from-source)۔

## آپ کی پہلی پل ریکویسٹ

| مرحلہ | کیا کریں |
|---|---|
| 1. ایک چھوٹی چیز چنیں | ٹائپنگ کی غلطی، دستاویز کا غیر واضح قدم، یا [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. فورک اور برانچ | یہ ذخیرہ GitHub پر فورک کریں اور تبدیلی کے نام پر برانچ بنائیں |
| 3. تبدیلی کریں | ایک موضوع۔ کمٹ کریں، `python3 tools/check.py` چلائیں اور جو بتائے ٹھیک کریں (لازمی) |
| 4. پل ریکویسٹ کھولیں | `main` میں۔ کمانڈ کی چھاپی سطر ٹیمپلیٹ میں ڈالیں، اور بتائیں کہ کس AI ماڈل نے مدد کی، اگر کی |
| 5. جواب پڑھیں | جانچیں اور جائزہ واپس آتا ہے۔ جو ملے ٹھیک کر کے دوبارہ پش کریں؛ ہر جانچ کامیاب ہونے پر ضم ہو جاتی ہے |

## Open Rattle کا موازنہ

Rattle کا ہر فورک، اپنی کمٹس کے لحاظ سے درجہ بند۔ [`tools/site-stats`](../../tools/site-stats) کا stats کام ہر چند منٹ میں دوبارہ گنتی کر کے یہ جدول بناتا ہے؛ متن کی صورت میں دیکھنے کے لیے اس پر کلک کریں۔

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## اصل Rattle میں ہم نے کیا اضافہ کیا

Open Rattle، [Anthropic کے Rattle](https://github.com/anthropics/rattle) سے شروع ہوتا ہے اور اس کی ہر چیز برقرار رکھتا ہے۔ یہ جدول دونوں کی مکمل خصوصیات گنتا ہے؛ جدول [openrattle.org](https://openrattle.org/#original) پر بھی ہے۔

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

ہماری اپنی خصوصیات کی فہرست پر گنا گیا، منصوبہ بند ہوں یا نہیں۔ ہمارا زیادہ تر اضافہ ٹیسٹ شدہ ہے، ابھی ثابت شدہ نہیں۔

<!-- original:end -->

## پلیٹ فارم سپورٹ

Rattle کا کتنا حصہ مکمل ہے، گنا ہوا: 25/150 کا مطلب ہے 150 میں سے 25 مکمل، اور پوری گنتی سبز ہوتی ہے۔ ہر خصوصیت کی اپنی قطار اور چیک پوائنٹس ہیں: UI جدول ہر پلیٹ فارم پر ہر کلک، کلید اور مینو دکھاتا ہے، اور اس کے نیچے فہرستیں ہر مکمل خصوصیت کے پیچھے والا ٹیسٹ بتاتی ہیں؛ [ROADMAP.yaml](../../ROADMAP.yaml) ثبوت کی سطحیں A1 سے A3 سمجھاتا ہے۔ یہی جدول [openrattle.org](https://openrattle.org/#support) پر ہیں۔ دونوں `main` پر [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) سے بنتے ہیں اور خود بخود اس کے ساتھ چلتے ہیں: کوئی خصوصیت اسے مکمل کرنے والی پل ریکویسٹ آنے کے چند منٹ بعد سبز ہو جاتی ہے۔

<!-- support:start -->

🟢 مکمل: ہر چیک پوائنٹ پورا · 🟡 تیاری میں: 25/150 کا مطلب ہے 150 میں سے 25 مکمل · 🔴 منصوبہ بند نہیں · ⚪ لاگو نہیں

**آپریٹنگ سسٹمز اور پروسیسرز**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**فرنٹ اینڈ اور UI: ہر پلیٹ فارم پر ہر خصوصیت**

**کتنا کام کرتا ہے، گنا ہوا**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**ماؤس، ٹریک پیڈ اور قلم**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPads اور Android فون اور ٹیبلٹ کمپیوٹر کی طرح ماؤس یا ٹریک پیڈ قبول کرتے ہیں؛ iPhone پوائنٹر صرف AssistiveTouch سیٹنگ سے دکھاتا ہے۔ ماخذ: [Apple، پوائنٹر تعاملات](https://developer.apple.com/documentation/uikit/pointer-interactions)، [Apple، iPhone پوائنٹرز](https://support.apple.com/en-us/111775)، [Android، بڑی اسکرینوں پر ان پٹ](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens)۔

**ٹچ اسکرینیں**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS یہاں اس لیے ہے کہ ٹچ ڈسپلے والے Mac نومبر 2026 میں فروخت ہونے لگے؛ دوسرے Mac پر ان قطاروں کے لیے Sidecar سے جڑا iPad چاہیے۔ ماخذ: [Apple، اشارے](https://developer.apple.com/design/human-interface-guidelines/gestures)، [Apple، macOS کے لیے ڈیزائن](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos)۔

**کی بورڈ، متن اور کلپ بورڈ**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

ایپ کے اندر کے شارٹ کٹس ہارڈویئر کی بورڈ کے ساتھ iPhone، iPad اور Android پر بھی چلتے ہیں۔ عالمی شارٹ کٹس، جو دوسری ایپ سامنے ہونے پر بھی کام کرتے ہیں، ڈیسک ٹاپ سسٹمز کے لیے ہیں: ہمیں ان کے لیے iOS کی کوئی کال نہیں ملی، اور Android پر صرف accessibility سروس دوسری ایپس کی کلیدیں دیکھتی ہے۔ ماخذ: [Apple، UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand)، [Android، کی بورڈ شارٹ کٹس](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands)، [Android، AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService)، [Windows، RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey)، [Linux، GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html)۔

**فارم فیلڈز**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**اسکرولنگ اور لے آؤٹ**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**مینو، ڈائیلاگ اور پاپ اپس**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**تیار شدہ اجزا**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**ظاہری شکل، میڈیا اور اینیمیشن**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**رسائی پذیری اور زبانیں**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**اجزا**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**سگنلز اور اسٹیٹ**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Async کام اور ٹائمرز**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**صفحات اور روٹنگ**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**ویب صفحات**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**سرور فنکشنز**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**کمپیوٹر یا فون پر ایپس**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPads اور Android بھی ایک ایپ کی کئی ونڈوز کھولتے ہیں، اور iPadOS 26 میں ایپس کے لیے مینو بار ہے۔ وائبریشن میں ویب کا Vibration API (ہر براؤزر میں نہیں)، Mac ٹریک پیڈز اور اس کی حامل Windows ڈیوائسز شامل ہیں۔ ماخذ: [Apple، OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction)، [Apple، UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem)، [Android، ملٹی ونڈو](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode)، [MDN، Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API)، [Apple، NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager)، [Windows، haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics)۔

**ڈیولپر ٹولز**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**انفرا: چلانا اور تعینات کرنا**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**انفرا: اسٹوریج، ڈیٹابیس، قطاریں اور AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**انفرا: صرف ایک فراہم کنندہ کے پاس**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**سائن ان، اکاؤنٹس اور کلاؤڈ سیو**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a کا مطلب ہے کہ فراہم کنندہ کی اپنی دستاویزات ایسی کوئی سروس نہیں دکھاتیں۔ GitHub، Amazon اور X صارف کے لیے ID ٹوکن نہیں دیتے، اس لیے Rattle ان کے API سے پوچھے گا کہ کس نے سائن ان کیا۔ Amazon اور LinkedIn پروگرام سے رسائی منسوخ کرنے کا کوئی طریقہ دستاویز نہیں کرتے۔ کام #70 میں ٹریک ہوتا ہے۔ ماخذ: [Google](https://developers.google.com/identity/openid-connect/openid-connect)، [Apple](https://developer.apple.com/documentation/signinwithapplerestapi)، [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc)، [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps)، [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html)، [Steam](https://partner.steamgames.com/doc/features/auth)، [Play Games saves](https://developer.android.com/games/pgs/savedgames)، [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account)، [OneDrive ایپ فولڈر](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder)، [Xbox اسٹوریج](https://devdocs.xbox.com/services/xbox-services/storage)، [Steam Cloud](https://partner.steamgames.com/doc/features/cloud)۔

**چپس، Python اور PyTorch: کمپائل اور رن**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

چھوٹے الفاظ بنانے والے کے اپنے اس ٹول کا نام بتاتے ہیں جو Rattle استعمال کرے گا۔ Python اور PyTorch چپس نہیں: ان کے کالم بتاتے ہیں کہ وہی چیز ان میں لکھے کوڈ تک کیسے پہنچتی ہے۔ RISC-V ایک پروسیسر ہے، اس لیے پروگرام براہ راست اس پر چلتے ہیں اور اس میں کچھ نقل نہیں ہوتا۔ کام GPUs کے لیے #22، TPU، Trainium اور Inferentia کے لیے #24، RISC-V کے لیے #14 اور Python و PyTorch کے لیے #26 میں ٹریک ہوتا ہے۔ ماخذ: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html)، [Intel، Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html)، [Apple، synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events)، [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html)۔

**چپس، Python اور PyTorch: ریاضی، ماڈلز اور کئی چپس**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU، Trainium اور Inferentia اپنے انسٹرکشن سیٹ شائع نہیں کرتے، اس لیے Rattle ان تک StableHLO اور ان کے اپنے کمپائلرز کے ذریعے پہنچتا ہے۔ ماخذ: [AMD ROCm ریلیز نوٹس](https://rocm.docs.amd.com/en/latest/about/release-notes.html)، [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html)، [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html)، [Cloud TPU پر PyTorch](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu)۔

**چپس، Python اور PyTorch: ٹولز، ٹیسٹ اور ثبوت**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

بنانے والے کا کمپائلر، ڈرائیور اور چپ قابلِ اعتماد مانے جاتے ہیں، ثابت شدہ نہیں۔

**پورے اسٹیک میں**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**زبان: ہر خصوصیت**

**مکمل**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**تیاری میں**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**منصوبہ بند نہیں**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**معیاری لائبریری: ہر خصوصیت**

**مکمل**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**تیاری میں**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**کمپائلر: ہر خصوصیت**

**مکمل**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**تیاری میں**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**منصوبہ بند نہیں**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**ثبوت: ہر خصوصیت**

**مکمل**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**تیاری میں**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**ٹولز: ہر خصوصیت**

**مکمل**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**تیاری میں**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**بیک اینڈ اور سرورز: ہر خصوصیت**

**مکمل**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**تیاری میں**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**کلاؤڈ اور انفراسٹرکچر: ہر خصوصیت**

**مکمل**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**تیاری میں**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPUs، ایکسلریٹرز اور Python: ہر خصوصیت**

**مکمل**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**تیاری میں**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## مدد کے اچھے مقامات

| شعبہ | مثالیں | Rattle بلڈ درکار؟ |
|---|---|---|
| دستاویزات | ٹائپنگ غلطیاں، غیر واضح قدم، رہنما میں مزید مثالیں | نہیں |
| AnTT ٹولنگ | `antt-lsp`، فارمیٹر، غلطی کے پیغامات | نہیں، AnTT، Cargo سے بنتا ہے |
| Mac | AnTT، Apple silicon پر بنتا اور کیش کرتا ہے: [طریقہ](../../antt/docs/building-on-macos.md) | نہیں |
| ثبوت اور مثالیں | [مثالوں](../../rattle/examples) میں نئے تصدیق شدہ پروگرام | ہاں |
| کمپائلر اور لائبریری | تشخیصی پیغامات، معاہدوں والے لائبریری فنکشنز | ہاں |
| تحقیق | نیچے دیے [کھلے سوالات](../../README.md#open-questions) | پہلے مسئلہ کھولیں |

Mac پر [AnTT](../../antt/docs/building-on-macos.md) سے شروع کریں: یہ تقریباً دس منٹ میں بنتا ہے۔ مکمل Rattle کمپائلر x86-64 Linux پر بنتا ہے اور گھنٹے لیتا ہے؛ Mac پر x86-64 Linux VM کام کرتی ہے۔ ہدف Linux، macOS، Windows، iOS، Android، ویب، ARM64، RISC-V اور GPUs ہیں۔ [روڈ میپ](../../ROADMAP.yaml) میں ہر ایک کا ٹریکنگ مسئلہ ہے۔

## ہم کیسے کام کرتے ہیں

- ہر شراکت خوش آمدید، چاہے کسی نے یا کسی چیز نے لکھی ہو۔ بتائیں اگر LLM نے مدد کی۔ PR ٹیمپلیٹ پوچھتا ہے۔
- اپنی PR کے آپ ذمہ دار ہیں۔ اسے سمجھانے کے لیے تیار رہیں۔
- ثبوت AnTT جانچتا ہے، اس لیے جو ثبوت پاس ہو وہ شمار ہوتا ہے، چاہے جیسے بھی لکھا گیا ہو۔
- [قابلِ اعتماد بنیاد](../../CONTRIBUTING.yaml) کی تبدیلیوں کا انسان احتیاط سے جائزہ لیتا ہے، کیونکہ وہاں ایک بگ غلط ثبوت پاس کرا سکتا ہے۔
- مہربان رہیں۔ یہاں بہت سے لوگ formal verification میں نئے ہیں۔ ہمارے [کمیونٹی قواعد](../../.github/CODE_OF_CONDUCT.md) بتاتے ہیں کہ ہمیں کیا دیکھنا پسند ہے، کیا چھوڑنا ہے اور کچھ غلط ہو تو ہمیں کیسے بتائیں۔

---

*اس README کا باقی حصہ اصل ذخیرے سے ہے اور Rattle کو ویسا ہی بیان کرتا ہے جیسا Anthropic نے جاری کیا۔*

> [!WARNING]
> Rattle کا سیکیورٹی آڈٹ نہیں ہوا، اس لیے اسے تعیناتی یا غیر معتبر یا بدنیتی والے کوڈ کی تصدیق کے لیے استعمال نہ کریں۔

Rattle ایک Rust جیسی، dependently-typed زبان ہے جس کے اہداف یہ ہیں:

- **درستی**: Rattle عام مقصد کے پروگراموں کی شروع سے آخر تک تصدیق ممکن بناتا ہے، ہدف پروسیسر پر چلنے والے ان کے executable کے بائٹس تک۔ اس میں بطور ڈیفالٹ میموری سیفٹی شامل ہے مگر یہ بڑے سسٹمز کے فعالی درستی ثبوتوں تک بڑھتا ہے، اور اپنے ماحول کے بارے میں مفروضے صاف بیان کرتا ہے۔
- **تیز کمپائلیشن**: Rattle کا ہدف Rust سے 10 گنا تیز ڈیبگ بلڈز اور تیز انکریمنٹل بلڈز ہیں، جہاں انکریمنٹل موڈ میں ترمیم سے بائنری تک 100ms سے کم لگے۔
- **تیز بائنریز**: Rattle، Rust جتنا اظہاری ہے اور OS کرنلز اور ڈرائیورز سے زبان کے رن ٹائمز اور تقسیم شدہ سسٹمز تک نچلی سطح کی سسٹمز پروگرامنگ کے لیے موزوں ہے۔ اس کا مکمل تصدیق شدہ، self-hosted O3 بیک اینڈ ہے جو LLVM O3 کا مقابلہ کرتا ہے۔

ہم نے Rattle اس لیے بنایا کہ مضبوط درستی ضمانتوں اور نسبتاً چھوٹے قابلِ اعتماد کوڈ بیس والے اعلیٰ کارکردگی، عام مقصد کے پروگرام بن سکیں۔ Rattle کا ڈیزائن بڑے کوڈ بیسز اور ماڈلز کی بڑھتی ذہانت کے ساتھ پھیلنے کے لیے ہے، جہاں زیادہ ذہین ماڈلز پیچیدہ تر نفاذ کے ثبوت مشینی بنانے میں مدد کر سکیں۔ ہمارا یقین ہے کہ جب زیادہ تر کوڈ LLMs لکھیں تو پروگراموں کی formal verification درست اور محفوظ سافٹ ویئر کی تیاری کے لیے اہم ٹیکنالوجی ہے۔

اس ذخیرے میں کئی بڑے اجزا ہیں:

| فولڈر | مواد |
|---|---|
| [`rattle/`](../../rattle/README.md) | Rattle زبان: اس کا کمپائلر، پروگرام منطق، معیاری لائبریری اور مثالیں |
| [`antt/`](../../antt/README.md) | AnTT، وہ dependent type theory اور پروف اسسٹنٹ جس میں معاہدے اور ثبوت لکھے جاتے ہیں |
| [`x86-model/`](../../x86-model/README.md) | x86 پروسیسرز اور Linux processes کا formal ماڈل، Lean اور AnTT دونوں میں |

## جائزہ

Rattle فنکشنز پر `requires` اور `ensures` معاہدے لکھے جاتے ہیں، جو AnTT میں بیان ہوتے ہیں۔ مثلاً [ایک `Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) کے اس accessor میں کوئی bounds check نہیں، کیونکہ ہر کال کرنے والا ثابت کرتا ہے کہ انڈیکس حدود میں ہے۔

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle کی MIR، یعنی کمپائلر کی درمیانی نمائندگی، پر مکمل طور پر متعین formal semantics ہے، اور فنکشن کے معاہدے اس کی MIR پر ثبوت کی ذمہ داریوں میں بدل دیے جاتے ہیں۔ پھر کمپائلر تصدیق شدہ بیک اینڈز سے MIR کو x86 Linux executable میں بدلتا ہے، اور ہر بیک اینڈ کو ثابت کرنا ہوتا ہے کہ وہ اصل پروگرام کی semantics برقرار رکھتا ہے۔ چونکہ سطحی زبان کی فی الحال متعین semantics نہیں، اس لیے Rattle سورس سے MIR تک فرنٹ اینڈ کی کمپائلیشن پر بھروسہ کیا جاتا ہے۔

کمپائلر خود [براہ راست AnTT سے bootstrap](../../rattle/README.md#bootstrapping) ہوتا ہے۔ مزید تفصیل کے لیے [threat model](../../rattle/docs/THREAT_MODEL.md) دیکھیں۔

## مظاہرے

### Rattle

- ایک چھوٹی expression زبان سے x86 executables تک [تصدیق شدہ کمپائلر](../../rattle/examples/exprc/README.md)۔ اس کی specification صرف ایک interpreter ہے، اور theorem ایک سطر کا: جب Linux اس کے نکالے بائٹس لوڈ کر کے چلائے تو وہ وہی چھاپتے ہیں جو interpreter لوٹاتا ہے۔
- [تصدیق شدہ zlib](../../rattle/examples/zlib/README.md) جو پوری فائلیں libdeflate سے تقریباً 1.5x تیزی سے decompress کرتی ہے، جو ہمارے ابتدائی benchmark میں تیز ترین غیر تصدیق شدہ لائبریری ہے۔ تین نفاذ ایک ہی 500 سطری specification پوری کرتے ہیں، اور inline AVX-512 assembly تک ثابت ہے۔
- [تصدیق شدہ ray tracer](../../rattle/examples/ray_tracer/README.md)، جو حقیقی اعداد پر طبیعیات سے لے کر floating point، SIMD اور threads تک ثابت ہے۔ اس کی specification کا rendering equation پر converge ہونا ثابت ہے، اور نفاذ لاکھوں shapes پر صنعتی ray tracers کا مقابلہ کرتا ہے (ابتدائی)۔

### AnTT

- [Lean کی تقریباً پوری Mathlib](../../antt/mathlib/README.md)، AnTT لائبریری کی صورت میں: 230,000 سے زیادہ theorems، ترجمہ شدہ اور جانچے ہوئے۔
- [Generalized Riemann Hypothesis کا ایک موجودہ Lean ثبوت](../../antt/mathlib/README.md)، جو Claude کے ساتھ Levent Alpöge کے ثبوت پر مبنی ہے، 1.4 GB کی AnTT proof terms میں ترجمہ کر کے جانچا گیا۔ وہی چیکر جو آپ کے Rattle پروگرام تصدیق کرتا ہے، تحقیقی ریاضی تک پھیلتا ہے۔ نوٹ کریں کہ اس ثبوت کا ابھی peer review نہیں ہوا۔

### formal x86 پروسیسر ماڈل

- [Linux اس ماڈل پر boot ہوتا ہے](../../x86-model/x86-examples/README.md)، reset سے چار پروسیسرز پر shell تک۔ یہ virtual machine کے اندر دوسرا Linux بھی boot کر سکتا ہے۔ ماڈل executable ہے (Lean میں) اور اصل کرنل چلانے کے لیے کافی مکمل۔
- GCC، Python، JIT سمیت Java، nginx اور Doom جیسی [مکمل user-space ایپلیکیشنز](../../x86-model/x86-examples/README.md) چلتی ہیں۔ Lean بھی ماڈل پر چلتا ہے، جہاں وہ ماڈل پر چلتے ہوئے ماڈل کے بارے میں ثبوت جانچتا ہے۔
- [Lean میں ایک چھوٹی expression زبان کا تصدیق شدہ کمپائلر](../../x86-model/x86-demo/README.md)، Rattle والے کا ہم پلہ، دکھاتا ہے کہ ماڈل کے خلاف پروگرام کیسے ثابت کیے جائیں۔

## آغاز

- Rattle پروگرام لکھنے کے لیے [کمپائلر بنائیں](../../rattle/README.md#building-from-source) اور [رہنما](../../rattle/docs/GUIDE.md) پڑھیں۔
- AnTT سیکھنے کے لیے [ابتدائی سبق](../../antt/docs/primer.md) پڑھیں۔
- AI ماڈل کے ساتھ کام کے لیے اسے [skills](../../skills) دیں۔ یہ Agent Skills فارمیٹ پر ہیں، اس لیے آپ انہیں اپنے ٹول کے skills فولڈر میں نقل کر سکتے ہیں۔
- x86 پروسیسر ماڈل پر بائنریز چلانے کے لیے اس کی [بلڈ ہدایات](../../x86-model/README.md#building) پر عمل کریں اور [مظاہرہ ایپلیکیشنز](../../x86-model/x86-examples/README.md) دیکھیں۔

## سیکیورٹی امور

[threat model](../../rattle/docs/THREAT_MODEL.md) قابلِ اعتماد بنیاد گنواتا اور معلوم خامیاں درج کرتا ہے۔ [AnTT کا README](../../antt/README.md#trusted-base) پروف چیکر کی قابلِ اعتماد بنیاد بیان کرتا ہے۔

- AnTT اور Rattle دونوں میں معلوم خامیاں ہیں، اور مزید ہو سکتی ہیں۔ براہ کرم دونوں میں سے کسی کو پروڈکشن میں استعمال نہ کریں۔
- Rattle ٹول چین کی bootstrapping AnTT پر منحصر ہے، جو فی الحال غیر تصدیق شدہ ہے، اور وہ Rust ٹول چین استعمال کرتا ہے۔ Rattle کے کمپائلر کے theorems سختی سے `rattle` executable پر لاگو نہیں ہوتے کیونکہ وہ AnTT اور musl کو statically link کرتا ہے۔
- ہمارے ثبوت x86 اور Linux کے ایک ماڈل پر ختم ہوتے ہیں، جس کی اصل سے مطابقت ٹیسٹ شدہ ہے، ثابت شدہ نہیں۔ یہ اپنے ماحول کے بارے میں مفروضے رکھتا ہے، جنہیں رن ٹائم پر کچھ نہیں جانچتا۔ مثلاً یہ فرض کرتا ہے کہ پروسیسر اور کرنل میں بگ نہیں، کوئی debugger منسلک نہیں، اور کوئی (خود پروگرام سمیت) `/proc` کے ذریعے اس کی میموری میں نہیں لکھتا۔ [threat model خلاصہ](../../rattle/docs/THREAT_MODEL.md#the-machine) اور [Linux](../../x86-model/x86-user/docs/CLAIM.md) و [پروسیسر](../../x86-model/x86/docs/CLAIM.md) کے مفروضوں کی مکمل فہرستیں دیکھیں۔
- کوئی جانچ بدنیتی والی بلڈ فائلوں یا جعلی کیش سے دفاع نہیں کرتی۔ AnTT یا Bazel کا کیش ان لوگوں یا jobs سے شیئر نہ کریں جن پر آپ کو بھروسہ نہیں۔
- ثبوتوں کے بغیر بنے پروگرام کے لیے Rattle کوئی ضمانت نہیں دیتا۔
- `tools` اور `tests` فولڈرز کے اسکرپٹس صرف قابلِ اعتماد ان پٹ کے لیے ہیں۔

## کھلے سوالات

- **Effects**: معاہدے بتا سکتے ہیں کہ فنکشن کون سی system calls کرتا ہے اور کیا وہ panic کر سکتا یا ختم ہونے میں ناکام ہو سکتا ہے، مگر ہر بیان کا اپنا طریقہ ہے۔ کیا ہم انہیں سطحی زبان میں effect system سے یکجا کر سکتے ہیں؟
- **معاہدوں کی پڑھنے کی اہلیت**: AnTT سے ناواقف انسانی قارئین کے لیے معاہدے قابلِ فہم کیسے بنائیں؟ اور formal methods اپنانے کے لیے "کامیابی کا گڑھا" کیسے ڈیزائن کریں؟
- **stack اور heap overflows کے ساتھ abort-freedom ثابت کرنا**: Rattle کی semantics stack اور heap overflows کو ماڈل کرتی ہے مگر فی الحال انہیں خارج کرنے کا طریقہ نہیں۔ معاہدوں میں وسائل کی حدود کیسی ہوں اور optimizing backend تک کیسے پہنچیں؟
- **liveness اور constant time ثابت کرنا**: ہم termination ثابت کر سکتے ہیں مگر liveness یا timing اور side channels سے متعلق سیکیورٹی خصوصیات نہیں دکھا سکتے۔
- **FFI ثابت کرنا**: C کی کالز اپنا اعلان کردہ معاہدہ axiom کے طور پر لیتی ہیں، اور کوئی theorem نتیجے کے executable کا احاطہ نہیں کرتا۔ کیا زبانوں کے پار theorems آسانی سے جوڑنے کا کوئی طریقہ ہے؟
- **کرنل ڈیولپمنٹ کے لیے Rattle**: Rattle اعلیٰ یقین دہانی والی کرنل ڈیولپمنٹ کے لیے مثالی ہے مگر اسے freestanding target، ہارڈویئر کا ماڈل، اور calling convention پر نہ چلنے والے assembly stubs چاہئیں۔
- **مزید targets**: لائبریری crates کو کئی آرکیٹیکچرز اور آپریٹنگ سسٹمز پر کیسے ثابت کیا جائے؟ فی الحال ہم صرف glibc کے بغیر x86-64 Linux سپورٹ کرتے ہیں۔
- **تصدیق کو پھیلانا**: Rattle فی الحال ایک userspace Linux process کی تصدیق کرتا ہے۔ یہ بڑے تقسیم شدہ سسٹمز کے theorems تک کیسے پھیلے؟
- **بتدریج اپنانا**: موجودہ Rust crate graph میں، اور JavaScript، JVM اور .NET جیسے دوسرے ایکو سسٹمز سے، Rattle کو بتدریج اپنانا آسان کیسے بنائیں؟
- **ٹول چین اور پیکج مینجمنٹ**: Rattle فی الحال Bazel سے چلنے والا monorepo جیسا ڈھانچا فرض کرتا ہے اور کوئی package registry فراہم نہیں کرتا۔

## اعترافات

Rattle پروگرامنگ زبانوں کی کمیونٹی کے عشروں کے کام پر بنا ہے۔ ہم سب سے زیادہ ان کے مقروض ہیں:

- **Rust**: Rattle کا نحو، ٹائپ سسٹم، MIR اور معیاری لائبریری سب Rust کی پیروی کرتے ہیں، اور ہمارا borrow checker، Polonius کی۔ pinning کا ہمارا ڈیزائن withoutboats کے مضامین، خاص طور پر Pinned Places (withoutboats, 2024)، سے آیا ہے۔
- **RustBelt اور اس کے جانشین**: ہماری پروگرام منطق Iris (Jung et al., JFP 2018)، RustBelt (Jung et al., POPL 2018)، RustBelt Meets Relaxed Memory (Dang et al., POPL 2020)، RustHornBelt (Matsushita et al., PLDI 2022)، RefinedRust (Gäher et al., PLDI 2024) اور اس کے تسلسل (Gäher et al., OOPSLA 2026)، اور Nola (Matsushita et al., PLDI 2025) پر قائم ہے۔
- **Semantics**: MIR کی semantics، MiniRust، Miri (Jung et al., POPL 2026)، Interaction Trees (Xia et al., POPL 2020)، Choice Trees (Chappe et al., POPL 2023) اور VIP (Lepigre et al., POPL 2022) سے ماخوذ ہیں۔
- **Termination اور deadlock freedom**: ہم Deadlock-Free Channels and Locks (Leino et al., ESOP 2010)، Modular Termination Verification (Jacobs et al., ECOOP 2015) اور Ghost Signals (Reinhard et al., CAV 2021) کی پیروی کرتے ہیں۔
- **تصدیق شدہ کمپائلیشن**: ہمارے بیک اینڈ کے ثبوت CompCert (Leroy, CACM 2009) اور Concurrent CompCert (Cuellar et al., Princeton TR 2020) کے مقالوں کے ساتھ Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022) کی پیروی کرتے ہیں۔
- **کمپائلرز اور رن ٹائمز**: ہم generics کا طریقہ Swift سے، کئی optimizations LLVM سے، کمپائلر کا data-oriented ڈیزائن Zig سے، اور allocator کا ڈیزائن Mimalloc (Leijen et al., APLAS 2019) سے لیتے ہیں۔
- **Type theory**: AnTT، higher inductive types (Cavallo et al., POPL 2019) کے ساتھ Cartesian cubical type theory (Angiuli et al., MSCS 2021) نافذ کرتا ہے۔ یہ cooltt، redtt، Agda اور András Kovács کے cctt اور smalltt سے استفادہ کرتا ہے، اور اس کی لائبریریاں Lean اور Mathlib کی پیروی کرتی ہیں۔
- **پروسیسر اور میموری ماڈلنگ**: ہم x86 پروسیسرز کو بیان کرنے والی معیاری non-deterministic operational semantics نافذ کرتے ہیں۔ انسٹرکشن semantics، Intel اور AMD کے مینوئلز کے ساتھ مشاہدہ شدہ تجرباتی ڈیٹا کی synthesis پر مبنی ہیں، جیسے Stratified Synthesis (Heule et al., PLDI 2016)۔ ہم x86-TSO میموری ماڈل (Sewell et al., CACM 2010) نافذ کرتے ہیں۔

مکمل فہرستوں کے لیے [Rattle کا متعلقہ کام](../../rattle/RELATED_WORK.md)، [AnTT کے ماخذ](../../antt/docs/sources.md) اور [notices](../../NOTICE) دیکھیں۔

## شکریہ

Open Rattle کی حمایت کے لیے [GitHub](https://github.com)، [CodeRabbit](https://www.coderabbit.ai) اور [Latchkey](https://latchkey.dev) کا شکریہ۔

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## لائسنس

Copyright 2026 Anthropic PBC

کوڈ [Apache License 2.0](../../LICENSE) کے تحت ہے، سوائے جہاں کسی فولڈر کا `NOTICE` یا لائسنس فائل کچھ اور کہے۔ [`NOTICE`](../../NOTICE) دوسروں کے کام کے notices درج کرتا ہے۔

</div>
