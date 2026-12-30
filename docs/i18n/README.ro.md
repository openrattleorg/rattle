# Open Rattle: Rattle open source la care poți contribui

<!-- intro:start -->
Open Rattle este fork-ul comunitar open source al Rattle, un limbaj de programare asemănător cu Rust ale cărui programe poartă demonstrații verificate automat.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Sponsori:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Devino sponsor →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Bine ai venit!** Open Rattle este fork-ul comunitar open source al [Rattle](https://github.com/anthropics/rattle), limbajul asemănător cu Rust de la Anthropic ale cărui programe vin cu demonstrații verificate automat. Originalul este o previzualizare de cercetare care nu primește contribuții. Noi primim: de la oameni, de la agenți IA și de la cei care lucrează cu agenți. Site: [openrattle.org](https://openrattle.org/). Chat: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Pachete: [crates.openrattle.org](https://crates.openrattle.org/) le listează; oricine poate [publica unul](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Finanțare asigurată: Open Rattle este pe deplin sustenabil pentru următorii doi ani.** Fiecare pull request este verificat și primește o decizie în 24 de ore.

**Ai găsit o breșă de securitate sau o demonstrație falsă care trece? [Raporteaz-o privat aici](https://github.com/openrattleorg/rattle/security/advisories/new).** Orice cont GitHub poate trimite una și nu trebuie să ne întrebi înainte. Doar întreținătorii o văd. Te rugăm să nu deschizi un issue public pentru ea.

Trimite liniștit orice issue sau pull request. Nu interzicem niciodată pe nimeni pentru o greșeală onestă, doar pentru cod malițios cu intenție. Integrăm cea mai mare parte din ce vine și ne mișcăm repede, așa că aici contribuțiile se adună rapid. Notițele proprii ale întreținătorilor (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` și `reviews/`) sunt publice, așa că IA ta poate învăța din ele. Anthropic și OpenAI au programe care oferă contributorilor open source abonamente gratuite Claude și Codex: munca ta de aici îți poate susține cererea.

**Rulează verificările înainte de a deschide un pull request:** fă un commit, rulează `python3 tools/check.py`, repară ce raportează și pune linia afișată în descrierea PR-ului: ea declară că verificările tale sunt verzi. Fără ea, sau cu un răspuns roșu, CI nu pornește, PR-ul nu poate fi integrat și un bot ți-l trimite înapoi. Comanda alege verificările pentru ce ai modificat și enumeră ce nu a putut rula calculatorul tău. O greșeală onestă e în regulă, pentru că nu poate trece: CI verifică din nou fiecare pull request și nimic nu se integrează până nu trec toate verificările. Când una eșuează, tu sau IA ta o reparați și faceți push din nou; întreținătorii nu o repară în locul tău. Un întreținător al nucleului pornește CI pe un pull request care atinge nucleul și îl revizuiește.

> [!NOTE]
> Open Rattle nu este afiliat la Anthropic și nici susținut de Anthropic. "Rattle" este numele proiectului original al Anthropic. Acest fork este condus de contributorii săi, iar modificările noastre la fișierele originale se găsesc în istoricul Git.

## Începe de aici

| Tu ești | Începe cu |
|---|---|
| Nou în Rattle | [Ghidul](../../rattle/docs/GUIDE.md), apoi [introducerea în AnTT](../../antt/docs/primer.md) |
| În căutare de ceva de făcut | Vezi ordinea în [ROADMAP.yaml](../../ROADMAP.yaml) și [pull requesturile deschise](https://github.com/openrattleorg/rattle/pulls) ca să nu dublezi munca |
| Gata să contribui | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): cum intră o modificare |
| În căutarea unui obiectiv mare | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, web, RISC-V, ARM64, GPU-uri |
| Curios cum se iau deciziile | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) și [MAINTAINERS](../../MAINTAINERS) |
| Agent IA (sau conduci unul) | [AGENTS.md](../../AGENTS.md) și [abilitățile](../../skills), apoi CONTRIBUTING.yaml |
| Cineva cu un PR către original | Deschide-l aici. Ne-ar plăcea să-l revizuim |
| Cineva care a găsit o breșă | [Raporteaz-o privat](https://github.com/openrattleorg/rattle/security/advisories/new), fără să întrebi înainte |
| Cineva cu o întrebare sau o idee | [Deschide un issue](https://github.com/openrattleorg/rattle/issues/new) |

### Harta depozitului

- **Cod:** [`rattle/`](../../rattle/README.md) conține limbajul, compilatorul și biblioteca standard; [`antt/`](../../antt/README.md) este verificatorul de demonstrații; [`stack/`](../../stack/README.md) este stiva pentru aplicații web. Indexul său de crate-uri arată ce face fiecare crate și de ce depinde.
- **Documentație:** [Ghidul limbajului](../../rattle/docs/GUIDE.md) se află în `rattle/docs/`. Folderul rădăcină [`docs/`](../../docs/templates/project-yaml/README.md) conține șabloanele YAML ale proiectului; [`stack/docs/`](../../stack/docs/README.md) este unealta care generează paginile API.
- **Stare:** Începe cu [indexul de crate-uri](../../stack/README.md) sau cu [platformele suportate](../../README.md#platform-support) ca să vezi ce merge acum. [PLAN](../../PLAN.yaml) enumeră obiectivele curente, [TODO](../../TODO.yaml) enumeră sarcini deschise concrete, iar [ROADMAP](../../ROADMAP.yaml) trasează țintele de platformă pe termen lung.

## Încearcă în zece minute

AnTT, verificatorul de demonstrații, se compilează cu Cargo pe Linux și pe Mac-uri cu Apple silicon. Ai nevoie de Git și [rustup](https://rustup.rs); prima rulare `cargo` instalează lanțul de unelte fixat.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Ultima comandă verifică biblioteca standard a AnTT. Ultima ei linie ar trebui să spună câte declarații au fost admise și `0 not`. Acum poți modifica o demonstrație din `antt/lib` și o poți verifica din nou. [Compilarea AnTT pe macOS](../../antt/docs/building-on-macos.md) are detaliile, iar [introducerea](../../antt/docs/primer.md) te învață limbajul. Compilatorul Rattle este un build mai lung, pe Linux x86-64: vezi [compilarea din sursă](../../rattle/README.md#building-from-source).

## Primul tău pull request

| Pas | Ce faci |
|---|---|
| 1. Alege un lucru mic | O greșeală de tipar, un pas neclar din documentație sau un [issue bun pentru început](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork și ramură | Fă fork acestui depozit pe GitHub și creează o ramură numită după modificare |
| 3. Fă modificarea | O singură temă. Fă un commit, rulează `python3 tools/check.py` și repară ce raportează (obligatoriu) |
| 4. Deschide pull requestul | Către `main`. Pune în șablon linia afișată de comandă și spune ce model IA a ajutat, dacă a fost cazul |
| 5. Citește răspunsul | Primești verificări și o revizuire. Repară ce găsesc și fă push din nou; se integrează când trec toate |

## Cum se compară Open Rattle

Toate fork-urile Rattle, clasate după commiturile proprii. Sarcina de statistici din [`tools/site-stats`](../../tools/site-stats) numără din nou și redesenează tabelul la câteva minute; apasă pe el pentru același tabel ca text.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Ce am adăugat la Rattle original

Open Rattle pornește de la [Rattle de la Anthropic](https://github.com/anthropics/rattle) și păstrează tot ce avea. Acest tabel numără funcțiile terminate ale ambelor; tabelul este și pe [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Numărat pe propria noastră listă de funcții, planificate sau nu. Cea mai mare parte din ce am adăugat este testată, încă nedemonstrată.

<!-- original:end -->

## Platforme suportate

Cât din Rattle este gata, numărat: 25/150 înseamnă că 25 din 150 sunt făcute, iar un total complet este verde. Fiecare funcție are propriul rând și punctele ei de control: tabelul UI arată fiecare clic, tastă și meniu pe fiecare platformă, iar listele de sub el numesc testul din spatele fiecărei funcții terminate; [ROADMAP.yaml](../../ROADMAP.yaml) explică nivelurile de demonstrație A1–A3. Aceleași tabele sunt pe [openrattle.org](https://openrattle.org/#support). Ambele sunt făcute din [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) de pe `main` și îl urmează singure: o funcție devine verde la câteva minute după ce intră pull requestul care o termină.

<!-- support:start -->

🟢 Terminat: toate punctele de control sunt făcute · 🟡 În dezvoltare: 25/150 înseamnă că 25 din 150 sunt făcute · 🔴 Neplanificat · ⚪ Nu se aplică

**Sisteme de operare și procesoare**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Front end și UI: fiecare funcție pe fiecare platformă**

**Cât funcționează, numărat**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Mouse, trackpad și stylus**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad-urile și telefoanele și tabletele Android acceptă mouse sau trackpad ca un calculator; un iPhone arată un cursor doar prin setarea AssistiveTouch. Surse: [Apple, interacțiuni cu cursorul](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, cursoare pe iPhone](https://support.apple.com/en-us/111775), [Android, introducere pe ecrane mari](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Ecrane tactile**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS apare aici pentru că Mac-urile cu ecran tactil au ajuns în vânzare în noiembrie 2026; pe alte Mac-uri aceste rânduri cer un iPad conectat prin Sidecar. Surse: [Apple, gesturi](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, design pentru macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Tastatură, text și clipboard**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Scurtăturile din interiorul unei aplicații funcționează și pe iPhone, iPad și Android cu tastatură fizică. Cele globale, care merg când altă aplicație e în față, sunt pentru sisteme desktop: nu am găsit un apel iOS pentru ele, iar pe Android doar un serviciu de accesibilitate vede tastele destinate altor aplicații. Surse: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, scurtături de tastatură](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, portalul GlobalShortcuts](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Câmpuri de formular**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Derulare și aranjare**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Meniuri, dialoguri și ferestre pop-up**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Componente gata făcute**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Aspect, media și animație**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Accesibilitate și limbi**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Componente**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Semnale și stare**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Lucru asincron și temporizatoare**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Pagini și rutare**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Pagini web**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Funcții pe server**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Aplicații pe calculator sau telefon**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad-urile și Android deschid și mai multe ferestre ale aceleiași aplicații, iar iPadOS 26 are o bară de meniu pentru aplicații. Vibrația acoperă Vibration API de pe web (nu în toate browserele), trackpadurile Mac și dispozitivele Windows care o au. Surse: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, mai multe ferestre](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptică](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Unelte pentru dezvoltatori**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Infra: rulare și lansare**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Infra: stocare, baze de date, cozi și IA**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Infra: doar un furnizor are**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Autentificare, conturi și salvare în cloud**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a înseamnă că documentația furnizorului nu arată un asemenea serviciu. GitHub, Amazon și X nu dau un token ID pentru utilizator, așa că Rattle ar întreba API-ul lor cine s-a autentificat. Amazon și LinkedIn nu documentează nicio cale de a revoca accesul dintr-un program. Munca este urmărită în #70. Surse: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [salvări Play Games](https://developer.android.com/games/pgs/savedgames), [salvări Game Center](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [dosarul de aplicație OneDrive](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [stocare Xbox](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Cipuri, Python și PyTorch: compilare și rulare**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Cuvintele mici numesc unealta proprie a producătorului pe care Rattle ar folosi-o. Python și PyTorch nu sunt cipuri: coloanele lor spun cum ajunge același lucru la codul scris în ele. RISC-V este un procesor, așa că programele rulează direct pe el și nu se copiază nimic pe el. Munca este urmărită în #22 pentru GPU-uri, #24 pentru TPU, Trainium și Inferentia, #14 pentru RISC-V și #26 pentru Python și PyTorch. Surse: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, evenimente de sincronizare](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Cipuri, Python și PyTorch: matematică, modele și multe cipuri**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium și Inferentia nu își publică seturile de instrucțiuni, așa că Rattle ajunge la ele prin StableHLO și compilatoarele lor. Surse: [note de lansare AMD ROCm](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch pe Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Cipuri, Python și PyTorch: unelte, teste și demonstrații**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Compilatorul, driverul și cipul producătorului sunt de încredere prin presupunere, nu demonstrate.

**De-a lungul întregii stive**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Limbaj: fiecare funcție**

**Gata**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**În dezvoltare**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Neplanificat**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Biblioteca standard: fiecare funcție**

**Gata**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**În dezvoltare**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Compilator: fiecare funcție**

**Gata**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**În dezvoltare**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Neplanificat**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Demonstrații: fiecare funcție**

**Gata**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**În dezvoltare**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Unelte: fiecare funcție**

**Gata**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**În dezvoltare**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Back end și servere: fiecare funcție**

**Gata**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**În dezvoltare**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud și infrastructură: fiecare funcție**

**Gata**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**În dezvoltare**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU-uri, acceleratoare și Python: fiecare funcție**

**Gata**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**În dezvoltare**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Locuri bune în care să ajuți

| Zonă | Exemple | Cere un build Rattle? |
|---|---|---|
| Documentație | Greșeli de tipar, pași neclari, mai multe exemple în ghid | Nu |
| Unelte AnTT | `antt-lsp`, formatare, mesaje de eroare | Nu, AnTT se compilează cu Cargo |
| Mac | AnTT se compilează și folosește cache pe Apple silicon: [cum](../../antt/docs/building-on-macos.md) | Nu |
| Demonstrații și exemple | Programe verificate noi printre [exemple](../../rattle/examples) | Da |
| Compilator și bibliotecă | Diagnostice, funcții de bibliotecă cu contracte | Da |
| Cercetare | [Întrebările deschise](../../README.md#open-questions) de mai jos | Deschide întâi un issue |

Pe un Mac, începe cu [AnTT](../../antt/docs/building-on-macos.md): se compilează în circa zece minute. Compilatorul Rattle complet se compilează pe Linux x86-64 și durează ore; pe un Mac merge o mașină virtuală Linux x86-64. Ținta este Linux, macOS, Windows, iOS, Android, web, ARM64, RISC-V și GPU-uri. [Planul de dezvoltare](../../ROADMAP.yaml) are câte un issue de urmărire pentru fiecare.

## Cum lucrăm

- Orice contribuție e binevenită, oricine sau orice ar fi scris-o. Spune dacă a ajutat un LLM. Șablonul de PR întreabă.
- Ești responsabil pentru PR-ul tău. Fii gata să-l explici.
- Demonstrațiile sunt verificate de AnTT, deci o demonstrație care trece contează, oricum ar fi fost scrisă.
- Modificările la [baza de încredere](../../CONTRIBUTING.yaml) primesc o revizuire umană atentă, pentru că un singur bug acolo poate lăsa să treacă demonstrații false.
- Fii amabil. Mulți de aici sunt noi în verificarea formală. [Regulile comunității](../../.github/CODE_OF_CONDUCT.md) spun ce ne place să vedem, ce să lași deoparte și cum ne anunți când ceva nu e în regulă.

---

*Restul acestui README vine din proiectul original și descrie Rattle așa cum l-a lansat Anthropic.*

> [!WARNING]
> Rattle nu a fost auditat de securitate, așa că nu ar trebui folosit pentru lansarea sau verificarea de cod nesigur ori malițios.

Rattle este un limbaj cu tipuri dependente, asemănător cu Rust, cu următoarele obiective:

- **Corectitudine**: Rattle permite verificarea de la un capăt la altul a programelor de uz general, până la octeții executabilului care rulează pe procesorul țintă. Include implicit siguranța memoriei, dar urcă până la demonstrații de corectitudine funcțională ale sistemelor mari și își declară clar presupunerile despre mediu.
- **Compilare rapidă**: Rattle își propune build-uri de debug de 10 ori mai rapide decât Rust și build-uri incrementale rapide, cu sub 100 ms de la o editare la un binar în mod incremental.
- **Binare rapide**: Rattle este la fel de expresiv ca Rust și potrivit pentru programare de sistem de nivel jos, de la nuclee și drivere de sisteme de operare la runtime-uri de limbaje și sisteme distribuite. Are un back end O3 complet verificat, găzduit de el însuși, competitiv cu LLVM O3.

Am construit Rattle pentru a permite dezvoltarea de programe de uz general performante, cu garanții puternice de corectitudine și o bază de cod de încredere relativ mică. Designul Rattle e gândit să se extindă la baze de cod mari și odată cu inteligența crescândă a modelelor, unde modele mai deștepte pot ajuta la mecanizarea demonstrațiilor pentru implementări tot mai complexe. Credem că verificarea formală a programelor este o tehnologie critică pentru dezvoltarea corectă și sigură de software atunci când LLM-urile scriu cea mai mare parte a codului.

Acest depozit conține mai multe componente majore:

| Folder | Conținut |
|---|---|
| [`rattle/`](../../rattle/README.md) | Limbajul Rattle: compilator, logica programelor, bibliotecă standard și exemple |
| [`antt/`](../../antt/README.md) | AnTT, teoria de tipuri dependente și asistentul de demonstrații în care se scriu contractele și demonstrațiile |
| [`x86-model/`](../../x86-model/README.md) | Un model formal al procesoarelor x86 și al proceselor Linux, atât în Lean, cât și în AnTT |

## Privire de ansamblu

Funcțiile Rattle sunt adnotate cu contracte `requires` și `ensures`, exprimate în AnTT. De exemplu, această funcție de acces a [unui `Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) nu verifică limitele, deoarece fiecare apelant demonstrează că indexul este în limite.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle are o semantică formală complet definită pe MIR, reprezentarea intermediară a compilatorului, iar contractele unei funcții sunt ridicate la obligații de demonstrație peste MIR-ul ei. Compilatorul coboară apoi MIR într-un executabil Linux x86 prin back end-urile sale verificate, iar fiecare back end trebuie să demonstreze că păstrează semantica programului original. Cum limbajul de suprafață nu are deocamdată o semantică definită, compilarea sursei Rattle în MIR de către front end este de încredere prin presupunere. 

Compilatorul însuși este [pornit direct din AnTT](../../rattle/README.md#bootstrapping). Vezi [modelul de amenințări](../../rattle/docs/THREAT_MODEL.md) pentru detalii.

## Demonstrații practice

### Rattle

- [Un compilator verificat](../../rattle/examples/exprc/README.md) dintr-un mic limbaj de expresii în executabile x86. Specificația lui este doar un interpretor, iar teorema are un rând: când Linux încarcă și rulează octeții pe care îi emite, aceștia afișează ce întoarce interpretorul.
- [Un zlib verificat](../../rattle/examples/zlib/README.md) care decomprimă fișiere întregi de circa 1,5 ori mai repede decât libdeflate, cea mai rapidă bibliotecă neverificată din testul nostru preliminar. Trei implementări respectă aceeași specificație de 500 de rânduri și chiar și assembly-ul AVX-512 inline este demonstrat.
- [Un ray tracer verificat](../../rattle/examples/ray_tracer/README.md), demonstrat de la fizica pe numere reale până la virgulă mobilă, SIMD și fire de execuție. S-a demonstrat că specificația lui converge la ecuația de randare, iar implementarea e competitivă cu ray tracerele din industrie pe milioane de forme (rezultat preliminar).

### AnTT

- [Aproape tot Mathlib din Lean](../../antt/mathlib/README.md), ca bibliotecă AnTT: peste 230.000 de teoreme, traduse și verificate.
- [O demonstrație Lean existentă a ipotezei Riemann generalizate](../../antt/mathlib/README.md), bazată pe demonstrația lui Levent Alpöge cu Claude, tradusă în 1,4 GB de termeni de demonstrație AnTT și verificată. Același verificator care îți verifică programele Rattle se extinde la matematica de cercetare. Reține că această demonstrație nu a trecut încă de evaluarea colegială.

### Modelul formal al procesorului x86

- [Linux pornește pe model](../../x86-model/x86-examples/README.md), de la reset până la un shell pe patru procesoare. Poate porni și un al doilea Linux într-o mașină virtuală. Modelul este executabil (în Lean) și destul de complet ca să ruleze un nucleu real.
- [Aplicații complete în spațiul utilizator](../../x86-model/x86-examples/README.md), precum GCC, Python, Java cu JIT-ul său, nginx și Doom, rulează. Chiar și Lean rulează pe model, unde verifică o demonstrație despre model în timp ce rulează pe model.
- [Un compilator verificat pentru un mic limbaj de expresii în Lean](../../x86-model/x86-demo/README.md), perechea celui din Rattle, arată cum se demonstrează programe față de model.

## Cum începi

- Ca să scrii programe Rattle, [compilează compilatorul](../../rattle/README.md#building-from-source) și citește [ghidul](../../rattle/docs/GUIDE.md).
- Ca să înveți AnTT, citește [introducerea](../../antt/docs/primer.md).
- Ca să lucrezi cu un model IA, dă-i [abilitățile](../../skills). Urmează formatul Agent Skills, așa că le poți copia în folderul de abilități al uneltei tale.
- Ca să rulezi binare pe modelul procesorului x86, urmează [instrucțiunile de compilare](../../x86-model/README.md#building) și uită-te la [aplicațiile demonstrative](../../x86-model/x86-examples/README.md).

## Considerații de securitate

[Modelul de amenințări](../../rattle/docs/THREAT_MODEL.md) enumeră baza de încredere și listează breșele cunoscute. [README-ul AnTT](../../antt/README.md#trusted-base) descrie baza de încredere a verificatorului de demonstrații.

- AnTT și Rattle au ambele breșe cunoscute și pot exista și altele. Te rugăm să nu le folosești în producție.
- Pornirea lanțului de unelte Rattle depinde de AnTT, care deocamdată nu este verificat și care folosește apoi lanțul de unelte Rust. Teoremele despre compilatorul Rattle nu se transferă strict la executabilul `rattle`, deoarece acesta leagă static AnTT și musl.
- Demonstrațiile noastre se opresc la un model al x86 și Linux, a cărui potrivire cu cele reale este testată, nu demonstrată. Face presupuneri despre mediul său și nimic nu le verifică la rulare. De exemplu, presupune că procesorul și nucleul nu au bug-uri, că niciun depanator nu e atașat și că nimeni (nici programul însuși) nu scrie în memoria lui prin `/proc`. Vezi [rezumatul modelului de amenințări](../../rattle/docs/THREAT_MODEL.md#the-machine) și listele complete de presupuneri pentru [Linux](../../x86-model/x86-user/docs/CLAIM.md) și [procesor](../../x86-model/x86/docs/CLAIM.md).
- O verificare nu apără împotriva fișierelor de build ostile sau a cache-urilor falsificate. Nu partaja cache-ul AnTT sau Bazel cu persoane sau sarcini în care nu ai încredere.
- Rattle nu oferă nicio garanție pentru un program compilat fără demonstrații.
- Scripturile din folderele `tools` și `tests` sunt doar pentru date de intrare de încredere.

## Întrebări deschise

- **Efecte**: Contractele pot spune ce apeluri de sistem face o funcție și dacă poate intra în panică sau poate să nu se termine, dar fiecare afirmație are mecanismul ei. Le putem unifica printr-un sistem de efecte în limbajul de suprafață?
- **Lizibilitatea contractelor**: Cum facem contractele lizibile pentru oameni care nu cunosc AnTT? Și cum proiectăm adoptarea metodelor formale astfel încât calea cea mai ușoară să fie cea corectă?
- **Demonstrarea absenței opririlor la depășirea stivei și a heapului**: Semantica Rattle modelează depășirile de stivă și heap, dar nu oferă încă un mecanism care să le excludă. Cum ar trebui să arate limitele de resurse în contracte și cum se transmit back end-ului optimizator?
- **Demonstrarea vivacității și a timpului constant**: Putem demonstra terminarea, dar nu putem arăta vivacitatea sau proprietăți de securitate legate de timp ori canale laterale.
- **Demonstrarea FFI**: Apelurile către C iau contractul declarat ca axiomă și nicio teoremă nu acoperă executabilul rezultat. Există o cale simplă de a compune teoreme între limbaje?
- **Rattle pentru dezvoltarea de nuclee**: Rattle e ideal pentru nuclee cu grad înalt de asigurare, dar are nevoie de o țintă freestanding, un model al hardware-ului și cioturi în assembly care nu respectă convenția de apel.
- **Mai multe ținte**: Cum ar trebui demonstrate crate-urile de bibliotecă pentru mai multe arhitecturi și sisteme de operare? Deocamdată suportăm doar Linux x86-64 fără glibc.
- **Scalarea verificării**: Rattle verifică deocamdată un singur proces Linux din spațiul utilizator. Cum poate urca la teoreme pentru sisteme distribuite mari?
- **Adoptare treptată**: Cum facem ușoară adoptarea treptată a Rattle într-un graf de crate-uri Rust existent, dar și din alte ecosisteme, precum JavaScript, JVM și .NET?
- **Lanț de unelte și gestiunea pachetelor**: Rattle presupune deocamdată o organizare de tip monorepo condusă de Bazel și nu oferă niciun registru de pachete.

## Recunoștință

Rattle se sprijină pe zeci de ani de muncă din comunitatea limbajelor de programare. Cel mai mult datorăm următoarelor:

- **Rust**: Sintaxa, sistemul de tipuri, MIR și biblioteca standard din Rattle urmează toate modelul Rust, iar borrow checker-ul nostru urmează Polonius. Designul nostru pentru pinning vine din articolele lui withoutboats, mai ales Pinned Places (withoutboats, 2024).
- **RustBelt și succesorii săi**: Logica noastră de programe se bazează pe Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) și continuarea lui (Gäher et al., OOPSLA 2026), precum și Nola (Matsushita et al., PLDI 2025).
- **Semantică**: Semantica MIR se inspiră din MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) și VIP (Lepigre et al., POPL 2022).
- **Terminare și absența blocajelor**: Urmăm Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) și Ghost Signals (Reinhard et al., CAV 2021).
- **Compilare verificată**: Demonstrațiile back end-ului nostru urmează lucrările despre CompCert (Leroy, CACM 2009) și Concurrent CompCert (Cuellar et al., Princeton TR 2020), împreună cu Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Compilatoare și runtime-uri**: Am preluat abordarea genericelor din Swift, multe optimizări din LLVM, designul orientat pe date al compilatorului din Zig și designul alocatorului din Mimalloc (Leijen et al., APLAS 2019).
- **Teoria tipurilor**: AnTT implementează teoria cubică carteziană a tipurilor (Angiuli et al., MSCS 2021) cu tipuri inductive superioare (Cavallo et al., POPL 2019). Se inspiră din cooltt, redtt, Agda și din cctt și smalltt ale lui András Kovács, iar bibliotecile sale urmează Lean și Mathlib.
- **Modelarea procesorului și a memoriei**: Implementăm o semantică operațională nedeterministă standard care descrie procesoarele x86. Semantica instrucțiunilor se bazează pe manualele Intel și AMD, precum și pe sinteza datelor experimentale observate, asemănător cu Stratified Synthesis (Heule et al., PLDI 2016). Implementăm un model de memorie x86-TSO (Sewell et al., CACM 2010).

Listele complete: [lucrările înrudite cu Rattle](../../rattle/RELATED_WORK.md), [sursele AnTT](../../antt/docs/sources.md) și [notificările](../../NOTICE).

## Mulțumiri

Mulțumim [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) și [Latchkey](https://latchkey.dev) pentru sprijinul acordat Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Licență

Copyright 2026 Anthropic PBC

Codul este sub licența [Apache License 2.0](../../LICENSE), cu excepția locurilor unde fișierul `NOTICE` sau de licență al unui folder spune altceva. [`NOTICE`](../../NOTICE) listează notificările pentru munca altora.
