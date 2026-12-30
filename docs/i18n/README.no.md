# Open Rattle: åpen kildekode-Rattle du kan bidra til

<!-- intro:start -->
Open Rattle er fellesskapets åpne fork av Rattle, et Rust-lignende programmeringsspråk der programmene bærer maskinsjekkede bevis.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Sponsorer:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Bli sponsor →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Velkommen!** Open Rattle er fellesskapets åpne fork av [Rattle](https://github.com/anthropics/rattle), det Rust-lignende språket fra Anthropic der programmene kommer med maskinsjekkede bevis. Originalen er en forskningsforhåndsvisning som ikke tar imot bidrag. Det gjør vi: fra mennesker, fra KI-agenter og fra folk som jobber med agenter. Nettsted: [openrattle.org](https://openrattle.org/). Chat: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Pakker: [crates.openrattle.org](https://crates.openrattle.org/) lister dem opp; hvem som helst kan [publisere en](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Finansieringen er sikret: Open Rattle er fullt ut bærekraftig de neste to årene.** Hver pull request sjekkes og får en avgjørelse innen 24 timer.

**Har du funnet et sikkerhetshull eller et falskt bevis som går gjennom? [Rapporter det privat her](https://github.com/openrattleorg/rattle/security/advisories/new).** Alle GitHub-kontoer kan sende en rapport, og du trenger ikke spørre oss først. Bare vedlikeholderne ser den. Ikke åpne en offentlig issue om det.

Send gjerne inn en hvilken som helst issue eller pull request. Vi utestenger aldri noen for en ærlig feil, bare for kode som er skadelig med hensikt. Vi fletter det meste som kommer inn og beveger oss raskt, så bidragene summerer seg fort her. Vedlikeholdernes egne notater (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` og `reviews/`) er offentlige, så KI-en din kan lære av dem. Anthropic og OpenAI har programmer som gir bidragsytere til åpen kildekode gratis Claude- og Codex-abonnementer: arbeidet ditt her kan styrke søknaden din.

**Kjør sjekkene før du åpner en pull request:** gjør en commit, kjør `python3 tools/check.py`, rett det den melder, og lim linjen den skriver ut inn i PR-beskrivelsen: den erklærer at sjekkene dine er grønne. Uten den, eller med rødt svar, starter ikke CI, PR-en kan ikke flettes, og en bot sender den tilbake til deg. Kommandoen velger sjekkene for det du har endret, og lister opp det maskinen din ikke kunne kjøre. En ærlig feil går bra, for den slipper ikke gjennom: CI sjekker hver pull request på nytt, og ingenting flettes før alle sjekker er bestått. Når en feiler, retter du eller KI-en din det og pusher igjen; vedlikeholderne retter det ikke for deg. En kjernevedlikeholder starter CI på en pull request som berører kjernen, og går gjennom den.

> [!NOTE]
> Open Rattle er ikke tilknyttet eller støttet av Anthropic. "Rattle" er navnet på Anthropics opprinnelige prosjekt. Denne forken drives av bidragsyterne sine, og endringene våre i originalens filer ligger i Git-historikken.

## Start her

| Du er | Start med |
|---|---|
| Ny i Rattle | [Guiden](../../rattle/docs/GUIDE.md), deretter [AnTT-innføringen](../../antt/docs/primer.md) |
| Ute etter noe å gjøre | Se rekkefølgen i [ROADMAP.yaml](../../ROADMAP.yaml) og [åpne pull requests](https://github.com/openrattleorg/rattle/pulls) for å unngå dobbeltarbeid |
| Klar til å bidra | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): slik kommer en endring inn |
| Ute etter et stort mål | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, web, RISC-V, ARM64, GPU-er |
| Interessert i hvordan ting avgjøres | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) og [MAINTAINERS](../../MAINTAINERS) |
| En KI-agent (eller styrer en) | [AGENTS.md](../../AGENTS.md) og [ferdighetene](../../skills), deretter CONTRIBUTING.yaml |
| En med en PR mot originalen | Åpne den her i stedet. Vi vil gjerne gå gjennom den |
| En som har funnet et sikkerhetshull | [Rapporter det privat](https://github.com/openrattleorg/rattle/security/advisories/new), uten å spørre først |
| En med et spørsmål eller en idé | [Åpne en issue](https://github.com/openrattleorg/rattle/issues/new) |

### Kart over repositoriet

- **Kode:** [`rattle/`](../../rattle/README.md) inneholder språket, kompilatoren og standardbiblioteket; [`antt/`](../../antt/README.md) er bevissjekkeren; [`stack/`](../../stack/README.md) er webapplikasjonsstakken. Crate-indeksen der viser hva hver crate gjør, og hva den avhenger av.
- **Dokumentasjon:** [Språkguiden](../../rattle/docs/GUIDE.md) ligger under `rattle/docs/`. Rotmappen [`docs/`](../../docs/templates/project-yaml/README.md) inneholder prosjektets YAML-maler; [`stack/docs/`](../../stack/docs/README.md) er verktøyet som lager API-sidene.
- **Status:** Start med [crate-indeksen](../../stack/README.md) eller [plattformstøtten](../../README.md#platform-support) for å se hva som virker nå. [PLAN](../../PLAN.yaml) lister opp dagens mål, [TODO](../../TODO.yaml) lister opp konkrete åpne oppgaver, og [ROADMAP](../../ROADMAP.yaml) kartlegger plattformmål på lengre sikt.

## Prøv det på ti minutter

Bevissjekkeren AnTT bygges med Cargo på Linux og på Macer med Apple silicon. Du trenger Git og [rustup](https://rustup.rs); den første `cargo`-kjøringen installerer den låste verktøykjeden.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Den siste kommandoen sjekker standardbiblioteket til AnTT. Den siste linjen skal si hvor mange deklarasjoner som ble godkjent, og `0 not`. Nå kan du endre et bevis under `antt/lib` og sjekke det på nytt. [Å bygge AnTT på macOS](../../antt/docs/building-on-macos.md) har detaljene, og [innføringen](../../antt/docs/primer.md) lærer deg språket. Rattle-kompilatoren er et lengre bygg, på x86-64 Linux: se [å bygge fra kildekoden](../../rattle/README.md#building-from-source).

## Din første pull request

| Trinn | Hva du gjør |
|---|---|
| 1. Velg én liten ting | En skrivefeil, et uklart trinn i dokumentasjonen eller en [god første issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork og lag en gren | Fork dette repositoriet på GitHub, og lag en gren oppkalt etter endringen |
| 3. Gjør endringen | Ett tema. Gjør en commit, kjør `python3 tools/check.py` og rett det den melder (påkrevd) |
| 4. Åpne pull requesten | Mot `main`. Lim linjen kommandoen skrev ut inn i malen, og si hvilken KI-modell som hjalp, hvis noen gjorde det |
| 5. Les svaret | Du får sjekker og en gjennomgang. Rett det de finner, og push igjen; den flettes når alt er bestått |

## Slik står Open Rattle seg

Alle forker av Rattle, rangert etter egne commits. Statistikkjobben i [`tools/site-stats`](../../tools/site-stats) teller på nytt og tegner tabellen om igjen med få minutters mellomrom; klikk på den for å se samme tabell som tekst.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Det vi har lagt til i opprinnelige Rattle

Open Rattle tar utgangspunkt i [Anthropics Rattle](https://github.com/anthropics/rattle) og beholder alt den hadde. Denne tabellen teller de ferdige funksjonene i begge; tabellen finnes også på [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Talt på vår egen funksjonsliste, planlagt eller ikke. Det meste av det vi har lagt til, er testet, ikke bevist ennå.

<!-- original:end -->

## Plattformstøtte

Hvor mye av Rattle som er ferdig, talt: 25/150 betyr at 25 av 150 er gjort, og full telling er grønn. Hver funksjon har sin egen rad og sine sjekkpunkter: UI-tabellen viser hvert klikk, hver tast og hver meny på hver plattform, og listene under den navngir testen bak hver ferdige funksjon; [ROADMAP.yaml](../../ROADMAP.yaml) forklarer bevisnivåene A1 til A3. De samme tabellene finnes på [openrattle.org](https://openrattle.org/#support). Begge lages fra [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) på `main` og følger den av seg selv: en funksjon blir grønn få minutter etter at pull requesten som fullfører den, har landet.

<!-- support:start -->

🟢 Ferdig: alle sjekkpunkter er gjort · 🟡 Under utvikling: 25/150 betyr at 25 av 150 er gjort · 🔴 Ikke planlagt · ⚪ Ikke aktuelt

**Operativsystemer og prosessorer**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Frontend og UI: alle funksjoner på alle plattformer**

**Hvor mye som virker, talt**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Mus, styreflate og penn**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad og Android-telefoner og -nettbrett tar imot mus eller styreflate slik en datamaskin gjør; en iPhone viser en peker bare via innstillingen AssistiveTouch. Kilder: [Apple, pekerinteraksjoner](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, pekere på iPhone](https://support.apple.com/en-us/111775), [Android, inndata på store skjermer](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Berøringsskjermer**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS er med fordi Macer med berøringsskjerm kom i salg i november 2026; på andre Macer krever disse radene en iPad koblet til med Sidecar. Kilder: [Apple, bevegelser](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, design for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Tastatur, tekst og utklippstavle**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Snarveier inne i en app virker også på iPhone, iPad og Android med fysisk tastatur. Globale snarveier, som virker mens en annen app er fremst, gjelder datamaskinsystemer: vi fant ikke noe iOS-kall for dem, og på Android er det bare en tilgjengelighetstjeneste som ser taster ment for andre apper. Kilder: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, tastatursnarveier](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts-portalen](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Skjemafelt**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Rulling og layout**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Menyer, dialogbokser og sprettoppvinduer**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Ferdige komponenter**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Utseende, medier og animasjon**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Tilgjengelighet og språk**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Komponenter**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Signaler og tilstand**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Asynkront arbeid og tidtakere**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Sider og ruting**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Nettsider**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Serverfunksjoner**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Apper på datamaskin eller telefon**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad og Android åpner også flere vinduer av samme app, og iPadOS 26 har en menylinje for apper. Vibrasjon dekker nettets Vibration API (ikke i alle nettlesere), Mac-styreflater og Windows-enheter som har det. Kilder: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, flere vinduer](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptikk](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Utviklerverktøy**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Infra: kjøring og utrulling**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Infra: lagring, databaser, køer og KI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Infra: bare hos én leverandør**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Innlogging, kontoer og lagring i skyen**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a betyr at leverandørens egen dokumentasjon ikke viser noen slik tjeneste. GitHub, Amazon og X gir ikke noe ID-token for en bruker, så Rattle ville spørre API-et deres om hvem som logget inn. Amazon og LinkedIn dokumenterer ingen måte å trekke tilbake tilgang på fra et program. Arbeidet spores i #70. Kilder: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games-lagringer](https://developer.android.com/games/pgs/savedgames), [Game Center-lagringer](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive-appmappe](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox-lagring](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Brikker, Python og PyTorch: kompiler og kjør**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

De små ordene navngir produsentens eget verktøy som Rattle ville brukt. Python og PyTorch er ikke brikker: kolonnene deres viser hvordan det samme når kode skrevet i dem. RISC-V er en prosessor, så programmer kjører direkte på den, og ingenting kopieres til den. Arbeidet spores i #22 for GPU-er, #24 for TPU, Trainium og Inferentia, #14 for RISC-V og #26 for Python og PyTorch. Kilder: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synkroniseringshendelser](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Brikker, Python og PyTorch: matematikk, modeller og mange brikker**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium og Inferentia publiserer ikke instruksjonssettene sine, så Rattle når dem gjennom StableHLO og deres egne kompilatorer. Kilder: [AMD ROCm, versjonsmerknader](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch på Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Brikker, Python og PyTorch: verktøy, tester og bevis**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Produsentens kompilator, driver og brikke stoles det på, de er ikke bevist.

**Gjennom hele stakken**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Språket: alle funksjoner**

**Ferdig**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Under utvikling**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Ikke planlagt**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Standardbiblioteket: alle funksjoner**

**Ferdig**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Under utvikling**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Kompilatoren: alle funksjoner**

**Ferdig**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Under utvikling**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Ikke planlagt**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Bevis: alle funksjoner**

**Ferdig**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Under utvikling**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Verktøy: alle funksjoner**

**Ferdig**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Under utvikling**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend og servere: alle funksjoner**

**Ferdig**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Under utvikling**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Sky og infrastruktur: alle funksjoner**

**Ferdig**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Under utvikling**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU-er, akseleratorer og Python: alle funksjoner**

**Ferdig**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Under utvikling**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Gode steder å hjelpe til

| Område | Eksempler | Krever det et Rattle-bygg? |
|---|---|---|
| Dokumentasjon | Skrivefeil, uklare trinn, flere eksempler i guiden | Nei |
| AnTT-verktøy | `antt-lsp`, formaterer, feilmeldinger | Nei, AnTT bygges med Cargo |
| Mac | AnTT bygges og mellomlagrer på Apple silicon: [slik](../../antt/docs/building-on-macos.md) | Nei |
| Bevis og eksempler | Nye verifiserte programmer blant [eksemplene](../../rattle/examples) | Ja |
| Kompilator og bibliotek | Diagnostikk, bibliotekfunksjoner med kontrakter | Ja |
| Forskning | De [åpne spørsmålene](../../README.md#open-questions) nedenfor | Åpne en issue først |

På en Mac: start med [AnTT](../../antt/docs/building-on-macos.md): den bygges på omtrent ti minutter. Hele Rattle-kompilatoren bygges på x86-64 Linux og tar timer; på en Mac fungerer en virtuell x86-64 Linux-maskin. Målet er Linux, macOS, Windows, iOS, Android, nettet, ARM64, RISC-V og GPU-er. [Veikartet](../../ROADMAP.yaml) har en sporingsissue for hver.

## Slik jobber vi

- Alle bidrag er velkomne, uansett hvem eller hva som skrev dem. Si fra hvis en LLM hjalp. PR-malen spør.
- Du har ansvaret for din PR. Vær klar til å forklare den.
- Bevis sjekkes av AnTT, så et bevis som går gjennom, teller, uansett hvordan det ble skrevet.
- Endringer i [den betrodde basen](../../CONTRIBUTING.yaml) får en grundig menneskelig gjennomgang, fordi én feil der kan slippe falske bevis gjennom.
- Vær snill. Mange her er nye innen formell verifikasjon. [Fellesskapsreglene](../../.github/CODE_OF_CONDUCT.md) våre sier hva vi gjerne ser, hva som bør utelates, og hvordan du melder fra når noe er galt.

---

*Resten av denne README-filen kommer fra originalen og beskriver Rattle slik Anthropic ga det ut.*

> [!WARNING]
> Rattle er ikke sikkerhetsrevidert, så det bør ikke brukes til utrulling eller verifikasjon av upålitelig eller skadelig kode.

Rattle er et Rust-lignende, avhengig typet språk med følgende mål:

- **Korrekthet**: Rattle muliggjør verifikasjon fra ende til ende av programmer til generell bruk, helt ned til bytene i den kjørbare filen på målprosessoren. Minnesikkerhet er med som standard, men det skalerer opp til bevis for funksjonell korrekthet av store systemer, og det oppgir tydelig antagelsene om omgivelsene.
- **Rask kompilering**: Rattle sikter mot 10 ganger raskere debug-bygg enn Rust og raske inkrementelle bygg, med under 100 ms fra en redigering til en binærfil i inkrementell modus.
- **Raske binærfiler**: Rattle er like uttrykksfullt som Rust og passer til systemprogrammering på lavt nivå, fra operativsystemkjerner og drivere via kjøretidsmiljøer for språk til distribuerte systemer. Det har en fullt verifisert, selvhostet O3-backend som kan konkurrere med LLVM O3.

Vi bygde Rattle for å gjøre det mulig å utvikle programmer med høy ytelse til generell bruk, med sterke korrekthetsgarantier og en forholdsvis liten betrodd kodebase. Designet av Rattle er ment å skalere til store kodebaser og med økende modellintelligens, der smartere modeller kan hjelpe til med å mekanisere bevisene for stadig mer komplekse implementasjoner. Vi mener formell verifikasjon av programmer er en avgjørende teknologi for korrekt og sikker programvareutvikling når LLM-er skriver det meste av koden.

Dette repositoriet inneholder flere store deler:

| Mappe | Innhold |
|---|---|
| [`rattle/`](../../rattle/README.md) | Rattle-språket: kompilator, programlogikk, standardbibliotek og eksempler |
| [`antt/`](../../antt/README.md) | AnTT, den avhengige typeteorien og bevisassistenten der kontrakter og bevis skrives |
| [`x86-model/`](../../x86-model/README.md) | En formell modell av x86-prosessorer og Linux-prosesser, i både Lean og AnTT |

## Oversikt

Rattle-funksjoner merkes med `requires`- og `ensures`-kontrakter, uttrykt i AnTT. For eksempel har denne oppslagsfunksjonen for [en `Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) ingen grensesjekk, siden hver kaller beviser at indeksen er innenfor grensene.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle har fullt definert formell semantikk på sin MIR, kompilatorens mellomrepresentasjon, og kontraktene til en funksjon løftes til bevisforpliktelser over dens MIR. Kompilatoren senker deretter MIR til en kjørbar x86 Linux-fil via sine verifiserte backender, og hver backend må bevise at den bevarer semantikken til det opprinnelige programmet. Siden overflatespråket foreløpig ikke har definert semantikk, stoles det på frontendens oversettelse av Rattle-kilde til MIR. 

Selve kompilatoren er [bootstrappet direkte fra AnTT](../../rattle/README.md#bootstrapping). Se [trusselmodellen](../../rattle/docs/THREAT_MODEL.md) for flere detaljer.

## Demoer

### Rattle

- [En verifisert kompilator](../../rattle/examples/exprc/README.md) fra et lite uttrykksspråk til kjørbare x86-filer. Spesifikasjonen er bare en tolk, og teoremet er én linje: når Linux laster og kjører bytene den sender ut, skriver de det tolken returnerer.
- [En verifisert zlib](../../rattle/examples/zlib/README.md) som pakker ut hele filer omtrent 1,5 ganger så raskt som libdeflate, det raskeste uverifiserte biblioteket i vår foreløpige ytelsestest. Tre implementasjoner oppfyller den samme spesifikasjonen på 500 linjer, og til og med den innebygde AVX-512-assemblyen er bevist.
- [En verifisert strålesporer](../../rattle/examples/ray_tracer/README.md), bevist fra fysikken over reelle tall og helt ned til flyttall, SIMD og tråder. Spesifikasjonen er bevist å konvergere mot renderingsligningen, og implementasjonen kan konkurrere med bransjens strålesporere på millioner av former (foreløpig).

### AnTT

- [Nesten hele Leans Mathlib](../../antt/mathlib/README.md) som AnTT-bibliotek: over 230 000 teoremer, oversatt og sjekket.
- [Et eksisterende Lean-bevis for den generaliserte Riemannhypotesen](../../antt/mathlib/README.md), basert på Levent Alpöges bevis med Claude, oversatt til 1,4 GB AnTT-bevistermer og sjekket. Den samme sjekkeren som verifiserer Rattle-programmene dine, skalerer til forskningsmatematikk. Merk at dette beviset ennå ikke er fagfellevurdert.

### Den formelle modellen av x86-prosessoren

- [Linux starter opp på modellen](../../x86-model/x86-examples/README.md), fra reset til et skall på fire prosessorer. Den kan også starte en ny Linux inne i en virtuell maskin. Modellen er kjørbar (i Lean) og komplett nok til å kjøre en ekte kjerne.
- [Komplette programmer i brukerrommet](../../x86-model/x86-examples/README.md) som GCC, Python, Java med sin JIT, nginx og Doom kjører. Selv Lean kjører på modellen, der det sjekker et bevis om modellen mens det kjører på modellen.
- [En verifisert kompilator for et lite uttrykksspråk i Lean](../../x86-model/x86-demo/README.md), motstykket til Rattle-utgaven, viser hvordan man beviser programmer mot modellen.

## Kom i gang

- For å skrive Rattle-programmer: [bygg kompilatoren](../../rattle/README.md#building-from-source) og les [guiden](../../rattle/docs/GUIDE.md).
- For å lære AnTT: les [innføringen](../../antt/docs/primer.md).
- For å jobbe med en KI-modell: gi den [ferdighetene](../../skills). De følger formatet Agent Skills, så du kan kopiere dem inn i verktøyets mappe med ferdigheter.
- For å kjøre binærfiler på x86-prosessormodellen: følg [byggeveiledningen](../../x86-model/README.md#building) og se på [demoprogrammene](../../x86-model/x86-examples/README.md).

## Sikkerhetshensyn

[Trusselmodellen](../../rattle/docs/THREAT_MODEL.md) regner opp den betrodde basen og lister kjente hull. [README-filen til AnTT](../../antt/README.md#trusted-base) beskriver den betrodde basen til bevissjekkeren.

- AnTT og Rattle har begge kjente hull, og det kan finnes flere. Ikke bruk noen av dem i produksjon.
- Bootstrapping av Rattle-verktøykjeden avhenger av AnTT, som for tiden ikke er verifisert, og som deretter bruker Rust-verktøykjeden. Teoremer om Rattles kompilator overføres strengt tatt ikke til den kjørbare filen `rattle`, siden den lenker AnTT og musl statisk.
- Bevisene våre slutter ved en modell av x86 og Linux, der samsvaret med de virkelige er testet, ikke bevist. Den gjør antagelser om omgivelsene, og ingenting sjekker dem under kjøring. Den antar for eksempel at prosessoren og kjernen ikke har feil, at ingen debugger er koblet til, og at ingen (heller ikke programmet selv) skriver til minnet gjennom `/proc`. Se [sammendraget av trusselmodellen](../../rattle/docs/THREAT_MODEL.md#the-machine) og de fullstendige listene over antagelser for [Linux](../../x86-model/x86-user/docs/CLAIM.md) og [prosessoren](../../x86-model/x86/docs/CLAIM.md).
- En sjekk beskytter ikke mot fiendtlige byggefiler eller forfalskede cacher. Ikke del cachen til AnTT eller Bazel med personer eller jobber du ikke stoler på.
- Rattle gir ingen garantier for et program som er bygget uten bevis.
- Skriptene i mappene `tools` og `tests` er bare for betrodde inndata.

## Åpne spørsmål

- **Effekter**: Kontrakter kan si hvilke systemkall en funksjon gjør, og om den kan få panikk eller unnlate å terminere, men hvert utsagn har sin egen mekanisme. Kan vi samle dem i et effektsystem i overflatespråket?
- **Lesbare kontrakter**: Hvordan gjør vi kontrakter lesbare for mennesker som ikke kjenner AnTT? Og hvordan utformer vi innføringen av formelle metoder slik at det er lettest å gjøre det riktige?
- **Bevise frihet fra avbrudd ved stakk- og heapoverflyt**: Semantikken til Rattle modellerer stakk- og heapoverflyt, men har ennå ingen mekanisme for å utelukke dem. Hvordan bør ressursgrenser se ut i kontrakter og sendes videre til den optimaliserende backenden?
- **Bevise liveness og konstant tid**: Vi kan bevise terminering, men ikke vise liveness eller sikkerhetsegenskaper knyttet til tidtaking eller sidekanaler.
- **Bevise FFI**: Kall til C tar den erklærte kontrakten som et aksiom, og ingen teorem dekker den kjørbare filen som blir resultatet. Kan vi enkelt sette sammen teoremer på tvers av språk?
- **Rattle til kjerneutvikling**: Rattle er ideelt til kjerneutvikling med høye sikkerhetskrav, men trenger et freestanding-mål, en modell av maskinvaren og assembly-stubber som ikke følger kallkonvensjonen.
- **Flere mål**: Hvordan bør bibliotek-crates bevises på tvers av flere målarkitekturer og operativsystemer? Vi støtter foreløpig bare x86-64 Linux uten glibc.
- **Skalering av verifikasjon**: Rattle verifiserer i dag én enkelt Linux-prosess i brukerrommet. Hvordan kan det skaleres til teoremer om store distribuerte systemer?
- **Gradvis innføring**: Hvordan gjør vi det lett å innføre Rattle gradvis i en eksisterende Rust-crategraf og fra andre språkøkosystemer, som JavaScript, JVM og .NET?
- **Verktøykjede og pakkehåndtering**: Rattle forutsetter i dag et monorepo-lignende oppsett drevet av Bazel og har ikke noe pakkeregister.

## Takk til andre

Rattle bygger på flere tiår med arbeid i miljøet for programmeringsspråk. Mest skylder vi:

- **Rust**: Syntaksen, typesystemet, MIR og standardbiblioteket i Rattle følger alle Rust, og vår borrow checker følger Polonius. Vårt design for pinning kommer fra artiklene til withoutboats, særlig Pinned Places (withoutboats, 2024).
- **RustBelt og etterfølgerne**: Programlogikken vår bygger på Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) og oppfølgeren (Gäher et al., OOPSLA 2026) samt Nola (Matsushita et al., PLDI 2025).
- **Semantikk**: Semantikken til MIR henter fra MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) og VIP (Lepigre et al., POPL 2022).
- **Terminering og frihet fra vranglås**: Vi følger Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) og Ghost Signals (Reinhard et al., CAV 2021).
- **Verifisert kompilering**: Bevisene for backendene våre følger artiklene om CompCert (Leroy, CACM 2009) og Concurrent CompCert (Cuellar et al., Princeton TR 2020) samt Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Kompilatorer og kjøretidsmiljøer**: Vi har tilnærmingen til generics fra Swift, mange optimaliseringer fra LLVM, det dataorienterte designet av kompilatoren fra Zig og designet av allokatoren fra Mimalloc (Leijen et al., APLAS 2019).
- **Typeteori**: AnTT implementerer kartesisk kubisk typeteori (Angiuli et al., MSCS 2021) med høyere induktive typer (Cavallo et al., POPL 2019). Den henter fra cooltt, redtt, Agda og András Kovács' cctt og smalltt, og bibliotekene følger Lean og Mathlib.
- **Modellering av prosessor og minne**: Vi implementerer en vanlig ikke-deterministisk operasjonell semantikk som beskriver x86-prosessorer. Semantikken for instruksjonene bygger på manualene fra Intel og AMD og på syntese av observerte forsøksdata, på linje med Stratified Synthesis (Heule et al., PLDI 2016). Vi implementerer en x86-TSO-minnemodell (Sewell et al., CACM 2010).

Fullstendige lister: [beslektet arbeid for Rattle](../../rattle/RELATED_WORK.md), [kildene til AnTT](../../antt/docs/sources.md) og [merknadene](../../NOTICE).

## Takk

Takk til [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) og [Latchkey](https://latchkey.dev) for at de støtter Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Lisens

Copyright 2026 Anthropic PBC

Koden er under [Apache License 2.0](../../LICENSE), unntatt der en mappes `NOTICE`- eller lisensfil sier noe annet. [`NOTICE`](../../NOTICE) lister opp merknadene om andres arbeid.
