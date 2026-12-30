# Open Rattle: un Rattle open source al qual podètz contribuir

<!-- intro:start -->
Open Rattle es lo fork comunitari open source de Rattle, lo lengatge de programacion semblable a Rust que sos programas pòrtan de pròvas verificadas per la maquina.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Sosteneires:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Venètz sosteneire →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Benvengut!** Open Rattle es lo fork comunitari open source de [Rattle](https://github.com/anthropics/rattle), lo lengatge d'Anthropic semblable a Rust que sos programas pòrtan de pròvas verificadas per la maquina. Lo projècte original es una ulhada de recèrca qu'accèpta pas de contribucions. Aquí las acceptam: d'umans, d'agents d'IA, e de monde que trabalhan amb d'agents. Site: [openrattle.org](https://openrattle.org/). Chat: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Paquets: listats sus [crates.openrattle.org](https://crates.openrattle.org/), e tot lo monde pòt [ne publicar un](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Finançament assegurat: Open Rattle es complètament durable pels dos ans que venon.** Cada pull request es relegida e decidida en 24 oras.

**Avètz trobat un trauc de seguretat, o una pròva falsa que passa? [Senhalatz-lo en privat aquí](https://github.com/openrattleorg/rattle/security/advisories/new).** Quin compte GitHub que siá pòt ne mandar un, e avètz pas besonh de demandar primièr. Sols los mantenedors o pòdon veire. Dobrissètz pas de fichièra publica per aquò, se vos plai.

Mandatz quin problèma o pull request que siá sens paur. Blocam jamai degun per una error onèsta, sonque pel còdi malvolent volontari. Fusionam la màger part de çò qu'arriba e avançam lèu, alara las contribucions aquí s'acumulan lèu. Los registres dels mantenedors (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` e `reviews/`) son publics, per que vòstra IA ne pòsca aprene. Anthropic e OpenAI menan de programas que donan als contributors open source d'abonaments Claude e Codex gratuits: vòstre trabalh aquí pòt sosténer vòstra candidatura.

**Passatz las verificacions abans de dobrir una pull request:** fasètz un commit, executatz `python3 tools/check.py`, corregissètz çò que senhala, e pegatz la linha qu'afica dins la descripcion de la PR: pròva que vòstras verificacions son verdas. Sens ela, o amb un resultat ancian, cap de CI s'executa pas, la PR pòt pas èsser fusionada e un robòt vos la renvia. La comanda causís las verificacions per vòstre cambiament e lista çò que vòstra maquina poguèt pas executar. Las errors onèstas son pas un problèma perque pòdon pas passar: la CI torna verificar cada pull request, e res es pas fusionat tant que totas passan pas. Se una fracassa, vos o vòstra IA la corregissètz e tornatz far un push; los mantenedors la corregisson pas per vos. Las pull requests grandas son examinadas pels mantenedors principals a l'entorn de la CI.

> [!NOTE]
> Open Rattle es pas afiliat a Anthropic ni aprovat per ela. "Rattle" es lo nom del projècte original d'Anthropic. Aqueste fork garda sos pròpris contributors, e nòstres cambiaments als fichièrs originals son registrats dins l'istòria Git.

## Començatz aquí

| Vos sètz | Anatz a |
|---|---|
| Novèl en Rattle | [La guida](../../rattle/docs/GUIDE.md), puèi [lo tutorial AnTT](../../antt/docs/primer.md) |
| A la recèrca de trabalh | [ROADMAP.yaml](../../ROADMAP.yaml) per l'òrdre, [pull requests dobèrtas](https://github.com/openrattleorg/rattle/pulls) per evitar de far doble |
| Prèst a contribuir | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): cossí los cambiaments intran |
| A la recèrca de grandas cibles | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, web, RISC-V, ARM64, GPUs |
| Cossí se prenon las decisions | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) e [MAINTAINERS](../../MAINTAINERS) |
| Un agent d'IA (o ne mandar un) | [AGENTS.md](../../AGENTS.md) e [skills](../../skills), puèi CONTRIBUTING.yaml |
| Avètz una PR al projècte original | Dobrissètz-la aquí. La volèm veire |
| Avètz trobat un trauc | [Senhalatz-lo en privat](https://github.com/openrattleorg/rattle/security/advisories/new), demandetz pas primièr |
| Avètz una question o una idèa | [Dobrissètz una fichièra](https://github.com/openrattleorg/rattle/issues/new) |

### Mapa del depaus

- **Còdi:** lo lengatge, lo compilador e las bibliotècas centralas dins [`rattle/`](../../rattle/README.md); lo verificador de pròvas dins [`antt/`](../../antt/README.md); la pila d'aplicacions web dins [`stack/`](../../stack/README.md). Son indèx de crates mòstra çò que fa cada crate e de qué depend.
- **Documentacion:** la [guida del lengatge](../../rattle/docs/GUIDE.md) es dins `rattle/docs/`. Lo [`docs/`](../../docs/templates/project-yaml/README.md) de la raiç conten los formularis YAML del projècte; [`stack/docs/`](../../stack/docs/README.md) es l'esplech que construís las paginas API.
- **Estat:** per veire çò que marcha ara, començatz per l'[indèx de crates](../../stack/README.md) o la [presa en carga de las plataformas](../../README.md#platform-support). [PLAN](../../PLAN.yaml) es las cibles actualas, [TODO](../../TODO.yaml) lo trabalh dobèrt concret, e [ROADMAP](../../ROADMAP.yaml) lista las cibles de plataforma a long tèrme.

## Ensajatz-lo en dètz minutas

Lo verificador de pròvas AnTT se compila amb Cargo sus Linux e sus un Mac amb Apple silicon. Vos cal Git e [rustup](https://rustup.rs); lo primièr `cargo` installa la toolchain fixada.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

La darrièra comanda verifica la bibliotèca centrala d'AnTT. Sa darrièra linha deu senhalar lo nombre de declaracions acceptadas e `0 not`. Ara cambiatz una pròva dins `antt/lib` e tornatz verificar. Mai dins [compilar AnTT sus macOS](../../antt/docs/building-on-macos.md), e [lo tutorial](../../antt/docs/primer.md) ensenha lo lengatge. Compilar lo compilador Rattle pren mai de temps, sus x86-64 Linux: vejatz [compilacion dempuèi las fonts](../../rattle/README.md#building-from-source).

## Vòstra primièra pull request

| Estapa | Qué far |
|---|---|
| 1. Causir quicòm de pichon | Una error de frapa, una estapa falsa dins los docs, o una [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork e branca | Fasètz un fork d'aqueste depaus sus GitHub e creatz una branca nomenada segon lo cambiament |
| 3. Far lo cambiament | Un sol subjècte. Commit, executatz `python3 tools/check.py` e corregissètz (obligatòri) |
| 4. Dobrir una pull request | Cap a `main`. Pegatz la linha aficada e nomenatz lo modèl se l'IA ajudèt |
| 5. Legir la responsa | Las verificacions e una relectura s'executan. Corregissètz e fasètz un push; es fusionada quand tot passa |

## Cossí Open Rattle se compara

Totes los forks de Rattle, classats segon lors pròpris commits. La tòca de las estadisticas dins [`tools/site-stats`](../../tools/site-stats) torna comptar e redessenha aquesta taula cada quauquas minutas; clicatz per la veire en tèxte.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Çò qu'apondèm al Rattle original

Open Rattle partiguèt del [Rattle d'Anthropic](https://github.com/anthropics/rattle) e garda tot çò que i aviá. La taula compta las foncions acabadas dels dos; es tanben sus [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Comptada contra nòstra pròpra lista de foncions, planificadas o non. La màger part de nòstras integracions son testadas, pas encara provadas.

<!-- original:end -->

## Presa en carga de las plataformas

Quant de Rattle es acabat, comptat: 25/150 vòl dire 25 sus 150, verd per totes. Cada foncion a sa linha e de punts de contraròtle: las taulas UI mòstran cada gèste, boton e menú sus cada plataforma, e la lista jos elas nomena lo tèst de cada foncion acabada; [ROADMAP.yaml](../../ROADMAP.yaml) explica los nivèls de pròva A1 a A3. Las meteissas taulas son sus [openrattle.org](https://openrattle.org/#support). Las doas son fachas a partir del [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) de `main` e sèguon totas solas: una pull request qu'acaba una foncion la torna verda quauquas minutas aprèp son arribada.

<!-- support:start -->

🟢 acabat: totes los punts complits · 🟡 a venir: 25/150 vòl dire 25 sus 150 complits · 🔴 pas planificat · ⚪ s'aplica pas

**Sistèmas operatius e processors**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Frontend e UI: cada foncion sus cada plataforma**

**Quant de trabalh, comptat**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Mirga, trackpad e stylet**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

Los iPads e los telefòns e tauletas Android prenon una mirga o un trackpad coma un ordenador; un iPhone mòstra un puntador sonque amb lo reglatge AssistiveTouch. Fonts: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, entrada sus grands ecrans](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Ecran tactil**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS es aquí perque un Mac amb ecran tactil se metèt en venta en novembre de 2026; sus d'autres Macs aquelas linhas an besonh d'un iPad via Sidecar. Fonts: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Clavièr, tèxte e quichapapièrs**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Los acorchis dins una aplicacion fonccionan tanben sus iPhone, iPad e Android amb un clavièr fisic. Los acorchis globals, que s'activan mentre qu'una autra aplicacion es davant, son una foncion de burèu: avèm trobat cap d'apèl iOS per elas, e sus Android sonque un servici d'accessibilitat vei las tòcas de las autras aplicacions. Fonts: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, acorchis de clavièr](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Camps de formulari**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Desfilament e mesa en pagina**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Menús, dialògs e popups**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Compausants prèstes**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Aparéncia, mèdia e movement**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Accessibilitat e lengas**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Compausants**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Senhals e estat**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Trabalh asincròn e minutaires**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Paginas e routatge**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Site web**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Servici servidor**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Aplicacion de burèu o de telefòn**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

Los iPads e Android dobrisson tanben mantuna fenèstra d'una aplicacion, e iPadOS 26 a una barra de menús per las aplicacions. La vibracion cobrís l'API Vibration del web (pas totes los navigadors), lo trackpad del Mac e lo material Windows que n'a. Fonts: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Espleches de desvolopaire**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Infrastructura: executar e desplegar**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Infrastructura: emmagazinatge, basas de donadas, fialas e IA**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Infrastructura: un sol provesidor la propausa**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Connexion, comptes e emmagazinatge cloud**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a vòl dire que cap de servici atal apareis pas dins la documentacion pròpra del provesidor. GitHub, Amazon e X emeton pas de getons d'identitat, alara Rattle demanda a lor API qui se connectèt. Amazon e LinkedIn documentan cap de biais per qu'una aplicacion revòque sa connexion. Lo trabalh es seguit dins #70. Fonts: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Pucas, Python e PyTorch: compilar e executar**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Los punts corts nomenan los espleches del vendeire que Rattle deu utilizar. Python e PyTorch son pas de pucas: lors colomnas dison cossí quicòm arriba al còdi escrit per eles. RISC-V es un processor, alara un programa i marcha dirèctament e res es pas copiat. Lo trabalh es seguit dins #22 pels GPUs, #24 per TPU, Trainium e Inferentia, #14 per RISC-V e #26 per Python e PyTorch. Fonts: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Pucas, Python e PyTorch: calcul, moduls e mantuna puca**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium e Inferentia publican pas d'instruction set, alara Rattle las atenh via StableHLO e lors pròpris compiladors. Fonts: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch sus Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Pucas, Python e PyTorch: espleches, tèsts e pròva**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Los compiladors, pilòts e pucas dels vendeires son de confiança, pas provats.

**A travèrs de tota la pila**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Lengatge: cada foncion**

**Acabat**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**A venir**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Pas planificat**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Bibliotèca centrala: cada foncion**

**Acabat**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**A venir**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Compilador: cada foncion**

**Acabat**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**A venir**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Pas planificat**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Pròvas: cada foncion**

**Acabat**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**A venir**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Espleches: cada foncion**

**Acabat**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**A venir**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend e servidor: cada foncion**

**Acabat**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**A venir**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud e infrastructura: cada foncion**

**Acabat**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**A venir**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPUs, accelerators e Python: cada foncion**

**Acabat**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**A venir**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Bons endreches per ajudar

| Domèni | Exemples | Cal compilar Rattle? |
|---|---|---|
| Documentacion | Errors de frapa, estapas falsas, mai d'exemples | non |
| Espleches AnTT | `antt-lsp`, formatador, messatges d'error | non, AnTT se compila amb Cargo |
| Mac | Compilar e metre en cache AnTT sus Apple silicon: [cossí](../../antt/docs/building-on-macos.md) | non |
| Pròvas e exemples | Novèls programas verificats dins [exemples](../../rattle/examples) | òc |
| Compilador e bibliotècas | Diagnostics, foncions de bibliotèca amb contractes | òc |
| Recèrca | Las [questions dobèrtas](../../README.md#open-questions) çai jos | dobrissètz primièr una fichièra |

Sus un Mac començatz per [AnTT](../../antt/docs/building-on-macos.md): se compila en mens de dètz minutas. Lo compilador Rattle complet se compila sus x86-64 Linux e pren d'oras; sus un Mac marcha x86-64 Linux dins una maquina virtuala. Las cibles son Linux, macOS, Windows, iOS, Android, lo web, ARM64, RISC-V e GPUs. Cadauna a una fichièra de seguiment dins la [fuèlha de rota](../../ROADMAP.yaml).

## Cossí trabalham

- Totes los contributors son benvenguts, qui que sián o çò que siá qu'escriga. Disètz s'un LLM ajudèt. Lo formulari de PR o demanda.
- Sètz responsable de vòstra PR. Siatz prèst a l'explicar.
- AnTT verifica las pròvas, alara una pròva que passa es justa, quina que siá la manièra que foguèt escricha.
- Los cambiaments a la [basa de confiança](../../CONTRIBUTING.yaml) recebon una relectura umana atentiva, perque una error aquí pòt daissar passar una pròva falsa.
- Siatz gentil. Fòrça monde aquí son novèls en verificacion formala. Las [nòrmas de la comunitat](../../.github/CODE_OF_CONDUCT.md) dison çò que ne esperam, çò que non, e cossí senhalar quand quicòm va mal.

---

*Lo demai d'aqueste README ven del projècte original e descriu Rattle coma Anthropic lo publiquèt.*

> [!WARNING]
> Rattle es pas estat auditat per la seguretat e se deu pas utilizar per un desplegament ni per analisar de còdi pas fisable o malvolent.

Rattle es un lengatge semblable a Rust amb de tipes dependents, amb los objectius seguents:

- **Correccion**: Rattle permet de verificar de programas generals de cap a cap, fins als octets de l'executable pel processor vise. Aquò inclutz la seguretat memòria via d'invariants, mas s'espandís a de pròvas de correccion foncionala de grands programas, en declarant explicitament las ipotèsis sus l'environament.
- **Compilacion rapida**: Rattle vise a aver de compilacions debug 10 còps mai rapidas que Rust e de compilacions incrementalas rapidas, amb mens de 100ms de l'edicion al binari en mòde incremental.
- **Binaris rapids**: Rattle pòt exprimir una logica coma Rust e conven a la programacion sistèma de bas nivèl, dels nuclèus e pilòts de sistèmas operatius als runtimes de lengatges e sistèmas distribuits. A son pròpri back end O3, verificat complètament, que rivaliza amb l'O3 de LLVM.

Rattle es estat bastit per bastir de sistèmas generals practics amb de garantias fòrtas de correccion e una pichona basa de còdi de confiança. Rattle es conçaubut per créisser cap a de grandas basas de còdi e las capacitats creissentas dels modèls, ont de modèls intelligents pòdon ajudar a provar automaticament d'implementacions complèxas. Cresèm que, quand los LLMs escrivon la màger part del còdi, la verificacion formala dels programas es una tecnologia clau per bastir de sistèmas corrèctes e segurs.

Aqueste depaus a mantun compausant central:

| Repertòri | Contengut |
|---|---|
| [`rattle/`](../../rattle/README.md) | Lo lengatge Rattle: compilador, logica de programa, bibliotèca, exemples |
| [`antt/`](../../antt/README.md) | AnTT, una logica a tipes dependents e assistent d'especificacion e de pròva |
| [`x86-model/`](../../x86-model/README.md) | Modèls formals del processor x86 e de l'interfàcia Linux en Lean e AnTT |

## Vista d'ensemble

Las foncions Rattle son anotadas amb de contractes `requires` e `ensures` declarats en AnTT. Per exemple, aquesta foncion d'accès de [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) fa cap de verificacion de limits, perque cada apelant pròva que l'indèx es dins los limits.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Lo MIR de Rattle, la representacion intermediària del compilador, a una semantica formala completament definida, e las especificacions de foncion son elevadas en obligacions de pròva sul MIR. Lo compilador davala alara lo MIR amb un back end verificat cap a un binari Linux x86, que se deu provar que preserva la semantica de cada programa font. Coma lo lengatge de susfàcia a pas encara de semantica definida, lo front end es de confiança per compilar la font Rattle en MIR.

Lo compilador el meteis es [bootstrapat dirèctament dempuèi AnTT](../../rattle/README.md#bootstrapping). Mai dins nòstre [modèl de menaças](../../rattle/docs/THREAT_MODEL.md).

## Demonstracions

### Rattle

- [Un compilador verificat](../../rattle/examples/exprc/README.md) d'un pichon lengatge d'expressions cap a d'executables x86. Sa especificacion es un interprèt simple, e son teorèma es una linha: se Linux carga e executa los octets emeses, afican çò que l'interprèt torna.
- [Un zlib verificat](../../rattle/examples/zlib/README.md) que descompacta de fichièrs complets environ 1.5 còp mai lèu que libdeflate, la bibliotèca pas verificada mai rapida dins nòstres primièrs bancs d'ensages. Tres implementacions complisson la meteissa especificacion de 500 linhas, e l'assemblador AVX-512 en linha es tanben provat.
- [Un traçador de rais verificat](../../rattle/examples/ray_tracer/README.md): provat de la fisica sus de nombres reals fins a las errors de virgula flotanta, SIMD e threads. Sa especificacion convergís en probabilitat cap a l'equacion de rendut, e son implementacion rivaliza amb de traçadors de rais industrials sus de scènas d'un milion de formas (resultats primièrs).

### AnTT

- [Gaireben tot lo Mathlib de Lean](../../antt/mathlib/README.md) coma bibliotèca AnTT: mai de 230,000 teorèmas traduches e verificats.
- [Una pròva Lean existenta de l'Ipotèsi de Riemann espandida](../../antt/mathlib/README.md), basada sus la pròva de Levent Alpöge, formalizada amb Claude, traducha en 1.4 GB de tèrmes de pròva AnTT e verificada. Lo meteis verificador que verifica vòstres programas Rattle escala fins a las matematicas de recèrca. Notatz qu'aquesta pròva es pas encara passada per la relectura pels pars.

### Modèl formal del processor x86

- [Linux amorça dins lo modèl](../../x86-model/x86-examples/README.md), sus quatre processors, dempuèi la reinicializacion fins a un shell. Pòt tanben amorçar un segond Linux dins una maquina virtuala. Lo modèl es executable (en Lean) e pro complet per far marchar un vertadièr nuclèu.
- [De programas userspace complets](../../x86-model/x86-examples/README.md) coma GCC, Python, Java amb JIT, nginx e Doom s'executan. Quitament Lean marcha dins lo modèl e verifica de pròvas sul modèl el meteis.
- L'equivalent en Lean de la demonstracion Rattle, [un compilador verificat d'un pichon lengatge d'expressions en Lean](../../x86-model/x86-demo/README.md), mòstra cossí provar de programas contra lo modèl.

## Començar

- Per escriure de sistèmas en Rattle, [compilatz lo compilador](../../rattle/README.md#building-from-source) e legissètz [la guida](../../rattle/docs/GUIDE.md).
- Per aprene AnTT, legissètz [lo tutorial](../../antt/docs/primer.md).
- Per trabalhar amb un modèl d'IA, donatz-li las [skills](../../skills). Sèguon l'estandard Agent Skills, alara las podètz copiar dins lo repertòri de skills de vòstre esplech.
- Per executar de binaris dins lo modèl de processor x86, seguissètz las [instruccions de compilacion](../../x86-model/README.md#building) e vejatz los [programas de demonstracion](../../x86-model/x86-examples/README.md).

## Nòtas de seguretat

Lo [modèl de menaças](../../rattle/docs/THREAT_MODEL.md) lista la basa de confiança e los traucs coneguts. Lo [README d'AnTT](../../antt/README.md#trusted-base) descriu la basa de confiança del verificador de pròvas.

- AnTT e Rattle an totes dos de traucs coneguts e probable d'autres. Los utilizetz pas en produccion, se vos plai.
- La toolchain d'amorçatge actuala de Rattle depend d'un AnTT pas verificat, que depend de la toolchain Rust. Coma l'executable `rattle` lèga estaticament AnTT e musl, lo teorèma del compilador Rattle s'aplica pas ben a eles.
- Nòstras pròvas s'acaban sus de modèls de x86 e de Linux que son pas provats, sonque testats per èsser fidèls a la realitat. Fan d'ipotèsis sus l'environament que res verifica pas a l'execucion. Per exemple, supausan que lo processor e lo nuclèu son sens bug, que cap de desbugaire es pas estacat, e que res (lo programa el meteis inclús) escriu pas dins sa memòria via `/proc`. Vejatz lo [resumit del modèl de menaças](../../rattle/docs/THREAT_MODEL.md#the-machine) e las ipotèsis completas per [Linux](../../x86-model/x86-user/docs/CLAIM.md) e [lo processor](../../x86-model/x86/docs/CLAIM.md).
- La verificacion vos protegís pas d'un fichièr de compilacion ostil o d'un cache empoisonat. Partejatz pas de caches AnTT o Bazel amb de monde o de tòcas que vos fisatz pas.
- Rattle dona cap de garantia sus los programas bastits sens pròvas.
- Los scripts dins `tools` e `tests` son per d'entradas fisablas solament.

## Questions dobèrtas

- **Efièches**: una especificacion pòt dire quins apèls sistèma fa una foncion, e se pòt far panic o pas acabar, mas cada afirmacion a son pròpri mecanisme. Un sistèma d'efièches dins lo lengatge de susfàcia los poiriá unificar?
- **Legibilitat de las especificacions**: cossí far que las especificacions sián compresas per de lectors que coneisson pas AnTT? E cossí concebre un "potz de succès" per l'adopcion de las tacticas?
- **Provar l'abséncia de deadlock amb allocacion de pila e de tas**: la semantica de Rattle modeliza qu'on pòt manca de pila e de tas, mas dona pas encara un biais de l'excluir. Cossí las limits de ressorsas deurián aparéisser dins las especificacions, e cossí deurián traversar un back end optimizaire?
- **Pròvas de vivacitat e temps constant**: la terminason se pòt provar, mas las proprietats de vivacitat o de seguretat que tòcan lo temps e los canals auxiliars se pòdon pas enonciar.
- **Pròvas FFI**: los apèls cap a C prenon d'especificacions declaradas coma axiòmas, e cap de teorèma cobrís pas lo binari que ne sortís. I a un biais leugièr de compausar de teorèmas entre lengatges?
- **Rattle per la programacion de nuclèu**: Rattle conven a la programacion fisabla de nuclèu, mas li cal una cibla freestanding, un modèl de material, e de brigas d'assemblador que sèguon pas las convencions d'apèl.
- **Mai de ciblas**: cossí provar de crates de bibliotèca per mantuna configuracion de compilacion e sistèma operatiu? Uèi sol x86-64 Linux sens glibc es pres en carga.
- **Verificacion a mai granda escala**: uèi Rattle verifica un sol processus userspace Linux. Cossí arribam a de teorèmas de grands sistèmas distribuits?
- **Adopcion incrementala**: cossí far que siá facil d'adoptar Rattle pauc a pauc dins un graf existent de crates Rust, e dempuèi d'autres ecosistèmas coma JavaScript, la JVM e .NET?
- **Espleches e gestion de paquets**: Rattle pel moment supausa una disposicion semblabla a un monorepo gerit per Bazel e a pas cap de registre de paquets.

## Reconeissenças

Rattle bastís sus de decennis de trabalh de la comunitat dels lengatges de programacion. Devèm mai que mai a:

- **Rust**: la sintaxi, lo sistèma de tipes, lo MIR e la bibliotèca centrala de Rattle sèguon Rust, e nòstre borrow checker sèc Polonius. Nòstre design de pinning ven dels escrichs de withoutboats, subretot Pinned Places (withoutboats, 2024).
- **RustBelt e sos successors**: nòstra logica de programa bastís sus Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) e son extension (Gäher et al., OOPSLA 2026), e Nola (Matsushita et al., PLDI 2025).
- **Semantica**: nòstra semantica MIR s'apièja sus MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) e VIP (Lepigre et al., POPL 2022).
- **Terminason e abséncia de deadlock**: seguissèm Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) e Ghost Signals (Reinhard et al., CAV 2021).
- **Compilacion verificada**: la pròva de nòstre back end sèc los articles de CompCert (Leroy, CACM 2009) e Concurrent CompCert (Cuellar et al., Princeton TR 2020), e Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Compilador e runtime**: avèm adoptat l'apròchi de Swift pels generics, fòrça optimizacions de LLVM, lo design orientat donadas del compilador Zig e lo design de l'allocator Mimalloc (Leijen et al., APLAS 2019).
- **Teoria dels tipes**: AnTT implementa la Cartesian cubical type theory (Angiuli et al., MSCS 2021) amb de tipes inductius superiors (Cavallo et al., POPL 2019). Bastís sus cooltt, redtt, Agda, e cctt e smalltt d'András Kovács, e sa bibliotèca sèc Lean e Mathlib.
- **Modèls de processor e de memòria**: implementam la semantica operacionala non deterministica estandarda que descriu los processors x86. La semantica de las instruccions es basada sus un mescladís dels manuals d'Intel e d'AMD, e de donadas de tèst observadas coma dins Stratified Synthesis (Heule et al., PLDI 2016). Modelizam la memòria x86-TSO (Sewell et al., CACM 2010).

Per las listas completas vejatz lo [trabalh ligat de Rattle](../../rattle/RELATED_WORK.md), las [referéncias d'AnTT](../../antt/docs/sources.md) e lo [notice](../../NOTICE).

## Mercés

Mercés de sosténer Open Rattle, [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) e [Latchkey](https://latchkey.dev).

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Licéncia

Copyright 2026 Anthropic PBC

Levat que `NOTICE` o la licéncia d'un fichièr o repertòri diga autrament, lo còdi es jos la [Licéncia Apache 2.0](../../LICENSE). [`NOTICE`](../../NOTICE) lista los avises del trabalh de tèrces.
