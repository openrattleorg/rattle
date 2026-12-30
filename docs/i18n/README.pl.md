# Open Rattle: otwarty Rattle, który możesz współtworzyć

<!-- intro:start -->
Open Rattle to otwarty fork Rattle prowadzony przez społeczność. Rattle to podobny do Rusta język programowania, którego programy niosą dowody sprawdzane maszynowo.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Sponsorzy:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Zostań sponsorem →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Witaj!** Open Rattle to otwarty, społecznościowy fork [Rattle](https://github.com/anthropics/rattle), podobnego do Rusta języka od Anthropic, którego programy mają dowody sprawdzane maszynowo. Oryginał to podgląd badawczy, który nie przyjmuje wkładu. My tutaj przyjmujemy: od ludzi, od agentów AI i od osób pracujących z agentami. Strona: [openrattle.org](https://openrattle.org/). Czat: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Skrzynki: [crates.openrattle.org](https://crates.openrattle.org/) je wymienia; każdy może [opublikować własną](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Sfinansowany: Open Rattle jest w pełni zabezpieczony na najbliższe dwa lata.** Każdy pull request jest przeglądany i rozstrzygany w ciągu 24 godzin.

**Znalazłeś lukę bezpieczeństwa albo fałszywy dowód, który przechodzi? [Zgłoś prywatnie tutaj](https://github.com/openrattleorg/rattle/security/advisories/new).** Może to zrobić każde konto GitHub, nie musisz nas pytać. Zgłoszenie widzą tylko opiekunowie. Prosimy, nie otwieraj w tej sprawie publicznego zgłoszenia.

Śmiało wysyłaj każde zgłoszenie i pull request. Nigdy nikogo nie banujemy za uczciwy błąd, tylko za celowy złośliwy kod. Scalamy większość tego, co przychodzi, i działamy szybko, więc wkład szybko się tu gromadzi. Robocze notatki opiekunów (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml`, `reviews/`) są publiczne, aby twoja AI mogła się z nich uczyć. Anthropic i OpenAI mają programy dające współtwórcom open source darmowe plany Claude i Codex: twoja praca tutaj może wesprzeć zgłoszenie.

**Uruchom testy przed otwarciem pull requestu:** zrób commit, uruchom `python3 tools/check.py`, popraw to, co zgłosi, i wklej w opisie wypisaną linię: stwierdza ona, że twoje testy przeszły. Bez niej lub z czerwonym wynikiem CI nie rusza, pull requestu nie da się scalić i bot odsyła go tobie. Polecenie samo dobiera testy do twojej zmiany i wypisuje, czego twój komputer nie mógł uruchomić. Uczciwy błąd jest w porządku, bo nie przejdzie: CI ponownie sprawdza każdy pull request i nic nie jest scalane, dopóki wszystko nie przejdzie. Jeśli test zawiedzie, ty lub twoja AI go naprawiacie i wysyłacie ponownie; opiekunowie nie naprawiają go za ciebie. W pull requestach dotykających jądra opiekun jądra uruchamia CI i je przegląda.

> [!NOTE]
> Open Rattle nie jest powiązany z Anthropic ani przez Anthropic popierany. "Rattle" to nazwa oryginalnego projektu Anthropic. Fork prowadzą jego współtwórcy, a nasze zmiany w oryginalnych plikach widać w historii Git.

## Od czego zacząć

| Ty | Zacznij od |
|---|---|
| Nowy w Rattle | [Przewodnik](../../rattle/docs/GUIDE.md), potem [samouczek AnTT](../../antt/docs/primer.md) |
| Szukasz czegoś do zrobienia | Kolejność w [ROADMAP.yaml](../../ROADMAP.yaml); by nie dublować: [otwarte pull requesty](https://github.com/openrattleorg/rattle/pulls) |
| Gotów współtworzyć | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): jak trafia zmiana |
| Szukasz dużego celu | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, sieć, RISC-V, ARM64, GPU |
| Jak zapadają decyzje | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) i [MAINTAINERS](../../MAINTAINERS) |
| Agent AI (lub jego użytkownik) | [AGENTS.md](../../AGENTS.md) i [skills](../../skills), potem CONTRIBUTING.yaml |
| Masz pull request w oryginale | Otwórz go tutaj. Chętnie go przejrzymy |
| Znalazłeś lukę | [Zgłoś prywatnie](https://github.com/openrattleorg/rattle/security/advisories/new), bez pytania |
| Masz pytanie lub pomysł | [Otwórz zgłoszenie](https://github.com/openrattleorg/rattle/issues/new) |

### Mapa repozytorium

- **Kod:** [`rattle/`](../../rattle/README.md) zawiera język, kompilator i bibliotekę standardową; [`antt/`](../../antt/README.md) weryfikator dowodów; [`stack/`](../../stack/README.md) stos aplikacji webowych. Jego indeks skrzynek mówi, co robi każda i od czego zależy.
- **Dokumentacja:** [przewodnik po języku](../../rattle/docs/GUIDE.md) jest w `rattle/docs/`. Główny [`docs/`](../../docs/templates/project-yaml/README.md) zawiera szablony YAML projektu; [`stack/docs/`](../../stack/docs/README.md) to generator stron API.
- **Stan:** co dziś działa, pokazuje [indeks skrzynek](../../stack/README.md) lub [obsługa platform](../../README.md#platform-support). [PLAN](../../PLAN.yaml) zawiera bieżące cele, [TODO](../../TODO.yaml) zdefiniowaną otwartą pracę, [ROADMAP](../../ROADMAP.yaml) dalsze cele platformowe.

## Wypróbuj w dziesięć minut

Weryfikator AnTT buduje się przez Cargo na Linuksie i na Macu z Apple silicon. Potrzebujesz Git i [rustup](https://rustup.rs); pierwsze uruchomienie `cargo` instaluje przypięty zestaw narzędzi.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Ostatnie polecenie sprawdza bibliotekę standardową AnTT. Jego ostatnia linia powinna podać liczbę przyjętych deklaracji i `0 not`. Teraz zmień dowód w `antt/lib` i sprawdź ponownie. Szczegóły w [budowaniu AnTT na macOS](../../antt/docs/building-on-macos.md), a języka uczy [samouczek](../../antt/docs/primer.md). Kompilator Rattle buduje się dłużej, na x86-64 Linux: zobacz [budowanie ze źródeł](../../rattle/README.md#building-from-source).

## Twój pierwszy pull request

| Krok | Co robisz |
|---|---|
| 1. Wybierz coś małego | Literówka, niejasny krok lub [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork i gałąź | Zrób fork na GitHubie, utwórz gałąź nazwaną od zmiany |
| 3. Wprowadź zmianę | Jeden temat. Commit, `python3 tools/check.py`, popraw (obowiązkowe) |
| 4. Otwórz pull request | Do `main`. Wklej wypisaną linię, podaj AI, jeśli pomagała |
| 5. Przeczytaj odpowiedź | Przyjdą testy i recenzja. Popraw i wyślij; scalenie po przejściu |

## Porównanie Open Rattle

Wszystkie forki Rattle według własnych commitów. Zadanie statystyk w [`tools/site-stats`](../../tools/site-stats) liczy je i rysuje tę tabelę co kilka minut; kliknij, by zobaczyć ją jako tekst.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Co dodaliśmy do oryginalnego Rattle

Open Rattle wychodzi od [Rattle od Anthropic](https://github.com/anthropics/rattle) i zachowuje wszystko, co w nim jest. Tabela liczy ukończone funkcje w obu; jest też na [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Liczby dotyczą naszej listy funkcji, planowanych i nie. Większość dodanych rzeczy jest przetestowana, jeszcze nie udowodniona.

<!-- original:end -->

## Obsługa platform

Jak kompletny jest Rattle w liczbach: 25/150 to 25 ze 150 ukończonych, w pełni ukończone są na zielono. Każda funkcja ma wiersz z punktami kontrolnymi: tabela interfejsów pokazuje każde kliknięcie, klawisz i menu na każdej platformie, listy pod nią nazywają test stojący za każdą ukończoną funkcją, a poziomy dowodu A1–A3 wyjaśnia [ROADMAP.yaml](../../ROADMAP.yaml). Te same tabele są na [openrattle.org](https://openrattle.org/#support). Oba powstają z [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) na `main` i śledzą go automatycznie: funkcja robi się zielona kilka minut po scaleniu pull requestu, który ją kończy.

<!-- support:start -->

🟢 ukończone: wszystkie punkty zaliczone · 🟡 w toku: 25/150 to 25 ze 150 ukończonych · 🔴 nieplanowane · ⚪ nie dotyczy

**Systemy operacyjne i procesory**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Frontend: każda funkcja na każdej platformie**

**Ile działa, w liczbach**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Mysz, gładzik i rysik**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad oraz telefony i tablety z Androidem przyjmują mysz lub gładzik jak komputer; iPhone pokazuje wskaźnik tylko z ustawieniem AssistiveTouch. Źródła: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Ekrany dotykowe**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS jest tu uwzględniony, bo od listopada 2026 sprzedawane są Maki z ekranem dotykowym; na innych te wiersze wymagają iPada podłączonego przez Sidecar. Źródła: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Klawiatura, tekst i schowek**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Skróty wewnątrz aplikacji działają też na iPhonie, iPadzie i Androidzie z klawiaturą fizyczną. Skróty globalne, działające, gdy inna aplikacja jest na wierzchu, są dla komputerów: nie znaleźliśmy takiego wywołania w iOS, a w Androidzie klawisze innych aplikacji widzi tylko accessibility service. Źródła: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Pola formularzy**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Przewijanie i układ**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Menu, okna dialogowe i wyskakujące**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Gotowe komponenty**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Wygląd, multimedia i ruch**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Dostępność i języki**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Komponenty**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Sygnały i stan**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Praca asynchroniczna i timery**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Strony i routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Strony internetowe**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Funkcje serwerowe**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Aplikacje na komputer i telefon**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad i Android też otwierają wiele okien jednej aplikacji, a w iPadOS 26 aplikacje mają pasek menu. Wibracje działają przez Vibration API w sieci (nie w każdej przeglądarce), na gładzikach Maca i na sprzęcie Windows, który je obsługuje. Źródła: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Narzędzia programisty**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Infrastruktura: uruchamianie i wdrażanie**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Infrastruktura: pamięć, bazy danych, kolejki i AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Infrastruktura: tylko u jednego dostawcy**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Logowanie, konta i zapisy w chmurze**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a oznacza, że dokumentacja dostawcy nie wymienia tej usługi. GitHub, Amazon i X nie wydają tokenu ID użytkownika, więc Rattle zapyta ich API, kto się zalogował. Amazon i LinkedIn nie opisują, jak cofnąć dostęp z programu. Praca jest śledzona w #70. Źródła: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Układy, Python i PyTorch: kompilacja i uruchamianie**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Mała linia nazywa narzędzia producenta, których użyje Rattle. Python i PyTorch to nie układy: ich kolumny pokazują, jak to samo polecenie dociera tam do kodu. RISC-V to procesor, więc programy działają na nim bezpośrednio i nic nie jest kopiowane. Praca jest śledzona w #22 dla GPU, #24 dla TPU, Trainium i Inferentia, #14 dla RISC-V oraz #26 dla Pythona i PyTorch. Źródła: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Układy, Python i PyTorch: matematyka, modele i wiele układów**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium i Inferentia nie publikują zestawów instrukcji, więc Rattle dociera do nich przez StableHLO i ich kompilatory. Źródła: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Układy, Python i PyTorch: narzędzia, testy i dowody**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Kompilatorowi, sterownikowi i układowi producenta się ufa, nie są udowodnione.

**W całym ekosystemie**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Język: wszystkie funkcje**

**Ukończone**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**W toku**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Nieplanowane**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Biblioteka standardowa: wszystkie funkcje**

**Ukończone**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**W toku**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Kompilator: wszystkie funkcje**

**Ukończone**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**W toku**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Nieplanowane**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Dowody: wszystkie funkcje**

**Ukończone**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**W toku**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Narzędzia: wszystkie funkcje**

**Ukończone**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**W toku**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend i serwery: wszystkie funkcje**

**Ukończone**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**W toku**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Chmura i infrastruktura: wszystkie funkcje**

**Ukończone**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**W toku**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, akceleratory i Python: wszystkie funkcje**

**Ukończone**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**W toku**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Gdzie pomoc najbardziej się przyda

| Obszar | Przykłady | Czy trzeba budować Rattle? |
|---|---|---|
| Dokumentacja | Literówki, niejasne kroki, nowe przykłady w przewodniku | Nie |
| Narzędzia AnTT | `antt-lsp`, formater, komunikaty błędów | Nie, AnTT buduje się przez Cargo |
| Mac | AnTT buduje się i cachuje na Apple silicon: [jak](../../antt/docs/building-on-macos.md) | Nie |
| Dowody i przykłady | Nowe zweryfikowane programy wśród [przykładów](../../rattle/examples) | Tak |
| Kompilator i biblioteka | Diagnostyka, funkcje biblioteki z kontraktami | Tak |
| Badania | [Otwarte problemy](../../README.md#open-questions) poniżej | Najpierw otwórz zgłoszenie |

Na Macu zacznij od [AnTT](../../antt/docs/building-on-macos.md): buduje się w około dziesięć minut. Pełny kompilator Rattle buduje się na x86-64 Linux i trwa to godziny; na Macu wystarczy maszyna wirtualna x86-64 Linux. Cel to Linux, macOS, Windows, iOS, Android, sieć, ARM64, RISC-V i GPU. [Plan rozwoju](../../ROADMAP.yaml) ma zgłoszenie dla każdego z nich.

## Jak pracujemy

- Wkład jest mile widziany, kimkolwiek lub czymkolwiek jest autor. Napisz, czy pomagał model językowy. Szablon pull requestu o to pyta.
- Odpowiadasz za swój pull request. Bądź gotów go wyjaśnić.
- AnTT weryfikuje dowody, więc dowód, który przechodzi, liczy się niezależnie od sposobu napisania.
- Zmiany w [zaufanej bazie](../../CONTRIBUTING.yaml) przechodzą staranny przegląd człowieka, bo jeden błąd tam przepuszcza fałszywe dowody.
- Bądź miły. Wiele osób jest tu nowych w weryfikacji formalnej. [Kodeks postępowania](../../.github/CODE_OF_CONDUCT.md) mówi, co witamy, czego unikać i jak zgłosić nam problem.

---

*Reszta tego pliku pochodzi z oryginału i opisuje Rattle tak, jak wydał je Anthropic.*

> [!WARNING]
> Rattle nie przeszedł audytu bezpieczeństwa i nie należy go używać do wdrażania ani weryfikowania niezaufanego lub złośliwego kodu.

Rattle to język z typami zależnymi podobny do Rusta, z następującymi celami:

- **Poprawność**: Rattle umożliwia pełną weryfikację programów ogólnego przeznaczenia aż do bajtów pliku wykonywalnego na docelowym procesorze. Bezpieczeństwo pamięci jest domyślne, podejście skaluje się do dowodów poprawności funkcjonalnej dużych systemów i jawnie podaje założenia o środowisku.
- **Szybka kompilacja**: Rattle celuje w 10× szybsze buildy debug niż Rust i szybkie buildy przyrostowe: poniżej 100ms od edycji do pliku binarnego w trybie przyrostowym.
- **Szybkie pliki binarne**: Rattle jest tak wyrazisty jak Rust i nadaje się do niskopoziomowego programowania systemowego, od jąder i sterowników po środowiska uruchomieniowe i systemy rozproszone. Ma własny, w pełni zweryfikowany backend O3 konkurujący z LLVM O3.

Stworzyliśmy Rattle, aby wysokowydajne programy ogólnego przeznaczenia można było pisać z mocnymi gwarancjami poprawności i względnie małą zaufaną bazą. Jest zaprojektowany, by skalować się z większymi bazami kodu i rosnącą inteligencją modeli: mądrzejsze modele pomagają zmechanizować dowody coraz bardziej złożonych implementacji. Wierzymy, że weryfikacja formalna to kluczowa technika dla poprawnego i bezpiecznego oprogramowania, gdy modele językowe piszą większość kodu.

Repozytorium ma następujące główne części:

| Folder | Zawartość |
|---|---|
| [`rattle/`](../../rattle/README.md) | Język Rattle: kompilator, logika programów, biblioteka standardowa, przykłady |
| [`antt/`](../../antt/README.md) | AnTT: teoria typów zależnych i asystent dowodzenia dla kontraktów i dowodów |
| [`x86-model/`](../../x86-model/README.md) | Formalny model procesorów x86 i procesów Linux, w Lean i AnTT |

## Krótki przegląd

Funkcje Rattle mają kontrakty `requires` i `ensures` pisane w AnTT. Na przykład [ten akcesor `Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) nie sprawdza granic, bo każdy wywołujący dowodzi, że indeks mieści się w zakresie.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle ma w pełni zdefiniowaną semantykę formalną dla MIR, reprezentacji pośredniej kompilatora, a kontrakty funkcji stają się zobowiązaniami dowodowymi na jej MIR. Kompilator obniża potem MIR do pliku wykonywalnego x86 Linux przez zweryfikowane backendy, z których każdy musi dowieść, że zachowuje semantykę programu źródłowego. Język powierzchniowy nie ma jeszcze zdefiniowanej semantyki, więc obniżaniu ze źródła Rattle do MIR się ufa.

Sam kompilator [bootstrapuje się bezpośrednio z AnTT](../../rattle/README.md#bootstrapping). Więcej w [modelu zagrożeń](../../rattle/docs/THREAT_MODEL.md).

## Pokazy

### Rattle

- [Zweryfikowany kompilator](../../rattle/examples/exprc/README.md) z małego języka wyrażeń do plików wykonywalnych x86. Specyfikacja to tylko interpreter, a twierdzenie ma jedną linię: gdy Linux załaduje i uruchomi wygenerowane bajty, wypiszą to, co zwraca interpreter.
- [Zweryfikowana biblioteka zlib](../../rattle/examples/zlib/README.md) dekompresuje całe pliki około 1,5× szybciej niż libdeflate, najszybsza niezweryfikowana biblioteka w naszych wstępnych pomiarach. Trzy implementacje spełniają jedną specyfikację o 500 liniach, a nawet wstawki asemblera AVX-512 są udowodnione.
- [Zweryfikowany ray tracer](../../rattle/examples/ray_tracer/README.md) udowodniony od fizyki na liczbach rzeczywistych aż po zmiennoprzecinkowe, SIMD i wątki. Specyfikacja dowodliwie zbiega do równania renderingu, a implementacja konkuruje z produkcyjnymi tracerami na milionach kształtów (wstępnie).

### AnTT

- [Niemal cała Mathlib z Lean](../../antt/mathlib/README.md) jako biblioteka AnTT: ponad 230 000 twierdzeń, przetłumaczonych i sprawdzonych.
- [Istniejący dowód w Lean uogólnionej hipotezy Riemanna](../../antt/mathlib/README.md), oparty na dowodzie Levent Alpöge z Claude, przetłumaczono na 1,4 GB termów AnTT i sprawdzono. Ten sam weryfikator, co dla twoich programów Rattle, sięga matematyki badawczej. Uwaga: ten dowód nie przeszedł jeszcze recenzji naukowej.

### Formalny model procesora x86

- [Model uruchamia Linuksa](../../x86-model/x86-examples/README.md), od resetu po powłokę na czterech CPU. Potrafi uruchomić drugiego Linuksa w maszynie wirtualnej. Model jest wykonywalny (w Lean) i na tyle pełny, że działa na nim prawdziwe jądro.
- Działają [pełne aplikacje użytkownika](../../x86-model/x86-examples/README.md): GCC, Python, Java z JIT, nginx i Doom. Na modelu działa nawet Lean i sprawdza na nim dowód o samym modelu.
- [Zweryfikowany w Lean kompilator małego języka wyrażeń](../../x86-model/x86-demo/README.md), bliźniak tego w Rattle, pokazuje, jak dowodzi się programy względem modelu.

## Pierwsze kroki

- Aby pisać programy w Rattle, [zbuduj kompilator](../../rattle/README.md#building-from-source) i przeczytaj [przewodnik](../../rattle/docs/GUIDE.md).
- Aby nauczyć się AnTT, przeczytaj [samouczek](../../antt/docs/primer.md).
- Do pracy z modelem AI daj mu [skills](../../skills). Mają format Agent Skills, więc możesz skopiować je do folderu skills swojego narzędzia.
- Aby uruchamiać pliki binarne na modelu CPU x86, postępuj według [instrukcji budowania](../../x86-model/README.md#building) i zobacz [aplikacje demonstracyjne](../../x86-model/x86-examples/README.md).

## Kwestie bezpieczeństwa

[Model zagrożeń](../../rattle/docs/THREAT_MODEL.md) wymienia zaufaną bazę i znane luki. Zaufaną bazę weryfikatora opisuje [README AnTT](../../antt/README.md#trusted-base).

- Zarówno AnTT, jak i Rattle mają znane luki i mogą mieć inne. Prosimy nie używać ich produkcyjnie.
- Bootstrap narzędzi Rattle opiera się na AnTT, który nie jest jeszcze zweryfikowany i używa narzędzi Rusta. Twierdzenia o kompilatorze Rattle nie przenoszą się rygorystycznie na plik `rattle`, bo jest statycznie zlinkowany z AnTT i musl.
- Nasze dowody kończą się na modelu x86 i Linuksa, którego zgodność z rzeczywistością jest testowana, nie udowodniona. Model zakłada o środowisku rzeczy, których nikt nie sprawdza w działaniu. Na przykład: że procesor i jądro nie mają błędów, że nie jest podpięty debugger i że nikt (łącznie z programem) nie pisze do jego pamięci przez `/proc`. Zobacz [streszczenie modelu zagrożeń](../../rattle/docs/THREAT_MODEL.md#the-machine) i pełne listy założeń dla [Linuksa](../../x86-model/x86-user/docs/CLAIM.md) i [procesora](../../x86-model/x86/docs/CLAIM.md).
- Sprawdzanie nie chroni przed wrogimi plikami buildu ani sfałszowaną pamięcią podręczną. Nie dziel pamięci AnTT ani Bazel z osobami lub zadaniami, którym nie ufasz.
- Rattle niczego nie gwarantuje dla programów zbudowanych bez dowodów.
- Skrypty w folderach `tools` i `tests` są tylko dla zaufanych danych wejściowych.

## Otwarte problemy

- **Efekty**: kontrakty mogą mówić, jakie syscalle wykonuje funkcja i czy może spanikować lub się nie zakończyć, ale każde twierdzenie ma własny mechanizm. Czy da się je ujednolicić systemem efektów w języku powierzchniowym?
- **Czytelność kontraktów**: jak sprawić, by kontrakty rozumiał ktoś, kto nie zna AnTT? Jak zbudować "dół sukcesu" dla przyjęcia metod formalnych?
- **Dowód braku awarii z wyczerpania stosu lub sterty**: semantyka Rattle je modeluje, ale jeszcze nie wyklucza. Jak wyglądają limity zasobów w kontraktach i jak przekazać je optymalizującemu backendowi?
- **Dowód żywotności i stałego czasu**: potrafimy dowodzić zakończenia, jeszcze nie żywotności ani własności bezpieczeństwa czasowego i kanałów bocznych.
- **Dowody dla FFI**: wywołania C przyjmują zadeklarowany kontrakt jako aksjomat i żadne twierdzenie nie obejmuje końcowego pliku. Czy da się łatwo łączyć twierdzenia między językami?
- **Rattle do tworzenia jąder**: Rattle idealnie nadaje się do jąder o wysokiej pewności, ale potrzebny jest samodzielny cel, model sprzętu i fragmenty asemblera poza konwencją wywołań.
- **Więcej celów**: jak dowodzić skrzynki biblioteczne dla różnych architektur i systemów? Obecnie obsługiwany jest tylko x86-64 Linux bez glibc.
- **Skalowanie weryfikacji**: dziś Rattle weryfikuje jeden proces użytkownika w Linuksie. Jak dojść do twierdzeń o dużych systemach rozproszonych?
- **Stopniowe wdrażanie**: jak ułatwić stopniowe przyjmowanie Rattle w istniejącym grafie skrzynek Rusta i z innych ekosystemów jak JavaScript, JVM i .NET?
- **Narzędzia i pakiety**: Rattle wciąż zakłada monorepo zarządzane przez Bazel i nie ma rejestru pakietów.

## Podziękowania

Rattle opiera się na dekadach pracy społeczności języków programowania. Najwięcej zawdzięczamy:

- **Rust**: składnia, system typów, MIR i biblioteka standardowa Rattle idą za Rustem, a kontrola pożyczek za Polonius. Projekt pinningu pochodzi z tekstów withoutboats, zwłaszcza Pinned Places (withoutboats, 2024).
- **RustBelt i następcy**: nasza logika programów bazuje na Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024), jej kontynuacji (Gäher et al., OOPSLA 2026) i Nola (Matsushita et al., PLDI 2025).
- **Semantyka**: semantyka MIR czerpie z MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) i VIP (Lepigre et al., POPL 2022).
- **Kończenie i brak zakleszczeń**: idziemy za Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) i Ghost Signals (Reinhard et al., CAV 2021).
- **Zweryfikowana kompilacja**: dowody naszego backendu idą za pracami o CompCert (Leroy, CACM 2009) i Concurrent CompCert (Cuellar et al., Princeton TR 2020) oraz Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Kompilatory i środowiska**: styl generyków wzięliśmy ze Swift, wiele optymalizacji z LLVM, zorientowany na dane projekt kompilatora z Zig, a projekt alokatora z Mimalloc (Leijen et al., APLAS 2019).
- **Teoria typów**: AnTT implementuje Cartesian cubical type theory (Angiuli et al., MSCS 2021) z wyższymi typami indukcyjnymi (Cavallo et al., POPL 2019). Czerpie z cooltt, redtt, Agda, cctt i smalltt Andrása Kovácsa, a jej biblioteki idą za Lean i Mathlib.
- **Modelowanie procesora i pamięci**: implementujemy standardową niedeterministyczną semantykę operacyjną procesorów x86. Semantyka instrukcji opiera się na podręcznikach Intela i AMD oraz na syntezie obserwowanych danych doświadczalnych, podobnie jak Stratified Synthesis (Heule et al., PLDI 2016). Model pamięci to x86-TSO (Sewell et al., CACM 2010).

Pełne listy: [prace powiązane z Rattle](../../rattle/RELATED_WORK.md), [bibliografia AnTT](../../antt/docs/sources.md) i [notices](../../NOTICE).

## Dziękujemy

Dziękujemy [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) i [Latchkey](https://latchkey.dev) za wsparcie Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Licencja

Copyright 2026 Anthropic PBC

Kod jest na licencji [Apache License 2.0](../../LICENSE), chyba że plik `NOTICE` lub licencja folderu mówią inaczej. [`NOTICE`](../../NOTICE) zawiera informacje o cudzej pracy.
