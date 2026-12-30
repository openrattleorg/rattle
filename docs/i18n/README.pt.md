# Open Rattle: Rattle de código aberto em que você pode contribuir

<!-- intro:start -->
Open Rattle é o fork comunitário de código aberto do Rattle, uma linguagem parecida com Rust cujos programas trazem provas verificadas por máquina.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Patrocinadores:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Seja um patrocinador →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Boas-vindas!** Open Rattle é o fork comunitário de código aberto do [Rattle](https://github.com/anthropics/rattle), a linguagem parecida com Rust, da Anthropic, cujos programas vêm com provas verificadas por máquina. O original é uma prévia de pesquisa que não aceita contribuições. Aqui aceitamos: de pessoas, de agentes de IA e de pessoas trabalhando com agentes. Site: [openrattle.org](https://openrattle.org/). Conversa: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Pacotes: [crates.openrattle.org](https://crates.openrattle.org/) os lista; qualquer pessoa pode [publicar um](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Financiamento garantido: o Open Rattle é totalmente sustentável pelos próximos dois anos.** Todo pull request é verificado e recebe uma decisão em até 24 horas.

**Encontrou uma falha de segurança, ou uma prova falsa que passa? [Relate em privado aqui](https://github.com/openrattleorg/rattle/security/advisories/new).** Qualquer conta do GitHub pode enviar, sem pedir antes. Só os mantenedores veem. Por favor, não abra uma issue pública para isso.

Fique à vontade para enviar qualquer issue ou pull request. Nunca banimos ninguém por um erro honesto, só por código malicioso de propósito. Integramos a maior parte do que chega e andamos rápido, então as contribuições se somam depressa aqui. As anotações dos mantenedores (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` e `reviews/`) são públicas, para sua IA aprender com elas. A Anthropic e a OpenAI têm programas que dão planos Claude e Codex gratuitos a quem contribui com código aberto: seu trabalho aqui pode apoiar sua inscrição.

**Rode as verificações antes de abrir um pull request:** faça o commit, rode `python3 tools/check.py`, corrija o que ele apontar e coloque a linha impressa na descrição do PR: ela declara que suas verificações estão verdes. Sem ela, ou com resposta vermelha, a CI não começa, o PR não pode ser integrado e um bot o devolve. O comando escolhe as verificações conforme o que você mudou e lista o que sua máquina não conseguiu rodar. Um erro honesto não é problema, porque não passa: a CI verifica todo pull request de novo, e nada é integrado até tudo passar. Quando algo falha, você ou sua IA corrige e envia de novo; os mantenedores não corrigem por você. Um mantenedor principal inicia a CI de um pull request que toca o núcleo e o revisa.

> [!NOTE]
> Open Rattle não é afiliado à Anthropic nem endossado por ela. "Rattle" é o nome do projeto original da Anthropic. Este fork é conduzido por seus contribuidores, e nossas mudanças nos arquivos originais estão no histórico do Git.

## Comece aqui

| Você é | Comece por |
|---|---|
| Novo no Rattle | [O guia](../../rattle/docs/GUIDE.md), depois [a cartilha do AnTT](../../antt/docs/primer.md) |
| Alguém procurando o que fazer | Veja [ROADMAP.yaml](../../ROADMAP.yaml) para a ordem e os [pull requests abertos](https://github.com/openrattleorg/rattle/pulls) para não repetir trabalho |
| Pronto para contribuir | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): como uma mudança entra |
| Em busca de uma grande meta | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, web, RISC-V, ARM64, GPUs |
| Como as decisões são tomadas | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) e [MAINTAINERS](../../MAINTAINERS) |
| Um agente de IA (ou quem o conduz) | [AGENTS.md](../../AGENTS.md) e as [skills](../../skills), depois CONTRIBUTING.yaml |
| Alguém com um PR no original | Abra-o aqui. Adoraríamos revisá-lo |
| Alguém que achou uma falha de segurança | [Relate em privado](https://github.com/openrattleorg/rattle/security/advisories/new), sem pedir antes |
| Alguém com uma dúvida ou ideia | [Abra uma issue](https://github.com/openrattleorg/rattle/issues/new) |

### Mapa do repositório

- **Código:** [`rattle/`](../../rattle/README.md) contém a linguagem, o compilador e a biblioteca padrão; [`antt/`](../../antt/README.md) é o verificador de provas; [`stack/`](../../stack/README.md) é a pilha para aplicações web. Seu índice de crates mostra o que cada uma faz e do que depende.
- **Documentação:** o [guia da linguagem](../../rattle/docs/GUIDE.md) fica em `rattle/docs/`. O [`docs/`](../../docs/templates/project-yaml/README.md) da raiz guarda modelos YAML do projeto; [`stack/docs/`](../../stack/docs/README.md) é a ferramenta que gera as páginas de API.
- **Situação:** comece pelo [índice de crates](../../stack/README.md) ou pelo [suporte a plataformas](../../README.md#platform-support) para ver o que funciona agora. [PLAN](../../PLAN.yaml) lista as metas atuais, [TODO](../../TODO.yaml) as tarefas abertas específicas e [ROADMAP](../../ROADMAP.yaml) os alvos de plataforma de longo prazo.

## Experimente em dez minutos

O AnTT, o verificador de provas, compila com Cargo em Linux e em Macs com Apple silicon. Você precisa de Git e [rustup](https://rustup.rs); a primeira execução do `cargo` instala a toolchain fixada.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

O último comando verifica a biblioteca padrão do AnTT. A última linha deve dizer quantas declarações foram admitidas, e `0 not`. Agora você pode mudar uma prova em `antt/lib` e verificar de novo. [Compilar o AnTT no macOS](../../antt/docs/building-on-macos.md) traz os detalhes, e [a cartilha](../../antt/docs/primer.md) ensina a linguagem. O compilador do Rattle é um build mais longo, em Linux x86-64: veja [compilar a partir do código](../../rattle/README.md#building-from-source).

## Seu primeiro pull request

| Passo | O que fazer |
|---|---|
| 1. Escolha uma coisa pequena | Um erro de digitação, um passo confuso num documento ou uma [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Faça fork e um ramo | Faça fork deste repositório no GitHub e crie um ramo com o nome da mudança |
| 3. Faça a mudança | Um assunto. Faça o commit, rode `python3 tools/check.py` e corrija o que ele apontar (obrigatório) |
| 4. Abra o pull request | Para `main`. Coloque no modelo a linha que o comando imprimiu e diga que modelo de IA ajudou, se houve |
| 5. Leia a resposta | Voltam verificações e uma revisão. Corrija o que acharem e envie de novo; é integrado quando tudo passa |

## Como o Open Rattle se compara

Todos os forks do Rattle, classificados pelos próprios commits. A tarefa de estatísticas em [`tools/site-stats`](../../tools/site-stats) reconta e redesenha esta tabela a cada poucos minutos; clique nela para ver a tabela em texto.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## O que acrescentamos ao Rattle original

O Open Rattle parte do [Rattle da Anthropic](https://github.com/anthropics/rattle) e mantém tudo o que ele tinha. Esta tabela conta os recursos concluídos dos dois; ela também está em [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Contado na nossa própria lista de recursos, planejados ou não. A maior parte do que acrescentamos está testada, ainda não provada.

<!-- original:end -->

## Suporte a plataformas

Quanto do Rattle está pronto, contado: 25/150 significa 25 de 150 prontos, e contagem completa fica verde. Cada recurso tem sua linha e seus pontos de controle: a tabela de UI mostra cada clique, tecla e menu em cada plataforma, e as listas abaixo nomeiam o teste de cada recurso concluído; [ROADMAP.yaml](../../ROADMAP.yaml) explica os níveis de prova A1 a A3. As mesmas tabelas estão em [openrattle.org](https://openrattle.org/#support). Ambas são geradas de [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) na `main` e a acompanham sozinhas: um recurso fica verde minutos depois de entrar o pull request que o conclui.

<!-- support:start -->

🟢 Concluído: todos os pontos feitos · 🟡 Em desenvolvimento: 25/150 significa 25 de 150 feitos · 🔴 Não planejado · ⚪ Não se aplica

**Sistemas operacionais e processadores**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Front end e UI: cada recurso em cada plataforma**

**Quanto funciona, contado**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Mouse, trackpad e caneta**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPads e telefones e tablets Android aceitam mouse ou trackpad como um computador; o iPhone só mostra um ponteiro pelo ajuste AssistiveTouch. Fontes: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Telas de toque**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

O macOS está aqui porque Macs com tela sensível ao toque chegaram às lojas em novembro de 2026; em outros Macs estas linhas exigem um iPad conectado por Sidecar. Fontes: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Teclado, texto e área de transferência**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Atalhos dentro de um app também funcionam em iPhone, iPad e Android com teclado físico. Os globais, que funcionam com outro app à frente, são para sistemas de desktop: não achamos chamada no iOS para eles, e no Android só um serviço de acessibilidade vê teclas destinadas a outros apps. Fontes: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Campos de formulário**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Rolagem e layout**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Menus, diálogos e pop-ups**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Componentes prontos**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Aparência, mídia e animação**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Acessibilidade e idiomas**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Componentes**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Sinais e estado**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Trabalho assíncrono e temporizadores**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Páginas e rotas**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Páginas web**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Funções de servidor**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Apps em computador ou telefone**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPads e Android também abrem várias janelas de um app, e o iPadOS 26 tem barra de menus para apps. Vibração cobre a Vibration API da web (não em todo navegador), trackpads de Mac e dispositivos Windows que a tenham. Fontes: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Ferramentas de desenvolvimento**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Infra: executar e publicar**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Infra: armazenamento, bancos de dados, filas e IA**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Infra: só um provedor tem**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Login, contas e salvamento na nuvem**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a significa que a documentação do próprio provedor não mostra esse serviço. GitHub, Amazon e X não dão ID token para um usuário, então o Rattle perguntaria à API deles quem entrou. Amazon e LinkedIn não documentam como revogar o acesso por programa. O trabalho é acompanhado em #70. Fontes: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Chips, Python e PyTorch: compilar e executar**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

As palavras pequenas nomeiam a ferramenta do próprio fabricante que o Rattle usaria. Python e PyTorch não são chips: suas colunas dizem como a mesma coisa chega ao código escrito neles. RISC-V é um processador, então os programas rodam nele diretamente e nada é copiado para ele. O trabalho é acompanhado em #22 para GPUs, #24 para TPU, Trainium e Inferentia, #14 para RISC-V e #26 para Python e PyTorch. Fontes: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Chips, Python e PyTorch: matemática, modelos e vários chips**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium e Inferentia não publicam seus conjuntos de instruções, então o Rattle chega a eles via StableHLO e os compiladores deles. Fontes: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Chips, Python e PyTorch: ferramentas, testes e provas**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

O compilador, o driver e o chip do fabricante são tidos como confiáveis, não provados.

**Em toda a pilha**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Linguagem: cada recurso**

**Concluído**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Em desenvolvimento**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Não planejado**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Biblioteca padrão: cada recurso**

**Concluído**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Em desenvolvimento**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Compilador: cada recurso**

**Concluído**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Em desenvolvimento**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Não planejado**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Provas: cada recurso**

**Concluído**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Em desenvolvimento**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Ferramentas: cada recurso**

**Concluído**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Em desenvolvimento**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend e servidores: cada recurso**

**Concluído**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Em desenvolvimento**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Nuvem e infraestrutura: cada recurso**

**Concluído**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Em desenvolvimento**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPUs, aceleradores e Python: cada recurso**

**Concluído**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Em desenvolvimento**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Bons lugares para ajudar

| Área | Exemplos | Precisa compilar o Rattle? |
|---|---|---|
| Documentação | Erros de digitação, passos confusos, mais exemplos no guia | Não |
| Ferramentas do AnTT | `antt-lsp`, formatador, mensagens de erro | Não, o AnTT compila com Cargo |
| Mac | O AnTT compila e usa cache em Apple silicon: [como](../../antt/docs/building-on-macos.md) | Não |
| Provas e exemplos | Novos programas verificados entre [os exemplos](../../rattle/examples) | Sim |
| Compilador e biblioteca | Diagnósticos, funções de biblioteca com contratos | Sim |
| Pesquisa | As [questões em aberto](../../README.md#open-questions) abaixo | Abra uma issue antes |

No Mac, comece pelo [AnTT](../../antt/docs/building-on-macos.md): compila em cerca de dez minutos. O compilador completo do Rattle compila em Linux x86-64 e leva horas; no Mac, uma VM Linux x86-64 funciona. A meta é Linux, macOS, Windows, iOS, Android, web, ARM64, RISC-V e GPUs. [O roteiro](../../ROADMAP.yaml) tem uma issue de acompanhamento para cada um.

## Como trabalhamos

- Toda contribuição é bem-vinda, não importa quem ou o que a escreveu. Diga se um LLM ajudou. O modelo de PR pergunta.
- Você responde pelo seu PR. Esteja pronto para explicá-lo.
- As provas são verificadas pelo AnTT, então uma prova que passa vale, seja como for que foi escrita.
- Mudanças na [base confiável](../../CONTRIBUTING.yaml) recebem uma revisão humana cuidadosa, porque um bug ali pode fazer provas falsas passarem.
- Seja gentil. Muita gente aqui está começando em verificação formal. Nossas [regras da comunidade](../../.github/CODE_OF_CONDUCT.md) dizem o que adoramos ver, o que deixar de fora e como avisar quando algo está errado.

---

*O restante deste README é do original e descreve o Rattle como a Anthropic o publicou.*

> [!WARNING]
> O Rattle não passou por auditoria de segurança, então não deve ser usado para implantar ou verificar código não confiável ou malicioso.

Rattle é uma linguagem parecida com Rust, de tipos dependentes, com os seguintes objetivos:

- **Correção**: o Rattle permite a verificação de ponta a ponta de programas de uso geral, até os bytes do executável rodando no processador de destino. Inclui segurança de memória por padrão, mas chega a provas de correção funcional de grandes sistemas, e declara claramente suas premissas sobre o ambiente.
- **Compilação rápida**: o Rattle busca builds de depuração 10x mais rápidos que os do Rust e builds incrementais rápidos, com menos de 100ms entre uma edição e um binário no modo incremental.
- **Binários rápidos**: o Rattle é tão expressivo quanto o Rust e serve para programação de sistemas de baixo nível, de kernels e drivers a runtimes de linguagens e sistemas distribuídos. Tem um backend O3 auto-hospedado e totalmente verificado, competitivo com o LLVM O3.

Criamos o Rattle para permitir o desenvolvimento de programas de uso geral e alto desempenho, com fortes garantias de correção e uma base confiável relativamente pequena. O desenho do Rattle pretende escalar para grandes bases de código e com a inteligência crescente dos modelos, em que modelos mais capazes ajudam a mecanizar as provas de implementações cada vez mais complexas. Acreditamos que a verificação formal é uma tecnologia crítica para desenvolver software correto e seguro quando LLMs escrevem a maior parte do código.

Este repositório contém vários artefatos principais:

| Pasta | Conteúdo |
|---|---|
| [`rattle/`](../../rattle/README.md) | A linguagem Rattle: compilador, lógica de programas, biblioteca padrão e exemplos |
| [`antt/`](../../antt/README.md) | AnTT, a teoria de tipos dependentes e o assistente de provas em que contratos e provas são escritos |
| [`x86-model/`](../../x86-model/README.md) | Um modelo formal de processadores x86 e processos Linux, em Lean e em AnTT |

## Visão geral

Funções Rattle são anotadas com contratos `requires` e `ensures`, expressos em AnTT. Por exemplo, este acessor de [um `Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) não tem verificação de limites, pois cada chamador prova que o índice está dentro deles.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

O Rattle tem semântica formal totalmente definida sobre seu MIR, a representação intermediária do compilador, e os contratos de uma função viram obrigações de prova sobre o MIR dela. O compilador então reduz o MIR a um executável Linux x86 por meio de backends verificados, e cada backend precisa provar que preserva a semântica do programa original. Como a linguagem de superfície ainda não tem semântica definida, a compilação do código Rattle para MIR pelo frontend é tida como confiável.

O próprio compilador é [inicializado diretamente a partir do AnTT](../../rattle/README.md#bootstrapping). Veja [o modelo de ameaças](../../rattle/docs/THREAT_MODEL.md) para mais detalhes.

## Demonstrações

### Rattle

- [Um compilador verificado](../../rattle/examples/exprc/README.md) de uma pequena linguagem de expressões para executáveis x86. A especificação é só um interpretador, e o teorema cabe numa linha: quando o Linux carrega e executa os bytes emitidos, eles imprimem o que o interpretador retorna.
- [Um zlib verificado](../../rattle/examples/zlib/README.md) que descomprime arquivos inteiros cerca de 1,5x mais rápido que o libdeflate, a biblioteca não verificada mais rápida no nosso benchmark preliminar. Três implementações cumprem a mesma especificação de 500 linhas, e até o assembly AVX-512 embutido é provado.
- [Um ray tracer verificado](../../rattle/examples/ray_tracer/README.md), provado desde a física sobre números reais até ponto flutuante, SIMD e threads. A especificação converge comprovadamente para a equação de renderização, e a implementação compete com ray tracers da indústria em milhões de formas (preliminar).

### AnTT

- [Quase toda a Mathlib do Lean](../../antt/mathlib/README.md), como biblioteca AnTT: mais de 230.000 teoremas, traduzidos e verificados.
- [Uma prova existente em Lean da Hipótese de Riemann Generalizada](../../antt/mathlib/README.md), baseada na prova de Levent Alpöge com Claude, traduzida em 1,4 GB de termos de prova AnTT e verificada. O mesmo verificador que checa seus programas Rattle escala até a matemática de pesquisa. Note que essa prova ainda não passou por revisão por pares.

### O modelo formal do processador x86

- [O Linux inicializa no modelo](../../x86-model/x86-examples/README.md), do reset até um shell em quatro processadores. Também inicializa um segundo Linux dentro de uma máquina virtual. O modelo é executável (em Lean) e completo o bastante para rodar um kernel real.
- [Aplicações completas de espaço de usuário](../../x86-model/x86-examples/README.md), como GCC, Python, Java com seu JIT, nginx e Doom rodam. Até o Lean roda no modelo, onde verifica uma prova sobre o modelo enquanto roda nele.
- [Um compilador verificado de uma pequena linguagem de expressões em Lean](../../x86-model/x86-demo/README.md), o par do de Rattle, mostra como provar programas contra o modelo.

## Primeiros passos

- Para escrever programas Rattle, [compile o compilador](../../rattle/README.md#building-from-source) e leia [o guia](../../rattle/docs/GUIDE.md).
- Para aprender AnTT, leia [a cartilha](../../antt/docs/primer.md).
- Para trabalhar com um modelo de IA, dê a ele [as skills](../../skills). Elas seguem o formato Agent Skills, então você pode copiá-las para a pasta de skills da sua ferramenta.
- Para rodar binários no modelo de processador x86, siga [as instruções de build](../../x86-model/README.md#building) e veja [as aplicações de demonstração](../../x86-model/x86-examples/README.md).

## Considerações de segurança

[O modelo de ameaças](../../rattle/docs/THREAT_MODEL.md) enumera a base confiável e lista os furos conhecidos. [O README do AnTT](../../antt/README.md#trusted-base) descreve a base confiável do verificador de provas.

- AnTT e Rattle têm furos conhecidos, e pode haver outros. Por favor, não use nenhum dos dois em produção.
- Inicializar a toolchain do Rattle depende do AnTT, hoje não verificado, que por sua vez usa a toolchain do Rust. Teoremas sobre o compilador do Rattle não se transferem estritamente para o executável `rattle`, pois ele liga estaticamente o AnTT e a musl.
- Nossas provas terminam num modelo de x86 e Linux, cuja correspondência com os reais é testada, não provada. Ele faz premissas sobre o ambiente, e nada as verifica em tempo de execução. Por exemplo, supõe que o processador e o kernel não têm bugs, que não há depurador anexado e que ninguém (nem o próprio programa) escreve na sua memória via `/proc`. Veja [o resumo do modelo de ameaças](../../rattle/docs/THREAT_MODEL.md#the-machine) e as listas completas de premissas do [Linux](../../x86-model/x86-user/docs/CLAIM.md) e do [processador](../../x86-model/x86/docs/CLAIM.md).
- Uma verificação não defende contra arquivos de build hostis ou caches forjados. Não compartilhe o cache do AnTT ou do Bazel com pessoas ou tarefas em que você não confia.
- O Rattle não dá garantias para um programa compilado sem provas.
- Os scripts nas pastas `tools` e `tests` são apenas para entrada confiável.

## Questões em aberto

- **Efeitos**: contratos podem dizer quais chamadas de sistema uma função faz e se ela pode entrar em pânico ou não terminar, mas cada afirmação tem seu próprio mecanismo. Podemos unificá-los num sistema de efeitos na linguagem de superfície?
- **Legibilidade de contratos**: como tornar os contratos legíveis para quem não conhece AnTT? E como desenhar o "poço do sucesso" para a adoção de métodos formais?
- **Provar ausência de abortos com estouro de pilha e heap**: a semântica do Rattle modela estouros de pilha e heap, mas ainda não há como descartá-los. Como os limites de recursos devem aparecer nos contratos e chegar ao backend otimizador?
- **Provar vivacidade e tempo constante**: provamos terminação, mas não vivacidade nem propriedades de segurança sobre tempo ou canais laterais.
- **Provar FFI**: chamadas a C tomam o contrato declarado como axioma, e nenhum teorema cobre o executável resultante. Há um jeito fácil de compor teoremas entre linguagens?
- **Rattle no desenvolvimento de kernels**: o Rattle é ideal para kernels de alta garantia, mas precisa de um alvo freestanding, um modelo do hardware e trechos de assembly fora da convenção de chamada.
- **Mais alvos**: como provar crates de biblioteca para várias arquiteturas e sistemas operacionais? Hoje só suportamos Linux x86-64 sem glibc.
- **Escalar a verificação**: o Rattle verifica hoje um único processo Linux de usuário. Como chegar a teoremas sobre grandes sistemas distribuídos?
- **Adoção incremental**: como facilitar a adoção gradual do Rattle dentro de um grafo de crates Rust existente e a partir de outros ecossistemas, como JavaScript, JVM e .NET?
- **Toolchain e pacotes**: o Rattle hoje supõe um monorepo conduzido pelo Bazel e não oferece registro de pacotes.

## Agradecimentos

O Rattle se apoia em décadas de trabalho da comunidade de linguagens de programação. Devemos mais a:

- **Rust**: a sintaxe, o sistema de tipos, o MIR e a biblioteca padrão do Rattle seguem os do Rust, e nosso borrow checker segue o Polonius. Nosso desenho de pinning vem dos artigos de withoutboats, especialmente Pinned Places (withoutboats, 2024).
- **RustBelt e sucessores**: nossa lógica de programas se baseia em Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) e sua continuação (Gäher et al., OOPSLA 2026), e Nola (Matsushita et al., PLDI 2025).
- **Semântica**: a semântica do MIR se inspira em MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) e VIP (Lepigre et al., POPL 2022).
- **Terminação e ausência de deadlock**: seguimos Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) e Ghost Signals (Reinhard et al., CAV 2021).
- **Compilação verificada**: as provas do nosso backend seguem os artigos sobre CompCert (Leroy, CACM 2009) e Concurrent CompCert (Cuellar et al., Princeton TR 2020), além de Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Compiladores e runtimes**: tiramos do Swift a abordagem de genéricos, do LLVM muitas otimizações, do Zig o desenho orientado a dados do compilador e do Mimalloc o desenho do alocador (Leijen et al., APLAS 2019).
- **Teoria de tipos**: o AnTT implementa a teoria de tipos cúbica cartesiana (Angiuli et al., MSCS 2021) com tipos indutivos superiores (Cavallo et al., POPL 2019). Inspira-se em cooltt, redtt, Agda e em cctt e smalltt de András Kovács, e suas bibliotecas seguem Lean e Mathlib.
- **Modelagem de processador e memória**: implementamos uma semântica operacional não determinística padrão que descreve processadores x86. A semântica das instruções se baseia nos manuais da Intel e da AMD e na síntese de dados experimentais observados, semelhante à Stratified Synthesis (Heule et al., PLDI 2016). Implementamos um modelo de memória x86-TSO (Sewell et al., CACM 2010).

Veja o [trabalho relacionado do Rattle](../../rattle/RELATED_WORK.md), as [fontes do AnTT](../../antt/docs/sources.md) e [os avisos](../../NOTICE) para as listas completas.

## Agradecimentos

Obrigado a [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) e [Latchkey](https://latchkey.dev) por apoiarem o Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Licença

Copyright 2026 Anthropic PBC

O código está sob a [Apache License 2.0](../../LICENSE), exceto onde o `NOTICE` ou arquivo de licença de uma pasta disser outra coisa. [`NOTICE`](../../NOTICE) lista os avisos referentes ao trabalho de terceiros.
