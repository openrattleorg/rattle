# Open Rattle: de open Rattle waaraan je kunt bijdragen

<!-- intro:start -->
Open Rattle is een door de gemeenschap beheerde open fork van Rattle. Rattle is een Rust-achtige programmeertaal waarvan programma's machinaal gecontroleerde bewijzen meedragen.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Sponsors:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Word sponsor →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Welkom!** Open Rattle is de open gemeenschapsfork van [Rattle](https://github.com/anthropics/rattle), Anthropics Rust-achtige taal waarvan programma's met machinaal gecontroleerde bewijzen komen. Het origineel is een onderzoekspreview die geen bijdragen aanneemt. Wij hier wel: van mensen, van AI-agents en van mensen die met agents werken. Website: [openrattle.org](https://openrattle.org/). Chat: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Crates: [crates.openrattle.org](https://crates.openrattle.org/) noemt ze; iedereen kan [een eigen crate publiceren](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Gefinancierd: Open Rattle is de komende twee jaar volledig houdbaar.** Elke pull request wordt binnen 24 uur beoordeeld en afgehandeld.

**Een beveiligingslek gevonden, of een vals bewijs dat slaagt? [Meld het hier vertrouwelijk](https://github.com/openrattleorg/rattle/security/advisories/new).** Elk GitHub-account kan dat, je hoeft het ons niet eerst te vragen. Alleen de beheerders zien de melding. Open er alsjeblieft geen openbaar issue voor.

Stuur gerust elk issue of elke pull request in. We bannen nooit iemand om een eerlijke fout, alleen om opzettelijk kwaadaardige code. We mergen het meeste wat binnenkomt en gaan snel, dus bijdragen stapelen zich hier vlot op. De werknotities van de beheerders (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml`, `reviews/`) zijn openbaar zodat je AI ervan kan leren. Anthropic en OpenAI hebben programma's die open-sourcebijdragers gratis Claude- en Codex-abonnementen geven: je werk hier kan je aanvraag ondersteunen.

**Draai de controles voordat je een pull request opent:** commit, draai `python3 tools/check.py`, herstel wat het meldt en plak de afgedrukte regel in de beschrijving: die verklaart dat je controles slaagden. Zonder die regel, of met een rood resultaat, draait CI niet, kan de pull request niet gemerged worden en stuurt een bot hem terug. Het commando kiest de controles die bij je wijziging passen en somt op wat jouw machine niet kon draaien. Een eerlijke fout is prima, want die komt er niet door: CI controleert elke pull request opnieuw en er wordt niets gemerged voordat alles slaagt. Faalt een controle, dan herstel jij of je AI die en push je opnieuw; beheerders herstellen dat niet voor je. Bij pull requests die de kernel raken, start een kernelbeheerder CI en beoordeelt ze.

> [!NOTE]
> Open Rattle is niet verbonden aan of onderschreven door Anthropic. "Rattle" is de naam van het oorspronkelijke project van Anthropic. De fork wordt door zijn bijdragers beheerd, en onze wijzigingen aan oorspronkelijke bestanden zijn zichtbaar in de Git-geschiedenis.

## Waar te beginnen

| Jij | Begin bij |
|---|---|
| Nieuw met Rattle | De [handleiding](../../rattle/docs/GUIDE.md), daarna de [AnTT-tutorial](../../antt/docs/primer.md) |
| Zoekt iets om aan te werken | De volgorde in [ROADMAP.yaml](../../ROADMAP.yaml); tegen dubbel werk: [open pull requests](https://github.com/openrattleorg/rattle/pulls) |
| Klaar om bij te dragen | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): hoe een wijziging binnenkomt |
| Zoekt een groot doel | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, web, RISC-V, ARM64, GPU's |
| Hoe beslissingen vallen | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) en [MAINTAINERS](../../MAINTAINERS) |
| Een AI-agent (of gebruiker ervan) | [AGENTS.md](../../AGENTS.md) en de [skills](../../skills), dan CONTRIBUTING.yaml |
| Hebt een pull request bij het origineel | Open hem hier. We beoordelen hem graag |
| Een lek gevonden | [Meld vertrouwelijk](https://github.com/openrattleorg/rattle/security/advisories/new), zonder eerst te vragen |
| Een vraag of idee | [Open een issue](https://github.com/openrattleorg/rattle/issues/new) |

### Kaart van de repository

- **Code:** [`rattle/`](../../rattle/README.md) bevat de taal, compiler en standaardbibliotheek; [`antt/`](../../antt/README.md) de bewijscontroleur; [`stack/`](../../stack/README.md) de stack voor webapps. De crate-index daarvan zegt wat elke crate doet en waarvan ze afhangt.
- **Documentatie:** de [taalhandleiding](../../rattle/docs/GUIDE.md) staat in `rattle/docs/`. De hoofdmap [`docs/`](../../docs/templates/project-yaml/README.md) bevat de YAML-sjablonen van het project; [`stack/docs/`](../../stack/docs/README.md) is de generator van de API-pagina's.
- **Status:** wat nu werkt, zie je in de [crate-index](../../stack/README.md) of bij [platformondersteuning](../../README.md#platform-support). [PLAN](../../PLAN.yaml) bevat de huidige doelen, [TODO](../../TODO.yaml) het omschreven open werk, [ROADMAP](../../ROADMAP.yaml) de verdere platformdoelen.

## Probeer het in tien minuten

De AnTT-controleur bouwt met Cargo op Linux en op een Apple silicon-Mac. Je hebt Git en [rustup](https://rustup.rs) nodig; de eerste `cargo`-run installeert de vastgezette toolchain.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Het laatste commando controleert de standaardbibliotheek van AnTT. De laatste regel moet het aantal geaccepteerde declaraties en `0 not` noemen. Wijzig nu een bewijs in `antt/lib` en controleer opnieuw. [AnTT bouwen op macOS](../../antt/docs/building-on-macos.md) heeft de details, en de [tutorial](../../antt/docs/primer.md) leert je de taal. De Rattle-compiler bouwen duurt langer, op x86-64 Linux: zie [bouwen vanuit de broncode](../../rattle/README.md#building-from-source).

## Je eerste pull request

| Stap | Wat je doet |
|---|---|
| 1. Kies iets kleins | Een typfout, verwarrende stap of [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork en branch | Fork op GitHub, maak een branch met de naam van de wijziging |
| 3. Doe de wijziging | Eén onderwerp. Commit, `python3 tools/check.py`, herstel (verplicht) |
| 4. Open een pull request | Naar `main`. Plak de afgedrukte regel, noem de AI als die hielp |
| 5. Lees het antwoord | Controles en review volgen. Herstel en push; merge als alles slaagt |

## Open Rattle vergeleken

Alle forks van Rattle gerangschikt op eigen commits. De statistiektaak in [`tools/site-stats`](../../tools/site-stats) telt ze elke paar minuten opnieuw en tekent deze tabel; klik voor dezelfde tabel als tekst.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Wat we aan de oorspronkelijke Rattle hebben toegevoegd

Open Rattle begint bij [Anthropics Rattle](https://github.com/anthropics/rattle) en behoudt alles wat erin zit. De tabel telt de voltooide functies in beide; ze staat ook op [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

De tellingen gaan over onze functielijst, gepland en niet. Het meeste dat is toegevoegd, is getest, nog niet bewezen.

<!-- original:end -->

## Platformondersteuning

Hoe compleet Rattle is in cijfers: 25/150 betekent 25 van 150 klaar, volledig klaar is groen. Elke functie heeft een rij met controlepunten: de UI-tabel toont elke klik, toets en menu op elk platform, de lijsten eronder noemen de test achter elke voltooide functie, en de bewijsniveaus A1–A3 worden uitgelegd in [ROADMAP.yaml](../../ROADMAP.yaml). Dezelfde tabellen staan op [openrattle.org](https://openrattle.org/#support). Beide worden uit [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) op `main` gebouwd en volgen die automatisch: een functie wordt groen enkele minuten nadat de pull request die haar afmaakt is gemerged.

<!-- support:start -->

🟢 klaar: alle punten geslaagd · 🟡 bezig: 25/150 betekent 25 van 150 klaar · 🔴 niet gepland · ⚪ niet van toepassing

**Besturingssystemen en processors**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Frontend: elke functie op elk platform**

**Hoeveel werkt, in cijfers**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Muis, trackpad en pen**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad en Android-telefoons en -tablets accepteren een muis of trackpad zoals een computer; iPhone toont alleen met de AssistiveTouch-instelling een aanwijzer. Bronnen: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Aanraakschermen**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS staat hier omdat er sinds november 2026 Macs met aanraakscherm te koop zijn; op andere Macs vragen deze rijen een iPad gekoppeld via Sidecar. Bronnen: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Toetsenbord, tekst en klembord**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Sneltoetsen binnen de app werken ook op iPhone, iPad en Android met een fysiek toetsenbord. Globale sneltoetsen, die werken terwijl een andere app vooraan staat, zijn voor computers: we vonden er geen iOS-aanroep voor, en op Android ziet alleen een accessibility service de toetsen van andere apps. Bronnen: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Formuliervelden**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Scrollen en lay-out**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Menu's, dialogen en pop-ups**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Kant-en-klare componenten**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Uiterlijk, media en beweging**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Toegankelijkheid en talen**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Componenten**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Signals en state**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Asynchroon werk en timers**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Pagina's en routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Webpagina's**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Serverfuncties**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Apps voor computer en telefoon**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad en Android openen ook meerdere vensters van één app, en op iPadOS 26 hebben apps een menubalk. Trillen werkt met de Vibration API op het web (niet in elke browser), op Mac-trackpads en op Windows-hardware die het ondersteunt. Bronnen: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Ontwikkeltools**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Infrastructuur: draaien en uitrollen**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Infrastructuur: opslag, databases, wachtrijen en AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Infrastructuur: bij slechts één aanbieder**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Inloggen, accounts en cloudopslag**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a betekent dat de documentatie van de aanbieder de dienst niet noemt. GitHub, Amazon en X geven geen ID-token van de gebruiker uit, dus Rattle vraagt hun API's wie er is ingelogd. Amazon en LinkedIn documenteren niet hoe je toegang vanuit een programma intrekt. Het werk wordt bijgehouden in #70. Bronnen: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Chips, Python en PyTorch: compileren en draaien**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

De kleine regel noemt de tools van de fabrikant die Rattle gaat gebruiken. Python en PyTorch zijn geen chips: hun kolommen tonen hoe dezelfde opdracht daar de code bereikt. RISC-V is een processor, dus programma's draaien er direct op en er wordt niets naartoe gekopieerd. Het werk wordt bijgehouden in #22 voor GPU's, #24 voor TPU, Trainium en Inferentia, #14 voor RISC-V en #26 voor Python en PyTorch. Bronnen: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Chips, Python en PyTorch: wiskunde, modellen en veel chips**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium en Inferentia publiceren hun instructiesets niet, dus Rattle bereikt ze via StableHLO en hun compilers. Bronnen: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Chips, Python en PyTorch: tools, tests en bewijzen**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

De compiler, driver en chip van de fabrikant worden vertrouwd, niet bewezen.

**In het hele ecosysteem**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Taal: alle functies**

**Klaar**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Bezig**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Niet gepland**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Standaardbibliotheek: alle functies**

**Klaar**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Bezig**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Compiler: alle functies**

**Klaar**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Bezig**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Niet gepland**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Bewijzen: alle functies**

**Klaar**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Bezig**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Tooling: alle functies**

**Klaar**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Bezig**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend en servers: alle functies**

**Klaar**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Bezig**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud en infrastructuur: alle functies**

**Klaar**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Bezig**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU's, versnellers en Python: alle functies**

**Klaar**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Bezig**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Waar hulp het meest oplevert

| Gebied | Voorbeelden | Rattle bouwen nodig? |
|---|---|---|
| Documentatie | Typfouten, onduidelijke stappen, nieuwe voorbeelden | Nee |
| AnTT-tooling | `antt-lsp`, formatter, foutmeldingen | Nee, AnTT bouwt met Cargo |
| Mac | AnTT bouwt en cachet op Apple silicon: [hoe](../../antt/docs/building-on-macos.md) | Nee |
| Bewijzen en voorbeelden | Nieuwe geverifieerde programma's in de [voorbeelden](../../rattle/examples) | Ja |
| Compiler en bibliotheek | Diagnostiek, bibliotheekfuncties met contracten | Ja |
| Onderzoek | De [open problemen](../../README.md#open-questions) hieronder | Open eerst een issue |

Begin op een Mac met [AnTT](../../antt/docs/building-on-macos.md): het bouwt in ongeveer tien minuten. De volledige Rattle-compiler bouwt op x86-64 Linux en dat duurt uren; op een Mac volstaat een virtuele x86-64 Linux-machine. Het doel is Linux, macOS, Windows, iOS, Android, web, ARM64, RISC-V en GPU's. De [roadmap](../../ROADMAP.yaml) heeft voor elk een tracking-issue.

## Hoe we werken

- Bijdragen zijn welkom, wie of wat ze ook schreef. Zeg het als een taalmodel hielp. De pull request-sjabloon vraagt ernaar.
- Jij bent verantwoordelijk voor je pull request. Wees bereid hem uit te leggen.
- AnTT verifieert bewijzen, dus een bewijs dat slaagt telt, hoe het ook geschreven is.
- Wijzigingen aan de [vertrouwde basis](../../CONTRIBUTING.yaml) worden zorgvuldig door een mens beoordeeld, omdat één fout daar valse bewijzen doorlaat.
- Wees aardig. Veel mensen hier zijn nieuw in formele verificatie. De [gedragscode](../../.github/CODE_OF_CONDUCT.md) zegt wat we verwelkomen, wat je vermijdt en hoe je ons een probleem meldt.

---

*De rest van dit bestand komt uit het origineel en beschrijft Rattle zoals Anthropic het uitbracht.*

> [!WARNING]
> Rattle heeft geen beveiligingsaudit gehad en hoort niet gebruikt te worden om onbetrouwbare of kwaadaardige code uit te rollen of te verifiëren.

Rattle is een Rust-achtige dependently typed taal met de volgende doelen:

- **Correctheid**: Rattle maakt volledige verificatie van algemene programma's mogelijk tot aan de bytes van het uitvoerbare bestand op de doel-CPU. Geheugenveiligheid staat standaard aan, het schaalt tot bewijzen van functionele correctheid voor grote systemen en benoemt de aannames over de omgeving expliciet.
- **Snel compileren**: Rattle mikt op 10× snellere debug-builds dan Rust en snelle incrementele builds: minder dan 100ms van bewerking tot binary in incrementele modus.
- **Snelle binaries**: Rattle is even expressief als Rust en geschikt voor systeemprogrammeren op laag niveau, van kernels en drivers tot taalruntimes en gedistribueerde systemen. Het heeft een eigen volledig geverifieerde O3-backend die met LLVM O3 kan wedijveren.

We hebben Rattle gemaakt zodat snelle algemene programma's ontwikkeld kunnen worden met sterke correctheidsgaranties en een relatief kleine vertrouwde basis. Het is ontworpen om mee te groeien met grotere codebases en slimmere modellen: slimmere modellen helpen bewijzen van steeds complexere implementaties te mechaniseren. Wij geloven dat formele verificatie een kerntechniek is voor correcte en veilige software wanneer taalmodellen de meeste code schrijven.

De repository heeft de volgende hoofdonderdelen:

| Map | Inhoud |
|---|---|
| [`rattle/`](../../rattle/README.md) | De taal Rattle: compiler, programmalogica, standaardbibliotheek, voorbeelden |
| [`antt/`](../../antt/README.md) | AnTT: dependent type theory en bewijsassistent voor contracten en bewijzen |
| [`x86-model/`](../../x86-model/README.md) | Een formeel model van x86-processors en Linux-processen, in Lean en AnTT |

## Een rondleiding

Rattle-functies hebben contracten met `requires` en `ensures`, geschreven in AnTT. Zo heeft [deze `Vec`-accessor](../../rattle/tests/programs/vec/vec/src/lib.rt) geen bounds check, omdat elke aanroeper bewijst dat de index binnen bereik is.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle heeft een volledig gedefinieerde formele semantiek voor MIR, de tussenrepresentatie van de compiler, en de contracten van een functie worden bewijsverplichtingen op haar MIR. De compiler verlaagt MIR daarna via geverifieerde backends naar een x86 Linux-uitvoerbestand, en elke backend moet bewijzen dat de semantiek van het bronprogramma behouden blijft. De oppervlaktetaal heeft nog geen gedefinieerde semantiek, dus de verlaging van Rattle-bron naar MIR door de frontend wordt vertrouwd.

De compiler zelf wordt [direct vanuit AnTT gebootstrapt](../../rattle/README.md#bootstrapping). Lees meer in het [dreigingsmodel](../../rattle/docs/THREAT_MODEL.md).

## Demonstraties

### Rattle

- Een [geverifieerde compiler](../../rattle/examples/exprc/README.md) van een kleine expressietaal naar x86-uitvoerbestanden. De specificatie is alleen een interpreter en de stelling is één regel: wanneer Linux de uitvoerbytes laadt en draait, drukken ze af wat de interpreter teruggeeft.
- Een [geverifieerde zlib-bibliotheek](../../rattle/examples/zlib/README.md) decomprimeert hele bestanden ongeveer 1,5× sneller dan libdeflate, de snelste niet-geverifieerde bibliotheek in onze voorlopige metingen. Drie implementaties voldoen aan één specificatie van 500 regels, en zelfs de inline AVX-512-assembly is bewezen.
- Een [geverifieerde raytracer](../../rattle/examples/ray_tracer/README.md) is bewezen van de fysica over reële getallen tot aan drijvende komma, SIMD en threads. De specificatie convergeert bewijsbaar naar de renderingvergelijking, en de implementatie kan op miljoenen vormen met productietracers meekomen (voorlopig).

### AnTT

- [Bijna heel Leans Mathlib](../../antt/mathlib/README.md) als AnTT-bibliotheek: meer dan 230.000 stellingen, vertaald en gecontroleerd.
- Een [bestaand Lean-bewijs van de gegeneraliseerde Riemannhypothese](../../antt/mathlib/README.md), voortbouwend op het bewijs van Levent Alpöge met Claude, is vertaald naar 1,4 GB aan AnTT-termen en gecontroleerd. Dezelfde controleur als voor je Rattle-programma's reikt tot onderzoekswiskunde. Let op: dit bewijs is nog niet door vakgenoten beoordeeld.

### Een formeel model van de x86-processor

- Het [model boot Linux](../../x86-model/x86-examples/README.md), van reset tot shell op vier CPU's. Het kan een tweede Linux in een virtuele machine booten. Het model is uitvoerbaar (in Lean) en compleet genoeg om een echte kernel te draaien.
- [Volledige gebruikersapplicaties](../../x86-model/x86-examples/README.md) draaien: GCC, Python, Java met JIT, nginx en Doom. Zelfs Lean draait op het model en controleert daarop een bewijs over het model zelf.
- Een [in Lean geverifieerde compiler voor een kleine expressietaal](../../x86-model/x86-demo/README.md), de tweeling van die in Rattle, laat zien hoe programma's tegen het model worden bewezen.

## Aan de slag

- Om Rattle-programma's te schrijven, [bouw je de compiler](../../rattle/README.md#building-from-source) en lees je de [handleiding](../../rattle/docs/GUIDE.md).
- Om AnTT te leren, lees je de [tutorial](../../antt/docs/primer.md).
- Werk je met een AI-model, geef het dan de [skills](../../skills). Ze hebben het Agent Skills-formaat, dus je kunt ze naar de skills-map van je tool kopiëren.
- Om binaries op het x86-CPU-model te draaien, volg je de [bouwinstructies](../../x86-model/README.md#building) en bekijk je de [demo-apps](../../x86-model/x86-examples/README.md).

## Beveiligingsoverwegingen

Het [dreigingsmodel](../../rattle/docs/THREAT_MODEL.md) noemt de vertrouwde basis en bekende gaten. De vertrouwde basis van de bewijscontroleur staat in de [README van AnTT](../../antt/README.md#trusted-base).

- Zowel AnTT als Rattle hebben bekende gaten en er kunnen er meer zijn. Gebruik ze alsjeblieft niet in productie.
- De bootstrap van de Rattle-toolchain steunt op AnTT, dat nog niet geverifieerd is en de Rust-toolchain gebruikt. Stellingen over de Rattle-compiler gaan niet strikt over op het uitvoerbestand `rattle`, omdat het statisch met AnTT en musl is gelinkt.
- Onze bewijzen eindigen bij een model van x86 en Linux, waarvan de overeenkomst met de werkelijkheid getest is, niet bewezen. Het model neemt dingen over de omgeving aan die niets tijdens het draaien controleert. Bijvoorbeeld: dat processor en kernel foutloos zijn, dat er geen debugger is aangekoppeld en dat niemand (ook het programma zelf niet) via `/proc` in zijn geheugen schrijft. Zie de [samenvatting van het dreigingsmodel](../../rattle/docs/THREAT_MODEL.md#the-machine) en de volledige lijsten met aannames over [Linux](../../x86-model/x86-user/docs/CLAIM.md) en de [processor](../../x86-model/x86/docs/CLAIM.md).
- De controle beschermt niet tegen vijandige buildbestanden of een vervalste cache. Deel geen AnTT- of Bazel-caches met mensen of taken die je niet vertrouwt.
- Rattle garandeert niets voor programma's die zonder bewijzen zijn gebouwd.
- Scripts in de mappen `tools` en `tests` zijn alleen voor vertrouwde invoer.

## Open problemen

- **Effecten**: contracten kunnen zeggen welke syscalls een functie doet en of ze kan panieken of niet eindigt, maar elke bewering heeft haar eigen mechanisme. Kunnen die met een effectsysteem in de oppervlaktetaal verenigd worden?
- **Leesbaarheid van contracten**: hoe maken we contracten begrijpelijk voor wie AnTT niet kent? Hoe bouwen we een "pit of success" voor het gebruik van formele methoden?
- **Bewijzen dat stack of heap niet uitgeput crasht**: de Rattle-semantiek modelleert dit maar sluit het nog niet uit. Hoe zien resourcelimieten er in contracten uit en hoe gaan ze naar de optimaliserende backend?
- **Liveness en constante tijd bewijzen**: we kunnen terminatie bewijzen, nog geen liveness of veiligheidseigenschappen rond timing en zijkanalen.
- **Bewijzen voor FFI**: C-aanroepen nemen het opgegeven contract als axioma, en geen stelling dekt de uiteindelijke binary. Kunnen stellingen uit verschillende talen makkelijk gekoppeld worden?
- **Rattle voor kernelontwikkeling**: Rattle is ideaal voor kernels met hoge zekerheid, maar daarvoor zijn een zelfstandig doel, een hardwaremodel en assemblystukken buiten de aanroepconventie nodig.
- **Meer doelen**: hoe bewijs je bibliotheekcrates voor verschillende architecturen en besturingssystemen? Nu wordt alleen x86-64 Linux zonder glibc ondersteund.
- **Verificatie opschalen**: vandaag verifieert Rattle één Linux-gebruikersproces. Hoe komen we tot stellingen over grote gedistribueerde systemen?
- **Geleidelijke adoptie**: hoe maken we het makkelijk om Rattle stap voor stap over te nemen in de bestaande Rust-crategraaf en vanuit ecosystemen als JavaScript, de JVM en .NET?
- **Tooling en pakketten**: Rattle gaat nog uit van een door Bazel beheerde monorepo en heeft geen pakketregister.

## Dankwoord

Rattle bouwt op decennia werk van de gemeenschap rond programmeertalen. We danken het meest aan:

- **Rust**: de syntaxis, het typesysteem, MIR en de standaardbibliotheek van Rattle volgen Rust, en de borrow checking volgt Polonius. Het pinning-ontwerp komt uit de teksten van withoutboats, vooral Pinned Places (withoutboats, 2024).
- **RustBelt en opvolgers**: onze programmalogica bouwt op Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024), het vervolg daarop (Gäher et al., OOPSLA 2026) en Nola (Matsushita et al., PLDI 2025).
- **Semantiek**: de MIR-semantiek leunt op MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) en VIP (Lepigre et al., POPL 2022).
- **Terminatie en deadlockvrijheid**: we volgen Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) en Ghost Signals (Reinhard et al., CAV 2021).
- **Geverifieerde compilatie**: onze backendbewijzen volgen de papers over CompCert (Leroy, CACM 2009) en Concurrent CompCert (Cuellar et al., Princeton TR 2020), en Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Compilers en runtimes**: we namen de stijl van generics van Swift, veel optimalisaties van LLVM, het datagerichte compilerontwerp van Zig en het allocatorontwerp van Mimalloc (Leijen et al., APLAS 2019).
- **Typetheorie**: AnTT implementeert Cartesian cubical type theory (Angiuli et al., MSCS 2021) met hogere inductieve types (Cavallo et al., POPL 2019). Het leunt op cooltt, redtt, Agda, cctt en smalltt van András Kovács, en de bibliotheken volgen Lean en Mathlib.
- **Processor- en geheugenmodellering**: we implementeren de standaard niet-deterministische operationele semantiek van x86-processors. De instructiesemantiek steunt op de handleidingen van Intel en AMD en op synthese van waargenomen experimentele gegevens, vergelijkbaar met Stratified Synthesis (Heule et al., PLDI 2016). Het geheugenmodel is x86-TSO (Sewell et al., CACM 2010).

Volledige lijsten: [verwant werk van Rattle](../../rattle/RELATED_WORK.md), [referenties van AnTT](../../antt/docs/sources.md) en [notices](../../NOTICE).

## Dank

Dank aan [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) en [Latchkey](https://latchkey.dev) voor het steunen van Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Licentie

Copyright 2026 Anthropic PBC

De code valt onder de [Apache License 2.0](../../LICENSE), tenzij het bestand `NOTICE` of de licentie van een map anders zegt. [`NOTICE`](../../NOTICE) legt de vermeldingen over andermans werk vast.
