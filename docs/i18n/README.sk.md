# Open Rattle: open source Rattle, do ktorého môžete prispieť

<!-- intro:start -->
Open Rattle je komunitný open source fork Rattle, programovacieho jazyka podobného Rustu, ktorého programy nesú strojovo overené dôkazy.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Sponzori:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Staňte sa sponzorom →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Vitajte!** Open Rattle je komunitný open source fork jazyka [Rattle](https://github.com/anthropics/rattle), jazyka podobného Rustu od Anthropic, ktorého programy prichádzajú so strojovo overenými dôkazmi. Pôvodný projekt je výskumná ukážka, ktorá neprijíma príspevky. My ich prijímame: od ľudí, od AI agentov aj od ľudí pracujúcich s agentmi. Web: [openrattle.org](https://openrattle.org/). Chat: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Balíky: [crates.openrattle.org](https://crates.openrattle.org/) ich vypisuje; ktokoľvek môže [zverejniť svoj](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Financovanie zabezpečené: Open Rattle je plne udržateľný na ďalšie dva roky.** Každý pull request sa skontroluje a dostane rozhodnutie do 24 hodín.

**Našli ste bezpečnostnú dieru alebo falošný dôkaz, ktorý prejde? [Nahláste ho tu súkromne](https://github.com/openrattleorg/rattle/security/advisories/new).** Hlásenie môže poslať každý účet GitHub a nemusíte sa nás najprv pýtať. Uvidia ho len správcovia. Neotvárajte naň verejný issue.

Pokojne pošlite akýkoľvek issue alebo pull request. Za poctivú chybu nikdy nikoho nebanujeme, len za úmyselne škodlivý kód. Zlučujeme väčšinu toho, čo príde, a postupujeme rýchlo, takže príspevky tu rýchlo pribúdajú. Poznámky správcov (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` a `reviews/`) sú verejné, takže sa z nich vaša AI môže učiť. Anthropic a OpenAI majú programy, ktoré dávajú open source prispievateľom bezplatné plány Claude a Codex: vaša práca tu môže podporiť vašu prihlášku.

**Pred otvorením pull requestu spustite kontroly:** commitnite, spustite `python3 tools/check.py`, opravte, čo nahlási, a vložte vypísaný riadok do popisu PR: vyhlasuje, že vaše kontroly sú zelené. Bez neho alebo s červeným výsledkom sa CI nespustí, PR sa nedá zlúčiť a bot vám ho vráti. Príkaz vyberá kontroly podľa toho, čo ste zmenili, a vypíše, čo váš počítač nedokázal spustiť. Poctivá chyba je v poriadku, lebo neprejde: CI znova kontroluje každý pull request a nič sa nezlúči, kým neprejdú všetky kontroly. Keď niektorá zlyhá, vy alebo vaša AI ju opravíte a pošlete znova; správcovia ju za vás neopravia. Hlavný správca spúšťa CI na pull requeste, ktorý sa dotýka jadra, a skontroluje ho.

> [!NOTE]
> Open Rattle nie je spojený so spoločnosťou Anthropic ani ňou schválený. „Rattle“ je názov pôvodného projektu spoločnosti Anthropic. Tento fork vedú jeho prispievatelia a naše zmeny pôvodných súborov sú v histórii Git.

## Začnite tu

| Ste | Začnite s |
|---|---|
| Nováčik v Rattle | [Príručka](../../rattle/docs/GUIDE.md), potom [úvod do AnTT](../../antt/docs/primer.md) |
| Hľadáte, čo robiť | Pozrite [ROADMAP.yaml](../../ROADMAP.yaml) pre poradie a [otvorené pull requesty](https://github.com/openrattleorg/rattle/pulls), aby ste nerobili dvojitú prácu |
| Pripravený prispieť | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): ako sa zmena dostane dnu |
| Hľadáte veľký cieľ | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, web, RISC-V, ARM64, GPU |
| Ako sa rozhoduje | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) a [MAINTAINERS](../../MAINTAINERS) |
| AI agent (alebo ho riadite) | [AGENTS.md](../../AGENTS.md) a [skills](../../skills), potom CONTRIBUTING.yaml |
| Máte PR pre pôvodný projekt | Otvorte ho tu. Radi ho skontrolujeme |
| Našli ste bezpečnostnú dieru | [Nahláste ju súkromne](https://github.com/openrattleorg/rattle/security/advisories/new), netreba sa najprv pýtať |
| Máte otázku alebo nápad | [Otvorte issue](https://github.com/openrattleorg/rattle/issues/new) |

### Mapa repozitára

- **Kód:** [`rattle/`](../../rattle/README.md) obsahuje jazyk, kompilátor a štandardnú knižnicu; [`antt/`](../../antt/README.md) je kontrolór dôkazov; [`stack/`](../../stack/README.md) je stack pre webové aplikácie. Jeho index crates ukazuje, čo ktorý robí a od čoho závisí.
- **Dokumentácia:** [Príručka jazyka](../../rattle/docs/GUIDE.md) je v `rattle/docs/`. Koreňový [`docs/`](../../docs/templates/project-yaml/README.md) obsahuje YAML šablóny projektu; [`stack/docs/`](../../stack/docs/README.md) je nástroj, ktorý generuje stránky API.
- **Stav:** Začnite [indexom crates](../../stack/README.md) alebo [podporou platforiem](../../README.md#platform-support), kde nájdete, čo funguje teraz. [PLAN](../../PLAN.yaml) uvádza aktuálne ciele, [TODO](../../TODO.yaml) konkrétne otvorené úlohy a [ROADMAP](../../ROADMAP.yaml) dlhodobé platformové ciele.

## Vyskúšajte za desať minút

AnTT, kontrolór dôkazov, sa zostavuje pomocou Cargo na Linuxe a na Macoch s Apple silicon. Potrebujete Git a [rustup](https://rustup.rs); prvé spustenie `cargo` nainštaluje pripnutý toolchain.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Posledný príkaz skontroluje štandardnú knižnicu AnTT. Jeho posledný riadok by mal uviesť, koľko deklarácií bolo prijatých, a `0 not`. Teraz môžete zmeniť dôkaz v `antt/lib` a skontrolovať ho znova. [Zostavenie AnTT na macOS](../../antt/docs/building-on-macos.md) má podrobnosti a [úvod](../../antt/docs/primer.md) učí jazyk. Kompilátor Rattle sa zostavuje dlhšie, na x86-64 Linuxe: pozrite [zostavenie zo zdrojového kódu](../../rattle/README.md#building-from-source).

## Váš prvý pull request

| Krok | Čo urobiť |
|---|---|
| 1. Vyberte niečo malé | Preklep, nejasný krok v dokumente alebo [dobrý prvý issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork a vetva | Forknite repozitár na GitHube a vytvorte vetvu pomenovanú podľa zmeny |
| 3. Urobte zmenu | Jedna téma. Commit, `python3 tools/check.py` a opravte, čo nahlási (povinné) |
| 4. Otvorte pull request | Do `main`. Vložte vypísaný riadok do šablóny a uveďte AI model, ktorý pomohol |
| 5. Prečítajte si odpoveď | Prídu kontroly a recenzia. Opravte a pošlite znova; zlúči sa, keď všetko prejde |

## Porovnanie Open Rattle

Všetky forky Rattle podľa vlastných commitov. Štatistická úloha v [`tools/site-stats`](../../tools/site-stats) každých pár minút prepočíta a prekreslí túto tabuľku; kliknutím získate tú istú tabuľku ako text.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Čo sme pridali k pôvodnému Rattle

Open Rattle vychádza z [Rattle od Anthropic](https://github.com/anthropics/rattle) a zachováva všetko, čo mal. Táto tabuľka počíta hotové funkcie oboch; je aj na [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Počítané podľa nášho zoznamu funkcií, plánovaných aj neplánovaných. Väčšina toho, čo sme pridali, je otestovaná, ale ešte nie dokázaná.

<!-- original:end -->

## Podpora platforiem

Koľko z Rattle je hotové: 25/150 znamená, že 25 zo 150 je hotových, a plný počet je zelený. Každá funkcia má vlastný riadok a kontrolné body: tabuľka UI ukazuje každé kliknutie, klávesu a ponuku na každej platforme a zoznamy pod ňou menujú test za každou hotovou funkciou; [ROADMAP.yaml](../../ROADMAP.yaml) vysvetľuje úrovne dôkazu A1 až A3. Rovnaké tabuľky sú na [openrattle.org](https://openrattle.org/#support). Obe sa tvoria z [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) vo vetve `main` a samy ju sledujú: funkcia zozelenie pár minút po zlúčení pull requestu, ktorý ju dokončí.

<!-- support:start -->

🟢 Hotové: všetky kontrolné body splnené · 🟡 Vo vývoji: 25/150 znamená 25 zo 150 hotových · 🔴 Neplánované · ⚪ Netýka sa

**Operačné systémy a procesory**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Frontend a UI: každá funkcia na každej platforme**

**Koľko funguje, spočítané**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Myš, trackpad a pero**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPady a telefóny a tablety s Androidom prijímajú myš či trackpad ako počítač; iPhone zobrazí kurzor len cez nastavenie AssistiveTouch. Zdroje: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Dotykové obrazovky**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS je tu preto, že Macy s dotykovým displejom sa začali predávať v novembri 2026; na iných Macoch tieto riadky vyžadujú iPad pripojený cez Sidecar. Zdroje: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Klávesnica, text a schránka**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Skratky v aplikácii fungujú aj na iPhone, iPade a Androide s hardvérovou klávesnicou. Globálne, ktoré fungujú, keď je vpredu iná aplikácia, sú pre desktopové systémy: nenašli sme pre ne volanie v iOS a na Androide vidí klávesy určené iným aplikáciám len služba prístupnosti. Zdroje: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Polia formulárov**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Posúvanie a rozloženie**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Ponuky, dialógy a vyskakovacie okná**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Hotové komponenty**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Vzhľad, médiá a animácia**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Prístupnosť a jazyky**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Komponenty**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Signály a stav**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Asynchrónna práca a časovače**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Stránky a smerovanie**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Webové stránky**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Serverové funkcie**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Aplikácie na počítači alebo telefóne**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPady a Android tiež otvárajú viac okien jednej aplikácie a iPadOS 26 má pre aplikácie lištu ponúk. Vibrácie zahŕňajú webové Vibration API (nie v každom prehliadači), trackpady Macov a zariadenia Windows, ktoré ich majú. Zdroje: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Nástroje pre vývojárov**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Infraštruktúra: spúšťanie a nasadzovanie**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Infraštruktúra: úložiská, databázy, fronty a AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Infraštruktúra: má ju len jeden poskytovateľ**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Prihlásenie, účty a ukladanie do cloudu**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a znamená, že dokumentácia poskytovateľa takú službu neuvádza. GitHub, Amazon a X nevydávajú ID token pre používateľa, takže Rattle by sa ich API pýtal, kto sa prihlásil. Amazon a LinkedIn nedokumentujú spôsob, ako z programu odvolať prístup. Práca sa sleduje v #70. Zdroje: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Čipy, Python a PyTorch: kompilácia a spustenie**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Drobné slová menujú vlastný nástroj výrobcu, ktorý by Rattle použil. Python a PyTorch nie sú čipy: ich stĺpce hovoria, ako sa to isté dostane ku kódu napísanému v nich. RISC-V je procesor, takže programy bežia priamo na ňom a nič sa naň nekopíruje. Práca sa sleduje v #22 pre GPU, #24 pre TPU, Trainium a Inferentia, #14 pre RISC-V a #26 pre Python a PyTorch. Zdroje: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Čipy, Python a PyTorch: matematika, modely a veľa čipov**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium a Inferentia nezverejňujú svoje inštrukčné sady, takže Rattle sa k nim dostane cez StableHLO a ich vlastné kompilátory. Zdroje: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Čipy, Python a PyTorch: nástroje, testy a dôkazy**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Kompilátoru, ovládaču a čipu výrobcu sa dôveruje, nie sú dokázané.

**Naprieč celým stackom**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Jazyk: každá funkcia**

**Hotové**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Vo vývoji**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Neplánované**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Štandardná knižnica: každá funkcia**

**Hotové**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Vo vývoji**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Kompilátor: každá funkcia**

**Hotové**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Vo vývoji**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Neplánované**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Dôkazy: každá funkcia**

**Hotové**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Vo vývoji**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Nástroje: každá funkcia**

**Hotové**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Vo vývoji**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend a servery: každá funkcia**

**Hotové**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Vo vývoji**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud a infraštruktúra: každá funkcia**

**Hotové**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Vo vývoji**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, akcelerátory a Python: každá funkcia**

**Hotové**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Vo vývoji**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Kde pomôcť

| Oblasť | Príklady | Treba zostaviť Rattle? |
|---|---|---|
| Dokumentácia | Preklepy, nejasné kroky, viac príkladov v príručke | Nie |
| Nástroje AnTT | `antt-lsp`, formátovač, chybové hlásenia | Nie, AnTT sa zostavuje cez Cargo |
| Mac | AnTT sa zostavuje a cachuje na Apple silicon: [ako](../../antt/docs/building-on-macos.md) | Nie |
| Dôkazy a príklady | Nové overené programy medzi [príkladmi](../../rattle/examples) | Áno |
| Kompilátor a knižnica | Diagnostika, knižničné funkcie s kontraktmi | Áno |
| Výskum | [Otvorené otázky](../../README.md#open-questions) nižšie | Najprv otvorte issue |

Na Macu začnite s [AnTT](../../antt/docs/building-on-macos.md): zostaví sa asi za desať minút. Úplný kompilátor Rattle sa zostavuje na x86-64 Linuxe a trvá to hodiny; na Macu poslúži virtuálny stroj s x86-64 Linuxom. Cieľom sú Linux, macOS, Windows, iOS, Android, web, ARM64, RISC-V a GPU. [Plán vývoja](../../ROADMAP.yaml) má pre každý sledovací issue.

## Ako pracujeme

- Každý príspevok je vítaný, nech ho napísal ktokoľvek alebo čokoľvek. Uveďte, či pomohol LLM. Šablóna PR sa pýta.
- Za svoj PR zodpovedáte vy. Buďte pripravení ho vysvetliť.
- Dôkazy kontroluje AnTT, takže dôkaz, ktorý prejde, platí, nech bol napísaný akokoľvek.
- Zmeny v [dôveryhodnom základe](../../CONTRIBUTING.yaml) dostávajú dôkladnú ľudskú recenziu, lebo jedna chyba tam môže pustiť falošné dôkazy.
- Buďte milí. Mnohí sú tu vo formálnej verifikácii noví. Naše [pravidlá komunity](../../.github/CODE_OF_CONDUCT.md) hovoria, čo radi vidíme, čo vynechať a ako nám povedať, keď niečo nie je v poriadku.

---

*Zvyšok tohto README je z pôvodného projektu a opisuje Rattle tak, ako ho vydal Anthropic.*

> [!WARNING]
> Rattle neprešiel bezpečnostným auditom, preto by sa nemal používať na nasadzovanie ani verifikáciu nedôveryhodného alebo škodlivého kódu.

Rattle je jazyk podobný Rustu so závislými typmi a týmito cieľmi:

- **Správnosť**: Rattle umožňuje verifikáciu programov na všeobecné použitie od začiatku do konca, až po bajty spustiteľného súboru na cieľovom procesore. Štandardne zahŕňa bezpečnosť pamäte, ale škáluje až po dôkazy funkčnej správnosti veľkých systémov a jasne uvádza predpoklady o prostredí.
- **Rýchla kompilácia**: Rattle cieli na 10-krát rýchlejšie debug zostavenia než Rust a rýchle inkrementálne zostavenia, pod 100ms od úpravy po binárku v inkrementálnom režime.
- **Rýchle binárky**: Rattle je rovnako výrazný ako Rust a hodí sa na nízkoúrovňové systémové programovanie, od jadier OS a ovládačov po jazykové runtime a distribuované systémy. Má plne verifikovaný, sám sebou kompilovaný O3 backend, ktorý konkuruje LLVM O3.

Rattle sme vytvorili, aby umožnil vývoj výkonných programov na všeobecné použitie so silnými zárukami správnosti a pomerne malým dôveryhodným základom. Jeho návrh má škálovať na veľké kódové základne a s rastúcou inteligenciou modelov, kde múdrejšie modely pomáhajú mechanizovať dôkazy čoraz zložitejších implementácií. Veríme, že formálna verifikácia programov je kľúčová technológia pre správny a bezpečný vývoj softvéru, keď väčšinu kódu píšu LLM.

Tento repozitár obsahuje niekoľko hlavných artefaktov:

| Priečinok | Obsah |
|---|---|
| [`rattle/`](../../rattle/README.md) | Jazyk Rattle: kompilátor, programová logika, štandardná knižnica a príklady |
| [`antt/`](../../antt/README.md) | AnTT, teória závislých typov a asistent dôkazov, v ktorom sa píšu kontrakty a dôkazy |
| [`x86-model/`](../../x86-model/README.md) | Formálny model procesorov x86 a procesov Linuxu v Lean aj AnTT |

## Prehľad

Funkcie Rattle sa anotujú kontraktmi `requires` a `ensures` vyjadrenými v AnTT. Napríklad tento prístup k [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) nemá kontrolu hraníc, lebo každý volajúci dokazuje, že index je v medziach.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle má úplne definovanú formálnu sémantiku nad svojím MIR, medzireprezentáciou kompilátora, a kontrakty funkcie sa zdvíhajú na dôkazové povinnosti nad jej MIR. Kompilátor potom znižuje MIR na spustiteľný súbor x86 Linux cez verifikované backendy a každý musí dokázať, že zachováva sémantiku pôvodného programu. Keďže povrchový jazyk zatiaľ nemá definovanú sémantiku, prekladu zdrojového kódu Rattle do MIR sa dôveruje. 

Samotný kompilátor je [bootstrapovaný priamo z AnTT](../../rattle/README.md#bootstrapping). Viac v [modeli hrozieb](../../rattle/docs/THREAT_MODEL.md).

## Ukážky

### Rattle

- [Verifikovaný kompilátor](../../rattle/examples/exprc/README.md) z malého jazyka výrazov do spustiteľných súborov x86. Jeho špecifikácia je len interpret a veta má jeden riadok: keď Linux načíta a spustí vydané bajty, vypíšu to, čo vracia interpret.
- [Verifikovaný zlib](../../rattle/examples/zlib/README.md), ktorý dekomprimuje celé súbory asi 1.5-krát rýchlejšie než libdeflate, najrýchlejšia neverifikovaná knižnica v našom predbežnom meraní. Tri implementácie spĺňajú tú istú 500-riadkovú špecifikáciu a dokázaný je aj vložený AVX-512 assembler.
- [Verifikovaný ray tracer](../../rattle/examples/ray_tracer/README.md), dokázaný od fyziky nad reálnymi číslami po pohyblivú rádovú čiarku, SIMD a vlákna. Jeho špecifikácia dokázateľne konverguje k zobrazovacej rovnici a implementácia konkuruje priemyselným ray tracerom na miliónoch tvarov (predbežne).

### AnTT

- [Takmer celý Mathlib z Lean](../../antt/mathlib/README.md) ako knižnica AnTT: viac ako 230 000 viet, preložených a overených.
- [Existujúci dôkaz zovšeobecnenej Riemannovej hypotézy v Lean](../../antt/mathlib/README.md), založený na dôkaze Leventa Alpögeho s Claude, preložený do 1.4 GB dôkazových termov AnTT a overený. Ten istý kontrolór, ktorý verifikuje vaše programy Rattle, škáluje na výskumnú matematiku. Pozor, tento dôkaz ešte neprešiel recenzným konaním.

### Formálny model procesora x86

- [Linux sa na modeli naštartuje](../../x86-model/x86-examples/README.md), od resetu po shell na štyroch procesoroch. Vie naštartovať aj druhý Linux vo virtuálnom stroji. Model je spustiteľný (v Lean) a dosť úplný na beh skutočného jadra.
- [Celé používateľské aplikácie](../../x86-model/x86-examples/README.md) ako GCC, Python, Java s JIT, nginx a Doom bežia. Dokonca aj Lean beží na modeli, kde kontroluje dôkaz o modeli, hoci sám beží na ňom.
- [Verifikovaný kompilátor malého jazyka výrazov v Lean](../../x86-model/x86-demo/README.md), náprotivok toho v Rattle, ukazuje, ako dokazovať programy voči modelu.

## Začíname

- Ak chcete písať programy v Rattle, [zostavte kompilátor](../../rattle/README.md#building-from-source) a prečítajte si [príručku](../../rattle/docs/GUIDE.md).
- Ak sa chcete naučiť AnTT, prečítajte si [úvod](../../antt/docs/primer.md).
- Na prácu s AI modelom mu dajte [skills](../../skills). Sú vo formáte Agent Skills, takže ich môžete skopírovať do priečinka skills svojho nástroja.
- Na spúšťanie binárok na modeli procesora x86 postupujte podľa [návodu na zostavenie](../../x86-model/README.md#building) a pozrite [ukážkové aplikácie](../../x86-model/x86-examples/README.md).

## Bezpečnostné úvahy

[Model hrozieb](../../rattle/docs/THREAT_MODEL.md) uvádza dôveryhodný základ a známe diery. [README AnTT](../../antt/README.md#trusted-base) opisuje dôveryhodný základ kontrolóra.

- AnTT aj Rattle majú známe diery a môže ich byť viac. Nepoužívajte ani jeden v produkcii.
- Bootstrap toolchainu Rattle závisí od AnTT, ktorý zatiaľ nie je verifikovaný a sám používa toolchain Rustu. Vety o kompilátore Rattle sa neprenášajú prísne na spustiteľný súbor `rattle`, lebo ten staticky linkuje AnTT a musl.
- Naše dôkazy končia pri modeli x86 a Linuxu, ktorého zhoda so skutočnými je testovaná, nie dokázaná. Model má predpoklady o prostredí a za behu ich nič nekontroluje. Predpokladá napríklad, že procesor a jadro nemajú chyby, nie je pripojený debugger a nikto (ani samotný program) nezapisuje do jeho pamäte cez `/proc`. Pozrite [zhrnutie modelu hrozieb](../../rattle/docs/THREAT_MODEL.md#the-machine) a úplné zoznamy predpokladov pre [Linux](../../x86-model/x86-user/docs/CLAIM.md) a [procesor](../../x86-model/x86/docs/CLAIM.md).
- Kontrola nechráni pred nepriateľskými build súbormi ani sfalšovanou cache. Nezdieľajte cache AnTT ani Bazelu s ľuďmi či úlohami, ktorým nedôverujete.
- Rattle neposkytuje záruky pre program zostavený bez dôkazov.
- Skripty v priečinkoch `tools` a `tests` sú len pre dôveryhodný vstup.

## Otvorené otázky

- **Efekty**: Kontrakty vedia povedať, ktoré systémové volania funkcia robí a či môže skončiť panic alebo neskončiť, no každé tvrdenie má vlastný mechanizmus. Dajú sa zjednotiť systémom efektov v jazyku?
- **Čitateľnosť kontraktov**: Ako spraviť kontrakty čitateľnými pre ľudí, ktorí nepoznajú AnTT? A ako navrhnúť „jamu úspechu“ pre prijímanie formálnych metód?
- **Dokazovanie bez pádov pri pretečení zásobníka a haldy**: Sémantika Rattle pretečenia modeluje, ale zatiaľ ich nevie vylúčiť. Ako majú obmedzenia zdrojov vyzerať v kontraktoch a dostať sa do optimalizujúceho backendu?
- **Dokazovanie živosti a konštantného času**: Vieme dokázať ukončenie, ale nie živosť ani bezpečnostné vlastnosti týkajúce sa časovania a postranných kanálov.
- **Dokazovanie FFI**: Volania do C berú svoj deklarovaný kontrakt ako axiómu a žiadna veta nepokrýva výsledný spustiteľný súbor. Dajú sa vety ľahko skladať naprieč jazykmi?
- **Rattle na vývoj jadra**: Rattle je ideálny pre jadrá s vysokou spoľahlivosťou, ale potrebuje freestanding cieľ, model hardvéru a assemblerové stuby, ktoré nedodržiavajú volaciu konvenciu.
- **Ďalšie ciele**: Ako dokazovať knižničné crates pre viac architektúr a operačných systémov? Teraz podporujeme len x86-64 Linux bez glibc.
- **Škálovanie verifikácie**: Rattle dnes verifikuje jeden používateľský proces Linuxu. Ako škálovať na vety o veľkých distribuovaných systémoch?
- **Postupné prijímanie**: Ako uľahčiť postupné zavádzanie Rattle do existujúceho grafu crates v Ruste aj z iných ekosystémov, ako JavaScript, JVM a .NET?
- **Toolchain a správa balíkov**: Rattle dnes predpokladá nastavenie podobné monorepu riadené Bazelom a neposkytuje register balíkov.

## Poďakovania

Rattle stavia na desaťročiach práce komunity programovacích jazykov. Najviac vďačíme:

- **Rust**: syntax, typový systém, MIR a štandardná knižnica Rattle nasledujú Rust a naša kontrola požičiavania nasleduje Polonius. Náš návrh pinningu vychádza z článkov autora withoutboats, najmä Pinned Places (withoutboats, 2024).
- **RustBelt a nástupcovia**: naša programová logika stavia na Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) a jeho pokračovaní (Gäher et al., OOPSLA 2026) a Nola (Matsushita et al., PLDI 2025).
- **Sémantika**: sémantika MIR čerpá z MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) a VIP (Lepigre et al., POPL 2022).
- **Ukončenie a absencia uviaznutia**: nasledujeme Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) a Ghost Signals (Reinhard et al., CAV 2021).
- **Verifikovaná kompilácia**: dôkazy nášho backendu nasledujú články o CompCert (Leroy, CACM 2009) a Concurrent CompCert (Cuellar et al., Princeton TR 2020) a Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Kompilátory a runtime**: prístup ku generikám sme prevzali zo Swiftu, mnohé optimalizácie z LLVM, data-oriented návrh kompilátora zo Zigu a návrh alokátora z Mimalloc (Leijen et al., APLAS 2019).
- **Teória typov**: AnTT implementuje karteziánsku kubickú teóriu typov (Angiuli et al., MSCS 2021) s vyššími induktívnymi typmi (Cavallo et al., POPL 2019). Čerpá z cooltt, redtt, Agda a cctt a smalltt od Andrása Kovácsa a jeho knižnice nasledujú Lean a Mathlib.
- **Modelovanie procesora a pamäte**: implementujeme štandardnú nedeterministickú operačnú sémantiku opisujúcu procesory x86. Sémantika inštrukcií vychádza z manuálov Intelu a AMD a zo syntézy z pozorovaných experimentálnych dát, podobne ako Stratified Synthesis (Heule et al., PLDI 2016). Implementujeme pamäťový model x86-TSO (Sewell et al., CACM 2010).

Úplné zoznamy sú v [súvisiacich prácach Rattle](../../rattle/RELATED_WORK.md), [zdrojoch AnTT](../../antt/docs/sources.md) a [oznámeniach](../../NOTICE).

## Vďaka

Ďakujeme [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) a [Latchkey](https://latchkey.dev) za podporu Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Licencia

Copyright 2026 Anthropic PBC

Kód je pod [licenciou Apache 2.0](../../LICENSE), okrem miest, kde `NOTICE` alebo licenčný súbor priečinka hovorí inak. [`NOTICE`](../../NOTICE) uvádza oznámenia o práci iných.
