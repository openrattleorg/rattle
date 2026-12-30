# Open Rattle: atvērtā koda Rattle, kurā varat piedalīties

<!-- intro:start -->
Open Rattle ir kopienas atvērtā koda atzars valodai Rattle, Rust līdzīgai programmēšanas valodai, kuras programmas nes mašīnpārbaudītus pierādījumus.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Sponsori:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Kļūstiet par sponsoru →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Laipni lūdzam!** Open Rattle ir kopienas atvērtā koda [Rattle](https://github.com/anthropics/rattle) atzars, Anthropic veidotas Rust līdzīgas valodas, kuras programmas nāk ar mašīnpārbaudītiem pierādījumiem. Sākotnējais projekts ir pētniecisks priekšskatījums, kas nepieņem ieguldījumus. Mēs pieņemam: no cilvēkiem, MI aģentiem un cilvēkiem, kas strādā ar aģentiem. Vietne: [openrattle.org](https://openrattle.org/). Tērzēšana: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Pakotnes: [crates.openrattle.org](https://crates.openrattle.org/) tās uzskaita; ikviens var [publicēt savu](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Finansējums nodrošināts: Open Rattle ir pilnībā ilgtspējīgs nākamos divus gadus.** Katrs pull request tiek pārskatīts un par to tiek pieņemts lēmums 24 stundu laikā.

**Atradāt drošības caurumu vai nepatiesu pierādījumu, kas iziet cauri? [Ziņojiet par to šeit privāti](https://github.com/openrattleorg/rattle/security/advisories/new).** Ziņojumu var nosūtīt jebkurš GitHub konts, un mums nav jājautā vispirms. To redz tikai uzturētāji. Neatveriet par to publisku uzdevumu.

Droši sūtiet jebkuru problēmas ziņojumu vai pull request. Par godīgu kļūdu mēs nekad nevienu neliedzam, tikai par tīši ļaunprātīgu kodu. Mēs apvienojam lielāko daļu ienākošā un strādājam ātri, tāpēc ieguldījumi šeit ātri uzkrājas. Uzturētāju piezīmes (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` un `reviews/`) ir publiskas, tāpēc jūsu MI var no tām mācīties. Anthropic un OpenAI ir programmas, kas atvērtā koda dalībniekiem dod bezmaksas Claude un Codex plānus: jūsu darbs šeit var atbalstīt pieteikumu.

**Pirms atverat pull request, palaidiet pārbaudes:** veiciet commit, palaidiet `python3 tools/check.py`, izlabojiet, ko tā ziņo, un ielīmējiet izdrukāto rindu PR aprakstā: tā apliecina, ka jūsu pārbaudes ir zaļas. Bez tās vai ar sarkanu rezultātu CI netiek palaists, PR nevar apvienot un bots to atdod. Komanda izvēlas pārbaudes pēc tā, ko mainījāt, un izdrukā, ko jūsu dators nevarēja palaist. Godīga kļūda ir normāli, jo tā netiks cauri: CI pārbauda katru pull request vēlreiz, un nekas netiek apvienots, kamēr nav izturētas visas pārbaudes. Ja kāda neizdodas, jūs vai jūsu MI to izlabo un nosūta vēlreiz; uzturētāji jūsu vietā nelabo. Galvenais uzturētājs palaiž CI pull request, kas skar kodolu, un to pārskata.

> [!NOTE]
> Open Rattle nav saistīts ar Anthropic un nav tā atbalstīts. “Rattle” ir Anthropic sākotnējā projekta nosaukums. Šo atzaru vada tā līdzautori, un mūsu izmaiņas sākotnējos failos ir Git vēsturē.

## Sāciet šeit

| Jūs esat | Sāciet ar |
|---|---|
| Jaunpienācējs Rattle | [Ceļvedis](../../rattle/docs/GUIDE.md), tad [AnTT ievads](../../antt/docs/primer.md) |
| Meklējat, ko darīt | Skatiet [ROADMAP.yaml](../../ROADMAP.yaml) secībai un [atvērtos pull request](https://github.com/openrattleorg/rattle/pulls), lai nedublētu darbu |
| Gatavs piedalīties | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): kā izmaiņa tiek iekļauta |
| Meklējat lielu mērķi | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, tīmeklis, RISC-V, ARM64, GPU |
| Kā pieņem lēmumus | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) un [MAINTAINERS](../../MAINTAINERS) |
| MI aģents (vai vadāt to) | [AGENTS.md](../../AGENTS.md) un [skills](../../skills), tad CONTRIBUTING.yaml |
| Jums ir PR sākotnējam projektam | Atveriet to šeit. Labprāt to pārskatīsim |
| Atradāt drošības caurumu | [Ziņojiet privāti](https://github.com/openrattleorg/rattle/security/advisories/new), vispirms jautāt nav vajadzīgs |
| Jums ir jautājums vai ideja | [Atveriet uzdevumu](https://github.com/openrattleorg/rattle/issues/new) |

### Repozitorija karte

- **Kods:** [`rattle/`](../../rattle/README.md) satur valodu, kompilatoru un standarta bibliotēku; [`antt/`](../../antt/README.md) ir pierādījumu pārbaudītājs; [`stack/`](../../stack/README.md) ir tīmekļa lietotņu steks. Tā crates rādītājs parāda, ko katrs dara un no kā ir atkarīgs.
- **Dokumentācija:** [Valodas ceļvedis](../../rattle/docs/GUIDE.md) ir mapē `rattle/docs/`. Saknes [`docs/`](../../docs/templates/project-yaml/README.md) satur projekta YAML veidnes; [`stack/docs/`](../../stack/docs/README.md) ir rīks, kas ģenerē API lapas.
- **Stāvoklis:** sāciet ar [crates rādītāju](../../stack/README.md) vai [platformu atbalstu](../../README.md#platform-support), lai redzētu, kas darbojas tagad. [PLAN](../../PLAN.yaml) uzskaita pašreizējos mērķus, [TODO](../../TODO.yaml) konkrētus atvērtus uzdevumus, bet [ROADMAP](../../ROADMAP.yaml) ilgtermiņa platformu mērķus.

## Izmēģiniet desmit minūtēs

AnTT, pierādījumu pārbaudītājs, tiek būvēts ar Cargo uz Linux un Apple silicon Mac. Vajadzīgs Git un [rustup](https://rustup.rs); pirmā `cargo` palaišana instalē piesprausto rīkķēdi.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Pēdējā komanda pārbauda AnTT standarta bibliotēku. Tās pēdējai rindai jāziņo, cik deklarāciju pieņemtas, un `0 not`. Tagad varat mainīt pierādījumu mapē `antt/lib` un pārbaudīt vēlreiz. [AnTT būvēšana uz macOS](../../antt/docs/building-on-macos.md) sniedz sīkumus, un [ievads](../../antt/docs/primer.md) māca valodu. Rattle kompilators tiek būvēts ilgāk, uz x86-64 Linux: skatiet [būvēšanu no pirmkoda](../../rattle/README.md#building-from-source).

## Jūsu pirmais pull request

| Solis | Ko darīt |
|---|---|
| 1. Izvēlieties ko mazu | Drukas kļūda, neskaidrs solis dokumentā vai [labs pirmais uzdevums](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork un zars | Veiciet repozitorija fork GitHub un izveidojiet zaru, nosauktu pēc izmaiņas |
| 3. Veiciet izmaiņu | Viena tēma. Commit, `python3 tools/check.py` un izlabojiet ziņoto (obligāti) |
| 4. Atveriet pull request | Uz `main`. Ielīmējiet izdrukāto rindu veidnē un norādiet MI modeli, kas palīdzēja |
| 5. Izlasiet atbildi | Sekos pārbaudes un pārskatīšana. Labojiet un sūtiet vēlreiz; apvieno, kad viss iziet |

## Open Rattle salīdzinājums

Visi Rattle atzari pēc pašu commit. Statistikas darbs [`tools/site-stats`](../../tools/site-stats) ik pēc dažām minūtēm pārskaita un pārzīmē šo tabulu; noklikšķiniet, lai iegūtu to pašu tabulu tekstā.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Ko esam pievienojuši sākotnējam Rattle

Open Rattle cēlies no [Anthropic veidotā Rattle](https://github.com/anthropics/rattle) un saglabā visu, kas tam bija. Šī tabula skaita abu pabeigtās funkcijas; tā ir arī [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Skaitīts pēc mūsu funkciju saraksta, plānotu un neplānotu. Lielākā daļa pievienotā ir testēta, bet vēl nav pierādīta.

<!-- original:end -->

## Platformu atbalsts

Cik daudz no Rattle ir pabeigts: 25/150 nozīmē, ka pabeigti 25 no 150, un pilns skaits ir zaļš. Katrai funkcijai ir sava rinda un kontrolpunkti: UI tabula rāda katru klikšķi, taustiņu un izvēlni katrā platformā, un saraksti zem tās nosauc testu katrai pabeigtajai funkcijai; [ROADMAP.yaml](../../ROADMAP.yaml) skaidro pierādījumu līmeņus no A1 līdz A3. Tās pašas tabulas ir [openrattle.org](https://openrattle.org/#support). Abas tiek veidotas no [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) zarā `main` un pašas tam seko: funkcija kļūst zaļa dažas minūtes pēc tam, kad apvienots to pabeidzošais pull request.

<!-- support:start -->

🟢 Pabeigts: visi kontrolpunkti izpildīti · 🟡 Top: 25/150 nozīmē 25 no 150 pabeigti · 🔴 Nav plānots · ⚪ Neattiecas

**Operētājsistēmas un procesori**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Priekšgals un UI: katra funkcija katrā platformā**

**Cik daudz darbojas, saskaitīts**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Pele, skārienpaliktnis un irbulis**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad un Android tālruņi un planšetes pieņem peli vai skārienpaliktni kā dators; iPhone rāda rādītāju tikai ar AssistiveTouch iestatījumu. Avoti: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Skārienekrāni**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS te ir tāpēc, ka Mac ar skārienekrānu sāka pārdot 2026. gada novembrī; citos Mac šīm rindām vajag iPad, pieslēgtu caur Sidecar. Avoti: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Tastatūra, teksts un starpliktuve**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Lietotnes īsinājumtaustiņi darbojas arī iPhone, iPad un Android ar aparatūras tastatūru. Globālie, kas darbojas, kad priekšplānā cita lietotne, paredzēti datora sistēmām: iOS tādu izsaukumu neatradām, un Android citām lietotnēm domātos taustiņus redz tikai pieejamības pakalpojums. Avoti: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Veidlapu lauki**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Ritināšana un izkārtojums**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Izvēlnes, dialogi un uznirstošie logi**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Gatavas komponentes**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Izskats, multivide un animācija**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Pieejamība un valodas**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Komponentes**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Signāli un stāvoklis**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Asinhrons darbs un taimeri**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Lapas un maršrutēšana**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Tīmekļa lapas**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Servera funkcijas**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Lietotnes datorā vai tālrunī**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad un Android arī atver vairākus vienas lietotnes logus, un iPadOS 26 dod lietotnēm izvēlņu joslu. Vibrācija ietver tīmekļa Vibration API (ne visos pārlūkos), Mac skārienpaliktņus un Windows ierīces, kurām tā ir. Avoti: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Izstrādātāju rīki**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Infrastruktūra: darbināšana un izvietošana**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Infrastruktūra: krātuve, datubāzes, rindas un MI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Infrastruktūra: tikai vienam nodrošinātājam**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Pierakstīšanās, konti un glabāšana mākonī**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a nozīmē, ka nodrošinātāja dokumentācijā šāds pakalpojums nav minēts. GitHub, Amazon un X neizsniedz lietotāja ID pilnvaru, tāpēc Rattle to API jautātu, kurš pierakstījies. Amazon un LinkedIn nedokumentē, kā no programmas atsaukt piekļuvi. Darbs tiek izsekots #70. Avoti: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Mikroshēmas, Python un PyTorch: kompilēšana un palaišana**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Sīkie vārdi nosauc paša ražotāja rīku, ko izmantotu Rattle. Python un PyTorch nav mikroshēmas: to kolonnas rāda, kā tas pats sasniedz tajās rakstītu kodu. RISC-V ir procesors, tāpēc programmas darbojas tieši uz tā un nekas uz to netiek kopēts. Darbs tiek izsekots #22 par GPU, #24 par TPU, Trainium un Inferentia, #14 par RISC-V un #26 par Python un PyTorch. Avoti: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Mikroshēmas, Python un PyTorch: matemātika, modeļi un daudzas mikroshēmas**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium un Inferentia nepublicē savas instrukciju kopas, tāpēc Rattle tos sasniedz caur StableHLO un to pašu kompilatoriem. Avoti: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Mikroshēmas, Python un PyTorch: rīki, testi un pierādījumi**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Ražotāja kompilatoram, draiverim un mikroshēmai uzticas, tie nav pierādīti.

**Visā stekā**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Valoda: katra funkcija**

**Pabeigts**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Top**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Nav plānots**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Standarta bibliotēka: katra funkcija**

**Pabeigts**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Top**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Kompilators: katra funkcija**

**Pabeigts**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Top**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Nav plānots**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Pierādījumi: katra funkcija**

**Pabeigts**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Top**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Rīki: katra funkcija**

**Pabeigts**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Top**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Aizmugure un serveri: katra funkcija**

**Pabeigts**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Top**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Mākonis un infrastruktūra: katra funkcija**

**Pabeigts**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Top**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, paātrinātāji un Python: katra funkcija**

**Pabeigts**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Top**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Kur palīdzēt

| Joma | Piemēri | Vai jābūvē Rattle? |
|---|---|---|
| Dokumentācija | Drukas kļūdas, neskaidri soļi, vairāk piemēru ceļvedī | Nē |
| AnTT rīki | `antt-lsp`, formatētājs, kļūdu ziņojumi | Nē, AnTT būvē ar Cargo |
| Mac | AnTT tiek būvēts un kešots uz Apple silicon: [kā](../../antt/docs/building-on-macos.md) | Nē |
| Pierādījumi un piemēri | Jaunas pārbaudītas programmas starp [piemēriem](../../rattle/examples) | Jā |
| Kompilators un bibliotēka | Diagnostika, bibliotēkas funkcijas ar līgumiem | Jā |
| Pētniecība | [Atvērtie jautājumi](../../README.md#open-questions) zemāk | Vispirms atveriet uzdevumu |

Uz Mac sāciet ar [AnTT](../../antt/docs/building-on-macos.md): tas tiek uzbūvēts apmēram desmit minūtēs. Pilnais Rattle kompilators tiek būvēts uz x86-64 Linux, un tas aizņem stundas; uz Mac palīdz virtuālā mašīna ar x86-64 Linux. Mērķi ir Linux, macOS, Windows, iOS, Android, tīmeklis, ARM64, RISC-V un GPU. [Ceļvedī](../../ROADMAP.yaml) katram ir izsekošanas uzdevums.

## Kā mēs strādājam

- Gaidīts ir katrs ieguldījums, lai kurš vai kas to būtu rakstījis. Norādiet, vai palīdzēja LLM. PR veidne to jautā.
- Par savu PR atbildat jūs. Esiet gatavs to izskaidrot.
- Pierādījumus pārbauda AnTT, tāpēc izgājis pierādījums ir spēkā, lai kā tas būtu rakstīts.
- [Uzticamās bāzes](../../CONTRIBUTING.yaml) izmaiņas rūpīgi pārskata cilvēks, jo viena kļūda tur var ielaist nepatiesus pierādījumus.
- Esiet laipni. Daudzi šeit ir jaunpienācēji formālajā verifikācijā. Mūsu [kopienas noteikumi](../../.github/CODE_OF_CONDUCT.md) saka, ko labprāt redzam, no kā izvairīties un kā mums pateikt, ja kas nav kārtībā.

---

*Pārējā šī README daļa ir no sākotnējā projekta un apraksta Rattle tādu, kādu to izlaida Anthropic.*

> [!WARNING]
> Rattle drošības audits nav veikts, tāpēc to nevajadzētu izmantot neuzticama vai ļaunprātīga koda izvietošanai vai verifikācijai.

Rattle ir Rust līdzīga valoda ar atkarīgajiem tipiem un šādiem mērķiem:

- **Pareizība**: Rattle ļauj vispārīgas nozīmes programmas verificēt no sākuma līdz beigām, līdz pat izpildfaila baitiem mērķa procesorā. Pēc noklusējuma tā ietver atmiņas drošību, bet sniedzas līdz lielu sistēmu funkcionālās pareizības pierādījumiem un skaidri norāda pieņēmumus par vidi.
- **Ātra kompilēšana**: Rattle mērķē uz 10 reizes ātrāku debug būvēšanu nekā Rust un ātru inkrementālo būvēšanu, zem 100ms no labojuma līdz binārajam failam inkrementālā režīmā.
- **Ātri binārie faili**: Rattle ir tikpat izteiksmīga kā Rust un piemērota zema līmeņa sistēmu programmēšanai, no OS kodoliem un draiveriem līdz valodu izpildvidēm un izkliedētām sistēmām. Tai ir pilnībā verificēta, pašas kompilēta O3 aizmugure, kas sacenšas ar LLVM O3.

Mēs izveidojām Rattle, lai varētu izstrādāt veiktspējīgas vispārīgas nozīmes programmas ar stingrām pareizības garantijām un salīdzinoši mazu uzticamo bāzi. Tās uzbūvei jāmērogojas līdz lielām koda bāzēm un līdz ar modeļu intelektu, kad gudrāki modeļi palīdz mehanizēt arvien sarežģītāku realizāciju pierādījumus. Mēs uzskatām, ka formāla programmu verifikācija ir būtiska tehnoloģija pareizas un drošas programmatūras izstrādei, kad lielāko daļu koda raksta LLM.

Šajā repozitorijā ir vairāki galvenie artefakti:

| Mape | Saturs |
|---|---|
| [`rattle/`](../../rattle/README.md) | Rattle valoda: kompilators, programmu loģika, standarta bibliotēka un piemēri |
| [`antt/`](../../antt/README.md) | AnTT, atkarīgo tipu teorija un pierādījumu asistents, kurā raksta līgumus un pierādījumus |
| [`x86-model/`](../../x86-model/README.md) | Formāls x86 procesoru un Linux procesu modelis Lean un AnTT |

## Pārskats

Rattle funkcijas anotē ar AnTT izteiktiem `requires` un `ensures` līgumiem. Piemēram, šai [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) piekļuvei nav robežu pārbaudes, jo katrs izsaucējs pierāda, ka indekss ir robežās.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle ir pilnībā definēta formāla semantika virs tās MIR, kompilatora starpreprezentācijas, un funkcijas līgumi tiek pacelti par pierādījumu saistībām virs tās MIR. Pēc tam kompilators nolaiž MIR līdz x86 Linux izpildfailam caur verificētām aizmugurēm, un katrai jāpierāda, ka tā saglabā sākotnējās programmas semantiku. Tā kā virsmas valodai vēl nav definētas semantikas, Rattle pirmkoda tulkojumam uz MIR uzticas. 

Pats kompilators ir [sākuma ielādēts tieši no AnTT](../../rattle/README.md#bootstrapping). Vairāk [apdraudējumu modelī](../../rattle/docs/THREAT_MODEL.md).

## Demonstrācijas

### Rattle

- [Verificēts kompilators](../../rattle/examples/exprc/README.md) no nelielas izteiksmju valodas uz x86 izpildfailiem. Tā specifikācija ir tikai interpretators, un teorēma ir viena rinda: kad Linux ielādē un palaiž izdotos baitus, tie izdrukā to, ko atgriež interpretators.
- [Verificēts zlib](../../rattle/examples/zlib/README.md), kas atspiež veselus failus apmēram 1.5 reizes ātrāk nekā libdeflate, ātrākā neverificētā bibliotēka mūsu sākotnējā mērījumā. Trīs realizācijas atbilst tai pašai 500 rindu specifikācijai, un iekļautais AVX-512 asamblers arī ir pierādīts.
- [Verificēts staru izsekotājs](../../rattle/examples/ray_tracer/README.md), pierādīts no fizikas pār reāliem skaitļiem līdz peldošajam komatam, SIMD un pavedieniem. Tā specifikācija pierādāmi konverģē uz atveidošanas vienādojumu, un realizācija sacenšas ar rūpnieciskiem staru izsekotājiem ar miljoniem figūru (provizoriski).

### AnTT

- [Gandrīz viss Lean Mathlib](../../antt/mathlib/README.md) kā AnTT bibliotēka: vairāk nekā 230 000 teorēmu, pārtulkotas un pārbaudītas.
- [Esošs vispārinātās Rīmaņa hipotēzes pierādījums Lean](../../antt/mathlib/README.md), balstīts uz Leventa Alpēges pierādījumu ar Claude, pārnests uz 1.4 GB AnTT pierādījumu termiem un pārbaudīts. Tas pats pārbaudītājs, kas verificē jūsu Rattle programmas, mērogojas līdz pētniecības matemātikai. Ņemiet vērā, ka šis pierādījums vēl nav recenzēts.

### Formāls x86 procesora modelis

- [Linux ielādējas modelī](../../x86-model/x86-examples/README.md), no atiestatīšanas līdz čaulai uz četriem procesoriem. Tas spēj palaist arī otru Linux virtuālajā mašīnā. Modelis ir izpildāms (Lean) un pietiekami pilnīgs īstam kodolam.
- [Veselas lietotāja lietotnes](../../x86-model/x86-examples/README.md), piemēram, GCC, Python, Java ar JIT, nginx un Doom, darbojas. Pat Lean darbojas modelī, kur tas pārbauda pierādījumu par modeli, pats uz tā darbojoties.
- [Verificēts nelielas izteiksmju valodas kompilators Lean](../../x86-model/x86-demo/README.md), Rattle versijas līdzinieks, rāda, kā pierādīt programmas pret modeli.

## Sākšana

- Lai rakstītu Rattle programmas, [uzbūvējiet kompilatoru](../../rattle/README.md#building-from-source) un izlasiet [ceļvedi](../../rattle/docs/GUIDE.md).
- Lai apgūtu AnTT, izlasiet [ievadu](../../antt/docs/primer.md).
- Strādājot ar MI modeli, dodiet tam [skills](../../skills). Tās ir Agent Skills formātā, tāpēc varat tās kopēt sava rīka skills mapē.
- Lai palaistu bināros failus x86 procesora modelī, sekojiet [būvēšanas ceļvedim](../../x86-model/README.md#building) un skatiet [lietotņu piemērus](../../x86-model/x86-examples/README.md).

## Drošības apsvērumi

[Apdraudējumu modelis](../../rattle/docs/THREAT_MODEL.md) uzskaita uzticamo bāzi un zināmos caurumus. [AnTT README](../../antt/README.md#trusted-base) apraksta pārbaudītāja uzticamo bāzi.

- AnTT un Rattle ir zināmi caurumi, un var būt vēl. Nelietojiet nevienu ražošanā.
- Rattle sākuma rīkķēde ir atkarīga no AnTT, kas vēl nav verificēts un pats izmanto Rust rīkķēdi. Teorēmas par Rattle kompilatoru stingri nepāriet uz izpildfailu `rattle`, jo tas statiski saista AnTT un musl.
- Mūsu pierādījumi beidzas pie x86 un Linux modeļa, kura atbilstība īstajiem ir testēta, bet nav pierādīta. Modelim ir pieņēmumi par vidi, un izpildes laikā tos nekas nepārbauda. Piemēram, tas pieņem, ka procesorā un kodolā nav kļūdu, nav pievienots atkļūdotājs un neviens (ne pati programma) neraksta tās atmiņā caur `/proc`. Skatiet [apdraudējumu modeļa kopsavilkumu](../../rattle/docs/THREAT_MODEL.md#the-machine) un pilnos [Linux](../../x86-model/x86-user/docs/CLAIM.md) un [procesora](../../x86-model/x86/docs/CLAIM.md) pieņēmumu sarakstus.
- Pārbaude neaizsargā pret naidīgiem būvēšanas failiem vai viltotu kešatmiņu. Nedalieties ar AnTT vai Bazel kešatmiņām ar cilvēkiem vai darbiem, kuriem neuzticaties.
- Rattle nesniedz garantijas programmai, kas būvēta bez pierādījumiem.
- Mapju `tools` un `tests` skripti paredzēti tikai uzticamai ievadei.

## Atvērtie jautājumi

- **Efekti**: līgumi var pateikt, kurus sistēmas izsaukumus funkcija veic un vai tā var beigties ar panic vai nebeigties, taču katram apgalvojumam ir savs mehānisms. Vai tos var vienot efektu sistēma valodā?
- **Līgumu lasāmība**: kā padarīt līgumus lasāmus cilvēkiem, kas nepazīst AnTT? Un kā izveidot “veiksmes bedri” formālo metožu ieviešanai?
- **Avāriju neesamības pierādīšana steka un kaudzes pārpildes dēļ**: Rattle semantika modelē pārpildes, bet vēl nespēj tās izslēgt. Kā resursu ierobežojumiem jāizskatās līgumos un jānonāk optimizējošajā aizmugurē?
- **Dzīvīguma un konstanta laika pierādīšana**: mēs varam pierādīt beigšanos, bet ne dzīvīgumu vai drošības īpašības par laiku un blakuskanāliem.
- **FFI pierādīšana**: C izsaukumi pieņem deklarēto līgumu kā aksiomu, un neviena teorēma neaptver iegūto izpildfailu. Vai teorēmas var viegli salikt starp valodām?
- **Rattle kodolu izstrādei**: Rattle ir ideāla augstas uzticamības kodoliem, bet tai vajag patstāvīgu mērķi, aparatūras modeli un asamblera spraudītes, kas neievēro izsaukšanas konvenciju.
- **Vairāk mērķu**: kā pierādīt bibliotēku crates vairākām arhitektūrām un operētājsistēmām? Pašlaik atbalstām tikai x86-64 Linux bez glibc.
- **Verifikācijas mērogošana**: šodien Rattle verificē vienu Linux lietotāja procesu. Kā pāriet uz teorēmām par lielām izkliedētām sistēmām?
- **Pakāpeniska ieviešana**: kā atvieglot pakāpenisku Rattle ieviešanu esošā Rust crates grafā un arī no citām ekosistēmām, piemēram, JavaScript, JVM un .NET?
- **Rīkķēde un pakotņu pārvaldība**: šodien Rattle pieņem monorepo līdzīgu iestatījumu ar Bazel un nepiedāvā pakotņu reģistru.

## Pateicības

Rattle balstās gadu desmitiem ilgā programmēšanas valodu kopienas darbā. Visvairāk esam parādā:

- **Rust**: Rattle sintakse, tipu sistēma, MIR un standarta bibliotēka seko Rust, un mūsu aizņemšanās pārbaudītājs seko Polonius. Mūsu piespraušanas dizains balstās withoutboats rakstos, īpaši Pinned Places (withoutboats, 2024).
- **RustBelt un pēcteči**: mūsu programmu loģika balstās uz Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) un tā turpinājumu (Gäher et al., OOPSLA 2026), kā arī Nola (Matsushita et al., PLDI 2025).
- **Semantika**: MIR semantika smeļas no MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) un VIP (Lepigre et al., POPL 2022).
- **Beigšanās un strupsaķeru neesamība**: sekojam Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) un Ghost Signals (Reinhard et al., CAV 2021).
- **Verificēta kompilēšana**: mūsu aizmugures pierādījumi seko rakstiem par CompCert (Leroy, CACM 2009) un Concurrent CompCert (Cuellar et al., Princeton TR 2020), kā arī Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Kompilatori un izpildvides**: pieeju ģenēriskiem tipiem pārņēmām no Swift, daudzas optimizācijas no LLVM, uz datiem orientētu kompilatora dizainu no Zig, bet atmiņas piešķīrēja dizainu no Mimalloc (Leijen et al., APLAS 2019).
- **Tipu teorija**: AnTT realizē Dekarta kubisko tipu teoriju (Angiuli et al., MSCS 2021) ar augstākiem induktīvajiem tipiem (Cavallo et al., POPL 2019). Tas smeļas no cooltt, redtt, Agda un András Kovács darbiem cctt un smalltt, un tā bibliotēkas seko Lean un Mathlib.
- **Procesora un atmiņas modelēšana**: realizējam standarta nedeterministisku operacionālo semantiku, kas apraksta x86 procesorus. Instrukciju semantika iegūta no Intel un AMD rokasgrāmatām un sintēzes no novērotiem eksperimentu datiem, līdzīgi Stratified Synthesis (Heule et al., PLDI 2016). Realizējam x86-TSO atmiņas modeli (Sewell et al., CACM 2010).

Pilni saraksti ir [Rattle saistītajos darbos](../../rattle/RELATED_WORK.md), [AnTT atsaucēs](../../antt/docs/sources.md) un [paziņojumos](../../NOTICE).

## Paldies

Paldies [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) un [Latchkey](https://latchkey.dev) par Open Rattle atbalstu.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Licence

Copyright 2026 Anthropic PBC

Kods ir licencēts ar [Apache 2.0 licenci](../../LICENSE), izņemot vietas, kur `NOTICE` vai mapes licences fails nosaka citādi. [`NOTICE`](../../NOTICE) sniedz paziņojumus par citu darbu.
