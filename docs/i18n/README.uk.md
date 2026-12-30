# Open Rattle: відкритий Rattle, у який можна зробити внесок

<!-- intro:start -->
Open Rattle — відкритий форк Rattle, яким керує спільнота. Rattle — схожа на Rust мова програмування, програми якою несуть перевірені машиною доведення.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Спонсори:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Стати спонсором →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Вітаємо!** Open Rattle — відкритий форк спільноти від [Rattle](https://github.com/anthropics/rattle), схожої на Rust мови Anthropic, програми якою мають перевірені машиною доведення. Оригінал — дослідницька попередня версія, яка не приймає внесків. Ми тут приймаємо: від людей, від агентів ШІ та від людей, що працюють з агентами. Сайт: [openrattle.org](https://openrattle.org/). Чат: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Крейти: [crates.openrattle.org](https://crates.openrattle.org/) їх перелічує; кожен може [опублікувати власний](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Профінансовано: Open Rattle повністю забезпечений на наступні два роки.** Кожен pull request переглядається й вирішується за 24 години.

**Знайшли вразливість або хибне доведення, яке проходить? [Повідомте приватно тут](https://github.com/openrattleorg/rattle/security/advisories/new).** Це може зробити будь-який обліковий запис GitHub, питати нас не треба. Звіт бачать лише супровідники. Будь ласка, не відкривайте для цього публічну issue.

Сміливо надсилайте будь-які issues та pull requests. Ми ніколи нікого не баним за чесну помилку, лише за навмисний шкідливий код. Ми зливаємо більшість того, що надходить, і рухаємося швидко, тож внески тут швидко накопичуються. Робочі нотатки супровідників (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml`, `reviews/`) відкриті, щоб ваш ШІ міг на них учитися. Anthropic і OpenAI мають програми, що дають учасникам відкритого коду безкоштовні плани Claude і Codex: ваша робота тут може підтримати заявку.

**Запустіть перевірки, перш ніж відкрити pull request:** зробіть коміт, запустіть `python3 tools/check.py`, виправте те, про що він повідомить, і вставте надрукований рядок в опис: він засвідчує, що ваші перевірки пройдені. Без нього або з червоним результатом CI не запускається, pull request не можна злити, і бот повертає його вам. Команда сама вибирає перевірки для вашої зміни й перелічує те, що ваш комп'ютер не зміг запустити. Чесна помилка — це нормально, бо вона не пройде: CI повторно перевіряє кожен pull request, і нічого не зливається, доки все не пройдено. Якщо перевірка не пройшла, виправляєте ви або ваш ШІ й надсилаєте знову; супровідники не виправляють замість вас. Для pull requests, що торкаються ядра, супровідник ядра запускає CI й переглядає їх.

> [!NOTE]
> Open Rattle не пов'язаний з Anthropic і не схвалений нею. "Rattle" — назва оригінального проєкту Anthropic. Форком керують його учасники, а наші зміни в оригінальних файлах видно в історії Git.

## З чого почати

| Ви | Почніть з |
|---|---|
| Новачок у Rattle | [Посібник](../../rattle/docs/GUIDE.md), потім [підручник AnTT](../../antt/docs/primer.md) |
| Шукаєте, над чим працювати | Порядок у [ROADMAP.yaml](../../ROADMAP.yaml); щоб не дублювати: [відкриті pull requests](https://github.com/openrattleorg/rattle/pulls) |
| Готові долучитися | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): як потрапляє зміна |
| Шукаєте велику мету | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, веб, RISC-V, ARM64, GPU |
| Як ухвалюють рішення | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) і [MAINTAINERS](../../MAINTAINERS) |
| Агент ШІ (або його користувач) | [AGENTS.md](../../AGENTS.md) і [skills](../../skills), потім CONTRIBUTING.yaml |
| Маєте pull request в оригіналі | Відкрийте його тут. Радо переглянемо |
| Знайшли вразливість | [Повідомте приватно](https://github.com/openrattleorg/rattle/security/advisories/new), не питаючи наперед |
| Маєте запитання чи ідею | [Відкрийте issue](https://github.com/openrattleorg/rattle/issues/new) |

### Карта репозиторію

- **Код:** [`rattle/`](../../rattle/README.md) містить мову, компілятор і стандартну бібліотеку; [`antt/`](../../antt/README.md) — перевіряч доведень; [`stack/`](../../stack/README.md) — стек вебзастосунків. Його покажчик крейтів пояснює, що робить кожен крейт і від чого залежить.
- **Документація:** [посібник з мови](../../rattle/docs/GUIDE.md) лежить у `rattle/docs/`. Кореневий [`docs/`](../../docs/templates/project-yaml/README.md) містить шаблони YAML проєкту; [`stack/docs/`](../../stack/docs/README.md) — генератор сторінок API.
- **Стан:** що працює сьогодні, дивіться в [покажчику крейтів](../../stack/README.md) або в [підтримці платформ](../../README.md#platform-support). [PLAN](../../PLAN.yaml) містить поточні цілі, [TODO](../../TODO.yaml) — визначену відкриту роботу, [ROADMAP](../../ROADMAP.yaml) — дальші платформні цілі.

## Спробуйте за десять хвилин

Перевіряч AnTT збирається через Cargo на Linux і на Mac з Apple silicon. Потрібні Git і [rustup](https://rustup.rs); перший запуск `cargo` встановлює закріплений набір інструментів.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Остання команда перевіряє стандартну бібліотеку AnTT. Її останній рядок має називати кількість прийнятих оголошень і `0 not`. Тепер змініть доведення в `antt/lib` і перевірте знову. Подробиці в [збиранні AnTT на macOS](../../antt/docs/building-on-macos.md), а мову пояснює [підручник](../../antt/docs/primer.md). Компілятор Rattle збирається довше, на x86-64 Linux: дивіться [збирання з коду](../../rattle/README.md#building-from-source).

## Ваш перший pull request

| Крок | Що робите |
|---|---|
| 1. Виберіть щось мале | Одруківка, незрозумілий крок або [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Форк і гілка | Форкніть на GitHub, створіть гілку з назвою зміни |
| 3. Зробіть зміну | Одна тема. Коміт, `python3 tools/check.py`, виправте (обов'язково) |
| 4. Відкрийте pull request | У `main`. Вставте надрукований рядок, вкажіть ШІ, якщо допомагав |
| 5. Прочитайте відповідь | Прийдуть перевірки й огляд. Виправте й надішліть; зливається, коли все пройшло |

## Порівняння Open Rattle

Усі форки Rattle за власними комітами. Завдання статистики в [`tools/site-stats`](../../tools/site-stats) перераховує їх і перемальовує цю таблицю кожні кілька хвилин; натисніть, щоб побачити її текстом.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Що ми додали до оригінального Rattle

Open Rattle починається з [Rattle від Anthropic](https://github.com/anthropics/rattle) і зберігає все, що в ньому є. Таблиця рахує завершені функції в обох; вона також є на [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Підрахунки стосуються нашого списку функцій, запланованих і ні. Більшість доданого протестовано, але ще не доведено.

<!-- original:end -->

## Підтримка платформ

Наскільки Rattle завершений у числах: 25/150 означає, що завершено 25 зі 150, повністю завершене позначено зеленим. Кожна функція має рядок з контрольними пунктами: таблиця інтерфейсу показує кожен клік, клавішу й меню на кожній платформі, списки під нею називають тест за кожною завершеною функцією, а рівні доведення A1–A3 пояснює [ROADMAP.yaml](../../ROADMAP.yaml). Ті самі таблиці є на [openrattle.org](https://openrattle.org/#support). Обидві будуються з [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) на `main` і стежать за ним автоматично: функція зеленіє за кілька хвилин після злиття pull request, який її завершує.

<!-- support:start -->

🟢 завершено: всі пункти пройдено · 🟡 в роботі: 25/150 означає 25 зі 150 · 🔴 не заплановано · ⚪ не застосовно

**Операційні системи та процесори**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Фронтенд: кожна функція на кожній платформі**

**Скільки працює, у числах**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Миша, трекпад і перо**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad, а також телефони й планшети Android приймають мишу чи трекпад, як комп'ютер; iPhone показує вказівник лише з налаштуванням AssistiveTouch. Джерела: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Сенсорні екрани**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS тут є, бо з листопада 2026 року продаються Mac із сенсорним екраном; на інших ці рядки потребують iPad, підключеного через Sidecar. Джерела: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Клавіатура, текст і буфер обміну**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Скорочення всередині застосунку працюють і на iPhone, iPad та Android з фізичною клавіатурою. Глобальні скорочення, що діють, коли на передньому плані інший застосунок, призначені для комп'ютерів: виклику iOS для цього ми не знайшли, а на Android клавіші інших застосунків бачить лише accessibility service. Джерела: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Поля форм**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Прокручування й компонування**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Меню, діалоги та спливні вікна**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Готові компоненти**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Вигляд, медіа та рух**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Доступність і мови**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Компоненти**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Сигнали та стан**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Асинхронна робота й таймери**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Сторінки та маршрутизація**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Вебсторінки**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Серверні функції**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Застосунки для комп'ютера й телефона**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad та Android теж відкривають кілька вікон одного застосунку, а в iPadOS 26 застосунки мають рядок меню. Вібрація працює через Vibration API у вебі (не в кожному браузері), на трекпадах Mac і на обладнанні Windows, яке її підтримує. Джерела: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Інструменти розробника**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Інфраструктура: запуск і розгортання**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Інфраструктура: сховище, бази даних, черги та ШІ**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Інфраструктура: лише в одного провайдера**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Вхід, облікові записи та хмарні збереження**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a означає, що документація провайдера не згадує такої послуги. GitHub, Amazon і X не видають ID token користувача, тож Rattle запитуватиме їхні API, хто ввійшов. Amazon і LinkedIn не описують, як відкликати доступ із програми. Роботу відстежують у #70. Джерела: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Чипи, Python і PyTorch: компіляція та запуск**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Малий рядок називає інструменти виробника, які використовуватиме Rattle. Python і PyTorch — не чипи: їхні стовпці показують, як той самий наказ доходить там до коду. RISC-V — процесор, тож програми виконуються на ньому напряму й нічого не копіюється. Роботу відстежують у #22 для GPU, #24 для TPU, Trainium та Inferentia, #14 для RISC-V і #26 для Python та PyTorch. Джерела: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Чипи, Python і PyTorch: математика, моделі та багато чипів**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium та Inferentia не публікують наборів інструкцій, тож Rattle досягає їх через StableHLO та їхні компілятори. Джерела: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Чипи, Python і PyTorch: інструменти, тести та доведення**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Компілятору, драйверу й чипу виробника довіряють, вони не доведені.

**У всій екосистемі**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Мова: всі функції**

**Завершено**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**В роботі**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Не заплановано**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Стандартна бібліотека: всі функції**

**Завершено**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**В роботі**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Компілятор: всі функції**

**Завершено**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**В роботі**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Не заплановано**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Доведення: всі функції**

**Завершено**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**В роботі**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Інструменти: всі функції**

**Завершено**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**В роботі**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Бекенд і сервери: всі функції**

**Завершено**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**В роботі**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Хмара та інфраструктура: всі функції**

**Завершено**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**В роботі**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, прискорювачі та Python: всі функції**

**Завершено**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**В роботі**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Де допомога найпотрібніша

| Напрям | Приклади | Треба збирати Rattle? |
|---|---|---|
| Документація | Одруківки, неясні кроки, нові приклади в посібнику | Ні |
| Інструменти AnTT | `antt-lsp`, форматувальник, повідомлення про помилки | Ні, AnTT збирається через Cargo |
| Mac | AnTT збирається й кешується на Apple silicon: [як](../../antt/docs/building-on-macos.md) | Ні |
| Доведення та приклади | Нові перевірені програми серед [прикладів](../../rattle/examples) | Так |
| Компілятор і бібліотека | Діагностика, функції бібліотеки з контрактами | Так |
| Дослідження | [Відкриті задачі](../../README.md#open-questions) нижче | Спершу відкрийте issue |

На Mac почніть з [AnTT](../../antt/docs/building-on-macos.md): збирається приблизно за десять хвилин. Повний компілятор Rattle збирається на x86-64 Linux і це триває годинами; на Mac підійде віртуальна машина x86-64 Linux. Мета — Linux, macOS, Windows, iOS, Android, веб, ARM64, RISC-V і GPU. [Дорожня карта](../../ROADMAP.yaml) має issue для кожної.

## Як ми працюємо

- Внески вітаються, хай ким чи чим вони написані. Напишіть, якщо допомагала мовна модель. Шаблон pull request про це питає.
- Ви відповідаєте за свій pull request. Будьте готові його пояснити.
- AnTT перевіряє доведення, тож доведення, яке проходить, зараховується, хоч як його написано.
- Зміни в [довіреній базі](../../CONTRIBUTING.yaml) уважно переглядає людина, бо одна помилка там пропускає хибні доведення.
- Будьте добрими. Багато хто тут новачок у формальній верифікації. [Кодекс поведінки](../../.github/CODE_OF_CONDUCT.md) каже, що ми вітаємо, чого уникати і як повідомити нам про проблему.

---

*Решта цього файлу взята з оригіналу й описує Rattle так, як його випустила Anthropic.*

> [!WARNING]
> Rattle не проходив аудиту безпеки, і його не слід використовувати для розгортання чи перевірки недовіреного або шкідливого коду.

Rattle — схожа на Rust мова із залежними типами з такими цілями:

- **Правильність**: Rattle дає змогу повністю верифікувати програми загального призначення аж до байтів виконуваного файлу на цільовому процесорі. Безпека пам'яті увімкнена за замовчуванням, підхід масштабується до доведень функціональної правильності великих систем і явно називає припущення про середовище.
- **Швидка компіляція**: мета Rattle — налагоджувальні збірки в 10× швидші, ніж у Rust, і швидкі інкрементні збірки: менш ніж 100ms від правки до бінарника в інкрементному режимі.
- **Швидкі бінарники**: Rattle така ж виразна, як Rust, і придатна для низькорівневого системного програмування — від ядер і драйверів до середовищ виконання мов і розподілених систем. Вона має власний повністю верифікований бекенд O3, конкурентний з LLVM O3.

Ми створили Rattle, щоб високопродуктивні програми загального призначення можна було розробляти з сильними гарантіями правильності та порівняно малою довіреною базою. Вона спроєктована так, щоб масштабуватися з більшими кодовими базами й дедалі розумнішими моделями: розумніші моделі допомагають механізувати доведення дедалі складніших реалізацій. Ми віримо, що формальна верифікація — ключова техніка для правильного й безпечного ПЗ, коли мовні моделі пишуть більшість коду.

Репозиторій має такі основні частини:

| Тека | Вміст |
|---|---|
| [`rattle/`](../../rattle/README.md) | Мова Rattle: компілятор, логіка програм, стандартна бібліотека, приклади |
| [`antt/`](../../antt/README.md) | AnTT: теорія залежних типів і помічник доведень для контрактів і доведень |
| [`x86-model/`](../../x86-model/README.md) | Формальна модель процесорів x86 і процесів Linux, на Lean і AnTT |

## Короткий огляд

Функції Rattle мають контракти `requires` і `ensures`, написані в AnTT. Наприклад, [цей аксесор `Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) не перевіряє меж, бо кожен викликач доводить, що індекс у межах.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle має повністю визначену формальну семантику для MIR, проміжного подання компілятора, і контракти функції стають зобов'язаннями доведення на її MIR. Потім компілятор знижує MIR до виконуваного файлу x86 Linux через верифіковані бекенди, кожен з яких мусить довести, що зберігає семантику вихідної програми. Поверхнева мова ще не має визначеної семантики, тож зниженню з коду Rattle до MIR довіряють.

Сам компілятор [розкручується напряму з AnTT](../../rattle/README.md#bootstrapping). Докладніше в [моделі загроз](../../rattle/docs/THREAT_MODEL.md).

## Демонстрації

### Rattle

- [Верифікований компілятор](../../rattle/examples/exprc/README.md) з маленької мови виразів у виконувані файли x86. Його специфікація — лише інтерпретатор, а теорема в один рядок: коли Linux завантажує й виконує отримані байти, вони друкують те, що повертає інтерпретатор.
- [Верифікована бібліотека zlib](../../rattle/examples/zlib/README.md) розпаковує цілі файли приблизно в 1,5× швидше за libdeflate, найшвидшу неверифіковану бібліотеку в наших попередніх вимірах. Три реалізації задовольняють одну специфікацію на 500 рядків, і навіть вбудований асемблер AVX-512 доведено.
- [Верифікований трасувальник променів](../../rattle/examples/ray_tracer/README.md) доведено від фізики на дійсних числах аж до рухомої коми, SIMD і потоків. Його специфікація доведено збігається до рівняння рендерингу, а реалізація конкурує з промисловими трасувальниками на мільйонах фігур (попередньо).

### AnTT

- [Майже вся Mathlib з Lean](../../antt/mathlib/README.md) як бібліотека AnTT: понад 230 000 теорем, перекладених і перевірених.
- [Наявне доведення узагальненої гіпотези Рімана на Lean](../../antt/mathlib/README.md), що спирається на доведення Levent Alpöge з Claude, перекладено в 1,4 GB термів AnTT і перевірено. Той самий перевіряч, що й для ваших програм на Rattle, сягає дослідницької математики. Зауважте, що це доведення ще не пройшло рецензування.

### Формальна модель процесора x86

- [Модель завантажує Linux](../../x86-model/x86-examples/README.md), від скидання до оболонки на чотирьох CPU. Вона може завантажити другий Linux у віртуальній машині. Модель виконувана (на Lean) і достатньо повна, щоб на ній працювало справжнє ядро.
- [Повноцінні користувацькі застосунки](../../x86-model/x86-examples/README.md) працюють: GCC, Python, Java з JIT, nginx і Doom. На моделі працює навіть Lean і перевіряє на ній доведення про саму модель.
- [Верифікований на Lean компілятор маленької мови виразів](../../x86-model/x86-demo/README.md), близнюк компілятора Rattle, показує, як програми доводять відносно моделі.

## Початок роботи

- Щоб писати програми на Rattle, [зберіть компілятор](../../rattle/README.md#building-from-source) і прочитайте [посібник](../../rattle/docs/GUIDE.md).
- Щоб вивчити AnTT, прочитайте [підручник](../../antt/docs/primer.md).
- Для роботи з моделлю ШІ дайте їй [skills](../../skills). Вони у форматі Agent Skills, тож їх можна скопіювати в теку skills вашого інструмента.
- Щоб запускати бінарники на моделі CPU x86, дотримуйтесь [інструкцій зі збирання](../../x86-model/README.md#building) і гляньте [демозастосунки](../../x86-model/x86-examples/README.md).

## Міркування безпеки

[Модель загроз](../../rattle/docs/THREAT_MODEL.md) перелічує довірену базу й відомі прогалини. Довірену базу перевіряча описує [README AnTT](../../antt/README.md#trusted-base).

- І AnTT, і Rattle мають відомі прогалини, можуть бути й інші. Будь ласка, не використовуйте їх у продакшні.
- Розкрутка інструментів Rattle спирається на AnTT, який ще не верифікований і користується інструментами Rust. Теореми про компілятор Rattle не переносяться строго на виконуваний файл `rattle`, бо він статично скомпонований з AnTT і musl.
- Наші доведення закінчуються на моделі x86 і Linux, відповідність якої реальності тестується, але не доведена. Модель припускає про середовище речі, які ніщо не перевіряє під час виконання. Наприклад: процесор і ядро не мають помилок, налагоджувач не під'єднаний, і ніхто (включно з програмою) не пише в її пам'ять через `/proc`. Дивіться [стислий виклад моделі загроз](../../rattle/docs/THREAT_MODEL.md#the-machine) і повні списки припущень про [Linux](../../x86-model/x86-user/docs/CLAIM.md) та [процесор](../../x86-model/x86/docs/CLAIM.md).
- Перевірка не захищає від ворожих файлів збірки чи підробленого кешу. Не діліть кеш AnTT або Bazel з людьми чи завданнями, яким не довіряєте.
- Rattle нічого не гарантує для програм, зібраних без доведень.
- Скрипти в теках `tools` і `tests` призначені лише для довірених вхідних даних.

## Відкриті задачі

- **Ефекти**: контракти можуть казати, які системні виклики робить функція і чи може вона запанікувати або не завершитися, але кожне твердження має свій механізм. Чи можна об'єднати їх системою ефектів у поверхневій мові?
- **Читабельність контрактів**: як зробити контракти зрозумілими тому, хто не знає AnTT? Як побудувати "яму успіху" для впровадження формальних методів?
- **Доведення відсутності аварій через вичерпання стека чи купи**: семантика Rattle їх моделює, але ще не виключає. Як виглядають обмеження ресурсів у контрактах і як передати їх оптимізувальному бекенду?
- **Доведення живучості та сталого часу**: ми вміємо доводити завершення, але ще не живучість чи властивості безпеки щодо часу й побічних каналів.
- **Доведення для FFI**: виклики C приймають оголошений контракт за аксіому, і жодна теорема не охоплює кінцевий бінарник. Чи можна легко поєднувати теореми між мовами?
- **Rattle для розробки ядер**: Rattle ідеальна для ядер високої надійності, але потрібні самостійна ціль, модель обладнання та асемблерні фрагменти поза угодою про виклики.
- **Більше цілей**: як доводити бібліотечні крейти для різних архітектур і ОС? Зараз підтримується лише x86-64 Linux без glibc.
- **Масштабування верифікації**: сьогодні Rattle верифікує один користувацький процес Linux. Як дійти до теорем про великі розподілені системи?
- **Поступове впровадження**: як полегшити поступовий перехід на Rattle в наявному графі крейтів Rust та з інших екосистем, як-от JavaScript, JVM і .NET?
- **Інструменти та пакети**: Rattle досі припускає монорепозиторій під керуванням Bazel і не має реєстру пакетів.

## Подяки

Rattle спирається на десятиліття праці спільноти мов програмування. Найбільше ми завдячуємо:

- **Rust**: синтаксис, система типів, MIR і стандартна бібліотека Rattle наслідують Rust, а перевірка запозичень — Polonius. Дизайн pinning походить з текстів withoutboats, зокрема Pinned Places (withoutboats, 2024).
- **RustBelt і наступники**: наша логіка програм спирається на Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024), його продовження (Gäher et al., OOPSLA 2026) і Nola (Matsushita et al., PLDI 2025).
- **Семантика**: семантика MIR завдячує MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) і VIP (Lepigre et al., POPL 2022).
- **Завершуваність і відсутність взаємоблокувань**: ми наслідуємо Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) і Ghost Signals (Reinhard et al., CAV 2021).
- **Верифікована компіляція**: доведення нашого бекенду наслідують статті про CompCert (Leroy, CACM 2009) і Concurrent CompCert (Cuellar et al., Princeton TR 2020), а також Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Компілятори та середовища виконання**: стиль узагальнень ми взяли зі Swift, багато оптимізацій — з LLVM, орієнтований на дані дизайн компілятора — з Zig, а дизайн алокатора — з Mimalloc (Leijen et al., APLAS 2019).
- **Теорія типів**: AnTT реалізує Cartesian cubical type theory (Angiuli et al., MSCS 2021) з вищими індуктивними типами (Cavallo et al., POPL 2019). Він завдячує cooltt, redtt, Agda, cctt та smalltt Андраша Ковача, а його бібліотеки наслідують Lean і Mathlib.
- **Моделювання процесора та пам'яті**: ми реалізуємо стандартну недетерміновану операційну семантику процесорів x86. Семантика інструкцій спирається на посібники Intel та AMD і на синтез спостережених експериментальних даних, подібно до Stratified Synthesis (Heule et al., PLDI 2016). Модель пам'яті — x86-TSO (Sewell et al., CACM 2010).

Повні списки: [споріднені роботи Rattle](../../rattle/RELATED_WORK.md), [посилання AnTT](../../antt/docs/sources.md) і [notices](../../NOTICE).

## Дякуємо

Дякуємо [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) і [Latchkey](https://latchkey.dev) за підтримку Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Ліцензія

Copyright 2026 Anthropic PBC

Код ліцензовано за [Apache License 2.0](../../LICENSE), якщо файл `NOTICE` чи ліцензія теки не кажуть іншого. [`NOTICE`](../../NOTICE) фіксує відомості про чужу роботу.
