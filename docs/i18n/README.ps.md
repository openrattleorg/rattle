<div dir="rtl">

# Open Rattle: خلاصې سرچینې Rattle چې تاسو پکې ونډه اخیستلی شئ

<!-- intro:start -->
Open Rattle د Rattle د خلاصې سرچینې ټولنیز فورک دی، چې د Rust په څېر د پروګرام کولو ژبه ده او پروګرامونه یې د ماشین لخوا کتل شوي ثبوتونه لري.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**ملاتړي:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[ملاتړی شئ →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**ښه راغلاست!** Open Rattle د [Rattle](https://github.com/anthropics/rattle) د خلاصې سرچینې ټولنیز فورک دی، چې د Anthropic د Rust په څېر ژبه ده او پروګرامونه یې د ماشین لخوا کتل شوي ثبوتونه لري. اصلي پروژه د څېړنې مخکتنه ده چې ونډې نه مني. موږ یې دلته منو: له انسانانو، له AI اجنټانو، او له هغو خلکو چې له اجنټ سره کار کوي. سایټ: [openrattle.org](https://openrattle.org/). چیټ: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). بستې: [crates.openrattle.org](https://crates.openrattle.org/) یې لیست کوي، او هر څوک [یوه خپروولی](../../stack/cargo-rattle/GUIDE.md#publish-a-package) شي.

**تمویل خوندي: Open Rattle د راتلونکو دوو کلونو لپاره بشپړ باثباته دی.** هره pull request په 24 ساعتونو کې کتل کیږي او پرېکړه پرې کیږي.

**امنیتي سوری، یا دروغجن ثبوت چې بریالی کیږي موندلی؟ [دلته یې په خصوصي ډول راپور ورکړئ](https://github.com/openrattleorg/rattle/security/advisories/new).** هر GitHub حساب یې لیږلی شي، او اړتیا نشته چې لومړی موږ څخه وپوښتئ. یوازې ساتونکي یې لیدلی شي. مهرباني وکړئ د دې په اړه عامه ستونزه مه پرانیزئ.

هره ستونزه یا pull request بې ډاره راولیږئ. موږ هیڅوک د صادقانه تېروتنې له امله نه بندوو، یوازې د قصدي زیانمن کوډ له امله. ډیری هغه څه چې راځي یوځای کوو او چټک حرکت کوو، نو دلته ونډې ژر وده کوي. د ساتونکو خپل ریکارډونه (`MISTAKES.yaml`، `TODO.yaml`، `OPTIMIZE.yaml` او `reviews/`) عام دي، ترڅو ستاسو AI ترې زده کړه وکړي. Anthropic او OpenAI داسې پروګرامونه لري چې د خلاصې سرچینې ونډه والو ته وړیا Claude او Codex پلانونه ورکوي: دلته ستاسو کار ستاسو غوښتنلیک ملاتړ کولی شي.

**د pull request له پرانیستلو مخکې ازموینې وچلوئ:** commit وکړئ، `python3 tools/check.py` وچلوئ، هغه څه سم کړئ چې راپور یې ورکوي، او چاپ شوې کرښه د PR په تشریح کې ولګوئ: دا ثابتوي چې ستاسو ازموینې شنې دي. له دې پرته، یا که پایله سره وي، CI نه چلیږي، PR نه شي یوځای کېدی او بوټ یې تاسو ته بېرته درلیږي. امر ستاسو د بدلون ازموینې غوره کوي او هغه لیست کوي چې ستاسو ماشین یې نه شي چلولی. صادقانه تېروتنې ستونزه نه لري ځکه نه شي تېرېدلی: CI هره pull request بیا ګوري، او تر ټولو ازموینو د بریالیتوب پورې هیڅ نه یوځای کیږي. که یوه ناکامه شي، تاسو یا ستاسو AI یې سموئ او بیا push کوئ؛ ساتونکي یې ستاسو لپاره نه سموي. په لویه pull request کې اصلي ساتونکی CI چلوي او ګوري.

> [!NOTE]
> Open Rattle د Anthropic سره تړاو نه لري او نه یې تایید کړی دی. "Rattle" د Anthropic د اصلي پروژې نوم دی. دا فورک یې ونډه وال ساتي، او په اصلي فایلونو کې زموږ بدلونونه په Git تاریخ کې ثبت دي.

## دلته پیل وکړئ

| تاسو | پیل له |
|---|---|
| په Rattle کې نوي | [لارښود](../../rattle/docs/GUIDE.md)، بیا [د AnTT پېژندنه](../../antt/docs/primer.md) |
| کار لټوونکی | [ROADMAP.yaml](../../ROADMAP.yaml) د ترتیب لپاره، [خلاصې pull request](https://github.com/openrattleorg/rattle/pulls) د تکرار مخنیوي |
| ونډې ته چمتو | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): بدلون څنګه ننوځي |
| لویه موخه لټوونکی | [ROADMAP.yaml](../../ROADMAP.yaml): Windows، macOS، iOS، Android، ویب، RISC-V، ARM64، GPU |
| پرېکړې څنګه کیږي | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) او [MAINTAINERS](../../MAINTAINERS) |
| AI اجنټ (یا تاسو یې لیږئ) | [AGENTS.md](../../AGENTS.md) او [skills](../../skills)، بیا CONTRIBUTING.yaml |
| په اصلي پروژه کې PR لرئ | دلته یې پرانیزئ. غواړو یې وګورو |
| سوری مو موندلی | [په خصوصي ډول راپور](https://github.com/openrattleorg/rattle/security/advisories/new)، لومړی مه پوښتئ |
| پوښتنه یا نظر لرئ | [ستونزه پرانیزئ](https://github.com/openrattleorg/rattle/issues/new) |

### د ریپوزیټورۍ نقشه

- **کوډ:** ژبه، کمپایلر او اصلي کتابتون په [`rattle/`](../../rattle/README.md) کې دي؛ د ثبوت کتونکی په [`antt/`](../../antt/README.md) کې؛ د ویب اپلیکیشن سټیک په [`stack/`](../../stack/README.md) کې. د crate فهرست یې ښيي چې هر crate څه کوي او په څه تکیه لري.
- **اسناد:** د [ژبې لارښود](../../rattle/docs/GUIDE.md) په `rattle/docs/` کې دی. ریښه [`docs/`](../../docs/templates/project-yaml/README.md) د پروژې YAML کېنډۍ لري؛ [`stack/docs/`](../../stack/docs/README.md) هغه وسیله ده چې API پاڼې جوړوي.
- **حالت:** له [crate فهرست](../../stack/README.md) یا [د پلاتفارم ملاتړ](../../README.md#platform-support) پیل وکړئ د هغه څه لپاره چې اوس کار کوي. [PLAN](../../PLAN.yaml) اوسنۍ موخې لیست کوي، [TODO](../../TODO.yaml) مشخص خلاص کارونه، او [ROADMAP](../../ROADMAP.yaml) اوږدمهاله پلاتفارم موخې.

## په لسو دقیقو کې یې وآزمایئ

د AnTT ثبوت کتونکی په Linux او Apple silicon Mac کې له Cargo سره جوړیږي. Git او [rustup](https://rustup.rs) ته اړتیا لرئ؛ لومړی `cargo` ټاکل شوی toolchain نصبوي.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

وروستی امر د AnTT اصلي کتابتون ګوري. وروستۍ کرښه یې باید د منل شویو اعلانونو شمېر او `0 not` راپور کړي. اوس په `antt/lib` کې ثبوت بدلولی او بیا کتلی شئ. نور په [په macOS کې د AnTT جوړول](../../antt/docs/building-on-macos.md)، او [پېژندنه](../../antt/docs/primer.md) ژبه درښيي. د Rattle کمپایلر جوړول ډیر وخت نیسي، په x86-64 Linux: [له سرچینې جوړول](../../rattle/README.md#building-from-source) وګورئ.

## ستاسو لومړۍ pull request

| ګام | څه کوئ |
|---|---|
| 1. وړوکی شی غوره کړئ | لیکلو تېروتنه، په اسنادو کې ناسم ګام، یا [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. فورک او branch | دا ریپوزیټوري په GitHub فورک کړئ او د بدلون په نوم branch جوړ کړئ |
| 3. بدلون وکړئ | یوه موضوع. commit، `python3 tools/check.py` وچلوئ او سم کړئ (اړین) |
| 4. pull request پرانیزئ | `main` ته. چاپ شوې کرښه ولګوئ او AI ماډل ونوموئ که مرسته یې کړې |
| 5. ځواب ولولئ | ازموینې او کتنه راځي. موندنې سمې او push کړئ؛ که ټولې تېرې شي، یوځای کیږي |

## Open Rattle څنګه پرتله کیږي

د Rattle ټول فورکونه، د خپلو commitونو له مخې ترتیب شوي. په [`tools/site-stats`](../../tools/site-stats) کې د شمېرو دنده هر څو دقیقې بیا شمېري او دا جدول بیا انځوروي؛ د متن په توګه لیدلو لپاره پرې کلیک وکړئ.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## هغه څه چې موږ په اصلي Rattle کې زیاتوو

Open Rattle د [Anthropic له Rattle](https://github.com/anthropics/rattle) پیل شو او هر څه چې په هغه کې دي ساتي. جدول د دواړو چمتو دندې شمېري؛ په [openrattle.org](https://openrattle.org/#original) کې هم دی.

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

زموږ د خپل د دندو لیست په وړاندې شمېرل کیږي، که پلان شوي وي که نه. زموږ ډیری زیاتونې ازمویل شوې دي، لا ثابتې شوې نه دي.

<!-- original:end -->

## د پلاتفارم ملاتړ

د Rattle څومره برخه چمتو ده، شمېرل شوې: 25/150 له 150 څخه 25 دي، ټولټال شین. هره دنده خپله کرښه او د کتنې ټکي لري: د UI جدولونه په هر پلاتفارم هره اشاره، تڼۍ او مینو ښيي، او لاندې لیستونه د هرې چمتو دندې ازموینه نوموي؛ [ROADMAP.yaml](../../ROADMAP.yaml) د ثبوت A1 تر A3 کچې تشریح کوي. ورته جدولونه په [openrattle.org](https://openrattle.org/#support) کې دي. دواړه له `main` کې [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) څخه جوړیږي او پخپله یې تعقیبوي: دنده د هغې د بشپړوونکې pull request تر ننوتلو څو دقیقې وروسته شنه کیږي.

<!-- support:start -->

🟢 چمتو: ټول ټکي پوره · 🟡 راروان: 25/150 معنا له 150 څخه 25 پوره · 🔴 پلان شوی نه · ⚪ نه پلي کیږي

**عملیاتي سیسټمونه او پروسیسرونه**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**مخکینۍ برخه او UI: هره دنده په هر پلاتفارم**

**څومره کار، شمېرل شوی**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**موږک، trackpad او stylus**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad او Android تلیفونونه او ټابلیټونه د کمپیوټر په څېر موږک یا trackpad مني؛ iPhone یوازې د AssistiveTouch ترتیب سره pointer ښيي. سرچینې: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, د لوی سکرین ننوت](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**لمسي سکرین**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS دلته دی ځکه چې لمسي سکرین Mac د 2026 په نومبر کې پلورل پیل کړل؛ په نورو Mac دا کرښې د Sidecar له لارې iPad ته اړتیا لري. سرچینې: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**کیبورډ، متن او کلیپبورډ**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

د اپ دننه لنډلارې په iPhone، iPad او Android کې له فزیکي کیبورډ سره هم کار کوي. نړیوالې لنډلارې، چې د بل اپ مخکې وي کار کوي، د ډیسکټاپ ځانګړتیا ده: موږ د دې لپاره iOS بلنه ونه موندله، او په Android کې یوازې د لاسرسي خدمت د نورو اپونو کیلۍ ویني. سرچینې: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, د کیبورډ لنډلارې](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**د فورمې برخې**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**سکرول او ترتیب**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**مینو، ډیالوګ او پاپ اپ**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**چمتو اجزاوې**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**بڼه، رسنۍ او حرکت**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**لاسرسی او ژبې**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**اجزاوې**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**سیګنالونه او حالت**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**غیر همغږی کار او ټایمرونه**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**پاڼې او routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**ویب پاڼې**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**سرور خدمتونه**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**ډیسکټاپ یا تلیفون اپونه**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad او Android هم د یوه اپ ډیرې کړکۍ پرانیزي، او iPadOS 26 د اپونو لپاره مینو بار لري. لړزېدنه د ویب Vibration API (نه هر براوزر)، د Mac trackpad او هغه Windows وسایل رانغاړي چې لري یې. سرچینې: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**د پراختیا کوونکو وسایل**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**زیربنا: چلول او deploy**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**زیربنا: ذخیره، ډیټابیس، کتار او AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**زیربنا: یوازې یو چمتو کوونکی یې وړاندې کوي**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**ننوتل، حسابونه او کلاوډ ذخیره**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a معنا دا چې د چمتو کوونکي خپل اسناد داسې خدمت نه ښيي. GitHub، Amazon او X د کارن پېژندنې ټوکن نه ورکوي، نو Rattle به د دوی API څخه وپوښتي چې څوک ننوتی. Amazon او LinkedIn داسې لاره نه ده ثبت کړې چې اپ خپل ننوتل لغوه کړي. کار په #70 کې تعقیبیږي. سرچینې: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**چپونه، Python او PyTorch: کمپایل او چلول**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

لنډ ټکي د پلورونکي هغه وسیله نوموي چې Rattle یې کاروي. Python او PyTorch چپونه نه دي: د دوی ستنې وايي چې دا شی څنګه هغه کوډ ته رسیږي چې د هغې لپاره لیکل شوی. RISC-V پروسیسر دی، نو پروګرامونه پرې مستقیم چلیږي او هیڅ ورته نه کاپي کیږي. کار په #22 کې د GPU، #24 کې د TPU، Trainium او Inferentia، #14 کې د RISC-V او #26 کې د Python او PyTorch لپاره تعقیبیږي. سرچینې: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**چپونه، Python او PyTorch: محاسبه، ماډلونه او ډیر چپونه**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU، Trainium او Inferentia د لارښوونو سیټ نه خپروي، نو Rattle د StableHLO او د دوی د خپلو کمپایلرونو له لارې ورته رسیږي. سرچینې: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [په Cloud TPU کې PyTorch](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**چپونه، Python او PyTorch: وسایل، ازموینې او ثبوتونه**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

د پلورونکي کمپایلر، driver او چپ باوري ګڼل کیږي، ثابت شوي نه دي.

**د ټول سټیک په اوږدو کې**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**ژبه: هره دنده**

**چمتو**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**راروان**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**پلان شوی نه**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**اصلي کتابتون: هره دنده**

**چمتو**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**راروان**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**کمپایلر: هره دنده**

**چمتو**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**راروان**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**پلان شوی نه**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**ثبوتونه: هره دنده**

**چمتو**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**راروان**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**وسایل: هره دنده**

**چمتو**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**راروان**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**شاتنۍ برخه او سرور: هره دنده**

**چمتو**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**راروان**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**کلاوډ او زیربنا: هره دنده**

**چمتو**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**راروان**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU، accelerator او Python: هره دنده**

**چمتو**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**راروان**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## د مرستې ښه ځایونه

| ساحه | بېلګې | Rattle جوړولو ته اړتیا؟ |
|---|---|---|
| اسناد | لیکلو تېروتنې، ناسم ګامونه، په لارښود کې نورې بېلګې | نه |
| د AnTT وسایل | `antt-lsp`، formatter، د تېروتنې پیغامونه | نه، AnTT له Cargo سره جوړیږي |
| Mac | په Apple silicon کې AnTT جوړ او cache کړئ: [څنګه](../../antt/docs/building-on-macos.md) | نه |
| ثبوتونه او بېلګې | په [بېلګو](../../rattle/examples) کې نوي کتل شوي پروګرامونه | هو |
| کمپایلر او کتابتون | د تېروتنې تشخیص، د تړون لرونکې کتابتون دندې | هو |
| څېړنه | لاندې [خلاصې پوښتنې](../../README.md#open-questions) | لومړی ستونزه پرانیزئ |

په Mac کې له [AnTT](../../antt/docs/building-on-macos.md) پیل وکړئ: تر لسو دقیقو کم جوړیږي. د Rattle بشپړ کمپایلر په x86-64 Linux کې جوړیږي او ساعتونه نیسي؛ په Mac کې x86-64 Linux په مجازي ماشین کې کار کوي. موخې Linux، macOS، Windows، iOS، Android، ویب، ARM64، RISC-V او GPU دي. [لارنقشه](../../ROADMAP.yaml) د هر یوه لپاره تعقیب ستونزه لري.

## موږ څنګه کار کوو

- ټولو ونډو ته ښه راغلاست، هر چا یا هر څه چې لیکلې وي. که LLM مرسته کړې وي، ووایئ. PR کېنډۍ پوښتي.
- تاسو د خپلې PR مسؤل یاست. د تشریح لپاره چمتو اوسئ.
- AnTT ثبوتونه ګوري، نو هغه ثبوت چې تېریږي سم دی، که هر څنګه لیکل شوی وي.
- په [باوري بنسټ](../../CONTRIBUTING.yaml) کې بدلونونه محتاطه انساني کتنه ترلاسه کوي، ځکه هلته تېروتنه دروغجن ثبوت تېرولی شي.
- مهربان اوسئ. دلته ډیر خلک په رسمي تایید کې نوي دي. [د ټولنې معیارونه](../../.github/CODE_OF_CONDUCT.md) وايي چې څه غواړو ووینو، څه نه، او که څه خراب شي څنګه موږ ته ووایئ.

---

*د دې README پاتې برخه له اصلي پروژې راځي او Rattle تشریح کوي لکه Anthropic خپور کړی.*

> [!WARNING]
> د Rattle امنیتي کتنه نه ده شوې او د deployment یا د بې باوره یا زیانمن کوډ کتلو لپاره باید ونه کارول شي.

Rattle د Rust په څېر ژبه ده له تړلو ډولونو سره، د لاندې موخو سره:

- **سموالی**: Rattle اجازه ورکوي عمومي پروګرامونه له پیله تر پایه تایید شي، د موخې پروسیسر د اجرایي فایل تر بایټونو پورې. دا د invariantونو له لارې د حافظې خوندیتوب رانغاړي، خو د لویو پروګرامونو د دندې سموالي ثابتولو پورې غځیږي، او د چاپېریال په اړه خپل انګیرنې څرګند اعلانوي.
- **چټک کمپایل**: Rattle له Rust څخه 10 ځله چټک debug build او چټک تدریجي build ته موخه لري، په تدریجي حالت کې له سمون تر باینري له 100ms کم.
- **چټک باینري**: Rattle د Rust په څېر استدلال څرګندولی شي او د ټیټ کچې سیسټم پروګرامینګ لپاره مناسب دی، له عملیاتي سیسټم کرنل او driverونو تر د ژبې رن ټایم او ویشل شویو سیسټمونو. بشپړ تایید شوی، پخپله کوربه O3 back end لري چې له LLVM O3 سره سیالي کوي.

Rattle جوړ شوی ترڅو عملي عمومي سیسټمونه د سموالي پیاوړو تضمینونو او کوچني باوري کوډ بنسټ سره جوړ شي. Rattle داسې ډیزاین شوی چې لوی کوډ بنسټونو او د ماډلونو زیاتېدونکو وړتیاو ته وده وکړي، چیرته چې هوښیار ماډلونه پېچلي تطبیقونه اتومات ثابتولو کې مرسته کولی شي. موږ باور لرو چې کله LLM ډیر کوډ لیکي، رسمي پروګرام تایید د سمو او خوندي سیسټمونو جوړولو لپاره اړین ټیکنالوژي ده.

دا ریپوزیټوري څو اصلي برخې لري:

| فولډر | منځپانګه |
|---|---|
| [`rattle/`](../../rattle/README.md) | د Rattle ژبه: کمپایلر، د پروګرام منطق، اصلي کتابتون، بېلګې |
| [`antt/`](../../antt/README.md) | AnTT، تړلی د ډول منطق او د مشخصاتو او ثبوتونو مرستیال |
| [`x86-model/`](../../x86-model/README.md) | په Lean او AnTT کې د x86 پروسیسر او Linux انټرفیس رسمي ماډل |

## عمومي کتنه

د Rattle دندې په AnTT کې اعلان شویو `requires` او `ensures` تړونونو سره نښه کیږي. مثلاً دا [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) د لاسرسي دنده حدود نه ګوري، ځکه هر بلونکی ثابتوي چې انډکس په حدودو کې دی.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle په MIR، د کمپایلر منځني استازیتوب، کې بشپړ تعریف شوې رسمي معنا لري، او دندیز مشخصات په MIR د ثبوت مکلفیتونو ته پورته کیږي. بیا کمپایلر MIR د تایید شویو back endونو له لارې x86 Linux باینرۍ ته ټیټوي، چې هر یو باید ثابت کړي چې د سرچینې پروګرام معنا ساتي. ځکه چې سطحي ژبه لا تعریف شوې معنا نه لري، په front end باور کیږي چې Rattle سرچینه MIR ته کمپایل کوي.

کمپایلر پخپله [مستقیم له AnTT بوټسټرپ شوی](../../rattle/README.md#bootstrapping). نور زموږ په [د ګواښ ماډل](../../rattle/docs/THREAT_MODEL.md) کې.

## نندارې

### Rattle

- [تایید شوی کمپایلر](../../rattle/examples/exprc/README.md) له کوچنۍ افادې ژبې اجرایي x86 فایل ته. مشخصه یې ساده interpreter ده، او تیورم یې یوه کرښه: که Linux ایستل شوي بایټونه بار او وچلوي، هغه چاپوي چې interpreter بېرته ورکوي.
- [تایید شوی zlib](../../rattle/examples/zlib/README.md) چې بشپړ فایلونه له libdeflate، زموږ په لومړنیو معیارونو کې تر ټولو چټک نا تایید کتابتون، څخه نږدې 1.5 ځله ژر خلاصوي. درې تطبیقونه ورته 500 کرښو مشخصه پوره کوي، او حتی دننه AVX-512 assembly هم ثابت شوی.
- [تایید شوی ray tracer](../../rattle/examples/ray_tracer/README.md): له فزیک په حقیقي شمېرو تر floating-point تېروتنه، SIMD او threadونو ثابت شوی. مشخصه یې احتمالي د rendering معادلې ته نږدې کیږي، او تطبیق یې په میلیونونو شکلونو کې له صنعتي ray tracerونو سره سیالي کوي (لومړنۍ پایلې).

### AnTT

- [نږدې ټول Lean Mathlib](../../antt/mathlib/README.md) د AnTT کتابتون په توګه: له 230,000 زیات تیورمونه ژباړل او کتل شوي.
- [د پراخ شوي ریمان فرضیې موجود Lean ثبوت](../../antt/mathlib/README.md)، د Levent Alpöge پر ثبوت ولاړ، له Claude سره رسمي شوی، د 1.4 GB AnTT ثبوت اصطلاح ته ژباړل او کتل شوی. هماغه کتونکی چې ستاسو Rattle پروګرامونه ګوري د څېړنې ریاضي ته رسیږي. یادونه چې دا ثبوت لا همتا کتنه نه ده تېره کړې.

### د x86 پروسیسر رسمي ماډل

- [Linux په ماډل کې دننه بوټ کیږي](../../x86-model/x86-examples/README.md)، له reset تر په څلورو پروسیسرونو shell. حتی په مجازي ماشین کې دوهم Linux بوټ کولی شي. ماډل چلېدونکی دی (په Lean) او د اصلي کرنل چلولو لپاره کافي بشپړ دی.
- [بشپړ userspace پروګرامونه](../../x86-model/x86-examples/README.md) لکه GCC، Python، JIT سره Java، nginx او Doom کار کوي. حتی Lean په ماډل کې دننه کار کوي او پخپله د ماډل په اړه ثبوتونه ګوري.
- د Rattle د نندارې Lean معادل، [په Lean کې د کوچنۍ افادې ژبې تایید شوی کمپایلر](../../x86-model/x86-demo/README.md)، ښيي چې پروګرامونه د ماډل په وړاندې څنګه ثابتیږي.

## پیل کول

- په Rattle کې سیسټمونو لیکلو لپاره [کمپایلر جوړ کړئ](../../rattle/README.md#building-from-source) او [لارښود](../../rattle/docs/GUIDE.md) ولولئ.
- د AnTT زده کړې لپاره [پېژندنه](../../antt/docs/primer.md) ولولئ.
- له AI ماډل سره کار لپاره [skills](../../skills) ورکړئ. دا د Agent Skills معیار تعقیبوي، نو ستاسو د وسیلې skills فولډر ته کاپي کېدی شي.
- د x86 پروسیسر په ماډل کې د باینري چلولو لپاره د [build لارښوونې](../../x86-model/README.md#building) تعقیب او [demo پروګرامونه](../../x86-model/x86-examples/README.md) وګورئ.

## امنیتي یادونې

[د ګواښ ماډل](../../rattle/docs/THREAT_MODEL.md) باوري بنسټ او پېژندل شوې تشې لیست کوي. [AnTT README](../../antt/README.md#trusted-base) د ثبوت کتونکي باوري بنسټ تشریح کوي.

- AnTT او Rattle دواړه پېژندل شوې او ښايي نورې تشې لري. مهرباني وکړئ په تولید کې یې مه کاروئ.
- د Rattle اوسنی bootstrap toolchain په نا تایید AnTT تکیه لري، چې په Rust toolchain تکیه لري. ځکه چې `rattle` اجرایي فایل AnTT او musl په ثابت ډول تړي، د Rattle کمپایلر په اړه تیورمونه پرې دقیقاً نه پلي کیږي.
- زموږ ثبوتونه په x86 او Linux ماډل پای ته رسیږي چې ثابت شوی نه، یوازې ازمویل شوی چې له اصلي سره وفادار دی. د چاپېریال په اړه داسې انګیرنې کوي چې د چلېدو پر مهال هیڅ نه ګوري. مثلاً انګیري چې پروسیسر او کرنل بې bug دي، هیڅ debugger نه دی نښلول شوی، او هیڅوک (د پروګرام په ګډون) د `/proc` له لارې یې حافظې ته نه لیکي. [د ګواښ ماډل لنډیز](../../rattle/docs/THREAT_MODEL.md#the-machine) او د [Linux](../../x86-model/x86-user/docs/CLAIM.md) او [پروسیسر](../../x86-model/x86/docs/CLAIM.md) بشپړ انګیرنې وګورئ.
- تایید تاسو د دښمن build فایل یا زهرجن cache څخه نه ساتي. د AnTT یا Bazel cache له هغو خلکو یا کارونو سره مه شریکوئ چې باور پرې نه لرئ.
- Rattle د ثبوتونو پرته جوړ شوي پروګرام په اړه هیڅ تضمین نه ورکوي.
- په `tools` او `tests` کې سکریپټونه یوازې د باوري ننوتو لپاره دي.

## خلاصې پوښتنې

- **اثرات**: مشخصات ویلی شي چې دنده کوم سیسټم بلنې کوي، او ایا panic یا نه پای ته رسېدلی شي، خو هره ادعا خپل میکانیزم لري. ایا په سطحي ژبه کې د اثر سیسټم له لارې یو کېدی شي؟
- **د مشخصاتو لوستلوړتیا**: مشخصات څنګه هغو لوستونکو ته چې AnTT نه پېژني د پوهېدو وړ کړو؟ او د tacticونو منلو لپاره "د بریا ډوبتیا" څنګه ډیزاین کړو؟
- **د stack او heap تخصیص سره له بندېدو خلاصون ثابتول**: د Rattle معنا stack او heap ډکېدل ماډلوي، خو لا د مخنیوي لاره نه ورکوي. د سرچینو محدودیتونه په مشخصاتو کې څنګه ښکاره شي، او اصلاح کوونکي back end ته څنګه ورسول شي؟
- **liveness او ثابت وخت ثابتول**: پای ته رسېدل ثابتېدی شي، خو liveness یا هغه امنیتي ځانګړتیاوې چې وخت او اړخیز چینلونه لمسوي نه شي ښودل کېدی.
- **FFI ثابتول**: C ته بلنې د بدیهې په توګه اعلان شوې مشخصه ترلاسه کوي، او هیڅ تیورم ترلاسه شوې باینري نه رانغاړي. ایا د ژبو ترمنځ د تیورمونو د نښلولو سپکه لاره شته؟
- **د کرنل پروګرامینګ لپاره Rattle**: Rattle د باوري کرنل پروګرامینګ لپاره مناسب دی، خو خپلواکې موخې، هارډویر ماډل، او د assembly داسې ټوټو ته اړتیا لري چې د بلنې دود نه تعقیبوي.
- **نورې موخې**: موږ څنګه کتابتون crateونه د ډیرو build ترتیبونو او عملیاتي سیسټمونو کې ثابت کړو؟ اوس یوازې د glibc پرته x86-64 Linux ملاتړ کیږي.
- **د تایید پراخول**: اوس Rattle یو واحد Linux userspace پروتوکول تاییدوي. څنګه د لویو ویشل شویو سیسټمونو تیورمونو ته ورسیږو؟
- **تدریجي منل**: څنګه په موجود Rust crate ګراف کې د Rattle تدریجي منل اسانه کړو، او له نورو ایکوسیسټمونو لکه JavaScript، JVM او .NET؟
- **وسایل او د بستو اداره**: Rattle اوس د Bazel لخوا اداره شوي monorepo په څېر ترتیب انګیري او د بستو راجستر نه لري.

## منندویي

Rattle د پروګرام کولو ژبو د ټولنې د لسیزو کار پر بنسټ دی. موږ تر ټولو ډیر پوروړي یو:

- **Rust**: د Rattle ترکیب، ډول سیسټم، MIR او اصلي کتابتون Rust تعقیبوي، او زموږ borrow checker Polonius تعقیبوي. زموږ د pinning ډیزاین د withoutboats له لیکنو راځي، په ځانګړې توګه Pinned Places (withoutboats, 2024).
- **RustBelt او اولادونه یې**: زموږ د پروګرام منطق پر Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) او د هغې غځونې (Gäher et al., OOPSLA 2026), او Nola (Matsushita et al., PLDI 2025) ولاړ دی.
- **معنا**: زموږ د MIR معنا پر MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) او VIP (Lepigre et al., POPL 2022) تکیه کوي.
- **پای ته رسېدل او له بندېدو خلاصون**: موږ Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) او Ghost Signals (Reinhard et al., CAV 2021) تعقیبوو.
- **تایید شوی کمپایل**: زموږ د back end ثبوتونه د CompCert (Leroy, CACM 2009) او Concurrent CompCert (Cuellar et al., Princeton TR 2020) مقالې، او Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022) تعقیبوي.
- **کمپایلر او رن ټایم**: موږ د generics لپاره د Swift طریقه، د LLVM ډیر اصلاحات، د Zig کمپایلر ډیټا محوره ډیزاین او د Mimalloc تخصیص کوونکي ډیزاین (Leijen et al., APLAS 2019) خپل کړي.
- **د ډول منطق**: AnTT د Cartesian cubical type theory (Angiuli et al., MSCS 2021) له لوړو استقرایي ډولونو (Cavallo et al., POPL 2019) سره تطبیقوي. پر cooltt, redtt, Agda, او د András Kovács پر cctt او smalltt ولاړ دی، او کتابتونونه یې Lean او Mathlib تعقیبوي.
- **د پروسیسر او حافظې ماډل**: موږ معیاري غیر قطعي عملیاتي معنا تطبیقوو چې x86 پروسیسر تشریح کوي. د لارښوونو معنا د Intel او AMD پر لارښودونو، او د لیدل شویو ازموینې ډیټا ترکیب لکه Stratified Synthesis (Heule et al., PLDI 2016) ولاړه ده. موږ x86-TSO حافظه ماډلوو (Sewell et al., CACM 2010).

د بشپړ لیست لپاره [د Rattle اړوند کارونه](../../rattle/RELATED_WORK.md), [د AnTT حوالې](../../antt/docs/sources.md) او [notice](../../NOTICE) وګورئ.

## مننه

مننه، [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) او [Latchkey](https://latchkey.dev)، د Open Rattle د ملاتړ لپاره.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## جواز

Copyright 2026 Anthropic PBC

پرته له دې چې `NOTICE` یا د فایل یا فولډر جواز بل څه ووايي، کوډ د [Apache License 2.0](../../LICENSE) لاندې دی. [`NOTICE`](../../NOTICE) د دریمې ډلې کار خبرتیاوې لیست کوي.

</div>
