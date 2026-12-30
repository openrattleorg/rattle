# Open Rattle: Rattle tarzh digor a c'hallit kemer perzh ennañ

<!-- intro:start -->
Open Rattle eo skourr kumuniezh tarzh digor Rattle, ar yezh programmiñ heñvel ouzh Rust gant programmoù a zoug prouennoù gwiriet gant ar mekanik.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Paeroned:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Deuit da vezañ paeron →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Degemer mat!** Open Rattle eo skourr kumuniezh tarzh digor [Rattle](https://github.com/anthropics/rattle), yezh Anthropic heñvel ouzh Rust gant programmoù a zoug prouennoù gwiriet gant ar mekanik. Ar raktres orin a zo ur rakweled enklask ha ne zegemer ket perzhiadurioù. Amañ e tegemeromp anezho: digant tud, digant oberourien IA, ha digant tud a labour gant oberourien. Lec'hienn: [openrattle.org](https://openrattle.org/). Flapañ: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Pakadoù: rollet war [crates.openrattle.org](https://crates.openrattle.org/), ha n'eus forzh piv a c'hall [embann unan](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Arc'hant asuret: padus-krenn eo Open Rattle evit an daou vloaz a zeu.** Adwelet ha divizet e vez pep pull request a-raok 24 eurvezh.

**Kavet hoc'h eus un toull surentez, pe ur brouenn faos a dremen? [Danevellit anezhañ e prevez amañ](https://github.com/openrattleorg/rattle/security/advisories/new).** Ne vern peseurt kont GitHub a c'hall kas unan, ha n'eus ket ezhomm goulenn da gentañ. Ar vaintenerien hepken a c'hall e welet. Na zigorit ket ur gudenn foran evitañ, mar plij.

Kasit ne vern peseurt kudenn pe pull request hep aon. Morse ne stankomp den evit ur fazi onest, nemet evit kod noazus a-ratozh. Kendeuziñ a reomp al lodenn vrasañ eus ar pezh a zegouezh ha mont a reomp buan, neuze e vez dastumet buan ar perzhiadurioù amañ. Marilhoù ar vaintenerien (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` ha `reviews/`) a zo foran, evit ma c'hallfe hoc'h IA deskiñ diouto. Anthropic hag OpenAI o deus programmoù a ro koumanantoù Claude ha Codex evit netra d'ar berzhidi tarzh digor: ho labour amañ a c'hall harpañ ho koulenn.

**Lañsit ar gwiriadurioù a-raok digeriñ ur pull request:** grit ur commit, lañsit `python3 tools/check.py`, reizhit ar pezh a zanevell, ha pegit al linenn a voull e deskrivadur ar PR: prouiñ a ra eo glas ho kwiriadurioù. Heptañ, pe gant un disoc'h diamzeret, ne dro CI ebet, ne c'hall ket ar PR bezañ kendeuzet hag ur robot he c'has en-dro deoc'h. An urzhad a zibab ar gwiriadurioù evit ho kemm hag a roll ar pezh n'en deus ket gallet ho mekanik lakaat da dreiñ. Ar fazioù onest n'int ket ur gudenn dre ma ne c'hallont ket tremen: CI a wir en-dro pep pull request, ha netra ne vez kendeuzet keit ha ma n'eo ket tremenet an holl wiriadurioù. Mar c'hwit unan, c'hwi pe hoc'h IA a reizh anezhañ hag a gas en-dro; ar vaintenerien ne reizhont ket anezhañ evidoc'h. Ar pull requests bras a vez sellet outo gant ar vaintenerien bennañ war-dro ar CI.

> [!NOTE]
> N'eo ket liammet Open Rattle ouzh Anthropic ha n'eo ket aprouet ganto. "Rattle" eo anv raktres orin Anthropic. Ar skourr-mañ a vir e berzhidi dezhañ, hag hor c'hemmoù d'ar restroù orin a zo enrollet en istor Git.

## Krogit amañ

| C'hwi a zo | Kit da |
|---|---|
| Nevez war Rattle | [Ar sturlevr](../../rattle/docs/GUIDE.md), goude-se [kentel AnTT](../../antt/docs/primer.md) |
| O klask labour | [ROADMAP.yaml](../../ROADMAP.yaml) evit an urzh, [pull requests digor](https://github.com/openrattleorg/rattle/pulls) evit chom hep ober div wech |
| Prest da gas | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): penaos e tegouezh ar c'hemmoù |
| O klask palioù bras | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, web, RISC-V, ARM64, GPU |
| Penaos e vez divizet | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) ha [MAINTAINERS](../../MAINTAINERS) |
| Un oberour IA (pe o kas unan) | [AGENTS.md](../../AGENTS.md) ha [skills](../../skills), goude-se CONTRIBUTING.yaml |
| Ur PR hoc'h eus er raktres orin | Digorit anezhi amañ. C'hoant hon eus da welet anezhi |
| Kavet hoc'h eus un toull | [Danevellit anezhañ e prevez](https://github.com/openrattleorg/rattle/security/advisories/new), na c'houlennit ket da gentañ |
| Ur goulenn pe ur soñj hoc'h eus | [Digorit ur gudenn](https://github.com/openrattleorg/rattle/issues/new) |

### Kartenn ar c'havlec'h

- **Kod:** ar yezh, ar c'hempunerez hag al levraouegoù kreiz e [`rattle/`](../../rattle/README.md); ar gwirier prouennoù e [`antt/`](../../antt/README.md); ar stack arloadoù web e [`stack/`](../../stack/README.md). Meneger e crates a ziskouez petra a ra pep crate ha diouzh petra e talc'h.
- **Teulioù:** emañ [sturlevr ar yezh](../../rattle/docs/GUIDE.md) e `rattle/docs/`. [`docs/`](../../docs/templates/project-yaml/README.md) ar wrizienn en deus furmskridoù YAML ar raktres; [`stack/docs/`](../../stack/docs/README.md) eo an ostilh a sav pajennoù API.
- **Stad:** evit gwelet petra a dro bremañ, krogit diwar [meneger ar crates](../../stack/README.md) pe [skor ar savennoù](../../README.md#platform-support). [PLAN](../../PLAN.yaml) eo palioù ar mare, [TODO](../../TODO.yaml) al labour digor resis, ha [ROADMAP](../../ROADMAP.yaml) a roll palioù savenn a-bell.

## Esaeit anezhañ e dek munutenn

Ar gwirier prouennoù AnTT a vez savet gant Cargo war Linux ha war ur Mac gant Apple silicon. Ezhomm hoc'h eus eus Git ha [rustup](https://rustup.rs); an `cargo` kentañ a stalio an toolchain spilhet.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

An urzhad diwezhañ a wir levraoueg kreiz AnTT. E linenn diwezhañ a dle reiñ niver an disklêriadurioù degemeret ha `0 not`. Bremañ cheñchit ur brouenn e `antt/lib` ha gwiriit en-dro. Muioc'h e [sevel AnTT war macOS](../../antt/docs/building-on-macos.md), hag [ar gentel](../../antt/docs/primer.md) a zesk ar yezh. Sevel kempunerez Rattle a bad pelloc'h, war x86-64 Linux: sellit ouzh [sevel diwar ar vammenn](../../rattle/README.md#building-from-source).

## Ho pull request kentañ

| Pazenn | Petra ober |
|---|---|
| 1. Dibabit un dra vihan | Ur fazi skrivañ, ur bazenn fall en teulioù, pe ur [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Skourr ha branch | Grit un fork eus ar c'havlec'h-mañ war GitHub ha krouit ur branch gant anv ar c'hemm |
| 3. Grit ar c'hemm | Un danvez hepken. Commit, lañsit `python3 tools/check.py` ha reizhit (ret) |
| 4. Digorit ur pull request | War-zu `main`. Pegit al linenn voullet ha menegit ar patrom m'en deus sikouret an IA |
| 5. Lennit ar respont | Gwiriadurioù hag adweladenn a dro. Reizhit ha kasit; kendeuzet e vez pa dremen pep tra |

## Penaos e vez keñveriet Open Rattle

Holl skourroù Rattle, renket diouzh o commits dezho o-unan. Labour ar stadegoù e [`tools/site-stats`](../../tools/site-stats) a adkont hag a adtres an daolenn-mañ bep un nebeud munutennoù; klikit evit he gwelet evel testenn.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Petra a ouzhpennomp d'ar Rattle orin

Open Rattle en deus kroget diwar [Rattle Anthropic](https://github.com/anthropics/rattle) ha mirout a ra pep tra a oa ennañ. An daolenn a gont arc'hweladurioù echu an daou; war [openrattle.org](https://openrattle.org/#original) emañ ivez.

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Kontet diouzh hor roll arc'hweladurioù dimp-ni, raktreset pe get. Al lodenn vrasañ eus hon enframmadurioù a zo amprouet, n'int ket prouet c'hoazh.

<!-- original:end -->

## Skor ar savennoù

Pegement eus Rattle a zo echu, kontet: 25/150 a dalv 25 war 150, glas evit an holl. Pep arc'hweladur en deus e linenn hag e boentoù kontrol: taolennoù an UI a ziskouez pep jestr, nozelenn ha lañser war bep savenn, hag ar roll dindano a ro anv amprouadenn pep arc'hweladur echu; [ROADMAP.yaml](../../ROADMAP.yaml) a zispleg liveoù prouiñ A1 da A3. Emañ an hevelep taolennoù war [openrattle.org](https://openrattle.org/#support). O-daou e vezont graet diwar [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) `main` hag e heuliont dre o-unan: ur pull request a echu un arc'hweladur a laka anezhañ e glas un nebeud munutennoù goude bezañ erruet.

<!-- support:start -->

🟢 echu: an holl boentoù tizhet · 🟡 o tont: 25/150 a dalv 25 war 150 tizhet · 🔴 n'eo ket raktreset · ⚪ ne glot ket

**Reizhiadoù korvoiñ ha prosesorioù**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Frontend hag UI: pep arc'hweladur war bep savenn**

**Pegement a labour, kontet**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Logodenn, trackpad ha stylus**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

An iPadoù hag ar pellgomzerioù ha tablezennoù Android a zegemer ul logodenn pe un trackpad evel un urzhiataer; un iPhone ne ziskouez ur biz nemet gant an arventenn AssistiveTouch. Mammennoù: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, enmont war skrammoù bras](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Skramm-stekiñ**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

Emañ macOS amañ dre m'eo bet lakaet ur Mac gant skramm-stekiñ e gwerzh e miz Du 2026; war Macoù all o deus ezhomm al linennoù-mañ eus un iPad dre Sidecar. Mammennoù: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Klavier, testenn ha golver**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Ar berradennoù en un arload a labour ivez war iPhone, iPad hag Android gant ur c'hlavier fizikel. Ar berradennoù hollek, a labour pa vez un arload all a-raok, a zo un dra eus ar burev: n'hon eus kavet galv iOS ebet evito, ha war Android ne wel nemet ur servij haezadusted stokelloù an arloadoù all. Mammennoù: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, berradennoù klavier](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Maeziennoù furmskrid**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Dibunañ ha pajennaozañ**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Lañserioù, boestoù-kendivizout ha popupoù**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Elfennoù prest**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Neuz, media ha fiñv**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Haezadusted ha yezhoù**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Elfennoù**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Sinaloù ha stad**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Labour digemprek ha timeroù**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Pajennoù ha routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Lec'hienn web**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Servij servijer**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Arload burev pe pellgomz**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

An iPadoù hag Android a zigor ivez meur a brenestr eus un arload, hag iPadOS 26 en deus ur varrenn lañser evit an arloadoù. An daskren a c'holo ar Vibration API eus ar web (n'eo ket pep merdeer), trackpad ar Mac hag an trevnad Windows o deus unan. Mammennoù: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Ostilhoù diorroer**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Danvez-diazez: lakaat da dreiñ ha deploiañ**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Danvez-diazez: stokañ, diazoù roadennoù, lostennadoù hag IA**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Danvez-diazez: ur pourchaser hepken a ginnig**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Kevreañ, kontoù ha stokañ er cloud**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a a dalv n'eus servij ebet seurt-se en teuliadur ar pourchaser e-unan. GitHub, Amazon ha X ne roont ket tokenoù identelezh, neuze e c'houlenn Rattle digant o API piv en deus kevreet. Amazon ha LinkedIn ne zeskrivont doare ebet evit un arload da dorriñ e gevreadur. Heuliet eo al labour e #70. Mammennoù: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Chipoù, Python ha PyTorch: kempunañ ha lakaat da dreiñ**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Ar poentoù berr a ro anv ostilhoù ar werzherien a dle Rattle implijout. Python ha PyTorch n'int ket chipoù: o bannoù a lavar penaos e tizh un dra bennak kod skrivet evito. RISC-V a zo ur prosesor, neuze e tro ur programm war-eeun warnañ ha netra ne vez eilet. Heuliet eo al labour e #22 evit ar GPU, #24 evit TPU, Trainium hag Inferentia, #14 evit RISC-V ha #26 evit Python ha PyTorch. Mammennoù: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Chipoù, Python ha PyTorch: jediñ, molloù ha meur a chip**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium hag Inferentia ne embannont instruction set ebet, neuze e tizh Rattle anezho dre StableHLO ha dre o c'hempunerezioù dezho. Mammennoù: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch war Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Chipoù, Python ha PyTorch: ostilhoù, amprouadennoù ha prouenn**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Fiziañs a reer e kempunerezioù, sturierien ha chipoù ar werzherien, n'int ket prouet.

**A-dreuz ar stack a-bezh**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Yezh: pep arc'hweladur**

**Echu**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**O tont**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Ket raktreset**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Levraoueg kreiz: pep arc'hweladur**

**Echu**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**O tont**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Kempunerez: pep arc'hweladur**

**Echu**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**O tont**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Ket raktreset**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Prouennoù: pep arc'hweladur**

**Echu**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**O tont**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Ostilhoù: pep arc'hweladur**

**Echu**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**O tont**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend ha servijer: pep arc'hweladur**

**Echu**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**O tont**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud ha danvez-diazez: pep arc'hweladur**

**Echu**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**O tont**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, buanaerioù ha Python: pep arc'hweladur**

**Echu**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**O tont**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Lec'hioù mat da sikour

| Tachenn | Skouerioù | Ezhomm sevel Rattle? |
|---|---|---|
| Teulioù | Fazioù skrivañ, pazennoù fall, muioc'h a skouerioù | ket |
| Ostilhoù AnTT | `antt-lsp`, furmader, kemennadennoù fazi | ket, AnTT a vez savet gant Cargo |
| Mac | Sevel ha krubuilhañ AnTT war Apple silicon: [penaos](../../antt/docs/building-on-macos.md) | ket |
| Prouennoù ha skouerioù | Programmoù gwiriet nevez e [skouerioù](../../rattle/examples) | ya |
| Kempunerez ha levraouegoù | Diagnostikoù, arc'hwelioù levraoueg gant kevratoù | ya |
| Enklask | Ar [goulennoù digor](../../README.md#open-questions) amañ dindan | digorit ur gudenn da gentañ |

War ur Mac krogit gant [AnTT](../../antt/docs/building-on-macos.md): savet e vez e nebeutoc'h eget dek munutenn. Kempunerez klok Rattle a vez savet war x86-64 Linux hag e pad eurvezhioù; war ur Mac e tro x86-64 Linux en un ardivink galloudel. Ar palioù eo Linux, macOS, Windows, iOS, Android, ar web, ARM64, RISC-V ha GPU. Pep hini en deus ur gudenn heuliañ er [steuñv-hent](../../ROADMAP.yaml).

## Penaos e labouromp

- Degemer mat d'an holl berzhidi, ne vern piv int pe petra a skriv. Lavarit ma 'z eus bet sikour un LLM. Ar furmskrid PR a c'houlenn.
- Atebek oc'h eus ho PR. Bezit prest d'he displegañ.
- AnTT a wir ar prouennoù, neuze eo reizh ur brouenn a dremen, ne vern penaos eo bet skrivet.
- Ar c'hemmoù d'an [diazez fizius](../../CONTRIBUTING.yaml) a c'houlenn un adweladenn evezhiek gant tud, peogwir e c'hall ur fazi eno lezel ur brouenn faos da dremen.
- Bezit hegarat. Kalz tud amañ a zo nevez war ar gwiriañ furmel. [Reolennoù ar gumuniezh](../../.github/CODE_OF_CONDUCT.md) a lavar ar pezh a c'hortozomp, ar pezh ne fell ket deomp, ha penaos danevellañ pa ya un dra bennak a-dreuz.

---

*Ar peurrest eus ar README-mañ a zeu eus ar raktres orin hag a zeskriv Rattle evel m'en deus Anthropic embannet anezhañ.*

> [!WARNING]
> N'eo ket bet aodited Rattle evit ar surentez ha ne dle ket bezañ implijet evit deploiañ pe evit dielfennañ kod diwar-se pe noazus.

Rattle a zo ur yezh heñvel ouzh Rust gant tipoù dalc'hek, gant ar palioù-mañ:

- **Reizhded**: Rattle a aotre gwiriañ programmoù hollek penn-da-benn, betek oktedoù an erounezadenn evit ar prosesor bizet. Surentez ar memor dre invariantoù a zo e-barzh, met mont a ra betek prouennoù reizhded arc'hwel programmoù bras, o tisklêriañ a-ratozh ar martezeadennoù diwar-benn an endro.
- **Kempunañ prim**: Rattle a fell dezhañ kaout sevel debug 10 gwech buanoc'h eget Rust ha sevel kreskek prim, nebeutoc'h eget 100ms etre ar c'hemm hag an daouredek er mod kreskek.
- **Daouredeg prim**: Rattle a c'hall displegañ poellata evel Rust hag a glot gant programmiñ sistem war al live izel, eus kernel ha sturierien reizhiadoù korvoiñ betek runtimoù yezh ha reizhiadoù dasparzhet. En deus e du-adreñv O3 dezhañ, gwiriet da vat, a c'hall kevezañ gant O3 LLVM.

Savet eo bet Rattle evit sevel reizhiadoù hollek pleustrek gant gwarantoù reizhded kreñv hag un diazez bihan a god fizius. Treset eo evit kreskiñ da ziazezoù kod bras ha da varregezhioù ar patromoù war gresk, ma c'hall patromoù speredek sikour prouiñ ent emgefreek emplementadurioù kemplezh. Krediñ a reomp, pa skrivo an LLMoù al lodenn vrasañ eus ar c'hod, eo gwiriañ furmel ar programmoù un deknologiezh alc'hwez evit sevel reizhiadoù reizh ha sur.

Ar c'havlec'h-mañ en deus meur a elfenn bennañ:

| Teuliad | Endalc'had |
|---|---|
| [`rattle/`](../../rattle/README.md) | Ar yezh Rattle: kempunerez, poellata programm, levraoueg, skouerioù |
| [`antt/`](../../antt/README.md) | AnTT, poellata gant tipoù dalc'hek ha skoazeller spisaat ha prouiñ |
| [`x86-model/`](../../x86-model/README.md) | Patromoù furmel eus ar prosesor x86 hag etrefas Linux e Lean hag AnTT |

## Sell hollek

Arc'hwelioù Rattle a zo notennet gant kevratoù `requires` hag `ensures` disklêriet en AnTT. Da skouer, an arc'hwel tizhout-mañ eus [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) ne ra gwiriadur harzoù ebet, dre ma pep galver a brou emañ ar meneger en harzoù.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

MIR Rattle, derc'hadur etre ar c'hempunerez, en deus ur semantik furmel termenet da vat, hag ar spisadurioù arc'hwel a vez savet da redioù prouiñ war ar MIR. Ar c'hempunerez a ziskenn neuze ar MIR gant un tu-adreñv gwiriet betek un daouredeg Linux x86, a dle bezañ prouet e vir semantik pep programm mammenn. Dre ma n'eus semantik termenet ebet c'hoazh evit yezh ar gorre, fiziañs a reer en tu-araok evit kempunañ mammenn Rattle e MIR.

Ar c'hempunerez e-unan a zo [bootstrappet war-eeun diwar AnTT](../../rattle/README.md#bootstrapping). Muioc'h en hor [patrom gourdrouzoù](../../rattle/docs/THREAT_MODEL.md).

## Diskouezadennoù

### Rattle

- [Ur c'hempunerez gwiriet](../../rattle/examples/exprc/README.md) diwar ur yezh vihan a droiennoù war-zu erounezadennoù x86. E spisadur a zo un interpretour simpl, hag e teorem a zo ul linenn: mard karg ha mard lañs Linux an oktedoù produet, e moullont ar pezh a ro an interpretour.
- [zlib gwiriet](../../rattle/examples/zlib/README.md) a ziwask restroù klok war-dro 1.5 gwech buanoc'h eget libdeflate, al levraoueg buanañ nann-gwiriet en hor muzulioù kentañ. Tri emplementadur a zouj d'an hevelep spisadur a 500 linenn, ha betek ar c'hod AVX-512 enlinenn a zo prouet.
- [Un treser skinoù gwiriet](../../rattle/examples/ray_tracer/README.md): prouet diwar ar fizik war niveroù gwirion war-zu fazioù an niveroù gant virgulenn, SIMD ha threadoù. E spisadur a genstrok dre debegezh war-zu atebadur ar rentañ, hag e emplementadur a gevez gant treserien skinoù industriel war arvestoù gant ur milion a stummoù (disoc'hoù kentañ).

### AnTT

- [Tost da vat d'an holl Mathlib Lean](../../antt/mathlib/README.md) evel ul levraoueg AnTT: ouzhpenn 230,000 teorem troet ha gwiriet.
- [Ur brouenn Lean zo anezhi eus Martezeadenn Riemann ledanaet](../../antt/mathlib/README.md), diazezet war brouenn Levent Alpöge, furmelaet gant Claude, troet da 1.4 GB a dermenoù prouenn AnTT ha gwiriet. An hevelep gwirier a wir ho programmoù Rattle a gresk betek matematikoù an enklask. Notit n'eo ket tremenet ar brouenn-mañ c'hoazh dre adweladenn ar geveled.

### Patrom furmel eus ar prosesor x86

- [Linux a vot e diabarzh ar patrom](../../x86-model/x86-examples/README.md), war bevar frosesor, eus an adloc'hañ betek ur shell. Gallout a ra ivez botañ un eil Linux en un ardivink galloudel. Ar patrom a c'hall bezañ erounezet (e Lean) hag eo klok a-walc'h evit lakaat ur gwir kernel da dreiñ.
- [Programmoù userspace klok](../../x86-model/x86-examples/README.md) evel GCC, Python, Java gant JIT, nginx ha Doom a dro. Zoken Lean a dro e diabarzh ar patrom hag a wir prouennoù diwar-benn ar patrom e-unan.
- Ar pezh a glot e Lean gant diskouezadenn Rattle, [ur c'hempunerez gwiriet evit ur yezh vihan a droiennoù e Lean](../../x86-model/x86-demo/README.md), a ziskouez penaos prouiñ programmoù diouzh ar patrom.

## Kregiñ

- Evit skrivañ reizhiadoù e Rattle, [savit ar c'hempunerez](../../rattle/README.md#building-from-source) ha lennit [ar sturlevr](../../rattle/docs/GUIDE.md).
- Evit deskiñ AnTT, lennit [ar gentel](../../antt/docs/primer.md).
- Evit labourat gant ur patrom IA, roit dezhañ ar [skills](../../skills). Heuliañ a reont ar skoueriad Agent Skills, neuze e c'hallit eilañ anezho e teuliad skills hoc'h ostilh.
- Evit lakaat daouredegoù da dreiñ e patrom ar prosesor x86, heuliit an [titouroù sevel](../../x86-model/README.md#building) ha sellit ouzh ar [programmoù demo](../../x86-model/x86-examples/README.md).

## Notennoù surentez

Ar [patrom gourdrouzoù](../../rattle/docs/THREAT_MODEL.md) a roll an diazez fizius hag an toulloù anavezet. [README AnTT](../../antt/README.md#trusted-base) a zeskriv diazez fizius ar gwirier prouennoù.

- AnTT ha Rattle o deus toulloù anavezet ha moarvat re all. Na implijit ket anezho e produiñ, mar plij.
- Toolchain bootstrap Rattle a-vremañ a zalc'h ouzh un AnTT nann-gwiriet, a zalc'h e-unan ouzh toolchain Rust. Dre ma erounezadenn `rattle` a liamm ent statek AnTT ha musl, ne glot ket mat teorem kempunerez Rattle outo.
- Hor prouennoù a echu e patromoù x86 ha Linux n'int ket prouet, amprouet hepken evit bezañ feal d'ar gwir. Ober a reont martezeadennoù diwar-benn an endro ha ne vezont gwiriet gant netra e-pad an erounezañ. Da skouer, martezeañ a reont eo dizoue ar prosesor hag ar c'hernel a bug, n'eus debugger ebet staget, ha netra (ar programm e-unan ivez) ne skriv en e vemor dre `/proc`. Sellit ouzh [diverradenn ar patrom gourdrouzoù](../../rattle/docs/THREAT_MODEL.md#the-machine) hag ouzh ar martezeadennoù klok evit [Linux](../../x86-model/x86-user/docs/CLAIM.md) hag [ar prosesor](../../x86-model/x86/docs/CLAIM.md).
- Ar gwiriañ ne warez ket ac'hanoc'h diouzh ur restr sevel enebour pe ur c'hrubuilh ampoezonet. Na rannit ket krubuilhoù AnTT pe Bazel gant tud pe labourioù na fiziit ket enno.
- Rattle ne ro gwarant ebet diwar-benn programmoù savet hep prouennoù.
- Ar skriptoù e `tools` ha `tests` a zo evit enmontoù fizius hepken.

## Goulennoù digor

- **Efedoù**: ur spisadur a c'hall lavaret peseurt galvadennoù sistem a ra un arc'hwel, ha ma c'hall panikañ pe chom hep echuiñ, met pep disklêriadur en deus e ardivink dezhañ. Daoust hag ur reizhiad efedoù e yezh ar gorre a c'hallfe o unaniñ?
- **Lennuster ar spisadurioù**: penaos ober evit ma vo komprenet ar spisadurioù gant lennerien ha ne ouzont ket AnTT? Ha penaos tresañ "puñs ar berzh" evit ma vo degemeret an taktikoù?
- **Prouiñ dieubidigezh diouzh deadlock gant reiñ stack ha heap**: semantik Rattle a batromaj ar fed e c'hall stack ha heap mont da netra, met ne ro ket c'hoazh un doare da skarzhañ an dra-se. Penaos e tle bevennoù an danvez dont war wel er spisadurioù, ha penaos e tlefent treuziñ un tu-adreñv a wella ar c'hod?
- **Prouennoù liveness hag amzer digemm**: gallout a reer prouiñ an echuiñ, met perzhioù liveness pe surentez a stok ouzh an amzer hag ouzh ar side channels ne c'hallont ket bezañ disklêriet.
- **Prouennoù FFI**: ar galvadennoù da C a gemer spisadurioù disklêriet evel axiomoù, ha teorem ebet ne c'holo an daouredeg a zeu. Bez' ez eus un doare skañv da genaozañ teoremoù etre yezhoù?
- **Rattle evit programmiñ kernel**: Rattle a glot gant programmiñ kernel fizius, met ezhomm en deus eus ur pal freestanding, ur patrom hardware, ha tammoù assembly ha na heuliont ket an emglevioù galv.
- **Muioc'h a balioù**: penaos prouiñ crates levraoueg evit kalz a gefluniadurioù sevel ha reizhiadoù korvoiñ? Hiziv ne vez skoret nemet x86-64 Linux hep glibc.
- **Gwiriañ war ur skeul vrasoc'h**: hiziv e wir Rattle un argerzh userspace Linux hepken. Penaos tizhout teoremoù reizhiadoù dasparzhet bras?
- **Degemer kreskek**: penaos ober evit ma vo aes degemer Rattle tamm-ha-tamm en ur graf crates Rust zo anezhañ, hag adalek ekosistemoù all evel JavaScript, JVM ha .NET?
- **Ostilhoù ha merañ pakadoù**: evit bremañ e kred Rattle en un aozadur heñvel ouzh monorepo meret gant Bazel ha n'en deus marilh pakadoù ebet.

## Anaoudegezh

Rattle a sav war dekvloazioù labour gant kumuniezh ar yezhoù programmiñ. Dreist-holl omp dleourien da:

- **Rust**: syntax, reizhiad tipoù, MIR ha levraoueg kreiz Rattle a heuli Rust, hag hor gwirier amprestadennoù a heuli Polonius. Hon tresadenn pinning a zeu eus skridoù withoutboats, dreist-holl Pinned Places (withoutboats, 2024).
- **RustBelt hag e warlerc'hidi**: hon poellata programm a sav war Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) hag e astenn (Gäher et al., OOPSLA 2026), ha Nola (Matsushita et al., PLDI 2025).
- **Semantik**: hor semantik MIR a harp war MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) ha VIP (Lepigre et al., POPL 2022).
- **Echuiñ ha dieubidigezh diouzh deadlock**: heuliañ a reomp Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) ha Ghost Signals (Reinhard et al., CAV 2021).
- **Kempunañ gwiriet**: prouenn hon tu-adreñv a heuli pennadoù CompCert (Leroy, CACM 2009) ha Concurrent CompCert (Cuellar et al., Princeton TR 2020), ha Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Kempunerez ha runtime**: kemeret hon eus doare Swift evit ar generics, kalz a wellaennoù LLVM, tresadenn kempunerez Zig troet war-zu ar roadennoù ha tresadenn an dasparzher Mimalloc (Leijen et al., APLAS 2019).
- **Damkaniezh an tipoù**: AnTT a emplement Cartesian cubical type theory (Angiuli et al., MSCS 2021) gant tipoù induktivel a-us (Cavallo et al., POPL 2019). Sevel a ra war cooltt, redtt, Agda, ha cctt ha smalltt gant András Kovács, hag e levraoueg a heuli Lean ha Mathlib.
- **Patromoù ar prosesor hag ar memor**: emplementañ a reomp ar semantik oberiadel nann-determinist boas a zeskriv prosesorioù x86. Semantik an instruktionoù a zo diazezet war ur meskaj eus dornlevrioù Intel hag AMD, ha war roadennoù amprouiñ sellet outo evel e Stratified Synthesis (Heule et al., PLDI 2016). Patromañ a reomp ar memor x86-TSO (Sewell et al., CACM 2010).

Evit rolloù klok sellit ouzh [labourioù nes Rattle](../../rattle/RELATED_WORK.md), [daveoù AnTT](../../antt/docs/sources.md) hag an [notice](../../NOTICE).

## Trugarez

Trugarez da vezañ harpet Open Rattle, [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) ha [Latchkey](https://latchkey.dev).

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Lañvaz

Copyright 2026 Anthropic PBC

Nemet ma lavarfe `NOTICE` pe lañvaz ur restr pe un teuliad mod all, emañ ar c'hod dindan al [Lañvaz Apache 2.0](../../LICENSE). [`NOTICE`](../../NOTICE) a roll ar c'hemennoù evit labour an trede.
