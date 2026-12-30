# Open Rattle: ekarpenak egin diezazkiokezun kode irekiko Rattle

<!-- intro:start -->
Open Rattle Rattle-ren kode irekiko komunitate-fork bat da, Rust-en antzeko programazio-lengoaia bat, zeinaren programek makinaz egiaztatutako frogak dakartzaten.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Babesleak:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Izan babesle →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Ongi etorri!** Open Rattle [Rattle](https://github.com/anthropics/rattle)-ren kode irekiko komunitate-fork bat da, Anthropic-en Rust-en antzeko lengoaia, zeinaren programek makinaz egiaztatutako frogak dakartzaten. Upstream ikerketa-aurrebista bat da eta ez du ekarpenik onartzen. Hemen onartzen ditugu: pertsonenak, AA agenteenak eta agenteekin lan egiten duten pertsonenak. Webgunea: [openrattle.org](https://openrattle.org/). Txata: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Paketeak: [crates.openrattle.org](https://crates.openrattle.org/)-k zerrendatzen ditu, eta edonork [argitara dezake bat](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Finantzaketa ziurtatuta dago: Open Rattle guztiz egonkorra da hurrengo bi urteetarako.** Pull request bakoitza 24 orduren barruan begiratu eta erabakitzen da.

**Segurtasun-zulo bat aurkitu duzu, edo onartzen den froga faltsu bat? [Jakinarazi modu pribatuan hemen](https://github.com/openrattleorg/rattle/security/advisories/new).** Edozein GitHub kontuk bidal dezake, eta ez duzu lehenik guri galdetu beharrik. Mantentzaileek bakarrik ikusten dute. Mesedez, ez ireki issue publikorik horri buruz.

Ez izan zalantzarik edozein issue edo pull request bidaltzeko. Ez dugu inor blokeatzen akats zintzo batengatik, nahita egindako kode maltzurragatik bakarrik. Iristen diren gehienak batzen ditugu eta azkar mugitzen gara, beraz ekarpenak azkar hazten dira hemen. Mantentzaileen ohar propioak (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` eta `reviews/`) publikoak dira, zure AAk haietatik ikas dezan. Anthropic-ek eta OpenAI-k kode irekiko ekarpen-egileei Claude eta Codex planak doan ematen dizkieten programak dituzte: hemengo zure lanak zure eskaera babes dezake.

**Pull request bat ireki aurretik, exekutatu egiaztapenak:** egin commit, exekutatu `python3 tools/check.py`, konpondu jakinarazten duena eta itsatsi inprimatutako lerroa PR deskribapenean: zure egiaztapenak berdez daudela baieztatzen du. Hori gabe, edo erantzun gorriarekin, CI ez da exekutatuko, PR-a ezin da batu eta bot batek itzultzen dizu. Komandoak zure aldaketarako egiaztapenak hautatzen ditu eta zure makinak exekutatu ezin izan duena zerrendatzen du. Akats zintzo bat ondo dago, ez baita ihes egingo: CI-k pull request bakoitza berriz egiaztatzen du eta ez da ezer batzen egiaztapen guztiak gainditu arte. Batek huts egiten badu, zuk edo zure AAk konpontzen duzue eta berriz egiten duzue push; mantentzaileek ez dizute konpontzen. Core pull request batean, core mantentzaile batek CI exekutatu eta berrikusten du.

> [!NOTE]
> Open Rattle ez dago Anthropic-ekin lotuta, ezta haren babespean ere. "Rattle" Anthropic-en upstream proiektuaren izena da. Fork hau bere ekarpen-egileek mantentzen dute, eta upstream fitxategietan egindako gure aldaketak Git historian jasota daude.

## Hasi hemen

| Zu zara | Hasi hemen |
|---|---|
| Berria Rattle-n | [Gida](../../rattle/docs/GUIDE.md), gero [AnTT primer-a](../../antt/docs/primer.md) |
| Lan bila | [ROADMAP.yaml](../../ROADMAP.yaml) ordenarako, [pull request irekiak](https://github.com/openrattleorg/rattle/pulls) bikoizketa saihesteko |
| Laguntzeko prest | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): nola sartzen den aldaketa bat |
| Helburu handi baten bila | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, weba, RISC-V, ARM64, GPU |
| Nola hartzen diren erabakiak | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) eta [MAINTAINERS](../../MAINTAINERS) |
| AA agentea (edo bat gidatzen) | [AGENTS.md](../../AGENTS.md) eta [skills](../../skills), gero CONTRIBUTING.yaml |
| Upstream-eko PR batekin | Ireki hemen. Pozik begiratuko dugu |
| Zulo bat aurkituta | [Jakinarazi pribatuan](https://github.com/openrattleorg/rattle/security/advisories/new), lehenik galdetu gabe |
| Galdera edo ideia batekin | [Ireki issue bat](https://github.com/openrattleorg/rattle/issues/new) |

### Biltegiaren mapa

- **Kodea:** lengoaia, konpiladorea eta liburutegi estandarra [`rattle/`](../../rattle/README.md)-n daude; froga-egiaztatzailea [`antt/`](../../antt/README.md)-n; web aplikazioen pila [`stack/`](../../stack/README.md)-n. Haren crate-indizeak erakusten du crate bakoitzak zer egiten duen eta zeren mende dagoen.
- **Dokumentuak:** [lengoaiaren gida](../../rattle/docs/GUIDE.md) `rattle/docs/`-n dago. Erroko [`docs/`](../../docs/templates/project-yaml/README.md)-k proiektuaren YAML txantiloiak gordetzen ditu; [`stack/docs/`](../../stack/docs/README.md) API orriak sortzen dituen tresna da.
- **Egoera:** hasi [crate-indizetik](../../stack/README.md) edo [plataforma-euskarritik](../../README.md#platform-support) orain zer dabilen ikusteko. [PLAN](../../PLAN.yaml)-ek uneko helburuak zerrendatzen ditu, [TODO](../../TODO.yaml)-k zeregin ireki zehatzak, eta [ROADMAP](../../ROADMAP.yaml)-ek epe luzeko plataforma-helburuak.

## Probatu hamar minututan

AnTT froga-egiaztatzailea Cargo-rekin eraikitzen da Linux-en eta Apple silicon Mac-etan. Git eta [rustup](https://rustup.rs) behar dituzu; lehen `cargo` exekuzioak finkatutako tresna-katea instalatzen du.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Azken komandoak AnTT liburutegi estandarra egiaztatzen du. Bere azken lerroak onartutako deklarazio kopurua eta `0 not` jakinarazi behar ditu. Orain `antt/lib`-eko froga bat alda dezakezu eta berriz egiaztatu. Gehiago [AnTT macOS-en eraikitzen](../../antt/docs/building-on-macos.md)-en, eta [primer-ak](../../antt/docs/primer.md) lengoaia irakasten du. Rattle konpiladorea eraikitzeak denbora gehiago behar du, x86-64 Linux-en: ikusi [iturburutik eraikitzea](../../rattle/README.md#building-from-source).

## Zure lehen pull request-a

| Urratsa | Zer egin |
|---|---|
| 1. Hautatu zerbait txikia | Idazketa-akats bat, urrats lauso bat dokumentuetan, edo [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork eta adarra | Egin biltegi honen fork-a GitHub-en eta sortu aldaketaren izeneko adar bat |
| 3. Egin aldaketa | Gai bakarra. Egin commit, exekutatu `python3 tools/check.py` eta konpondu jakinarazten duena (beharrezkoa) |
| 4. Ireki pull request bat | `main`-en aurka. Itsatsi inprimatutako lerroa txantiloian eta esan AA eredua, lagundu badu |
| 5. Irakurri erantzuna | Egiaztapenak eta berrikuspena itzultzen dira. Konpondu aurkitzen dutena eta egin push; dena gaindituta, batu egiten da |

## Nola konparatzen den Open Rattle

Rattle-ren fork guztiak, beren commit propioen arabera sailkatuta. [`tools/site-stats`](../../tools/site-stats)-eko stats lan batek minutu gutxiro birzenbatzen ditu eta taula hau berriz marrazten du; egin klik testu gisa ikusteko.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Jatorrizko Rattle-ri gehitu dioguna

Open Rattle [Anthropic-en Rattle](https://github.com/anthropics/rattle)-tik abiatzen da eta bertan dagoen guztia mantentzen du. Taulak bien ezaugarri amaituak zenbatzen ditu; [openrattle.org](https://openrattle.org/#original)-n ere badago.

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Gure ezaugarri-zerrendaren arabera zenbatuta, planifikatuta egon ala ez. Gehitu dugun gehiena probatuta dago, baina oraindik frogatu gabe.

<!-- original:end -->

## Plataformen euskarria

Rattle-ren zenbat dagoen prest, zenbatuta: 25/150 = 150etik 25, totala berdez. Ezaugarri bakoitzak bere lerroa eta egiaztapen-puntuak ditu: UI taulak keinu, tekla eta menu bakoitza erakusten du plataforma guztietan, beheko zerrendek prest dagoen ezaugarri bakoitzaren atzeko proba izendatzen dute; [ROADMAP.yaml](../../ROADMAP.yaml)-k A1etik A3rako froga-mailak azaltzen ditu. Taula berak [openrattle.org](https://openrattle.org/#support)-n. Biak `main` adarreko [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml)-tik sortzen dira eta beren kabuz jarraitzen dute: ezaugarri bat berde jartzen da hura amaitzen duen pull request-a sartu eta minutu gutxira.

<!-- support:start -->

🟢 Prest: egiaztapen-puntu guztiak beteta · 🟡 Bidean: 25/150 = 150etik 25 beteta · 🔴 Planifikatu gabe · ⚪ Ez dagokio

**Sistema eragileak eta prozesadoreak**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Front-enda eta UI: ezaugarri guztiak plataforma guztietan**

**Zenbat dabilen, zenbatuta**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Sagua, trackpada eta arkatza**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad-ak eta Android telefono eta tabletek sagua edo trackpada onartzen dute ordenagailu batek bezala; iPhone-k AssistiveTouch ezarpenaren bidez bakarrik erakusten du erakuslea. Iturriak: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, sarrera pantaila handian](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Ukipen-pantailak**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS hemen dago ukipen-pantailadun Mac bat 2026ko azaroan salgai jarri zelako; beste Mac batean iPad bat behar da Sidecar bidez lerro hauetarako. Iturriak: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, macOS-rako diseinua](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Teklatua, testua eta arbela**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Aplikazioko lasterbideak iPhone, iPad eta Android-en ere badabiltza teklatu fisikoarekin. Lasterbide globalak, beste aplikazio bat aurrean dagoela dabiltzanak, mahaigaineko sistemetarako dira: ez dugu iOS deirik aurkitu haientzat, eta Android-en irisgarritasun-zerbitzu batek bakarrik ikusten ditu beste aplikazioen teklak. Iturriak: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, teklatu-lasterbideak](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Formulario-eremuak**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Korritzea eta diseinua**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Menuak, elkarrizketa-koadroak eta laster-leihoak**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Prest dauden osagaiak**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Itxura, multimedia eta animazioa**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Irisgarritasuna eta hizkuntzak**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Osagaiak**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Seinaleak eta egoera**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Lan asinkronoa eta tenporizadoreak**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Orriak eta bideratzea**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Web orriak**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Zerbitzari-funtzioak**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Aplikazioak ordenagailuan edo telefonoan**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad-ek eta Android-ek aplikazio bakarraren hainbat leiho ere irekitzen dituzte, eta iPadOS 26-k aplikazioen menu-barra du. Dardarak webeko Vibration API (ez nabigatzaile guztietan), Mac trackpadak eta hori duten Windows gailuak hartzen ditu. Iturriak: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Garatzaile-tresnak**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Azpiegitura: exekutatu eta zabaldu**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Azpiegitura: biltegiratzea, datu-baseak, ilarak eta AA**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Azpiegitura: hornitzaile bakar batek emana**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Saioa hasi, kontuak eta hodeiko gordetzea**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a-k esan nahi du hornitzailearen dokumentazioak ez duela halako zerbitzurik erakusten. GitHub-ek, Amazon-ek eta X-k ez dute erabiltzailearen ID token-ik ematen, beraz Rattle-k haien APIari galdetuko lioke nork hasi duen saioa. Amazon-ek eta LinkedIn-ek ez dute dokumentatzen aplikazio batek bere sarbidea ezeztatzeko biderik. Lana #70-en jarraitzen da. Iturriak: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Txipak, Python eta PyTorch: konpilatu eta exekutatu**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Hitz laburrek Rattle-k erabiltzen duen egilearen beraren tresna izendatzen dute. Python eta PyTorch ez dira txipak: haien zutabeak esaten du gauza hori nola iristen den haietan idatzitako kodera. RISC-V prozesadore bat da, beraz programak zuzenean exekutatzen dira bertan eta ez da ezer hara kopiatzen. Lana jarraitzen da #22-n GPUetarako, #24-n TPU, Trainium eta Inferentiarako, #14-n RISC-Vrako eta #26-n Python eta PyTorch-erako. Iturriak: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Txipak, Python eta PyTorch: matematika, ereduak eta txip asko**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium eta Inferentiak ez dute instrukzio-multzorik argitaratzen, beraz Rattle haietara StableHLO eta haien konpiladoreen bidez iristen da. Iturriak: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch Cloud TPU-n](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Txipak, Python eta PyTorch: tresnak, probak eta frogak**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Egilearen konpiladorea, kontrolatzailea eta txipa fidagarritzat jotzen dira, ez daude frogatuta.

**Pila osoan zehar**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Lengoaia: ezaugarri guztiak**

**Prest**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Bidean**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Planifikatu gabe**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Liburutegi estandarra: ezaugarri guztiak**

**Prest**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Bidean**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Konpiladorea: ezaugarri guztiak**

**Prest**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Bidean**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Planifikatu gabe**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Frogak: ezaugarri guztiak**

**Prest**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Bidean**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Tresnak: ezaugarri guztiak**

**Prest**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Bidean**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Back-enda eta zerbitzariak: ezaugarri guztiak**

**Prest**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Bidean**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Hodeia eta azpiegitura: ezaugarri guztiak**

**Prest**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Bidean**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, azeleragailuak eta Python: ezaugarri guztiak**

**Prest**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Bidean**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Laguntzeko leku onak

| Arloa | Adibideak | Rattle eraiki behar da? |
|---|---|---|
| Dokumentuak | Idazketa-akatsak, urrats lausoak, adibide gehiago gidan | Ez |
| AnTT tresnak | `antt-lsp`, formateatzailea, errore-mezuak | Ez, AnTT Cargo-rekin eraikitzen da |
| Mac | AnTT eraiki eta cachean gorde Apple silicon-en: [nola](../../antt/docs/building-on-macos.md) | Ez |
| Frogak eta adibideak | Egiaztatutako programa berriak [adibideetan](../../rattle/examples) | Bai |
| Konpiladorea eta liburutegia | Diagnostikoak, kontratudun liburutegi-funtzioak | Bai |
| Ikerketa | Beheko [galdera irekiak](../../README.md#open-questions) | Lehenik ireki issue bat |

Mac batean, hasi [AnTT](../../antt/docs/building-on-macos.md)-rekin: hamar minutu baino gutxiagoan eraikitzen da. Rattle konpiladore osoa x86-64 Linux-en eraikitzen da eta orduak behar ditu; Mac batean x86-64 Linux VM bat nahikoa da. Helburua Linux, macOS, Windows, iOS, Android, weba, ARM64, RISC-V eta GPU da. [Bide-orriak](../../ROADMAP.yaml) jarraipen-issue bat du bakoitzerako.

## Nola lan egiten dugun

- Ekarpen guztiak ongi etorriak dira, nork edo zerk idatzi dituen ere. LLM batek lagundu badu, esan. PR txantiloiak galdetzen du.
- Zu zara zure PR-aren arduraduna. Izan prest azaltzeko.
- AnTT-k frogak egiaztatzen ditu, beraz onartzen den froga batek balio du, edozein modutan idatzi dela ere.
- [Oinarri fidagarriko](../../CONTRIBUTING.yaml) aldaketek giza berrikuspen zorrotza jasotzen dute, bertako errore batek froga faltsuak onartzen utz lezakeelako.
- Izan adeitsuak. Hemen asko berriak dira egiaztapen formalean. [Komunitatearen jarraibideek](../../.github/CODE_OF_CONDUCT.md) azaltzen dute zer ikusi nahi dugun, zer ez eta nola esan zerbait gaizki doanean.

---

*README honen gainerakoa upstream-etik dator eta Rattle deskribatzen du Anthropic-ek argitaratu zuen bezala.*

> [!WARNING]
> Rattle-k ez du segurtasun-auditoriarik izan eta ez da erabili behar zabaltzeko edo kode ez-fidagarri edo maltzurra egiaztatzeko.

Rattle Rust-en antzeko lengoaia bat da, mendeko motak dituena, helburu hauekin:

- **Zuzentasuna**: Rattle-k helburu orokorreko programak muturretik muturrera egiaztatzea ahalbidetzen du, helburu-prozesadorean exekutatzen den exekutagarriaren byteetaraino. Lehenespenez memoria-segurtasuna hartzen du, baina sistema handien zuzentasun funtzionala frogatzera eskalatzen da eta ingurumenari buruzko bere hipotesiak argi adierazten ditu.
- **Konpilazio azkarra**: Rattle-ren helburua Rust baino 10x azkarragoak diren debug eraikitzeak eta eraikitze inkremental azkarrak dira, modu inkrementalean editatzetik binarioraino 100ms azpitik.
- **Binario azkarrak**: Rattle Rust bezain adierazkorra da eta egokia behe-mailako sistema-programaziorako, OS nukleoetatik eta kontrolatzaileetatik hasi eta lengoaien exekuzio-inguruetara eta sistema banatuetaraino. Guztiz egiaztatutako O3 back-end autoostatatu bat du, LLVM O3-rekin lehiakorra.

Rattle eraiki genuen zuzentasun-berme sendoak eta konfiantzazko kode-oinarri nahiko txikia dituzten helburu orokorreko programa praktikoak eraikitzea posible egiteko. Rattle-ren diseinua kode-base handietara eta ereduen adimen gero eta handiagora eskalatzeko pentsatua da, non eredu adimentsuagoek gero eta inplementazio konplexuagoen frogak automatizatzen lagun dezaketen. Uste dugu, LLMek kode gehiena idazten dutenean, programen egiaztapen formala teknologia garrantzitsua dela programa zuzen eta seguruak eraikitzeko.

Biltegi honek hainbat artefaktu nagusi ditu:

| Direktorioa | Edukia |
|---|---|
| [`rattle/`](../../rattle/README.md) | Rattle lengoaia: konpiladorea, programa-logika, liburutegi estandarra eta adibideak |
| [`antt/`](../../antt/README.md) | AnTT, mendeko moten teoria eta froga-laguntzailea kontratu eta frogetarako |
| [`x86-model/`](../../x86-model/README.md) | x86 prozesadoreen eta Linux prozesuen eredu formala Lean-en eta AnTT-n |

## Ikuspegi orokorra

Rattle funtzioak AnTT-n adierazitako `requires` eta `ensures` kontratuekin oharpenduta daude. Adibidez, [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) atzitzaile honek ez du mugen egiaztapenik, deitzaile bakoitzak frogatzen baitu indizea mugen barruan dagoela.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle-k MIR-en gainean, konpiladorearen tarteko adierazpenean, guztiz definitutako semantika formala du, eta funtzio-kontratuak MIR gaineko froga-betebehar bihurtzen dira. Ondoren konpiladoreak MIR x86 Linux exekutagarrietara jaisten du bere back-end egiaztatuen bidez, eta horietako bakoitzak frogatu behar du iturburu-programaren semantika gordetzen duela. Azaleko lengoaiak oraindik semantika definiturik ez duenez, front-enda fidagarritzat jotzen da Rattle iturburua MIR-era konpilatzeko.

Konpiladorea bera [AnTT-tik zuzenean abiarazten da](../../rattle/README.md#bootstrapping). Gehiago gure [mehatxu-ereduan](../../rattle/docs/THREAT_MODEL.md).

## Erakustaldiak

### Rattle

- [Egiaztatutako konpiladore bat](../../rattle/examples/exprc/README.md) adierazpen-lengoaia txiki batetik x86 exekutagarrira. Haren espezifikazioa interprete bat besterik ez da, eta teorema lerro bakarrekoa: Linux-ek igortzen dituen byteak kargatu eta exekutatzen baditu, interpreteak itzultzen duena inprimatzen dute.
- [Egiaztatutako zlib bat](../../rattle/examples/zlib/README.md) fitxategi osoak libdeflate baino 1,5x inguru azkarrago deskonprimitzen dituena, gure aldez aurreko benchmark-eko egiaztatu gabeko liburutegi azkarrena. Hiru inplementaziok 500 lerroko espezifikazio bera betetzen dute, eta AVX-512 inline assembly ere frogatuta dago.
- [Egiaztatutako izpi-trazatzaile bat](../../rattle/examples/ray_tracer/README.md): fisikatik zenbaki errealen gainean koma higikorreraino, SIMD-ra eta hariak barne frogatua. Haren espezifikazioa errendatze-ekuaziora konbergitzen dela frogatzen da, eta inplementazioa industriako izpi-trazatzaileekin lehiakorra da milioika formatan (aldez aurreko emaitzak).

### AnTT

- [Lean-en Mathlib ia osoa](../../antt/mathlib/README.md) AnTT liburutegi gisa: 230.000 teorema baino gehiago itzulita eta egiaztatuta.
- [Riemann hipotesi orokortuaren lehendik dagoen Lean froga](../../antt/mathlib/README.md), Levent Alpöge-ren froga batean oinarritua eta Claude-rekin formalizatua, 1,4 GB-ko AnTT froga-termino batera itzulita eta egiaztatuta. Zure Rattle programak egiaztatzen dituen egiaztatzaile bera ikerketa-matematikara eskalatzen da. Kontuan izan froga hau oraindik ez dela pareen artean berrikusi.

### x86 prozesadorearen eredu formala

- [Linux ereduan abiarazten da](../../x86-model/x86-examples/README.md), berrabiarazletik shell-era lau prozesadoretan. Makina birtual baten barruan bigarren Linux bat ere abiaraz dezake. Eredua exekutagarria da (Lean-en) eta benetako nukleoak exekutatzeko bezain osoa.
- [Erabiltzaile-espazioko programa osoak](../../x86-model/x86-examples/README.md) dabiltza, hala nola GCC, Python, Java JIT-ekin, nginx eta Doom. Lean ere ereduan dabil eta ereduari buruzko froga bat egiaztatzen du haren barruan exekutatzen ari dela.
- Rattle adierazpenaren Lean analogo batek, [adierazpen-lengoaia txikirako egiaztatutako konpiladore batek Lean-en](../../x86-model/x86-demo/README.md), erakusten du programak ereduaren aurka nola frogatu.

## Hasi

- Rattle-n programak idazteko, [eraiki konpiladorea](../../rattle/README.md#building-from-source) eta irakurri [gida](../../rattle/docs/GUIDE.md).
- AnTT ikasteko, irakurri [primer-a](../../antt/docs/primer.md).
- AA eredu batekin lan egiteko, eman [skills-ak](../../skills). Agent Skills formatua jarraitzen dute, beraz zure tresnaren skills direktoriora kopia daitezke.
- Binario bat x86 prozesadore-ereduan exekutatzeko, jarraitu haren [eraikitze-argibideak](../../x86-model/README.md#building) eta ikusi [erakustaldi-programak](../../x86-model/x86-examples/README.md).

## Segurtasun-oharrak

[Mehatxu-ereduak](../../rattle/docs/THREAT_MODEL.md) oinarri fidagarria eta hutsune ezagunak zerrendatzen ditu. [AnTT-ren README-k](../../antt/README.md#trusted-base) froga-egiaztatzailearen oinarri fidagarria deskribatzen du.

- AnTT-k eta Rattle-k biek dituzte hutsune ezagunak eta seguruenik gehiago. Mesedez, ez erabili bata ez bestea produkzioan.
- Rattle-ren abiarazte-tresna-katea gaur egun egiaztatu gabeko AnTT-ren mende dago, eta hura Rust tresna-katearen mende. `rattle` exekutagarriak AnTT eta musl estatikoki estekatzen dituenez, Rattle konpiladoreari buruzko teoremak ez zaizkio zorrozki aplikatzen.
- Gure frogak x86 eta Linux-en eredu batean amaitzen dira, benetakoei leial zaizkiela frogatu gabe, probatuta bakarrik. Exekuzioan ezerk egiaztatzen ez dituen ingurumenari buruzko hipotesiak egiten ditu. Adibidez, suposatzen du prozesadoreak eta nukleoak ez dutela errorerik, ez dagoela araztailerik erantsita eta inork (programak berak barne) ez duela haren memorian idazten `/proc` bidez. Ikusi [mehatxu-ereduaren laburpena](../../rattle/docs/THREAT_MODEL.md#the-machine) eta [Linux](../../x86-model/x86-user/docs/CLAIM.md) eta [prozesadorearen](../../x86-model/x86/docs/CLAIM.md) hipotesien zerrenda osoak.
- Egiaztatzeak ez du babesten eraikitze-fitxategi etsaietatik edo cache faltsutu batetik. Ez partekatu AnTT edo Bazel cachea fidatzen ez zaren pertsona edo lanekin.
- Rattle-k ez du bermerik ematen frogarik gabe eraikitako programa bati buruz.
- `tools` eta `tests`-eko script-ak sarrera fidagarrirako bakarrik dira.

## Galdera irekiak

- **Efektuak**: kontratuek esan dezakete funtzio batek zein sistema-dei egiten dituen eta panic egin edo ez amaitu dezakeen, baina aldarrikapen bakoitzak bere mekanismoa du. Azaleko lengoaian efektu-sistema batekin bateratu al daitezke?
- **Kontratuen irakurgarritasuna**: nola egin kontratuak ulergarri AnTT ezagutzen ez duten irakurleentzat? Eta nola diseinatu metodo formalak hartzeko "arrakastaren putzua"?
- **Abort-ik eza frogatzea stack eta heap gainezkatzearekin**: Rattle-ren semantikak stack eta heap gainezkatzea modelatzen du, baina oraindik ez du haiek baztertzeko biderik ematen. Nolakoak izan behar dute baliabide-mugek kontratuetan eta nola pasatu behar zaizkio back-end optimizatzaile bati?
- **Liveness eta denbora konstantea frogatzea**: amaiera frogatu dezakegu baina ezin dugu erakutsi liveness-a, ezta denborari eta alboko kanalei lotutako segurtasun-propietateak ere.
- **FFI frogatzea**: C-ra egindako deiek deklaratutako kontratua axioma gisa hartzen dute, eta ez dago emaitzazko exekutagarria estaltzen duen teoremarik. Ba al dago teoremak lengoaien artean lotzeko modu arinik?
- **Rattle nukleo-garapenerako**: Rattle ondo egokitzen da nukleo fidagarriak garatzeko, baina helburu autonomo bat, hardwarearen eredu bat eta dei-konbentzioa jarraitzen ez duten assembly stub-ak behar ditu.
- **Helburu gehiago**: nola frogatu behar dira liburutegi-crate-ak hainbat arkitektura eta sistema eragiletan? Gaur egun x86-64 Linux baino ez dugu onartzen, glibc gabe.
- **Egiaztapena eskalatzea**: gaur egun Rattle-k Linux erabiltzaile-espazioko prozesu bakarra egiaztatzen du. Nola eskalatu sistema banatu handiei buruzko teoremetara?
- **Mailakako hartzea**: nola erraztu Rattle mailaka hartzea lehendik dagoen Rust crate-grafo batean, eta JavaScript, JVM eta .NET bezalako beste ekosistemetatik?
- **Tresna-katearen eta paketeen kudeaketa**: gaur egun Rattle-k Bazel-ek kudeatutako monorepo itxurako egitura suposatzen du, eta ez du pakete-erregistrorik.

## Aitortzak

Rattle programazio-lengoaien komunitatearen hamarkadetako lanaren gainean eraikitzen da. Zor handiena honi diogu:

- **Rust**: Rattle-ren sintaxiak, mota-sistemak, MIR-ek eta liburutegi estandarrak Rust jarraitzen dute, eta gure borrow checker-ak Polonius. Gure pinning diseinua withoutboats-en idatzietatik dator, bereziki Pinned Places (withoutboats, 2024).
- **RustBelt eta haren ondorengoak**: gure programa-logika Iris-en (Jung et al., JFP 2018), RustBelt-en (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory-n (Dang et al., POPL 2020), RustHornBelt-en (Matsushita et al., PLDI 2022), RefinedRust-en (Gäher et al., PLDI 2024) eta haren jarraipenean (Gäher et al., OOPSLA 2026), eta Nola-n (Matsushita et al., PLDI 2025) eraikita dago.
- **Semantika**: gure MIR semantikak MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) eta VIP (Lepigre et al., POPL 2022) ditu oinarri.
- **Amaiera eta deadlock-ik eza**: Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) eta Ghost Signals (Reinhard et al., CAV 2021) jarraitzen ditugu.
- **Egiaztatutako konpilazioa**: gure back-end frogek CompCert (Leroy, CACM 2009) eta Concurrent CompCert (Cuellar et al., Princeton TR 2020) artikuluak jarraitzen dituzte, eta Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Konpiladoreak eta exekuzio-inguruak**: Swift-en generics ikuspegia, LLVM optimizazio asko, Zig-en datuetara bideratutako konpiladore-diseinua eta Mimalloc esleitzailearen diseinua (Leijen et al., APLAS 2019) hartu ditugu.
- **Moten teoria**: AnTT-k Cartesian cubical type theory (Angiuli et al., MSCS 2021) inplementatzen du, higher inductive types-ekin (Cavallo et al., POPL 2019). cooltt, redtt, Agda eta András Kovács-en cctt eta smalltt-n oinarritua da, eta haren liburutegiek Lean eta Mathlib jarraitzen dituzte.
- **Prozesadore eta memoria modelatzea**: x86 prozesadoreak deskribatzen dituen semantika operazional ez-determinista estandarra inplementatzen dugu. Instrukzioen semantika Intel eta AMD eskuliburuetan oinarritzen da, baita behatutako datu esperimentaletatik egindako sintesian ere, hala nola Stratified Synthesis (Heule et al., PLDI 2016). x86-TSO memoria-eredua (Sewell et al., CACM 2010) inplementatzen dugu.

Zerrenda osoetarako ikusi [Rattle-ren lan erlazionatuak](../../rattle/RELATED_WORK.md), [AnTT erreferentziak](../../antt/docs/sources.md) eta [notice](../../NOTICE).

## Eskerrik asko

Eskerrik asko, [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) eta [Latchkey](https://latchkey.dev), Open Rattle babesteagatik.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Lizentzia

Copyright 2026 Anthropic PBC

Fitxategi edo direktorio baten `NOTICE` edo lizentziak bestelakorik esan ezean, kodea [Apache License 2.0](../../LICENSE) lizentziapean dago. [`NOTICE`](../../NOTICE)-k besteen lanari buruzko oharrak zerrendatzen ditu.
