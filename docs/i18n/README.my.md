# Open Rattle - သင် ပါဝင်ကူညီနိုင်သော open source Rattle

<!-- intro:start -->
Open Rattle သည် Rattle ၏ open source community fork ဖြစ်သည်။ Rattle မှာ ပရိုဂရမ်များတွင် စက်စစ်ဆေးပြီး သက်သေပါသော Rust ဆန်သည့် programming language ဖြစ်သည်။
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**ပံ့ပိုးသူများ:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[ပံ့ပိုးသူ ဖြစ်ပါ →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**ကြိုဆိုပါသည်!** Open Rattle သည် Anthropic ၏ Rust ဆန်သော ဘာသာစကား [Rattle](https://github.com/anthropics/rattle) ၏ open source community fork ဖြစ်ပြီး ၎င်း၏ ပရိုဂရမ်များ စက်စစ်ဆေးပြီး သက်သေနှင့်အတူ လာသည်။ Upstream သည် ပါဝင်မှုမလက်ခံသော သုတေသန preview ဖြစ်သည်။ ဤနေရာတွင် လူများ၊ AI agent များနှင့် agent များနှင့် တွဲလုပ်သူများထံမှ လက်ခံသည်။ Website - [openrattle.org](https://openrattle.org/)။ Chat - [Discord](https://discord.gg/gbQxNXMdR2)။ Reddit - [r/openrattle](https://www.reddit.com/r/openrattle/)။ Package - [crates.openrattle.org](https://crates.openrattle.org/) တွင် စာရင်းရှိပြီး မည်သူမဆို [တစ်ခု ထုတ်ဝေနိုင်သည်](../../stack/cargo-rattle/GUIDE.md#publish-a-package)။

**ရန်ပုံငွေ ရရှိပြီး - Open Rattle သည် လာမည့် နှစ်နှစ်အတွက် အပြည့်အဝ ရေရှည်တည်တံ့သည်။** pull request တိုင်းကို စစ်ဆေးပြီး ၂၄ နာရီအတွင်း ဆုံးဖြတ်ချက် ရသည်။

**လုံခြုံရေး အပေါက်၊ သို့မဟုတ် အောင်သွားသော မှားယွင်းသည့် သက်သေ တွေ့ပါသလား? [ဤနေရာတွင် သီးသန့် တိုင်ကြားပါ](https://github.com/openrattleorg/rattle/security/advisories/new)။** မည်သည့် GitHub account မဆို ပို့နိုင်ပြီး ကျွန်ုပ်တို့ကို အရင်မေးရန် မလိုပါ။ Maintainer များသာ မြင်ရသည်။ ၎င်းအတွက် public issue မဖွင့်ပါနှင့်။

မည်သည့် issue သို့မဟုတ် pull request ကိုမဆို လွတ်လပ်စွာ ပို့ပါ။ ရိုးသားသော အမှားအတွက် မည်သူ့ကိုမျှ မပိတ်ပါ၊ တမင် အန္တရာယ်ပြုသော ကုဒ်အတွက်သာ။ ဝင်လာသည် အများစုကို merge လုပ်ပြီး မြန်မြန်လှုပ်ရှားသဖြင့် ဤနေရာတွင် ပါဝင်မှုများ မြန်မြန် စုဆောင်းလာသည်။ Maintainer များ၏ ကိုယ်ပိုင်မှတ်စုများ (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` နှင့် `reviews/`) ကို အများပြည်သူ ကြည့်နိုင်သဖြင့် သင့် AI က လေ့လာနိုင်သည်။ Anthropic နှင့် OpenAI က open source ပါဝင်သူများအား Claude နှင့် Codex plan အခမဲ့ ပေးသော အစီအစဉ်များ ရှိသည် - ဤနေရာရှိ သင့်အလုပ်က သင့်လျှောက်လွှာကို အထောက်အကူ ဖြစ်စေနိုင်သည်။

**pull request မဖွင့်မီ စစ်ဆေးမှု လည်ပတ်ပါ -** commit လုပ်ပြီး `python3 tools/check.py` ကို လည်ပတ်ပါ၊ တင်ပြသည်များကို ပြင်ပြီး ထွက်လာသော စာကြောင်းကို PR ဖော်ပြချက်တွင် ထည့်ပါ - ၎င်းက သင့်စစ်ဆေးမှုများ အစိမ်းဖြစ်ကြောင်း ကြေညာသည်။ မပါလျှင် သို့မဟုတ် အနီဖြစ်လျှင် CI မစတင်၊ PR merge မရဘဲ bot က သင့်ထံ ပြန်ပို့မည်။ Command က သင်ပြောင်းသည်များအတွက် စစ်ဆေးမှုကို ရွေးပြီး သင့်စက် မလည်ပတ်နိုင်သည်များကို စာရင်းပြသည်။ ရိုးသားသော အမှားက ဝင်၍မရသဖြင့် ရပါသည် - CI က pull request တိုင်းကို ထပ်စစ်ပြီး စစ်ဆေးမှုအားလုံး မအောင်မချင်း ဘာမျှ merge မလုပ်ပါ။ တစ်ခု မအောင်ပါက သင် သို့မဟုတ် သင့် AI က ပြင်ပြီး ထပ်မံ push လုပ်ပါ၊ maintainer များက သင့်အတွက် မပြင်ပေးပါ။ core ကို ထိသော pull request တွင် core maintainer က CI စတင်ပြီး ပြန်လည်သုံးသပ်သည်။

> [!NOTE]
> Open Rattle သည် Anthropic နှင့် ဆက်စပ်ခြင်း သို့မဟုတ် ထောက်ခံခြင်း မရှိပါ။ "Rattle" သည် Anthropic ၏ upstream project အမည်ဖြစ်သည်။ ဤ fork ကို contributor များက လည်ပတ်ပြီး upstream ဖိုင်များတွင် ကျွန်ုပ်တို့ ပြောင်းလဲမှုများသည် Git history တွင် ရှိသည်။

## ဤနေရာမှ စတင်ပါ

| သင်က | စတင်ရန် |
|---|---|
| Rattle အသစ် | [လမ်းညွှန်](../../rattle/docs/GUIDE.md)၊ ထို့နောက် [AnTT primer](../../antt/docs/primer.md) |
| လုပ်စရာ ရှာနေသူ | အစီအစဉ်အတွက် [ROADMAP.yaml](../../ROADMAP.yaml) နှင့် အလုပ်ထပ်မှု ရှောင်ရန် [ဖွင့်ထားသော pull request](https://github.com/openrattleorg/rattle/pulls) ကို ကြည့်ပါ |
| ပါဝင်ရန် အဆင်သင့် | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml) - ပြောင်းလဲမှု ဝင်ပုံ |
| ရည်မှန်းချက်ကြီး ရှာသူ | [ROADMAP.yaml](../../ROADMAP.yaml) - Windows, macOS, iOS, Android, ဝဘ်, RISC-V, ARM64, GPU |
| ဆုံးဖြတ်ချက်ချပုံ | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) နှင့် [MAINTAINERS](../../MAINTAINERS) |
| AI agent (သို့မဟုတ် မောင်းနှင်သူ) | [AGENTS.md](../../AGENTS.md) နှင့် [skills](../../skills)၊ ထို့နောက် CONTRIBUTING.yaml |
| upstream တွင် PR ရှိသူ | ဤနေရာတွင် ဖွင့်ပါ။ ပြန်သုံးသပ်ရန် ဝမ်းသာပါမည် |
| လုံခြုံရေး အပေါက် တွေ့သူ | [သီးသန့် တိုင်ကြားပါ](https://github.com/openrattleorg/rattle/security/advisories/new)၊ အရင်မေးရန် မလို |
| မေးခွန်း သို့မဟုတ် အကြံ ရှိသူ | [issue ဖွင့်ပါ](https://github.com/openrattleorg/rattle/issues/new) |

### Repository မြေပုံ

- **ကုဒ် -** [`rattle/`](../../rattle/README.md) တွင် ဘာသာစကား၊ compiler နှင့် standard library ရှိသည်၊ [`antt/`](../../antt/README.md) သည် proof checker၊ [`stack/`](../../stack/README.md) သည် web application stack ဖြစ်သည်။ ၎င်း၏ crate index က crate တစ်ခုစီ ဘာလုပ်ပြီး ဘာပေါ်မူတည်သည်ကို ပြသည်။
- **စာရွက်စာတမ်း -** [ဘာသာစကား လမ်းညွှန်](../../rattle/docs/GUIDE.md) သည် `rattle/docs/` အောက်တွင် ရှိသည်။ root [`docs/`](../../docs/templates/project-yaml/README.md) တွင် project YAML template များ ရှိပြီး [`stack/docs/`](../../stack/docs/README.md) သည် API စာမျက်နှာ ထုတ်သော tool ဖြစ်သည်။
- **အခြေအနေ -** ယခု ဘာအလုပ်လုပ်သည်ကို သိရန် [crate index](../../stack/README.md) သို့မဟုတ် [platform ပံ့ပိုးမှု](../../README.md#platform-support) မှ စပါ။ [PLAN](../../PLAN.yaml) တွင် လက်ရှိ ရည်မှန်းချက်၊ [TODO](../../TODO.yaml) တွင် တိကျသော လုပ်ငန်း၊ [ROADMAP](../../ROADMAP.yaml) တွင် ရေရှည် platform ပစ်မှတ်များ ရှိသည်။

## ဆယ်မိနစ်အတွင်း စမ်းပါ

Proof checker AnTT ကို Linux နှင့် Apple silicon Mac တွင် Cargo ဖြင့် တည်ဆောက်သည်။ Git နှင့် [rustup](https://rustup.rs) လိုအပ်သည်၊ ပထမဆုံး `cargo` run က သတ်မှတ်ထားသော toolchain ကို ထည့်သွင်းသည်။

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

နောက်ဆုံး command က AnTT ၏ standard library ကို စစ်ဆေးသည်။ နောက်ဆုံးစာကြောင်းတွင် declaration မည်မျှ လက်ခံသည်နှင့် `0 not` ဟု ပြရမည်။ ယခု `antt/lib` အောက်ရှိ သက်သေကို ပြင်ပြီး ထပ်စစ်နိုင်သည်။ အသေးစိတ်ကို [macOS တွင် AnTT တည်ဆောက်ခြင်း](../../antt/docs/building-on-macos.md) တွင် ကြည့်ပါ၊ [primer](../../antt/docs/primer.md) က ဘာသာစကားကို သင်ပေးသည်။ Rattle compiler သည် x86-64 Linux တွင် ပိုကြာသော build ဖြစ်သည် - [source မှ တည်ဆောက်ခြင်း](../../rattle/README.md#building-from-source) ကို ကြည့်ပါ။

## သင့် ပထမဆုံး pull request

| အဆင့် | လုပ်ရန် |
|---|---|
| 1. သေးငယ်သော အရာတစ်ခု ရွေးပါ | စာလုံးပေါင်းအမှား၊ မရှင်းသော အဆင့်၊ သို့မဟုတ် [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork နှင့် branch | GitHub တွင် repository ကို fork လုပ်ပြီး ပြောင်းလဲမှုအမည်ဖြင့် branch ဖန်တီးပါ |
| 3. ပြောင်းလဲပါ | ခေါင်းစဉ်တစ်ခု။ commit လုပ်၊ `python3 tools/check.py` လည်ပတ်ပြီး ပြင်ပါ (မဖြစ်မနေ) |
| 4. pull request ဖွင့်ပါ | `main` သို့။ ထွက်လာသော စာကြောင်းကို template တွင် ထည့်ပြီး AI model ကူညီပါက ပြောပါ |
| 5. အဖြေကို ဖတ်ပါ | စစ်ဆေးမှုနှင့် review ပြန်လာသည်။ ပြင်ပြီး ထပ် push ပါ၊ အားလုံးအောင်လျှင် merge ဖြစ်သည် |

## Open Rattle နှိုင်းယှဉ်ပုံ

Rattle ၏ fork တိုင်းကို ကိုယ်ပိုင် commit အလိုက် အဆင့်သတ်မှတ်ထားသည်။ [`tools/site-stats`](../../tools/site-stats) ရှိ stats job က မိနစ်အနည်းငယ်တိုင်း ထပ်ရေတွက်ပြီး ဇယားကို ပြန်ဆွဲသည်၊ စာသားပုံစံ ကြည့်ရန် နှိပ်ပါ။

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## မူရင်း Rattle တွင် ကျွန်ုပ်တို့ ထပ်ထည့်ခဲ့သည်များ

Open Rattle သည် [Anthropic ၏ Rattle](https://github.com/anthropics/rattle) မှ စတင်ပြီး ရှိသည်အားလုံးကို ထိန်းထားသည်။ ဤဇယားက နှစ်ခုလုံး၏ ပြီးစီးသော feature များကို ရေတွက်သည်၊ ဇယားသည် [openrattle.org](https://openrattle.org/#original) တွင်လည်း ရှိသည်။

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

စီစဉ်ထားသည်ဖြစ်စေ မဖြစ်စေ ကျွန်ုပ်တို့၏ feature စာရင်းပေါ်တွင် ရေတွက်ထားသည်။ ကျွန်ုပ်တို့ ထပ်ထည့်သည် အများစု စမ်းသပ်ပြီး ဖြစ်သော်လည်း သက်သေမပြရသေးပါ။

<!-- original:end -->

## Platform ပံ့ပိုးမှု

Rattle မည်မျှ ပြီးသည်ကို ရေတွက်ချက် - 25/150 ဆိုသည်မှာ 150 အနက် 25 ပြီးခြင်းဖြစ်ပြီး အပြည့်ဆိုလျှင် အစိမ်း။ Feature တိုင်းတွင် ကိုယ်ပိုင်အတန်းနှင့် checkpoint များ ရှိသည် - UI ဇယားက platform တစ်ခုစီရှိ click, key, menu တိုင်းကို ပြပြီး အောက်ရှိ စာရင်းများက ပြီးစီးသော feature တစ်ခုစီနောက်ကွယ်ရှိ test ကို ဖော်ပြသည်၊ [ROADMAP.yaml](../../ROADMAP.yaml) က A1 မှ A3 သက်သေအဆင့်ကို ရှင်းပြသည်။ ထိုဇယားများသည် [openrattle.org](https://openrattle.org/#support) တွင်လည်း ရှိသည်။ နှစ်ခုလုံးကို `main` ပေါ်ရှိ [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) မှ ပြုလုပ်ပြီး အလိုအလျောက် လိုက်သည် - feature ကို ပြီးစေသော pull request ဝင်ပြီး မိနစ်အနည်းငယ်အကြာ အစိမ်းပြောင်းသည်။

<!-- support:start -->

🟢 ပြီးစီး - checkpoint အားလုံး ပြီး · 🟡 တည်ဆောက်ဆဲ - 25/150 ဆိုသည်မှာ 150 အနက် 25 ပြီး · 🔴 စီစဉ်မထား · ⚪ မသက်ဆိုင်

**Operating system နှင့် processor များ**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Front end နှင့် UI - platform တိုင်းရှိ feature တိုင်း**

**မည်မျှ အလုပ်လုပ်သနည်း၊ ရေတွက်ချက်**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Mouse, trackpad နှင့် ဘောပင်**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad နှင့် Android ဖုန်း၊ tablet များသည် ကွန်ပျူတာကဲ့သို့ mouse သို့မဟုတ် trackpad လက်ခံသည်၊ iPhone က AssistiveTouch setting မှသာ pointer ပြသည်။ အရင်းအမြစ် - [Apple, pointer interaction](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointer](https://support.apple.com/en-us/111775), [Android, မျက်နှာပြင်ကြီးရှိ input](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens)။

**Touch screen များ**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

Touch display ပါသော Mac များ ၂၀၂၆ နိုဝင်ဘာတွင် ရောင်းချလာသဖြင့် macOS ပါသည်၊ အခြား Mac တွင် ဤအတန်းများအတွက် Sidecar ဖြင့် ချိတ်ထားသော iPad လိုသည်။ အရင်းအမြစ် - [Apple, gesture](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, macOS အတွက် ဒီဇိုင်း](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos)။

**Keyboard, စာသားနှင့် clipboard**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

App အတွင်းရှိ shortcut များသည် hardware keyboard ဖြင့် iPhone, iPad, Android တွင်လည်း အလုပ်လုပ်သည်။ အခြား app ရှေ့ရှိစဉ် အလုပ်လုပ်သော global shortcut များမှာ desktop အတွက်ဖြစ်သည် - iOS တွင် ထိုသို့ခေါ်ဆိုမှု မတွေ့ပါ၊ Android တွင် accessibility service ကသာ အခြား app ၏ key ကို မြင်ရသည်။ အရင်းအမြစ် - [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcut](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html)။

**Form field များ**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Scroll နှင့် layout**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Menu, dialog နှင့် pop-up**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**အသင့်သုံး component များ**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**အသွင်အပြင်၊ media နှင့် animation**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Accessibility နှင့် ဘာသာစကားများ**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Component များ**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Signal နှင့် state**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Async အလုပ်နှင့် timer**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Page နှင့် routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Web page များ**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Server function များ**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**ကွန်ပျူတာ သို့မဟုတ် ဖုန်းပေါ်ရှိ app များ**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad နှင့် Android သည် app တစ်ခု၏ window များစွာ ဖွင့်နိုင်ပြီး iPadOS 26 တွင် app များအတွက် menu bar ရှိသည်။ Vibration တွင် ဝဘ်၏ Vibration API (browser တိုင်း မရ), Mac trackpad နှင့် ၎င်းပါသော Windows device များ ပါသည်။ အရင်းအမြစ် - [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics)။

**Developer tool များ**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Infra - လည်ပတ်ခြင်းနှင့် deploy**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Infra - storage, database, queue နှင့် AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Infra - provider တစ်ဦးသာ ရှိသည်**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Sign in, account နှင့် cloud save**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a ဆိုသည်မှာ provider ၏ ကိုယ်ပိုင်စာရွက်စာတမ်းတွင် ထိုဝန်ဆောင်မှု မပြထားခြင်း ဖြစ်သည်။ GitHub, Amazon နှင့် X သည် user အတွက် ID token မပေးသဖြင့် Rattle က မည်သူ sign in ဝင်သည်ကို ၎င်းတို့၏ API ကို မေးမည်။ Amazon နှင့် LinkedIn က ပရိုဂရမ်မှ access ရုပ်သိမ်းနည်း မဖော်ပြပါ။ အလုပ်ကို #70 တွင် ခြေရာခံသည်။ အရင်းအမြစ် - [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud)။

**Chip, Python နှင့် PyTorch - compile နှင့် run**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

စာလုံးငယ်များက Rattle သုံးမည့် ထုတ်လုပ်သူ၏ ကိုယ်ပိုင် tool အမည်ကို ပြသည်။ Python နှင့် PyTorch သည် chip မဟုတ်ပါ - ၎င်းတို့၏ column က ထိုအရာ ၎င်းတို့ဖြင့်ရေးသော ကုဒ်ထံ မည်သို့ရောက်သည်ကို ပြသည်။ RISC-V သည် processor ဖြစ်သဖြင့် ပရိုဂရမ်များ တိုက်ရိုက်လည်ပတ်ပြီး ဘာမျှ မကူးပါ။ အလုပ်ကို GPU အတွက် #22, TPU, Trainium, Inferentia အတွက် #24, RISC-V အတွက် #14, Python နှင့် PyTorch အတွက် #26 တွင် ခြေရာခံသည်။ အရင်းအမြစ် - [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization event](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html)။

**Chip, Python နှင့် PyTorch - သင်္ချာ၊ model နှင့် chip များစွာ**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium နှင့် Inferentia က instruction set မထုတ်ပြန်သဖြင့် Rattle သည် StableHLO နှင့် ၎င်းတို့၏ compiler များမှတစ်ဆင့် ရောက်သည်။ အရင်းအမြစ် - [AMD ROCm release note](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [Cloud TPU ပေါ်ရှိ PyTorch](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu)။

**Chip, Python နှင့် PyTorch - tool, test နှင့် သက်သေ**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

ထုတ်လုပ်သူ၏ compiler, driver နှင့် chip ကို ယုံကြည်ထားခြင်းဖြစ်ပြီး သက်သေမပြထားပါ။

**Stack တစ်ခုလုံး**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**ဘာသာစကား - feature တိုင်း**

**ပြီးစီး**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**တည်ဆောက်ဆဲ**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**စီစဉ်မထား**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Standard library - feature တိုင်း**

**ပြီးစီး**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**တည်ဆောက်ဆဲ**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Compiler - feature တိုင်း**

**ပြီးစီး**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**တည်ဆောက်ဆဲ**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**စီစဉ်မထား**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**သက်သေ - feature တိုင်း**

**ပြီးစီး**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**တည်ဆောက်ဆဲ**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Tool - feature တိုင်း**

**ပြီးစီး**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**တည်ဆောက်ဆဲ**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend နှင့် server - feature တိုင်း**

**ပြီးစီး**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**တည်ဆောက်ဆဲ**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud နှင့် infrastructure - feature တိုင်း**

**ပြီးစီး**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**တည်ဆောက်ဆဲ**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, accelerator နှင့် Python - feature တိုင်း**

**ပြီးစီး**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**တည်ဆောက်ဆဲ**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## ကူညီရန် ကောင်းသောနေရာများ

| နယ်ပယ် | ဥပမာ | Rattle build လို? |
|---|---|---|
| စာရွက်စာတမ်း | စာလုံးပေါင်း၊ မရှင်းသော အဆင့်၊ ဥပမာ ထပ်ထည့် | မလို |
| AnTT tool | `antt-lsp`, formatter, error message | မလို၊ Cargo ဖြင့် |
| Mac | AnTT သည် Apple silicon တွင် build နှင့် cache - [နည်း](../../antt/docs/building-on-macos.md) | မလို |
| သက်သေနှင့် ဥပမာ | [ဥပမာများ](../../rattle/examples) ထဲ စစ်ဆေးပြီး ပရိုဂရမ်အသစ် | လို |
| Compiler နှင့် library | diagnostic, contract ပါသော library function | လို |
| သုတေသန | အောက်ပါ [ဖွင့်ထားသော မေးခွန်း](../../README.md#open-questions) | အရင် issue ဖွင့်ပါ |

Mac တွင် [AnTT](../../antt/docs/building-on-macos.md) မှ စပါ - ဆယ်မိနစ်ခန့်ဖြင့် build ရသည်။ Rattle compiler အပြည့်ကို x86-64 Linux တွင် build ရပြီး နာရီများကြာသည်၊ Mac တွင် x86-64 Linux VM အလုပ်လုပ်သည်။ ရည်မှန်းချက်မှာ Linux, macOS, Windows, iOS, Android, ဝဘ်, ARM64, RISC-V နှင့် GPU ဖြစ်သည်။ [လမ်းပြမြေပုံ](../../ROADMAP.yaml) တွင် တစ်ခုစီအတွက် tracking issue ရှိသည်။

## ကျွန်ုပ်တို့ အလုပ်လုပ်ပုံ

- မည်သူ သို့မဟုတ် မည်သည်က ရေးသည်ဖြစ်စေ ပါဝင်မှုတိုင်းကို ကြိုဆိုသည်။ LLM ကူညီပါက ပြောပါ။ PR template က မေးသည်။
- သင့် PR အတွက် သင် တာဝန်ရှိသည်။ ရှင်းပြရန် အဆင်သင့်ဖြစ်ပါ။
- သက်သေကို AnTT က စစ်သဖြင့် မည်သို့ရေးသည်ဖြစ်စေ အောင်သော သက်သေ အသုံးဝင်သည်။
- [ယုံကြည်ရသော အခြေခံ](../../CONTRIBUTING.yaml) ပြောင်းလဲမှုများကို လူက ဂရုတစိုက် review လုပ်သည်၊ ထိုနေရာရှိ bug တစ်ခုက မှားသော သက်သေကို အောင်စေနိုင်သောကြောင့် ဖြစ်သည်။
- ကြင်နာပါ။ ဤနေရာရှိ လူအများ formal verification အသစ်ဖြစ်သည်။ ကျွန်ုပ်တို့၏ [community စည်းမျဉ်း](../../.github/CODE_OF_CONDUCT.md) က မြင်လိုသည်၊ ရှောင်ရန်နှင့် အမှားဖြစ်လျှင် ပြောပုံကို ဖော်ပြသည်။

---

*ဤ README ၏ ကျန်အပိုင်းသည် upstream မှဖြစ်ပြီး Anthropic ထုတ်ပြန်သည့်အတိုင်း Rattle ကို ဖော်ပြသည်။*

> [!WARNING]
> Rattle ကို security audit မလုပ်ရသေးသဖြင့် deploy လုပ်ရန် သို့မဟုတ် မယုံကြည်ရ၊ အန္တရာယ်ရှိသော ကုဒ်ကို စစ်ဆေးရန် မသုံးသင့်ပါ။

Rattle သည် အောက်ပါ ရည်မှန်းချက်များရှိသော Rust ဆန်သည့် dependently-typed ဘာသာစကား ဖြစ်သည် -

- **မှန်ကန်မှု** - Rattle သည် ယေဘုယျသုံး ပရိုဂရမ်များကို ပစ်မှတ် processor တွင် လည်ပတ်သော executable byte အထိ အစမှအဆုံး စစ်ဆေးအတည်ပြုနိုင်စေသည်။ default အားဖြင့် memory safety ပါပြီး စနစ်ကြီးများ၏ functional correctness သက်သေအထိ တိုးချဲ့နိုင်ကာ ပတ်ဝန်းကျင်ဆိုင်ရာ ယူဆချက်များကို ရှင်းလင်းစွာ ဖော်ပြသည်။
- **မြန်ဆန်သော compile** - Rattle သည် Rust ထက် 10x မြန်သော debug build နှင့် မြန်သော incremental build ကို ရည်မှန်းပြီး incremental mode တွင် ပြင်ဆင်မှုမှ binary အထိ 100ms အောက်။
- **မြန်ဆန်သော binary** - Rattle သည် Rust ကဲ့သို့ ဖော်ပြနိုင်စွမ်းရှိပြီး OS kernel, driver မှ language runtime နှင့် distributed system အထိ low-level systems programming အတွက် သင့်တော်သည်။ LLVM O3 နှင့် ယှဉ်နိုင်သော အပြည့်အဝ စစ်ဆေးပြီး self-hosted O3 backend ရှိသည်။

ခိုင်မာသော မှန်ကန်မှုအာမခံနှင့် အတော်လေး သေးငယ်သော trusted codebase ရှိသည့် စွမ်းဆောင်ရည်မြင့် ယေဘုယျသုံး ပရိုဂရမ်များ ဖန်တီးနိုင်ရန် Rattle ကို တည်ဆောက်ခဲ့သည်။ Rattle ၏ ဒီဇိုင်းသည် codebase ကြီးများနှင့် တိုးတက်လာသော model ဉာဏ်ရည်နှင့်အတူ ချဲ့ထွင်ရန် ရည်ရွယ်ပြီး ပိုထက်မြက်သော model များက ပိုရှုပ်ထွေးသော implementation များ၏ သက်သေကို စက်ဖြင့်ရေးရာတွင် ကူညီနိုင်သည်။ LLM များက ကုဒ်အများစု ရေးသည့်အခါ ပရိုဂရမ်များ၏ formal verification သည် မှန်ကန်လုံခြုံသော software အတွက် အရေးကြီးသော နည်းပညာဟု ယုံကြည်သည်။

ဤ repository တွင် အဓိက အစိတ်အပိုင်း အချို့ ပါသည် -

| Folder | ပါဝင်သည်များ |
|---|---|
| [`rattle/`](../../rattle/README.md) | Rattle ဘာသာစကား - compiler, program logic, standard library နှင့် ဥပမာ |
| [`antt/`](../../antt/README.md) | AnTT - contract နှင့် သက်သေရေးသော dependent type theory နှင့် proof assistant |
| [`x86-model/`](../../x86-model/README.md) | Lean နှင့် AnTT နှစ်ခုလုံးဖြင့် x86 processor နှင့် Linux process ၏ formal model |

## ခြုံငုံသုံးသပ်ချက်

Rattle function များကို AnTT ဖြင့်ဖော်ပြသော `requires` နှင့် `ensures` contract များ တွဲထားသည်။ ဥပမာ [`Vec` တစ်ခု](../../rattle/tests/programs/vec/vec/src/lib.rt) ၏ ဤ accessor တွင် bounds check မရှိပါ၊ ခေါ်သူတိုင်းက index အတွင်းကျကြောင်း သက်သေပြသောကြောင့် ဖြစ်သည်။

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle သည် compiler ၏ ကြားခံကိုယ်စားပြုမှု MIR ပေါ်တွင် အပြည့်သတ်မှတ်ထားသော formal semantics ရှိပြီး function contract များကို MIR ပေါ်ရှိ proof obligation အဖြစ် မြှင့်တင်သည်။ ထို့နောက် compiler က စစ်ဆေးပြီး backend များမှ MIR ကို x86 Linux executable သို့ ပြောင်းပြီး backend တိုင်းက မူရင်းပရိုဂရမ်၏ semantics ထိန်းကြောင်း သက်သေပြရသည်။ Surface language တွင် လောလောဆယ် သတ်မှတ် semantics မရှိသဖြင့် Rattle source မှ MIR သို့ frontend compile ကို ယုံကြည်ရသည်။

Compiler ကိုယ်တိုင် [AnTT မှ တိုက်ရိုက် bootstrap](../../rattle/README.md#bootstrapping) လုပ်ထားသည်။ အသေးစိတ်အတွက် [threat model](../../rattle/docs/THREAT_MODEL.md) ကို ကြည့်ပါ။

## Demo များ

### Rattle

- သေးငယ်သော expression language မှ x86 executable သို့ [စစ်ဆေးပြီး compiler](../../rattle/examples/exprc/README.md)။ ၎င်း၏ specification မှာ interpreter တစ်ခုသာဖြစ်ပြီး theorem က စာတစ်ကြောင်း - Linux က ထုတ်သော byte များကို load လုပ်ပြီး run သည့်အခါ interpreter ပြန်ပေးသည်ကို ပရင့်ထုတ်သည်။
- ဖိုင်အပြည့်ကို libdeflate ထက် 1.5x ခန့် မြန်စွာ decompress လုပ်သော [စစ်ဆေးပြီး zlib](../../rattle/examples/zlib/README.md)၊ libdeflate သည် ကျွန်ုပ်တို့၏ ပဏာမ benchmark တွင် အမြန်ဆုံး မစစ်ဆေးရသေးသော library ဖြစ်သည်။ Implementation သုံးခုက 500 ကြောင်း specification တစ်ခုတည်းကို ဖြည့်ဆည်းပြီး inline AVX-512 assembly ပင် သက်သေပြထားသည်။
- [စစ်ဆေးပြီး ray tracer](../../rattle/examples/ray_tracer/README.md)၊ real number ပေါ်ရှိ ရူပဗေဒမှ floating point, SIMD နှင့် thread အထိ သက်သေပြထားသည်။ ၎င်း၏ specification သည် rendering equation သို့ converge ကြောင်း သက်သေပြထားပြီး implementation သည် shape သန်းပေါင်းများစွာတွင် စက်မှုလုပ်ငန်း ray tracer များနှင့် ယှဉ်နိုင်သည် (ပဏာမ)။

### AnTT

- [Lean ၏ Mathlib အားလုံးနီးပါး](../../antt/mathlib/README.md)၊ AnTT library အဖြစ် - theorem 230,000 ကျော်၊ ဘာသာပြန်ပြီး စစ်ဆေးထားသည်။
- Claude နှင့် Levent Alpöge ၏ သက်သေကို အခြေခံသော [Generalized Riemann Hypothesis ၏ ရှိပြီးသား Lean သက်သေ](../../antt/mathlib/README.md)၊ AnTT proof term 1.4 GB သို့ ဘာသာပြန်ပြီး စစ်ဆေးထားသည်။ သင့် Rattle ပရိုဂရမ်များကို စစ်သော checker က သုတေသန သင်္ချာအထိ ချဲ့နိုင်သည်။ ဤသက်သေကို peer review မလုပ်ရသေးကြောင်း သတိပြုပါ။

### Formal x86 processor model

- [Linux သည် model ပေါ်တွင် boot သည်](../../x86-model/x86-examples/README.md)၊ reset မှ processor လေးခုပေါ်ရှိ shell အထိ။ Virtual machine အတွင်း ဒုတိယ Linux ကိုလည်း boot နိုင်သည်။ Model သည် executable (Lean) ဖြစ်ပြီး kernel အစစ်ကို run ရန် လုံလောက်စွာ ပြည့်စုံသည်။
- GCC, Python, JIT ပါသော Java, nginx နှင့် Doom ကဲ့သို့ [user-space application အပြည့်များ](../../x86-model/x86-examples/README.md) run သည်။ Lean ပင် model ပေါ်တွင် run ပြီး model ပေါ်တွင် run လျက် model အကြောင်း သက်သေကို စစ်ဆေးသည်။
- Rattle ၏ တွဲဖက်ဖြစ်သော [Lean ရှိ expression language သေး၏ စစ်ဆေးပြီး compiler](../../x86-model/x86-demo/README.md) က model နှင့် ယှဉ်၍ ပရိုဂရမ်များကို သက်သေပြနည်း ပြသည်။

## စတင်ခြင်း

- Rattle ပရိုဂရမ် ရေးရန် [compiler ကို build](../../rattle/README.md#building-from-source) ပြီး [လမ်းညွှန်](../../rattle/docs/GUIDE.md) ဖတ်ပါ။
- AnTT လေ့လာရန် [primer](../../antt/docs/primer.md) ဖတ်ပါ။
- AI model နှင့် တွဲလုပ်ရန် [skills](../../skills) ပေးပါ။ Agent Skills ပုံစံ လိုက်သဖြင့် သင့် tool ၏ skills folder ထဲသို့ ကူးနိုင်သည်။
- x86 processor model ပေါ်တွင် binary run ရန် [build ညွှန်ကြားချက်](../../x86-model/README.md#building) ကို လိုက်ပြီး [demo application](../../x86-model/x86-examples/README.md) ကို ကြည့်ပါ။

## လုံခြုံရေး စဉ်းစားချက်များ

[Threat model](../../rattle/docs/THREAT_MODEL.md) က trusted base ကို စာရင်းပြုပြီး သိထားသော အပေါက်များ ဖော်ပြသည်။ [AnTT ၏ README](../../antt/README.md#trusted-base) က proof checker ၏ trusted base ကို ရှင်းပြသည်။

- AnTT နှင့် Rattle နှစ်ခုလုံးတွင် သိထားသော အပေါက်များ ရှိပြီး အခြားလည်း ရှိနိုင်သည်။ production တွင် မသုံးပါနှင့်။
- Rattle toolchain bootstrap လုပ်ခြင်းသည် မစစ်ဆေးရသေးသော AnTT ပေါ် မူတည်ပြီး AnTT က Rust toolchain ကို သုံးသည်။ Rattle compiler ဆိုင်ရာ theorem များသည် AnTT နှင့် musl ကို statically link လုပ်ထားသဖြင့် `rattle` executable သို့ တိကျစွာ မသက်ရောက်ပါ။
- ကျွန်ုပ်တို့ သက်သေများသည် x86 နှင့် Linux ၏ model တွင် ဆုံးပြီး အစစ်နှင့် ကိုက်ညီမှုကို စမ်းသပ်ထားသော်လည်း သက်သေမပြထားပါ။ ပတ်ဝန်းကျင်ကို ယူဆထားပြီး run time တွင် ဘာမျှ မစစ်ပါ။ ဥပမာ processor နှင့် kernel တွင် bug မရှိ၊ debugger ချိတ်မထား၊ (ပရိုဂရမ်ကိုယ်တိုင်အပါ) မည်သူမျှ `/proc` မှ memory သို့ မရေးဟု ယူဆသည်။ [Threat model အနှစ်ချုပ်](../../rattle/docs/THREAT_MODEL.md#the-machine) နှင့် [Linux](../../x86-model/x86-user/docs/CLAIM.md)၊ [processor](../../x86-model/x86/docs/CLAIM.md) ဆိုင်ရာ ယူဆချက်စာရင်း အပြည့်ကို ကြည့်ပါ။
- စစ်ဆေးမှုက ရန်လိုသော build ဖိုင် သို့မဟုတ် အတုကက်ရှ်မှ မကာကွယ်ပါ။ မယုံကြည်သော လူ၊ job များနှင့် AnTT သို့မဟုတ် Bazel cache ကို မမျှဝေပါနှင့်။
- သက်သေမပါဘဲ build ထားသော ပရိုဂရမ်အတွက် Rattle က အာမခံချက် မပေးပါ။
- `tools` နှင့် `tests` folder ရှိ script များသည် ယုံကြည်ရသော input အတွက်သာ။

## ဖွင့်ထားသော မေးခွန်းများ

- **Effects** - Contract များက function ၏ system call၊ panic သို့မဟုတ် မရပ်နိုင်ခြင်းကို ပြောနိုင်သော်လည်း ဖော်ပြချက်တစ်ခုစီတွင် ကိုယ်ပိုင်နည်းလမ်း ရှိသည်။ Surface language ရှိ effect system ဖြင့် ပေါင်းနိုင်မလား?
- **Contract ဖတ်ရလွယ်မှု** - AnTT မကျွမ်းသော လူသားဖတ်သူများ နားလည်အောင် မည်သို့လုပ်မည်နည်း? formal methods သုံးရန် "အောင်မြင်မှုတွင်း" ကို မည်သို့ ဒီဇိုင်းဆွဲမည်နည်း?
- **stack/heap overflow ပါသော abort-freedom သက်သေ** - Rattle semantics က stack/heap overflow ကို model လုပ်သော်လည်း တားဆီးနည်း မရှိသေးပါ။ Contract တွင် resource ကန့်သတ်ချက်များ မည်သို့ပေါ်ပြီး optimizing backend သို့ မည်သို့ပို့မည်နည်း?
- **liveness နှင့် constant time သက်သေ** - termination ကို သက်သေပြနိုင်သော်လည်း liveness သို့မဟုတ် timing, side channel လုံခြုံရေး ဂုဏ်သတ္တိ မပြနိုင်ပါ။
- **FFI သက်သေ** - C ခေါ်ဆိုမှုများက ကြေညာထားသော contract ကို axiom အဖြစ် ယူပြီး ရလဒ် executable ကို theorem မရှိ။ ဘာသာစကားများကြား theorem ပေါင်းရန် လွယ်သောနည်း ရှိပါသလား?
- **kernel development အတွက် Rattle** - Rattle သည် အာမခံမြင့် kernel အတွက် သင့်တော်သော်လည်း freestanding target, hardware model နှင့် calling convention မလိုက်သော assembly stub လိုသည်။
- **target ထပ်များ** - architecture နှင့် OS များစွာတွင် library crate ကို မည်သို့သက်သေပြမည်နည်း? လောလောဆယ် glibc မပါသော x86-64 Linux သာ ပံ့ပိုးသည်။
- **verification ချဲ့ခြင်း** - Rattle သည် userspace Linux process တစ်ခုကို စစ်သည်။ distributed system ကြီးများ၏ theorem သို့ မည်သို့ ချဲ့မည်နည်း?
- **တဖြည်းဖြည်း လက်ခံသုံးစွဲ** - ရှိပြီးသား Rust crate graph နှင့် JavaScript, JVM, .NET ကဲ့သို့ ecosystem များမှ Rattle ကို တဖြည်းဖြည်း လွယ်ကူစွာ မည်သို့ ထည့်မည်နည်း?
- **toolchain နှင့် package စီမံခန့်ခွဲမှု** - Rattle သည် Bazel မောင်းသော monorepo ပုံစံကို ယူဆပြီး package registry မပေးသေးပါ။

## ကျေးဇူးတင်လွှာ

Rattle သည် programming language community ၏ ဆယ်စုနှစ်များစွာ လုပ်ငန်းအပေါ် တည်ဆောက်ထားသည်။ အများဆုံး အကြွေးတင်သူများမှာ -

- **Rust** - Rattle ၏ syntax, type system, MIR, standard library အားလုံး Rust ကို လိုက်ပြီး borrow checker က Polonius ကို လိုက်သည်။ pinning ဒီဇိုင်းသည် withoutboats ၏ ဆောင်းပါးများ၊ အထူးသဖြင့် Pinned Places (withoutboats, 2024) မှ ဖြစ်သည်။
- **RustBelt နှင့် ဆက်ခံသူများ** - ကျွန်ုပ်တို့ program logic သည် Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) နှင့် ဆက်လက်လုပ်ငန်း (Gäher et al., OOPSLA 2026), Nola (Matsushita et al., PLDI 2025) အပေါ် တည်ဆောက်သည်။
- **Semantics** - MIR semantics သည် MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023), VIP (Lepigre et al., POPL 2022) ကို ကိုးကားသည်။
- **Termination နှင့် deadlock ကင်းမှု** - Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015), Ghost Signals (Reinhard et al., CAV 2021) ကို လိုက်သည်။
- **စစ်ဆေးပြီး compile** - backend သက်သေများသည် CompCert (Leroy, CACM 2009), Concurrent CompCert (Cuellar et al., Princeton TR 2020) စာတမ်းများနှင့် Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022) ကို လိုက်သည်။
- **Compiler နှင့် runtime** - generics ကို Swift မှ၊ optimization များစွာကို LLVM မှ၊ compiler ၏ data-oriented ဒီဇိုင်းကို Zig မှ၊ allocator ဒီဇိုင်းကို Mimalloc (Leijen et al., APLAS 2019) မှ ယူသည်။
- **Type theory** - AnTT သည် higher inductive types (Cavallo et al., POPL 2019) ပါသော Cartesian cubical type theory (Angiuli et al., MSCS 2021) ကို အကောင်အထည်ဖော်သည်။ cooltt, redtt, Agda, András Kovács ၏ cctt နှင့် smalltt မှ ယူပြီး library များသည် Lean နှင့် Mathlib ကို လိုက်သည်။
- **Processor နှင့် memory modeling** - x86 processor ကို ဖော်ပြသော စံ non-deterministic operational semantics ကို အကောင်အထည်ဖော်သည်။ Instruction semantics သည် Intel, AMD manual များနှင့် Stratified Synthesis (Heule et al., PLDI 2016) ကဲ့သို့ စမ်းသပ်ဒေတာ synthesis အပေါ် အခြေခံသည်။ x86-TSO memory model (Sewell et al., CACM 2010) ကို သုံးသည်။

စာရင်းအပြည့်အတွက် [Rattle ၏ ဆက်စပ်လုပ်ငန်း](../../rattle/RELATED_WORK.md), [AnTT ၏ source များ](../../antt/docs/sources.md) နှင့် [notice များ](../../NOTICE) ကို ကြည့်ပါ။

## ကျေးဇူးတင်ပါသည်

Open Rattle ကို ပံ့ပိုးသည့် [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) နှင့် [Latchkey](https://latchkey.dev) အား ကျေးဇူးတင်ပါသည်။

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## License

Copyright 2026 Anthropic PBC

Folder ၏ `NOTICE` သို့မဟုတ် license ဖိုင်က အခြားဆိုမထားလျှင် ကုဒ်သည် [Apache License 2.0](../../LICENSE) အောက်တွင် ရှိသည်။ [`NOTICE`](../../NOTICE) က အခြားသူများ၏ လုပ်ငန်းဆိုင်ရာ notice များ စာရင်းပြသည်။
