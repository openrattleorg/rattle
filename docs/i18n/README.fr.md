# Open Rattle : un Rattle open source auquel vous pouvez contribuer

<!-- intro:start -->
Open Rattle est le fork communautaire open source de Rattle, un langage de programmation proche de Rust dont les programmes portent des preuves vérifiées par machine.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Sponsors:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Devenir sponsor →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Bienvenue !** Open Rattle est le fork communautaire open source de [Rattle](https://github.com/anthropics/rattle), le langage proche de Rust d'Anthropic dont les programmes viennent avec des preuves vérifiées par machine. Le projet d'origine est un aperçu de recherche qui n'accepte pas de contributions. Ici, nous les acceptons : des personnes, des agents IA et des personnes travaillant avec des agents. Site : [openrattle.org](https://openrattle.org/). Discussion : [Discord](https://discord.gg/gbQxNXMdR2). Reddit : [r/openrattle](https://www.reddit.com/r/openrattle/). Paquets : [crates.openrattle.org](https://crates.openrattle.org/) les répertorie ; chacun peut [en publier un](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Financement assuré : Open Rattle est pleinement pérenne pour les deux prochaines années.** Chaque pull request est vérifiée et reçoit une décision sous 24 heures.

**Une faille de sécurité, ou une fausse preuve qui passe ? [Signalez-la en privé ici](https://github.com/openrattleorg/rattle/security/advisories/new).** Tout compte GitHub peut en envoyer une, sans nous demander avant. Seuls les mainteneurs la voient. Merci de ne pas ouvrir d'issue publique pour cela.

N'hésitez pas à soumettre une issue ou une pull request. Nous ne bannissons jamais pour une erreur honnête, seulement pour du code volontairement malveillant. Nous fusionnons la plupart de ce qui arrive et allons vite, les contributions s'accumulent donc rapidement ici. Les notes des mainteneurs (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` et `reviews/`) sont publiques, pour que votre IA puisse en tirer des leçons. Anthropic et OpenAI proposent des programmes offrant aux contributeurs open source des abonnements Claude et Codex gratuits : votre travail ici peut appuyer votre candidature.

**Lancez les vérifications avant d'ouvrir une pull request :** faites un commit, lancez `python3 tools/check.py`, corrigez ce qu'il signale et mettez la ligne affichée dans la description de la PR : elle déclare que vos vérifications sont au vert. Sans elle, ou avec un résultat rouge, la CI ne démarre pas, la PR ne peut pas être fusionnée et un bot vous la renvoie. La commande choisit les vérifications selon vos changements et liste ce que votre machine n'a pas pu exécuter. Une erreur honnête ne pose pas de problème, car elle ne peut pas passer : la CI revérifie chaque pull request et rien n'est fusionné tant que tout ne réussit pas. Quand une vérification échoue, vous ou votre IA corrigez et poussez à nouveau ; les mainteneurs ne corrigent pas à votre place. Pour une pull request touchant au cœur, un mainteneur du cœur lance la CI et la relit.

> [!NOTE]
> Open Rattle n'est ni affilié à Anthropic ni approuvé par Anthropic. « Rattle » est le nom du projet d'origine d'Anthropic. Ce fork est géré par ses contributeurs, et nos modifications des fichiers d'origine sont dans l'historique Git.

## Commencer ici

| Vous êtes | Commencez par |
|---|---|
| Nouveau sur Rattle | [Le guide](../../rattle/docs/GUIDE.md), puis [l'introduction à AnTT](../../antt/docs/primer.md) |
| À la recherche d'une tâche | [ROADMAP.yaml](../../ROADMAP.yaml) pour l'ordre et les [pull requests ouvertes](https://github.com/openrattleorg/rattle/pulls) pour éviter les doublons |
| Prêt à contribuer | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml) : comment un changement est intégré |
| À la recherche d'un grand objectif | [ROADMAP.yaml](../../ROADMAP.yaml) : Windows, macOS, iOS, Android, web, RISC-V, ARM64, GPU |
| Comment les décisions se prennent | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) et [MAINTAINERS](../../MAINTAINERS) |
| Un agent IA (ou son pilote) | [AGENTS.md](../../AGENTS.md) et les [skills](../../skills), puis CONTRIBUTING.yaml |
| Auteur d'une PR sur l'original | Ouvrez-la plutôt ici. Nous serons ravis de la relire |
| Découvreur d'une faille | [Signalez-la en privé](https://github.com/openrattleorg/rattle/security/advisories/new), sans demander avant |
| Porteur d'une question ou idée | [Ouvrez une issue](https://github.com/openrattleorg/rattle/issues/new) |

### Plan du dépôt

- **Code :** [`rattle/`](../../rattle/README.md) contient le langage, le compilateur et la bibliothèque standard ; [`antt/`](../../antt/README.md) est le vérificateur de preuves ; [`stack/`](../../stack/README.md) est la pile d'applications web. Son index des crates indique ce que fait chaque crate et ses dépendances.
- **Documentation :** le [guide du langage](../../rattle/docs/GUIDE.md) se trouve dans `rattle/docs/`. [`docs/`](../../docs/templates/project-yaml/README.md) à la racine contient les modèles YAML du projet ; [`stack/docs/`](../../stack/docs/README.md) est l'outil qui génère les pages d'API.
- **État :** pour ce qui fonctionne aujourd'hui, commencez par l'[index des crates](../../stack/README.md) ou la [prise en charge des plateformes](../../README.md#platform-support). [PLAN](../../PLAN.yaml) liste les objectifs actuels, [TODO](../../TODO.yaml) les tâches ouvertes et [ROADMAP](../../ROADMAP.yaml) les objectifs de plateformes à long terme.

## Essayez en dix minutes

AnTT, le vérificateur de preuves, se compile avec Cargo sous Linux et sur les Mac Apple silicon. Il vous faut Git et [rustup](https://rustup.rs) ; le premier lancement de `cargo` installe la chaîne d'outils fixée.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

La dernière commande vérifie la bibliothèque standard d'AnTT. Sa dernière ligne doit indiquer combien de déclarations ont été admises, et `0 not`. Vous pouvez maintenant modifier une preuve sous `antt/lib` et la revérifier. [Compiler AnTT sous macOS](../../antt/docs/building-on-macos.md) donne les détails et [l'introduction](../../antt/docs/primer.md) enseigne le langage. Le compilateur Rattle est une compilation plus longue, sous Linux x86-64 : voyez [compiler depuis les sources](../../rattle/README.md#building-from-source).

## Votre première pull request

| Étape | Que faire |
|---|---|
| 1. Choisir une petite chose | Une coquille, une étape peu claire ou une [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork et branche | Forkez ce dépôt sur GitHub et créez une branche nommée d'après le changement |
| 3. Faire le changement | Un seul sujet. Commit, lancez `python3 tools/check.py` et corrigez (obligatoire) |
| 4. Ouvrir la pull request | Vers `main`. Mettez la ligne affichée dans le modèle et nommez le modèle d'IA, le cas échéant |
| 5. Lire la réponse | Vérifications et relecture reviennent. Corrigez et poussez ; fusion quand tout passe |

## Comment Open Rattle se compare

Tous les forks de Rattle, classés par leurs propres commits. La tâche de statistiques dans [`tools/site-stats`](../../tools/site-stats) recompte et redessine ce tableau toutes les quelques minutes ; cliquez pour la version texte.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Ce que nous avons ajouté au Rattle d'origine

Open Rattle part du [Rattle d'Anthropic](https://github.com/anthropics/rattle) et conserve tout ce qu'il avait. Ce tableau compte les fonctionnalités terminées des deux ; il figure aussi sur [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Compté sur notre propre liste de fonctionnalités, prévues ou non. La plupart de nos ajouts sont testés, pas encore prouvés.

<!-- original:end -->

## Prise en charge des plateformes

La part de Rattle terminée, en chiffres : 25/150 signifie que 25 sur 150 sont faits, et un compte complet est vert. Chaque fonctionnalité a sa ligne et ses points de contrôle : le tableau d'interface montre chaque clic, touche et menu sur chaque plateforme, et les listes en dessous nomment le test de chaque fonctionnalité terminée ; [ROADMAP.yaml](../../ROADMAP.yaml) explique les niveaux de preuve A1 à A3. Les mêmes tableaux sont sur [openrattle.org](https://openrattle.org/#support). Tous deux sont produits à partir de [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) sur `main` et le suivent automatiquement : une fonctionnalité passe au vert quelques minutes après l'intégration de la pull request qui la termine.

<!-- support:start -->

🟢 Terminé : tous les points faits · 🟡 En développement : 25/150 signifie 25 sur 150 faits · 🔴 Non prévu · ⚪ Sans objet

**Systèmes d'exploitation et processeurs**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Front-end et UI : chaque fonctionnalité sur chaque plateforme**

**Ce qui fonctionne, en chiffres**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Souris, trackpad et stylet**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

Les iPad ainsi que les téléphones et tablettes Android acceptent une souris ou un trackpad comme un ordinateur ; un iPhone n'affiche un pointeur que via son réglage AssistiveTouch. Sources : [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Écrans tactiles**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS figure ici car des Mac à écran tactile sont en vente depuis novembre 2026 ; sur les autres Mac, ces lignes nécessitent un iPad connecté avec Sidecar. Sources : [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Clavier, texte et presse-papiers**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Les raccourcis internes à une application fonctionnent aussi sur iPhone, iPad et Android avec un clavier matériel. Les raccourcis globaux, actifs même quand une autre application est au premier plan, concernent les systèmes de bureau : nous n'avons trouvé aucun appel iOS pour cela, et sur Android seul un service d'accessibilité voit les touches destinées aux autres applications. Sources : [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Champs de formulaire**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Défilement et mise en page**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Menus, boîtes de dialogue et fenêtres surgissantes**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Composants prêts à l'emploi**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Apparence, médias et animation**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Accessibilité et langues**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Composants**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Signaux et état**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Travail asynchrone et minuteries**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Pages et routage**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Pages web**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Fonctions serveur**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Applications sur ordinateur ou téléphone**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

L'iPad et Android ouvrent aussi plusieurs fenêtres d'une application, et iPadOS 26 a une barre de menus pour les applications. La vibration couvre la Vibration API du web (pas dans tous les navigateurs), les trackpads Mac et les appareils Windows qui en disposent. Sources : [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Outils de développement**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Infra : exécution et déploiement**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Infra : stockage, bases de données, files et IA**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Infra : un seul fournisseur la propose**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Connexion, comptes et sauvegarde cloud**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a signifie que la documentation du fournisseur ne montre aucun service de ce type. GitHub, Amazon et X ne donnent pas de jeton d'identité pour un utilisateur ; Rattle demanderait donc à leur API qui s'est connecté. Amazon et LinkedIn ne documentent aucun moyen de révoquer l'accès par programme. Le travail est suivi dans #70. Sources : [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Puces, Python et PyTorch : compiler et exécuter**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Les petits mots nomment l'outil du fabricant que Rattle utiliserait. Python et PyTorch ne sont pas des puces : leurs colonnes disent comment la même chose atteint le code écrit avec eux. RISC-V est un processeur : les programmes y tournent directement et rien n'y est copié. Le travail est suivi dans #22 pour les GPU, #24 pour TPU, Trainium et Inferentia, #14 pour RISC-V et #26 pour Python et PyTorch. Sources : [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Puces, Python et PyTorch : maths, modèles et plusieurs puces**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium et Inferentia ne publient pas leurs jeux d'instructions ; Rattle les atteint donc via StableHLO et leurs propres compilateurs. Sources : [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Puces, Python et PyTorch : outils, tests et preuves**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Le compilateur, le pilote et la puce du fabricant sont tenus pour fiables, non prouvés.

**Sur toute la pile**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Langage : toutes les fonctionnalités**

**Terminé**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**En développement**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Non prévu**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Bibliothèque standard : toutes les fonctionnalités**

**Terminé**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**En développement**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Compilateur : toutes les fonctionnalités**

**Terminé**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**En développement**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Non prévu**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Preuves : toutes les fonctionnalités**

**Terminé**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**En développement**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Outils : toutes les fonctionnalités**

**Terminé**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**En développement**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Back-end et serveurs : toutes les fonctionnalités**

**Terminé**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**En développement**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud et infrastructure : toutes les fonctionnalités**

**Terminé**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**En développement**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, accélérateurs et Python : toutes les fonctionnalités**

**Terminé**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**En développement**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Où aider utilement

| Domaine | Exemples | Compilation de Rattle requise ? |
|---|---|---|
| Documentation | Coquilles, étapes floues, plus d'exemples dans le guide | Non |
| Outils AnTT | `antt-lsp`, formateur, messages d'erreur | Non, AnTT se compile avec Cargo |
| Mac | AnTT se compile et met en cache sur Apple silicon : [comment](../../antt/docs/building-on-macos.md) | Non |
| Preuves et exemples | Nouveaux programmes vérifiés parmi [les exemples](../../rattle/examples) | Oui |
| Compilateur et bibliothèque | Diagnostics, fonctions de bibliothèque avec contrats | Oui |
| Recherche | Les [questions ouvertes](../../README.md#open-questions) ci-dessous | Ouvrez d'abord une issue |

Sur Mac, commencez par [AnTT](../../antt/docs/building-on-macos.md) : il se compile en une dizaine de minutes. Le compilateur Rattle complet se compile sous Linux x86-64 et prend des heures ; sur Mac, une VM Linux x86-64 convient. L'objectif : Linux, macOS, Windows, iOS, Android, le web, ARM64, RISC-V et les GPU. [La feuille de route](../../ROADMAP.yaml) a une issue de suivi pour chacun.

## Notre façon de travailler

- Toute contribution est bienvenue, quel que soit son auteur, humain ou non. Dites si un LLM a aidé. Le modèle de PR le demande.
- Vous êtes responsable de votre PR. Soyez prêt à l'expliquer.
- Les preuves sont vérifiées par AnTT : une preuve qui passe compte, quelle que soit la façon dont elle a été écrite.
- Les changements de la [base de confiance](../../CONTRIBUTING.yaml) font l'objet d'une relecture humaine attentive, car un seul bug peut y faire passer de fausses preuves.
- Soyez bienveillants. Beaucoup ici découvrent la vérification formelle. Nos [règles communautaires](../../.github/CODE_OF_CONDUCT.md) disent ce que nous aimons voir, ce qu'il faut éviter et comment nous signaler un problème.

---

*Le reste de ce README vient du projet d'origine et décrit Rattle tel qu'Anthropic l'a publié.*

> [!WARNING]
> Rattle n'a pas été audité en sécurité ; il ne doit donc pas servir au déploiement ou à la vérification de code non fiable ou malveillant.

Rattle est un langage proche de Rust, à types dépendants, avec les objectifs suivants :

- **Correction** : Rattle permet de vérifier de bout en bout des programmes généraux, jusqu'aux octets de l'exécutable sur le processeur cible. La sûreté mémoire est incluse par défaut, l'approche monte jusqu'aux preuves de correction fonctionnelle de grands systèmes et énonce clairement ses hypothèses sur l'environnement.
- **Compilation rapide** : Rattle vise des compilations debug 10 fois plus rapides que Rust et des compilations incrémentales rapides, avec moins de 100ms entre une modification et un binaire en mode incrémental.
- **Binaires rapides** : Rattle est aussi expressif que Rust et convient à la programmation système bas niveau, des noyaux et pilotes aux environnements d'exécution et aux systèmes distribués. Il possède un back-end O3 entièrement vérifié et auto-hébergé, compétitif avec LLVM O3.

Nous avons créé Rattle pour permettre de développer des programmes généraux performants, avec de fortes garanties de correction et une base de confiance relativement petite. Sa conception doit passer à l'échelle des grandes bases de code et de l'intelligence croissante des modèles, des modèles plus capables aidant à mécaniser les preuves d'implémentations toujours plus complexes. Nous pensons que la vérification formelle est une technologie essentielle pour développer des logiciels corrects et sûrs quand les LLM écrivent l'essentiel du code.

Ce dépôt contient plusieurs éléments majeurs :

| Dossier | Contenu |
|---|---|
| [`rattle/`](../../rattle/README.md) | Le langage Rattle : compilateur, logique de programmes, bibliothèque standard et exemples |
| [`antt/`](../../antt/README.md) | AnTT, la théorie des types dépendants et l'assistant de preuve des contrats et preuves |
| [`x86-model/`](../../x86-model/README.md) | Un modèle formel des processeurs x86 et des processus Linux, en Lean et en AnTT |

## Vue d'ensemble

Les fonctions Rattle sont annotées de contrats `requires` et `ensures`, exprimés en AnTT. Par exemple, cet accesseur d'[un `Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) ne vérifie pas les bornes, car chaque appelant prouve que l'indice est dans les limites.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle possède une sémantique formelle entièrement définie sur sa MIR, la représentation intermédiaire du compilateur, et les contrats d'une fonction deviennent des obligations de preuve sur sa MIR. Le compilateur abaisse ensuite la MIR en exécutable Linux x86 via ses back-ends vérifiés, et chaque back-end doit prouver qu'il préserve la sémantique du programme d'origine. Le langage de surface n'ayant pas encore de sémantique définie, la compilation du source Rattle en MIR par le front-end est tenue pour fiable.

Le compilateur lui-même est [amorcé directement depuis AnTT](../../rattle/README.md#bootstrapping). Voyez [le modèle de menaces](../../rattle/docs/THREAT_MODEL.md) pour les détails.

## Démonstrations

### Rattle

- [Un compilateur vérifié](../../rattle/examples/exprc/README.md) d'un petit langage d'expressions vers des exécutables x86. Sa spécification est un simple interpréteur, et son théorème tient en une ligne : quand Linux charge et exécute les octets produits, ils affichent ce que renvoie l'interpréteur.
- [Un zlib vérifié](../../rattle/examples/zlib/README.md) qui décompresse des fichiers entiers environ 1,5 fois plus vite que libdeflate, la plus rapide des bibliothèques non vérifiées de notre évaluation préliminaire. Trois implémentations respectent la même spécification de 500 lignes, et même l'assembleur AVX-512 en ligne est prouvé.
- [Un lanceur de rayons vérifié](../../rattle/examples/ray_tracer/README.md), prouvé depuis la physique sur les réels jusqu'aux flottants, au SIMD et aux threads. Sa spécification converge de façon prouvée vers l'équation du rendu, et l'implémentation rivalise avec les moteurs industriels sur des millions de formes (préliminaire).

### AnTT

- [La quasi-totalité de Mathlib de Lean](../../antt/mathlib/README.md), en bibliothèque AnTT : plus de 230 000 théorèmes, traduits et vérifiés.
- [Une preuve Lean existante de l'hypothèse de Riemann généralisée](../../antt/mathlib/README.md), fondée sur la preuve de Levent Alpöge avec Claude, traduite en 1,4 Go de termes de preuve AnTT et vérifiée. Le même vérificateur que pour vos programmes Rattle passe à l'échelle des mathématiques de recherche. Notez que cette preuve n'a pas encore été évaluée par les pairs.

### Le modèle formel du processeur x86

- [Linux démarre sur le modèle](../../x86-model/x86-examples/README.md), du reset au shell sur quatre processeurs. Il peut aussi démarrer un second Linux dans une machine virtuelle. Le modèle est exécutable (en Lean) et assez complet pour un vrai noyau.
- [Des applications utilisateur complètes](../../x86-model/x86-examples/README.md) comme GCC, Python, Java avec son JIT, nginx et Doom fonctionnent. Même Lean tourne sur le modèle, où il vérifie une preuve sur le modèle tout en y étant exécuté.
- [Un compilateur vérifié d'un petit langage d'expressions en Lean](../../x86-model/x86-demo/README.md), pendant de celui en Rattle, montre comment prouver des programmes contre le modèle.

## Pour commencer

- Pour écrire des programmes Rattle, [compilez le compilateur](../../rattle/README.md#building-from-source) et lisez [le guide](../../rattle/docs/GUIDE.md).
- Pour apprendre AnTT, lisez [l'introduction](../../antt/docs/primer.md).
- Pour travailler avec un modèle d'IA, donnez-lui [les skills](../../skills). Ils suivent le format Agent Skills : vous pouvez les copier dans le dossier de skills de votre outil.
- Pour exécuter des binaires sur le modèle de processeur x86, suivez [ses instructions de compilation](../../x86-model/README.md#building) et regardez [les applications de démonstration](../../x86-model/x86-examples/README.md).

## Considérations de sécurité

[Le modèle de menaces](../../rattle/docs/THREAT_MODEL.md) énumère la base de confiance et les failles connues. [Le README d'AnTT](../../antt/README.md#trusted-base) décrit la base de confiance du vérificateur de preuves.

- AnTT et Rattle ont tous deux des failles connues, et il peut y en avoir d'autres. N'utilisez aucun des deux en production.
- L'amorçage de la chaîne d'outils Rattle dépend d'AnTT, actuellement non vérifié, qui utilise lui-même la chaîne Rust. Les théorèmes sur le compilateur de Rattle ne s'appliquent pas strictement à l'exécutable `rattle`, qui lie statiquement AnTT et musl.
- Nos preuves s'arrêtent à un modèle de x86 et de Linux, dont la conformité au réel est testée, non prouvée. Il fait des hypothèses sur son environnement que rien ne vérifie à l'exécution. Par exemple, il suppose que le processeur et le noyau sont sans bug, qu'aucun débogueur n'est attaché et que personne (programme compris) n'écrit dans sa mémoire via `/proc`. Voyez [le résumé du modèle de menaces](../../rattle/docs/THREAT_MODEL.md#the-machine) et les listes complètes d'hypothèses pour [Linux](../../x86-model/x86-user/docs/CLAIM.md) et [le processeur](../../x86-model/x86/docs/CLAIM.md).
- Une vérification ne protège pas contre des fichiers de build hostiles ou des caches falsifiés. Ne partagez pas le cache d'AnTT ou de Bazel avec des personnes ou des tâches non fiables.
- Rattle ne garantit rien pour un programme compilé sans preuves.
- Les scripts des dossiers `tools` et `tests` sont réservés à des entrées fiables.

## Questions ouvertes

- **Effets** : les contrats peuvent dire quels appels système fait une fonction et si elle peut paniquer ou ne pas terminer, mais chaque énoncé a son propre mécanisme. Peut-on les unifier par un système d'effets dans le langage de surface ?
- **Lisibilité des contrats** : comment rendre les contrats lisibles pour qui ne connaît pas AnTT ? Et comment concevoir le « puits de la réussite » pour adopter les méthodes formelles ?
- **Prouver l'absence d'arrêt brutal avec débordements de pile et de tas** : la sémantique de Rattle les modélise, mais n'offre pas encore de moyen de les exclure. Comment exprimer les limites de ressources dans les contrats et les transmettre au back-end optimisant ?
- **Prouver la vivacité et le temps constant** : nous pouvons prouver la terminaison, mais pas la vivacité ni les propriétés de sécurité liées au temps ou aux canaux auxiliaires.
- **Prouver la FFI** : les appels au C prennent leur contrat déclaré pour axiome, et aucun théorème ne couvre l'exécutable obtenu. Peut-on composer facilement des théorèmes entre langages ?
- **Rattle pour le développement de noyaux** : idéal pour les noyaux à haute assurance, Rattle a toutefois besoin d'une cible autonome, d'un modèle du matériel et de stubs assembleur hors convention d'appel.
- **Plus de cibles** : comment prouver des crates de bibliothèque sur plusieurs architectures et systèmes ? Nous ne prenons en charge que Linux x86-64 sans glibc.
- **Passage à l'échelle de la vérification** : Rattle vérifie aujourd'hui un seul processus Linux utilisateur. Comment atteindre des théorèmes sur de grands systèmes distribués ?
- **Adoption progressive** : comment faciliter l'adoption progressive de Rattle dans un graphe de crates Rust existant et depuis d'autres écosystèmes comme JavaScript, la JVM et .NET ?
- **Chaîne d'outils et gestion de paquets** : Rattle suppose aujourd'hui une organisation en monorepo pilotée par Bazel et ne fournit aucun registre de paquets.

## Remerciements

Rattle s'appuie sur des décennies de travaux de la communauté des langages de programmation. Nous devons le plus à :

- **Rust** : la syntaxe, le système de types, la MIR et la bibliothèque standard de Rattle suivent Rust, et notre vérificateur d'emprunts suit Polonius. Notre conception du pinning vient des articles de withoutboats, surtout Pinned Places (withoutboats, 2024).
- **RustBelt et ses successeurs** : notre logique de programmes s'appuie sur Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) et sa suite (Gäher et al., OOPSLA 2026), et Nola (Matsushita et al., PLDI 2025).
- **Sémantique** : la sémantique de la MIR s'inspire de MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) et VIP (Lepigre et al., POPL 2022).
- **Terminaison et absence d'interblocage** : nous suivons Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) et Ghost Signals (Reinhard et al., CAV 2021).
- **Compilation vérifiée** : les preuves de notre back-end suivent les articles sur CompCert (Leroy, CACM 2009) et Concurrent CompCert (Cuellar et al., Princeton TR 2020), ainsi que Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Compilateurs et environnements d'exécution** : nous reprenons l'approche des génériques de Swift, de nombreuses optimisations de LLVM, la conception orientée données du compilateur de Zig et celle de l'allocateur de Mimalloc (Leijen et al., APLAS 2019).
- **Théorie des types** : AnTT implémente la Cartesian cubical type theory (Angiuli et al., MSCS 2021) avec des types inductifs supérieurs (Cavallo et al., POPL 2019). Il s'inspire de cooltt, redtt, Agda et des cctt et smalltt d'András Kovács, et ses bibliothèques suivent Lean et Mathlib.
- **Modélisation du processeur et de la mémoire** : nous implémentons une sémantique opérationnelle non déterministe standard des processeurs x86. La sémantique des instructions repose sur les manuels d'Intel et d'AMD et sur la synthèse de données expérimentales observées, à la manière de Stratified Synthesis (Heule et al., PLDI 2016). Nous implémentons le modèle mémoire x86-TSO (Sewell et al., CACM 2010).

Voyez les [travaux connexes de Rattle](../../rattle/RELATED_WORK.md), les [sources d'AnTT](../../antt/docs/sources.md) et [les notices](../../NOTICE) pour les listes complètes.

## Merci

Merci à [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) et [Latchkey](https://latchkey.dev) de soutenir Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Licence

Copyright 2026 Anthropic PBC

Le code est sous [Apache License 2.0](../../LICENSE), sauf mention contraire du fichier `NOTICE` ou de licence d'un dossier. [`NOTICE`](../../NOTICE) liste les mentions relatives au travail d'autrui.
