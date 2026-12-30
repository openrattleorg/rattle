# Open Rattle: il Rattle aperto a cui puoi contribuire

<!-- intro:start -->
Open Rattle è un fork aperto di Rattle gestito dalla comunità. Rattle è un linguaggio di programmazione simile a Rust i cui programmi portano dimostrazioni verificate dalla macchina.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Sponsor:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Diventa sponsor →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Benvenuto!** Open Rattle è il fork aperto, della comunità, di [Rattle](https://github.com/anthropics/rattle), il linguaggio di Anthropic simile a Rust i cui programmi arrivano con dimostrazioni verificate dalla macchina. L'originale è un'anteprima di ricerca che non accetta contributi. Noi qui li accettiamo: da persone, da agenti IA e da persone che lavorano con agenti. Sito: [openrattle.org](https://openrattle.org/). Chat: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Crate: [crates.openrattle.org](https://crates.openrattle.org/) li elenca; chiunque può [pubblicare il suo](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Finanziato: Open Rattle è pienamente sostenibile per i prossimi due anni.** Ogni pull request viene rivista e decisa entro 24 ore.

**Hai trovato una falla di sicurezza, o una dimostrazione falsa che passa? [Segnalala in privato qui](https://github.com/openrattleorg/rattle/security/advisories/new).** Qualsiasi account GitHub può inviarla, non serve chiederci prima. Solo i manutentori vedono la segnalazione. Per favore non aprire una issue pubblica.

Invia pure qualsiasi issue o pull request. Non banniamo mai nessuno per un errore onesto, solo per codice malevolo intenzionale. Integriamo la maggior parte di ciò che arriva e andiamo veloci, quindi i contributi si accumulano in fretta. Le note di lavoro dei manutentori (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml`, `reviews/`) sono pubbliche perché la tua IA possa impararne. Anthropic e OpenAI hanno programmi che danno ai contributori open source piani Claude e Codex gratuiti: il tuo lavoro qui può sostenere la tua domanda.

**Esegui i controlli prima di aprire una pull request:** fai il commit, esegui `python3 tools/check.py`, correggi ciò che segnala e incolla nella descrizione la riga che stampa: dichiara che i tuoi controlli sono passati. Senza, o con un risultato rosso, la CI non parte, la pull request non si può integrare e un bot te la rimanda. Il comando sceglie i controlli giusti per la tua modifica ed elenca ciò che la tua macchina non ha potuto eseguire. Un errore in buona fede va bene perché non passerà: la CI ricontrolla ogni pull request e nulla viene integrato finché tutto non passa. Se un controllo fallisce, tu o la tua IA lo correggete e rifate il push; i manutentori non lo correggono al posto tuo. Per le pull request che toccano il kernel, un manutentore del kernel avvia la CI e le rivede.

> [!NOTE]
> Open Rattle non è affiliato ad Anthropic né approvato da Anthropic. "Rattle" è il nome del progetto Anthropic originale. Il fork è gestito dai suoi contributori, e le nostre modifiche ai file originali si vedono nella cronologia Git.

## Da dove iniziare

| Tu | Inizia da |
|---|---|
| Nuovo di Rattle | La [guida](../../rattle/docs/GUIDE.md), poi il [tutorial AnTT](../../antt/docs/primer.md) |
| Cerchi qualcosa su cui lavorare | L'ordine in [ROADMAP.yaml](../../ROADMAP.yaml); contro i doppioni: [pull request aperte](https://github.com/openrattleorg/rattle/pulls) |
| Pronto a contribuire | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): come entra una modifica |
| Cerchi un obiettivo grande | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, web, RISC-V, ARM64, GPU |
| Come si decide | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) e [MAINTAINERS](../../MAINTAINERS) |
| Un agente IA (o chi lo usa) | [AGENTS.md](../../AGENTS.md) e le [skills](../../skills), poi CONTRIBUTING.yaml |
| Hai una pull request sull'originale | Aprila qui. Saremo felici di rivederla |
| Hai trovato una falla | [Segnala in privato](https://github.com/openrattleorg/rattle/security/advisories/new), senza chiedere prima |
| Hai una domanda o un'idea | [Apri una issue](https://github.com/openrattleorg/rattle/issues/new) |

### Mappa del repository

- **Codice:** [`rattle/`](../../rattle/README.md) contiene linguaggio, compilatore e libreria standard; [`antt/`](../../antt/README.md) il verificatore di dimostrazioni; [`stack/`](../../stack/README.md) lo stack per applicazioni web. Il suo indice dei crate dice cosa fa ogni crate e da cosa dipende.
- **Documentazione:** la [guida al linguaggio](../../rattle/docs/GUIDE.md) è in `rattle/docs/`. [`docs/`](../../docs/templates/project-yaml/README.md) in radice contiene i modelli YAML del progetto; [`stack/docs/`](../../stack/docs/README.md) è il generatore delle pagine API.
- **Stato:** per ciò che funziona oggi, vedi l'[indice dei crate](../../stack/README.md) o il [supporto delle piattaforme](../../README.md#platform-support). [PLAN](../../PLAN.yaml) contiene gli obiettivi attuali, [TODO](../../TODO.yaml) il lavoro aperto definito, [ROADMAP](../../ROADMAP.yaml) gli obiettivi di piattaforma più lontani.

## Provalo in dieci minuti

Il verificatore AnTT si compila con Cargo su Linux e su un Mac Apple silicon. Ti servono Git e [rustup](https://rustup.rs); la prima esecuzione di `cargo` installa la toolchain fissata.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

L'ultimo comando controlla la libreria standard di AnTT. La sua ultima riga deve indicare il numero di dichiarazioni accettate e `0 not`. Ora cambia una dimostrazione in `antt/lib` e controlla di nuovo. [Compilare AnTT su macOS](../../antt/docs/building-on-macos.md) ha i dettagli, e il [tutorial](../../antt/docs/primer.md) insegna il linguaggio. Il compilatore Rattle richiede più tempo, su x86-64 Linux: vedi [compilare dai sorgenti](../../rattle/README.md#building-from-source).

## La tua prima pull request

| Passo | Cosa fai |
|---|---|
| 1. Scegli qualcosa di piccolo | Un refuso, un passo confuso o una [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork e ramo | Fai il fork su GitHub, crea un ramo col nome della modifica |
| 3. Fai la modifica | Un tema. Commit, `python3 tools/check.py`, correggi (obbligatorio) |
| 4. Apri una pull request | Verso `main`. Incolla la riga stampata, indica l'IA se ha aiutato |
| 5. Leggi la risposta | Arrivano controlli e revisione. Correggi e fai push |

## Open Rattle a confronto

Tutti i fork di Rattle ordinati per commit propri. Il lavoro di statistica in [`tools/site-stats`](../../tools/site-stats) li riconta e ridisegna questa tabella ogni pochi minuti; clicca per la stessa tabella in testo.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Cosa abbiamo aggiunto al Rattle originale

Open Rattle parte dal [Rattle di Anthropic](https://github.com/anthropics/rattle) e conserva tutto ciò che contiene. La tabella conta le funzioni completate in entrambi; è anche su [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

I conteggi riguardano il nostro elenco di funzioni, pianificate e no. La maggior parte di ciò che è stato aggiunto è testata, non ancora dimostrata.

<!-- original:end -->

## Supporto delle piattaforme

Quanto Rattle è completo, in numeri: 25/150 significa 25 su 150 completate, del tutto completo è in verde. Ogni funzione ha la sua riga con i punti di controllo: la tabella delle interfacce mostra ogni clic, tasto e menu su ogni piattaforma, gli elenchi sottostanti nominano il test dietro ogni funzione completata, e i livelli di dimostrazione A1–A3 sono spiegati in [ROADMAP.yaml](../../ROADMAP.yaml). Le stesse tabelle sono su [openrattle.org](https://openrattle.org/#support). Entrambi sono costruiti da [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) su `main` e lo seguono automaticamente: una funzione diventa verde pochi minuti dopo l'integrazione della pull request che la completa.

<!-- support:start -->

🟢 completata: tutti i punti superati · 🟡 in corso: 25/150 significa 25 su 150 completate · 🔴 non pianificata · ⚪ non applicabile

**Sistemi operativi e processori**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Frontend: ogni funzione su ogni piattaforma**

**Quanto funziona, in numeri**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Mouse, trackpad e penna**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad e telefoni e tablet Android accettano mouse o trackpad come un computer; iPhone mostra un puntatore solo con l'impostazione AssistiveTouch. Fonti: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Touchscreen**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS compare qui perché da novembre 2026 si vendono Mac con touchscreen; sugli altri queste righe richiedono un iPad collegato con Sidecar. Fonti: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Tastiera, testo e appunti**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Le scorciatoie dentro l'app funzionano anche su iPhone, iPad e Android con una tastiera hardware. Le scorciatoie globali, che funzionano con un'altra app in primo piano, sono per i computer: non abbiamo trovato chiamate iOS per questo, e su Android solo un accessibility service vede i tasti delle altre app. Fonti: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Campi dei moduli**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Scorrimento e layout**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Menu, finestre di dialogo e popup**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Componenti pronti**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Aspetto, media e movimento**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Accessibilità e lingue**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Componenti**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Segnali e stato**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Lavoro asincrono e timer**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Pagine e routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Pagine web**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Funzioni server**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**App per computer e telefono**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

Anche iPad e Android aprono più finestre di un'app, e con iPadOS 26 le app hanno una barra dei menu. La vibrazione funziona con la Vibration API sul web (non in tutti i browser), sui trackpad Mac e sull'hardware Windows che la supporta. Fonti: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Strumenti per sviluppatori**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Infrastruttura: eseguire e distribuire**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Infrastruttura: archiviazione, database, code e IA**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Infrastruttura: presso un solo fornitore**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Accesso, account e salvataggi nel cloud**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a significa che la documentazione del fornitore non cita il servizio. GitHub, Amazon e X non emettono un ID token utente, quindi Rattle chiederà alle loro API chi ha effettuato l'accesso. Amazon e LinkedIn non documentano come revocare l'accesso da un programma. Il lavoro è seguito in #70. Fonti: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Chip, Python e PyTorch: compilare ed eseguire**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

La riga piccola nomina gli strumenti del produttore che Rattle userà. Python e PyTorch non sono chip: le loro colonne mostrano come lo stesso ordine raggiunge il codice lì. RISC-V è un processore, quindi i programmi vi girano direttamente e nulla viene copiato. Il lavoro è seguito in #22 per le GPU, #24 per TPU, Trainium e Inferentia, #14 per RISC-V e #26 per Python e PyTorch. Fonti: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Chip, Python e PyTorch: matematica, modelli e più chip**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium e Inferentia non pubblicano i loro set di istruzioni, quindi Rattle li raggiunge tramite StableHLO e i loro compilatori. Fonti: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Chip, Python e PyTorch: strumenti, test e dimostrazioni**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Del compilatore, del driver e del chip del produttore ci si fida, non sono dimostrati.

**In tutto l'ecosistema**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Linguaggio: tutte le funzioni**

**Completato**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**In corso**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Non pianificato**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Libreria standard: tutte le funzioni**

**Completato**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**In corso**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Compilatore: tutte le funzioni**

**Completato**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**In corso**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Non pianificato**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Dimostrazioni: tutte le funzioni**

**Completato**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**In corso**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Strumenti: tutte le funzioni**

**Completato**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**In corso**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend e server: tutte le funzioni**

**Completato**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**In corso**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud e infrastruttura: tutte le funzioni**

**Completato**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**In corso**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, acceleratori e Python: tutte le funzioni**

**Completato**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**In corso**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Dove l'aiuto serve di più

| Area | Esempi | Serve compilare Rattle? |
|---|---|---|
| Documentazione | Refusi, passi poco chiari, nuovi esempi nella guida | No |
| Strumenti AnTT | `antt-lsp`, formattatore, messaggi d'errore | No, AnTT si compila con Cargo |
| Mac | AnTT si compila e usa la cache su Apple silicon: [come](../../antt/docs/building-on-macos.md) | No |
| Dimostrazioni ed esempi | Nuovi programmi verificati tra gli [esempi](../../rattle/examples) | Sì |
| Compilatore e libreria | Diagnostica, funzioni di libreria con contratti | Sì |
| Ricerca | I [problemi aperti](../../README.md#open-questions) qui sotto | Prima apri una issue |

Su un Mac inizia da [AnTT](../../antt/docs/building-on-macos.md): si compila in circa dieci minuti. Il compilatore Rattle completo si compila su x86-64 Linux e richiede ore; su un Mac va bene una macchina virtuale x86-64 Linux. L'obiettivo è Linux, macOS, Windows, iOS, Android, web, ARM64, RISC-V e GPU. La [roadmap](../../ROADMAP.yaml) ha una issue di riferimento per ciascuno.

## Come lavoriamo

- I contributi sono benvenuti, chiunque o qualunque cosa li abbia scritti. Di' se ha aiutato un modello linguistico. Il modello di pull request lo chiede.
- Sei responsabile della tua pull request. Preparati a spiegarla.
- AnTT verifica le dimostrazioni, quindi una dimostrazione che passa vale comunque sia stata scritta.
- Le modifiche alla [base fidata](../../CONTRIBUTING.yaml) hanno un'attenta revisione umana, perché lì un solo errore lascia passare dimostrazioni false.
- Sii gentile. Molti qui sono nuovi alla verifica formale. Il [codice di condotta](../../.github/CODE_OF_CONDUCT.md) dice cosa accogliamo, cosa evitare e come segnalarci un problema.

---

*Il resto di questo file proviene dall'originale e descrive Rattle come l'ha pubblicato Anthropic.*

> [!WARNING]
> Rattle non ha avuto un audit di sicurezza e non va usato per distribuire o verificare codice non fidato o malevolo.

Rattle è un linguaggio a tipi dipendenti simile a Rust, con questi obiettivi:

- **Correttezza**: Rattle permette la verifica completa di programmi generici fino ai byte dell'eseguibile sul processore di destinazione. La sicurezza della memoria è attiva per impostazione predefinita, scala fino a dimostrazioni di correttezza funzionale per grandi sistemi e rende esplicite le ipotesi sull'ambiente.
- **Compilazione veloce**: Rattle punta a build di debug 10× più veloci di Rust e a build incrementali rapide: meno di 100ms dalla modifica al binario in modalità incrementale.
- **Binari veloci**: Rattle è espressivo quanto Rust e adatto alla programmazione di sistema a basso livello, da kernel e driver a runtime di linguaggi e sistemi distribuiti. Ha un proprio backend O3 completamente verificato, competitivo con LLVM O3.

Abbiamo creato Rattle per poter sviluppare programmi generici ad alte prestazioni con forti garanzie di correttezza e una base fidata relativamente piccola. È progettato per scalare con basi di codice più grandi e con l'intelligenza crescente dei modelli: modelli più capaci aiutano a meccanizzare dimostrazioni di implementazioni sempre più complesse. Crediamo che la verifica formale sia una tecnica centrale per software corretto e sicuro quando i modelli linguistici scrivono la maggior parte del codice.

Il repository ha queste parti principali:

| Cartella | Contenuto |
|---|---|
| [`rattle/`](../../rattle/README.md) | Il linguaggio Rattle: compilatore, logica dei programmi, libreria standard, esempi |
| [`antt/`](../../antt/README.md) | AnTT: teoria dei tipi dipendenti e assistente di dimostrazione per contratti e dimostrazioni |
| [`x86-model/`](../../x86-model/README.md) | Un modello formale dei processori x86 e dei processi Linux, in Lean e AnTT |

## Un giro

Le funzioni Rattle hanno contratti `requires` ed `ensures` scritti in AnTT. Per esempio, [questo accessore di `Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) non ha controllo dei limiti perché ogni chiamante dimostra che l'indice è nei limiti.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle ha una semantica formale completamente definita per MIR, la rappresentazione intermedia del compilatore, e i contratti di una funzione diventano obblighi di dimostrazione sul suo MIR. Il compilatore poi abbassa MIR in un eseguibile x86 Linux attraverso backend verificati, ognuno dei quali deve dimostrare di preservare la semantica del programma sorgente. Il linguaggio di superficie non ha ancora una semantica definita, quindi ci si fida dell'abbassamento del frontend da sorgente Rattle a MIR.

Il compilatore stesso fa [bootstrap direttamente da AnTT](../../rattle/README.md#bootstrapping). Leggi di più nel [modello delle minacce](../../rattle/docs/THREAT_MODEL.md).

## Dimostrazioni pratiche

### Rattle

- Un [compilatore verificato](../../rattle/examples/exprc/README.md) da un piccolo linguaggio di espressioni a eseguibili x86. La specifica è solo un interprete e il teorema è di una riga: quando Linux carica ed esegue i byte prodotti, stampano ciò che l'interprete restituisce.
- Una [libreria zlib verificata](../../rattle/examples/zlib/README.md) decomprime file interi circa 1,5× più in fretta di libdeflate, la libreria non verificata più veloce nelle nostre misure preliminari. Tre implementazioni soddisfano una specifica di 500 righe, e anche l'assembly AVX-512 in linea è dimostrato.
- Un [ray tracer verificato](../../rattle/examples/ray_tracer/README.md) è dimostrato dalla fisica sui numeri reali fino a virgola mobile, SIMD e thread. La specifica converge dimostrabilmente all'equazione di rendering, e l'implementazione compete con tracer di produzione su milioni di forme (preliminare).

### AnTT

- [Quasi tutta la Mathlib di Lean](../../antt/mathlib/README.md) come libreria AnTT: oltre 230.000 teoremi, tradotti e controllati.
- Una [dimostrazione Lean esistente dell'ipotesi di Riemann generalizzata](../../antt/mathlib/README.md), basata sulla dimostrazione di Levent Alpöge con Claude, è stata tradotta in 1,4 GB di termini AnTT e controllata. Lo stesso verificatore dei tuoi programmi Rattle arriva alla matematica di ricerca. Nota che questa dimostrazione non ha ancora avuto revisione paritaria.

### Un modello formale del processore x86

- Il [modello avvia Linux](../../x86-model/x86-examples/README.md), dal reset alla shell su quattro CPU. Può avviare un secondo Linux in una macchina virtuale. Il modello è eseguibile (in Lean) e abbastanza completo da far girare un vero kernel.
- Girano [applicazioni utente complete](../../x86-model/x86-examples/README.md): GCC, Python, Java con JIT, nginx e Doom. Gira sul modello anche Lean, che vi controlla una dimostrazione sul modello stesso.
- Un [compilatore verificato in Lean per un piccolo linguaggio di espressioni](../../x86-model/x86-demo/README.md), gemello di quello Rattle, mostra come si dimostrano programmi rispetto al modello.

## Per iniziare

- Per scrivere programmi Rattle, [compila il compilatore](../../rattle/README.md#building-from-source) e leggi la [guida](../../rattle/docs/GUIDE.md).
- Per imparare AnTT, leggi il [tutorial](../../antt/docs/primer.md).
- Per lavorare con un modello IA, dagli le [skills](../../skills). Usano il formato Agent Skills, quindi puoi copiarle nella cartella skills del tuo strumento.
- Per eseguire binari sul modello di CPU x86, segui le [istruzioni di compilazione](../../x86-model/README.md#building) e vedi le [applicazioni dimostrative](../../x86-model/x86-examples/README.md).

## Considerazioni di sicurezza

Il [modello delle minacce](../../rattle/docs/THREAT_MODEL.md) elenca la base fidata e le lacune note. La base fidata del verificatore è descritta nel [README di AnTT](../../antt/README.md#trusted-base).

- Sia AnTT sia Rattle hanno lacune note e potrebbero esisterne altre. Per favore non usarli in produzione.
- Il bootstrap della toolchain Rattle si appoggia ad AnTT, non ancora verificato, che usa la toolchain Rust. I teoremi sul compilatore Rattle non si trasferiscono rigorosamente all'eseguibile `rattle` perché è collegato staticamente con AnTT e musl.
- Le nostre dimostrazioni finiscono in un modello di x86 e Linux, la cui corrispondenza con la realtà è testata, non dimostrata. Il modello presume cose sull'ambiente che nulla controlla in esecuzione. Per esempio: che processore e kernel non abbiano bug, che non ci sia un debugger collegato e che nessuno (compreso il programma) scriva nella sua memoria tramite `/proc`. Vedi il [riassunto del modello delle minacce](../../rattle/docs/THREAT_MODEL.md#the-machine) e gli elenchi completi delle ipotesi su [Linux](../../x86-model/x86-user/docs/CLAIM.md) e sul [processore](../../x86-model/x86/docs/CLAIM.md).
- Il controllo non protegge da file di build ostili o da una cache falsificata. Non condividere cache AnTT o Bazel con persone o processi di cui non ti fidi.
- Rattle non garantisce nulla per programmi costruiti senza dimostrazioni.
- Gli script nelle cartelle `tools` e `tests` sono solo per input fidati.

## Problemi aperti

- **Effetti**: i contratti possono dire quali syscall fa una funzione e se può andare in panic o non terminare, ma ogni affermazione ha il suo meccanismo. Si può unificare con un sistema di effetti nel linguaggio di superficie?
- **Leggibilità dei contratti**: come rendere i contratti comprensibili a chi non conosce AnTT? Come costruire una "fossa del successo" per adottare i metodi formali?
- **Dimostrare l'assenza di arresti per esaurimento di stack o heap**: la semantica di Rattle li modella ma non li esclude ancora. Come appaiono i limiti di risorse nei contratti e come passano al backend ottimizzante?
- **Dimostrare liveness e tempo costante**: possiamo dimostrare la terminazione, non ancora la liveness né proprietà di sicurezza su tempi e canali laterali.
- **Dimostrazioni per FFI**: le chiamate a C prendono il contratto dichiarato come assioma, e nessun teorema copre il binario finale. Si possono collegare facilmente teoremi tra linguaggi?
- **Rattle per lo sviluppo di kernel**: Rattle è ideale per kernel ad alta garanzia, ma servono un target autonomo, un modello dell'hardware e frammenti assembly fuori dalla convenzione di chiamata.
- **Più target**: come dimostrare crate di libreria per architetture e sistemi operativi diversi? Oggi è supportato solo x86-64 Linux senza glibc.
- **Scalare la verifica**: oggi Rattle verifica un solo processo utente Linux. Come arrivare a teoremi su grandi sistemi distribuiti?
- **Adozione incrementale**: come rendere facile adottare Rattle poco a poco nel grafo di crate Rust esistente, e da altri ecosistemi come JavaScript, JVM e .NET?
- **Strumenti e pacchetti**: Rattle presume ancora un monorepo gestito da Bazel e non ha un registro di pacchetti.

## Ringraziamenti

Rattle poggia su decenni di lavoro della comunità dei linguaggi di programmazione. Dobbiamo di più a:

- **Rust**: sintassi, sistema di tipi, MIR e libreria standard di Rattle seguono Rust, e il borrow checker segue Polonius. Il design del pinning viene dagli scritti di withoutboats, in particolare Pinned Places (withoutboats, 2024).
- **RustBelt e successori**: la nostra logica dei programmi si basa su Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024), il suo seguito (Gäher et al., OOPSLA 2026) e Nola (Matsushita et al., PLDI 2025).
- **Semantica**: la semantica MIR deve a MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) e VIP (Lepigre et al., POPL 2022).
- **Terminazione e assenza di deadlock**: seguiamo Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) e Ghost Signals (Reinhard et al., CAV 2021).
- **Compilazione verificata**: le dimostrazioni del nostro backend seguono gli articoli su CompCert (Leroy, CACM 2009) e Concurrent CompCert (Cuellar et al., Princeton TR 2020), e Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Compilatori e runtime**: abbiamo preso lo stile dei generici da Swift, molte ottimizzazioni da LLVM, il design orientato ai dati del compilatore da Zig e il design dell'allocatore da Mimalloc (Leijen et al., APLAS 2019).
- **Teoria dei tipi**: AnTT implementa la Cartesian cubical type theory (Angiuli et al., MSCS 2021) con tipi induttivi superiori (Cavallo et al., POPL 2019). Deve a cooltt, redtt, Agda, cctt e a smalltt di András Kovács, e le sue librerie seguono Lean e Mathlib.
- **Modellazione di processore e memoria**: implementiamo la semantica operazionale non deterministica standard dei processori x86. La semantica delle istruzioni si basa sui manuali Intel e AMD e sulla sintesi di dati sperimentali osservati, in modo simile a Stratified Synthesis (Heule et al., PLDI 2016). Il modello di memoria è x86-TSO (Sewell et al., CACM 2010).

Elenchi completi: [lavori correlati di Rattle](../../rattle/RELATED_WORK.md), [riferimenti di AnTT](../../antt/docs/sources.md), [notices](../../NOTICE).

## Grazie

Grazie a [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) e [Latchkey](https://latchkey.dev) per il sostegno a Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Licenza

Copyright 2026 Anthropic PBC

Il codice è sotto [Apache License 2.0](../../LICENSE) salvo dove il file `NOTICE` o la licenza di una cartella dica altro. [`NOTICE`](../../NOTICE) registra le note sul lavoro altrui.
