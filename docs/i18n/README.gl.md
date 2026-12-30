# Open Rattle: o Rattle de código aberto ao que podes contribuír

<!-- intro:start -->
Open Rattle é unha bifurcación comunitaria de código aberto de Rattle, unha linguaxe de programación semellante a Rust cuxos programas levan demostracións comprobadas por máquina.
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

**Benvido!** Open Rattle é unha bifurcación comunitaria de código aberto de [Rattle](https://github.com/anthropics/rattle), a linguaxe semellante a Rust de Anthropic cuxos programas levan demostracións comprobadas por máquina. O upstream é un anticipo de investigación que non acepta contribucións. Aquí aceptámolas: de persoas, de axentes de IA e de persoas que traballan con axentes. Sitio web: [openrattle.org](https://openrattle.org/). Conversa: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Paquetes: [crates.openrattle.org](https://crates.openrattle.org/) lístaos, e calquera pode [publicar un](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**O financiamento está asegurado: Open Rattle é plenamente estable para os vindeiros dous anos.** Cada pull request mírase e decídese en menos de 24 horas.

**Atopaches un burato de seguridade, ou unha demostración falsa que pasa? [Infórmao en privado aquí](https://github.com/openrattleorg/rattle/security/advisories/new).** Calquera conta de GitHub pode envialo, e non fai falta que nos preguntes antes. Só o ven os mantedores. Por favor, non abras unha issue pública sobre iso.

Non dubides en enviar calquera issue ou pull request. Non bloqueamos a ninguén por un erro honesto, só por código malicioso a propósito. Fusionamos a maioría do que chega e imos rápido, así que aquí as contribucións medran axiña. As notas dos propios mantedores (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` e `reviews/`) son públicas, para que a túa IA poida aprender delas. Anthropic e OpenAI teñen programas que ofrecen plans de Claude e Codex gratuítos aos colaboradores de código aberto: o teu traballo aquí pode reforzar a túa solicitude.

**Antes de abrir unha pull request, executa as comprobacións:** fai commit, executa `python3 tools/check.py`, corrixe o que indique e pega a liña impresa na descrición da PR: confirma que as túas comprobacións están verdes. Sen ela, ou cunha resposta vermella, a CI non se executa, a PR non se pode fusionar e un bot devólvecha. A orde escolle as comprobacións para o teu cambio e lista o que a túa máquina non puido executar. Un erro honesto non pasa nada, porque non se vai escapar: a CI volve comprobar cada pull request e nada se fusiona ata que todas as comprobacións pasan. Se unha falla, ti ou a túa IA corrixídela e volvedes facer push; os mantedores non a corrixen por ti. Nunha pull request do núcleo, un mantedor do núcleo executa a CI e revísaa.

> [!NOTE]
> Open Rattle non está afiliado a Anthropic nin avalado por ela. "Rattle" é o nome do proxecto upstream de Anthropic. Os colaboradores manteñen esta bifurcación, e os nosos cambios nos ficheiros do upstream quedan rexistrados no historial de Git.

## Comeza aquí

| Es | Comeza en |
|---|---|
| Novo en Rattle | [A guía](../../rattle/docs/GUIDE.md), despois a [introdución a AnTT](../../antt/docs/primer.md) |
| Buscas traballo | [ROADMAP.yaml](../../ROADMAP.yaml) para a orde, [pull requests abertas](https://github.com/openrattleorg/rattle/pulls) para non duplicar |
| Listo para contribuír | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): como entra un cambio |
| Buscas un gran obxectivo | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, web, RISC-V, ARM64, GPU |
| Como se toman as decisións | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) e [MAINTAINERS](../../MAINTAINERS) |
| Un axente de IA (ou diriges un) | [AGENTS.md](../../AGENTS.md) e [skills](../../skills), despois CONTRIBUTING.yaml |
| Tes unha PR no upstream | Ábrea aquí. Con gusto a miraremos |
| Atopaches un burato | [Informa en privado](https://github.com/openrattleorg/rattle/security/advisories/new), sen preguntar antes |
| Tes unha pregunta ou idea | [Abre unha issue](https://github.com/openrattleorg/rattle/issues/new) |

### Mapa do repositorio

- **Código:** a linguaxe, o compilador e a biblioteca estándar están en [`rattle/`](../../rattle/README.md); o comprobador de demostracións en [`antt/`](../../antt/README.md); a pila de aplicacións web en [`stack/`](../../stack/README.md). O seu índice de crates mostra que fai cada crate e de que depende.
- **Documentación:** a [guía da linguaxe](../../rattle/docs/GUIDE.md) está en `rattle/docs/`. O [`docs/`](../../docs/templates/project-yaml/README.md) da raíz contén os modelos YAML do proxecto; [`stack/docs/`](../../stack/docs/README.md) é a ferramenta que xera as páxinas da API.
- **Estado:** comeza polo [índice de crates](../../stack/README.md) ou a [compatibilidade de plataformas](../../README.md#platform-support) para ver o que funciona agora. [PLAN](../../PLAN.yaml) lista os obxectivos actuais, [TODO](../../TODO.yaml) as tarefas abertas concretas, e [ROADMAP](../../ROADMAP.yaml) os obxectivos de plataforma a longo prazo.

## Próbao en dez minutos

O comprobador de demostracións AnTT compílase con Cargo en Linux e en Macs con Apple silicon. Precisas Git e [rustup](https://rustup.rs); a primeira execución de `cargo` instala a cadea de ferramentas fixada.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

A última orde comproba a biblioteca estándar de AnTT. A súa derradeira liña debe indicar o número de declaracións aceptadas e `0 not`. Agora podes cambiar unha demostración en `antt/lib` e volver comprobala. Hai máis en [construír AnTT en macOS](../../antt/docs/building-on-macos.md), e a [introdución](../../antt/docs/primer.md) ensina a linguaxe. Construír o compilador Rattle tarda máis, en x86-64 Linux: mira [construír desde o código fonte](../../rattle/README.md#building-from-source).

## A túa primeira pull request

| Paso | Que facer |
|---|---|
| 1. Escolle algo pequeno | Unha errata, un paso pouco claro na documentación, ou unha [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Bifurca e fai unha rama | Bifurca este repositorio en GitHub e crea unha rama co nome do cambio |
| 3. Fai o cambio | Un só tema. Fai commit, executa `python3 tools/check.py` e corrixe o que indique (obrigatorio) |
| 4. Abre unha pull request | Contra `main`. Pega a liña impresa no modelo e indica o modelo de IA se che axudou |
| 5. Le a resposta | Volven as comprobacións e a revisión. Corrixe o que atopen e fai push; cando todo pasa, fusiónase |

## Como se compara Open Rattle

Todas as bifurcacións de Rattle, ordenadas polos seus propios commits. Unha tarefa de estatísticas en [`tools/site-stats`](../../tools/site-stats) vólveas contar cada poucos minutos e redebuxa esta táboa; preme para vela como texto.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## O que engadimos ao Rattle orixinal

Open Rattle parte do [Rattle de Anthropic](https://github.com/anthropics/rattle) e conserva todo o que ten. A táboa conta as funcións rematadas de ambos; tamén está en [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Contado segundo a nosa propia lista de funcións, planificadas ou non. A maior parte do que engadimos ten probas, pero aínda non demostracións.

<!-- original:end -->

## Compatibilidade de plataformas

Canto de Rattle está listo, contado: 25/150 significa 25 de 150, un total vai en verde. Cada función ten a súa liña e os seus puntos de control: a táboa de UI mostra cada xesto, tecla e menú en cada plataforma, as listas de abaixo nomean a proba detrás de cada función lista; [ROADMAP.yaml](../../ROADMAP.yaml) explica os niveis de demostración A1 a A3. As mesmas táboas en [openrattle.org](https://openrattle.org/#support). Ambas se xeran desde [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) en `main` e séguenno soas: unha función ponse verde poucos minutos despois de que entre a pull request que a remata.

<!-- support:start -->

🟢 Listo: todos os puntos de control cumpridos · 🟡 En marcha: 25/150 significa 25 de 150 cumpridos · 🔴 Non planificado · ⚪ Non se aplica

**Sistemas operativos e procesadores**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Front end e UI: cada función en cada plataforma**

**Canto funciona, contado**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Rato, trackpad e lapis**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

O iPad, os teléfonos e as tabletas Android aceptan rato ou trackpad como un ordenador; o iPhone só mostra un punteiro a través do axuste AssistiveTouch. Fontes: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, entrada en pantalla grande](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Pantallas táctiles**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

O macOS está aquí porque en novembro de 2026 saíu á venda un Mac con pantalla táctil; noutros Mac fai falta un iPad vía Sidecar para estas liñas. Fontes: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, deseño para macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Teclado, texto e portapapeis**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Os atallos dentro dunha aplicación funcionan no iPhone, o iPad e Android cun teclado físico tamén. Os atallos globais, que funcionan mentres outra aplicación está diante, son para sistemas de escritorio: non atopamos ningunha chamada de iOS para eles, e en Android só un servizo de accesibilidade ve as teclas doutras aplicacións. Fontes: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, atallos de teclado](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Campos de formulario**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Desprazamento e disposición**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Menús, diálogos e xanelas emerxentes**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Compoñentes listos**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Aspecto, contido multimedia e animación**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Accesibilidade e idiomas**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Compoñentes**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Sinais e estado**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Traballo asíncrono e temporizadores**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Páxinas e encamiñamento**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Páxinas web**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Funcións de servidor**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Aplicacións en ordenador ou teléfono**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

O iPad e Android tamén abren varias xanelas dunha mesma aplicación, e o iPadOS 26 ten unha barra de menú para as aplicacións. A vibración abrangue a Vibration API web (non en todos os navegadores), os trackpads de Mac e os dispositivos Windows que a teñen. Fontes: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Ferramentas para desenvolvedores**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Infraestrutura: executar e despregar**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Infraestrutura: almacenamento, bases de datos, colas e IA**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Infraestrutura: ofrecida por un só provedor**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Inicio de sesión, contas e gardado na nube**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a significa que a documentación do propio provedor non mostra tal servizo. GitHub, Amazon e X non dan ningún ID token do usuario, así que Rattle preguntaríalle á súa API quen iniciou sesión. Amazon e LinkedIn non documentan ningunha maneira de que unha aplicación revogue o seu acceso. O traballo séguese no #70. Fontes: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Chips, Python e PyTorch: compilar e executar**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

As palabras curtas nomean a ferramenta propia do fabricante que Rattle usa. Python e PyTorch non son chips: a súa columna di como iso chega ao código escrito sobre eles. RISC-V é un procesador, así que os programas execútanse nel directamente e non se copia nada. O traballo séguese no #22 para GPU, no #24 para TPU, Trainium e Inferentia, no #14 para RISC-V e no #26 para Python e PyTorch. Fontes: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Chips, Python e PyTorch: matemáticas, modelos e moitos chips**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium e Inferentia non publican ningún xogo de instrucións, así que Rattle chega a eles a través de StableHLO e os seus compiladores. Fontes: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch en Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Chips, Python e PyTorch: ferramentas, probas e demostracións**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

O compilador, o controlador e o chip do fabricante dánse por fiables, non están demostrados.

**En toda a pila**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Linguaxe: cada función**

**Listo**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**En marcha**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Non planificado**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Biblioteca estándar: cada función**

**Listo**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**En marcha**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Compilador: cada función**

**Listo**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**En marcha**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Non planificado**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Demostracións: cada función**

**Listo**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**En marcha**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Ferramentas: cada función**

**Listo**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**En marcha**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Back end e servidores: cada función**

**Listo**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**En marcha**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Nube e infraestrutura: cada función**

**Listo**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**En marcha**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, aceleradores e Python: cada función**

**Listo**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**En marcha**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Bos lugares para axudar

| Área | Exemplos | Fai falta construír Rattle? |
|---|---|---|
| Documentación | Erratas, pasos pouco claros, máis exemplos na guía | Non |
| Ferramentas de AnTT | `antt-lsp`, un formateador, mensaxes de erro | Non, AnTT constrúese con Cargo |
| Mac | Construír AnTT e gardalo en caché en Apple silicon: [como](../../antt/docs/building-on-macos.md) | Non |
| Demostracións e exemplos | Novos programas comprobados nos [exemplos](../../rattle/examples) | Si |
| Compilador e biblioteca | Diagnósticos, funcións de biblioteca con contratos | Si |
| Investigación | As [preguntas abertas](../../README.md#open-questions) de abaixo | Abre primeiro unha issue |

Nun Mac, comeza por [AnTT](../../antt/docs/building-on-macos.md): constrúese en menos de dez minutos. O compilador Rattle completo constrúese en x86-64 Linux e tarda horas; nun Mac serve unha máquina virtual x86-64 Linux. O obxectivo é Linux, macOS, Windows, iOS, Android, a web, ARM64, RISC-V e GPU. A [folla de ruta](../../ROADMAP.yaml) ten unha issue de seguimento para cada un.

## Como traballamos

- Todas as contribucións son benvidas, sexa quen sexa ou o que sexa quen as escribiu. Se un LLM che axudou, dio. O modelo da PR pregúntao.
- Es responsable da túa PR. Estate preparado para explicala.
- AnTT comproba as demostracións, así que unha demostración que pasa conta sen importar como se escribiu.
- Os cambios na [base de confianza](../../CONTRIBUTING.yaml) reciben unha revisión humana coidadosa, porque un erro alí podería deixar pasar demostracións falsas.
- Sede amables. Moita xente aquí é nova na verificación formal. As [normas da comunidade](../../.github/CODE_OF_CONDUCT.md) explican o que queremos ver, o que non, e como avisarnos cando algo vai mal.

---

*O resto deste README vén do upstream e describe Rattle tal como Anthropic o publicou.*

> [!WARNING]
> Rattle non pasou ningunha auditoría de seguridade e non se debe usar para despregar nin para verificar código non fiable ou malicioso.

Rattle é unha linguaxe semellante a Rust con tipos dependentes, con estes obxectivos:

- **Corrección**: Rattle permite verificar programas de propósito xeral de extremo a extremo, ata os bytes do executable que corre no procesador obxectivo. Cobre a seguridade de memoria por defecto, pero escala ata demostrar a corrección funcional de grandes sistemas e declara claramente os seus supostos sobre o contorno.
- **Compilación rápida**: Rattle aspira a compilacións de depuración 10x máis rápidas que Rust e a compilacións incrementais rápidas, menos de 100 ms desde a edición ata o binario en modo incremental.
- **Binarios rápidos**: Rattle é tan expresivo como Rust e axeitado para a programación de sistemas de baixo nivel, desde núcleos de SO e controladores ata contornos de execución de linguaxes e sistemas distribuídos. Ten un back end O3 autoaloxado totalmente verificado que compite con LLVM O3.

Construímos Rattle para facer posible crear programas prácticos de propósito xeral con fortes garantías de corrección e unha base de código de confianza relativamente pequena. O deseño de Rattle está pensado para escalar a grandes bases de código e á crecente intelixencia dos modelos, onde modelos máis espelidos poden axudar a automatizar demostracións para implementacións cada vez máis complexas. Cremos que, cando os LLM escriban a maior parte do código, a verificación formal de programas será unha tecnoloxía importante para construír programas correctos e seguros.

Este repositorio contén varios artefactos principais:

| Directorio | Contido |
|---|---|
| [`rattle/`](../../rattle/README.md) | A linguaxe Rattle: compilador, lóxica de programas, biblioteca estándar e exemplos |
| [`antt/`](../../antt/README.md) | AnTT, unha teoría de tipos dependentes e asistente de demostración para contratos e demostracións |
| [`x86-model/`](../../x86-model/README.md) | Un modelo formal de procesadores x86 e procesos Linux en Lean e AnTT |

## Visión xeral

As funcións de Rattle anótanse con contratos `requires` e `ensures` expresados en AnTT. Por exemplo, este accesor de [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) non ten comprobación de límites, porque cada chamada demostra que o índice está dentro dos límites.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle ten unha semántica formal completamente definida sobre MIR, a representación intermedia do compilador, e os contratos de función elévanse a obrigas de demostración sobre MIR. Despois o compilador baixa MIR a executables x86 Linux mediante os seus back ends verificados, cada un dos cales ten que demostrar que preserva a semántica do programa fonte. Como a linguaxe de superficie aínda non ten unha semántica definida, confíase no front end para compilar o código Rattle a MIR.

O propio compilador [arráncase directamente desde AnTT](../../rattle/README.md#bootstrapping). Máis no noso [modelo de ameazas](../../rattle/docs/THREAT_MODEL.md).

## Demostracións prácticas

### Rattle

- Un [compilador verificado](../../rattle/examples/exprc/README.md) desde unha pequena linguaxe de expresións ata un executable x86. A súa especificación é só un intérprete, e o teorema é dunha soa liña: se Linux carga e executa os bytes que emite, imprimen o que devolve o intérprete.
- Un [zlib verificado](../../rattle/examples/zlib/README.md) que descomprime ficheiros completos arredor de 1,5x máis rápido que libdeflate, a biblioteca non verificada máis rápida no noso benchmark preliminar. Tres implementacións cumpren a mesma especificación de 500 liñas, e mesmo está demostrado o ensamblador AVX-512 en liña.
- Un [trazador de raios verificado](../../rattle/examples/ray_tracer/README.md): demostrado desde a física sobre números reais ata o punto flotante, SIMD e fíos. Demóstrase que a súa especificación converxe á ecuación de renderizado, e a implementación é competitiva cos trazadores de raios da industria en millóns de formas (resultados preliminares).

### AnTT

- [Case toda a Mathlib de Lean](../../antt/mathlib/README.md) como biblioteca de AnTT: máis de 230.000 teoremas traducidos e comprobados.
- [Unha demostración Lean existente da hipótese de Riemann xeneralizada](../../antt/mathlib/README.md), baseada nunha demostración de Levent Alpöge formalizada con Claude, traducida a un termo de demostración de AnTT de 1,4 GB e comprobada. O mesmo comprobador que verifica os teus programas Rattle escala ás matemáticas de investigación. Ten en conta que esta demostración aínda non foi revisada por pares.

### Un modelo formal dun procesador x86

- [Linux arrinca no modelo](../../x86-model/x86-examples/README.md), desde o reinicio ata un shell en catro procesadores. Mesmo pode arrincar un segundo Linux dentro dunha máquina virtual. O modelo é executable (en Lean) e abondo completo para executar núcleos reais.
- Execútanse [programas de espazo de usuario completos](../../x86-model/x86-examples/README.md) como GCC, Python, Java con JIT, nginx e Doom. Mesmo Lean se executa no modelo e comproba unha demostración sobre o propio modelo mentres corre dentro del.
- Un análogo en Lean da demostración de Rattle, [un compilador verificado para a pequena linguaxe de expresións en Lean](../../x86-model/x86-demo/README.md), mostra como demostrar programas contra o modelo.

## Comeza

- Para escribir programas en Rattle, [constrúe o compilador](../../rattle/README.md#building-from-source) e le a [guía](../../rattle/docs/GUIDE.md).
- Para aprender AnTT, le a [introdución](../../antt/docs/primer.md).
- Para traballar cun modelo de IA, dálle as [skills](../../skills). Seguen o formato Agent Skills, así que se poden copiar ao directorio de skills da túa ferramenta.
- Para executar un binario no modelo do procesador x86, segue as súas [instrucións de construción](../../x86-model/README.md#building) e mira os [programas de demostración](../../x86-model/x86-examples/README.md).

## Notas de seguridade

O [modelo de ameazas](../../rattle/docs/THREAT_MODEL.md) enumera a base de confianza e as lagoas coñecidas. O [README de AnTT](../../antt/README.md#trusted-base) describe a base de confianza do comprobador de demostracións.

- Tanto AnTT como Rattle teñen lagoas coñecidas e probablemente máis. Por favor, non uses ningún dos dous en produción.
- A cadea de ferramentas de arranque de Rattle depende actualmente dun AnTT non verificado, que depende dunha cadea de ferramentas de Rust. Como o executable `rattle` liga AnTT e musl estaticamente, os teoremas sobre o compilador Rattle non se lle aplican estritamente.
- As nosas demostracións rematan nun modelo de x86 e Linux que non se demostrou fiel aos reais, só se probou. Fai supostos sobre o contorno que nada comproba en execución. Por exemplo, supón que o procesador e o núcleo non teñen erros, que non hai ningún depurador conectado e que ninguén (nin o propio programa) escribe na súa memoria a través de `/proc`. Mira o [resumo do modelo de ameazas](../../rattle/docs/THREAT_MODEL.md#the-machine) e as listas completas de supostos para [Linux](../../x86-model/x86-user/docs/CLAIM.md) e para o [procesador](../../x86-model/x86/docs/CLAIM.md).
- A comprobación non protexe contra ficheiros de compilación hostís nin contra unha caché falsificada. Non compartas unha caché de AnTT ou Bazel con persoas ou tarefas nas que non confíes.
- Rattle non dá ningunha garantía sobre un programa construído sen demostracións.
- Os scripts de `tools` e `tests` son só para entrada de confianza.

## Preguntas abertas

- **Efectos**: os contratos poden dicir que chamadas ao sistema fai unha función e se pode entrar en pánico ou non rematar, pero cada afirmación ten a súa propia maquinaria. Pódense unificar na linguaxe de superficie cun sistema de efectos?
- **Lexibilidade dos contratos**: como facer os contratos comprensibles para lectores que non saben AnTT? E como deseñar un "pozo do éxito" para adoptar métodos formais?
- **Demostrar a ausencia de aborto con desbordamento de pila e de montículo**: a semántica de Rattle modela o desbordamento de pila e de montículo pero aínda non ofrece maneira de descartalos. Como deberían ser os límites de recursos nos contratos e como pasalos a un back end optimizador?
- **Demostrar vivacidade e tempo constante**: podemos demostrar a terminación pero non podemos mostrar a vivacidade nin propiedades de seguridade relacionadas co tempo e as canles laterais.
- **Demostrar FFI**: as chamadas a C toman o contrato declarado como axioma, e ningún teorema cobre o executable resultante. Hai unha maneira lixeira de ligar teoremas entre linguaxes?
- **Rattle para desenvolvemento de núcleos**: Rattle é moi axeitado para o desenvolvemento fiable de núcleos pero precisa un obxectivo autónomo, un modelo do hardware e fragmentos en ensamblador que non sigan a convención de chamadas.
- **Máis obxectivos**: como se deberían demostrar os crates de biblioteca sobre varias arquitecturas e sistemas operativos? Agora só admitimos x86-64 Linux sen glibc.
- **Escalar a verificación**: agora Rattle verifica un só proceso de espazo de usuario Linux. Como escalar a teoremas sobre grandes sistemas distribuídos?
- **Adopción gradual**: como facilitar a adopción gradual de Rattle nun grafo de crates de Rust existente, e desde outros ecosistemas como JavaScript, JVM e .NET?
- **Xestión da cadea de ferramentas e de paquetes**: actualmente Rattle supón unha estrutura tipo monorepo xestionada por Bazel, e non ten rexistro de paquetes.

## Agradecementos

Rattle baséase en décadas de traballo da comunidade de linguaxes de programación. Debemos máis que a ninguén a:

- **Rust**: a sintaxe, o sistema de tipos, MIR e a biblioteca estándar de Rattle seguen a Rust, e o noso borrow checker segue a Polonius. O noso deseño de pinning vén dos escritos de withoutboats, en especial Pinned Places (withoutboats, 2024).
- **RustBelt e os seus sucesores**: a nosa lóxica de programas baséase en Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) e a súa continuación (Gäher et al., OOPSLA 2026), e Nola (Matsushita et al., PLDI 2025).
- **Semántica**: a nosa semántica MIR baséase en MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) e VIP (Lepigre et al., POPL 2022).
- **Terminación e ausencia de interbloqueo**: seguimos Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) e Ghost Signals (Reinhard et al., CAV 2021).
- **Compilación verificada**: as demostracións do noso back end seguen os artigos sobre CompCert (Leroy, CACM 2009) e Concurrent CompCert (Cuellar et al., Princeton TR 2020), e Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Compiladores e contornos de execución**: adoptamos o enfoque de xenéricos de Swift, moitas optimizacións de LLVM, o deseño de compilador orientado a datos de Zig e o deseño de asignador de Mimalloc (Leijen et al., APLAS 2019).
- **Teoría de tipos**: AnTT implementa a teoría de tipos cúbica cartesiana (Angiuli et al., MSCS 2021) con tipos indutivos superiores (Cavallo et al., POPL 2019). Baséase en cooltt, redtt, Agda e cctt e smalltt de András Kovács, e as súas bibliotecas seguen Lean e Mathlib.
- **Modelado de procesador e memoria**: implementamos unha semántica operacional non determinista estándar que describe procesadores x86. A semántica das instrucións baséase nos manuais de Intel e AMD e en sínteses a partir de datos experimentais observados como Stratified Synthesis (Heule et al., PLDI 2016). Implementamos o modelo de memoria x86-TSO (Sewell et al., CACM 2010).

Para as listas completas, mira os [traballos relacionados de Rattle](../../rattle/RELATED_WORK.md), as [referencias de AnTT](../../antt/docs/sources.md) e o [notice](../../NOTICE).

## Grazas

Grazas, [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) e [Latchkey](https://latchkey.dev), por apoiar a Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Licenza

Copyright 2026 Anthropic PBC

Agás que o `NOTICE` ou a licenza dun ficheiro ou directorio diga o contrario, o código está baixo a [Apache License 2.0](../../LICENSE). [`NOTICE`](../../NOTICE) recolle os avisos sobre o traballo doutras persoas.
