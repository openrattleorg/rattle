# Open Rattle: un Rattle de códigu abiertu nel que puedes collaborar

<!-- intro:start -->
Open Rattle ye la bifurcación comunitaria de códigu abiertu de Rattle, el llinguaxe de programación asemeyáu a Rust que los sos programes lleven pruebes comprobaes por máquina.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Patrocinadores:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Faite patrocinador →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**¡Bienveníu!** Open Rattle ye la bifurcación comunitaria de códigu abiertu de [Rattle](https://github.com/anthropics/rattle), el llinguaxe d'Anthropic asemeyáu a Rust que los sos programes lleven pruebes comprobaes por máquina. El proyeutu orixinal ye una vista previa d'investigación que nun acepta contribuciones. Equí aceptámosles: de persones, d'axentes d'IA, y de xente que trabaya con axentes. Sitiu: [openrattle.org](https://openrattle.org/). Charra: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Paquetes: llistaos en [crates.openrattle.org](https://crates.openrattle.org/), y cualquiera pue [publicar unu](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Financiación asegurada: Open Rattle ye totalmente sostenible pa los dos próximos años.** Cada pull request revísase y decídese en 24 hores.

**¿Alcontresti un furacu de seguridá, o una prueba falsa que pasa? [Infórmalo en priváu equí](https://github.com/openrattleorg/rattle/security/advisories/new).** Cualquier cuenta de GitHub pue unviar unu, y nun fai falta que preguntes primero. Namái los mantenedores puen velo. Nun abras un asuntu públicu pa ello, por favor.

Unvia cualquier problema o pull request ensin mieu. Nunca bloquiamos a naide por un error honestu, namái por códigu maliciosu aposta. Fusionamos la mayoría de lo que llega y movémonos rápido, asina que les contribuciones equí axúntense rápido. Los rexistros de los mantenedores (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` y `reviews/`) son públicos, por que la to IA pueda deprender d'ellos. Anthropic y OpenAI tienen programes que dan a los collaboradores de códigu abiertu soscripciones de Claude y Codex de baldre: el to trabayu equí pue sofitar la to solicitú.

**Pasa les comprobaciones enantes d'abrir un pull request:** fai commit, executa `python3 tools/check.py`, igua lo qu'informe, y apega la llinia qu'imprime na descripción del PR: demuestra que les tos comprobaciones tán verdes. Ensin ella, o con un resultáu vieyu, nun se executa nengún CI, el PR nun pue fusionase y un bot devuélvetelu. La orde escueye les comprobaciones pal to cambéu y llista lo que la to máquina nun pudo executar. Los errores honestos nun son problema porque nun puen pasar: CI recomprueba cada pull request, y nada se fusiona hasta que pasen toes. Si una falla, tu o la to IA iguáisla y facéis push otra vuelta; los mantenedores nun la igüen por ti. Los pull requests grandes míranlos los mantenedores principales alredor de CI.

> [!NOTE]
> Open Rattle nun ta afiliáu a Anthropic nin avaláu por ella. "Rattle" ye'l nome del proyeutu orixinal d'Anthropic. Esta bifurcación caltién los sos propios collaboradores, y los nuesos cambeos a los ficheros orixinales queden rexistraos na historia de Git.

## Entama equí

| Yes | Ve a |
|---|---|
| Nuevu en Rattle | [La guía](../../rattle/docs/GUIDE.md), depués [el tutorial d'AnTT](../../antt/docs/primer.md) |
| Buscando trabayu | [ROADMAP.yaml](../../ROADMAP.yaml) pal orde, [pull requests abiertos](https://github.com/openrattleorg/rattle/pulls) pa nun duplicar |
| Preparáu pa collaborar | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): cómo entren los cambeos |
| Buscando oxetivos grandes | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, web, RISC-V, ARM64, GPUs |
| Cómo se tomen les decisiones | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) y [MAINTAINERS](../../MAINTAINERS) |
| Un axente d'IA (o unvies unu) | [AGENTS.md](../../AGENTS.md) y [skills](../../skills), depués CONTRIBUTING.yaml |
| Tienes un PR nel proyeutu orixinal | Ábrilu equí. Queremos velu |
| Alcontresti un furacu | [Infórmalo en priváu](https://github.com/openrattleorg/rattle/security/advisories/new), nun preguntes primero |
| Tienes una entruga o idea | [Abri un asuntu](https://github.com/openrattleorg/rattle/issues/new) |

### Mapa del repositoriu

- **Códigu:** el llinguaxe, el compilador y les biblioteques principales en [`rattle/`](../../rattle/README.md); el comprobador de pruebes en [`antt/`](../../antt/README.md); la pila d'aplicaciones web en [`stack/`](../../stack/README.md). El so índiz de crates amuesa lo que fai cada crate y de qué depende.
- **Documentación:** la [guía del llinguaxe](../../rattle/docs/GUIDE.md) ta en `rattle/docs/`. El [`docs/`](../../docs/templates/project-yaml/README.md) del raigañu tien los formularios YAML del proyeutu; [`stack/docs/`](../../stack/docs/README.md) ye la ferramienta que construye les páxines de la API.
- **Estáu:** pa ver lo que funciona agora, entama pol [índiz de crates](../../stack/README.md) o'l [sofitu de plataformes](../../README.md#platform-support). [PLAN](../../PLAN.yaml) son los oxetivos actuales, [TODO](../../TODO.yaml) el trabayu abiertu concretu, y [ROADMAP](../../ROADMAP.yaml) llista los oxetivos de plataforma a llargu plazu.

## Pruébalu en diez minutos

El comprobador de pruebes AnTT compílase con Cargo en Linux y nun Mac con Apple silicon. Precises Git y [rustup](https://rustup.rs); el primer `cargo` instala la toolchain fixada.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

La última orde comprueba la biblioteca principal d'AnTT. La so última llinia debe informar del númberu de declaraciones aceptaes y `0 not`. Agora camuda una prueba en `antt/lib` y comprueba otra vuelta. Más en [compilar AnTT en macOS](../../antt/docs/building-on-macos.md), y [el tutorial](../../antt/docs/primer.md) enseña'l llinguaxe. Compilar el compilador de Rattle lleva más, en x86-64 Linux: mira [compilar dende'l códigu fonte](../../rattle/README.md#building-from-source).

## El to primer pull request

| Pasu | Qué facer |
|---|---|
| 1. Escueyi daqué pequeño | Una errata, un pasu mal nos docs, o un [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork y branch | Fai fork d'esti repositoriu en GitHub y crea un branch col nome del cambéu |
| 3. Fai'l cambéu | Un solu tema. Commit, executa `python3 tools/check.py` ya igua (obligatorio) |
| 4. Abri un pull request | Escontra `main`. Apega la llinia imprentada y nome'l modelu si ayudó la IA |
| 5. Llei la respuesta | Execútense comprobaciones y revisión. Igua y fai push; fusiónase cuando tou pasa |

## Cómo se compara Open Rattle

Toles bifurcaciones de Rattle, ordenaes polos sos propios commits. El trabayu d'estadístiques en [`tools/site-stats`](../../tools/site-stats) recunta y redibuxa esta tabla cada pocos minutos; calca pa vela como testu.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Lo qu'amestamos al Rattle orixinal

Open Rattle partió del [Rattle d'Anthropic](https://github.com/anthropics/rattle) y caltién tou lo que tenía. La tabla cunta les funciones acabaes de dambos; tamién ta en [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Cuntada contra la nuesa propia llista de funciones, planificaes o non. La mayoría de les nueses integraciones tán probaes, nun demostraes entá.

<!-- original:end -->

## Sofitu de plataformes

Cuánto de Rattle ta acabáu, contáu: 25/150 quier dicir 25 de 150, verde por tolos. Cada función tien la so llinia y puntos de control: les tables d'UI amuesen cada xestu, botón y menú en cada plataforma, y la llista debaxo nome la prueba de cada función acabada; [ROADMAP.yaml](../../ROADMAP.yaml) esplica los niveles de prueba A1 a A3. Les mesmes tables tán en [openrattle.org](https://openrattle.org/#support). Les dos fáense a partir del [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) de `main` y siguen soles: un pull request qu'acaba una función pónla verde pocos minutos depués d'aterrizar.

<!-- support:start -->

🟢 acabao: tolos puntos cumplíos · 🟡 en camín: 25/150 quier dicir 25 de 150 cumplíos · 🔴 nun planificao · ⚪ nun s'aplica

**Sistemes operativos y procesadores**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Frontend y UI: cada función en cada plataforma**

**Cuánto trabayu, contáu**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Mur, trackpad y llapiceru**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

Los iPads y los teléfonos y tabletes Android garren un mur o trackpad como un ordenador; un iPhone amuesa un punteru namái col axuste AssistiveTouch. Fontes: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, entrada en pantalles grandes](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Pantalla táctil**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS ta equí porque un Mac con pantalla táctil salió a la venta en payares de 2026; n'otros Macs estes llinies precisen un iPad per Sidecar. Fontes: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Tecláu, testu y cartafueyos**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Los atayos dientro d'una app funcionen tamién n'iPhone, iPad y Android con tecláu físicu. Los atayos globales, que s'activen mentanto otra app ta delantre, son una carauterística d'escritoriu: nun alcontramos nenguna llamada d'iOS pa ellos, y n'Android namái un serviciu d'accesibilidá ve les tecles d'otres apps. Fontes: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, atayos de tecláu](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Campos de formulariu**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Desplazamientu y disposición**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Menús, diálogos y popups**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Componentes preparaos**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Aspeutu, medios y movimientu**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Accesibilidá y llingües**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Componentes**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Señales y estáu**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Trabayu asíncronu y temporizadores**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Páxines y enrutáu**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Sitiu web**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Serviciu de sirvidor**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**App d'escritoriu o de teléfonu**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

Los iPads y Android abren tamién delles ventanes d'una app, y iPadOS 26 tien una barra de menús pa les apps. La vibración cubre la Vibration API de la web (non tolos restoladores), el trackpad del Mac y el hardware Windows que la tenga. Fontes: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Ferramientes de desendolcadores**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Infraestructura: executar y desplegar**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Infraestructura: almacenamientu, bases de datos, coles ya IA**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Infraestructura: ufierta d'un solu fornidor**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Aniciu de sesión, cuentes y almacenamientu na nube**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a quier dicir que nun apaez nengún serviciu así na documentación del propiu fornidor. GitHub, Amazon y X nun emiten tokens d'identidá, asina que Rattle entruga a la so API quién aniciara sesión. Amazon y LinkedIn nun documenten nenguna manera de qu'una app anule'l so aniciu de sesión. El trabayu síguese en #70. Fontes: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Chips, Python y PyTorch: compilar y executar**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Los puntos curtios nomen les ferramientes del vendedor que Rattle tien d'usar. Python y PyTorch nun son chips: les sos columnes dicen cómo daqué llega al códigu escritu pa ellos. RISC-V ye un procesador, asina que un programa funciona ende direutamente y nada se copia. El trabayu síguese en #22 pa GPUs, #24 pa TPU, Trainium ya Inferentia, #14 pa RISC-V y #26 pa Python y PyTorch. Fontes: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Chips, Python y PyTorch: cálculu, módulos y dellos chips**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium ya Inferentia nun publiquen un instruction set, asina que Rattle llega a ellos per StableHLO y los sos propios compiladores. Fontes: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch en Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Chips, Python y PyTorch: ferramientes, pruebes y demostración**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Los compiladores, controladores y chips de los vendedores son de confianza, nun demostraos.

**Per toa la pila**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Llinguaxe: cada función**

**Acabao**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**En camín**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Nun planificao**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Biblioteca principal: cada función**

**Acabao**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**En camín**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Compilador: cada función**

**Acabao**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**En camín**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Nun planificao**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Pruebes: cada función**

**Acabao**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**En camín**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Ferramientes: cada función**

**Acabao**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**En camín**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend y sirvidor: cada función**

**Acabao**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**En camín**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Nube ya infraestructura: cada función**

**Acabao**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**En camín**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPUs, aceleradores y Python: cada función**

**Acabao**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**En camín**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Bonos sitios p'ayudar

| Área | Exemplos | ¿Precisa compilar Rattle? |
|---|---|---|
| Documentación | Errates, pasos mal, más exemplos | non |
| Ferramientes d'AnTT | `antt-lsp`, formateador, mensaxes d'error | non, AnTT compílase con Cargo |
| Mac | Compilar y guardar en cache AnTT n'Apple silicon: [cómo](../../antt/docs/building-on-macos.md) | non |
| Pruebes y exemplos | Programes nuevos comprobaos en [exemplos](../../rattle/examples) | sí |
| Compilador y biblioteques | Diagnósticos, funciones de biblioteca con contratos | sí |
| Investigación | Les [entrugues abiertes](../../README.md#open-questions) embaxo | abri primero un asuntu |

Nun Mac entama por [AnTT](../../antt/docs/building-on-macos.md): compílase en menos de diez minutos. El compilador completu de Rattle compílase en x86-64 Linux y lleva hores; nun Mac funciona x86-64 Linux nuna máquina virtual. Los oxetivos son Linux, macOS, Windows, iOS, Android, la web, ARM64, RISC-V y GPUs. Cada unu tien un asuntu de siguimientu na [fueya de ruta](../../ROADMAP.yaml).

## Cómo trabayamos

- Tolos collaboradores son bienveníos, seyan quien seyan o lo que seya qu'escriba. Di si ayudó un LLM. El formulariu del PR entrúgalo.
- Yes responsable del to PR. Ten en cuenta que vas tener d'esplicalu.
- AnTT comprueba les pruebes, asina que una prueba que pasa ta bien, escribiérase como s'escribiera.
- Los cambeos na [base de confianza](../../CONTRIBUTING.yaml) reciben revisión humana con procuru, porque un error ende pue dexar pasar una prueba falsa.
- Sé amable. Munches persones equí son nueves na verificación formal. Les [normes de la comunidá](../../.github/CODE_OF_CONDUCT.md) dicen lo qu'esperamos, lo que non, y cómo informar cuando daqué va mal.

---

*El restu d'esti README vien del proyeutu orixinal y describe Rattle como lo publicó Anthropic.*

> [!WARNING]
> Rattle nun s'auditó en cuanto a seguridá y nun se debe usar pa despliegues nin p'analizar códigu nun fiable o maliciosu.

Rattle ye un llinguaxe asemeyáu a Rust con tipos dependientes, colos siguientes oxetivos:

- **Correición**: Rattle permite verificar programes xenerales de cabu a rabu, hasta los bytes del executable pal procesador oxetivu. Esto inclúi la seguridá de memoria per invariantes, pero estiéndese a pruebes de correición funcional de programes grandes, declarando esplícitamente les suposiciones sobre l'entornu.
- **Compilación rápida**: Rattle busca tener compilaciones debug 10 vegaes más rápides que Rust y compilaciones incrementales rápides, con menos de 100ms d'edición a binariu en mou incremental.
- **Binarios rápidos**: Rattle pue espresar lóxica como Rust y val pa programación de sistemes de baxu nivel, dende kernels y controladores de sistemes operativos hasta runtimes de llinguaxes y sistemes distribuyíos. Tien el so propiu back end O3, verificáu completamente, que compite col O3 de LLVM.

Rattle construyóse pa construir sistemes xenerales práuticos con fuertes garantíes de correición y una base pequeña de códigu de confianza. Rattle ta diseñáu pa medrar a bases de códigu grandes y capacidaes crecientes de los modelos, onde modelos intelixentes puen ayudar a demostrar de forma automática implementaciones complexes. Creemos que, cuando los LLMs escriban la mayoría del códigu, la verificación formal de programes ye una teunoloxía clave pa construir sistemes correutos y seguros.

Esti repositoriu tien dellos componentes principales:

| Direutoriu | Conteníu |
|---|---|
| [`rattle/`](../../rattle/README.md) | El llinguaxe Rattle: compilador, lóxica de programes, biblioteca, exemplos |
| [`antt/`](../../antt/README.md) | AnTT, lóxica con tipos dependientes y asistente d'especificación y prueba |
| [`x86-model/`](../../x86-model/README.md) | Modelos formales del procesador x86 y la interfaz de Linux en Lean y AnTT |

## Visión xeneral

Les funciones de Rattle anótense con contratos `requires` y `ensures` declaraos en AnTT. Por exemplu, esta función d'accesu de [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) nun fai nenguna comprobación de llendes, porque cada llamador demuestra que l'índiz ta dientro.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

El MIR de Rattle, la representación entemedia del compilador, tien una semántica formal dafechu definida, y les especificaciones de funciones elévense a obligaciones de prueba sobre'l MIR. El compilador baxa depués el MIR con un back end verificáu a un binariu Linux x86, que se debe demostrar que caltién la semántica de cada programa fonte. Como'l llinguaxe de superficie inda nun tien semántica definida, confíase nel front end pa compilar la fonte de Rattle a MIR.

El mesmu compilador ta [bootstrapeáu direutamente dende AnTT](../../rattle/README.md#bootstrapping). Más nel nuesu [modelu d'amenaces](../../rattle/docs/THREAT_MODEL.md).

## Demostraciones

### Rattle

- [Un compilador verificáu](../../rattle/examples/exprc/README.md) d'un llinguaxe pequeñu d'espresiones a executables x86. La so especificación ye un intérprete cenciellu, y el so teorema ye una llinia: si Linux carga y executa los bytes emitíos, impriment lo que devuelve l'intérprete.
- [Un zlib verificáu](../../rattle/examples/zlib/README.md) que descomprime ficheros completos unes 1.5 vegaes más rápido que libdeflate, la biblioteca non verificada más rápida nos nuesos primeros bancos de pruebes. Tres implementaciones cumplen la mesma especificación de 500 llinies, y hasta'l ensamblador AVX-512 en llinia ta demostráu.
- [Un trazador de rayos verificáu](../../rattle/examples/ray_tracer/README.md): demostráu dende la física sobre númberos reales hasta los errores de coma flotante, SIMD y threads. La so especificación converxe en probabilidá a la ecuación de renderizáu, y la so implementación compite con trazadores de rayos industriales en escenes d'un millón de formes (resultaos primeros).

### AnTT

- [Casi tol Mathlib de Lean](../../antt/mathlib/README.md) como biblioteca d'AnTT: más de 230,000 teoremes traducíos y comprobaos.
- [Una prueba de Lean esistente de la Hipótesis de Riemann estendida](../../antt/mathlib/README.md), basada na prueba de Levent Alpöge, formalizada con Claude, traducida a 1.4 GB de términos de prueba d'AnTT y comprobada. El mesmu comprobador que comprueba los tos programes Rattle escala hasta les matemátiques d'investigación. Ten en cuenta qu'esta prueba inda nun pasó la revisión por pares.

### Modelu formal del procesador x86

- [Linux arranca dientro del modelu](../../x86-model/x86-examples/README.md), en cuatro procesadores, dende'l reaniciu hasta un shell. Tamién pue arrancar un segundu Linux nuna máquina virtual. El modelu ye executable (en Lean) y abondo completu pa executar un kernel de verdá.
- [Programes d'espaciu d'usuariu completos](../../x86-model/x86-examples/README.md) como GCC, Python, Java con JIT, nginx y Doom funcionen. Hasta Lean funciona dientro del modelu y comprueba pruebes sobre'l mesmu modelu.
- La contraparte en Lean de la demostración de Rattle, [un compilador verificáu d'un llinguaxe pequeñu d'espresiones en Lean](../../x86-model/x86-demo/README.md), amuesa cómo demostrar programes contra'l modelu.

## Entamar

- Pa escribir sistemes en Rattle, [compila'l compilador](../../rattle/README.md#building-from-source) y llei [la guía](../../rattle/docs/GUIDE.md).
- Pa deprender AnTT, llei [el tutorial](../../antt/docs/primer.md).
- Pa trabayar con un modelu d'IA, da-y les [skills](../../skills). Siguen l'estándar Agent Skills, asina que puedes copiales al direutoriu de skills de la to ferramienta.
- Pa executar binarios nel modelu del procesador x86, sigue les [instrucciones de compilación](../../x86-model/README.md#building) y mira los [programes de demostración](../../x86-model/x86-examples/README.md).

## Notes de seguridá

El [modelu d'amenaces](../../rattle/docs/THREAT_MODEL.md) llista la base de confianza y los furacos conocíos. El [README d'AnTT](../../antt/README.md#trusted-base) describe la base de confianza del comprobador de pruebes.

- AnTT y Rattle tienen furacos conocíos y seique otros. Nun los uses en producción, por favor.
- La toolchain de bootstrap actual de Rattle depende d'un AnTT ensin verificar, que depende de la toolchain de Rust. Como l'executable `rattle` enllaza estáticamente AnTT y musl, el teorema del compilador de Rattle nun s'aplica bien a ellos.
- Les nueses pruebes acaben en modelos de x86 y Linux que nun tán demostraos, namái probaos pa que sían fieles a la realidá. Faen suposiciones sobre l'entornu que nada comprueba na execución. Por exemplu, suponen que'l procesador y el kernel nun tienen fallos, que nun hai nengún depurador amestáu, y que nada (incluyíu'l mesmu programa) escribe na so memoria per `/proc`. Mira'l [resume del modelu d'amenaces](../../rattle/docs/THREAT_MODEL.md#the-machine) y les suposiciones completes pa [Linux](../../x86-model/x86-user/docs/CLAIM.md) y [el procesador](../../x86-model/x86/docs/CLAIM.md).
- La verificación nun te protexe d'un ficheru de compilación hostil o d'una cache envelenada. Nun compartas caches d'AnTT o Bazel con persones o trabayos nos que nun confíes.
- Rattle nun da nenguna garantía sobre programes compilaos ensin pruebes.
- Los scripts en `tools` y `tests` son namái pa entraes de confianza.

## Entrugues abiertes

- **Efeutos**: una especificación pue dicir qué llamaes al sistema fai una función, y si pue facer panic o nun terminar, pero cada afirmación tien el so propiu mecanismu. ¿Podría un sistema d'efeutos nel llinguaxe de superficie xunificalos?
- **Llexibilidá de les especificaciones**: ¿cómo facemos que les especificaciones les entiendan llectores que nun saben AnTT? ¿Y cómo diseñamos un "pozu d'ésitu" pa l'adopción de les táutiques?
- **Demostrar l'ausencia de deadlock con asignación de stack y heap**: la semántica de Rattle modela que se puen acabar el stack y el heap, pero inda nun da una manera d'escluílo. ¿Cómo tendríen d'apaecer les llendes de recursos nes especificaciones, y cómo tendríen de pasar per un back end optimizador?
- **Pruebes de liveness y tiempu constante**: la terminación pue demostrase, pero les propiedaes de liveness o de seguridá que toquen el tiempu y los side channels nun puen enunciase.
- **Pruebes FFI**: les llamaes a C tomen especificaciones declaraes como axomes, y nengún teorema cubre'l binariu que sal. ¿Hai una manera llixera de componer teoremes ente llinguaxes?
- **Rattle pa programar kernels**: Rattle val pa programación fiable de kernels, pero precisa un oxetivu freestanding, un modelu de hardware, y cachos d'ensamblador que nun siguen les convenciones de llamada.
- **Más oxetivos**: ¿cómo demostramos crates de biblioteca pa munches configuraciones de compilación y sistemes operativos? Güei namái ta sofitáu x86-64 Linux ensin glibc.
- **Verificación a mayor escala**: güei Rattle verifica un solu procesu d'espaciu d'usuariu de Linux. ¿Cómo llegamos a teoremes de grandes sistemes distribuyíos?
- **Adopción incremental**: ¿cómo facemos que sía fácil adoptar Rattle a pocos nun grafu esistente de crates de Rust, y dende otros ecosistemes como JavaScript, la JVM y .NET?
- **Ferramientes y xestión de paquetes**: Rattle pel momentu supón una disposición asemeyada a un monorepo xestionáu por Bazel y nun tien rexistru de paquetes.

## Reconocimientos

Rattle constrúi sobre décades de trabayu de la comunidá de llinguaxes de programación. Debemos sobre too a:

- **Rust**: la sintaxis, el sistema de tipos, el MIR y la biblioteca principal de Rattle siguen a Rust, y el nuesu borrow checker sigue a Polonius. El nuesu diseñu de pinning vien de los escritos de withoutboats, sobre too Pinned Places (withoutboats, 2024).
- **RustBelt y los sos socesores**: la nuesa lóxica de programes constrúi sobre Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) y la so estensión (Gäher et al., OOPSLA 2026), y Nola (Matsushita et al., PLDI 2025).
- **Semántica**: la nuesa semántica de MIR básase en MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) y VIP (Lepigre et al., POPL 2022).
- **Terminación y ausencia de deadlock**: siguimos Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) y Ghost Signals (Reinhard et al., CAV 2021).
- **Compilación verificada**: la prueba del nuesu back end sigue los artículos de CompCert (Leroy, CACM 2009) y Concurrent CompCert (Cuellar et al., Princeton TR 2020), y Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Compilador y runtime**: adoptamos l'enfoque de Swift pa los generics, munches optimizaciones de LLVM, el diseñu orientáu a datos del compilador Zig y el diseñu del asignador Mimalloc (Leijen et al., APLAS 2019).
- **Teoría de tipos**: AnTT implementa la Cartesian cubical type theory (Angiuli et al., MSCS 2021) con tipos inductivos superiores (Cavallo et al., POPL 2019). Constrúi sobre cooltt, redtt, Agda, y cctt y smalltt d'András Kovács, y la so biblioteca sigue Lean y Mathlib.
- **Modelos de procesador y memoria**: implementamos la semántica operacional non determinista estándar que describe los procesadores x86. La semántica de les instrucciones básase nuna mecíu de los manuales d'Intel y AMD, y datos de pruebes observaos como en Stratified Synthesis (Heule et al., PLDI 2016). Modelamos la memoria x86-TSO (Sewell et al., CACM 2010).

Pa les llistes completes mira'l [trabayu rellacionáu de Rattle](../../rattle/RELATED_WORK.md), les [referencies d'AnTT](../../antt/docs/sources.md) y el [notice](../../NOTICE).

## Gracies

Gracies por sofitar Open Rattle, [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) y [Latchkey](https://latchkey.dev).

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Llicencia

Copyright 2026 Anthropic PBC

A nun ser que `NOTICE` o la llicencia d'un ficheru o direutoriu diga otra cosa, el códigu ta baxo la [Llicencia Apache 2.0](../../LICENSE). [`NOTICE`](../../NOTICE) llista los avisos del trabayu de terceros.
