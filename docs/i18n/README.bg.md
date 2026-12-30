# Open Rattle: Rattle с отворен код, към който можете да допринесете

<!-- intro:start -->
Open Rattle е общностното разклонение с отворен код на Rattle – подобен на Rust език за програмиране, чиито програми носят машинно проверени доказателства.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Спонсори:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Станете спонсор →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Добре дошли!** Open Rattle е общностното разклонение с отворен код на [Rattle](https://github.com/anthropics/rattle) – подобния на Rust език от Anthropic, чиито програми идват с машинно проверени доказателства. Оригиналът е изследователска предварителна версия, която не приема приноси. Тук приемаме: от хора, от ИИ агенти и от хора, работещи с агенти. Уебсайт: [openrattle.org](https://openrattle.org/). Чат: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Пакети: [crates.openrattle.org](https://crates.openrattle.org/) ги изброява; всеки може да [публикува свой](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Финансирането е осигурено: Open Rattle е напълно устойчив за следващите две години.** Всяка заявка за сливане се проверява и получава решение до 24 часа.

**Намерихте дупка в сигурността или невярно доказателство, което минава? [Докладвайте поверително тук](https://github.com/openrattleorg/rattle/security/advisories/new).** Всеки акаунт в GitHub може да изпрати такъв доклад и не е нужно първо да ни питате. Виждат го само поддръжниците. Моля, не отваряйте публична задача за това.

Изпращайте свободно всякакви задачи и заявки за сливане. Никога не забраняваме никого за честна грешка, само за умишлено зловреден код. Сливаме повечето от изпратеното и действаме бързо, така че тук приносите се натрупват скоро. Бележките на поддръжниците (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` и `reviews/`) са публични, за да може вашият ИИ да учи от тях. Anthropic и OpenAI имат програми, които дават на сътрудниците в отворен код безплатни планове за Claude и Codex: работата ви тук може да подкрепи кандидатурата ви.

**Пуснете проверките, преди да отворите заявка за сливане:** направете commit, изпълнете `python3 tools/check.py`, поправете каквото докладва и поставете отпечатания ред в описанието на заявката: той заявява, че проверките ви са зелени. Без него или при червен резултат CI не тръгва, заявката не може да се слее и бот ви я връща. Командата избира проверките според промененото и изброява какво вашата машина не е могла да изпълни. Честна грешка не е проблем, защото не може да мине: CI проверява наново всяка заявка и нищо не се слива, докато всички проверки не минат. Когато някоя се провали, вие или вашият ИИ я поправяте и изпращате отново; поддръжниците не я поправят вместо вас. Основен поддръжник пуска CI за заявка, която засяга ядрото, и я преглежда.

> [!NOTE]
> Open Rattle не е свързан с Anthropic, нито е одобрен от тях. „Rattle“ е името на оригиналния проект на Anthropic. Това разклонение се води от своите сътрудници, а промените ни по оригиналните файлове са в историята на Git.

## Започнете оттук

| Вие сте | Започнете с |
|---|---|
| Нови в Rattle | [Ръководството](../../rattle/docs/GUIDE.md), после [въведението в AnTT](../../antt/docs/primer.md) |
| Търсите какво да правите | Вижте [ROADMAP.yaml](../../ROADMAP.yaml) за реда и [отворените заявки](https://github.com/openrattleorg/rattle/pulls), за да не дублирате работа |
| Готови да допринесете | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): как влиза една промяна |
| Търсите голяма цел | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, уеб, RISC-V, ARM64, GPU |
| Как се взимат решенията | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) и [MAINTAINERS](../../MAINTAINERS) |
| ИИ агент (или управлявате такъв) | [AGENTS.md](../../AGENTS.md) и [skills](../../skills), после CONTRIBUTING.yaml |
| Имате заявка към оригинала | Отворете я тук. С радост ще я прегледаме |
| Открили сте дупка в сигурността | [Докладвайте поверително](https://github.com/openrattleorg/rattle/security/advisories/new), без да питате |
| Имате въпрос или идея | [Отворете задача](https://github.com/openrattleorg/rattle/issues/new) |

### Карта на хранилището

- **Код:** [`rattle/`](../../rattle/README.md) съдържа езика, компилатора и стандартната библиотека; [`antt/`](../../antt/README.md) е проверката на доказателства; [`stack/`](../../stack/README.md) е стекът за уеб приложения. Индексът на crate-овете му показва какво прави всеки и от какво зависи.
- **Документация:** [Ръководството за езика](../../rattle/docs/GUIDE.md) е в `rattle/docs/`. Коренната [`docs/`](../../docs/templates/project-yaml/README.md) съдържа YAML шаблоните на проекта; [`stack/docs/`](../../stack/docs/README.md) е инструментът, който генерира страниците на API.
- **Състояние:** Започнете с [индекса на crate-овете](../../stack/README.md) или [поддръжката на платформи](../../README.md#platform-support) за това, което работи сега. [PLAN](../../PLAN.yaml) изброява текущите цели, [TODO](../../TODO.yaml) – конкретните отворени задачи, а [ROADMAP](../../ROADMAP.yaml) – дългосрочните платформени цели.

## Пробвайте за десет минути

AnTT, проверката на доказателства, се компилира с Cargo на Linux и на Mac с Apple silicon. Нужни са Git и [rustup](https://rustup.rs); първото изпълнение на `cargo` инсталира фиксирания toolchain.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Последната команда проверява стандартната библиотека на AnTT. Последният ѝ ред трябва да казва колко декларации са приети и `0 not`. Сега можете да промените доказателство в `antt/lib` и да го проверите отново. [Компилиране на AnTT на macOS](../../antt/docs/building-on-macos.md) има подробностите, а [въведението](../../antt/docs/primer.md) преподава езика. Компилаторът на Rattle се компилира по-дълго, на x86-64 Linux: вижте [компилиране от изходен код](../../rattle/README.md#building-from-source).

## Вашата първа заявка за сливане

| Стъпка | Какво да направите |
|---|---|
| 1. Изберете нещо малко | Печатна грешка, неясна стъпка в документ или [добра първа задача](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork и клон | Направете fork на хранилището в GitHub и клон с име според промяната |
| 3. Направете промяната | Една тема. Commit, `python3 tools/check.py` и поправете докладваното (задължително) |
| 4. Отворете заявката | Към `main`. Сложете отпечатания ред в шаблона и кажете кой ИИ модел е помогнал, ако е имало |
| 5. Прочетете отговора | Идват проверки и преглед. Поправете и изпратете отново; слива се, щом всичко мине |

## Как се сравнява Open Rattle

Всички разклонения на Rattle по собствените им commit-и. Задачата за статистика в [`tools/site-stats`](../../tools/site-stats) брои наново и преначертава тази таблица на всеки няколко минути; щракнете върху нея за същата таблица като текст.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Какво добавихме към оригиналния Rattle

Open Rattle тръгва от [Rattle на Anthropic](https://github.com/anthropics/rattle) и запазва всичко, което имаше. Тази таблица брои готовите функции и на двата; таблицата е и на [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Преброено по нашия списък с функции, планирани или не. Повечето добавено от нас е тествано, но още не е доказано.

<!-- original:end -->

## Поддръжка на платформи

Колко от Rattle е готово: 25/150 значи 25 от 150 са готови, а пълният брой е зелен. Всяка функция има свой ред и контролни точки: таблицата за интерфейса показва всяко щракване, клавиш и меню на всяка платформа, а списъците под нея назовават теста зад всяка готова функция; [ROADMAP.yaml](../../ROADMAP.yaml) обяснява нивата на доказване от A1 до A3. Същите таблици са на [openrattle.org](https://openrattle.org/#support). И двете се правят от [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) в `main` и го следват сами: функция позеленява минути след като заявката, която я завършва, бъде приета.

<!-- support:start -->

🟢 Готово: всяка контролна точка е изпълнена · 🟡 В разработка: 25/150 значи 25 от 150 са готови · 🔴 Не е планирано · ⚪ Не се прилага

**Операционни системи и процесори**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Клиентска част и интерфейс: всяка функция на всяка платформа**

**Колко работи, преброено**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Мишка, тракпад и писалка**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad и телефоните и таблетите с Android приемат мишка или тракпад като компютър; iPhone показва показалец само чрез настройката AssistiveTouch. Източници: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Сензорни екрани**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS е тук, защото Mac със сензорен екран излязоха в продажба през ноември 2026 г.; на други Mac тези редове изискват iPad, свързан със Sidecar. Източници: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Клавиатура, текст и клипборд**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Клавишните комбинации в приложение работят и на iPhone, iPad и Android с физическа клавиатура. Глобалните, които действат, когато отпред е друго приложение, са за настолни системи: не открихме извикване в iOS за тях, а на Android само услуга за достъпност вижда клавиши за други приложения. Източници: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Полета на формуляри**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Превъртане и оформление**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Менюта, диалози и изскачащи прозорци**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Готови компоненти**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Вид, медии и анимация**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Достъпност и езици**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Компоненти**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Сигнали и състояние**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Асинхронна работа и таймери**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Страници и маршрутизиране**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Уеб страници**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Сървърни функции**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Приложения на компютър или телефон**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad и Android също отварят няколко прозореца на едно приложение, а iPadOS 26 има лента с менюта за приложения. Вибрацията обхваща уеб API за вибрация (не във всеки браузър), тракпадите на Mac и устройствата с Windows, които я имат. Източници: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Инструменти за разработчици**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Инфраструктура: стартиране и внедряване**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Инфраструктура: съхранение, бази данни, опашки и ИИ**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Инфраструктура: само един доставчик го има**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Вход, акаунти и запис в облака**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a значи, че документацията на доставчика не показва такава услуга. GitHub, Amazon и X не дават ID token за потребител, затова Rattle ще пита техния API кой е влязъл. Amazon и LinkedIn не документират начин за отнемане на достъпа от програма. Работата се следи в #70. Източници: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Чипове, Python и PyTorch: компилиране и изпълнение**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Дребните думи назовават инструмента на производителя, който Rattle би ползвал. Python и PyTorch не са чипове: колоните им казват как същото стига до код, писан на тях. RISC-V е процесор, така че програмите работят директно на него и нищо не се копира към него. Работата се следи в #22 за GPU, #24 за TPU, Trainium и Inferentia, #14 за RISC-V и #26 за Python и PyTorch. Източници: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Чипове, Python и PyTorch: математика, модели и много чипове**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium и Inferentia не публикуват наборите си инструкции, затова Rattle ги достига чрез StableHLO и техните компилатори. Източници: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Чипове, Python и PyTorch: инструменти, тестове и доказателства**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

На компилатора, драйвера и чипа на производителя се вярва, не са доказани.

**През целия стек**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Език: всяка функция**

**Готово**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**В разработка**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Не е планирано**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Стандартна библиотека: всяка функция**

**Готово**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**В разработка**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Компилатор: всяка функция**

**Готово**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**В разработка**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Не е планирано**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Доказателства: всяка функция**

**Готово**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**В разработка**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Инструменти: всяка функция**

**Готово**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**В разработка**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend и сървъри: всяка функция**

**Готово**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**В разработка**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Облак и инфраструктура: всяка функция**

**Готово**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**В разработка**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, ускорители и Python: всяка функция**

**Готово**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**В разработка**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Добри места за помощ

| Област | Примери | Нужна ли е компилация на Rattle? |
|---|---|---|
| Документация | Печатни грешки, неясни стъпки, още примери в ръководството | Не |
| Инструменти за AnTT | `antt-lsp`, форматиране, съобщения за грешки | Не, AnTT се компилира с Cargo |
| Mac | AnTT се компилира и кешира на Apple silicon: [как](../../antt/docs/building-on-macos.md) | Не |
| Доказателства и примери | Нови верифицирани програми сред [примерите](../../rattle/examples) | Да |
| Компилатор и библиотека | Диагностика, библиотечни функции с договори | Да |
| Изследвания | [Отворените въпроси](../../README.md#open-questions) по-долу | Първо отворете задача |

На Mac започнете с [AnTT](../../antt/docs/building-on-macos.md): компилира се за около десет минути. Пълният компилатор на Rattle се компилира на x86-64 Linux и отнема часове; на Mac върши работа виртуална машина с x86-64 Linux. Целта е Linux, macOS, Windows, iOS, Android, уеб, ARM64, RISC-V и GPU. [Пътната карта](../../ROADMAP.yaml) има задача за проследяване за всяко.

## Как работим

- Всеки принос е добре дошъл, който и каквото и да го е написал. Кажете дали LLM е помогнал. Шаблонът на заявката пита.
- Вие отговаряте за заявката си. Бъдете готови да я обясните.
- Доказателствата се проверяват от AnTT, така че минало доказателство се брои, както и да е написано.
- Промените в [доверената база](../../CONTRIBUTING.yaml) получават внимателен преглед от човек, защото един бъг там може да пропусне неверни доказателства.
- Бъдете любезни. Мнозина тук са нови във формалната верификация. [Правилата на общността](../../.github/CODE_OF_CONDUCT.md) казват какво обичаме да виждаме, какво да се избягва и как да ни кажете, когато нещо не е наред.

---

*Останалата част от този README е от оригинала и описва Rattle, както Anthropic го пусна.*

> [!WARNING]
> Rattle не е минал одит по сигурност, така че не бива да се ползва за внедряване или верификация на недоверен или зловреден код.

Rattle е подобен на Rust език със зависими типове и следните цели:

- **Коректност**: Rattle позволява верификация от край до край на програми с общо предназначение, чак до байтовете на изпълнимия файл на целевия процесор. По подразбиране включва безопасност на паметта, но се разширява до доказателства за функционална коректност на големи системи и ясно заявява допусканията си за средата.
- **Бързо компилиране**: Rattle цели 10 пъти по-бързи debug компилации от Rust и бързи инкрементални компилации – под 100ms от редакция до двоичен файл в инкрементален режим.
- **Бързи програми**: Rattle е изразителен колкото Rust и е подходящ за системно програмиране на ниско ниво – от ядра на ОС и драйвери до езикови среди и разпределени системи. Има напълно верифициран, самокомпилиращ се O3 backend, конкурентен на LLVM O3.

Създадохме Rattle, за да позволим разработка на производителни програми с общо предназначение със силни гаранции за коректност и сравнително малка доверена кодова база. Дизайнът му цели да мащабира към големи кодови бази и с растящата интелигентност на моделите, където по-умни модели помагат с механизирането на доказателства за все по-сложни реализации. Вярваме, че формалната верификация е ключова технология за коректна и сигурна разработка на софтуер, когато LLM пишат повечето код.

Това хранилище съдържа няколко основни артефакта:

| Папка | Съдържание |
|---|---|
| [`rattle/`](../../rattle/README.md) | Езикът Rattle: компилатор, програмна логика, стандартна библиотека и примери |
| [`antt/`](../../antt/README.md) | AnTT, теорията на зависими типове и асистентът, на който се пишат договори и доказателства |
| [`x86-model/`](../../x86-model/README.md) | Формален модел на x86 процесори и Linux процеси, на Lean и на AnTT |

## Обзор

Функциите в Rattle се анотират с договори `requires` и `ensures`, изразени на AnTT. Например този достъп до [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) няма проверка на границите, защото всеки извикващ доказва, че индексът е в тях.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle има напълно дефинирана формална семантика върху своя MIR, междинното представяне на компилатора, и договорите на функция се издигат до задължения за доказване върху нейния MIR. После компилаторът свежда MIR до x86 Linux изпълним файл чрез верифицираните си backend-и и всеки трябва да докаже, че запазва семантиката на програмата. Тъй като повърхностният език още няма дефинирана семантика, превеждането на Rattle изходен код до MIR се приема на доверие. 

Самият компилатор е [bootstrap-нат директно от AnTT](../../rattle/README.md#bootstrapping). Вижте [модела на заплахите](../../rattle/docs/THREAT_MODEL.md) за подробности.

## Демонстрации

### Rattle

- [Верифициран компилатор](../../rattle/examples/exprc/README.md) от малък език за изрази до x86 изпълними файлове. Спецификацията му е просто интерпретатор, а теоремата му – един ред: когато Linux зареди и изпълни издадените байтове, те отпечатват каквото интерпретаторът връща.
- [Верифициран zlib](../../rattle/examples/zlib/README.md), който декомпресира цели файлове около 1.5 пъти по-бързо от libdeflate, най-бързата неверифицирана библиотека в предварителния ни тест. Три реализации отговарят на една и съща спецификация от 500 реда и дори вграденият AVX-512 асемблер е доказан.
- [Верифициран ray tracer](../../rattle/examples/ray_tracer/README.md), доказан от физиката над реални числа до числа с плаваща запетая, SIMD и нишки. Спецификацията му е доказано сходяща към уравнението на рендиране, а реализацията е конкурентна на индустриалните ray tracer-и при милиони фигури (предварително).

### AnTT

- [Почти целият Mathlib на Lean](../../antt/mathlib/README.md) като AnTT библиотека: над 230 000 теореми, преведени и проверени.
- [Съществуващо Lean доказателство на обобщената хипотеза на Риман](../../antt/mathlib/README.md), основано на доказателството на Levent Alpöge с Claude, преведено в 1.4 GB AnTT доказателствени термове и проверено. Същата проверка, която верифицира вашите Rattle програми, мащабира до изследователска математика. Имайте предвид, че това доказателство още не е рецензирано.

### Формалният модел на x86 процесора

- [Linux се зарежда върху модела](../../x86-model/x86-examples/README.md) – от reset до shell на четири процесора. Може да зареди и втори Linux във виртуална машина. Моделът е изпълним (в Lean) и достатъчно пълен за истинско ядро.
- [Цели потребителски приложения](../../x86-model/x86-examples/README.md) като GCC, Python, Java с JIT, nginx и Doom работят. Дори Lean работи върху модела, където проверява доказателство за модела, докато самият той върви върху него.
- [Верифициран компилатор за малък език за изрази на Lean](../../x86-model/x86-demo/README.md), двойник на този в Rattle, показва как се доказват програми спрямо модела.

## Първи стъпки

- За да пишете Rattle програми, [компилирайте компилатора](../../rattle/README.md#building-from-source) и прочетете [ръководството](../../rattle/docs/GUIDE.md).
- За да научите AnTT, прочетете [въведението](../../antt/docs/primer.md).
- За работа с ИИ модел му дайте [skills](../../skills). Следват формата Agent Skills, така че можете да ги копирате в папката със skills на инструмента си.
- За да пускате двоични файлове върху модела на x86 процесора, следвайте [инструкциите му за компилиране](../../x86-model/README.md#building) и вижте [демонстрационните приложения](../../x86-model/x86-examples/README.md).

## Съображения за сигурност

[Моделът на заплахите](../../rattle/docs/THREAT_MODEL.md) изброява доверената база и известните дупки. [README на AnTT](../../antt/README.md#trusted-base) описва доверената база на проверката.

- AnTT и Rattle имат известни дупки и може да има още. Моля, не ползвайте никой от тях в продукция.
- Bootstrap-ът на Rattle toolchain-а зависи от AnTT, който засега не е верифициран и на свой ред ползва Rust toolchain. Теоремите за компилатора на Rattle не се пренасят строго към изпълнимия файл `rattle`, защото той статично свързва AnTT и musl.
- Доказателствата ни стигат до модел на x86 и Linux, чието съвпадение с истинските е тествано, не доказано. Той прави допускания за средата и нищо не ги проверява по време на изпълнение. Например допуска, че процесорът и ядрото нямат бъгове, няма прикачен дебъгер и никой (включително самата програма) не пише в паметта ѝ през `/proc`. Вижте [обобщението на модела на заплахите](../../rattle/docs/THREAT_MODEL.md#the-machine) и пълните списъци с допускания за [Linux](../../x86-model/x86-user/docs/CLAIM.md) и [процесора](../../x86-model/x86/docs/CLAIM.md).
- Проверката не защитава срещу враждебни build файлове или подправени кешове. Не споделяйте кеша на AnTT или Bazel с хора или задачи, на които нямате доверие.
- Rattle не дава гаранции за програма, компилирана без доказателства.
- Скриптовете в папките `tools` и `tests` са само за доверен вход.

## Отворени въпроси

- **Ефекти**: Договорите могат да казват кои системни извиквания прави функция и дали може да изпадне в panic или да не приключи, но всяко твърдение има собствен механизъм. Можем ли да ги обединим със система от ефекти в езика?
- **Четимост на договорите**: Как да направим договорите четими за хора, непознаващи AnTT? И как да проектираме „ямата на успеха“ за приемане на формални методи?
- **Доказване без аварийни спирания при препълване на стек и heap**: Семантиката на Rattle моделира препълванията, но засега няма механизъм да ги изключи. Как да изглеждат ограниченията за ресурси в договорите и да стигат до оптимизиращия backend?
- **Доказване на жизненост и константно време**: Можем да доказваме приключване, но не и жизненост или свойства за сигурност относно времето и страничните канали.
- **Доказване на FFI**: Извикванията към C приемат обявения си договор за аксиома и никоя теорема не покрива получения изпълним файл. Има ли лесен начин да съставяме теореми между езици?
- **Rattle за разработка на ядра**: Rattle е идеален за ядра с висока надеждност, но му трябва freestanding цел, модел на хардуера и асемблерни заглушки, неспазващи конвенцията за извикване.
- **Още цели**: Как да се доказват библиотечни crate-ове за много архитектури и операционни системи? Засега поддържаме само x86-64 Linux без glibc.
- **Мащабиране на верификацията**: Rattle засега верифицира един потребителски Linux процес. Как да стигне до теореми за големи разпределени системи?
- **Постепенно приемане**: Как да улесним постепенното въвеждане на Rattle в съществуващ граф от Rust crate-ове и от други екосистеми като JavaScript, JVM и .NET?
- **Toolchain и управление на пакети**: Rattle засега предполага подредба като monorepo, водена от Bazel, и не предлага регистър на пакети.

## Благодарности

Rattle стъпва върху десетилетия труд на общността на езиците за програмиране. Най-много дължим на:

- **Rust**: синтаксисът, типовата система, MIR и стандартната библиотека на Rattle следват тези на Rust, а проверката ни на заемане следва Polonius. Дизайнът ни за pinning идва от статиите на withoutboats, особено Pinned Places (withoutboats, 2024).
- **RustBelt и наследниците му**: програмната ни логика стъпва върху Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) и продължението му (Gäher et al., OOPSLA 2026), и Nola (Matsushita et al., PLDI 2025).
- **Семантика**: семантиката на MIR черпи от MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) и VIP (Lepigre et al., POPL 2022).
- **Приключване и липса на deadlock**: следваме Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) и Ghost Signals (Reinhard et al., CAV 2021).
- **Верифицирана компилация**: доказателствата на backend-а следват статиите за CompCert (Leroy, CACM 2009) и Concurrent CompCert (Cuellar et al., Princeton TR 2020), както и Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Компилатори и среди за изпълнение**: подхода към generics взимаме от Swift, много оптимизации от LLVM, data-oriented дизайна на компилатора от Zig и дизайна на алокатора от Mimalloc (Leijen et al., APLAS 2019).
- **Теория на типовете**: AnTT реализира декартова кубична теория на типовете (Angiuli et al., MSCS 2021) с висши индуктивни типове (Cavallo et al., POPL 2019). Черпи от cooltt, redtt, Agda и cctt и smalltt на András Kovács, а библиотеките му следват Lean и Mathlib.
- **Моделиране на процесор и памет**: реализираме стандартна недетерминистична операционна семантика, описваща x86 процесорите. Семантиката на инструкциите стъпва върху ръководствата на Intel и AMD и върху синтез от наблюдавани експериментални данни, подобно на Stratified Synthesis (Heule et al., PLDI 2016). Реализираме модела на паметта x86-TSO (Sewell et al., CACM 2010).

Вижте [свързаната работа на Rattle](../../rattle/RELATED_WORK.md), [източниците на AnTT](../../antt/docs/sources.md) и [бележките](../../NOTICE) за пълните списъци.

## Благодарности

Благодарим на [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) и [Latchkey](https://latchkey.dev) за подкрепата на Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Лиценз

Copyright 2026 Anthropic PBC

Кодът е под [лиценза Apache 2.0](../../LICENSE), освен където `NOTICE` или лицензен файл в папка казва друго. [`NOTICE`](../../NOTICE) изброява бележките за чуждия труд.
