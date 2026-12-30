# Open Rattle: Rattle de código abierto al que puedes contribuir

<!-- intro:start -->
Open Rattle es el fork comunitario de código abierto de Rattle, un lenguaje de programación parecido a Rust cuyos programas llevan pruebas verificadas por máquina.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Patrocinadores:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Sé patrocinador →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**¡Bienvenido!** Open Rattle es el fork comunitario de código abierto de [Rattle](https://github.com/anthropics/rattle), el lenguaje parecido a Rust de Anthropic cuyos programas vienen con pruebas verificadas por máquina. El original es una versión preliminar de investigación que no acepta contribuciones. Aquí sí: de personas, de agentes de IA y de personas que trabajan con agentes. Sitio web: [openrattle.org](https://openrattle.org/). Chat: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Paquetes: [crates.openrattle.org](https://crates.openrattle.org/) los enumera; cualquiera puede [publicar uno](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Financiación asegurada: Open Rattle es totalmente sostenible durante los próximos dos años.** Cada pull request se comprueba y recibe una decisión en menos de 24 horas.

**¿Has encontrado un agujero de seguridad o una prueba falsa que pasa? [Comunícalo aquí en privado](https://github.com/openrattleorg/rattle/security/advisories/new).** Cualquier cuenta de GitHub puede enviarlo y no necesitas preguntarnos antes. Solo lo ven los responsables. Por favor, no abras una incidencia pública para ello.

Envía con confianza cualquier incidencia o pull request. Nunca vetamos a nadie por un error honesto, solo por código malicioso a propósito. Integramos la mayor parte de lo que llega y avanzamos rápido, así que las contribuciones se acumulan enseguida. Las notas de los propios responsables (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` y `reviews/`) son públicas, para que tu IA aprenda de ellas. Anthropic y OpenAI tienen programas que dan a los colaboradores de código abierto planes gratuitos de Claude y Codex: tu trabajo aquí puede respaldar tu solicitud.

**Ejecuta las comprobaciones antes de abrir un pull request:** haz commit, ejecuta `python3 tools/check.py`, corrige lo que indique y pon la línea que imprime en la descripción del PR: declara que tus comprobaciones están en verde. Sin ella, o con una respuesta en rojo, la CI no arranca, el PR no se puede integrar y un bot te lo devuelve. El comando elige las comprobaciones según lo que cambiaste y enumera lo que tu máquina no pudo ejecutar. Un error honesto no importa, porque no puede colarse: la CI vuelve a comprobar cada pull request y no se integra nada hasta que pasan todas las comprobaciones. Cuando una falla, tú o tu IA la corregís y volvéis a subir los cambios; los responsables no la arreglan por ti. Un responsable principal arranca la CI en los pull requests que tocan el núcleo y los revisa.

> [!NOTE]
> Open Rattle no está afiliado a Anthropic ni cuenta con su respaldo. «Rattle» es el nombre del proyecto original de Anthropic. Este fork lo gestionan sus colaboradores, y nuestros cambios en los archivos originales están en el historial de Git.

## Empieza aquí

| Eres | Empieza por |
|---|---|
| Nuevo en Rattle | [La guía](../../rattle/docs/GUIDE.md) y después [la introducción a AnTT](../../antt/docs/primer.md) |
| Alguien que busca algo que hacer | Mira [ROADMAP.yaml](../../ROADMAP.yaml) para el orden y los [pull requests abiertos](https://github.com/openrattleorg/rattle/pulls) para no duplicar trabajo |
| Alguien listo para contribuir | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): cómo entra un cambio |
| Alguien que busca una gran meta | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, web, RISC-V, ARM64, GPU |
| Cómo se toman las decisiones | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) y [MAINTAINERS](../../MAINTAINERS) |
| Un agente de IA (o quien lo maneja) | [AGENTS.md](../../AGENTS.md) y las [skills](../../skills), y después CONTRIBUTING.yaml |
| Alguien con un PR en el proyecto original | Ábrelo aquí. Nos encantará revisarlo |
| Alguien que halló un agujero de seguridad | [Comunícalo en privado](https://github.com/openrattleorg/rattle/security/advisories/new), sin preguntar antes |
| Alguien con una pregunta o una idea | [Abre una incidencia](https://github.com/openrattleorg/rattle/issues/new) |

### Mapa del repositorio

- **Código:** [`rattle/`](../../rattle/README.md) contiene el lenguaje, el compilador y la biblioteca estándar; [`antt/`](../../antt/README.md) es el verificador de pruebas; [`stack/`](../../stack/README.md) es la pila para aplicaciones web. Su índice de crates muestra qué hace cada crate y de qué depende.
- **Documentación:** La [guía del lenguaje](../../rattle/docs/GUIDE.md) está en `rattle/docs/`. La carpeta raíz [`docs/`](../../docs/templates/project-yaml/README.md) guarda plantillas YAML del proyecto; [`stack/docs/`](../../stack/docs/README.md) es la herramienta que genera las páginas de API.
- **Estado:** Empieza por el [índice de crates](../../stack/README.md) o la [compatibilidad de plataformas](../../README.md#platform-support) para ver qué funciona ya. [PLAN](../../PLAN.yaml) enumera los objetivos actuales, [TODO](../../TODO.yaml) las tareas concretas pendientes y [ROADMAP](../../ROADMAP.yaml) traza las plataformas a largo plazo.

## Pruébalo en diez minutos

AnTT, el verificador de pruebas, se compila con Cargo en Linux y en Mac con Apple silicon. Necesitas Git y [rustup](https://rustup.rs); la primera ejecución de `cargo` instala la cadena de herramientas fijada.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

El último comando comprueba la biblioteca estándar de AnTT. Su última línea debe decir cuántas declaraciones se admitieron y `0 not`. Ahora puedes cambiar una prueba en `antt/lib` y volver a comprobarla. [Compilar AnTT en macOS](../../antt/docs/building-on-macos.md) da los detalles y [la introducción](../../antt/docs/primer.md) enseña el lenguaje. El compilador de Rattle tarda más en compilarse, en Linux x86-64: consulta [compilar desde el código fuente](../../rattle/README.md#building-from-source).

## Tu primer pull request

| Paso | Qué hacer |
|---|---|
| 1. Elige una cosa pequeña | Una errata, un paso confuso en un documento o una [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Haz un fork y una rama | Haz un fork de este repositorio en GitHub y crea una rama con el nombre del cambio |
| 3. Haz el cambio | Un solo tema. Haz commit, ejecuta `python3 tools/check.py` y corrige lo que indique (obligatorio) |
| 4. Abre el pull request | Hacia `main`. Pon en la plantilla la línea que imprimió el comando y di qué modelo de IA ayudó, si alguno lo hizo |
| 5. Lee la respuesta | Llegan las comprobaciones y una revisión. Corrige lo que encuentren y vuelve a subirlo; se integra cuando todo pasa |

## Cómo se compara Open Rattle

Todos los forks de Rattle, ordenados por sus propios commits. La tarea de estadísticas en [`tools/site-stats`](../../tools/site-stats) vuelve a contar y redibuja esta tabla cada pocos minutos; haz clic para ver la misma tabla en texto.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Lo que hemos añadido al Rattle original

Open Rattle parte del [Rattle de Anthropic](https://github.com/anthropics/rattle) y conserva todo lo que tenía. Esta tabla cuenta las funciones terminadas de ambos; la tabla también está en [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Contado sobre nuestra propia lista de funciones, planificadas o no. La mayor parte de lo que añadimos está probada con tests, aún no demostrada.

<!-- original:end -->

## Compatibilidad de plataformas

Cuánto de Rattle está hecho, contado: 25/150 significa que hay 25 de 150 hechos, y un recuento completo aparece en verde. Cada función tiene su fila y sus puntos de control: la tabla de interfaz muestra cada clic, tecla y menú en cada plataforma, y las listas de debajo nombran el test que respalda cada función terminada; [ROADMAP.yaml](../../ROADMAP.yaml) explica los niveles de prueba A1 a A3. Las mismas tablas están en [openrattle.org](https://openrattle.org/#support). Ambas se generan a partir de [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) en `main` y lo siguen solas: una función se pone en verde minutos después de integrarse el pull request que la termina.

<!-- support:start -->

🟢 Terminado: todos los puntos de control hechos · 🟡 En desarrollo: 25/150 significa 25 de 150 hechos · 🔴 No planificado · ⚪ No se aplica

**Sistemas operativos y procesadores**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Front end e interfaz: cada función en cada plataforma**

**Cuánto funciona, contado**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Ratón, panel táctil y lápiz**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

Los iPad y los teléfonos y tabletas Android admiten ratón o panel táctil como un ordenador; un iPhone solo muestra puntero mediante el ajuste AssistiveTouch. Fuentes: [Apple, interacciones con puntero](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, punteros en iPhone](https://support.apple.com/en-us/111775), [Android, entrada en pantallas grandes](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Pantallas táctiles**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS aparece aquí porque en noviembre de 2026 salieron a la venta Mac con pantalla táctil; en los demás Mac, estas filas necesitan un iPad conectado con Sidecar. Fuentes: [Apple, gestos](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, diseñar para macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Teclado, texto y portapapeles**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Los atajos dentro de una app también funcionan en iPhone, iPad y Android con teclado físico. Los globales, que actúan mientras otra app está en primer plano, son para sistemas de escritorio: no encontramos ninguna llamada de iOS para ellos, y en Android solo un servicio de accesibilidad ve las teclas destinadas a otras apps. Fuentes: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, atajos de teclado](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, portal GlobalShortcuts](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Campos de formulario**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Desplazamiento y disposición**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Menús, diálogos y ventanas emergentes**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Componentes listos para usar**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Aspecto, multimedia y animación**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Accesibilidad e idiomas**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Componentes**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Señales y estado**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Trabajo asíncrono y temporizadores**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Páginas y rutas**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Páginas web**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Funciones de servidor**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Apps en ordenador o teléfono**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

Los iPad y Android también abren varias ventanas de una misma app, e iPadOS 26 tiene barra de menús para las apps. La vibración abarca la API Vibration de la web (no en todos los navegadores), los trackpads de Mac y los dispositivos Windows que la tienen. Fuentes: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multiventana](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, respuesta háptica](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Herramientas de desarrollo**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Infraestructura: ejecutar y desplegar**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Infraestructura: almacenamiento, bases de datos, colas e IA**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Infraestructura: solo lo tiene un proveedor**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Inicio de sesión, cuentas y guardado en la nube**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a significa que la documentación del propio proveedor no muestra tal servicio. GitHub, Amazon y X no dan un ID token de usuario, así que Rattle preguntaría a su API quién ha iniciado sesión. Amazon y LinkedIn no documentan ninguna forma de revocar el acceso desde un programa. El trabajo se sigue en #70. Fuentes: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [partidas de Play Games](https://developer.android.com/games/pgs/savedgames), [partidas de Game Center](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [carpeta de app de OneDrive](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [almacenamiento de Xbox](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Chips, Python y PyTorch: compilar y ejecutar**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Las palabras en letra pequeña nombran la herramienta del fabricante que usaría Rattle. Python y PyTorch no son chips: sus columnas dicen cómo llega lo mismo al código escrito en ellos. RISC-V es un procesador, así que los programas se ejecutan en él directamente y no se copia nada. El trabajo se sigue en #22 para GPU, #24 para TPU, Trainium e Inferentia, #14 para RISC-V y #26 para Python y PyTorch. Fuentes: [API del controlador de CUDA](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, eventos de sincronización](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Chips, Python y PyTorch: matemáticas, modelos y muchos chips**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium e Inferentia no publican sus juegos de instrucciones, así que Rattle llega a ellos mediante StableHLO y sus propios compiladores. Fuentes: [notas de versión de AMD ROCm](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch en Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Chips, Python y PyTorch: herramientas, tests y pruebas**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

En el compilador, el controlador y el chip del fabricante se confía; no están demostrados.

**En toda la pila**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Lenguaje: cada función**

**Hecho**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**En desarrollo**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**No planificado**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Biblioteca estándar: cada función**

**Hecho**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**En desarrollo**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Compilador: cada función**

**Hecho**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**En desarrollo**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**No planificado**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Pruebas: cada función**

**Hecho**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**En desarrollo**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Herramientas: cada función**

**Hecho**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**En desarrollo**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Back end y servidores: cada función**

**Hecho**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**En desarrollo**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Nube e infraestructura: cada función**

**Hecho**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**En desarrollo**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, aceleradores y Python: cada función**

**Hecho**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**En desarrollo**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Buenos sitios donde ayudar

| Área | Ejemplos | ¿Necesita compilar Rattle? |
|---|---|---|
| Documentación | Erratas, pasos confusos, más ejemplos en la guía | No |
| Herramientas de AnTT | `antt-lsp`, formateador, mensajes de error | No, AnTT se compila con Cargo |
| Mac | AnTT se compila y usa caché en Apple silicon: [cómo](../../antt/docs/building-on-macos.md) | No |
| Pruebas y ejemplos | Nuevos programas verificados entre [los ejemplos](../../rattle/examples) | Sí |
| Compilador y biblioteca | Diagnósticos, funciones de biblioteca con contratos | Sí |
| Investigación | Las [preguntas abiertas](../../README.md#open-questions) de abajo | Abre antes una incidencia |

En un Mac, empieza por [AnTT](../../antt/docs/building-on-macos.md): se compila en unos diez minutos. El compilador completo de Rattle se compila en Linux x86-64 y tarda horas; en un Mac sirve una máquina virtual Linux x86-64. La meta es Linux, macOS, Windows, iOS, Android, la web, ARM64, RISC-V y GPU. [La hoja de ruta](../../ROADMAP.yaml) tiene una incidencia de seguimiento para cada una.

## Cómo trabajamos

- Toda contribución es bienvenida, la haya escrito quien o lo que sea. Di si ayudó un LLM. La plantilla del PR lo pregunta.
- Eres responsable de tu PR. Prepárate para explicarlo.
- Las pruebas las comprueba AnTT, así que una prueba que pasa vale, se haya escrito como se haya escrito.
- Los cambios en la [base de confianza](../../CONTRIBUTING.yaml) reciben una revisión humana cuidadosa, porque un solo error ahí puede hacer pasar pruebas falsas.
- Sé amable. Aquí mucha gente es nueva en la verificación formal. Nuestras [normas de la comunidad](../../.github/CODE_OF_CONDUCT.md) dicen qué nos encanta ver, qué dejar fuera y cómo avisarnos cuando algo va mal.

---

*El resto de este README es del proyecto original y describe Rattle tal como lo publicó Anthropic.*

> [!WARNING]
> Rattle no ha pasado una auditoría de seguridad, así que no debe usarse para desplegar ni verificar código no fiable o malicioso.

Rattle es un lenguaje parecido a Rust, con tipos dependientes, con estos objetivos:

- **Corrección**: Rattle permite verificar de extremo a extremo programas de propósito general, hasta los bytes de su ejecutable corriendo en el procesador de destino. Incluye seguridad de memoria por defecto, pero escala hasta pruebas de corrección funcional de grandes sistemas, y declara con claridad sus supuestos sobre el entorno.
- **Compilación rápida**: Rattle aspira a compilaciones de depuración 10 veces más rápidas que Rust y a compilaciones incrementales rápidas, con menos de 100 ms desde una edición hasta un binario en modo incremental.
- **Binarios rápidos**: Rattle es tan expresivo como Rust y sirve para programación de sistemas de bajo nivel, desde núcleos de sistemas operativos y controladores hasta runtimes de lenguajes y sistemas distribuidos. Tiene un back end O3 autoalojado y totalmente verificado que compite con O3 de LLVM.

Creamos Rattle para poder desarrollar programas de propósito general de alto rendimiento con garantías fuertes de corrección y una base de código de confianza relativamente pequeña. El diseño de Rattle pretende escalar a grandes bases de código y con la inteligencia creciente de los modelos, donde modelos más capaces pueden ayudar a mecanizar las pruebas de implementaciones cada vez más complejas. Creemos que la verificación formal de programas es una tecnología crítica para desarrollar software correcto y seguro cuando los LLM escriben la mayor parte del código.

Este repositorio contiene varios componentes principales:

| Carpeta | Contenido |
|---|---|
| [`rattle/`](../../rattle/README.md) | El lenguaje Rattle: su compilador, lógica de programas, biblioteca estándar y ejemplos |
| [`antt/`](../../antt/README.md) | AnTT, la teoría de tipos dependientes y asistente de pruebas en que se escriben contratos y pruebas |
| [`x86-model/`](../../x86-model/README.md) | Un modelo formal de los procesadores x86 y los procesos Linux, en Lean y en AnTT |

## Visión general

Las funciones de Rattle se anotan con contratos `requires` y `ensures`, expresados en AnTT. Por ejemplo, este método de acceso de [un `Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) no comprueba límites, ya que cada llamador demuestra que el índice está dentro de ellos.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle tiene una semántica formal completamente definida sobre su MIR, la representación intermedia del compilador, y los contratos de una función se convierten en obligaciones de prueba sobre su MIR. Después el compilador baja el MIR a un ejecutable Linux x86 mediante sus back ends verificados, y cada back end tiene que demostrar que conserva la semántica del programa original. Como el lenguaje de superficie no tiene actualmente una semántica definida, se confía en la compilación que hace el front end del código Rattle a MIR. 

El propio compilador se [arranca directamente desde AnTT](../../rattle/README.md#bootstrapping). Consulta [el modelo de amenazas](../../rattle/docs/THREAT_MODEL.md) para más detalles.

## Demostraciones

### Rattle

- [Un compilador verificado](../../rattle/examples/exprc/README.md) de un pequeño lenguaje de expresiones a ejecutables x86. Su especificación es solo un intérprete y su teorema ocupa una línea: cuando Linux carga y ejecuta los bytes que emite, imprimen lo que devuelve el intérprete.
- [Un zlib verificado](../../rattle/examples/zlib/README.md) que descomprime archivos completos a una velocidad de 1,5 veces la de libdeflate, la biblioteca no verificada más rápida en nuestro benchmark preliminar. Tres implementaciones cumplen la misma especificación de 500 líneas, y hasta el ensamblador AVX-512 en línea está demostrado.
- [Un trazador de rayos verificado](../../rattle/examples/ray_tracer/README.md), demostrado desde la física sobre los números reales hasta la coma flotante, SIMD e hilos. Se demuestra que su especificación converge a la ecuación de renderizado, y la implementación compite con trazadores de rayos industriales en millones de formas (preliminar).

### AnTT

- [Casi toda la Mathlib de Lean](../../antt/mathlib/README.md), como biblioteca de AnTT: más de 230 000 teoremas, traducidos y comprobados.
- [Una prueba ya existente en Lean de la hipótesis de Riemann generalizada](../../antt/mathlib/README.md), basada en la prueba de Levent Alpöge con Claude, traducida a 1,4 GB de términos de prueba de AnTT y comprobada. El mismo verificador que comprueba tus programas Rattle escala a las matemáticas de investigación. Ten en cuenta que esta prueba aún no ha pasado revisión por pares.

### El modelo formal del procesador x86

- [Linux arranca sobre el modelo](../../x86-model/x86-examples/README.md), desde el reinicio hasta una shell en cuatro procesadores. También puede arrancar un segundo Linux dentro de una máquina virtual. El modelo es ejecutable (en Lean) y lo bastante completo para ejecutar un núcleo real.
- [Aplicaciones de usuario completas](../../x86-model/x86-examples/README.md) funcionan, como GCC, Python, Java con su JIT, nginx y Doom. Incluso Lean se ejecuta sobre el modelo, donde comprueba una prueba sobre el modelo mientras corre sobre el modelo.
- [Un compilador verificado de un pequeño lenguaje de expresiones en Lean](../../x86-model/x86-demo/README.md), el equivalente del de Rattle, muestra cómo demostrar programas contra el modelo.

## Cómo empezar

- Para escribir programas Rattle, [compila el compilador](../../rattle/README.md#building-from-source) y lee [la guía](../../rattle/docs/GUIDE.md).
- Para aprender AnTT, lee [la introducción](../../antt/docs/primer.md).
- Para trabajar con un modelo de IA, dale [las skills](../../skills). Siguen el formato Agent Skills, así que puedes copiarlas a la carpeta de skills de tu herramienta.
- Para ejecutar binarios en el modelo de procesador x86, sigue [sus instrucciones de compilación](../../x86-model/README.md#building) y mira [las aplicaciones de demostración](../../x86-model/x86-examples/README.md).

## Consideraciones de seguridad

[El modelo de amenazas](../../rattle/docs/THREAT_MODEL.md) enumera la base de confianza y lista los agujeros conocidos. [El README de AnTT](../../antt/README.md#trusted-base) describe la base de confianza del verificador de pruebas.

- AnTT y Rattle tienen agujeros conocidos, y puede haber más. Por favor, no uses ninguno de los dos en producción.
- El arranque de la cadena de herramientas de Rattle depende de AnTT, que hoy no está verificado y que a su vez usa la cadena de herramientas de Rust. Los teoremas sobre el compilador de Rattle no se trasladan estrictamente al ejecutable `rattle`, ya que enlaza estáticamente AnTT y musl.
- Nuestras pruebas terminan en un modelo de x86 y Linux cuya coincidencia con los reales se comprueba con tests, no se demuestra. Hace supuestos sobre su entorno, y nada los comprueba en tiempo de ejecución. Por ejemplo, supone que el procesador y el núcleo no tienen errores, que no hay ningún depurador conectado y que nadie (ni el propio programa) escribe en su memoria a través de `/proc`. Consulta [el resumen del modelo de amenazas](../../rattle/docs/THREAT_MODEL.md#the-machine) y las listas completas de supuestos sobre [Linux](../../x86-model/x86-user/docs/CLAIM.md) y [el procesador](../../x86-model/x86/docs/CLAIM.md).
- Una comprobación no protege contra archivos de compilación hostiles ni cachés falsificadas. No compartas la caché de AnTT ni la de Bazel con personas o tareas en las que no confíes.
- Rattle no garantiza nada sobre un programa compilado sin pruebas.
- Los scripts de las carpetas `tools` y `tests` son solo para entradas de confianza.

## Preguntas abiertas

- **Efectos**: Los contratos pueden decir qué llamadas al sistema hace una función y si puede entrar en pánico o no terminar, pero cada afirmación tiene su propio mecanismo. ¿Podemos unificarlos con un sistema de efectos en el lenguaje de superficie?
- **Legibilidad de los contratos**: ¿Cómo hacemos los contratos legibles para personas que no conocen AnTT? ¿Y cómo diseñamos el «pozo del éxito» para adoptar métodos formales?
- **Demostrar la ausencia de abortos ante desbordamientos de pila y montículo**: La semántica de Rattle modela esos desbordamientos, pero hoy no ofrece un mecanismo para descartarlos. ¿Cómo deberían aparecer los límites de recursos en los contratos y pasarse al back end optimizador?
- **Demostrar vivacidad y tiempo constante**: Podemos demostrar la terminación, pero no la vivacidad ni propiedades de seguridad sobre tiempos o canales laterales.
- **Demostrar la FFI**: Las llamadas a C toman su contrato declarado como axioma, y ningún teorema cubre el ejecutable resultante. ¿Hay una forma sencilla de componer teoremas entre lenguajes?
- **Rattle para desarrollar núcleos**: Rattle es ideal para desarrollar núcleos de alta garantía, pero necesita un destino freestanding, un modelo del hardware y fragmentos en ensamblador que no siguen la convención de llamadas.
- **Más destinos**: ¿Cómo deberían demostrarse los crates de biblioteca en varias arquitecturas y sistemas operativos? Hoy solo admitimos Linux x86-64 sin glibc.
- **Escalar la verificación**: Rattle verifica hoy un solo proceso Linux en espacio de usuario. ¿Cómo puede escalar a teoremas sobre grandes sistemas distribuidos?
- **Adopción gradual**: ¿Cómo facilitamos adoptar Rattle poco a poco dentro de un grafo de crates Rust existente y desde otros ecosistemas, como JavaScript, la JVM y .NET?
- **Cadena de herramientas y gestión de paquetes**: Rattle supone hoy un esquema de monorepositorio gobernado por Bazel y no ofrece ningún registro de paquetes.

## Agradecimientos

Rattle se apoya en décadas de trabajo de la comunidad de lenguajes de programación. Debemos sobre todo a:

- **Rust**: La sintaxis, el sistema de tipos, el MIR y la biblioteca estándar de Rattle siguen los de Rust, y nuestro comprobador de préstamos sigue a Polonius. Nuestro diseño de pinning viene de los artículos de withoutboats, en especial Pinned Places (withoutboats, 2024).
- **RustBelt y sus sucesores**: Nuestra lógica de programas se basa en Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) y su continuación (Gäher et al., OOPSLA 2026), y Nola (Matsushita et al., PLDI 2025).
- **Semántica**: La semántica de MIR se inspira en MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) y VIP (Lepigre et al., POPL 2022).
- **Terminación y ausencia de interbloqueos**: Seguimos Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) y Ghost Signals (Reinhard et al., CAV 2021).
- **Compilación verificada**: Las pruebas de nuestro back end siguen los artículos sobre CompCert (Leroy, CACM 2009) y Concurrent CompCert (Cuellar et al., Princeton TR 2020), junto con Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Compiladores y runtimes**: Tomamos de Swift el enfoque de los genéricos, de LLVM muchas optimizaciones, de Zig el diseño orientado a datos del compilador y de Mimalloc el diseño del asignador (Leijen et al., APLAS 2019).
- **Teoría de tipos**: AnTT implementa la teoría de tipos cúbica cartesiana (Angiuli et al., MSCS 2021) con tipos inductivos superiores (Cavallo et al., POPL 2019). Se inspira en cooltt, redtt, Agda y en cctt y smalltt de András Kovács, y sus bibliotecas siguen a Lean y Mathlib.
- **Modelado de procesador y memoria**: Implementamos una semántica operacional no determinista estándar que describe los procesadores x86. La semántica de las instrucciones se basa en los manuales de Intel y AMD y en la síntesis de datos experimentales observados, de forma similar a Stratified Synthesis (Heule et al., PLDI 2016). Implementamos un modelo de memoria x86-TSO (Sewell et al., CACM 2010).

Consulta las listas completas en [los trabajos relacionados de Rattle](../../rattle/RELATED_WORK.md), [las fuentes de AnTT](../../antt/docs/sources.md) y [los avisos](../../NOTICE).

## Gracias

Gracias a [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) y [Latchkey](https://latchkey.dev) por apoyar a Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Licencia

Copyright 2026 Anthropic PBC

El código está bajo la [licencia Apache 2.0](../../LICENSE), salvo donde el `NOTICE` o el archivo de licencia de una carpeta diga otra cosa. [`NOTICE`](../../NOTICE) enumera los avisos sobre el trabajo de terceros.
