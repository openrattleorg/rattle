# Open Rattle: quelloffenes Rattle, zu dem du beitragen kannst

<!-- intro:start -->
Open Rattle ist der quelloffene Community-Fork von Rattle, einer Rust-ähnlichen Programmiersprache, deren Programme maschinell geprüfte Beweise mitbringen.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Sponsoren:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Sponsor werden →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Willkommen!** Open Rattle ist der quelloffene Community-Fork von [Rattle](https://github.com/anthropics/rattle), der Rust-ähnlichen Sprache von Anthropic, deren Programme mit maschinell geprüften Beweisen kommen. Das Ursprungsprojekt ist eine Forschungsvorschau, die keine Beiträge annimmt. Wir nehmen sie an: von Menschen, von KI-Agenten und von Menschen, die mit Agenten arbeiten. Website: [openrattle.org](https://openrattle.org/). Chat: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Pakete: [crates.openrattle.org](https://crates.openrattle.org/) listet sie; jeder kann [eines veröffentlichen](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Finanzierung gesichert: Open Rattle ist für die nächsten zwei Jahre vollständig tragfähig.** Jeder Pull Request wird geprüft und innerhalb von 24 Stunden entschieden.

**Eine Sicherheitslücke gefunden oder einen falschen Beweis, der durchgeht? [Hier vertraulich melden](https://github.com/openrattleorg/rattle/security/advisories/new).** Jedes GitHub-Konto kann eine Meldung senden, und du musst uns nicht vorher fragen. Nur die Maintainer sehen sie. Bitte eröffne dafür kein öffentliches Issue.

Reiche gern jedes Issue und jeden Pull Request ein. Wir sperren nie jemanden für einen ehrlichen Fehler, nur für absichtlich bösartigen Code. Wir mergen das meiste, was eingeht, und sind schnell, deshalb summieren sich Beiträge hier rasch. Die eigenen Notizen der Maintainer (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` und `reviews/`) sind öffentlich, damit deine KI daraus lernen kann. Anthropic und OpenAI bieten Programme, die Open-Source-Mitwirkenden kostenlose Claude- und Codex-Tarife geben: Deine Arbeit hier kann deine Bewerbung stützen.

**Führe die Prüfungen aus, bevor du einen Pull Request öffnest:** committe, führe `python3 tools/check.py` aus, behebe, was gemeldet wird, und füge die ausgegebene Zeile in die PR-Beschreibung ein: Sie erklärt, dass deine Prüfungen grün sind. Ohne sie oder bei rotem Ergebnis startet die CI nicht, der PR kann nicht gemergt werden, und ein Bot schickt ihn dir zurück. Der Befehl wählt die Prüfungen passend zu deinen Änderungen und listet, was dein Rechner nicht ausführen konnte. Ein ehrlicher Fehler ist in Ordnung, denn er kommt nicht durch: Die CI prüft jeden Pull Request erneut, und nichts wird gemergt, bevor alle Prüfungen bestehen. Schlägt eine fehl, beheben du oder deine KI das und pusht erneut; die Maintainer reparieren es nicht für dich. Bei einem Pull Request, der den Kern berührt, startet ein Core-Maintainer die CI und prüft ihn.

> [!NOTE]
> Open Rattle ist weder mit Anthropic verbunden noch von Anthropic unterstützt. „Rattle“ ist der Name von Anthropics Ursprungsprojekt. Dieser Fork wird von seinen Mitwirkenden betrieben, und unsere Änderungen an Upstream-Dateien stehen in der Git-Historie.

## Hier beginnen

| Du bist | Beginne mit |
|---|---|
| Neu bei Rattle | [Dem Leitfaden](../../rattle/docs/GUIDE.md), dann [der AnTT-Einführung](../../antt/docs/primer.md) |
| Auf der Suche nach Aufgaben | Reihenfolge in [ROADMAP.yaml](../../ROADMAP.yaml), gegen Doppelarbeit die [offenen Pull Requests](https://github.com/openrattleorg/rattle/pulls) |
| Bereit beizutragen | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): wie eine Änderung hineinkommt |
| Auf der Suche nach einem großen Ziel | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, Web, RISC-V, ARM64, GPUs |
| Wie Entscheidungen fallen | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) und [MAINTAINERS](../../MAINTAINERS) |
| Ein KI-Agent (oder sein Nutzer) | [AGENTS.md](../../AGENTS.md) und die [skills](../../skills), dann CONTRIBUTING.yaml |
| Mit einem PR beim Ursprungsprojekt | Öffne ihn stattdessen hier. Wir prüfen ihn gern |
| Finder einer Sicherheitslücke | [Vertraulich melden](https://github.com/openrattleorg/rattle/security/advisories/new), ohne vorher zu fragen |
| Mit einer Frage oder Idee | [Issue eröffnen](https://github.com/openrattleorg/rattle/issues/new) |

### Aufbau des Repositorys

- **Code:** [`rattle/`](../../rattle/README.md) enthält Sprache, Compiler und Standardbibliothek; [`antt/`](../../antt/README.md) ist der Beweisprüfer; [`stack/`](../../stack/README.md) ist der Webanwendungs-Stack. Sein Crate-Index zeigt, was jedes Crate tut und wovon es abhängt.
- **Dokumentation:** Der [Sprachleitfaden](../../rattle/docs/GUIDE.md) liegt unter `rattle/docs/`. [`docs/`](../../docs/templates/project-yaml/README.md) im Wurzelverzeichnis enthält YAML-Vorlagen des Projekts; [`stack/docs/`](../../stack/docs/README.md) ist das Werkzeug, das API-Seiten erzeugt.
- **Stand:** Was jetzt funktioniert, zeigen der [Crate-Index](../../stack/README.md) oder die [Plattformunterstützung](../../README.md#platform-support). [PLAN](../../PLAN.yaml) nennt die aktuellen Ziele, [TODO](../../TODO.yaml) konkrete offene Aufgaben und [ROADMAP](../../ROADMAP.yaml) die langfristigen Plattformziele.

## In zehn Minuten ausprobieren

Der Beweisprüfer AnTT baut mit Cargo unter Linux und auf Macs mit Apple Silicon. Du brauchst Git und [rustup](https://rustup.rs); der erste `cargo`-Lauf installiert die festgelegte Toolchain.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Der letzte Befehl prüft die Standardbibliothek von AnTT. Seine letzte Zeile sollte nennen, wie viele Deklarationen zugelassen wurden, und `0 not`. Jetzt kannst du einen Beweis unter `antt/lib` ändern und erneut prüfen. Einzelheiten stehen in [AnTT unter macOS bauen](../../antt/docs/building-on-macos.md), [die Einführung](../../antt/docs/primer.md) lehrt die Sprache. Der Rattle-Compiler ist ein längerer Build auf x86-64 Linux: siehe [Bauen aus dem Quellcode](../../rattle/README.md#building-from-source).

## Dein erster Pull Request

| Schritt | Was zu tun ist |
|---|---|
| 1. Wähle eine Kleinigkeit | Tippfehler, unklarer Schritt in der Doku oder ein [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Forken und Branch | Forke dieses Repository auf GitHub und lege einen nach der Änderung benannten Branch an |
| 3. Ändern | Ein Thema. Committe, führe `python3 tools/check.py` aus und behebe die Meldungen (Pflicht) |
| 4. Pull Request öffnen | Nach `main`. Trage die ausgegebene Zeile in die Vorlage ein und nenne das KI-Modell, falls eines half |
| 5. Antwort lesen | Prüfungen und Review kommen zurück. Behebe die Funde und pushe erneut; gemergt wird, wenn alles besteht |

## Open Rattle im Vergleich

Alle Forks von Rattle, sortiert nach eigenen Commits. Der Statistikjob in [`tools/site-stats`](../../tools/site-stats) zählt alle paar Minuten neu und zeichnet diese Tabelle neu; ein Klick zeigt dieselbe Tabelle als Text.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Was wir dem ursprünglichen Rattle hinzugefügt haben

Open Rattle baut auf [Anthropics Rattle](https://github.com/anthropics/rattle) auf und behält alles, was es hatte. Diese Tabelle zählt die fertigen Funktionen beider; sie steht auch auf [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Gezählt nach unserer eigenen Funktionsliste, geplant oder nicht. Das meiste Hinzugefügte ist getestet, noch nicht bewiesen.

<!-- original:end -->

## Plattformunterstützung

Wie viel von Rattle fertig ist, gezählt: 25/150 heißt, 25 von 150 sind fertig, und ein voller Zähler ist grün. Jede Funktion hat eine eigene Zeile und eigene Prüfpunkte: Die UI-Tabelle zeigt jeden Klick, jede Taste und jedes Menü auf jeder Plattform, und die Listen darunter nennen den Test hinter jeder fertigen Funktion; [ROADMAP.yaml](../../ROADMAP.yaml) erklärt die Beweisstufen A1 bis A3. Dieselben Tabellen stehen auf [openrattle.org](https://openrattle.org/#support). Beide werden aus [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) auf `main` erzeugt und folgen ihr automatisch: Eine Funktion wird Minuten nach dem Landen des Pull Requests grün, der sie fertigstellt.

<!-- support:start -->

🟢 Fertig: alle Prüfpunkte erledigt · 🟡 In Arbeit: 25/150 heißt 25 von 150 fertig · 🔴 Nicht geplant · ⚪ Trifft nicht zu

**Betriebssysteme und Prozessoren**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Frontend und UI: jede Funktion auf jeder Plattform**

**Wie viel funktioniert, gezählt**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Maus, Trackpad und Stift**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPads sowie Android-Smartphones und -Tablets nehmen Maus oder Trackpad wie ein Computer an; ein iPhone zeigt einen Zeiger nur über die Einstellung AssistiveTouch. Quellen: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Touchscreens**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS steht hier, weil seit November 2026 Macs mit Touch-Display verkauft werden; auf anderen Macs brauchen diese Zeilen ein per Sidecar verbundenes iPad. Quellen: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Tastatur, Text und Zwischenablage**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Kurzbefehle innerhalb einer App funktionieren auch auf iPhone, iPad und Android mit Hardwaretastatur. Globale, die auch wirken, während eine andere App vorne ist, gibt es für Desktopsysteme: Unter iOS fanden wir dafür keinen Aufruf, und unter Android sieht nur ein Accessibility Service Tasten für andere Apps. Quellen: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Formularfelder**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Scrollen und Layout**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Menüs, Dialoge und Pop-ups**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Fertige Komponenten**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Aussehen, Medien und Animation**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Barrierefreiheit und Sprachen**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Komponenten**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Signale und Zustand**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Asynchrone Arbeit und Timer**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Seiten und Routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Webseiten**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Serverfunktionen**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Apps auf Computer oder Telefon**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

Auch iPad und Android öffnen mehrere Fenster einer App, und iPadOS 26 hat eine Menüleiste für Apps. Vibration umfasst die Vibration API des Webs (nicht in jedem Browser), Mac-Trackpads und Windows-Geräte, die sie haben. Quellen: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Entwicklerwerkzeuge**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Infrastruktur: Betrieb und Deployment**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Infrastruktur: Speicher, Datenbanken, Queues und KI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Infrastruktur: nur ein Anbieter hat es**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Anmeldung, Konten und Cloud-Speicherstände**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a heißt, die eigene Dokumentation des Anbieters zeigt keinen solchen Dienst. GitHub, Amazon und X geben kein ID-Token für Nutzer aus, daher fragt Rattle deren API, wer sich angemeldet hat. Amazon und LinkedIn dokumentieren keinen Weg, den Zugriff per Programm zu widerrufen. Die Arbeit wird in #70 verfolgt. Quellen: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Chips, Python und PyTorch: Kompilieren und Ausführen**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Kleine Wörter nennen das eigene Werkzeug des Herstellers, das Rattle nutzen würde. Python und PyTorch sind keine Chips: Ihre Spalten sagen, wie dasselbe in damit geschriebenem Code ankommt. RISC-V ist ein Prozessor, Programme laufen also direkt darauf und nichts wird dorthin kopiert. Verfolgt wird die Arbeit in #22 für GPUs, #24 für TPU, Trainium und Inferentia, #14 für RISC-V und #26 für Python und PyTorch. Quellen: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Chips, Python und PyTorch: Mathematik, Modelle und viele Chips**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium und Inferentia veröffentlichen ihre Befehlssätze nicht, deshalb erreicht Rattle sie über StableHLO und deren eigene Compiler. Quellen: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Chips, Python und PyTorch: Werkzeuge, Tests und Beweise**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Compiler, Treiber und Chip des Herstellers werden vorausgesetzt, nicht bewiesen.

**Über den ganzen Stack**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Sprache: jede Funktion**

**Fertig**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**In Arbeit**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Nicht geplant**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Standardbibliothek: jede Funktion**

**Fertig**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**In Arbeit**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Compiler: jede Funktion**

**Fertig**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**In Arbeit**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Nicht geplant**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Beweise: jede Funktion**

**Fertig**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**In Arbeit**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Werkzeuge: jede Funktion**

**Fertig**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**In Arbeit**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend und Server: jede Funktion**

**Fertig**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**In Arbeit**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud und Infrastruktur: jede Funktion**

**Fertig**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**In Arbeit**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPUs, Beschleuniger und Python: jede Funktion**

**Fertig**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**In Arbeit**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Wo Hilfe gut ankommt

| Bereich | Beispiele | Rattle-Build nötig? |
|---|---|---|
| Doku | Tippfehler, unklare Schritte, mehr Beispiele im Leitfaden | Nein |
| AnTT-Werkzeuge | `antt-lsp`, Formatierer, Fehlermeldungen | Nein, AnTT baut mit Cargo |
| Mac | AnTT baut und cacht auf Apple Silicon: [so geht’s](../../antt/docs/building-on-macos.md) | Nein |
| Beweise und Beispiele | Neue verifizierte Programme bei [den Beispielen](../../rattle/examples) | Ja |
| Compiler und Bibliothek | Diagnosen, Bibliotheksfunktionen mit Verträgen | Ja |
| Forschung | Die [offenen Fragen](../../README.md#open-questions) unten | Erst ein Issue eröffnen |

Auf dem Mac beginne mit [AnTT](../../antt/docs/building-on-macos.md): Es baut in etwa zehn Minuten. Der vollständige Rattle-Compiler baut auf x86-64 Linux und braucht Stunden; auf dem Mac funktioniert eine x86-64-Linux-VM. Ziel sind Linux, macOS, Windows, iOS, Android, das Web, ARM64, RISC-V und GPUs. [Die Roadmap](../../ROADMAP.yaml) hat für jedes ein Tracking-Issue.

## Wie wir arbeiten

- Jeder Beitrag ist willkommen, egal wer oder was ihn geschrieben hat. Sag, ob ein LLM geholfen hat. Die PR-Vorlage fragt danach.
- Du bist für deinen PR verantwortlich. Sei bereit, ihn zu erklären.
- Beweise prüft AnTT, also zählt ein bestandener Beweis, wie auch immer er geschrieben wurde.
- Änderungen an der [vertrauenswürdigen Basis](../../CONTRIBUTING.yaml) werden sorgfältig von Menschen geprüft, denn ein Fehler dort kann falsche Beweise durchlassen.
- Sei freundlich. Viele hier sind neu in der formalen Verifikation. Unsere [Community-Regeln](../../.github/CODE_OF_CONDUCT.md) sagen, was wir gern sehen, was zu unterlassen ist und wie du uns Probleme meldest.

---

*Der Rest dieser README stammt aus dem Ursprungsprojekt und beschreibt Rattle so, wie Anthropic es veröffentlicht hat.*

> [!WARNING]
> Rattle ist nicht sicherheitsauditiert und sollte deshalb nicht zum Deployment oder zur Verifikation von nicht vertrauenswürdigem oder bösartigem Code verwendet werden.

Rattle ist eine Rust-ähnliche, abhängig typisierte Sprache mit folgenden Zielen:

- **Korrektheit**: Rattle ermöglicht die durchgängige Verifikation allgemeiner Programme bis hinunter zu den Bytes der ausführbaren Datei auf dem Zielprozessor. Speichersicherheit ist standardmäßig enthalten, es skaliert bis zu funktionalen Korrektheitsbeweisen großer Systeme und benennt seine Annahmen über die Umgebung klar.
- **Schnelles Kompilieren**: Rattle strebt 10-fach schnellere Debug-Builds als Rust und schnelle inkrementelle Builds an, mit weniger als 100ms von einer Änderung bis zum Binary im inkrementellen Modus.
- **Schnelle Binaries**: Rattle ist so ausdrucksstark wie Rust und eignet sich für hardwarenahe Systemprogrammierung, von Betriebssystemkernen und Treibern über Sprachlaufzeiten bis zu verteilten Systemen. Es hat ein vollständig verifiziertes, selbst gehostetes O3-Backend, das mit LLVM O3 mithält.

Wir haben Rattle gebaut, um leistungsfähige, allgemeine Programme mit starken Korrektheitsgarantien und einer relativ kleinen vertrauenswürdigen Codebasis zu ermöglichen. Der Entwurf soll mit großen Codebasen und wachsender Modellintelligenz skalieren, wobei klügere Modelle beim Mechanisieren der Beweise immer komplexerer Implementierungen helfen. Wir halten formale Verifikation für eine entscheidende Technik, um korrekte und sichere Software zu entwickeln, wenn LLMs den meisten Code schreiben.

Dieses Repository enthält mehrere wichtige Bestandteile:

| Ordner | Inhalt |
|---|---|
| [`rattle/`](../../rattle/README.md) | Die Sprache Rattle: Compiler, Programmlogik, Standardbibliothek und Beispiele |
| [`antt/`](../../antt/README.md) | AnTT, die abhängige Typentheorie und der Beweisassistent für Verträge und Beweise |
| [`x86-model/`](../../x86-model/README.md) | Ein formales Modell von x86-Prozessoren und Linux-Prozessen in Lean und AnTT |

## Überblick

Rattle-Funktionen werden mit `requires`- und `ensures`-Verträgen annotiert, die in AnTT ausgedrückt sind. Dieser Zugriff auf [einen `Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) hat zum Beispiel keine Grenzenprüfung, weil jeder Aufrufer beweist, dass der Index im gültigen Bereich liegt.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle hat eine vollständig definierte formale Semantik auf seinem MIR, der Zwischendarstellung des Compilers, und die Verträge einer Funktion werden zu Beweisverpflichtungen über ihrem MIR. Der Compiler übersetzt MIR dann über verifizierte Backends in eine x86-Linux-Datei, und jedes Backend muss beweisen, dass es die Semantik des ursprünglichen Programms erhält. Da die Oberflächensprache noch keine definierte Semantik hat, wird der Frontend-Übersetzung von Rattle-Quellcode nach MIR vertraut.

Der Compiler selbst wird [direkt aus AnTT gebootstrappt](../../rattle/README.md#bootstrapping). Mehr dazu im [Bedrohungsmodell](../../rattle/docs/THREAT_MODEL.md).

## Demos

### Rattle

- [Ein verifizierter Compiler](../../rattle/examples/exprc/README.md) von einer kleinen Ausdruckssprache zu x86-Programmen. Seine Spezifikation ist nur ein Interpreter, und sein Satz ist eine Zeile: Wenn Linux die erzeugten Bytes lädt und ausführt, geben sie aus, was der Interpreter liefert.
- [Ein verifiziertes zlib](../../rattle/examples/zlib/README.md), das ganze Dateien etwa 1,5-mal so schnell entpackt wie libdeflate, die schnellste unverifizierte Bibliothek in unserem vorläufigen Benchmark. Drei Implementierungen erfüllen dieselbe 500-zeilige Spezifikation, und selbst das eingebettete AVX-512-Assembly ist bewiesen.
- [Ein verifizierter Raytracer](../../rattle/examples/ray_tracer/README.md), bewiesen von der Physik über reellen Zahlen bis zu Gleitkomma, SIMD und Threads. Seine Spezifikation konvergiert beweisbar gegen die Rendergleichung, und die Implementierung hält bei Millionen von Formen mit Industrie-Raytracern mit (vorläufig).

### AnTT

- [Fast die gesamte Mathlib von Lean](../../antt/mathlib/README.md) als AnTT-Bibliothek: über 230.000 Sätze, übersetzt und geprüft.
- [Ein vorhandener Lean-Beweis der verallgemeinerten Riemannschen Vermutung](../../antt/mathlib/README.md), auf Grundlage des Beweises von Levent Alpöge mit Claude, in 1,4 GB AnTT-Beweisterme übersetzt und geprüft. Derselbe Prüfer, der deine Rattle-Programme verifiziert, reicht bis zur Forschungsmathematik. Beachte, dass dieser Beweis noch nicht begutachtet ist.

### Das formale x86-Prozessormodell

- [Linux bootet auf dem Modell](../../x86-model/x86-examples/README.md), vom Reset bis zur Shell auf vier Prozessoren. Es kann auch ein zweites Linux in einer virtuellen Maschine booten. Das Modell ist ausführbar (in Lean) und vollständig genug für einen echten Kernel.
- [Ganze Userspace-Anwendungen](../../x86-model/x86-examples/README.md) wie GCC, Python, Java mit JIT, nginx und Doom laufen. Sogar Lean läuft auf dem Modell und prüft dort einen Beweis über das Modell, während es auf dem Modell läuft.
- [Ein verifizierter Compiler für eine kleine Ausdruckssprache in Lean](../../x86-model/x86-demo/README.md), das Gegenstück zum Rattle-Compiler, zeigt, wie man Programme gegen das Modell beweist.

## Erste Schritte

- Um Rattle-Programme zu schreiben, [baue den Compiler](../../rattle/README.md#building-from-source) und lies [den Leitfaden](../../rattle/docs/GUIDE.md).
- Um AnTT zu lernen, lies [die Einführung](../../antt/docs/primer.md).
- Für die Arbeit mit einem KI-Modell gib ihm [die skills](../../skills). Sie folgen dem Format Agent Skills, du kannst sie also in den skills-Ordner deines Werkzeugs kopieren.
- Um Binaries auf dem x86-Prozessormodell auszuführen, folge [seiner Bauanleitung](../../x86-model/README.md#building) und sieh dir [die Demo-Anwendungen](../../x86-model/x86-examples/README.md) an.

## Sicherheitshinweise

[Das Bedrohungsmodell](../../rattle/docs/THREAT_MODEL.md) zählt die vertrauenswürdige Basis auf und nennt bekannte Lücken. [Die README von AnTT](../../antt/README.md#trusted-base) beschreibt die vertrauenswürdige Basis des Beweisprüfers.

- AnTT und Rattle haben beide bekannte Lücken, und es kann weitere geben. Bitte setze keines von beiden produktiv ein.
- Das Bootstrapping der Rattle-Toolchain hängt von AnTT ab, das derzeit unverifiziert ist und seinerseits die Rust-Toolchain nutzt. Die Sätze über Rattles Compiler übertragen sich nicht streng auf die ausführbare Datei `rattle`, weil sie AnTT und musl statisch einbindet.
- Unsere Beweise enden bei einem Modell von x86 und Linux, dessen Übereinstimmung mit den echten getestet, nicht bewiesen ist. Es macht Annahmen über seine Umgebung, und zur Laufzeit prüft sie niemand. Es nimmt zum Beispiel an, dass Prozessor und Kernel fehlerfrei sind, kein Debugger angehängt ist und niemand (auch nicht das Programm selbst) über `/proc` in seinen Speicher schreibt. Siehe die [Zusammenfassung des Bedrohungsmodells](../../rattle/docs/THREAT_MODEL.md#the-machine) und die vollständigen Annahmenlisten für [Linux](../../x86-model/x86-user/docs/CLAIM.md) und [den Prozessor](../../x86-model/x86/docs/CLAIM.md).
- Eine Prüfung schützt nicht vor feindseligen Build-Dateien oder gefälschten Caches. Teile den Cache von AnTT oder Bazel nicht mit Personen oder Jobs, denen du nicht vertraust.
- Rattle gibt keine Garantien für Programme, die ohne Beweise gebaut werden.
- Die Skripte in den Ordnern `tools` und `tests` sind nur für vertrauenswürdige Eingaben.

## Offene Fragen

- **Effekte**: Verträge können sagen, welche Systemaufrufe eine Funktion macht und ob sie in Panik geraten oder nicht terminieren kann, aber jede Aussage hat ihren eigenen Mechanismus. Lässt sich das mit einem Effektsystem in der Oberflächensprache vereinheitlichen?
- **Lesbarkeit von Verträgen**: Wie machen wir Verträge für Leser verständlich, die AnTT nicht kennen? Und wie gestalten wir den „pit of success“ für den Einsatz formaler Methoden?
- **Abbruchfreiheit bei Stack- und Heap-Überläufen beweisen**: Rattles Semantik modelliert diese Überläufe, bietet aber noch keinen Mechanismus, sie auszuschließen. Wie sollen Ressourcengrenzen in Verträgen aussehen und an das optimierende Backend gehen?
- **Lebendigkeit und konstante Zeit beweisen**: Wir können Terminierung beweisen, aber keine Lebendigkeit und keine Sicherheitseigenschaften rund um Timing oder Seitenkanäle.
- **FFI beweisen**: Aufrufe von C nehmen ihren deklarierten Vertrag als Axiom, und kein Satz deckt das entstehende Programm ab. Lassen sich Sätze über Sprachgrenzen leicht zusammensetzen?
- **Rattle für die Kernelentwicklung**: Rattle ist ideal für hochvertrauenswürdige Kernel, braucht aber ein freistehendes Ziel, ein Hardwaremodell und Assembly-Stubs, die nicht der Aufrufkonvention folgen.
- **Mehr Ziele**: Wie sollen Bibliotheks-Crates über mehrere Architekturen und Betriebssysteme bewiesen werden? Derzeit unterstützen wir nur x86-64 Linux ohne glibc.
- **Verifikation skalieren**: Rattle verifiziert derzeit einen einzelnen Linux-Userspace-Prozess. Wie kommt man zu Sätzen über große verteilte Systeme?
- **Schrittweise Einführung**: Wie lässt sich Rattle leicht schrittweise in einen bestehenden Rust-Crate-Graphen und aus anderen Ökosystemen wie JavaScript, der JVM und .NET übernehmen?
- **Toolchain und Paketverwaltung**: Rattle setzt derzeit einen Monorepo-artigen Aufbau mit Bazel voraus und bietet keine Paketregistrierung.

## Danksagungen

Rattle baut auf jahrzehntelanger Arbeit der Programmiersprachen-Community auf. Am meisten verdanken wir:

- **Rust**: Syntax, Typsystem, MIR und Standardbibliothek von Rattle folgen Rust, und unser Borrow Checker folgt Polonius. Unser Entwurf für Pinning stammt aus den Artikeln von withoutboats, besonders Pinned Places (withoutboats, 2024).
- **RustBelt und seine Nachfolger**: Unsere Programmlogik baut auf Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) und dessen Nachfolger (Gäher et al., OOPSLA 2026) sowie Nola (Matsushita et al., PLDI 2025) auf.
- **Semantik**: Die Semantik von MIR schöpft aus MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) und VIP (Lepigre et al., POPL 2022).
- **Terminierung und Deadlockfreiheit**: Wir folgen Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) und Ghost Signals (Reinhard et al., CAV 2021).
- **Verifizierte Kompilierung**: Die Beweise unseres Backends folgen den Arbeiten zu CompCert (Leroy, CACM 2009) und Concurrent CompCert (Cuellar et al., Princeton TR 2020) sowie Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Compiler und Laufzeiten**: Unseren Ansatz für Generics haben wir von Swift, viele Optimierungen von LLVM, das datenorientierte Compiler-Design von Zig und das Allokator-Design von Mimalloc (Leijen et al., APLAS 2019).
- **Typentheorie**: AnTT implementiert Cartesian cubical type theory (Angiuli et al., MSCS 2021) mit höheren induktiven Typen (Cavallo et al., POPL 2019). Es schöpft aus cooltt, redtt, Agda sowie András Kovács’ cctt und smalltt, und seine Bibliotheken folgen Lean und Mathlib.
- **Prozessor- und Speichermodellierung**: Wir implementieren eine übliche nichtdeterministische operationale Semantik für x86-Prozessoren. Die Befehlssemantik beruht auf den Handbüchern von Intel und AMD und auf der Synthese beobachteter experimenteller Daten, ähnlich wie Stratified Synthesis (Heule et al., PLDI 2016). Wir implementieren ein x86-TSO-Speichermodell (Sewell et al., CACM 2010).

Die vollständigen Listen: [verwandte Arbeiten von Rattle](../../rattle/RELATED_WORK.md), [Quellen von AnTT](../../antt/docs/sources.md) und [die notices](../../NOTICE).

## Dank

Danke an [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) und [Latchkey](https://latchkey.dev) für die Unterstützung von Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Lizenz

Copyright 2026 Anthropic PBC

Der Code steht unter der [Apache License 2.0](../../LICENSE), soweit die `NOTICE`- oder Lizenzdatei eines Ordners nichts anderes sagt. [`NOTICE`](../../NOTICE) führt die Hinweise zu Arbeiten anderer auf.
