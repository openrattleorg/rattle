# Open Rattle: det öppna Rattle du kan bidra till

<!-- intro:start -->
Open Rattle är en öppen, gemenskapsdriven fork av Rattle. Rattle är ett Rust-liknande programspråk vars program bär maskinkontrollerade bevis.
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

**Välkommen!** Open Rattle är den öppna gemenskapsforken av [Rattle](https://github.com/anthropics/rattle), Anthropics Rust-liknande språk vars program levereras med maskinkontrollerade bevis. Originalet är en forskningsförhandsvisning som inte tar emot bidrag. Det gör vi: från människor, från AI-agenter och från folk som arbetar med agenter. Webbplats: [openrattle.org](https://openrattle.org/). Chatt: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Crates: [crates.openrattle.org](https://crates.openrattle.org/) listar dem; vem som helst kan [publicera sin egen crate](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Finansierat: Open Rattle är fullt försörjt de kommande två åren.** Varje pull request granskas och hanteras inom 24 timmar.

**Hittat ett säkerhetsproblem eller ett falskt bevis som går igenom? [Rapportera det privat här](https://github.com/openrattleorg/rattle/security/advisories/new).** Vilket GitHub-konto som helst kan göra det och du behöver inte fråga oss först. Bara underhållarna ser rapporten. Öppna ingen offentlig issue för det.

Skicka gärna vilken issue eller pull request som helst. Vi stänger aldrig av någon för ett ärligt misstag, bara för avsiktligt skadlig kod. Vi slår samman det mesta som kommer in och rör oss snabbt, så bidragen blir snabbt många här. Underhållarnas arbetsanteckningar (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml`, `reviews/`) är offentliga så att din AI kan lära av dem. Anthropic och OpenAI har program som ger gratis prenumerationer på Claude och Codex till bidragsgivare i öppen källkod: ditt arbete här kan stödja en ansökan.

**Kör kontrollerna innan du öppnar en pull request:** gör en commit, kör `python3 tools/check.py`, rätta det den rapporterar och klistra in raden den skriver ut i beskrivningen: den säger att dina kontroller gick igenom. Utan raden, eller med rött resultat, körs inte CI, pull requesten kan inte slås samman och en bot skickar tillbaka den. Kommandot väljer kontroller efter din ändring och visar vad din dator inte kunde köra. Ett ärligt misstag går bra, för det kommer inte igenom: CI kontrollerar varje pull request igen och inget slås samman förrän allt går igenom. Om en kontroll misslyckas rättar du eller din AI den och pushar igen; underhållarna rättar den inte åt dig. För pull requests som rör kärnan startar en kärnunderhållare CI och granskar dem.

> [!NOTE]
> Open Rattle är varken knutet till eller godkänt av Anthropic. "Rattle" är namnet på Anthropics ursprungsprojekt. Forken underhålls av sina bidragsgivare, och våra ändringar i originalfilerna syns i Git-historiken.

## Var du börjar

| Du | Börja här |
|---|---|
| Ny i Rattle | [Guiden](../../rattle/docs/GUIDE.md), sedan [AnTT-handledningen](../../antt/docs/primer.md) |
| Söker arbete | Kön i [ROADMAP.yaml](../../ROADMAP.yaml); för att inte dubblera, [öppna pull requests](https://github.com/openrattleorg/rattle/pulls) |
| Redo att bidra | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): hur en ändring kommer in |
| Vill ha ett stort mål | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, webb, RISC-V, ARM64, GPU:er |
| Hur beslut fattas | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) och [MAINTAINERS](../../MAINTAINERS) |
| AI-agent (eller använder en) | [AGENTS.md](../../AGENTS.md) och [skills](../../skills), sedan CONTRIBUTING.yaml |
| Har en pull request mot originalet | Öppna den här. Vi tittar gärna |
| Hittat en sårbarhet | [Rapportera privat](https://github.com/openrattleorg/rattle/security/advisories/new), utan att fråga först |
| Fråga eller idé | [Öppna en issue](https://github.com/openrattleorg/rattle/issues/new) |

### Karta över repot

- **Kod:** [`rattle/`](../../rattle/README.md) har språket, kompilatorn och standardbiblioteket; [`antt/`](../../antt/README.md) beviskontrolleraren; [`stack/`](../../stack/README.md) stacken för webbappar. Dess crate-index säger vad varje crate gör och vad den beror på.
- **Dokumentation:** [språkguiden](../../rattle/docs/GUIDE.md) finns i `rattle/docs/`. Rotens [`docs/`](../../docs/templates/project-yaml/README.md) har projektets YAML-mallar; [`stack/docs/`](../../stack/docs/README.md) är generatorn för API-sidor.
- **Status:** vad som fungerar i dag ser du i [crate-indexet](../../stack/README.md) eller [plattformsstödet](../../README.md#platform-support). [PLAN](../../PLAN.yaml) har aktuella mål, [TODO](../../TODO.yaml) avgränsat öppet arbete, [ROADMAP](../../ROADMAP.yaml) de bredare plattformsmålen.

## Prova på tio minuter

Kontrolleraren AnTT byggs med Cargo på Linux och på Mac med Apple silicon. Du behöver Git och [rustup](https://rustup.rs); första körningen av `cargo` installerar den låsta toolchainen.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Det sista kommandot kontrollerar AnTT:s standardbibliotek. Sista raden ska säga hur många deklarationer som godkändes, och `0 not`. Ändra nu ett bevis i `antt/lib` och kontrollera igen. Detaljer i [bygg AnTT på macOS](../../antt/docs/building-on-macos.md), och [handledningen](../../antt/docs/primer.md) lär ut språket. Att bygga Rattle-kompilatorn tar längre tid, på x86-64 Linux: se [bygg från källkod](../../rattle/README.md#building-from-source).

## Din första pull request

| Steg | Gör så här |
|---|---|
| 1. Välj något litet | Ett stavfel, ett förvirrande steg eller en [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork och gren | Forka på GitHub, gren döpt efter ändringen |
| 3. Gör ändringen | En sak. Commit, `python3 tools/check.py`, rätta (obligatoriskt) |
| 4. Öppna en pull request | Mot `main`. Klistra in raden, nämn AI:n |
| 5. Läs svaret | Kontroller och granskning. Rätta, pusha; slås samman när allt går igenom |

## Open Rattle jämfört

Alla forkar av Rattle efter egna commits. Statistikjobbet i [`tools/site-stats`](../../tools/site-stats) räknar om dem med några minuters mellanrum och ritar tabellen; klicka för samma tabell som text.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Vad vi lagt till i ursprungliga Rattle

Open Rattle utgår från [Anthropics Rattle](https://github.com/anthropics/rattle) och behåller allt i det. Tabellen räknar färdiga funktioner i båda; den finns också på [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Antalen täcker vår funktionslista, planerade eller inte. Det mesta som lagts till är testat, ännu inte bevisat.

<!-- original:end -->

## Plattformsstöd

Hur komplett Rattle är i siffror: 25/150 betyder 25 av 150 klara, och helt klart är grönt. Varje funktion har en rad med kontrollpunkter: UI-tabellen visar varje klick, tangent och meny på varje plattform, listorna under den namnger testet bakom varje färdig funktion, och bevisnivåerna A1–A3 förklaras i [ROADMAP.yaml](../../ROADMAP.yaml). Samma tabeller finns på [openrattle.org](https://openrattle.org/#support). Båda byggs från [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) på `main` och följer den automatiskt: en funktion blir grön några minuter efter att pull requesten som slutför den slagits samman.

<!-- support:start -->

🟢 klart: allt godkänt · 🟡 pågår: 25/150 betyder 25 av 150 klara · 🔴 inte planerat · ⚪ ej tillämpligt

**Operativsystem och processorer**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Frontend: varje funktion på varje plattform**

**Hur mycket som fungerar, i siffror**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Mus, styrplatta och penna**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

Android-telefoner, surfplattor och iPad tar emot mus eller styrplatta som en dator; iPhone visar en pekare bara med inställningen AssistiveTouch. Källor: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Pekskärmar**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS listas här eftersom Macar med pekskärm säljs från november 2026; på andra Macar kräver dessa rader en iPad ansluten med Sidecar. Källor: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Tangentbord, text och urklipp**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Kortkommandon i appen fungerar även på iPhone, iPad och Android med fysiskt tangentbord. Globala, som fungerar när en annan app ligger främst, är för datorer: vi hittade inget iOS-anrop för dem, och på Android ser bara en tillgänglighetstjänst andra appars tangenter. Källor: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Formulärfält**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Rullning och layout**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Menyer, dialoger och popup-fönster**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Färdiga komponenter**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Utseende, media och rörelse**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Tillgänglighet och språk**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Komponenter**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Signals och tillstånd**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Asynkront arbete och timrar**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Sidor och routning**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Webbsidor**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Serverfunktioner**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Appar för dator och telefon**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad och Android öppnar också flera fönster av en app, och i iPadOS 26 har appar en menyrad. Vibration fungerar med Vibration API på webben (inte i alla webbläsare), på en Mac-styrplatta och på Windows-hårdvara som stöder det. Källor: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Utvecklarverktyg**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Infrastruktur: körning och driftsättning**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Infrastruktur: lagring, databaser, köer och AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Infrastruktur: bara hos en leverantör**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Inloggning, konton och molnlagring**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a betyder att leverantörens dokumentation inte nämner någon sådan tjänst. GitHub, Amazon och X utfärdar ingen ID-token för användare, så Rattle frågar deras API vem som loggade in. Amazon och LinkedIn dokumenterar inget sätt för ett program att återkalla åtkomst. Arbetet följs i #70. Källor: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Kretsar, Python och PyTorch: kompilera och köra**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Den lilla raden namnger tillverkarens verktyg som Rattle ska använda. Python och PyTorch är inte kretsar: deras kolumner visar hur samma jobb når koden därifrån. RISC-V är en processor, så program körs direkt på den och inget kopieras. Arbetet följs i #22 för GPU:er, #24 för TPU, Trainium och Inferentia, #14 för RISC-V och #26 för Python och PyTorch. Källor: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Kretsar, Python och PyTorch: matematik, modeller och många kretsar**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium och Inferentia publicerar inte sina instruktionsuppsättningar, så Rattle når dem via StableHLO och deras kompilatorer. Källor: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Kretsar, Python och PyTorch: verktyg, tester och bevis**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Tillverkarens kompilator, drivrutin och krets litar man på; de är inte bevisade.

**I hela ekosystemet**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Språket: alla funktioner**

**Klart**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Pågår**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Inte planerat**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Standardbiblioteket: alla funktioner**

**Klart**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Pågår**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Kompilatorn: alla funktioner**

**Klart**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Pågår**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Inte planerat**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Bevis: alla funktioner**

**Klart**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Pågår**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Verktyg: alla funktioner**

**Klart**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Pågår**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend och servrar: alla funktioner**

**Klart**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Pågår**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Moln och infrastruktur: alla funktioner**

**Klart**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Pågår**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, acceleratorer och Python: alla funktioner**

**Klart**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Pågår**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Där hjälp gör mest nytta

| Område | Exempel | Krävs ett Rattle-bygge? |
|---|---|---|
| Dokumentation | Stavfel, otydliga steg, nya exempel | Nej |
| AnTT-verktyg | `antt-lsp`, formaterare, felmeddelanden | Nej, AnTT byggs med Cargo |
| Mac | AnTT byggs och cachas på Apple silicon: [så här](../../antt/docs/building-on-macos.md) | Nej |
| Bevis, exempel | Nya verifierade program i [exemplen](../../rattle/examples) | Ja |
| Kompilator, bibliotek | Diagnostik, biblioteksfunktioner med kontrakt | Ja |
| Forskning | De [öppna problemen](../../README.md#open-questions) nedan | Öppna en issue först |

På en Mac, börja med [AnTT](../../antt/docs/building-on-macos.md): det byggs på ungefär tio minuter. Hela Rattle-kompilatorn byggs på x86-64 Linux och tar timmar; på en Mac räcker en virtuell x86-64 Linux-maskin. Målet är Linux, macOS, Windows, iOS, Android, webben, ARM64, RISC-V och GPU:er. [Färdplanen](../../ROADMAP.yaml) har en spårningsissue för vart och ett.

## Så arbetar vi

- Bidrag är välkomna, vem eller vad som än skrev dem. Om en språkmodell hjälpte, säg det. Pull request-mallen frågar.
- Du ansvarar för din pull request. Var beredd att förklara den.
- AnTT verifierar bevisen, så ett bevis som går igenom gäller, hur det än skrevs.
- Ändringar i den [betrodda basen](../../CONTRIBUTING.yaml) granskas noga av en människa, eftersom ett fel där kan släppa igenom falska bevis.
- Var snälla. Många här är nya inom formell verifiering. [Uppförandekoden](../../.github/CODE_OF_CONDUCT.md) säger vad vi välkomnar, vad man ska undvika och hur du berättar om ett problem.

---

*Resten av filen kommer från originalprojektet och beskriver Rattle så som Anthropic släppte det.*

> [!WARNING]
> Rattle har inte säkerhetsgranskats och bör inte användas för att driftsätta eller verifiera opålitlig eller fientlig kod.

Rattle är ett Rust-liknande språk med beroende typer med följande mål:

- **Korrekthet**: Rattle möjliggör fullständig verifiering av generella program ända ner till den körbara filens byte på målprocessorn. Det är minnessäkert som standard, skalar till bevis om funktionell korrekthet för stora system och anger uttryckligen antagandena om miljön.
- **Snabb kompilering**: Rattle siktar på debug-byggen 10× snabbare än Rusts och snabba inkrementella byggen: under 100ms från ändring till körbar fil i inkrementellt läge.
- **Snabba program**: Rattle är lika uttrycksfullt som Rust och lämpar sig för systemprogrammering på låg nivå, från kärnor och drivrutiner till språk-runtimes och distribuerade system. Det har en egen, helt verifierad O3-backend som kan mäta sig med LLVM O3.

Vi byggde Rattle för att snabbt kunna utveckla generella program med starka korrekthetsgarantier och en förhållandevis liten betrodd bas. Det är utformat för att skala med större kodbaser och smartare modeller: smartare modeller hjälper till att mekanisera bevis för allt mer komplexa implementationer. Vi tror att formell verifiering blir en nyckelteknik för korrekt och säker programvara när språkmodeller skriver det mesta av koden.

Repot har följande huvuddelar:

| Katalog | Innehåll |
|---|---|
| [`rattle/`](../../rattle/README.md) | Språket Rattle: kompilator, programlogik, standardbibliotek, exempel |
| [`antt/`](../../antt/README.md) | AnTT: beroende typteori och bevisassistent för kontrakt och bevis |
| [`x86-model/`](../../x86-model/README.md) | Formell modell av x86-processorer och en Linux-process, i Lean och AnTT |

## En kort rundtur

Rattle-funktioner har kontrakt med `requires` och `ensures` skrivna i AnTT. Till exempel har [den här `Vec`-åtkomsten](../../rattle/tests/programs/vec/vec/src/lib.rt) ingen gränskontroll, eftersom varje anropare bevisar att indexet är inom gränserna.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle har en fullt definierad formell semantik för MIR, kompilatorns mellanrepresentation, och en funktions kontrakt blir bevisskyldigheter över dess MIR. Sedan sänker kompilatorn MIR genom verifierade backender till en körbar fil för x86 Linux, och varje backend måste bevisa att källprogrammets betydelse bevaras. Ytspråket har ännu ingen definierad semantik, så frontendens översättning från Rattle-källkod till MIR är betrodd.

Kompilatorn själv [bootstrappas direkt från AnTT](../../rattle/README.md#bootstrapping). Mer i [hotmodellen](../../rattle/docs/THREAT_MODEL.md).

## Demonstrationer

### Rattle

- En [verifierad kompilator](../../rattle/examples/exprc/README.md) från ett litet uttrycksspråk till x86-program. Specifikationen är bara en tolk och satsen en rad: när Linux laddar och kör utdatabyten skriver de ut det tolken returnerar.
- Ett [verifierat zlib-bibliotek](../../rattle/examples/zlib/README.md) packar upp hela filer ungefär 1,5× snabbare än libdeflate, det snabbaste overifierade biblioteket i våra preliminära mätningar. Tre implementationer uppfyller en specifikation på 500 rader, och även den inbäddade AVX-512-assemblern är bevisad.
- En [verifierad ray tracer](../../rattle/examples/ray_tracer/README.md) är bevisad från fysiken över reella tal ner till flyttal, SIMD och trådar. Specifikationen konvergerar bevisligen mot renderingsekvationen, och implementationen kan matcha produktionsray tracers på miljontals former (preliminärt).

### AnTT

- [Nästan hela Leans Mathlib](../../antt/mathlib/README.md) som AnTT-bibliotek: över 230 000 satser, översatta och kontrollerade.
- Ett [befintligt Lean-bevis av den generaliserade Riemannhypotesen](../../antt/mathlib/README.md), byggt på Levent Alpöges bevis med Claude, översattes till 1,4 GB AnTT-termer och kontrollerades. Samma kontrollerare som granskar dina Rattle-program når ända till forskningsmatematik. Obs: beviset har ännu inte genomgått sakkunniggranskning.

### En formell modell av x86-processorn

- [Modellen startar Linux](../../x86-model/x86-examples/README.md), från reset till skalet på fyra CPU:er. Den kan starta ytterligare ett Linux i en virtuell maskin. Modellen är körbar (i Lean) och nog komplett för att köra en riktig kärna.
- [Hela användarprogram](../../x86-model/x86-examples/README.md) körs: GCC, Python, Java med JIT, nginx och Doom. Även Lean körs på modellen och kontrollerar där ett bevis om själva modellen.
- En [Lean-verifierad kompilator för ett litet uttrycksspråk](../../x86-model/x86-demo/README.md), tvilling till den i Rattle, visar hur man bevisar program mot modellen.

## Kom igång

- För att skriva Rattle-program, [bygg kompilatorn](../../rattle/README.md#building-from-source) och läs [guiden](../../rattle/docs/GUIDE.md).
- För att lära dig AnTT, läs [handledningen](../../antt/docs/primer.md).
- Om du arbetar med en AI-modell, ge den [skills](../../skills). De har formatet Agent Skills, så du kan kopiera dem till verktygets skills-mapp.
- För att köra program på CPU-modellen för x86, följ [bygganvisningarna](../../x86-model/README.md#building) och se [demoprogrammen](../../x86-model/x86-examples/README.md).

## Säkerhetsfrågor

[Hotmodellen](../../rattle/docs/THREAT_MODEL.md) räknar upp den betrodda basen och kända luckor. Beviskontrollerarens betrodda bas står i [AnTT:s README](../../antt/README.md#trusted-base).

- Både AnTT och Rattle har kända luckor och kan ha fler. Använd dem inte i produktion.
- Bootstrap av Rattles toolchain vilar på AnTT, som ännu inte är verifierat och använder Rusts toolchain. Satserna om Rattle-kompilatorn överförs inte strikt till den körbara filen `rattle`, eftersom den är statiskt länkad med AnTT och musl.
- Våra bevis slutar vid en modell av x86 och Linux, vars överensstämmelse med verkligheten har testats, inte bevisats. Modellen antar saker om miljön som inget kontrollerar under körning. Till exempel: att processorn och kärnan saknar buggar, att ingen felsökare är ansluten och att ingen (inte ens programmet självt) skriver i dess minne via `/proc`. Se [sammanfattningen av hotmodellen](../../rattle/docs/THREAT_MODEL.md#the-machine) och de fullständiga antagandelistorna för [Linux](../../x86-model/x86-user/docs/CLAIM.md) och [processorn](../../x86-model/x86/docs/CLAIM.md).
- Kontrollen skyddar inte mot fientliga byggfiler eller en förfalskad cache. Dela inte AnTT- eller Bazel-cachar med folk eller jobb du inte litar på.
- Rattle garanterar inget om program som byggs utan bevis.
- Skripten i katalogerna `tools` och `tests` är bara för betrodd indata.

## Öppna problem

- **Effects**: kontrakt kan säga vilka syscalls en funktion gör och om den kan panikera eller inte terminera, men varje påstående har sin egen mekanism. Kan de förenas till ett effects-system i ytspråket?
- **Läsbara kontrakt**: hur gör vi kontrakt förståeliga för dem som inte kan AnTT? Hur bygger vi en ”framgångens fallgrop” för formella metoder?
- **Bevisa att stack eller heap inte tar slut**: Rattles semantik modellerar det men utesluter det inte ännu. Hur ska resursgränser se ut i kontrakten och hur förs de ner i den optimerande backenden?
- **Bevisa liveness och konstant tid**: vi bevisar terminering, ännu inte liveness eller säkerhetsegenskaper för tidtagning och sidokanaler.
- **Bevis för FFI**: C-anrop tar det deklarerade kontraktet som axiom och ingen sats täcker den slutliga körbara filen. Kan satser från olika språk länkas enkelt?
- **Rattle för kärnutveckling**: Rattle är idealiskt för kärnor med höga garantier, men det behövs ett fristående mål, en hårdvarumodell och assemblerdelar utanför anropskonventionen.
- **Fler mål**: hur bevisar man biblioteks-crates för olika arkitekturer och system? I dag stöds bara x86-64 Linux utan glibc.
- **Skala upp verifieringen**: i dag verifierar Rattle en Linux-användarprocess. Hur når vi satser om stora distribuerade system?
- **Stegvis införande**: hur underlättar vi att införa Rattle steg för steg i Rusts befintliga crate-graf och från ekosystem som JavaScript, JVM och .NET?
- **Verktyg och paket**: Rattle förutsätter fortfarande ett monorepo under Bazel och saknar paketregister.

## Tack

Rattle bygger på årtionden av arbete inom programspråksgemenskapen. Mest har vi att tacka dessa:

- **Rust**: Rattles syntax, typsystem, MIR och standardbibliotek följer Rust, och lånekontrollen följer Polonius. Utformningen av pinning kommer från withoutboats texter, särskilt Pinned Places (withoutboats, 2024).
- **RustBelt och efterföljare**: vår programlogik bygger på Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024), dess fortsättning (Gäher et al., OOPSLA 2026) och Nola (Matsushita et al., PLDI 2025).
- **Semantik**: MIR-semantiken vilar på MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) och VIP (Lepigre et al., POPL 2022).
- **Terminering och frihet från deadlock**: vi följer Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) och Ghost Signals (Reinhard et al., CAV 2021).
- **Verifierad kompilering**: våra backend-bevis följer artiklarna om CompCert (Leroy, CACM 2009) och Concurrent CompCert (Cuellar et al., Princeton TR 2020) samt Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Kompilatorer och runtimes**: stilen på generics kommer från Swift, många optimeringar från LLVM, den dataorienterade kompilatordesignen från Zig och allokatorns design från Mimalloc (Leijen et al., APLAS 2019).
- **Typteori**: AnTT implementerar kartesisk kubisk typteori (Angiuli et al., MSCS 2021) med högre induktiva typer (Cavallo et al., POPL 2019). Det vilar på cooltt, redtt, Agda, cctt och András Kovács smalltt, och biblioteken följer Lean och Mathlib.
- **Modell av processor och minne**: vi implementerar den etablerade icke-deterministiska operationella semantiken för x86-processorer. Instruktionssemantiken vilar på Intels och AMD:s manualer och på syntes ur observerade experimentdata, som i Stratified Synthesis (Heule et al., PLDI 2016). Minnesmodellen är x86-TSO (Sewell et al., CACM 2010).

Fullständiga listor: [relaterat arbete för Rattle](../../rattle/RELATED_WORK.md), [AnTT:s referenser](../../antt/docs/sources.md) och [notices](../../NOTICE).

## Tack

Tack till [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) och [Latchkey](https://latchkey.dev) för att de stöder Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Licens

Copyright 2026 Anthropic PBC

Koden är licensierad under [Apache License 2.0](../../LICENSE), om inte filen `NOTICE` eller en katalogs licens säger annat. [`NOTICE`](../../NOTICE) listar meddelanden om andras arbete.
