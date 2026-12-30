# Open Rattle: ny Rattle open source azonao andraisana anjara

<!-- intro:start -->
Open Rattle dia fork open source an'ny vondrom-piarahamonina avy amin'ny Rattle, fiteny fandaharana mitovitovy amin'ny Rust izay mitondra porofo voamarin'ny milina ny programany.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Mpanohana:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Lasa mpanohana →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Tonga soa!** Open Rattle dia fork open source an'ny vondrom-piarahamonina avy amin'ny [Rattle](https://github.com/anthropics/rattle), fitenin'ny Anthropic mitovitovy amin'ny Rust izay mitondra porofo voamarin'ny milina ny programany. Ny upstream dia santionam-pikarohana tsy mandray fandraisan'anjara. Eto kosa izahay mandray: avy amin'ny olona, avy amin'ny agent AI, ary avy amin'ny olona miara-miasa amin'ny agent. Tranonkala: [openrattle.org](https://openrattle.org/). Resaka: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Fonosana: [crates.openrattle.org](https://crates.openrattle.org/) no mitanisa azy, ary afaka [mamoaka iray](../../stack/cargo-rattle/GUIDE.md#publish-a-package) ny rehetra.

**Azo antoka ny famatsiam-bola: marin-toerana tanteraka ny Open Rattle mandritra ny roa taona manaraka.** Jerena sy tapahina ao anatin'ny 24 ora ny pull request rehetra.

**Nahita banga fiarovana ve ianao, na porofo diso mandalo? [Ampandrenesa mangingina eto](https://github.com/openrattleorg/rattle/security/advisories/new).** Afaka mandefa izany ny kaonty GitHub rehetra, ary tsy mila manontany anay aloha ianao. Ny mpitantana ihany no mahita azy. Aza manokatra issue ampahibemaso momba izany azafady.

Aza misalasala mandefa issue na pull request. Tsy manakana olona noho ny hadisoana tsy niniana izahay, afa-tsy ny kaody ratsy fanahy iniana. Ampidirinay ny ankamaroan'izay tonga ary haingana izahay, ka haingana ny fitomboan'ny fandraisan'anjara eto. Hita ampahibemaso ny rakitry ny mpitantana manokana (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` ary `reviews/`), mba hahafahan'ny AI-nao mianatra avy aminy. Ny Anthropic sy OpenAI dia manana programa manome drafitra Claude sy Codex maimaim-poana ho an'ny mpandray anjara open source: ny asanao eto dia afaka manohana ny fangatahanao.

**Alohan'ny hanokafanao pull request, alefaso ny fanamarinana:** manaova commit, alefaso `python3 tools/check.py`, amboary izay lazainy, ary apetaho ao amin'ny famaritana PR ny andalana voasoratra: porofo fa maitso ny fanamarinanao izany. Raha tsy misy izany, na misy vokatra mena, dia tsy mandeha ny CI, tsy azo ampidirina ny PR ary haverin'ny bot aminao. Ny baiko no mifidy ny fanamarinana ho an'ny fanovanao ary manisa izay tsy azon'ny milinao alefa. Tsy maninona ny hadisoana tsy niniana satria tsy afaka miparitaka: ny CI dia manamarina indray ny pull request rehetra, ary tsy misy ampidirina raha tsy mandalo ny fanamarinana rehetra. Raha misy tsy mandalo, ianao na ny AI-nao no manamboatra azy ary manao push indray; tsy manamboatra azy ho anao ny mpitantana. Amin'ny pull request lehibe, mpitantana fototra no mandefa ny CI sy mijery azy.

> [!NOTE]
> Tsy misy ifandraisany amin'ny Anthropic ny Open Rattle ary tsy eken'izy ireo. "Rattle" no anaran'ny tetikasa upstream an'ny Anthropic. Ny mpandray anjara ao aminy no mikojakoja ity fork ity, ary voarakitra ao amin'ny tantaran'ny Git ny fanovanay ny rakitra upstream.

## Manombohy eto

| Ianao dia | Manombohy amin'ny |
|---|---|
| Vaovao amin'ny Rattle | [Torolalana](../../rattle/docs/GUIDE.md), avy eo [fampidirana AnTT](../../antt/docs/primer.md) |
| Mitady asa | [ROADMAP.yaml](../../ROADMAP.yaml) ho an'ny filaharana, [pull request misokatra](https://github.com/openrattleorg/rattle/pulls) mba tsy hiverimberina |
| Vonona handray anjara | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): ahoana no idiran'ny fanovana |
| Mitady tanjona lehibe | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, web, RISC-V, ARM64, GPU |
| Ahoana no andraisana fanapahan-kevitra | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) sy [MAINTAINERS](../../MAINTAINERS) |
| Agent AI (na mandefa iray) | [AGENTS.md](../../AGENTS.md) sy [skills](../../skills), avy eo CONTRIBUTING.yaml |
| Manana PR upstream | Sokafy eto. Tianay ho jerena |
| Nahita banga | [Ampandrenesa mangingina](https://github.com/openrattleorg/rattle/security/advisories/new), tsy manontany aloha |
| Manana fanontaniana na hevitra | [Sokafy issue](https://github.com/openrattleorg/rattle/issues/new) |

### Sarintanin'ny repository

- **Kaody:** ny fiteny, compiler ary tranomboky fototra dia ao amin'ny [`rattle/`](../../rattle/README.md); ny mpanamarina porofo ao amin'ny [`antt/`](../../antt/README.md); ny stack fampiharana web ao amin'ny [`stack/`](../../stack/README.md). Ny fanoroan-takelaka crate ao aminy dia mampiseho izay ataon'ny crate tsirairay sy izay iankinany.
- **Antontan-taratasy:** ny [torolalan'ny fiteny](../../rattle/docs/GUIDE.md) dia ao amin'ny `rattle/docs/`. Ny [`docs/`](../../docs/templates/project-yaml/README.md) ao amin'ny fototra dia misy ny môdely YAML an'ny tetikasa; ny [`stack/docs/`](../../stack/docs/README.md) no fitaovana mamokatra pejy API.
- **Sata:** atombohy amin'ny [fanoroan-takelaka crate](../../stack/README.md) na ny [fanohanana sehatra](../../README.md#platform-support) ho an'izay mandeha izao. Ny [PLAN](../../PLAN.yaml) mitanisa ny tanjona ankehitriny, ny [TODO](../../TODO.yaml) ny asa mivaingana misokatra, ary ny [ROADMAP](../../ROADMAP.yaml) ny tanjona sehatra maharitra.

## Andramo ao anatin'ny folo minitra

Ny mpanamarina porofo AnTT dia manangana miaraka amin'ny Cargo amin'ny Linux sy Mac Apple silicon. Mila Git sy [rustup](https://rustup.rs) ianao; ny fandefasana `cargo` voalohany no hametraka ny toolchain voafaritra.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Ny baiko farany dia manamarina ny tranomboky fototry ny AnTT. Tokony hitatitra ny isan'ny fanambarana nekena sy `0 not` ny andalana farany. Azonao ovaina izao ny porofo iray ao amin'ny `antt/lib` ary hamarino indray. Misimisy kokoa ao amin'ny [fananganana AnTT amin'ny macOS](../../antt/docs/building-on-macos.md), ary ny [fampidirana](../../antt/docs/primer.md) no mampianatra ny fiteny. Ela kokoa ny fananganana ny compiler Rattle, amin'ny x86-64 Linux: jereo ny [fananganana avy amin'ny loharano](../../rattle/README.md#building-from-source).

## Ny pull request voalohanao

| Dingana | Izay ataonao |
|---|---|
| 1. Mifidiana zavatra kely | Diso tsipelina, dingana tsy mazava ao amin'ny docs, na [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork sy sampana | Ataovy fork ity repository ity ao amin'ny GitHub ary mamorona sampana mitondra anaran'ny fanovana |
| 3. Ataovy ny fanovana | Lohahevitra iray. Manaova commit, alefaso `python3 tools/check.py` ary amboary izay lazainy (tsy maintsy) |
| 4. Sokafy pull request | Mankany amin'ny `main`. Apetaho ao amin'ny môdely ny andalana voasoratra ary tononi ny modèle AI raha nanampy |
| 5. Vakio ny valiny | Hiverina ny fanamarinana sy ny famerenana. Amboary izay hitany ary manaova push; rehefa mandalo daholo dia ampidirina |

## Ahoana no ampitahana ny Open Rattle

Ny fork Rattle rehetra, alahatra araka ny commit azy manokana. Ny asa statistika ao amin'ny [`tools/site-stats`](../../tools/site-stats) dia manisa azy indray isaky ny minitra vitsivitsy ary manao sary indray ity tabilao ity; tsindrio mba hahitana azy amin'ny endrika lahatsoratra.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Izay nampianay tamin'ny Rattle tany am-boalohany

Open Rattle dia nanomboka avy amin'ny [Rattle an'ny Anthropic](https://github.com/anthropics/rattle) ary mitazona ny zava-drehetra ao anatiny. Ny tabilao dia manisa ny fiasa vita amin'izy roa; hita ao amin'ny [openrattle.org](https://openrattle.org/#original) koa izy.

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Isaina ampitahaina amin'ny lisitry ny fiasanay manokana izy, na voalahatra na tsia. Ny ankamaroan'ny nampianay dia voasedra, mbola tsy voaporofo.

<!-- original:end -->

## Fanohanana sehatra

Ny habetsahan'ny Rattle efa vonona, voaisa: 25/150 dia 25 amin'ny 150, maitso ny totaliny. Ny fiasa tsirairay dia manana andalany sy ny teboka fanamarinany: ny tabilao UI dia mampiseho ny fikasihana, bokotra ary menio tsirairay amin'ny sehatra rehetra, ary ny lisitra eo ambaniny no milaza ny fitsapana ao ambadiky ny fiasa vonona tsirairay; ny [ROADMAP.yaml](../../ROADMAP.yaml) no manazava ny ambaratongam-porofo A1 hatramin'ny A3. Ireo tabilao ireo ihany no ao amin'ny [openrattle.org](https://openrattle.org/#support). Samy avy amin'ny [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) ao amin'ny `main` izy roa ary manaraka azy ho azy: lasa maitso ny fiasa iray minitra vitsy aorian'ny fidiran'ny pull request mamita azy.

<!-- support:start -->

🟢 Vonona: tratra ny teboka fanamarinana rehetra · 🟡 Ho avy: 25/150 midika hoe 25 amin'ny 150 no tratra · 🔴 Tsy voalahatra · ⚪ Tsy mihatra

**Rafitra fampandehanana sy processeur**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Front-end sy UI: ny fiasa rehetra amin'ny sehatra rehetra**

**Ohatrinona ny asa, voaisa**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Totozy, trackpad ary penina**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

Ny iPad, finday Android ary tablette dia mandray totozy na trackpad tahaka ny solosaina; ny iPhone dia mampiseho pointer amin'ny alalan'ny setting AssistiveTouch ihany. Loharano: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, fampidirana amin'ny efijery lehibe](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Efijery fikasihana**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

Eto ny macOS satria nivarotra Mac misy efijery fikasihana tamin'ny Novambra 2026; amin'ny Mac hafa dia mila iPad amin'ny alalan'ny Sidecar ireo andalana ireo. Loharano: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, famolavolana ho an'ny macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Klavie, lahatsoratra ary clipboard**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Mandeha koa amin'ny iPhone, iPad ary Android misy klavie tena izy ny hitsin-dalana ao anaty fampiharana. Ny hitsin-dalana maneran-tany, izay mandeha rehefa fampiharana hafa no eo anoloana, dia fiasan'ny solosaina: tsy nahita antso iOS ho azy ireo izahay, ary amin'ny Android dia serivisy accessibility ihany no mahita ny bokotry ny fampiharana hafa. Loharano: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, hitsin-dalana klavie](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Saha fandrafetana taratasy**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Fikorisahana sy filaharana**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Menio, boaty fifanakalozana ary popover**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Singa efa vonona**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Endrika, media ary hetsika**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Fidirana sy fiteny**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Singa**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Signal sy sata**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Asa async sy timer**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Pejy sy routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Pejy web**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Serivisy server**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Fampiharana amin'ny solosaina na finday**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

Ny iPad sy Android koa dia manokatra varavarankely maromaro amin'ny fampiharana iray, ary manana bara menio ho an'ny fampiharana ny iPadOS 26. Ny fanovozonana dia mandrakotra ny Vibration API an'ny web (tsy ny navigateur rehetra), ny trackpad Mac ary ny fitaovana Windows manana izany. Loharano: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Fitaovan'ny mpamorona**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Fotodrafitrasa: fandefasana sy fametrahana**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Fotodrafitrasa: fitehirizana, angon-drakitra, filaharana ary AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Fotodrafitrasa: mpamatsy tokana no manolotra**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Fidirana, kaonty ary fitehirizana cloud**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a dia midika fa tsy mampiseho serivisy toy izany ny antontan-taratasin'ny mpamatsy. Ny GitHub, Amazon ary X dia tsy manome ID token mpampiasa, ka hanontany ny API-ny ny Rattle hoe iza no niditra. Ny Amazon sy LinkedIn dia tsy manoratra fomba hamoahan'ny fampiharana ny fidirany. Arahina ao amin'ny #70 ity asa ity. Loharano: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Chip, Python ary PyTorch: compile sy fandefasana**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Ny teny fohy dia manonona ny fitaovan'ny mpanamboatra ampiasain'ny Rattle. Tsy chip ny Python sy PyTorch: ny tsanganany no milaza ny fomba ahatongavan'io zavatra io amin'ny kaody nosoratana ho azy. Ny RISC-V dia processeur, ka mandeha mivantana eo aminy ny programa ary tsy misy adika mankany aminy. Arahina ao amin'ny #22 ho an'ny GPU, #24 ho an'ny TPU, Trainium ary Inferentia, #14 ho an'ny RISC-V ary #26 ho an'ny Python sy PyTorch ity asa ity. Loharano: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Chip, Python ary PyTorch: kajy, modèle ary chip maro**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

Ny TPU, Trainium ary Inferentia dia tsy mamoaka andian-toromarika, ka tratran'ny Rattle amin'ny alalan'ny StableHLO sy ny compiler-ny ireo. Loharano: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch amin'ny Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Chip, Python ary PyTorch: fitaovana, fitsapana ary porofo**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Atokisana ny compiler, driver ary chip an'ny mpanamboatra, tsy voaporofo.

**Manerana ny stack**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Fiteny: ny fiasa rehetra**

**Vonona**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Ho avy**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Tsy voalahatra**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Tranomboky fototra: ny fiasa rehetra**

**Vonona**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Ho avy**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Compiler: ny fiasa rehetra**

**Vonona**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Ho avy**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Tsy voalahatra**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Porofo: ny fiasa rehetra**

**Vonona**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Ho avy**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Fitaovana: ny fiasa rehetra**

**Vonona**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Ho avy**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Back-end sy server: ny fiasa rehetra**

**Vonona**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Ho avy**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud sy fotodrafitrasa: ny fiasa rehetra**

**Vonona**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Ho avy**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, accelerator ary Python: ny fiasa rehetra**

**Vonona**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Ho avy**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Toerana tsara hanampiana

| Sehatra | Ohatra | Mila manangana Rattle? |
|---|---|---|
| Antontan-taratasy | Diso tsipelina, dingana tsy mazava, ohatra fanampiny ao amin'ny torolalana | Tsia |
| Fitaovana AnTT | `antt-lsp`, mpandamina endrika, hafatra lesoka | Tsia, AnTT manangana amin'ny Cargo |
| Mac | Amboary sy tehirizo ao amin'ny cache ny AnTT amin'ny Apple silicon: [fomba](../../antt/docs/building-on-macos.md) | Tsia |
| Porofo sy ohatra | Programa vaovao voamarina ao amin'ny [ohatra](../../rattle/examples) | Eny |
| Compiler sy tranomboky | Fitiliana lesoka, asa tranomboky misy fifanekena | Eny |
| Fikarohana | Ny [fanontaniana misokatra](../../README.md#open-questions) etsy ambany | Sokafy issue aloha |

Amin'ny Mac, atombohy amin'ny [AnTT](../../antt/docs/building-on-macos.md): manangana ao anatin'ny folo minitra latsaka izy. Ny compiler Rattle feno dia manangana amin'ny x86-64 Linux ary maharitra ora maro; amin'ny Mac, mandeha ny VM x86-64 Linux. Ny tanjona dia Linux, macOS, Windows, iOS, Android, web, ARM64, RISC-V ary GPU. Ny [sori-dalana](../../ROADMAP.yaml) dia manana issue fanarahana ho an'ny tsirairay.

## Ahoana no fiasanay

- Raisina ny fandraisan'anjara rehetra, na iza na inona nanoratra azy. Raha nanampy ny LLM, lazao. Manontany ny môdelin'ny PR.
- Tompon'andraikitra amin'ny PR-nao ianao. Miomàna hanazava azy.
- AnTT no manamarina ny porofo, ka manan-kery ny porofo mandalo na ahoana na ahoana nanoratana azy.
- Ny fanovana amin'ny [fototra atokisana](../../CONTRIBUTING.yaml) dia dinihin'ny olona tsara, satria ny lesoka ao dia mety hampandalo porofo diso.
- Aoka ho tsara fanahy. Maro eto no vaovao amin'ny fanamarinana ara-pomba. Ny [fitsipiky ny vondrom-piarahamonina](../../.github/CODE_OF_CONDUCT.md) no milaza izay tiantsika ho hita, izay tsy tiantsika, ary ny fomba ilazanao aminay rehefa misy olana.

---

*Ny sisa amin'ity README ity dia avy amin'ny upstream ary mamaritra ny Rattle araka ny namoahan'ny Anthropic azy.*

> [!WARNING]
> Mbola tsy natao audit fiarovana ny Rattle ary tsy tokony hampiasaina amin'ny fametrahana na amin'ny fanamarinana kaody tsy atokisana na ratsy fanahy.

Rattle dia fiteny mitovitovy amin'ny Rust misy karazana miankina, manana ireto tanjona ireto:

- **Fahamarinana**: avelan'ny Rattle hamarinina hatramin'ny voalohany ka hatramin'ny farany ny programa ankapobeny, hatrany amin'ny byte amin'ny rakitra azo alefa mandeha amin'ny processeur kendrena. Ao anatin'izany ny fiarovana fahatsiarovana amin'ny alalan'ny invariant, saingy mihoatra izany ka mahatratra ny fanaporofoana ny fahamarinan'ny fiasan'ny programa lehibe, ary milaza mazava ny fiheverany momba ny tontolo iainana.
- **Compile haingana**: mikendry debug build haingana 10 heny noho ny Rust sy incremental build haingana ny Rattle, latsaky ny 100ms manomboka amin'ny fanovana ka hatramin'ny binary amin'ny fomba incremental.
- **Binary haingana**: afaka milaza hevitra tahaka ny Rust ny Rattle ary mety amin'ny fandaharana rafitra ambaratonga ambany, manomboka amin'ny kernel OS sy driver ka hatramin'ny runtime fiteny sy rafitra mizara. Manana back-end O3 voamarina tanteraka, mampiantrano tena izy, mifaninana amin'ny LLVM O3.

Ny Rattle dia natao mba ho azo atao ny manangana rafitra azo ampiharina sy ankapobeny miaraka amin'ny antoka matanjaka momba ny fahamarinana sy fototra kaody atokisana kely. Ny Rattle dia namboarina mba hitombo amin'ny fototra kaody lehibe sy ny fahaizan'ny modèle mitombo, izay ahafahan'ny modèle mahay kokoa manampy hanaporofo ho azy ny fampiharana sarotra be. Mino izahay fa, rehefa LLM no manoratra ny ankamaroan'ny kaody, ny fanamarinana ara-pomba ny programa dia teknolojia tena ilaina amin'ny fananganana rafitra marina sy azo antoka.

Ity repository ity dia ahitana singa lehibe maromaro:

| Lahatahiry | Votoaty |
|---|---|
| [`rattle/`](../../rattle/README.md) | Ny fiteny Rattle: compiler, lojika programa, tranomboky fototra ary ohatra |
| [`antt/`](../../antt/README.md) | AnTT, ny lojika karazana miankina sy mpanampy porofo ho an'ny famaritana sy porofo |
| [`x86-model/`](../../x86-model/README.md) | Modely ara-pomba an'ny processeur x86 sy ny interface Linux amin'ny Lean sy AnTT |

## Topimaso

Ny fonction Rattle dia asiana fifanekena `requires` sy `ensures` voalaza amin'ny AnTT. Ohatra, ity fonction fidirana [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) ity dia tsy manao fanamarinana sisiny, satria ny mpiantso rehetra no manaporofo fa ao anatin'ny sisiny ny index.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Ny Rattle dia manana semantika ara-pomba voafaritra feno amin'ny MIR, endrika afovoan'ny compiler, ary ny famaritana fonction dia ampiakarina ho adidy porofo amin'ny MIR. Avy eo ny compiler dia mampidina ny MIR ho rakitra azo alefa x86 Linux amin'ny alalan'ny back-end voamarina, ka samy tsy maintsy porofoina fa mitazona ny semantikan'ny programa loharano. Satria mbola tsy manana semantika voafaritra ny fiteny ambony, atokisana ny front-end hanao compile ny loharano Rattle ho MIR.

Ny compiler mihitsy dia [atomboka mivantana avy amin'ny AnTT](../../rattle/README.md#bootstrapping). Misimisy kokoa ao amin'ny [modelin'ny loza](../../rattle/docs/THREAT_MODEL.md).

## Fampisehoana

### Rattle

- [Compiler voamarina](../../rattle/examples/exprc/README.md) avy amin'ny fiteny kely misy fanehoana mankany amin'ny rakitra azo alefa x86. Interpreter tsotra ny famaritany, ary iray andalana ny theorem-ny: raha mampiditra sy mandefa ny byte navoakany ny Linux dia manonta izay averin'ny interpreter izy ireo.
- [zlib voamarina](../../rattle/examples/zlib/README.md) izay mamelatra rakitra feno haingana 1.5 heny eo ho eo noho ny libdeflate, tranomboky tsy voamarina haingana indrindra tao amin'ny benchmark voalohany nataonay. Fampiharana telo no mahafeno famaritana 500 andalana mitovy, ary na ny assembly AVX-512 ao anaty andalana aza voaporofo.
- [Ray tracer voamarina](../../rattle/examples/ray_tracer/README.md): voaporofo manomboka amin'ny fizika amin'ny isa tena izy ka hatramin'ny floating point, SIMD ary thread. Ny famaritany dia azo porofoina fa manakaiky ny equation fandokoana sary, ary mifaninana amin'ny ray tracer indostrialy amin'ny endrika an-tapitrisany maro ny fampiharana (vokatra voalohany).

### AnTT

- [Saika ny Lean Mathlib manontolo](../../antt/mathlib/README.md) ho tranomboky AnTT: theorem mihoatra ny 230,000 no nadika sy nohamarinina.
- [Porofo Lean efa misy momba ny Riemann hypothesis nitarina](../../antt/mathlib/README.md), mifototra amin'ny porofo ara-pomba nataon'i Levent Alpöge tamin'ny Claude, nadika ho teny porofo AnTT 1.4 GB ary nohamarinina. Io mpanamarina mitovy manamarina ny programa Rattle-nao io ihany no mahatratra ny matematika fikarohana. Marihina fa mbola tsy nandalo famerenan'ny mpiara-miasa ity porofo ity.

### Modely ara-pomba an'ny processeur x86

- [Miainga ao anaty modely ny Linux](../../x86-model/x86-examples/README.md), manomboka amin'ny reset ka hatramin'ny shell amin'ny processeur efatra. Afaka mampiainga Linux faharoa ao anaty milina virtoaly koa izy. Azo alefa (amin'ny Lean) ny modely ary feno ampy handefasana kernel tena izy.
- Mandeha ny [programa userspace feno](../../x86-model/x86-examples/README.md) toy ny GCC, Python, Java misy JIT, nginx ary Doom. Na ny Lean aza dia mandeha ao anaty modely, manamarina porofo momba ilay modely ihany raha mandeha ao anatiny.
- Ny Lean mitovy amin'ny fampisehoana Rattle, [compiler voamarina ho an'ny fiteny kely misy fanehoana amin'ny Lean](../../x86-model/x86-demo/README.md), no mampiseho ny fomba fanaporofoana programa mifanohitra amin'ny modely.

## Fanombohana

- Hanoratana rafitra amin'ny Rattle, [amboary ny compiler](../../rattle/README.md#building-from-source) ary vakio ny [torolalana](../../rattle/docs/GUIDE.md).
- Hianarana AnTT, vakio ny [fampidirana](../../antt/docs/primer.md).
- Hiarahana miasa amin'ny modèle AI, omeo azy ny [skills](../../skills). Manaraka ny fenitra Agent Skills izy ireo, ka azo adika ao amin'ny lahatahiry skills an'ny fitaovanao.
- Handefasana binary amin'ny modelin'ny processeur x86, araho ny [torolalana fananganana](../../x86-model/README.md#building) ary jereo ny [programa fampisehoana](../../x86-model/x86-examples/README.md).

## Fanamarihana fiarovana

Ny [modelin'ny loza](../../rattle/docs/THREAT_MODEL.md) no mitanisa ny fototra atokisana sy ny banga fantatra. Ny [README an'ny AnTT](../../antt/README.md#trusted-base) no mamaritra ny fototra atokisana an'ny mpanamarina porofo.

- Samy manana banga fantatra ny AnTT sy Rattle ary mety misy hafa koa. Aza ampiasaina amin'ny famokarana na iray aza azafady.
- Ny toolchain bootstrap Rattle ankehitriny dia miankina amin'ny AnTT tsy voamarina, izay miankina amin'ny toolchain Rust. Satria ny rakitra azo alefa `rattle` dia mampifandray ny AnTT sy musl amin'ny fomba static, ny theorem momba ny compiler Rattle dia tsy mihatra aminy tsara.
- Mijanona amin'ny modely x86 sy Linux ny porofonay, izay tsy voaporofo fa marina amin'ny tena izy, notsapaina ihany. Manana fiheverana momba ny tontolo iainana tsy misy manamarina rehefa mandeha izy. Ohatra, heveriny fa tsy misy bug ny processeur sy kernel, tsy misy debugger mifandray, ary tsy misy (anisan'izany ny programa mihitsy) manoratra amin'ny fahatsiarovany amin'ny alalan'ny `/proc`. Jereo ny [topimason'ny modelin'ny loza](../../rattle/docs/THREAT_MODEL.md#the-machine) sy ny lisitra feno momba ny fiheverana ho an'ny [Linux](../../x86-model/x86-user/docs/CLAIM.md) sy ny [processeur](../../x86-model/x86/docs/CLAIM.md).
- Tsy miaro anao amin'ny rakitra fananganana ratsy fanahy na cache hosoka ny fanamarinana. Aza mizara cache AnTT na Bazel amin'ny olona na asa tsy atokisanao.
- Tsy manome antoka momba ny programa namboarina tsy misy porofo ny Rattle.
- Ny script ao amin'ny `tools` sy `tests` dia ho an'ny fampidirana atokisana ihany.

## Fanontaniana misokatra

- **Effet**: afaka milaza ny antso rafitra ataon'ny fonction ny famaritana sy raha mety hanao panic na tsy hifarana izy, saingy samy manana ny fomba manokana ny fanambarana tsirairay. Azo atambatra ao amin'ny fiteny ambony miaraka amin'ny rafitra effet ve izy ireo?
- **Fahazoana mamaky famaritana**: ahoana no hahatonga ny famaritana ho azon'ny mpamaky tsy mahalala AnTT? Ary ahoana no amolavolana "lavaka fahombiazana" hanekena ny fomba ara-pomba?
- **Fanaporofoana tsy fisian'ny deadlock miaraka amin'ny stack sy heap feno**: ny semantikan'ny Rattle dia maneho ny fahafenoan'ny stack sy heap saingy mbola tsy manome fomba hanesorana izany. Ahoana no tokony hisehoan'ny fetran'ny loharanon-karena ao amin'ny famaritana, ary ahoana no amindrana azy amin'ny back-end manatsara?
- **Fanaporofoana liveness sy fotoana tsy miova**: azo porofoina ny fifaranana saingy tsy azo asehoy ny liveness na ny toetra fiarovana mahakasika ny fotoana sy ny fantsona ambadika.
- **Fanaporofoana FFI**: ny antso mankany amin'ny C dia mahazo famaritana ambara ho axiom, ary tsy misy theorem mandrakotra ny rakitra azo alefa vokatr'izany. Misy fomba maivana ve hampifandraisana theorem manerana fiteny?
- **Rattle ho an'ny fampivoarana kernel**: mifanaraka tsara amin'ny fampivoarana kernel azo atokisana ny Rattle saingy mila tanjona mahaleo tena, modelin'ny fitaovana ary stub assembly tsy manaraka fifanarahana fiantsoana.
- **Tanjona fanampiny**: ahoana no anaporofoanay library crate manerana configuration fananganana sy rafitra fampandehanana maro? Amin'izao fotoana izao dia x86-64 Linux tsy misy glibc ihany no tohanana.
- **Fanitarana ny fanamarinana**: amin'izao dia protocole userspace Linux iray ihany no hamarinin'ny Rattle. Ahoana no hanitarantsika ho amin'ny theorem momba rafitra mizara lehibe?
- **Fandraisana tsikelikely**: ahoana no hanamorana ny fandraisana tsikelikely ny Rattle ao anaty sarin-crate Rust efa misy, sy avy amin'ny ecosystem hafa toy ny JavaScript, JVM ary .NET?
- **Fitantanana toolchain sy fonosana**: ny Rattle ankehitriny dia mihevitra rafitra tahaka ny monorepo tantanin'ny Bazel ary tsy manana rejisitry fonosana.

## Fankasitrahana

Ny Rattle dia mifototra amin'ny asa am-polo taonany an'ny vondrom-piarahamonin'ny fiteny fandaharana. Manana trosa lehibe indrindra amin'ireto izahay:

- **Rust**: ny syntaxe, rafitra karazana, MIR ary tranomboky fototry ny Rattle dia manaraka ny Rust, ary ny borrow checker-nay manaraka ny Polonius. Ny endriky ny pinning-nay dia avy amin'ny soratr'i withoutboats, indrindra ny Pinned Places (withoutboats, 2024).
- **RustBelt sy ny mpandimby azy**: ny lojika programa-nay dia mifototra amin'ny Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) sy ny tohiny (Gäher et al., OOPSLA 2026), ary Nola (Matsushita et al., PLDI 2025).
- **Semantika**: ny semantikan'ny MIR-nay dia miankina amin'ny MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) ary VIP (Lepigre et al., POPL 2022).
- **Fifaranana sy tsy fisian'ny deadlock**: manaraka ny Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) ary Ghost Signals (Reinhard et al., CAV 2021) izahay.
- **Compile voamarina**: ny porofon'ny back-end-nay dia manaraka ny taratasy CompCert (Leroy, CACM 2009) sy Concurrent CompCert (Cuellar et al., Princeton TR 2020), ary Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Compiler sy runtime**: raisinay ny fomban'ny Swift amin'ny generics, fanatsarana LLVM maro, ny endriky ny compiler Zig mifototra amin'ny angona ary ny endriky ny allocator Mimalloc (Leijen et al., APLAS 2019).
- **Lojika karazana**: ny AnTT dia mampihatra Cartesian cubical type theory (Angiuli et al., MSCS 2021) miaraka amin'ny karazana inductive ambony (Cavallo et al., POPL 2019). Mifototra amin'ny cooltt, redtt, Agda ary cctt sy smalltt an'i András Kovács izy, ary manaraka ny Lean sy Mathlib ny tranombokiny.
- **Modelin'ny processeur sy fahatsiarovana**: mampihatra semantika asa tsy voafaritra mahazatra mamaritra ny processeur x86 izahay. Ny semantikan'ny toromarika dia mifototra amin'ny boky torolalana Intel sy AMD, sy ny famoronana avy amin'ny angon-drakitra fitsapana hita toy ny Stratified Synthesis (Heule et al., PLDI 2016). Modelinay ny fahatsiarovana x86-TSO (Sewell et al., CACM 2010).

Ho an'ny lisitra feno, jereo ny [asa mifandraika amin'ny Rattle](../../rattle/RELATED_WORK.md), ny [references an'ny AnTT](../../antt/docs/sources.md) ary ny [notice](../../NOTICE).

## Misaotra

Misaotra, [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) ary [Latchkey](https://latchkey.dev), nanohana ny Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Lisansa

Copyright 2026 Anthropic PBC

Raha tsy milaza hafa ny `NOTICE` na ny lisansan'ny rakitra na lahatahiry, ny kaody dia eo ambanin'ny [Apache License 2.0](../../LICENSE). Ny [`NOTICE`](../../NOTICE) no mitanisa ny fampandrenesana momba ny asan'ny antoko fahatelo.
