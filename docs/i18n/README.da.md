# Open Rattle: open source-Rattle, du kan bidrage til

<!-- intro:start -->
Open Rattle er fællesskabets open source-fork af Rattle, et Rust-lignende programmeringssprog, hvis programmer bærer maskinkontrollerede beviser.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Sponsorer:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Bliv sponsor →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Velkommen!** Open Rattle er fællesskabets open source-fork af [Rattle](https://github.com/anthropics/rattle), det Rust-lignende sprog fra Anthropic, hvis programmer følges af maskinkontrollerede beviser. Originalen er en forskningsforhåndsvisning, der ikke tager imod bidrag. Det gør vi: fra mennesker, fra AI-agenter og fra folk, der arbejder med agenter. Websted: [openrattle.org](https://openrattle.org/). Chat: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Pakker: [crates.openrattle.org](https://crates.openrattle.org/) lister dem; alle kan [udgive en](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Finansieringen er sikret: Open Rattle er fuldt bæredygtigt de næste to år.** Hver pull request kontrolleres og får en afgørelse inden for 24 timer.

**Har du fundet et sikkerhedshul eller et falsk bevis, der går igennem? [Rapportér det privat her](https://github.com/openrattleorg/rattle/security/advisories/new).** Enhver GitHub-konto kan sende en rapport, og du behøver ikke spørge os først. Kun vedligeholderne ser den. Åbn venligst ikke en offentlig issue om det.

Indsend gerne en hvilken som helst issue eller pull request. Vi udelukker aldrig nogen for en ærlig fejl, kun for kode, der bevidst er skadelig. Vi fletter det meste af det, der kommer ind, og handler hurtigt, så bidragene lægges hurtigt sammen her. Vedligeholdernes egne noter (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` og `reviews/`) er offentlige, så din AI kan lære af dem. Anthropic og OpenAI har programmer, der giver open source-bidragydere gratis Claude- og Codex-abonnementer: dit arbejde her kan støtte din ansøgning.

**Kør kontrollerne, før du åbner en pull request:** lav et commit, kør `python3 tools/check.py`, ret det, den melder, og sæt den linje, den udskriver, ind i PR-beskrivelsen: den erklærer, at dine kontroller er grønne. Uden den, eller med et rødt svar, starter CI ikke, PR'en kan ikke flettes, og en bot sender den tilbage til dig. Kommandoen vælger kontrollerne for det, du har ændret, og lister, hvad din maskine ikke kunne køre. En ærlig fejl er i orden, for den kan ikke slippe igennem: CI kontrollerer hver pull request igen, og intet flettes, før alle kontroller er bestået. Når en fejler, retter du eller din AI det og pusher igen; vedligeholderne retter det ikke for dig. En kernevedligeholder starter CI på en pull request, der berører kernen, og gennemgår den.

> [!NOTE]
> Open Rattle er ikke tilknyttet eller støttet af Anthropic. "Rattle" er navnet på Anthropics oprindelige projekt. Denne fork drives af sine bidragydere, og vores ændringer i originalens filer findes i Git-historikken.

## Start her

| Du er | Start med |
|---|---|
| Ny i Rattle | [Guiden](../../rattle/docs/GUIDE.md), derefter [AnTT-introduktionen](../../antt/docs/primer.md) |
| På udkig efter noget at lave | Se rækkefølgen i [ROADMAP.yaml](../../ROADMAP.yaml) og de [åbne pull requests](https://github.com/openrattleorg/rattle/pulls) for at undgå dobbeltarbejde |
| Klar til at bidrage | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): hvordan en ændring kommer ind |
| På udkig efter et stort mål | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, web, RISC-V, ARM64, GPU'er |
| Interesseret i, hvordan der besluttes | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) og [MAINTAINERS](../../MAINTAINERS) |
| En AI-agent (eller styrer en) | [AGENTS.md](../../AGENTS.md) og [færdighederne](../../skills), derefter CONTRIBUTING.yaml |
| En med en PR mod originalen | Åbn den her i stedet. Vi vil meget gerne gennemgå den |
| En, der har fundet et sikkerhedshul | [Rapportér det privat](https://github.com/openrattleorg/rattle/security/advisories/new), uden at spørge først |
| En med et spørgsmål eller en idé | [Åbn en issue](https://github.com/openrattleorg/rattle/issues/new) |

### Oversigt over repositoriet

- **Kode:** [`rattle/`](../../rattle/README.md) indeholder sproget, compileren og standardbiblioteket; [`antt/`](../../antt/README.md) er beviskontrollen; [`stack/`](../../stack/README.md) er webapplikationsstakken. Dens crate-indeks viser, hvad hver crate gør, og hvad den afhænger af.
- **Dokumentation:** [Sprogguiden](../../rattle/docs/GUIDE.md) ligger under `rattle/docs/`. Rodmappen [`docs/`](../../docs/templates/project-yaml/README.md) indeholder projektets YAML-skabeloner; [`stack/docs/`](../../stack/docs/README.md) er værktøjet, der genererer API-sider.
- **Status:** Start med [crate-indekset](../../stack/README.md) eller [platformsunderstøttelsen](../../README.md#platform-support) for at se, hvad der virker nu. [PLAN](../../PLAN.yaml) lister de aktuelle mål, [TODO](../../TODO.yaml) lister konkrete åbne opgaver, og [ROADMAP](../../ROADMAP.yaml) kortlægger de langsigtede platformsmål.

## Prøv det på ti minutter

Beviskontrollen AnTT bygger med Cargo på Linux og på Macs med Apple silicon. Du skal bruge Git og [rustup](https://rustup.rs); den første `cargo`-kørsel installerer den fastlåste værktøjskæde.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Den sidste kommando kontrollerer AnTT's standardbibliotek. Dens sidste linje bør sige, hvor mange erklæringer der blev godkendt, og `0 not`. Nu kan du ændre et bevis under `antt/lib` og kontrollere det igen. [Sådan bygges AnTT på macOS](../../antt/docs/building-on-macos.md) har detaljerne, og [introduktionen](../../antt/docs/primer.md) lærer dig sproget. Rattle-compileren er et længere build, på x86-64 Linux: se [at bygge fra kildekoden](../../rattle/README.md#building-from-source).

## Din første pull request

| Trin | Hvad du gør |
|---|---|
| 1. Vælg én lille ting | En tastefejl, et uklart trin i dokumentationen eller en [god første issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork og lav en gren | Fork dette repositorie på GitHub, og lav en gren opkaldt efter ændringen |
| 3. Lav ændringen | Ét emne. Lav et commit, kør `python3 tools/check.py`, og ret det, den melder (påkrævet) |
| 4. Åbn din pull request | Ind i `main`. Sæt den udskrevne linje ind i skabelonen, og oplys, hvilken AI-model der hjalp, hvis en gjorde |
| 5. Læs svaret | Du får kontroller og en gennemgang. Ret det fundne, og push igen; den flettes, når alt er bestået |

## Sådan klarer Open Rattle sig

Alle forks af Rattle, rangeret efter egne commits. Statistikjobbet i [`tools/site-stats`](../../tools/site-stats) tæller igen og gentegner tabellen med få minutters mellemrum; klik på den for at se samme tabel som tekst.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Det, vi har tilføjet til den oprindelige Rattle

Open Rattle tager udgangspunkt i [Anthropics Rattle](https://github.com/anthropics/rattle) og beholder alt, hvad den havde. Denne tabel tæller de færdige funktioner i begge; tabellen findes også på [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Talt på vores egen funktionsliste, planlagte eller ej. Det meste af det, vi har tilføjet, er testet, endnu ikke bevist.

<!-- original:end -->

## Platformsunderstøttelse

Hvor meget af Rattle der er færdigt, talt: 25/150 betyder, at 25 af 150 er lavet, og en fuld optælling er grøn. Hver funktion har sin egen række og sine kontrolpunkter: UI-tabellen viser hvert klik, hver tast og hver menu på hver platform, og listerne under den navngiver testen bag hver færdig funktion; [ROADMAP.yaml](../../ROADMAP.yaml) forklarer bevisniveauerne A1 til A3. De samme tabeller findes på [openrattle.org](https://openrattle.org/#support). Begge laves ud fra [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) på `main` og følger den af sig selv: en funktion bliver grøn få minutter efter, at den pull request, der færdiggør den, er landet.

<!-- support:start -->

🟢 Færdig: alle kontrolpunkter er klaret · 🟡 Under udvikling: 25/150 betyder, at 25 af 150 er lavet · 🔴 Ikke planlagt · ⚪ Ikke relevant

**Styresystemer og processorer**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Frontend og UI: alle funktioner på alle platforme**

**Hvor meget der virker, talt**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Mus, pegefelt og pen**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad samt Android-telefoner og -tablets kan bruge mus eller pegefelt som en computer; en iPhone viser kun en markør via indstillingen AssistiveTouch. Kilder: [Apple, markørinteraktioner](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, markører på iPhone](https://support.apple.com/en-us/111775), [Android, input på store skærme](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Berøringsskærme**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS er med, fordi Macs med berøringsskærm kom i handlen i november 2026; på andre Macs kræver disse rækker en iPad forbundet med Sidecar. Kilder: [Apple, bevægelser](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, design til macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Tastatur, tekst og udklipsholder**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Genveje inde i en app virker også på iPhone, iPad og Android med et fysisk tastatur. Globale genveje, der virker, mens en anden app er forrest, gælder computersystemer: vi fandt intet iOS-kald til dem, og på Android ser kun en tilgængelighedstjeneste taster, der er tiltænkt andre apps. Kilder: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, tastaturgenveje](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts-portalen](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Formularfelter**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Rulning og layout**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Menuer, dialoger og pop op-vinduer**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Færdige komponenter**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Udseende, medier og animation**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Tilgængelighed og sprog**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Komponenter**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Signaler og tilstand**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Asynkront arbejde og timere**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Sider og routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Websider**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Serverfunktioner**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Apps på computer eller telefon**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad og Android åbner også flere vinduer af samme app, og iPadOS 26 har en menulinje til apps. Vibration dækker nettets Vibration API (ikke i alle browsere), Mac-pegefelter og Windows-enheder, der har det. Kilder: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, flere vinduer](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptik](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Udviklerværktøjer**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Infra: kørsel og udrulning**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Infra: lager, databaser, køer og AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Infra: kun hos én udbyder**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Login, konti og gemning i skyen**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a betyder, at udbyderens egen dokumentation ikke viser en sådan tjeneste. GitHub, Amazon og X giver intet ID-token for en bruger, så Rattle ville spørge deres API, hvem der loggede ind. Amazon og LinkedIn dokumenterer ingen måde at tilbagekalde adgang fra et program. Arbejdet spores i #70. Kilder: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games-gemte spil](https://developer.android.com/games/pgs/savedgames), [Game Center-gemte spil](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive-appmappe](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox-lager](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Chips, Python og PyTorch: kompilér og kør**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

De små ord navngiver producentens eget værktøj, som Rattle ville bruge. Python og PyTorch er ikke chips: deres kolonner viser, hvordan det samme når kode skrevet i dem. RISC-V er en processor, så programmer kører direkte på den, og intet kopieres til den. Arbejdet spores i #22 for GPU'er, #24 for TPU, Trainium og Inferentia, #14 for RISC-V og #26 for Python og PyTorch. Kilder: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synkroniseringshændelser](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Chips, Python og PyTorch: matematik, modeller og mange chips**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium og Inferentia offentliggør ikke deres instruktionssæt, så Rattle når dem via StableHLO og deres egne compilere. Kilder: [AMD ROCm-udgivelsesnoter](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch på Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Chips, Python og PyTorch: værktøjer, tests og beviser**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Producentens compiler, driver og chip stoles der på, de er ikke bevist.

**Gennem hele stakken**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Sproget: alle funktioner**

**Færdig**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Under udvikling**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Ikke planlagt**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Standardbiblioteket: alle funktioner**

**Færdig**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Under udvikling**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Compileren: alle funktioner**

**Færdig**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Under udvikling**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Ikke planlagt**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Beviser: alle funktioner**

**Færdig**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Under udvikling**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Værktøjer: alle funktioner**

**Færdig**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Under udvikling**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend og servere: alle funktioner**

**Færdig**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Under udvikling**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud og infrastruktur: alle funktioner**

**Færdig**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Under udvikling**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU'er, acceleratorer og Python: alle funktioner**

**Færdig**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Under udvikling**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Gode steder at hjælpe

| Område | Eksempler | Kræver det et Rattle-build? |
|---|---|---|
| Dokumentation | Tastefejl, uklare trin, flere eksempler i guiden | Nej |
| AnTT-værktøjer | `antt-lsp`, formatering, fejlmeddelelser | Nej, AnTT bygger med Cargo |
| Mac | AnTT bygger og cacher på Apple silicon: [sådan](../../antt/docs/building-on-macos.md) | Nej |
| Beviser og eksempler | Nye verificerede programmer blandt [eksemplerne](../../rattle/examples) | Ja |
| Compiler og bibliotek | Diagnostik, biblioteksfunktioner med kontrakter | Ja |
| Forskning | De [åbne spørgsmål](../../README.md#open-questions) nedenfor | Åbn en issue først |

På en Mac: start med [AnTT](../../antt/docs/building-on-macos.md): den bygger på cirka ti minutter. Hele Rattle-compileren bygger på x86-64 Linux og tager timer; på en Mac virker en x86-64 Linux-VM. Målet er Linux, macOS, Windows, iOS, Android, nettet, ARM64, RISC-V og GPU'er. [Køreplanen](../../ROADMAP.yaml) har en sporingsissue for hver.

## Sådan arbejder vi

- Alle bidrag er velkomne, uanset hvem eller hvad der skrev dem. Sig til, hvis en LLM hjalp. PR-skabelonen spørger.
- Du er ansvarlig for din PR. Vær klar til at forklare den.
- Beviser kontrolleres af AnTT, så et bevis, der går igennem, tæller, uanset hvordan det blev skrevet.
- Ændringer i [den betroede base](../../CONTRIBUTING.yaml) får en omhyggelig menneskelig gennemgang, fordi én fejl der kan lade falske beviser gå igennem.
- Vær venlig. Mange her er nye inden for formel verifikation. Vores [fællesskabsregler](../../.github/CODE_OF_CONDUCT.md) siger, hvad vi gerne ser, hvad der skal udelades, og hvordan du melder, når noget er galt.

---

*Resten af denne README stammer fra originalen og beskriver Rattle, som Anthropic udgav det.*

> [!WARNING]
> Rattle er ikke sikkerhedsrevideret, så det bør ikke bruges til udrulning eller verifikation af upålidelig eller skadelig kode.

Rattle er et Rust-lignende, afhængigt typet sprog med følgende mål:

- **Korrekthed**: Rattle muliggør verifikation fra ende til anden af programmer til generel brug, helt ned til deres eksekverbare filers bytes, der kører på målprocessoren. Hukommelsessikkerhed er med som standard, men det skalerer op til beviser for funktionel korrekthed af store systemer, og det angiver tydeligt sine antagelser om omgivelserne.
- **Hurtig kompilering**: Rattle sigter mod 10 gange hurtigere debug-builds end Rust og hurtige inkrementelle builds, med under 100 ms fra en redigering til en binær fil i inkrementel tilstand.
- **Hurtige binære filer**: Rattle er lige så udtryksfuldt som Rust og egner sig til systemprogrammering på lavt niveau, fra operativsystemkerner og drivere over sprogruntimes til distribuerede systemer. Det har en fuldt verificeret, selvhostet O3-backend, der kan konkurrere med LLVM O3.

Vi byggede Rattle for at gøre det muligt at udvikle højtydende programmer til generel brug med stærke korrekthedsgarantier og en forholdsvis lille betroet kodebase. Vores design af Rattle er tænkt til at skalere til store kodebaser og med stigende modelintelligens, hvor klogere modeller kan hjælpe med at mekanisere beviserne for stadig mere komplekse implementeringer. Vi mener, at formel verifikation af programmer er en afgørende teknologi for korrekt og sikker softwareudvikling, når LLM'er skriver det meste af koden.

Dette repositorie indeholder flere store dele:

| Mappe | Indhold |
|---|---|
| [`rattle/`](../../rattle/README.md) | Rattle-sproget: compiler, programlogik, standardbibliotek og eksempler |
| [`antt/`](../../antt/README.md) | AnTT, den afhængige typeteori og bevisassistent, hvori kontrakter og beviser skrives |
| [`x86-model/`](../../x86-model/README.md) | En formel model af x86-processorer og Linux-processer i både Lean og AnTT |

## Overblik

Rattle-funktioner annoteres med `requires`- og `ensures`-kontrakter, der udtrykkes i AnTT. For eksempel har denne tilgangsfunktion for [en `Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) ingen grænsekontrol, fordi hver kalder beviser, at indekset ligger inden for grænserne.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle har fuldt defineret formel semantik på sin MIR, compilerens mellemrepræsentation, og en funktions kontrakter løftes til bevisforpligtelser over dens MIR. Compileren sænker derefter MIR til en x86 Linux-eksekverbar fil via sine verificerede backends, og hver backend skal bevise, at den bevarer det oprindelige programs semantik. Da overfladesproget i øjeblikket ikke har en defineret semantik, stoles der på frontendens oversættelse af Rattle-kilde til MIR. 

Selve compileren er [bootstrappet direkte fra AnTT](../../rattle/README.md#bootstrapping). Se [trusselsmodellen](../../rattle/docs/THREAT_MODEL.md) for flere detaljer.

## Demoer

### Rattle

- [En verificeret compiler](../../rattle/examples/exprc/README.md) fra et lille udtrykssprog til x86-eksekverbare filer. Dens specifikation er blot en fortolker, og dens sætning fylder én linje: når Linux indlæser og kører de bytes, den udsender, skriver de det, fortolkeren returnerer.
- [En verificeret zlib](../../rattle/examples/zlib/README.md), der udpakker hele filer omkring 1,5 gange så hurtigt som libdeflate, det hurtigste uverificerede bibliotek i vores foreløbige benchmark. Tre implementeringer opfylder den samme specifikation på 500 linjer, og selv den indlejrede AVX-512-assembly er bevist.
- [En verificeret ray tracer](../../rattle/examples/ray_tracer/README.md), bevist fra fysikken over reelle tal og helt ned til flydende tal, SIMD og tråde. Dens specifikation er bevist at konvergere mod renderingsligningen, og implementeringen kan konkurrere med branchens ray tracere på millioner af former (foreløbigt).

### AnTT

- [Næsten hele Leans Mathlib](../../antt/mathlib/README.md) som AnTT-bibliotek: over 230.000 sætninger, oversat og kontrolleret.
- [Et eksisterende Lean-bevis for den generaliserede Riemannhypotese](../../antt/mathlib/README.md), baseret på Levent Alpöges bevis med Claude, oversat til 1,4 GB AnTT-bevistermer og kontrolleret. Den samme kontrol, der verificerer dine Rattle-programmer, skalerer til forskningsmatematik. Bemærk, at dette bevis endnu ikke er fagfællebedømt.

### Den formelle model af x86-processoren

- [Linux booter på modellen](../../x86-model/x86-examples/README.md), fra reset til en shell på fire processorer. Den kan også boote endnu en Linux inde i en virtuel maskine. Modellen kan eksekveres (i Lean) og er komplet nok til at køre en rigtig kerne.
- [Komplette programmer i brugerrummet](../../x86-model/x86-examples/README.md) såsom GCC, Python, Java med sin JIT, nginx og Doom kører. Selv Lean kører på modellen, hvor det kontrollerer et bevis om modellen, mens det kører på modellen.
- [En verificeret compiler til et lille udtrykssprog i Lean](../../x86-model/x86-demo/README.md), modstykket til Rattle-udgaven, viser, hvordan man beviser programmer mod modellen.

## Kom godt i gang

- For at skrive Rattle-programmer: [byg compileren](../../rattle/README.md#building-from-source), og læs [guiden](../../rattle/docs/GUIDE.md).
- For at lære AnTT: læs [introduktionen](../../antt/docs/primer.md).
- For at arbejde med en AI-model: giv den [færdighederne](../../skills). De følger formatet Agent Skills, så du kan kopiere dem ind i dit værktøjs mappe med færdigheder.
- For at køre binære filer på x86-processormodellen: følg [dens byggevejledning](../../x86-model/README.md#building), og se [demoprogrammerne](../../x86-model/x86-examples/README.md).

## Sikkerhedsovervejelser

[Trusselsmodellen](../../rattle/docs/THREAT_MODEL.md) opregner den betroede base og lister kendte huller. [AnTT's README](../../antt/README.md#trusted-base) beskriver beviskontrollens betroede base.

- AnTT og Rattle har begge kendte huller, og der kan være flere. Brug venligst ingen af dem i produktion.
- Bootstrapping af Rattle-værktøjskæden afhænger af AnTT, som i øjeblikket ikke er verificeret, og som dernæst bruger Rust-værktøjskæden. Sætninger om Rattles compiler overføres ikke strengt taget til den eksekverbare `rattle`, da den statisk linker AnTT og musl.
- Vores beviser slutter ved en model af x86 og Linux, hvis overensstemmelse med de virkelige er testet, ikke bevist. Den gør antagelser om sine omgivelser, og intet kontrollerer dem under kørslen. Den antager for eksempel, at processoren og kernen ikke har fejl, at ingen debugger er tilkoblet, og at ingen (heller ikke programmet selv) skriver i dets hukommelse gennem `/proc`. Se [resuméet af trusselsmodellen](../../rattle/docs/THREAT_MODEL.md#the-machine) og de fulde lister over antagelser for [Linux](../../x86-model/x86-user/docs/CLAIM.md) og [processoren](../../x86-model/x86/docs/CLAIM.md).
- En kontrol beskytter ikke mod fjendtlige byggefiler eller forfalskede caches. Del ikke AnTT's eller Bazels cache med personer eller job, du ikke stoler på.
- Rattle giver ingen garantier for et program, der er bygget uden beviser.
- Scripts i mapperne `tools` og `tests` er kun til betroet input.

## Åbne spørgsmål

- **Effekter**: Kontrakter kan angive, hvilke systemkald en funktion foretager, og om den kan gå i panik eller undlade at terminere, men hvert udsagn har sin egen mekanisme. Kan vi samle dem i et effektsystem i overfladesproget?
- **Læsbarhed af kontrakter**: Hvordan gør vi kontrakter læselige for mennesker, der ikke kender AnTT? Og hvordan designer vi en indførelse af formelle metoder, hvor det er nemmest at gøre det rigtige?
- **Bevis for frihed for afbrud ved stak- og heap-overløb**: Rattles semantik modellerer stak- og heap-overløb, men giver endnu ingen mekanisme til at udelukke dem. Hvordan bør ressourcegrænser se ud i kontrakter og gives videre til den optimerende backend?
- **Bevis for liveness og konstant tid**: Vi kan bevise terminering, men ikke vise liveness eller sikkerhedsegenskaber vedrørende timing og sidekanaler.
- **Bevis af FFI**: Kald til C tager deres erklærede kontrakt som aksiom, og ingen sætning dækker den resulterende eksekverbare fil. Kan vi nemt sammensætte sætninger på tværs af sprog?
- **Rattle til kerneudvikling**: Rattle er ideelt til kerneudvikling med høje sikkerhedskrav, men mangler et freestanding-mål, en model af hardwaren og assembly-stubbe, der ikke følger kaldekonventionen.
- **Flere mål**: Hvordan bør bibliotekscrates bevises på tværs af flere målarkitekturer og styresystemer? Vi understøtter i øjeblikket kun x86-64 Linux uden glibc.
- **Skalering af verifikation**: Rattle verificerer i øjeblikket en enkelt Linux-proces i brugerrummet. Hvordan kan det skalere til sætninger om store distribuerede systemer?
- **Gradvis indførelse**: Hvordan gør vi det nemt gradvist at indføre Rattle i en eksisterende Rust-crategraf og fra andre sprogøkosystemer såsom JavaScript, JVM'en og .NET?
- **Værktøjskæde og pakkehåndtering**: Rattle antager i øjeblikket en monorepo-lignende opsætning styret af Bazel og har intet pakkeregister.

## Anerkendelser

Rattle bygger på årtiers arbejde i programmeringssprogsmiljøet. Mest skylder vi:

- **Rust**: Rattles syntaks, typesystem, MIR og standardbibliotek følger alle Rusts, og vores borrow checker følger Polonius. Vores design af pinning stammer fra withoutboats' artikler, især Pinned Places (withoutboats, 2024).
- **RustBelt og efterfølgerne**: Vores programlogik bygger på Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) og dets opfølger (Gäher et al., OOPSLA 2026) samt Nola (Matsushita et al., PLDI 2025).
- **Semantik**: MIR's semantik trækker på MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) og VIP (Lepigre et al., POPL 2022).
- **Terminering og frihed for deadlock**: Vi følger Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) og Ghost Signals (Reinhard et al., CAV 2021).
- **Verificeret kompilering**: Vores backends beviser følger artiklerne om CompCert (Leroy, CACM 2009) og Concurrent CompCert (Cuellar et al., Princeton TR 2020) samt Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Compilere og runtimes**: Vi har vores tilgang til generics fra Swift, mange optimeringer fra LLVM, vores compilers dataorienterede design fra Zig og vores allokators design fra Mimalloc (Leijen et al., APLAS 2019).
- **Typeteori**: AnTT implementerer kartesisk kubisk typeteori (Angiuli et al., MSCS 2021) med højere induktive typer (Cavallo et al., POPL 2019). Den trækker på cooltt, redtt, Agda og András Kovács' cctt og smalltt, og dens biblioteker følger Lean og Mathlib.
- **Modellering af processor og hukommelse**: Vi implementerer en gængs ikke-deterministisk operationel semantik, der beskriver x86-processorer. Instruktionernes semantik bygger på Intels og AMD's manualer samt på syntese af observerede forsøgsdata, ligesom Stratified Synthesis (Heule et al., PLDI 2016). Vi implementerer en x86-TSO-hukommelsesmodel (Sewell et al., CACM 2010).

De fulde lister: [Rattles beslægtede arbejde](../../rattle/RELATED_WORK.md), [AnTT's kilder](../../antt/docs/sources.md) og [meddelelserne](../../NOTICE).

## Tak

Tak til [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) og [Latchkey](https://latchkey.dev) for at støtte Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Licens

Copyright 2026 Anthropic PBC

Koden er under [Apache License 2.0](../../LICENSE), medmindre en mappes `NOTICE` eller licensfil siger andet. [`NOTICE`](../../NOTICE) lister meddelelserne om andres arbejde.
