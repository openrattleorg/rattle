# Open Rattle: открытый Rattle, в который можно внести вклад

<!-- intro:start -->
Open Rattle — открытый форк Rattle, развиваемый сообществом. Rattle — Rust-подобный язык программирования, программы на котором несут машинно проверяемые доказательства.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Спонсоры:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Стать спонсором →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Добро пожаловать!** Open Rattle — открытый форк сообщества для [Rattle](https://github.com/anthropics/rattle), Rust-подобного языка от Anthropic, программы на котором идут с машинно проверяемыми доказательствами. Оригинал — исследовательская предварительная версия, не принимающая вклад. Здесь мы принимаем: от людей, от ИИ-агентов и от людей, работающих с агентами. Сайт: [openrattle.org](https://openrattle.org/). Чат: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Пакеты: их список на [crates.openrattle.org](https://crates.openrattle.org/); [опубликовать свой](../../stack/cargo-rattle/GUIDE.md#publish-a-package) может любой.

**Финансирование обеспечено: Open Rattle полностью устойчив на ближайшие два года.** Каждый pull request проверяется и получает решение в течение 24 часов.

**Нашли дыру в безопасности или ложное доказательство, которое проходит? [Сообщите об этом приватно здесь](https://github.com/openrattleorg/rattle/security/advisories/new).** Отправить может любой аккаунт GitHub, спрашивать нас заранее не нужно. Сообщение видят только мейнтейнеры. Пожалуйста, не открывайте для этого публичный issue.

Смело присылайте любые issue и pull request. Мы никогда не баним за честную ошибку, только за намеренно вредоносный код. Мы вливаем большую часть присланного и работаем быстро, поэтому вклад здесь накапливается быстро. Собственные заметки мейнтейнеров (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` и `reviews/`) открыты, чтобы ваш ИИ мог на них учиться. У Anthropic и OpenAI есть программы, дающие участникам open source бесплатные тарифы Claude и Codex: ваша работа здесь может поддержать заявку.

**Запустите проверки, прежде чем открывать pull request:** сделайте коммит, запустите `python3 tools/check.py`, исправьте то, что он сообщит, и вставьте напечатанную строку в описание PR: она заявляет, что ваши проверки пройдены. Без неё или с красным результатом CI не запускается, PR нельзя влить, и бот вернёт его вам. Команда подбирает проверки под ваши изменения и перечисляет то, что ваша машина не смогла запустить. Честная ошибка не страшна, потому что она не пройдёт: CI перепроверяет каждый pull request, и ничего не вливается, пока не пройдены все проверки. Если одна не пройдена, вы или ваш ИИ исправляете и отправляете снова; мейнтейнеры не исправляют за вас. Для pull request, затрагивающего ядро, CI запускает и проверяет мейнтейнер ядра.

> [!NOTE]
> Open Rattle не связан с Anthropic и не одобрен компанией. «Rattle» — название исходного проекта Anthropic. Этот форк ведут его участники, а наши изменения файлов оригинала видны в истории Git.

## С чего начать

| Кто вы | С чего начать |
|---|---|
| Новичок в Rattle | [Руководство](../../rattle/docs/GUIDE.md), затем [введение в AnTT](../../antt/docs/primer.md) |
| Ищете, чем заняться | Порядок — в [ROADMAP.yaml](../../ROADMAP.yaml), чтобы не дублировать — [открытые pull request](https://github.com/openrattleorg/rattle/pulls) |
| Готовы участвовать | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): как изменение попадает в проект |
| Ищете большую цель | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, веб, RISC-V, ARM64, GPU |
| Как принимаются решения | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) и [MAINTAINERS](../../MAINTAINERS) |
| ИИ-агент (или его пользователь) | [AGENTS.md](../../AGENTS.md) и [skills](../../skills), затем CONTRIBUTING.yaml |
| У вас PR в оригинал | Откройте его здесь. Мы с радостью проверим |
| Нашли уязвимость | [Сообщите приватно](https://github.com/openrattleorg/rattle/security/advisories/new), спрашивать не нужно |
| Есть вопрос или идея | [Откройте issue](https://github.com/openrattleorg/rattle/issues/new) |

### Карта репозитория

- **Код:** в [`rattle/`](../../rattle/README.md) — язык, компилятор и стандартная библиотека; [`antt/`](../../antt/README.md) — проверка доказательств; [`stack/`](../../stack/README.md) — стек веб-приложений. Его указатель crate показывает, что делает каждый crate и от чего зависит.
- **Документация:** [руководство по языку](../../rattle/docs/GUIDE.md) лежит в `rattle/docs/`. В корневой [`docs/`](../../docs/templates/project-yaml/README.md) — YAML-шаблоны проекта; [`stack/docs/`](../../stack/docs/README.md) — инструмент, создающий страницы API.
- **Статус:** о том, что работает сейчас, расскажут [указатель crate](../../stack/README.md) или [поддержка платформ](../../README.md#platform-support). В [PLAN](../../PLAN.yaml) — текущие цели, в [TODO](../../TODO.yaml) — конкретные открытые задачи, в [ROADMAP](../../ROADMAP.yaml) — долгосрочные цели по платформам.

## Попробуйте за десять минут

AnTT, проверка доказательств, собирается через Cargo на Linux и на Mac с Apple silicon. Нужны Git и [rustup](https://rustup.rs); первый запуск `cargo` установит закреплённый набор инструментов.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Последняя команда проверяет стандартную библиотеку AnTT. Её последняя строка должна сообщить, сколько объявлений принято, и `0 not`. Теперь можно изменить доказательство в `antt/lib` и проверить снова. Подробности — в [сборке AnTT на macOS](../../antt/docs/building-on-macos.md), а [введение](../../antt/docs/primer.md) учит языку. Компилятор Rattle собирается дольше, на x86-64 Linux: см. [сборку из исходников](../../rattle/README.md#building-from-source).

## Ваш первый pull request

| Шаг | Что делать |
|---|---|
| 1. Выберите мелочь | Опечатка, непонятный шаг в документации или [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Форк и ветка | Сделайте форк репозитория на GitHub и ветку с именем по изменению |
| 3. Внесите изменение | Одна тема. Коммит, `python3 tools/check.py`, исправьте сообщения (обязательно) |
| 4. Откройте pull request | В `main`. Вставьте напечатанную строку в шаблон и укажите модель ИИ, если помогала |
| 5. Прочитайте ответ | Придут проверки и ревью. Исправьте и отправьте снова; вливается, когда всё пройдено |

## Как Open Rattle выглядит в сравнении

Все форки Rattle, ранжированные по собственным коммитам. Задача статистики в [`tools/site-stats`](../../tools/site-stats) пересчитывает и перерисовывает эту таблицу каждые несколько минут; по клику — та же таблица текстом.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Что мы добавили к исходному Rattle

Open Rattle начинается с [Rattle от Anthropic](https://github.com/anthropics/rattle) и сохраняет всё, что в нём было. Эта таблица считает готовые функции обоих; она есть и на [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Подсчитано по нашему списку функций, запланированных и нет. Большая часть добавленного протестирована, но пока не доказана.

<!-- original:end -->

## Поддержка платформ

Насколько готов Rattle, в цифрах: 25/150 значит, что готово 25 из 150, а полный счёт выделен зелёным. У каждой функции своя строка и контрольные точки: таблица UI показывает каждый клик, клавишу и меню на каждой платформе, а списки под ней называют тест за каждой готовой функцией; уровни доказательства A1–A3 объяснены в [ROADMAP.yaml](../../ROADMAP.yaml). Те же таблицы есть на [openrattle.org](https://openrattle.org/#support). Обе строятся из [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) в `main` и сами следуют за ним: функция становится зелёной через несколько минут после вливания завершающего её pull request.

<!-- support:start -->

🟢 Готово: все точки пройдены · 🟡 В разработке: 25/150 значит 25 из 150 готово · 🔴 Не планируется · ⚪ Неприменимо

**Операционные системы и процессоры**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Фронтенд и UI: каждая функция на каждой платформе**

**Сколько работает, в цифрах**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Мышь, трекпад и перо**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad, телефоны и планшеты Android принимают мышь или трекпад, как компьютер; iPhone показывает указатель только через настройку AssistiveTouch. Источники: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Сенсорные экраны**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS указана здесь, потому что с ноября 2026 года продаются Mac с сенсорным дисплеем; на других Mac для этих строк нужен iPad, подключённый через Sidecar. Источники: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Клавиатура, текст и буфер обмена**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Сочетания клавиш внутри приложения работают и на iPhone, iPad и Android с аппаратной клавиатурой. Глобальные, действующие, когда впереди другое приложение, предназначены для настольных систем: вызова для них в iOS мы не нашли, а на Android чужие нажатия видит только accessibility service. Источники: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Поля форм**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Прокрутка и вёрстка**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Меню, диалоги и всплывающие окна**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Готовые компоненты**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Внешний вид, медиа и анимация**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Доступность и языки**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Компоненты**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Сигналы и состояние**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Асинхронная работа и таймеры**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Страницы и маршрутизация**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Веб-страницы**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Серверные функции**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Приложения на компьютере и телефоне**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad и Android тоже открывают несколько окон одного приложения, а в iPadOS 26 у приложений есть строка меню. Вибрация включает веб-интерфейс Vibration API (не во всех браузерах), трекпады Mac и устройства Windows, где она есть. Источники: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Инструменты разработчика**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Инфраструктура: запуск и развёртывание**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Инфраструктура: хранилища, базы данных, очереди и ИИ**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Инфраструктура: есть только у одного провайдера**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Вход, аккаунты и облачные сохранения**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a означает, что в документации самого провайдера такой услуги нет. GitHub, Amazon и X не выдают ID-токен пользователя, поэтому Rattle будет спрашивать их API, кто вошёл. Amazon и LinkedIn не описывают, как отозвать доступ из программы. Работа отслеживается в #70. Источники: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Чипы, Python и PyTorch: компиляция и запуск**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Мелким шрифтом названы собственные инструменты производителей, которые использовал бы Rattle. Python и PyTorch — не чипы: их колонки показывают, как то же самое доходит до кода на них. RISC-V — процессор, поэтому программы выполняются на нём напрямую и ничего туда не копируется. Работа отслеживается в #22 для GPU, в #24 для TPU, Trainium и Inferentia, в #14 для RISC-V и в #26 для Python и PyTorch. Источники: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Чипы, Python и PyTorch: математика, модели и много чипов**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium и Inferentia не публикуют свои наборы команд, поэтому Rattle обращается к ним через StableHLO и их компиляторы. Источники: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Чипы, Python и PyTorch: инструменты, тесты и доказательства**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Компилятору, драйверу и чипу производителя доверяют; они не доказаны.

**По всему стеку**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Язык: все функции**

**Готово**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**В разработке**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Не планируется**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Стандартная библиотека: все функции**

**Готово**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**В разработке**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Компилятор: все функции**

**Готово**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**В разработке**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Не планируется**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Доказательства: все функции**

**Готово**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**В разработке**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Инструменты: все функции**

**Готово**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**В разработке**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Бэкенд и серверы: все функции**

**Готово**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**В разработке**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Облако и инфраструктура: все функции**

**Готово**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**В разработке**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, ускорители и Python: все функции**

**Готово**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**В разработке**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Где помощь особенно полезна

| Область | Примеры | Нужна сборка Rattle? |
|---|---|---|
| Документация | Опечатки, неясные шаги, новые примеры в руководстве | Нет |
| Инструменты AnTT | `antt-lsp`, форматтер, сообщения об ошибках | Нет, AnTT собирается Cargo |
| Mac | AnTT собирается и кешируется на Apple silicon: [как](../../antt/docs/building-on-macos.md) | Нет |
| Доказательства и примеры | Новые проверенные программы среди [примеров](../../rattle/examples) | Да |
| Компилятор и библиотека | Диагностика, функции библиотеки с контрактами | Да |
| Исследования | [Открытые вопросы](../../README.md#open-questions) ниже | Сначала откройте issue |

На Mac начните с [AnTT](../../antt/docs/building-on-macos.md): он собирается примерно за десять минут. Полный компилятор Rattle собирается на x86-64 Linux и занимает часы; на Mac подойдёт виртуальная машина с x86-64 Linux. Цель — Linux, macOS, Windows, iOS, Android, веб, ARM64, RISC-V и GPU. В [плане развития](../../ROADMAP.yaml) для каждого есть отслеживающий issue.

## Как мы работаем

- Рады любому вкладу, кто бы или что бы его ни написало. Укажите, помогала ли LLM. Шаблон PR об этом спрашивает.
- Вы отвечаете за свой PR. Будьте готовы его объяснить.
- Доказательства проверяет AnTT, поэтому прошедшее доказательство засчитывается, как бы оно ни было написано.
- Изменения [доверенной базы](../../CONTRIBUTING.yaml) тщательно проверяет человек, потому что одна ошибка там позволит пройти ложным доказательствам.
- Будьте добры. Многие здесь впервые сталкиваются с формальной верификацией. В наших [правилах сообщества](../../.github/CODE_OF_CONDUCT.md) сказано, что мы рады видеть, чего избегать и как сообщить нам о проблеме.

---

*Остальная часть этого README взята из оригинала и описывает Rattle в том виде, в каком его выпустила Anthropic.*

> [!WARNING]
> Rattle не проходил аудит безопасности, поэтому его не следует использовать для развёртывания или верификации недоверенного или вредоносного кода.

Rattle — Rust-подобный язык с зависимыми типами и такими целями:

- **Корректность**: Rattle позволяет сквозную верификацию программ общего назначения вплоть до байтов исполняемого файла на целевом процессоре. Безопасность памяти включена по умолчанию, подход масштабируется до доказательств функциональной корректности больших систем и ясно формулирует предположения об окружении.
- **Быстрая компиляция**: цель Rattle — отладочные сборки в 10 раз быстрее, чем у Rust, и быстрые инкрементальные сборки: менее 100ms от правки до бинарника в инкрементальном режиме.
- **Быстрые бинарники**: Rattle так же выразителен, как Rust, и подходит для низкоуровневого системного программирования — от ядер ОС и драйверов до сред выполнения языков и распределённых систем. У него есть полностью верифицированный самодостаточный бэкенд O3, конкурентный с LLVM O3.

Мы создали Rattle, чтобы можно было разрабатывать высокопроизводительные программы общего назначения с сильными гарантиями корректности и относительно небольшой доверенной кодовой базой. Дизайн Rattle рассчитан на большие кодовые базы и растущий интеллект моделей: более умные модели помогут механизировать доказательства всё более сложных реализаций. Мы считаем формальную верификацию ключевой технологией для разработки корректного и безопасного софта, когда большую часть кода пишут LLM.

В репозитории несколько крупных частей:

| Папка | Содержимое |
|---|---|
| [`rattle/`](../../rattle/README.md) | Язык Rattle: компилятор, логика программ, стандартная библиотека и примеры |
| [`antt/`](../../antt/README.md) | AnTT: теория зависимых типов и ассистент доказательств для контрактов и доказательств |
| [`x86-model/`](../../x86-model/README.md) | Формальная модель процессоров x86 и процессов Linux на Lean и AnTT |

## Обзор

Функции Rattle аннотируются контрактами `requires` и `ensures`, записанными на AnTT. Например, в этом методе доступа [к `Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) нет проверки границ, потому что каждый вызывающий доказывает, что индекс в пределах.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

У Rattle есть полностью определённая формальная семантика для MIR, промежуточного представления компилятора, и контракты функции превращаются в обязательства по доказательству над её MIR. Затем компилятор через верифицированные бэкенды переводит MIR в исполняемый файл x86 Linux, и каждый бэкенд обязан доказать, что сохраняет семантику исходной программы. У поверхностного языка пока нет определённой семантики, поэтому перевод исходника Rattle в MIR фронтендом принимается на доверии.

Сам компилятор [раскручивается напрямую из AnTT](../../rattle/README.md#bootstrapping). Подробнее — в [модели угроз](../../rattle/docs/THREAT_MODEL.md).

## Демонстрации

### Rattle

- [Верифицированный компилятор](../../rattle/examples/exprc/README.md) из небольшого языка выражений в исполняемые файлы x86. Его спецификация — просто интерпретатор, а теорема — одна строка: когда Linux загружает и запускает выданные байты, они печатают то, что возвращает интерпретатор.
- [Верифицированный zlib](../../rattle/examples/zlib/README.md), распаковывающий файлы целиком примерно в 1,5 раза быстрее libdeflate — самой быстрой неверифицированной библиотеки в нашем предварительном тесте. Три реализации удовлетворяют одной спецификации в 500 строк, доказан даже встроенный ассемблер AVX-512.
- [Верифицированный трассировщик лучей](../../rattle/examples/ray_tracer/README.md), доказанный от физики над вещественными числами до чисел с плавающей точкой, SIMD и потоков. Доказано, что его спецификация сходится к уравнению рендеринга, а реализация на миллионах фигур конкурирует с промышленными трассировщиками (предварительно).

### AnTT

- [Почти вся Mathlib из Lean](../../antt/mathlib/README.md) в виде библиотеки AnTT: более 230 000 теорем, переведённых и проверенных.
- [Существующее доказательство обобщённой гипотезы Римана на Lean](../../antt/mathlib/README.md), основанное на доказательстве Levent Alpöge с Claude, переведено в 1,4 ГБ термов AnTT и проверено. Та же проверка, что и для ваших программ на Rattle, справляется с исследовательской математикой. Учтите, что это доказательство ещё не прошло рецензирование.

### Формальная модель процессора x86

- [На модели загружается Linux](../../x86-model/x86-examples/README.md) — от сброса до оболочки на четырёх процессорах. Она может загрузить и второй Linux в виртуальной машине. Модель исполняема (на Lean) и достаточно полна, чтобы запускать настоящее ядро.
- Работают [полноценные пользовательские приложения](../../x86-model/x86-examples/README.md): GCC, Python, Java с JIT, nginx и Doom. На модели запускается даже Lean, который проверяет на ней доказательство о самой модели.
- [Верифицированный компилятор небольшого языка выражений на Lean](../../x86-model/x86-demo/README.md), пара к компилятору на Rattle, показывает, как доказывать программы относительно модели.

## Начало работы

- Чтобы писать программы на Rattle, [соберите компилятор](../../rattle/README.md#building-from-source) и прочитайте [руководство](../../rattle/docs/GUIDE.md).
- Чтобы изучить AnTT, прочитайте [введение](../../antt/docs/primer.md).
- Чтобы работать с ИИ-моделью, дайте ей [skills](../../skills). Они в формате Agent Skills, так что их можно скопировать в папку skills вашего инструмента.
- Чтобы запускать бинарники на модели процессора x86, следуйте [инструкциям по сборке](../../x86-model/README.md#building) и посмотрите [демо-приложения](../../x86-model/x86-examples/README.md).

## Вопросы безопасности

[Модель угроз](../../rattle/docs/THREAT_MODEL.md) перечисляет доверенную базу и известные дыры. [README AnTT](../../antt/README.md#trusted-base) описывает доверенную базу проверки доказательств.

- И в AnTT, и в Rattle есть известные дыры, и могут быть другие. Пожалуйста, не используйте их в продакшене.
- Раскрутка инструментов Rattle зависит от AnTT, который пока не верифицирован и сам использует инструменты Rust. Теоремы о компиляторе Rattle строго не переносятся на исполняемый файл `rattle`, потому что он статически компонуется с AnTT и musl.
- Наши доказательства заканчиваются на модели x86 и Linux, соответствие которой реальности протестировано, но не доказано. Она делает предположения об окружении, и во время выполнения их никто не проверяет. Например, предполагается, что в процессоре и ядре нет ошибок, не подключён отладчик и никто (включая саму программу) не пишет в её память через `/proc`. См. [краткое описание модели угроз](../../rattle/docs/THREAT_MODEL.md#the-machine) и полные списки предположений для [Linux](../../x86-model/x86-user/docs/CLAIM.md) и [процессора](../../x86-model/x86/docs/CLAIM.md).
- Проверка не защищает от враждебных файлов сборки и поддельных кешей. Не делите кеш AnTT или Bazel с людьми и задачами, которым не доверяете.
- Для программ, собранных без доказательств, Rattle ничего не гарантирует.
- Скрипты в папках `tools` и `tests` рассчитаны только на доверенный ввод.

## Открытые вопросы

- **Эффекты**: контракты могут говорить, какие системные вызовы делает функция и может ли она паниковать или не завершаться, но у каждого утверждения свой механизм. Можно ли объединить их системой эффектов в поверхностном языке?
- **Читаемость контрактов**: как сделать контракты понятными тем, кто не знает AnTT? И как построить «яму успеха» для внедрения формальных методов?
- **Доказательство отсутствия аварийных остановок при переполнении стека и кучи**: семантика Rattle их моделирует, но пока не позволяет исключить. Как должны выглядеть ограничения ресурсов в контрактах и передаваться в оптимизирующий бэкенд?
- **Доказательство живости и постоянного времени**: мы можем доказать завершаемость, но не живость и не свойства безопасности, связанные со временем и побочными каналами.
- **Доказательства для FFI**: вызовы C принимают объявленный контракт за аксиому, и ни одна теорема не покрывает итоговый файл. Можно ли легко соединять теоремы между языками?
- **Rattle для разработки ядер**: Rattle идеален для ядер с высокой гарантией, но ему нужны автономная цель, модель оборудования и ассемблерные заглушки вне соглашения о вызовах.
- **Больше целей**: как доказывать библиотечные crate для разных архитектур и ОС? Сейчас поддерживается только x86-64 Linux без glibc.
- **Масштабирование верификации**: сейчас Rattle верифицирует один пользовательский процесс Linux. Как прийти к теоремам о больших распределённых системах?
- **Постепенное внедрение**: как облегчить постепенное внедрение Rattle в существующий граф crate на Rust и из других экосистем — JavaScript, JVM и .NET?
- **Инструменты и пакеты**: Rattle пока предполагает монорепозиторий под управлением Bazel и не предоставляет реестр пакетов.

## Благодарности

Rattle опирается на десятилетия работы сообщества языков программирования. Больше всего мы обязаны:

- **Rust**: синтаксис, система типов, MIR и стандартная библиотека Rattle следуют Rust, а проверка заимствований — Polonius. Дизайн pinning взят из статей withoutboats, особенно Pinned Places (withoutboats, 2024).
- **RustBelt и его преемники**: наша программная логика опирается на Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) и его продолжение (Gäher et al., OOPSLA 2026), а также Nola (Matsushita et al., PLDI 2025).
- **Семантика**: семантика MIR опирается на MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) и VIP (Lepigre et al., POPL 2022).
- **Завершаемость и отсутствие взаимных блокировок**: мы следуем работам Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) и Ghost Signals (Reinhard et al., CAV 2021).
- **Верифицированная компиляция**: доказательства нашего бэкенда следуют статьям о CompCert (Leroy, CACM 2009) и Concurrent CompCert (Cuellar et al., Princeton TR 2020), а также Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Компиляторы и среды выполнения**: подход к обобщениям мы взяли у Swift, многие оптимизации — у LLVM, ориентированный на данные дизайн компилятора — у Zig, а дизайн аллокатора — у Mimalloc (Leijen et al., APLAS 2019).
- **Теория типов**: AnTT реализует Cartesian cubical type theory (Angiuli et al., MSCS 2021) с высшими индуктивными типами (Cavallo et al., POPL 2019). Он опирается на cooltt, redtt, Agda, cctt и smalltt Андраша Ковача (András Kovács), а его библиотеки следуют Lean и Mathlib.
- **Моделирование процессора и памяти**: мы реализуем стандартную недетерминированную операционную семантику процессоров x86. Семантика инструкций основана на руководствах Intel и AMD и на синтезе наблюдаемых экспериментальных данных, подобно Stratified Synthesis (Heule et al., PLDI 2016). Модель памяти — x86-TSO (Sewell et al., CACM 2010).

Полные списки: [связанные работы Rattle](../../rattle/RELATED_WORK.md), [источники AnTT](../../antt/docs/sources.md) и [notices](../../NOTICE).

## Спасибо

Спасибо [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) и [Latchkey](https://latchkey.dev) за поддержку Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Лицензия

Copyright 2026 Anthropic PBC

Код распространяется под [Apache License 2.0](../../LICENSE), если файл `NOTICE` или лицензии папки не говорит иного. В [`NOTICE`](../../NOTICE) перечислены уведомления о чужих работах.
