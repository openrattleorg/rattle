# Open Rattle: y Rattle cod agored y gallwch gyfrannu ato

<!-- intro:start -->
Fforc gymunedol cod agored yw Open Rattle o Rattle, iaith raglennu debyg i Rust y mae ei rhaglenni'n cario profion a wirir gan beiriant.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Noddwyr:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Dewch yn noddwr →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Croeso!** Fforc gymunedol cod agored yw Open Rattle o [Rattle](https://github.com/anthropics/rattle), iaith debyg i Rust gan Anthropic y mae ei rhaglenni'n cario profion a wirir gan beiriant. Rhagolwg ymchwil nad yw'n derbyn cyfraniadau yw upstream. Rydym ni'n eu derbyn yma: gan bobl, gan asiantau AI, a chan bobl sy'n gweithio gydag asiantau. Gwefan: [openrattle.org](https://openrattle.org/). Sgwrs: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Pecynnau: mae [crates.openrattle.org](https://crates.openrattle.org/) yn eu rhestru, a gall unrhyw un [gyhoeddi un](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Mae'r cyllid wedi'i sicrhau: mae Open Rattle yn gwbl sefydlog am y ddwy flynedd nesaf.** Edrychir ar bob cais tynnu a'i benderfynu o fewn 24 awr.

**Wedi canfod twll diogelwch, neu brawf ffug sy'n pasio? [Adroddwch amdano'n breifat yma](https://github.com/openrattleorg/rattle/security/advisories/new).** Gall unrhyw gyfrif GitHub ei anfon, a does dim angen gofyn i ni yn gyntaf. Dim ond y cynhalwyr sy'n ei weld. Peidiwch ag agor mater cyhoeddus amdano.

Peidiwch ag oedi cyn anfon unrhyw fater neu gais tynnu. Ni rwystrwn neb am gamgymeriad gonest, dim ond am god maleisus bwriadol. Rydym yn cyfuno'r rhan fwyaf o'r hyn sy'n cyrraedd ac yn symud yn gyflym, felly mae cyfraniadau'n tyfu'n gyflym yma. Mae nodiadau'r cynhalwyr eu hunain (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` a `reviews/`) yn gyhoeddus, fel y gall eich AI ddysgu ganddynt. Mae gan Anthropic ac OpenAI raglenni sy'n rhoi cynlluniau Claude a Codex am ddim i gyfranwyr cod agored: gall eich gwaith yma gefnogi eich cais.

**Cyn agor cais tynnu, rhedwch y gwiriadau:** gwnewch commit, rhedwch `python3 tools/check.py`, trwsiwch yr hyn mae'n ei adrodd a gludwch y llinell a argraffir i ddisgrifiad y cais tynnu: mae'n cadarnhau bod eich gwiriadau'n wyrdd. Hebddi, neu gydag ateb coch, ni fydd CI yn rhedeg, ni all y cais tynnu gyfuno ac mae bot yn ei anfon yn ôl atoch. Mae'r gorchymyn yn dewis y gwiriadau ar gyfer eich newid ac yn rhestru'r hyn na allai eich peiriant ei redeg. Mae camgymeriad gonest yn iawn, gan na fydd yn llithro drwodd: mae CI yn ailwirio pob cais tynnu ac nid oes dim yn cyfuno nes bod pob gwiriad yn pasio. Os bydd un yn methu, rydych chi neu'ch AI yn ei drwsio ac yn gwthio eto; nid yw'r cynhalwyr yn ei drwsio ar eich rhan. Ar gais tynnu craidd, mae cynhaliwr craidd yn rhedeg CI ac yn ei adolygu.

> [!NOTE]
> Nid yw Open Rattle yn gysylltiedig ag Anthropic nac wedi'i chymeradwyo ganddo. "Rattle" yw enw prosiect upstream Anthropic. Ei gyfranwyr sy'n cynnal y fforc hon, ac mae ein newidiadau i ffeiliau upstream wedi'u cofnodi yn hanes Git.

## Dechrau yma

| Rydych chi | Dechreuwch yn |
|---|---|
| Newydd i Rattle | [Y canllaw](../../rattle/docs/GUIDE.md), yna [primer AnTT](../../antt/docs/primer.md) |
| Yn chwilio am waith | [ROADMAP.yaml](../../ROADMAP.yaml) am y drefn, [ceisiadau tynnu agored](https://github.com/openrattleorg/rattle/pulls) i osgoi dyblygu |
| Yn barod i gyfrannu | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): sut mae newid yn cael ei dderbyn |
| Yn chwilio am nod mawr | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, y we, RISC-V, ARM64, GPU |
| Sut gwneir penderfyniadau | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) a [MAINTAINERS](../../MAINTAINERS) |
| Asiant AI (neu'n cyfarwyddo un) | [AGENTS.md](../../AGENTS.md) a [sgiliau](../../skills), yna CONTRIBUTING.yaml |
| Â chais tynnu upstream | Agorwch ef yma. Byddwn yn falch o edrych |
| Wedi canfod twll | [Adrodd yn breifat](https://github.com/openrattleorg/rattle/security/advisories/new), does dim angen gofyn yn gyntaf |
| Â chwestiwn neu syniad | [Agor mater](https://github.com/openrattleorg/rattle/issues/new) |

### Map o'r ystorfa

- **Cod:** mae'r iaith, y casglydd a'r llyfrgell safonol yn [`rattle/`](../../rattle/README.md); y gwiriwr profion yn [`antt/`](../../antt/README.md); y pentwr apiau gwe yn [`stack/`](../../stack/README.md). Mae ei fynegai crate yn dangos beth mae pob crate yn ei wneud a beth mae'n dibynnu arno.
- **Dogfennau:** mae'r [canllaw iaith](../../rattle/docs/GUIDE.md) yn `rattle/docs/`. Mae [`docs/`](../../docs/templates/project-yaml/README.md) y gwraidd yn dal templedi YAML y prosiect; [`stack/docs/`](../../stack/docs/README.md) yw'r offeryn sy'n cynhyrchu tudalennau'r API.
- **Statws:** dechreuwch gyda'r [mynegai crate](../../stack/README.md) neu'r [cymorth platfform](../../README.md#platform-support) i weld beth sy'n gweithio nawr. Mae [PLAN](../../PLAN.yaml) yn rhestru'r nodau cyfredol, [TODO](../../TODO.yaml) dasgau agored penodol, a [ROADMAP](../../ROADMAP.yaml) nodau platfform tymor hir.

## Rhowch gynnig arni mewn deng munud

Mae gwiriwr profion AnTT yn adeiladu gyda Cargo ar Linux ac ar Mac gyda Apple silicon. Mae angen Git a [rustup](https://rustup.rs) arnoch; mae'r rhediad `cargo` cyntaf yn gosod y gadwyn offer a binwyd.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Mae'r gorchymyn olaf yn gwirio llyfrgell safonol AnTT. Dylai ei linell olaf adrodd nifer y datganiadau a dderbyniwyd a `0 not`. Nawr gallwch newid prawf yn `antt/lib` a'i wirio eto. Mae rhagor yn [adeiladu AnTT ar macOS](../../antt/docs/building-on-macos.md), ac mae'r [primer](../../antt/docs/primer.md) yn dysgu'r iaith. Mae adeiladu'r casglydd Rattle yn cymryd mwy o amser, ar x86-64 Linux: gweler [adeiladu o'r ffynhonnell](../../rattle/README.md#building-from-source).

## Eich cais tynnu cyntaf

| Cam | Beth i'w wneud |
|---|---|
| 1. Dewiswch rywbeth bach | Gwall teipio, cam aneglur yn y dogfennau, neu [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fforciwch a changhennwch | Fforciwch yr ystorfa hon ar GitHub a chreu cangen wedi'i henwi ar ôl y newid |
| 3. Gwnewch y newid | Un pwnc. Gwnewch commit, rhedwch `python3 tools/check.py` a thrwsio'r hyn mae'n ei adrodd (gofynnol) |
| 4. Agorwch gais tynnu | Yn erbyn `main`. Gludwch y llinell a argraffwyd i'r templed ac enwi'r model AI os helpodd un |
| 5. Darllenwch yr ateb | Daw gwiriadau ac adolygiad yn ôl. Trwsiwch yr hyn a ganfyddant a gwthio; pan fydd popeth yn pasio, caiff ei gyfuno |

## Sut mae Open Rattle yn cymharu

Pob fforc o Rattle, wedi'i threfnu yn ôl ei commits ei hun. Mae tasg stats yn [`tools/site-stats`](../../tools/site-stats) yn eu hailgyfrif bob ychydig funudau ac yn ail-lunio'r tabl hwn; cliciwch i'w weld fel testun.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Yr hyn a ychwanegwyd gennym at y Rattle gwreiddiol

Mae Open Rattle yn cychwyn o [Rattle Anthropic](https://github.com/anthropics/rattle) ac yn cadw popeth ynddo. Mae'r tabl yn cyfrif nodweddion gorffenedig y ddau; mae hefyd ar [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Wedi'i gyfrif yn erbyn ein rhestr nodweddion ein hunain, wedi'u cynllunio neu beidio. Mae'r rhan fwyaf o'r hyn a ychwanegwyd gennym wedi'i brofi ag ambell brawf, ond heb ei brofi'n fathemategol eto.

<!-- original:end -->

## Cymorth platfform

Faint o Rattle sy'n barod, wedi'i gyfrif: mae 25/150 yn golygu 25 o 150, mae cyfanswm yn wyrdd. Mae gan bob nodwedd ei llinell a'i phwyntiau gwirio ei hun: mae'r tabl UI yn dangos pob ystum, allwedd a dewislen ar bob platfform, mae'r rhestrau isod yn enwi'r prawf y tu ôl i bob nodwedd barod; mae [ROADMAP.yaml](../../ROADMAP.yaml) yn esbonio'r lefelau profi A1 i A3. Yr un tablau ar [openrattle.org](https://openrattle.org/#support). Gwneir y ddau o [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) ar `main` ac maent yn ei ddilyn ar eu pennau eu hunain: mae nodwedd yn troi'n wyrdd ychydig funudau ar ôl i'r cais tynnu sy'n ei gorffen gyrraedd.

<!-- support:start -->

🟢 Barod: pob pwynt gwirio wedi'i fodloni · 🟡 Ar y gweill: mae 25/150 yn golygu bod 25 o 150 wedi'u bodloni · 🔴 Heb ei gynllunio · ⚪ Amherthnasol

**Systemau gweithredu a phroseswyr**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Pen blaen ac UI: pob nodwedd ar bob platfform**

**Faint sy'n gweithio, wedi'i gyfrif**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Llygoden, trackpad ac ysgrifbin**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

Mae iPad, ffonau a thabledi Android yn derbyn llygoden neu trackpad fel y gwna cyfrifiadur; dim ond drwy'r gosodiad AssistiveTouch y mae iPhone yn dangos pwyntydd. Ffynonellau: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, mewnbwn ar sgrin fawr](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Sgriniau cyffwrdd**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

Mae macOS yma oherwydd i Mac â sgrin gyffwrdd fynd ar werth ym mis Tachwedd 2026; ar Mac arall mae angen iPad drwy Sidecar ar gyfer y llinellau hyn. Ffynonellau: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, dylunio ar gyfer macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Bysellfwrdd, testun a chlipfwrdd**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Mae llwybrau byr mewn ap yn gweithio ar iPhone, iPad ac Android gyda bysellfwrdd caled hefyd. Mae llwybrau byr byd-eang, sy'n gweithio tra bo ap arall ar y blaen, ar gyfer systemau bwrdd gwaith: ni chanfuom alwad iOS ar eu cyfer, ac ar Android dim ond gwasanaeth hygyrchedd sy'n gweld allweddi apiau eraill. Ffynonellau: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, llwybrau byr bysellfwrdd](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Meysydd ffurflen**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Sgrolio a chynllun**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Dewislenni, deialogau a ffenestri naid**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Cydrannau parod**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Golwg, cyfryngau ac animeiddio**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Hygyrchedd ac ieithoedd**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Cydrannau**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Signalau a chyflwr**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Gwaith asyncronig ac amseryddion**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Tudalennau a llwybro**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Tudalennau gwe**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Ffwythiannau gweinydd**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Apiau ar gyfrifiadur neu ffôn**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

Mae iPad ac Android hefyd yn agor sawl ffenestr o un ap, ac mae gan iPadOS 26 far dewislen i apiau. Mae dirgryniad yn cynnwys Vibration API y we (nid ym mhob porwr), trackpads Mac a dyfeisiau Windows sydd ag ef. Ffynonellau: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Offer datblygwyr**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Seilwaith: rhedeg a defnyddio**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Seilwaith: storio, cronfeydd data, ciwiau ac AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Seilwaith: gan un darparwr yn unig**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Mewngofnodi, cyfrifon ac arbed yn y cwmwl**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

Mae n/a yn golygu nad yw dogfennaeth y darparwr ei hun yn dangos gwasanaeth o'r fath. Nid yw GitHub, Amazon ac X yn rhoi ID token o'r defnyddiwr, felly byddai Rattle yn gofyn i'w API pwy fewngofnododd. Nid yw Amazon na LinkedIn yn dogfennu ffordd i ap ddiddymu ei fynediad. Olrheinir y gwaith yn #70. Ffynonellau: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Sglodion, Python a PyTorch: casglu a rhedeg**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Mae'r geiriau byr yn enwi offeryn y gwneuthurwr ei hun y mae Rattle yn ei ddefnyddio. Nid sglodion yw Python a PyTorch: mae eu colofn yn dweud sut mae'r peth yn cyrraedd cod a ysgrifennir arnynt. Prosesydd yw RISC-V, felly mae rhaglenni'n rhedeg arno'n uniongyrchol ac nid oes dim yn cael ei gopïo iddo. Olrheinir y gwaith yn #22 ar gyfer GPUs, #24 ar gyfer TPU, Trainium ac Inferentia, #14 ar gyfer RISC-V a #26 ar gyfer Python a PyTorch. Ffynonellau: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Sglodion, Python a PyTorch: mathemateg, modelau a llawer o sglodion**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

Nid yw TPU, Trainium nac Inferentia yn cyhoeddi set gyfarwyddiadau, felly mae Rattle yn eu cyrraedd drwy StableHLO a'u casglwyr eu hunain. Ffynonellau: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch ar Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Sglodion, Python a PyTorch: offer, profion a phrofion mathemategol**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Ymddiriedir yng nghasglydd, gyrrwr a sglodyn y gwneuthurwr, nid ydynt wedi'u profi.

**Ar draws y pentwr cyfan**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Iaith: pob nodwedd**

**Barod**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Ar y gweill**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Heb ei gynllunio**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Llyfrgell safonol: pob nodwedd**

**Barod**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Ar y gweill**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Casglydd: pob nodwedd**

**Barod**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Ar y gweill**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Heb ei gynllunio**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Profion: pob nodwedd**

**Barod**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Ar y gweill**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Offer: pob nodwedd**

**Barod**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Ar y gweill**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Pen ôl a gweinyddion: pob nodwedd**

**Barod**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Ar y gweill**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cwmwl a seilwaith: pob nodwedd**

**Barod**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Ar y gweill**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, cyflymyddion a Python: pob nodwedd**

**Barod**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Ar y gweill**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Mannau da i helpu

| Maes | Enghreifftiau | Angen adeiladu Rattle? |
|---|---|---|
| Dogfennau | Gwallau teipio, camau aneglur, mwy o enghreifftiau yn y canllaw | Na |
| Offer AnTT | `antt-lsp`, fformatiwr, negeseuon gwall | Na, mae AnTT yn adeiladu gyda Cargo |
| Mac | Adeiladu a storio AnTT ar Apple silicon: [sut](../../antt/docs/building-on-macos.md) | Na |
| Profion ac enghreifftiau | Rhaglenni newydd wedi'u gwirio yn yr [enghreifftiau](../../rattle/examples) | Oes |
| Casglydd a llyfrgell | Diagnosteg, ffwythiannau llyfrgell gyda chontractau | Oes |
| Ymchwil | Y [cwestiynau agored](../../README.md#open-questions) isod | Agorwch fater yn gyntaf |

Ar Mac, dechreuwch gydag [AnTT](../../antt/docs/building-on-macos.md): mae'n adeiladu mewn llai na deng munud. Mae'r casglydd Rattle llawn yn adeiladu ar x86-64 Linux ac yn cymryd oriau; ar Mac mae VM x86-64 Linux yn gwneud y tro. Y nod yw Linux, macOS, Windows, iOS, Android, y we, ARM64, RISC-V a GPU. Mae gan y [map ffordd](../../ROADMAP.yaml) fater olrhain ar gyfer pob un.

## Sut rydym yn gweithio

- Croesewir pob cyfraniad, pwy bynnag neu beth bynnag a'i hysgrifennodd. Os helpodd LLM, dywedwch hynny. Mae templed y cais tynnu'n gofyn.
- Chi sy'n gyfrifol am eich cais tynnu. Byddwch yn barod i'w esbonio.
- Mae AnTT yn gwirio'r profion, felly mae prawf sy'n pasio yn cyfrif sut bynnag y'i hysgrifennwyd.
- Mae newidiadau i'r [sylfaen ymddiried](../../CONTRIBUTING.yaml) yn cael adolygiad dynol gofalus, oherwydd gallai nam yno adael i brofion ffug basio.
- Byddwch yn garedig. Mae llawer o bobl yma'n newydd i ddilysu ffurfiol. Mae'r [canllawiau cymunedol](../../.github/CODE_OF_CONDUCT.md) yn dweud beth hoffem ei weld, beth na hoffem, a sut i ddweud wrthym pan fydd rhywbeth o'i le.

---

*Daw gweddill y README hwn o upstream ac mae'n disgrifio Rattle fel y'i rhyddhawyd gan Anthropic.*

> [!WARNING]
> Nid yw Rattle wedi cael archwiliad diogelwch ac ni ddylid ei ddefnyddio i'w roi ar waith nac i ddilysu cod anymddiriedol neu faleisus.

Iaith debyg i Rust gyda mathau dibynnol yw Rattle, gyda'r nodau hyn:

- **Cywirdeb**: mae Rattle yn caniatáu dilysu rhaglenni cyffredinol o un pen i'r llall, i lawr i feitiau'r ffeil weithredadwy sy'n rhedeg ar y prosesydd targed. Mae'n cynnwys diogelwch cof yn ddiofyn, ond yn ymestyn i brofi cywirdeb swyddogaethol systemau mawr ac yn nodi'n glir ei thybiaethau am yr amgylchedd.
- **Casglu cyflym**: nod Rattle yw adeiladau dadfygio 10x cyflymach na Rust ac adeiladau cynyddrannol cyflym, dan 100ms o olygu i ffeil ddeuaidd yn y modd cynyddrannol.
- **Ffeiliau deuaidd cyflym**: mae Rattle mor fynegiannol â Rust ac yn addas ar gyfer rhaglennu systemau lefel isel, o gnewyll a gyrwyr OS i amseroedd rhedeg ieithoedd a systemau dosbarthedig. Mae ganddi ben ôl O3 hunangynhaliol wedi'i ddilysu'n llawn sy'n cystadlu â LLVM O3.

Adeiladwyd Rattle gennym i'w gwneud yn bosibl adeiladu rhaglenni ymarferol, cyffredinol gyda gwarantau cywirdeb cryf a sylfaen god ymddiriedol gymharol fach. Mae dyluniad Rattle wedi'i fwriadu i ymdopi â seiliau cod mawr a deallusrwydd cynyddol modelau, lle gall modelau craffach helpu i awtomeiddio profion ar gyfer gweithrediadau mwyfwy cymhleth. Credwn, pan fydd LLMs yn ysgrifennu'r rhan fwyaf o'r cod, fod dilysu rhaglenni'n ffurfiol yn dechnoleg bwysig ar gyfer adeiladu rhaglenni cywir a diogel.

Mae'r ystorfa hon yn cynnwys sawl prif arteffact:

| Cyfeiriadur | Cynnwys |
|---|---|
| [`rattle/`](../../rattle/README.md) | Yr iaith Rattle: casglydd, rhesymeg raglen, llyfrgell safonol ac enghreifftiau |
| [`antt/`](../../antt/README.md) | AnTT, damcaniaeth fathau ddibynnol a chynorthwyydd profi ar gyfer contractau a phrofion |
| [`x86-model/`](../../x86-model/README.md) | Model ffurfiol o broseswyr x86 a phrosesau Linux yn Lean ac AnTT |

## Trosolwg

Anodir ffwythiannau Rattle â chontractau `requires` ac `ensures` a fynegir yn AnTT. Er enghraifft, nid oes gwiriad ffiniau gan yr hygyrchydd [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) hwn, gan fod pob galwr yn profi bod y mynegai o fewn ffiniau.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Mae gan Rattle semanteg ffurfiol wedi'i diffinio'n llawn dros MIR, cynrychiolaeth ganolradd y casglydd, a chodir contractau ffwythiannau yn rhwymedigaethau profi dros MIR. Yna mae'r casglydd yn gostwng MIR i ffeiliau gweithredadwy x86 Linux drwy ei bennau ôl wedi'u dilysu, ac mae'n rhaid i bob un brofi ei fod yn cadw semanteg y rhaglen ffynhonnell. Gan nad oes semanteg wedi'i diffinio eto ar gyfer yr iaith arwyneb, ymddiriedir yn y pen blaen i gasglu ffynhonnell Rattle i MIR.

Mae'r casglydd ei hun yn [ymgychwyn yn uniongyrchol o AnTT](../../rattle/README.md#bootstrapping). Rhagor yn ein [model bygythiadau](../../rattle/docs/THREAT_MODEL.md).

## Arddangosiadau

### Rattle

- [Casglydd wedi'i ddilysu](../../rattle/examples/exprc/README.md) o iaith fynegiant fach i ffeil weithredadwy x86. Dim ond dehonglydd yw ei fanyleb, ac un llinell yw'r theorem: os yw Linux yn llwytho ac yn rhedeg y beitiau y mae'n eu cynhyrchu, maent yn argraffu'r hyn y mae'r dehonglydd yn ei ddychwelyd.
- [zlib wedi'i ddilysu](../../rattle/examples/zlib/README.md) sy'n datgywasgu ffeiliau cyflawn tua 1.5x yn gyflymach na libdeflate, y llyfrgell gyflymaf heb ei dilysu yn ein meincnod rhagarweiniol. Mae tri gweithrediad yn bodloni'r un fanyleb 500 llinell, ac mae hyd yn oed cydosodiad AVX-512 mewnol wedi'i brofi.
- [Olrheiniwr pelydrau wedi'i ddilysu](../../rattle/examples/ray_tracer/README.md): wedi'i brofi o'r ffiseg dros rifau real i lawr i bwynt arnawf, SIMD ac edafedd. Profir bod ei fanyleb yn cydgyfeirio at yr hafaliad rendro, ac mae'r gweithrediad yn cystadlu ag olrheinwyr pelydrau'r diwydiant ar filiynau o siapiau (canlyniadau rhagarweiniol).

### AnTT

- [Bron y cyfan o Mathlib Lean](../../antt/mathlib/README.md) fel llyfrgell AnTT: dros 230,000 o theoremau wedi'u cyfieithu a'u gwirio.
- [Prawf Lean presennol o ragdybiaeth Riemann gyffredinoledig](../../antt/mathlib/README.md), yn seiliedig ar brawf gan Levent Alpöge a ffurfiolwyd gan Claude, wedi'i gyfieithu'n derm prawf AnTT 1.4 GB ac wedi'i wirio. Mae'r un gwiriwr sy'n dilysu eich rhaglenni Rattle yn ymestyn i fathemateg ymchwil. Sylwch nad yw'r prawf hwn wedi'i adolygu gan gymheiriaid eto.

### Model ffurfiol o brosesydd x86

- [Mae Linux yn cychwyn yn y model](../../x86-model/x86-examples/README.md), o ailosod i gragen ar bedwar prosesydd. Gall hyd yn oed gychwyn ail Linux mewn peiriant rhithwir. Mae'r model yn weithredadwy (yn Lean) ac yn ddigon cyflawn i redeg cnewyll go iawn.
- Mae [rhaglenni gofod defnyddiwr cyflawn](../../x86-model/x86-examples/README.md) fel GCC, Python, Java gyda JIT, nginx a Doom yn rhedeg. Mae hyd yn oed Lean yn rhedeg yn y model ac yn gwirio prawf am y model ei hun wrth redeg y tu mewn iddo.
- Mae cyfatebydd Lean y datganiad Rattle, [casglydd wedi'i ddilysu ar gyfer yr iaith fynegiant fach yn Lean](../../x86-model/x86-demo/README.md), yn dangos sut i brofi rhaglenni yn erbyn y model.

## Cychwyn arni

- I ysgrifennu rhaglenni yn Rattle, [adeiladwch y casglydd](../../rattle/README.md#building-from-source) a darllenwch y [canllaw](../../rattle/docs/GUIDE.md).
- I ddysgu AnTT, darllenwch y [primer](../../antt/docs/primer.md).
- I weithio gyda model AI, rhowch y [sgiliau](../../skills) iddo. Maent yn dilyn fformat Agent Skills, felly gellir eu copïo i gyfeiriadur sgiliau eich offeryn.
- I redeg ffeil ddeuaidd ar y model prosesydd x86, dilynwch ei [gyfarwyddiadau adeiladu](../../x86-model/README.md#building) a gweler y [rhaglenni arddangos](../../x86-model/x86-examples/README.md).

## Nodiadau diogelwch

Mae'r [model bygythiadau](../../rattle/docs/THREAT_MODEL.md) yn rhestru'r sylfaen ymddiried a'r bylchau hysbys. Mae [README AnTT](../../antt/README.md#trusted-base) yn disgrifio sylfaen ymddiried y gwiriwr profion.

- Mae gan AnTT a Rattle fylchau hysbys ac yn debygol o fod â rhagor. Peidiwch â defnyddio'r naill na'r llall mewn cynhyrchu.
- Ar hyn o bryd mae cadwyn offer ymgychwyn Rattle yn dibynnu ar AnTT heb ei ddilysu, sy'n dibynnu ar gadwyn offer Rust. Gan fod y ffeil weithredadwy `rattle` yn cysylltu AnTT a musl yn statig, nid yw theoremau am y casglydd Rattle yn berthnasol iddi'n fanwl.
- Mae ein profion yn gorffen mewn model o x86 a Linux na phrofwyd ei fod yn ffyddlon i'r rhai go iawn, dim ond ei brofi. Mae'n gwneud tybiaethau am yr amgylchedd nad oes dim yn eu gwirio wrth redeg. Er enghraifft, mae'n tybio nad oes gan y prosesydd na'r cnewyllyn namau, nad oes dadfygiwr wedi'i atodi, ac nad oes neb (gan gynnwys y rhaglen ei hun) yn ysgrifennu i'w chof drwy `/proc`. Gweler y [crynodeb model bygythiadau](../../rattle/docs/THREAT_MODEL.md#the-machine) a'r rhestrau llawn o dybiaethau ar gyfer [Linux](../../x86-model/x86-user/docs/CLAIM.md) a'r [prosesydd](../../x86-model/x86/docs/CLAIM.md).
- Nid yw gwirio'n amddiffyn rhag ffeiliau adeiladu gelyniaethus na storfa ffug. Peidiwch â rhannu storfa AnTT neu Bazel gyda phobl neu dasgau nad ydych yn ymddiried ynddynt.
- Nid yw Rattle yn rhoi unrhyw warant am raglen a adeiladwyd heb brofion.
- Ar gyfer mewnbwn ymddiriedol yn unig y mae'r sgriptiau yn `tools` a `tests`.

## Cwestiynau agored

- **Effeithiau**: gall contractau ddweud pa alwadau system y mae ffwythiant yn eu gwneud ac a all fynd i banig neu beidio â therfynu, ond mae gan bob honiad ei beirianwaith ei hun. A ellir eu huno yn yr iaith arwyneb gyda system effeithiau?
- **Darllenadwyedd contractau**: sut i wneud contractau'n ddealladwy i ddarllenwyr nad ydynt yn gwybod AnTT? A sut i ddylunio "pwll llwyddiant" ar gyfer mabwysiadu dulliau ffurfiol?
- **Profi rhyddid rhag erthylu gyda gorlif stack a heap**: mae semanteg Rattle yn modelu gorlif stack a heap ond nid yw'n darparu modd i'w diystyru eto. Sut olwg ddylai fod ar ffiniau adnoddau mewn contractau a sut i'w trosglwyddo i ben ôl sy'n optimeiddio?
- **Profi bywiogrwydd ac amser cyson**: gallwn brofi terfynu ond ni allwn ddangos bywiogrwydd na phriodweddau diogelwch sy'n ymwneud ag amseru a sianeli ochr.
- **Profi FFI**: mae galwadau i C yn cymryd y contract datganedig yn acsiom, ac nid oes theorem yn cwmpasu'r ffeil weithredadwy a geir. A oes ffordd ysgafn o gysylltu theoremau ar draws ieithoedd?
- **Rattle ar gyfer datblygu cnewyll**: mae Rattle yn addas iawn ar gyfer datblygu cnewyll y gellir ymddiried ynddynt ond mae angen targed annibynnol, model o'r caledwedd a bonion cydosod nad ydynt yn dilyn y confensiwn galw.
- **Mwy o dargedau**: sut dylid profi crates llyfrgell dros sawl pensaernïaeth a system weithredu? Ar hyn o bryd dim ond x86-64 Linux heb glibc a gefnogwn.
- **Ehangu dilysu**: ar hyn o bryd mae Rattle yn dilysu un broses gofod defnyddiwr Linux. Sut i ehangu i theoremau am systemau dosbarthedig mawr?
- **Mabwysiadu graddol**: sut i hwyluso mabwysiadu Rattle yn raddol mewn graff crates Rust presennol, ac o ecosystemau eraill fel JavaScript, JVM a .NET?
- **Rheoli cadwyn offer a phecynnau**: ar hyn o bryd mae Rattle yn tybio strwythur tebyg i monorepo a reolir gan Bazel, ac nid oes ganddi gofrestrfa becynnau.

## Cydnabyddiaethau

Mae Rattle yn adeiladu ar ddegawdau o waith gan y gymuned ieithoedd rhaglennu. Rydym yn fwyaf dyledus i:

- **Rust**: mae cystrawen, system fathau, MIR a llyfrgell safonol Rattle yn dilyn Rust, ac mae ein gwiriwr benthyg yn dilyn Polonius. Daw ein dyluniad pinio o ysgrifau withoutboats, yn enwedig Pinned Places (withoutboats, 2024).
- **RustBelt a'i olynwyr**: mae ein rhesymeg raglen wedi'i hadeiladu ar Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) a'i barhad (Gäher et al., OOPSLA 2026), a Nola (Matsushita et al., PLDI 2025).
- **Semanteg**: mae ein semanteg MIR yn tynnu ar MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) a VIP (Lepigre et al., POPL 2022).
- **Terfynu a rhyddid rhag clo marwol**: dilynwn Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) a Ghost Signals (Reinhard et al., CAV 2021).
- **Casglu wedi'i ddilysu**: mae profion ein pen ôl yn dilyn y papurau am CompCert (Leroy, CACM 2009) a Concurrent CompCert (Cuellar et al., Princeton TR 2020), a Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Casglwyr ac amseroedd rhedeg**: mabwysiadwyd gennym ddull generics Swift, llawer o optimeiddiadau LLVM, dyluniad casglydd data-ganolog Zig a dyluniad dyrannwr Mimalloc (Leijen et al., APLAS 2019).
- **Damcaniaeth fathau**: mae AnTT yn gweithredu damcaniaeth fathau giwbig Gartesaidd (Angiuli et al., MSCS 2021) gyda mathau anwythol uwch (Cavallo et al., POPL 2019). Mae wedi'i adeiladu ar cooltt, redtt, Agda a cctt a smalltt gan András Kovács, ac mae ei lyfrgelloedd yn dilyn Lean a Mathlib.
- **Modelu prosesydd a chof**: gweithredwn semanteg weithredol anbenderfyniaethol safonol sy'n disgrifio proseswyr x86. Mae semanteg y cyfarwyddiadau'n seiliedig ar lawlyfrau Intel ac AMD, ac ar synthesis o ddata arbrofol a arsylwyd megis Stratified Synthesis (Heule et al., PLDI 2016). Gweithredwn y model cof x86-TSO (Sewell et al., CACM 2010).

Am y rhestrau llawn gweler [gwaith cysylltiedig Rattle](../../rattle/RELATED_WORK.md), [cyfeiriadau AnTT](../../antt/docs/sources.md) a'r [notice](../../NOTICE).

## Diolch

Diolch i [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) a [Latchkey](https://latchkey.dev) am gefnogi Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Trwydded

Copyright 2026 Anthropic PBC

Oni bai bod `NOTICE` neu drwydded ffeil neu gyfeiriadur yn dweud fel arall, mae'r cod dan yr [Apache License 2.0](../../LICENSE). Mae [`NOTICE`](../../NOTICE) yn rhestru'r hysbysiadau ar gyfer gwaith pobl eraill.
