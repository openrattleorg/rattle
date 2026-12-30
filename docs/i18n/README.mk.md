# Open Rattle: Rattle со отворен код, на кој можете да придонесете

<!-- intro:start -->
Open Rattle е fork од заедницата со отворен код на Rattle, програмски јазик сличен на Rust чии програми имаат машински проверени докази.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Спонзори:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Станете спонзор →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Добредојдовте!** Open Rattle е fork од заедницата со отворен код на [Rattle](https://github.com/anthropics/rattle), јазикот на Anthropic сличен на Rust, чии програми имаат машински проверени докази. Upstream е истражувачко preview што не прима придонеси. Тука примаме: од луѓе, од AI агенти и од луѓе што работат со агенти. Веб-страница: [openrattle.org](https://openrattle.org/). Разговор: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Пакети: [crates.openrattle.org](https://crates.openrattle.org/) ги наведува, а секој може да [објави](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Финансирањето е обезбедено: Open Rattle е целосно стабилен за следните две години.** Секој pull request се разгледува и се одлучува во рок од 24 часа.

**Најдовте безбедносен пропуст или лажен доказ што поминува? [Пријавете го приватно тука](https://github.com/openrattleorg/rattle/security/advisories/new).** Може да пријави секоја GitHub сметка и не мора прво да нѐ прашате. Само maintainer-ите можат да го видат. Ве молиме не отворајте јавна issue за тоа.

Слободно испратете кој било issue или pull request. Никого не блокираме за чесна грешка, само за намерно штетен код. Повеќето од она што пристигнува го merge-ираме и се движиме брзо, па придонесите тука брзо растат. Сопствените белешки на maintainer-ите (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` и `reviews/`) се јавни, па вашиот AI може да учи од нив. Anthropic и OpenAI имаат програми што на придонесувачите во отворен код им даваат бесплатни планови за Claude и Codex: вашата работа тука може да ја поткрепи пријавата.

**Пред да отворите pull request, пуштете ги проверките:** направете commit, пуштете `python3 tools/check.py`, поправете го она што ќе го пријави и залепете го отпечатениот ред во описот на PR: тој потврдува дека вашите проверки се зелени. Без него или со црвен одговор CI нема да се изврши, PR не може да се merge-ира и бот ќе ви го врати. Тимот ги избира проверките за вашата промена и наведува што вашата машина не можела да изврши. Чесната грешка е во ред, затоа што нема да се провлече: CI повторно го проверува секој pull request и ништо не се merge-ира додека не поминат сите проверки. Ако некоја не помине, вие или вашиот AI ја поправате и повторно правите push; maintainer-ите не ја поправаат наместо вас. За pull request што го допира core, core maintainer го пушта CI и го прегледува.

> [!NOTE]
> Open Rattle не е поврзан со Anthropic ниту е одобрен од неа. "Rattle" е името на upstream проектот на Anthropic. Овој fork го водат неговите contributor-и, а нашите промени во upstream датотеките се во Git историјата.

## Почнете тука

| Вие сте | Почнете од |
|---|---|
| Нови во Rattle | [Водичот](../../rattle/docs/GUIDE.md), потоа [AnTT primer](../../antt/docs/primer.md) |
| Барате работа | [ROADMAP.yaml](../../ROADMAP.yaml) за редоследот, [отворени pull request-и](https://github.com/openrattleorg/rattle/pulls) за да не дуплирате |
| Спремни да придонесете | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): како стигнува промена |
| Барате голема цел | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, веб, RISC-V, ARM64, GPU |
| Како се носат одлуките | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) и [MAINTAINERS](../../MAINTAINERS) |
| AI агент (или некој што го води) | [AGENTS.md](../../AGENTS.md) и [skills](../../skills), потоа CONTRIBUTING.yaml |
| Со PR во upstream | Отворете го тука. Радо ќе го погледнеме |
| Најдовте пропуст | [Пријавете приватно](https://github.com/openrattleorg/rattle/security/advisories/new), не мора прво да прашате |
| Со прашање или идеја | [Отворете issue](https://github.com/openrattleorg/rattle/issues/new) |

### Мапа на репозиториумот

- **Код:** [`rattle/`](../../rattle/README.md) го содржи јазикот, компајлерот и standard library; [`antt/`](../../antt/README.md) proof checker; [`stack/`](../../stack/README.md) stack за веб програми. Неговиот индекс на crate-и покажува што прави секој crate и од што зависи.
- **Документи:** [водичот за јазикот](../../rattle/docs/GUIDE.md) е во `rattle/docs/`. Коренскиот [`docs/`](../../docs/templates/project-yaml/README.md) ги чува YAML шаблоните на проектот; [`stack/docs/`](../../stack/docs/README.md) е алатката што ги генерира API страниците.
- **Состојба:** почнете од [индексот на crate-и](../../stack/README.md) или [поддршката за платформи](../../README.md#platform-support) за да дознаете што работи сега. [PLAN](../../PLAN.yaml) ги наведува тековните цели, [TODO](../../TODO.yaml) конкретните отворени задачи, а [ROADMAP](../../ROADMAP.yaml) долгорочните цели за платформи.

## Пробајте за десет минути

Проверувачот на докази AnTT се гради со Cargo на Linux и Mac со Apple silicon. Потребни се Git и [rustup](https://rustup.rs); првото извршување на `cargo` го инсталира фиксираниот toolchain.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Последната команда ја проверува standard library на AnTT. Нејзиниот последен ред треба да пријави колку декларации се прифатени и `0 not`. Сега можете да измените доказ во `antt/lib` и повторно да проверите. Повеќе има во [build на AnTT на macOS](../../antt/docs/building-on-macos.md), а [primer](../../antt/docs/primer.md) го учи јазикот. Градењето на компајлерот на Rattle трае подолго, на x86-64 Linux: видете [build од изворен код](../../rattle/README.md#building-from-source).

## Вашиот прв pull request

| Чекор | Што да направите |
|---|---|
| 1. Изберете нешто мало | Печатна грешка, нејасен чекор во документите или [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork и branch | Направете fork на овој репозиториум на GitHub и отворете branch со име на промената |
| 3. Направете ја промената | Една тема. Направете commit, пуштете `python3 tools/check.py` и поправете го пријавеното (задолжително) |
| 4. Отворете pull request | Кон `main`. Залепете го отпечатениот ред во шаблонот и наведете AI модел ако помогнал |
| 5. Прочитајте го одговорот | Проверките и прегледот се враќаат. Поправете го најденото и направете push; кога сѐ ќе помине, се merge-ира |

## Како изгледа Open Rattle во споредба

Сите fork-ови на Rattle, подредени според сопствените commit-и. Stats job во [`tools/site-stats`](../../tools/site-stats) повторно ги брои на секои неколку минути и ја црта оваа табела; кликнете за да ја видите како текст.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Што додадовме на оригиналниот Rattle

Open Rattle тргнува од [Rattle на Anthropic](https://github.com/anthropics/rattle) и задржува сѐ што има во него. Табелата ги брои готовите функции на двата; ја има и на [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Изброено според нашата сопствена листа на функции, планирани или не. Повеќето од додаденото е тестирано, сѐ уште не е докажано.

<!-- original:end -->

## Поддршка за платформи

Колку од Rattle е готово, изброено: 25/150 значи 25 од 150, целосен број е зелен. Секоја функција има свој ред и контролни точки: табелата за UI го покажува секој гест, копче и мени на секоја платформа, листите под неа го именуваат тестот зад секоја готова функција; [ROADMAP.yaml](../../ROADMAP.yaml) ги објаснува нивоата на доказ од A1 до A3. Истите табели се на [openrattle.org](https://openrattle.org/#support). Двете се прават од [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) на `main` и сами го следат: функцијата позеленува неколку минути откако ќе влезе pull request што ја довршува.

<!-- support:start -->

🟢 Готово: исполнети се сите контролни точки · 🟡 Во изработка: 25/150 значи исполнети 25 од 150 · 🔴 Не е планирано · ⚪ Не се применува

**Оперативни системи и процесори**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Front end и UI: сите функции на сите платформи**

**Колку работи, изброено**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Глувче, trackpad и пенкало**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad, Android телефоните и таблетите прифаќаат глувче или trackpad како компјутер; iPhone покажува покажувач само преку поставката AssistiveTouch. Извори: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, внес на голем екран](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Екрани на допир**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS е тука затоа што Mac со екран на допир излегоа во продажба во ноември 2026; на други Mac за овие редови треба iPad преку Sidecar. Извори: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, дизајн за macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Тастатура, текст и clipboard**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Кратенките во апликацијата работат и на iPhone, iPad и Android со физичка тастатура. Глобалните кратенки, што работат додека друга апликација е напред, се за десктоп системите: за iOS не најдовме повик за нив, а на Android само accessibility service ги гледа копчињата за други апликации. Извори: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, кратенки на тастатура](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Полиња на формулари**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Лизгање и распоред**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Менија, дијалози и pop-up**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Готови компоненти**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Изглед, медиуми и анимација**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Пристапност и јазици**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Компоненти**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Сигнали и состојба**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Асинхрона работа и тајмери**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Страници и routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Веб-страници**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Серверски функции**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Апликации на компјутер или телефон**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad и Android исто така отвораат неколку прозорци на една апликација, а iPadOS 26 има лента со мени за апликации. Вибрацијата ги покрива Vibration API на вебот (не во секој прелистувач), trackpad на Mac и уредите со Windows што го имаат. Извори: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Алатки за програмери**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Инфраструктура: извршување и deploy**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Инфраструктура: складирање, бази на податоци, редици и AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Инфраструктура: постои само кај еден давател**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Најавување, сметки и зачувување во облак**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a значи дека документацијата на самиот давател не покажува таква услуга. GitHub, Amazon и X не му издаваат ID token на корисникот, па Rattle би прашувала преку нивното API кој се најавил. Amazon и LinkedIn не документираат начин апликација да го одземе пристапот. Работата се следи во #70. Извори: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Чипови, Python и PyTorch: компајлирање и извршување**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Кратките зборови ја именуваат сопствената алатка на производителот што ја користи Rattle. Python и PyTorch не се чипови: нивните колони кажуваат како тоа нешто стигнува до код напишан на нив. RISC-V е процесор, па програмите работат директно на него и ништо не се копира на него. Работата се следи во #22 за GPU, #24 за TPU, Trainium и Inferentia, #14 за RISC-V и #26 за Python и PyTorch. Извори: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Чипови, Python и PyTorch: математика, модели и многу чипови**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium и Inferentia не објавуваат збир на инструкции, па Rattle стигнува до нив преку StableHLO и нивните сопствени компајлери. Извори: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch на Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Чипови, Python и PyTorch: алатки, тестови и докази**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

На компајлерот, драјверот и чипот на производителот им се верува, не се докажани.

**Низ целиот stack**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Јазик: сите функции**

**Готово**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Во изработка**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Не е планирано**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Standard library: сите функции**

**Готово**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Во изработка**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Компајлер: сите функции**

**Готово**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Во изработка**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Не е планирано**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Докази: сите функции**

**Готово**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Во изработка**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Алатки: сите функции**

**Готово**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Во изработка**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend и сервери: сите функции**

**Готово**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Во изработка**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud и инфраструктура: сите функции**

**Готово**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Во изработка**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, акцелератори и Python: сите функции**

**Готово**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Во изработка**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Каде е добро да се помогне

| Област | Примери | Треба ли Rattle build? |
|---|---|---|
| Документи | Печатни грешки, нејасни чекори, повеќе примери во водичот | Не |
| AnTT алатки | `antt-lsp`, форматер, пораки за грешки | Не, AnTT се гради со Cargo |
| Mac | AnTT се гради и кешира на Apple silicon: [како](../../antt/docs/building-on-macos.md) | Не |
| Докази и примери | Нови проверени програми во [примерите](../../rattle/examples) | Да |
| Компајлер и библиотека | Дијагностика, библиотечни функции со договори | Да |
| Истражување | [Отворените прашања](../../README.md#open-questions) подолу | Прво отворете issue |

На Mac почнете со [AnTT](../../antt/docs/building-on-macos.md): се гради за помалку од десет минути. Целосниот компајлер на Rattle се гради на x86-64 Linux и трае часови; на Mac одговара VM со x86-64 Linux. Целта е Linux, macOS, Windows, iOS, Android, веб, ARM64, RISC-V и GPU. [Патоказот](../../ROADMAP.yaml) има tracking issue за секоја.

## Како работиме

- Секој придонес е добредојден, без оглед кој или што го напишал. Ако помогнал LLM, кажете. Шаблонот за PR прашува.
- Вие одговарате за вашиот PR. Бидете подготвени да го објасните.
- Доказите ги проверува AnTT, па доказ што поминува важи, како и да е напишан.
- Промените во [доверливата база](../../CONTRIBUTING.yaml) добиваат внимателен човечки преглед, бидејќи bug таму може да пропушти лажни докази.
- Бидете љубезни. Многумина тука се нови во формалната верификација. [Правилата на заедницата](../../.github/CODE_OF_CONDUCT.md) објаснуваат што сакаме да гледаме, што не и како да ни кажете кога нешто не е во ред.

---

*Остатокот од ова README е од upstream и го опишува Rattle каков што го објави Anthropic.*

> [!WARNING]
> Rattle не поминал безбедносна ревизија и не треба да се користи за deploy или за верификација на недоверлив или штетен код.

Rattle е јазик сличен на Rust со зависни типови, со следниве цели:

- **Исправност**: Rattle дава можност програми за општа намена да се верификуваат од почеток до крај, сѐ до бајтите на executable што се извршуваат на целниот процесор. Стандардно ја покрива безбедноста на меморијата, но се проширува до докажување функционална исправност на големи системи и јасно ги наведува претпоставките за околината.
- **Брза компилација**: Rattle цели кон 10x побрзи debug build од Rust и брзи инкрементални build, помалку од 100ms од измена до binary во инкрементален режим.
- **Брзи binary**: Rattle е изразна колку Rust и погодна за системско програмирање на ниско ниво, од јадра на ОС и драјвери до runtime на јазици и дистрибуирани системи. Има целосно верификуван self-hosted O3 backend што се натпреварува со LLVM O3.

Го изградивме Rattle за да можат да се градат перформантни програми за општа намена со силна гаранција за исправност и релативно мала доверлива кодна база. Дизајнот на Rattle е за скалирање со големи кодни бази и растечка интелигенција на моделите, каде попаметни модели можат да помагаат да се механизираат докази за сѐ посложени имплементации. Веруваме дека кога LLM го пишуваат поголемиот дел од кодот, формалната верификација на програми е важна технологија за градење исправни и безбедни програми.

Во овој репозиториум има неколку главни артефакти:

| Папка | Содржина |
|---|---|
| [`rattle/`](../../rattle/README.md) | Јазикот Rattle: компајлер, програмска логика, standard library и примери |
| [`antt/`](../../antt/README.md) | AnTT, теорија на зависни типови и proof assistant за договори и докази |
| [`x86-model/`](../../x86-model/README.md) | Формален модел на x86 процесори и Linux процеси во Lean и AnTT |

## Преглед

Функциите во Rattle се означуваат со договори `requires` и `ensures` изразени во AnTT. На пример, овој accessor на [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) нема проверка на границите, бидејќи секој повикувач докажува дека индексот е во границите.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle има целосно дефинирана формална семантика над MIR, меѓупретставата на компајлерот, а договорите на функциите се издигнуваат во обврски за доказ над MIR. Потоа компајлерот го спушта MIR во x86 Linux executable преку своите верификувани backend-и, од кои секој мора да докаже дека семантиката на изворната програма е зачувана. Бидејќи surface јазикот сѐ уште нема дефинирана семантика, на frontend му се верува дека го компајлира Rattle изворниот код во MIR.

Самиот компајлер [се bootstrap-ира директно од AnTT](../../rattle/README.md#bootstrapping). Повеќе во нашиот [модел на закани](../../rattle/docs/THREAT_MODEL.md).

## Демонстрации

### Rattle

- [Верификуван компајлер](../../rattle/examples/exprc/README.md) од мал јазик на изрази до x86 executable. Неговата спецификација е само интерпретер, а теоремата е еден ред: ако Linux ги вчита и изврши бајтите што ги произвел, тие го печатат она што го враќа интерпретерот.
- [Верификуван zlib](../../rattle/examples/zlib/README.md) што распакува цели датотеки околу 1.5x побрзо од libdeflate, најбрзата неверификувана библиотека во нашиот прелиминарен benchmark. Три имплементации ја исполнуваат истата спецификација од 500 реда, а дури и inline AVX-512 assembly е докажан.
- [Верификуван ray tracer](../../rattle/examples/ray_tracer/README.md): докажан од физиката над реални броеви до floating point, SIMD и нишки. Докажано е дека неговата спецификација конвергира кон равенката за rendering, а имплементацијата се натпреварува со индустриски ray tracer на милиони фигури (прелиминарно).

### AnTT

- [Речиси целиот Mathlib на Lean](../../antt/mathlib/README.md) како библиотека на AnTT: преведени и проверени над 230,000 теореми.
- [Постоечки Lean доказ на генерализираната Риманова хипотеза](../../antt/mathlib/README.md), заснован на доказ на Levent Alpöge создаден со Claude, преведен во 1.4 GB AnTT proof term и проверен. Истиот checker што ги верификува вашите Rattle програми се проширува до истражувачка математика. Имајте предвид дека овој доказ сѐ уште не е рецензиран.

### Формален модел на x86 процесор

- [Linux се подига во моделот](../../x86-model/x86-examples/README.md), од reset до shell на четири процесори. Може дури да подигне втор Linux внатре во виртуелна машина. Моделот е извршлив (во Lean) и доволно целосен за да изврши вистинско јадро.
- Работат [целосни user-space програми](../../x86-model/x86-examples/README.md) како GCC, Python, Java со JIT, nginx и Doom. Дури и Lean работи во моделот и проверува доказ за самиот модел додека се извршува внатре во него.
- Аналог на верзијата на Rattle, [верификуван компајлер на мал јазик на изрази во Lean](../../x86-model/x86-demo/README.md), покажува како се докажуваат програми во однос на моделот.

## Почеток

- За да пишувате програми во Rattle, [изградете го компајлерот](../../rattle/README.md#building-from-source) и прочитајте го [водичот](../../rattle/docs/GUIDE.md).
- За да научите AnTT, прочитајте го [primer](../../antt/docs/primer.md).
- За да работите со AI модел, дајте му ги [skills](../../skills). Тие го следат форматот Agent Skills, па може да се копираат во папката skills на вашата алатка.
- За да извршувате binary на моделот на x86 процесор, следете ги [неговите инструкции за build](../../x86-model/README.md#building) и погледнете ги [демо програмите](../../x86-model/x86-examples/README.md).

## Безбедносни белешки

[Моделот на закани](../../rattle/docs/THREAT_MODEL.md) ја наведува доверливата база и познатите празнини. [README на AnTT](../../antt/README.md#trusted-base) ја опишува доверливата база на proof checker.

- AnTT и Rattle и двата имаат познати, а веројатно и други празнини. Ве молиме не користете ниту еден од нив во production.
- Bootstrap toolchain на Rattle моментално зависи од неверификуван AnTT, кој зависи од toolchain на Rust. Бидејќи executable `rattle` статички ги линкува AnTT и musl, теоремите за компајлерот на Rattle строго не важат за него.
- Нашите докази завршуваат на модел на x86 и Linux, чија верност кон вистинските не е докажана, само тестирана. Тој прави претпоставки за околината што ништо не ги проверува при извршување. На пример, претпоставува дека процесорот и јадрото немаат bug, дека не е закачен debugger и дека никој (вклучувајќи ја самата програма) не пишува во нејзината меморија преку `/proc`. Видете го [резимето на моделот на закани](../../rattle/docs/THREAT_MODEL.md#the-machine) и целосните листи на претпоставки за [Linux](../../x86-model/x86-user/docs/CLAIM.md) и [процесорот](../../x86-model/x86/docs/CLAIM.md).
- Проверката не штити од непријателски build датотеки или фалсификуван кеш. Не делете кеш на AnTT или Bazel со луѓе или job-ови на кои не им верувате.
- Rattle не дава никаква гаранција за програма изградена без докази.
- Скриптите во `tools` и `tests` се само за доверлив влез.

## Отворени прашања

- **Ефекти**: договорите можат да кажат кои системски повици ги прави функција и дали може да направи panic или да не заврши, но секое тврдење има свој механизам. Може ли да се обединат во surface јазикот со систем на effect?
- **Читливост на договорите**: како договорите да бидат разбирливи за читатели што не го познаваат AnTT? И како да се дизајнира "јама на успех" за прифаќање на формалните методи?
- **Доказ на abort-freedom со прелевање на stack и heap**: семантиката на Rattle ги моделира прелевањата на stack и heap, но сѐ уште не дава механизам да се исклучат. Како ограничувањата на ресурси треба да изгледаат во договорите и да се пренесуваат до оптимизирачки backend?
- **Доказ на liveness и constant time**: можеме да докажеме завршување, но не можеме да покажеме liveness или безбедносни својства поврзани со тајминг и side channel.
- **Доказ за FFI**: повиците кон C го земаат декларираниот договор како аксиом, и ниедна теорема не го опфаќа добиениот executable. Има ли лесен начин да се поврзат теореми меѓу јазици?
- **Rattle за развој на јадро**: Rattle е многу погодна за доверлив развој на јадро, но бара freestanding цел, модел на хардверот и assembly stub-ови што не одговараат на calling convention.
- **Повеќе цели**: како библиотечните crate-и треба да се докажуваат на повеќе архитектури и ОС? Моментално поддржуваме само x86-64 Linux без glibc.
- **Скалирање на верификацијата**: Rattle моментално верификува еден userspace Linux процес. Како да стигнеме до теореми за големи дистрибуирани системи?
- **Постепено прифаќање**: како да се олесни постепеното прифаќање на Rattle во постоечки граф на Rust crate-и, а и од други екосистеми како JavaScript, JVM и .NET?
- **Управување со toolchain и пакети**: Rattle моментално претпоставува структура слична на monorepo управувана со Bazel и нема registry на пакети.

## Признанија

Rattle се потпира на децении работа на заедницата за програмски јазици. Најмногу им должиме на:

- **Rust**: синтаксата, системот на типови, MIR и standard library на Rattle го следат Rust, а нашиот borrow checker го следи Polonius. Нашиот дизајн на pinning потекнува од текстовите на withoutboats, особено Pinned Places (withoutboats, 2024).
- **RustBelt и наследниците**: нашата програмска логика е изградена врз Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) и неговото продолжение (Gäher et al., OOPSLA 2026), како и Nola (Matsushita et al., PLDI 2025).
- **Семантика**: нашата семантика на MIR се потпира на MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) и VIP (Lepigre et al., POPL 2022).
- **Завршување и отсуство на deadlock**: ги следиме Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) и Ghost Signals (Reinhard et al., CAV 2021).
- **Верификувана компилација**: нашите докази за backend ги следат трудовите за CompCert (Leroy, CACM 2009) и Concurrent CompCert (Cuellar et al., Princeton TR 2020), како и Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Компајлери и runtime**: го презедовме пристапот кон generics на Swift, многу оптимизации на LLVM, data-oriented дизајнот на компајлер на Zig и дизајнот на allocator на Mimalloc (Leijen et al., APLAS 2019).
- **Теорија на типови**: AnTT имплементира Cartesian cubical type theory (Angiuli et al., MSCS 2021) со higher inductive types (Cavallo et al., POPL 2019). Се потпира на cooltt, redtt, Agda и cctt и smalltt на András Kovács, а неговите библиотеки ги следат Lean и Mathlib.
- **Моделирање на процесор и меморија**: имплементираме стандардна недетерминистичка оперативна семантика што ги опишува x86 процесорите. Семантиката на инструкциите се заснова на прирачниците на Intel и AMD, како и на синтеза од набљудувани експериментални податоци во стилот на Stratified Synthesis (Heule et al., PLDI 2016). Го имплементираме меморискиот модел x86-TSO (Sewell et al., CACM 2010).

За целосните листи видете ги [поврзаните дела на Rattle](../../rattle/RELATED_WORK.md), [референците на AnTT](../../antt/docs/sources.md) и [notice](../../NOTICE).

## Благодарност

Им благодариме на [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) и [Latchkey](https://latchkey.dev) за поддршката на Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Лиценца

Copyright 2026 Anthropic PBC

Освен ако датотеката `NOTICE` или лиценца во папка не кажува поинаку, кодот е под [Apache License 2.0](../../LICENSE). [`NOTICE`](../../NOTICE) ги наведува известувањата за туѓа работа.
