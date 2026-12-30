# Open Rattle: el Rattle de codi obert al qual pots contribuir

<!-- intro:start -->
Open Rattle és una bifurcació comunitària de codi obert de Rattle, un llenguatge de programació semblant a Rust els programes del qual porten demostracions verificades per màquina.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Patrocinadors:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Feu-vos patrocinador →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Benvingut!** Open Rattle és una bifurcació comunitària de codi obert de [Rattle](https://github.com/anthropics/rattle), el llenguatge semblant a Rust d'Anthropic els programes del qual porten demostracions verificades per màquina. L'upstream és un avançament de recerca que no accepta contribucions. Aquí les acceptem: de persones, d'agents d'IA i de persones que treballen amb agents. Lloc web: [openrattle.org](https://openrattle.org/). Xat: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Paquets: [crates.openrattle.org](https://crates.openrattle.org/) els llista, i qualsevol pot [publicar-ne un](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**El finançament està assegurat: Open Rattle és plenament estable per als pròxims dos anys.** Cada pull request es mira i es decideix en menys de 24 hores.

**Has trobat un forat de seguretat, o una demostració falsa que passa? [Informa'n en privat aquí](https://github.com/openrattleorg/rattle/security/advisories/new).** Qualsevol compte de GitHub pot enviar-ho, i no cal que ens ho preguntis abans. Només ho veuen els mantenidors. Si us plau, no obris una issue pública sobre això.

No dubtis a enviar qualsevol issue o pull request. No bloquegem ningú per un error honest, només per codi maliciós a propòsit. Fusionem la majoria del que arriba i anem de pressa, així que aquí les contribucions creixen ràpidament. Les notes dels mateixos mantenidors (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` i `reviews/`) són públiques, perquè la teva IA en pugui aprendre. Anthropic i OpenAI tenen programes que ofereixen plans de Claude i Codex gratuïts als col·laboradors de codi obert: la teva feina aquí pot reforçar la teva sol·licitud.

**Abans d'obrir una pull request, executa les comprovacions:** fes commit, executa `python3 tools/check.py`, corregeix el que indiqui i enganxa la línia impresa a la descripció de la PR: confirma que les teves comprovacions són verdes. Sense ella, o amb una resposta vermella, la CI no s'executa, la PR no es pot fusionar i un bot te la retorna. L'ordre tria les comprovacions per al teu canvi i llista el que la teva màquina no ha pogut executar. Un error honest no passa res, perquè no s'escaparà: la CI torna a verificar cada pull request i res no es fusiona fins que totes les comprovacions passen. Si una falla, tu o la teva IA la corregiu i torneu a fer push; els mantenidors no ho corregeixen per tu. En una pull request del nucli, un mantenidor del nucli executa la CI i la revisa.

> [!NOTE]
> Open Rattle no està afiliat a Anthropic ni avalat per aquesta. "Rattle" és el nom del projecte upstream d'Anthropic. Els col·laboradors mantenen aquesta bifurcació, i els nostres canvis als fitxers de l'upstream consten a l'historial de Git.

## Comença aquí

| Ets | Comença a |
|---|---|
| Nou a Rattle | [La guia](../../rattle/docs/GUIDE.md), després [l'introducció a AnTT](../../antt/docs/primer.md) |
| Busques feina | [ROADMAP.yaml](../../ROADMAP.yaml) per l'ordre, [pull requests obertes](https://github.com/openrattleorg/rattle/pulls) per no duplicar |
| A punt per contribuir | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): com entra un canvi |
| Busques un gran objectiu | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, web, RISC-V, ARM64, GPU |
| Com es prenen les decisions | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) i [MAINTAINERS](../../MAINTAINERS) |
| Un agent d'IA (o en dirigeixes un) | [AGENTS.md](../../AGENTS.md) i [skills](../../skills), després CONTRIBUTING.yaml |
| Tens una PR a l'upstream | Obre-la aquí. Amb gust l'hi farem una ullada |
| Has trobat un forat | [Informa en privat](https://github.com/openrattleorg/rattle/security/advisories/new), sense preguntar abans |
| Tens una pregunta o idea | [Obre una issue](https://github.com/openrattleorg/rattle/issues/new) |

### Mapa del repositori

- **Codi:** el llenguatge, el compilador i la biblioteca estàndard són a [`rattle/`](../../rattle/README.md); el verificador de demostracions a [`antt/`](../../antt/README.md); la pila d'aplicacions web a [`stack/`](../../stack/README.md). El seu índex de crates mostra què fa cada crate i de què depèn.
- **Documentació:** la [guia del llenguatge](../../rattle/docs/GUIDE.md) és a `rattle/docs/`. El [`docs/`](../../docs/templates/project-yaml/README.md) de l'arrel conté les plantilles YAML del projecte; [`stack/docs/`](../../stack/docs/README.md) és l'eina que genera les pàgines de l'API.
- **Estat:** comença per l'[índex de crates](../../stack/README.md) o la [compatibilitat de plataformes](../../README.md#platform-support) per veure què funciona ara. [PLAN](../../PLAN.yaml) llista els objectius actuals, [TODO](../../TODO.yaml) les tasques obertes concretes, i [ROADMAP](../../ROADMAP.yaml) els objectius de plataforma a llarg termini.

## Prova-ho en deu minuts

El verificador de demostracions AnTT es compila amb Cargo a Linux i en Macs amb Apple silicon. Necessites Git i [rustup](https://rustup.rs); la primera execució de `cargo` instal·la la cadena d'eines fixada.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

L'última ordre verifica la biblioteca estàndard d'AnTT. La seva darrera línia ha d'indicar el nombre de declaracions acceptades i `0 not`. Ara pots canviar una demostració a `antt/lib` i tornar a verificar-la. Trobaràs més a [construir AnTT a macOS](../../antt/docs/building-on-macos.md), i la [introducció](../../antt/docs/primer.md) ensenya el llenguatge. Construir el compilador Rattle triga més, a x86-64 Linux: mira [construir des del codi font](../../rattle/README.md#building-from-source).

## La teva primera pull request

| Pas | Què fer |
|---|---|
| 1. Tria alguna cosa petita | Una errada, un pas poc clar a la documentació, o una [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Bifurca i fes una branca | Bifurca aquest repositori a GitHub i crea una branca amb el nom del canvi |
| 3. Fes el canvi | Un sol tema. Fes commit, executa `python3 tools/check.py` i corregeix el que indiqui (obligatori) |
| 4. Obre una pull request | Contra `main`. Enganxa la línia impresa a la plantilla i indica el model d'IA si t'ha ajudat |
| 5. Llegeix la resposta | Tornen les comprovacions i la revisió. Corregeix el que trobin i fes push; quan tot passa, es fusiona |

## Com es compara Open Rattle

Totes les bifurcacions de Rattle, ordenades pels seus propis commits. Una tasca d'estadístiques a [`tools/site-stats`](../../tools/site-stats) les torna a comptar cada pocs minuts i redibuixa aquesta taula; fes clic per veure-la com a text.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Què hem afegit al Rattle original

Open Rattle parteix del [Rattle d'Anthropic](https://github.com/anthropics/rattle) i en conserva tot. La taula compta les funcions acabades de tots dos; també és a [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Comptat segons la nostra pròpia llista de funcions, planificades o no. La major part del que hem afegit té proves, però encara no demostracions.

<!-- original:end -->

## Compatibilitat de plataformes

Quina part de Rattle està a punt, comptada: 25/150 vol dir 25 de 150, un total surt en verd. Cada funció té la seva línia i els seus punts de control: la taula d'UI mostra cada gest, tecla i menú a cada plataforma, les llistes de sota anomenen la prova darrere de cada funció a punt; [ROADMAP.yaml](../../ROADMAP.yaml) explica els nivells de demostració A1 a A3. Les mateixes taules a [openrattle.org](https://openrattle.org/#support). Totes dues es generen a partir de [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) a `main` i el segueixen soles: una funció es posa verda pocs minuts després que entri la pull request que l'acaba.

<!-- support:start -->

🟢 A punt: tots els punts de control complerts · 🟡 En marxa: 25/150 vol dir 25 de 150 complerts · 🔴 No planificat · ⚪ No s'aplica

**Sistemes operatius i processadors**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Front end i UI: cada funció a cada plataforma**

**Quant funciona, comptat**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Ratolí, trackpad i llapis**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

L'iPad, els telèfons i les tauletes Android accepten ratolí o trackpad com un ordinador; l'iPhone només mostra un punter a través de l'opció AssistiveTouch. Fonts: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, entrada en pantalla gran](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Pantalles tàctils**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

El macOS és aquí perquè el novembre de 2026 va sortir a la venda un Mac amb pantalla tàctil; en altres Mac cal un iPad via Sidecar per a aquestes línies. Fonts: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, disseny per a macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Teclat, text i porta-retalls**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Les dreceres dins d'una aplicació funcionen a l'iPhone, l'iPad i Android amb un teclat físic també. Les dreceres globals, que funcionen mentre una altra aplicació és al davant, són per a sistemes d'escriptori: no hem trobat cap crida d'iOS per a elles, i a Android només un servei d'accessibilitat veu les tecles d'altres aplicacions. Fonts: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, dreceres de teclat](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Camps de formulari**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Desplaçament i disposició**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Menús, diàlegs i finestres emergents**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Components llestos**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Aspecte, contingut multimèdia i animació**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Accessibilitat i idiomes**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Components**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Senyals i estat**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Treball asíncron i temporitzadors**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Pàgines i encaminament**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Pàgines web**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Funcions de servidor**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Aplicacions en ordinador o telèfon**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

L'iPad i Android també obren diverses finestres d'una mateixa aplicació, i l'iPadOS 26 té una barra de menú per a les aplicacions. La vibració cobreix la Vibration API web (no a tots els navegadors), els trackpads de Mac i els dispositius Windows que en tenen. Fonts: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Eines per a desenvolupadors**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Infraestructura: executar i desplegar**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Infraestructura: emmagatzematge, bases de dades, cues i IA**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Infraestructura: oferta per un sol proveïdor**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Inici de sessió, comptes i desat al núvol**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a vol dir que la documentació del mateix proveïdor no mostra cap servei així. GitHub, Amazon i X no donen cap ID token de l'usuari, de manera que Rattle preguntaria a la seva API qui ha iniciat sessió. Amazon i LinkedIn no documenten cap manera que una aplicació revoqui el seu accés. La feina es fa al #70. Fonts: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Xips, Python i PyTorch: compilar i executar**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Les paraules curtes anomenen l'eina pròpia del fabricant que Rattle fa servir. Python i PyTorch no són xips: la seva columna indica com allò arriba al codi escrit sobre ells. RISC-V és un processador, així que els programes s'hi executen directament i no s'hi copia res. La feina es segueix al #22 per a GPU, al #24 per a TPU, Trainium i Inferentia, al #14 per a RISC-V i al #26 per a Python i PyTorch. Fonts: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Xips, Python i PyTorch: matemàtiques, models i molts xips**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium i Inferentia no publiquen cap joc d'instruccions, així que Rattle hi arriba a través de StableHLO i els seus compiladors. Fonts: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch a Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Xips, Python i PyTorch: eines, proves i demostracions**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

El compilador, el controlador i el xip del fabricant es donen per fiables, no s'han demostrat.

**A tota la pila**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Llenguatge: cada funció**

**A punt**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**En marxa**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**No planificat**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Biblioteca estàndard: cada funció**

**A punt**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**En marxa**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Compilador: cada funció**

**A punt**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**En marxa**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**No planificat**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Demostracions: cada funció**

**A punt**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**En marxa**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Eines: cada funció**

**A punt**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**En marxa**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Back end i servidors: cada funció**

**A punt**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**En marxa**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Núvol i infraestructura: cada funció**

**A punt**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**En marxa**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, acceleradors i Python: cada funció**

**A punt**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**En marxa**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Bons llocs per ajudar

| Àrea | Exemples | Cal construir Rattle? |
|---|---|---|
| Documentació | Errades, passos poc clars, més exemples a la guia | No |
| Eines d'AnTT | `antt-lsp`, un formatador, missatges d'error | No, AnTT es construeix amb Cargo |
| Mac | Construir AnTT i desar-lo a la memòria cau a Apple silicon: [com](../../antt/docs/building-on-macos.md) | No |
| Demostracions i exemples | Nous programes verificats als [exemples](../../rattle/examples) | Sí |
| Compilador i biblioteca | Diagnòstics, funcions de biblioteca amb contractes | Sí |
| Recerca | Les [preguntes obertes](../../README.md#open-questions) de sota | Obre primer una issue |

En un Mac, comença per [AnTT](../../antt/docs/building-on-macos.md): es construeix en menys de deu minuts. El compilador Rattle complet es construeix a x86-64 Linux i triga hores; en un Mac serveix una màquina virtual x86-64 Linux. L'objectiu és Linux, macOS, Windows, iOS, Android, el web, ARM64, RISC-V i GPU. El [full de ruta](../../ROADMAP.yaml) té una issue de seguiment per a cadascun.

## Com treballem

- Totes les contribucions són benvingudes, sigui qui sigui o sigui el que sigui qui les ha escrit. Si un LLM t'ha ajudat, digues-ho. La plantilla de la PR ho pregunta.
- Ets responsable de la teva PR. Estigues preparat per explicar-la.
- AnTT verifica les demostracions, de manera que una demostració que passa compta independentment de com s'hagi escrit.
- Els canvis a la [base de confiança](../../CONTRIBUTING.yaml) reben una revisió humana acurada, perquè un error allà podria deixar passar demostracions falses.
- Sigues amable. Molta gent aquí és nova en la verificació formal. Les [normes de la comunitat](../../.github/CODE_OF_CONDUCT.md) expliquen què volem veure, què no, i com avisar-nos quan alguna cosa va malament.

---

*La resta d'aquest README ve de l'upstream i descriu Rattle tal com Anthropic el va publicar.*

> [!WARNING]
> Rattle no ha passat cap auditoria de seguretat i no s'ha d'usar per desplegar ni per verificar codi no fiable o maliciós.

Rattle és un llenguatge semblant a Rust amb tipus dependents, amb aquests objectius:

- **Correcció**: Rattle permet verificar programes d'ús general d'extrem a extrem, fins als bytes de l'executable que s'executa al processador objectiu. Cobreix la seguretat de memòria per defecte, però escala fins a demostrar la correcció funcional de grans sistemes i declara clarament els seus supòsits sobre l'entorn.
- **Compilació ràpida**: Rattle aspira a compilacions de depuració 10x més ràpides que Rust i a compilacions incrementals ràpides, menys de 100 ms des de l'edició fins al binari en mode incremental.
- **Binaris ràpids**: Rattle és tan expressiu com Rust i adequat per a la programació de sistemes de baix nivell, des de nuclis de SO i controladors fins a entorns d'execució de llenguatges i sistemes distribuïts. Té un back end O3 autoallotjat totalment verificat que competeix amb LLVM O3.

Vam construir Rattle per fer possible crear programes pràctics d'ús general amb fortes garanties de correcció i una base de codi de confiança relativament petita. El disseny de Rattle està pensat per escalar a grans bases de codi i a la creixent intel·ligència dels models, on models més llestos poden ajudar a automatitzar demostracions per a implementacions cada cop més complexes. Creiem que, quan els LLM escriguin la majoria del codi, la verificació formal de programes serà una tecnologia important per construir programes correctes i segurs.

Aquest repositori conté diversos artefactes principals:

| Directori | Contingut |
|---|---|
| [`rattle/`](../../rattle/README.md) | El llenguatge Rattle: compilador, lògica de programes, biblioteca estàndard i exemples |
| [`antt/`](../../antt/README.md) | AnTT, una teoria de tipus dependents i assistent de demostració per a contractes i demostracions |
| [`x86-model/`](../../x86-model/README.md) | Un model formal de processadors x86 i processos Linux en Lean i AnTT |

## Visió general

Les funcions de Rattle s'anoten amb contractes `requires` i `ensures` expressats en AnTT. Per exemple, aquest accessor de [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) no té comprovació de límits, perquè cada crida demostra que l'índex és dins dels límits.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle té una semàntica formal completament definida sobre MIR, la representació intermèdia del compilador, i els contractes de funció s'eleven a obligacions de demostració sobre MIR. Després el compilador abaixa MIR a executables x86 Linux mitjançant els seus back ends verificats, cadascun dels quals ha de demostrar que preserva la semàntica del programa font. Com que el llenguatge de superfície encara no té una semàntica definida, es confia en el front end per compilar el codi Rattle a MIR.

El mateix compilador s'[arrenca directament des d'AnTT](../../rattle/README.md#bootstrapping). Més detalls al nostre [model d'amenaces](../../rattle/docs/THREAT_MODEL.md).

## Demostracions pràctiques

### Rattle

- Un [compilador verificat](../../rattle/examples/exprc/README.md) des d'un petit llenguatge d'expressions fins a un executable x86. La seva especificació és només un intèrpret, i el teorema és d'una sola línia: si Linux carrega i executa els bytes que emet, imprimeixen el que retorna l'intèrpret.
- Un [zlib verificat](../../rattle/examples/zlib/README.md) que descomprimeix fitxers complets aproximadament 1,5x més de pressa que libdeflate, la biblioteca no verificada més ràpida del nostre benchmark preliminar. Tres implementacions compleixen la mateixa especificació de 500 línies, i fins i tot s'ha demostrat l'assemblador AVX-512 en línia.
- Un [traçador de raigs verificat](../../rattle/examples/ray_tracer/README.md): demostrat des de la física sobre nombres reals fins al punt flotant, SIMD i fils. Es demostra que la seva especificació convergeix a l'equació de renderització, i la implementació és competitiva amb els traçadors de raigs de la indústria en milions de formes (resultats preliminars).

### AnTT

- [Gairebé tota la Mathlib de Lean](../../antt/mathlib/README.md) com a biblioteca d'AnTT: més de 230.000 teoremes traduïts i verificats.
- [Una demostració Lean existent de la hipòtesi de Riemann generalitzada](../../antt/mathlib/README.md), basada en una demostració de Levent Alpöge formalitzada amb Claude, traduïda a un terme de demostració d'AnTT d'1,4 GB i verificada. El mateix verificador que comprova els teus programes Rattle escala a les matemàtiques de recerca. Tingues en compte que aquesta demostració encara no ha estat revisada per parells.

### Un model formal d'un processador x86

- [Linux arrenca al model](../../x86-model/x86-examples/README.md), des del reinici fins a un shell en quatre processadors. Fins i tot pot arrencar un segon Linux dins d'una màquina virtual. El model és executable (en Lean) i prou complet per executar nuclis reals.
- S'executen [programes d'espai d'usuari complets](../../x86-model/x86-examples/README.md) com GCC, Python, Java amb JIT, nginx i Doom. Fins i tot Lean s'executa al model i verifica una demostració sobre el model mateix mentre s'executa dins d'ell.
- Un anàleg en Lean de la demostració de Rattle, [un compilador verificat per al petit llenguatge d'expressions en Lean](../../x86-model/x86-demo/README.md), mostra com demostrar programes contra el model.

## Comença

- Per escriure programes en Rattle, [construeix el compilador](../../rattle/README.md#building-from-source) i llegeix la [guia](../../rattle/docs/GUIDE.md).
- Per aprendre AnTT, llegeix la [introducció](../../antt/docs/primer.md).
- Per treballar amb un model d'IA, dona-li les [skills](../../skills). Segueixen el format Agent Skills, de manera que es poden copiar al directori de skills de la teva eina.
- Per executar un binari al model del processador x86, segueix les seves [instruccions de construcció](../../x86-model/README.md#building) i mira els [programes de demostració](../../x86-model/x86-examples/README.md).

## Notes de seguretat

El [model d'amenaces](../../rattle/docs/THREAT_MODEL.md) enumera la base de confiança i les llacunes conegudes. El [README d'AnTT](../../antt/README.md#trusted-base) descriu la base de confiança del verificador de demostracions.

- Tant AnTT com Rattle tenen llacunes conegudes i probablement més. Si us plau, no facis servir cap dels dos en producció.
- La cadena d'eines d'arrencada de Rattle depèn actualment d'un AnTT no verificat, que depèn d'una cadena d'eines de Rust. Com que l'executable `rattle` enllaça AnTT i musl estàticament, els teoremes sobre el compilador Rattle no se li apliquen estrictament.
- Les nostres demostracions acaben en un model d'x86 i Linux que no s'ha demostrat fidel als reals, només s'ha provat. Fa supòsits sobre l'entorn que res no comprova en execució. Per exemple, suposa que el processador i el nucli no tenen errors, que no hi ha cap depurador connectat i que ningú (ni el mateix programa) escriu a la seva memòria a través de `/proc`. Mira el [resum del model d'amenaces](../../rattle/docs/THREAT_MODEL.md#the-machine) i les llistes completes de supòsits per a [Linux](../../x86-model/x86-user/docs/CLAIM.md) i per al [processador](../../x86-model/x86/docs/CLAIM.md).
- La verificació no protegeix contra fitxers de compilació hostils ni contra una memòria cau falsificada. No comparteixis una memòria cau d'AnTT o Bazel amb persones o tasques en què no confiïs.
- Rattle no dona cap garantia sobre un programa construït sense demostracions.
- Els scripts de `tools` i `tests` són només per a entrada de confiança.

## Preguntes obertes

- **Efectes**: els contractes poden dir quines crides al sistema fa una funció i si pot entrar en pànic o no acabar, però cada afirmació té la seva pròpia maquinària. Es poden unificar al llenguatge de superfície amb un sistema d'efectes?
- **Llegibilitat dels contractes**: com fer els contractes comprensibles per a lectors que no saben AnTT? I com dissenyar un "pou de l'èxit" per adoptar mètodes formals?
- **Demostrar l'absència d'avortament amb desbordament de pila i de monticle**: la semàntica de Rattle modela el desbordament de pila i de monticle però encara no ofereix manera de descartar-los. Com haurien de ser els límits de recursos en els contractes i com passar-los a un back end optimitzador?
- **Demostrar vivacitat i temps constant**: podem demostrar la terminació però no podem mostrar la vivacitat ni propietats de seguretat relacionades amb el temps i els canals laterals.
- **Demostrar FFI**: les crides a C prenen el contracte declarat com a axioma, i cap teorema cobreix l'executable resultant. Hi ha una manera lleugera d'enllaçar teoremes entre llenguatges?
- **Rattle per a desenvolupament de nuclis**: Rattle és molt adequat per al desenvolupament fiable de nuclis però necessita un objectiu autònom, un model del maquinari i fragments en assemblador que no segueixin la convenció de crides.
- **Més objectius**: com s'haurien de demostrar els crates de biblioteca sobre diverses arquitectures i sistemes operatius? Ara només admetem x86-64 Linux sense glibc.
- **Escalar la verificació**: ara Rattle verifica un sol procés d'espai d'usuari Linux. Com escalar a teoremes sobre grans sistemes distribuïts?
- **Adopció gradual**: com facilitar l'adopció gradual de Rattle en un graf de crates de Rust existent, i des d'altres ecosistemes com JavaScript, JVM i .NET?
- **Gestió de la cadena d'eines i de paquets**: actualment Rattle suposa una estructura tipus monorepo gestionada per Bazel, i no té registre de paquets.

## Agraïments

Rattle es basa en dècades de feina de la comunitat de llenguatges de programació. Devem més que ningú a:

- **Rust**: la sintaxi, el sistema de tipus, MIR i la biblioteca estàndard de Rattle segueixen Rust, i el nostre borrow checker segueix Polonius. El nostre disseny de pinning ve dels escrits de withoutboats, especialment Pinned Places (withoutboats, 2024).
- **RustBelt i els seus successors**: la nostra lògica de programes es basa en Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) i la seva continuació (Gäher et al., OOPSLA 2026), i Nola (Matsushita et al., PLDI 2025).
- **Semàntica**: la nostra semàntica MIR es basa en MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) i VIP (Lepigre et al., POPL 2022).
- **Terminació i absència d'interbloqueig**: seguim Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) i Ghost Signals (Reinhard et al., CAV 2021).
- **Compilació verificada**: les demostracions del nostre back end segueixen els articles sobre CompCert (Leroy, CACM 2009) i Concurrent CompCert (Cuellar et al., Princeton TR 2020), i Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Compiladors i entorns d'execució**: hem adoptat l'enfocament de genèrics de Swift, moltes optimitzacions de LLVM, el disseny de compilador orientat a dades de Zig i el disseny d'assignador de Mimalloc (Leijen et al., APLAS 2019).
- **Teoria de tipus**: AnTT implementa la teoria de tipus cúbica cartesiana (Angiuli et al., MSCS 2021) amb tipus inductius superiors (Cavallo et al., POPL 2019). Es basa en cooltt, redtt, Agda i cctt i smalltt d'András Kovács, i les seves biblioteques segueixen Lean i Mathlib.
- **Modelat de processador i memòria**: implementem una semàntica operacional no determinista estàndard que descriu processadors x86. La semàntica de les instruccions es basa en els manuals d'Intel i AMD i en síntesis a partir de dades experimentals observades com Stratified Synthesis (Heule et al., PLDI 2016). Implementem el model de memòria x86-TSO (Sewell et al., CACM 2010).

Per a les llistes completes, mira els [treballs relacionats de Rattle](../../rattle/RELATED_WORK.md), les [referències d'AnTT](../../antt/docs/sources.md) i el [notice](../../NOTICE).

## Gràcies

Gràcies, [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) i [Latchkey](https://latchkey.dev), per donar suport a Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Llicència

Copyright 2026 Anthropic PBC

Llevat que el `NOTICE` o la llicència d'un fitxer o directori digui el contrari, el codi està sota l'[Apache License 2.0](../../LICENSE). [`NOTICE`](../../NOTICE) recull els avisos sobre la feina d'altres persones.
