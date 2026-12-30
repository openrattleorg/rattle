# Open Rattle: сез өлеш кертә ала торган ачык кодлы Rattle

<!-- intro:start -->
Open Rattle — Rattle'ның ачык кодлы җәмгыять форкы; Rattle — программалары машина тикшергән исбатлаулар йөртә торган, Rust'ка охшаган программалау теле.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Иганәчеләр:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Иганәче булыгыз →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Рәхим итегез!** Open Rattle — [Rattle](https://github.com/anthropics/rattle)'ның ачык кодлы җәмгыять форкы; Rattle — Anthropic'ның Rust'ка охшаган теле, аның программалары машина тикшергән исбатлаулар йөртә. Асыл проект — өлеш кертүләрне кабул итми торган тикшеренү алдан карау. Монда без аларны кабул итәбез: кешеләрдән, AI агентларыннан һәм агентлар белән эшләүче кешеләрдән. Сайт: [openrattle.org](https://openrattle.org/). Чат: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Пакетлар: [crates.openrattle.org](https://crates.openrattle.org/)'та саналган, һәм теләсә кем [берсен бастыра](../../stack/cargo-rattle/GUIDE.md#publish-a-package) ала.

**Финанслау тәэмин ителгән: Open Rattle киләсе ике елга тулысынча тотрыклы.** Һәр pull request 24 сәгать эчендә карала һәм хәл ителә.

**Куркынычсызлык тишеге, яки узып китә торган ялган исбатлау таптыгызмы? [Монда шәхси рәвештә хәбәр итегез](https://github.com/openrattleorg/rattle/security/advisories/new).** Теләсә кайсы GitHub хисабы аны җибәрә ала, һәм башта сорарга кирәк түгел. Аны бары карап торучылар гына күрә ала. Зинһар, моның өчен гавами мәсьәлә ачмагыз.

Теләсә нинди проблема яки pull request'ны курыкмыйча җибәрегез. Намуслы хата өчен беркемне дә беркайчан блокламыйбыз, бары тик махсус зыянлы код өчен генә. Килгәннең күбесен кушабыз һәм тиз хәрәкәт итәбез, шуңа монда өлешләр тиз җыела. Карап торучыларның үз язмалары (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` һәм `reviews/`) ачык, шуңа AI'гыз алардан өйрәнә ала. Anthropic һәм OpenAI ачык код өлеш кертүчеләренә бушлай Claude һәм Codex язылулары бирә торган программалар алып бара: мондагы эшегез гаризагызга ярдәм итә ала.

**Pull request ачканчы тикшерүләрне үткәрегез:** commit ясагыз, `python3 tools/check.py` эшләтегез, ул хәбәр иткәнне төзәтегез һәм ул бастырган юлны PR тасвирламасына куегыз: ул тикшерүләрегезнең яшел икәнен раслый. Аннан башка, яки искергән нәтиҗә белән, CI эшләми, PR кушылмый һәм бот аны сезгә кире кайтара. Боерык үзгәрешегез өчен тикшерүләрне сайлый һәм машинагыз эшләтә алмаганнарын саный. Намуслы хаталар проблема түгел, чөнки алар уза алмый: CI һәр pull request'ны яңадан тикшерә һәм барлык тикшерүләр узмыйча бернәрсә дә кушылмый. Берсе уңышсыз булса, сез яки AI'гыз аны төзәтеп яңадан җибәрә; карап торучылар аны сезнең өчен төзәтми. Зур pull request'ларны төп карап торучылар CI тирәсендә карый.

> [!NOTE]
> Open Rattle Anthropic белән бәйле түгел һәм аның тарафыннан хупланмаган. "Rattle" — Anthropic'ның асыл проектының исеме. Бу форк үз өлеш кертүчеләрен саклый, ә асыл файлларга үзгәрешләребез Git тарихында теркәлгән.

## Моннан башлагыз

| Сез | Кая барырга |
|---|---|
| Rattle'да яңа | [Кулланма](../../rattle/docs/GUIDE.md), аннары [AnTT дәреслеге](../../antt/docs/primer.md) |
| Эш эзлисез | Тәртип өчен [ROADMAP.yaml](../../ROADMAP.yaml), кабатламас өчен [ачык pull request'лар](https://github.com/openrattleorg/rattle/pulls) |
| Өлеш кертергә әзер | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): үзгәрешләр ничек керә |
| Зур максатлар эзлисез | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, web, RISC-V, ARM64, GPU'лар |
| Карарлар ничек кабул ителә | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) һәм [MAINTAINERS](../../MAINTAINERS) |
| AI агенты (яки берсен җибәрәсез) | [AGENTS.md](../../AGENTS.md) һәм [skills](../../skills), аннары CONTRIBUTING.yaml |
| Асыл проектта PR'ыгыз бар | Монда ачыгыз. Без аны күрергә телибез |
| Тишек таптыгыз | [Шәхси хәбәр итегез](https://github.com/openrattleorg/rattle/security/advisories/new), башта сорамагыз |
| Соравыгыз яки фикерегез бар | [Мәсьәлә ачыгыз](https://github.com/openrattleorg/rattle/issues/new) |

### Репозиторий картасы

- **Код:** тел, компилятор һәм төп китапханәләр [`rattle/`](../../rattle/README.md)'да; исбатлау тикшерүчесе [`antt/`](../../antt/README.md)'та; веб-кушымталар стегы [`stack/`](../../stack/README.md)'та. Аның crate индексы һәр crate'ның нәрсә эшләвен һәм нәрсәгә бәйле икәнен күрсәтә.
- **Документлар:** [тел кулланмасы](../../rattle/docs/GUIDE.md) `rattle/docs/`'та. Тамыр [`docs/`](../../docs/templates/project-yaml/README.md)'ында проектның YAML формалары бар; [`stack/docs/`](../../stack/docs/README.md) — API битләрен төзи торган корал.
- **Торыш:** хәзер нәрсә эшләгәнен күрү өчен [crate индексы](../../stack/README.md)ннан яки [платформа ярдәме](../../README.md#platform-support)ннән башлагыз. [PLAN](../../PLAN.yaml) — хәзерге максатлар, [TODO](../../TODO.yaml) — конкрет ачык эш, ә [ROADMAP](../../ROADMAP.yaml) озак вакытлы платформа максатларын саный.

## Ун минутта сынап карагыз

AnTT исбатлау тикшерүчесе Linux'та һәм Apple silicon'лы Mac'та Cargo белән җыела. Git һәм [rustup](https://rustup.rs) кирәк; беренче `cargo` беркетелгән toolchain'ны урнаштыра.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Соңгы боерык AnTT'ның төп китапханәсен тикшерә. Аның соңгы юлы кабул ителгән белдерүләр санын һәм `0 not` хәбәр итәргә тиеш. Хәзер `antt/lib`'та исбатлауны үзгәртеп, яңадан тикшерегез. Тулырак [macOS'та AnTT җыю](../../antt/docs/building-on-macos.md)'да, ә [дәреслек](../../antt/docs/primer.md) телне өйрәтә. Rattle компиляторын җыю x86-64 Linux'та озаграк вакыт ала: [чыганактан җыю](../../rattle/README.md#building-from-source)ны карагыз.

## Беренче pull request'егыз

| Адым | Нәрсә эшләргә |
|---|---|
| 1. Кечкенә нәрсә сайлагыз | Язу хатасы, документтагы ялгыш адым, яки [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork һәм branch | GitHub'та бу репозиторийны fork итеп, үзгәреш исемендәге branch ясагыз |
| 3. Үзгәреш кертегез | Бер тема. Commit, `python3 tools/check.py` эшләтеп төзәтегез (мәҗбүри) |
| 4. Pull request ачыгыз | `main`'га. Бастырылган юлны куегыз һәм AI ярдәм итсә, модельне күрсәтегез |
| 5. Җавапны укыгыз | Тикшерүләр һәм карау эшли. Төзәтеп җибәрегез; барысы узгач кушыла |

## Open Rattle ничек чагыштырыла

Rattle'ның барлык форклары, үз commit'лары буенча тезелгән. [`tools/site-stats`](../../tools/site-stats) эчендәге статистика эше берничә минут саен бу таблицаны яңадан саный һәм сыза; текст буларак күрү өчен басыгыз.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Асыл Rattle'га нәрсә өстибез

Open Rattle [Anthropic'ның Rattle'ыннан](https://github.com/anthropics/rattle) башланды һәм анда булганның барысын да саклый. Таблица икесенең дә тәмамланган функцияләрен саный; ул [openrattle.org](https://openrattle.org/#original)'та да бар.

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Планлаштырылган яки юк, үз функцияләр исемлегебезгә каршы саналган. Интеграцияләребезнең күбесе сыналган, әле исбатланмаган.

<!-- original:end -->

## Платформа ярдәме

Rattle'ның күпмесе тәмамланган, саналган: 25/150 — 150'дән 25 дигән сүз, яшел — барысы да. Һәр функциянең үз юлы һәм контроль нокталары бар: UI таблицалары һәр платформада һәр ишарә, төймә һәм менюны күрсәтә, ә астындагы исемлек һәр тәмамланган функциянең тестын атый; [ROADMAP.yaml](../../ROADMAP.yaml) A1'дән A3'кә кадәр исбатлау дәрәҗәләрен аңлата. Шул ук таблицалар [openrattle.org](https://openrattle.org/#support)'та. Икесе дә `main`'ның [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml)'ыннан ясала һәм үзләре күзәтә: функцияне тәмамлаган pull request кергәч берничә минуттан аны яшел итә.

<!-- support:start -->

🟢 тәмамланган: барлык нокталар үтәлгән · 🟡 киләчәктә: 25/150 — 150'дән 25 үтәлгән · 🔴 планлаштырылмаган · ⚪ кулланылмый

**Операцион системалар һәм процессорлар**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Frontend һәм UI: һәр платформада һәр функция**

**Күпме эш, саналган**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Тычкан, trackpad һәм стилус**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad'лар һәм Android телефоннары белән планшетлары компьютер кебек тычкан яки trackpad кабул итә; iPhone курсорны бары AssistiveTouch көйләве белән генә күрсәтә. Чыганаклар: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, зур экраннарда кертү](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Сенсорлы экран**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS монда, чөнки сенсорлы экранлы Mac 2026 елның ноябрендә сатуга чыкты; башка Mac'ларда бу юлларга Sidecar аша iPad кирәк. Чыганаклар: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Клавиатура, текст һәм алмашу буферы**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Кушымта эчендәге ярлыклар физик клавиатуралы iPhone, iPad һәм Android'та да эшли. Башка кушымта алда булганда эшли торган глобаль ярлыклар — өстәл компьютеры мөмкинлеге: алар өчен iOS чакыруы тапмадык, ә Android'та башка кушымталарның төймәләрен бары accessibility сервисы гына күрә. Чыганаклар: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, клавиатура ярлыклары](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Форма кырлары**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Әйләндерү һәм урнаштыру**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Менюлар, диалоглар һәм popup'лар**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Әзер компонентлар**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Күренеш, медиа һәм хәрәкәт**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Мөмкинлекләр һәм телләр**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Компонентлар**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Сигналлар һәм халәт**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Асинхрон эш һәм таймерлар**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Битләр һәм маршрутлаштыру**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Веб-сайт**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Сервер сервисы**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Өстәл компьютеры яки телефон кушымтасы**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad'лар һәм Android бер кушымтаның берничә тәрәзәсен дә ача, һәм iPadOS 26'да кушымталар өчен меню тасмасы бар. Вибрация вебның Vibration API'сын (барлык браузерда да түгел), Mac trackpad'ын һәм шундый җайланмалы Windows'ны үз эченә ала. Чыганаклар: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Эшләүче кораллары**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Инфраструктура: эшләтү һәм урнаштыру**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Инфраструктура: саклау, мәгълүмат базалары, чиратлар һәм AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Инфраструктура: бары бер провайдер тәкъдим итә**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Керү, хисаплар һәм cloud саклау**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a — провайдерның үз документациясендә андый сервис юк дигән сүз. GitHub, Amazon һәм X шәхес токеннары бирми, шуңа Rattle аларның API'сыннан кем кергәнен сорый. Amazon һәм LinkedIn кушымта үз керүен кире алу ысулын документлаштырмаган. Эш #70'тә күзәтелә. Чыганаклар: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Чиплар, Python һәм PyTorch: җыю һәм эшләтү**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Кыска пунктлар Rattle кулланырга тиеш сатучы коралларын атый. Python һәм PyTorch чип түгел: аларның баганалары нәрсәнең алар өчен язылган кодка ничек барып җитүен әйтә. RISC-V — процессор, шуңа программа анда турыдан-туры эшли һәм бернәрсә дә күчерелми. Эш GPU'лар өчен #22'дә, TPU, Trainium һәм Inferentia өчен #24'тә, RISC-V өчен #14'тә, Python һәм PyTorch өчен #26'да күзәтелә. Чыганаклар: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Чиплар, Python һәм PyTorch: исәпләү, модульләр һәм берничә чип**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium һәм Inferentia instruction set бастырмый, шуңа Rattle аларга StableHLO һәм аларның үз компиляторлары аша барып җитә. Чыганаклар: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [Cloud TPU'да PyTorch](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Чиплар, Python һәм PyTorch: кораллар, тестлар һәм исбатлау**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Сатучыларның компиляторлары, драйверлары һәм чиплары ышанычлы дип кабул ителә, исбатланмаган.

**Бөтен стек буенча**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Тел: һәр функция**

**Тәмамланган**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Киләчәктә**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Планлаштырылмаган**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Төп китапханә: һәр функция**

**Тәмамланган**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Киләчәктә**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Компилятор: һәр функция**

**Тәмамланган**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Киләчәктә**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Планлаштырылмаган**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Исбатлаулар: һәр функция**

**Тәмамланган**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Киләчәктә**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Кораллар: һәр функция**

**Тәмамланган**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Киләчәктә**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend һәм сервер: һәр функция**

**Тәмамланган**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Киләчәктә**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud һәм инфраструктура: һәр функция**

**Тәмамланган**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Киләчәктә**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU'лар, тизләткечләр һәм Python: һәр функция**

**Тәмамланган**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Киләчәктә**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Ярдәм итү өчен яхшы урыннар

| Өлкә | Мисаллар | Rattle җыю кирәкме? |
|---|---|---|
| Документация | Язу хаталары, ялгыш адымнар, күбрәк мисаллар | юк |
| AnTT кораллары | `antt-lsp`, форматлаучы, хата хәбәрләре | юк, AnTT Cargo белән җыела |
| Mac | Apple silicon'да AnTT җыю һәм кэшлау: [ничек](../../antt/docs/building-on-macos.md) | юк |
| Исбатлаулар һәм мисаллар | [мисаллар](../../rattle/examples)да яңа тикшерелгән программалар | әйе |
| Компилятор һәм китапханәләр | Диагностика, контрактлы китапханә функцияләре | әйе |
| Тикшеренү | Түбәндәге [ачык сораулар](../../README.md#open-questions) | башта мәсьәлә ачыгыз |

Mac'та [AnTT](../../antt/docs/building-on-macos.md)'тан башлагыз: ул ун минуттан азрак вакытта җыела. Тулы Rattle компиляторы x86-64 Linux'та җыела һәм сәгатьләр ала; Mac'та x86-64 Linux виртуаль машинада эшли. Максатлар — Linux, macOS, Windows, iOS, Android, веб, ARM64, RISC-V һәм GPU'лар. Һәркайсының [юл картасында](../../ROADMAP.yaml) күзәтү мәсьәләсе бар.

## Без ничек эшлибез

- Барлык өлеш кертүчеләргә рәхим итегез, алар кем булса да, код нәрсә язса да. LLM ярдәм итсә, әйтегез. PR формасы сорый.
- PR'ыгыз өчен сез җаваплы. Аны аңлатырга әзер булыгыз.
- AnTT исбатлауларны тикшерә, шуңа узган исбатлау, ничек язылган булса да, дөрес.
- [Ышанычлы нигез](../../CONTRIBUTING.yaml)гә үзгәрешләр игътибарлы кеше каравын ала, чөнки андагы хата ялган исбатлауны уздырып җибәрә ала.
- Ягымлы булыгыз. Монда күп кешеләр формаль тикшерүдә яңа. [Җәмгыять стандартлары](../../.github/CODE_OF_CONDUCT.md) без нәрсә көтүебезне, нәрсә көтмәвебезне һәм берәр нәрсә ялгыш киткәндә ничек хәбәр итәргә кирәклеген әйтә.

---

*Бу README'ның калганы асыл проекттан килә һәм Rattle'ны Anthropic бастырганча тасвирлый.*

> [!WARNING]
> Rattle куркынычсызлык буенча аудит узмаган һәм урнаштыру яки ышанычсыз яисә зыянлы кодны анализлау өчен кулланылырга тиеш түгел.

Rattle — бәйле типлы, Rust'ка охшаган тел, максатлары түбәндәгечә:

- **Дөреслек**: Rattle гомуми программаларны башыннан ахырына кадәр, максат процессор өчен башкарыла торган файл байтларына кадәр тикшерергә мөмкинлек бирә. Бу инвариантлар аша хәтер иминлеген үз эченә ала, ләкин зур программаларның функциональ дөреслек исбатлауларына кадәр җәелә һәм мохит турындагы фаразларны ачык белдерә.
- **Тиз җыю**: Rattle Rust'тан 10 тапкыр тизрәк debug җыюлар һәм тиз инкременталь җыюлар максат итә: инкременталь режимда үзгәртүдән бинарга кадәр 100ms'тан азрак.
- **Тиз бинарлар**: Rattle Rust кебек логика белдерә ала һәм түбән дәрәҗәдәге системалы программалауга туры килә: операцион система ядролары һәм драйверлардан алып тел runtime'нары һәм таратылган системаларга кадәр. Аның тулысынча тикшерелгән үз O3 back end'ы бар, ул LLVM O3 белән ярыша.

Rattle көчле дөреслек гарантияләре һәм кечкенә ышанычлы код нигезе белән гамәли гомуми системалар төзү өчен төзелгән. Rattle зур код базаларына һәм модельләрнең үсә барган сәләтләренә масштаблану өчен эшләнгән, анда акыллы модельләр катлаулы гамәлгә ашыруларны автоматик исбатларга ярдәм итә ала. Без ышанабыз: LLM'нар кодның күбесен язганда, программаларны формаль тикшерү — дөрес һәм имин системалар төзүнең төп технологиясе.

Бу репозиторийда берничә төп компонент бар:

| Каталог | Эчтәлеге |
|---|---|
| [`rattle/`](../../rattle/README.md) | Rattle теле: компилятор, программа логикасы, китапханә, мисаллар |
| [`antt/`](../../antt/README.md) | AnTT, бәйле типлы логика һәм спецификация-исбатлау ярдәмчесе |
| [`x86-model/`](../../x86-model/README.md) | x86 процессорының һәм Linux интерфейсының Lean һәм AnTT'тагы формаль модельләре |

## Гомуми күзәтү

Rattle функцияләре AnTT'та белдерелгән `requires` һәм `ensures` контрактлары белән билгеләнә. Мәсәлән, [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt)'ның бу мөрәҗәгать функциясе чик тикшерми, чөнки һәр чакыручы индексның чик эчендә икәнен исбатлый.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle MIR'ы, компиляторның арадаш күрсәтмәсе, тулысынча билгеләнгән формаль семантикага ия, ә функция спецификацияләре MIR өстендә исбатлау бурычларына күтәрелә. Аннары компилятор MIR'ны тикшерелгән back end белән Linux x86 бинарына төшерә, аның һәр чыганак программаның семантикасын саклавы исбатланырга тиеш. Өслек теле әле билгеләнгән семантикага ия булмаганга, front end Rattle чыганагын MIR'га җыюда ышанычлы дип кабул ителә.

Компиляторның үзе [турыдан-туры AnTT'тан bootstrap ителгән](../../rattle/README.md#bootstrapping). Тулырак безнең [куркыныч моделе](../../rattle/docs/THREAT_MODEL.md)ндә.

## Күрсәтмәләр

### Rattle

- Кечкенә аңлатма теленнән x86 башкарыла торган файлларына [тикшерелгән компилятор](../../rattle/examples/exprc/README.md). Аның спецификациясе — гади интерпретатор, ә теоремасы бер юл: Linux чыгарылган байтларны йөкләп эшләтсә, алар интерпретатор кайтарганны бастыра.
- [Тикшерелгән zlib](../../rattle/examples/zlib/README.md) тулы файлларны libdeflate'тан якынча 1.5 тапкыр тизрәк ача; libdeflate — безнең башлангыч үлчәүләрдә иң тиз тикшерелмәгән китапханә. Өч гамәлгә ашыру шул ук 500 юллы спецификацияне үти, һәм хәтта эчке AVX-512 ассемблеры да исбатланган.
- [Тикшерелгән нур эзләүче](../../rattle/examples/ray_tracer/README.md): реаль саннардагы физикадан йөзүче нокта хаталары, SIMD һәм threads'ка кадәр исбатланган. Аның спецификациясе ихтималлык буенча рендер тигезләмәсенә якыная, һәм аның гамәлгә ашыруы миллион фигуралы сәхнәләрдә сәнәгать нур эзләүчеләре белән ярыша (башлангыч нәтиҗәләр).

### AnTT

- [Lean'ның Mathlib'ы диярлек тулысынча](../../antt/mathlib/README.md) AnTT китапханәсе буларак: 230,000'нән артык теорема тәрҗемә ителгән һәм тикшерелгән.
- [Киңәйтелгән Риман гипотезасының булган Lean исбатлавы](../../antt/mathlib/README.md), Levent Alpöge исбатлавына нигезләнгән, Claude белән формальләштерелгән, 1.4 GB AnTT исбатлау термннарына тәрҗемә ителгән һәм тикшерелгән. Rattle программаларыгызны тикшергән шул ук тикшерүче тикшеренү математикасына кадәр масштаблана. Искәртү: бу исбатлау әле тиңдәшләр каравын узмаган.

### x86 процессорының формаль моделе

- [Linux модель эчендә йөкләнә](../../x86-model/x86-examples/README.md), дүрт процессорда, reset'тан shell'га кадәр. Ул виртуаль машинада икенче Linux'ны да йөкли ала. Модель башкарыла торган (Lean'да) һәм чын ядрону эшләтергә җитәрлек тулы.
- GCC, Python, JIT'лы Java, nginx һәм Doom кебек [тулы userspace программалары](../../x86-model/x86-examples/README.md) эшли. Хәтта Lean да модель эчендә эшли һәм модельнең үзе турында исбатлауларны тикшерә.
- Rattle күрсәтмәсенең Lean'дагы тиңдәше, [Lean'да кечкенә аңлатма теле өчен тикшерелгән компилятор](../../x86-model/x86-demo/README.md), программаларны модельгә каршы ничек исбатларга икәнен күрсәтә.

## Башлау

- Rattle'да системалар язу өчен [компиляторны җыегыз](../../rattle/README.md#building-from-source) һәм [кулланманы](../../rattle/docs/GUIDE.md) укыгыз.
- AnTT өйрәнү өчен [дәреслекне](../../antt/docs/primer.md) укыгыз.
- AI моделе белән эшләү өчен аңа [skills](../../skills) бирегез. Алар Agent Skills стандартына туры килә, шуңа аларны коралыгызның skills каталогына күчерә аласыз.
- x86 процессор моделендә бинарларны эшләтү өчен [җыю күрсәтмәләре](../../x86-model/README.md#building)нә иярегез һәм [демо программаларны](../../x86-model/x86-examples/README.md) карагыз.

## Куркынычсызлык искәрмәләре

[Куркыныч моделе](../../rattle/docs/THREAT_MODEL.md) ышанычлы нигезне һәм билгеле бушлыкларны саный. [AnTT'ның README'сы](../../antt/README.md#trusted-base) исбатлау тикшерүчесенең ышанычлы нигезен тасвирлый.

- AnTT'та да, Rattle'да да билгеле бушлыклар бар, башкалары да булуы ихтимал. Зинһар, аларны җитештерүдә кулланмагыз.
- Rattle'ның хәзерге bootstrap toolchain'ы тикшерелмәгән AnTT'ка бәйле, ә ул Rust toolchain'ына бәйле. `rattle` башкарыла торган файллары AnTT һәм musl'ны статик бәйләгәнгә, Rattle компиляторы теоремасы аларга яхшы кулланылмый.
- Исбатлауларыбыз x86 һәм Linux модельләрендә тәмамлана, алар исбатланмаган, бары чынбарлыкка туры килүе сыналган. Алар мохит турында фаразлар ясый, аларны эшләү вакытында бернәрсә тикшерми. Мәсәлән, процессор һәм ядро bug'сыз, debugger тоташтырылмаган, һәм бернәрсә (программаның үзе дә) `/proc` аша үз хәтеренә язмый дип фаразлый. [Куркыныч моделе кыскачасын](../../rattle/docs/THREAT_MODEL.md#the-machine) һәм [Linux](../../x86-model/x86-user/docs/CLAIM.md) белән [процессор](../../x86-model/x86/docs/CLAIM.md) өчен тулы фаразларны карагыз.
- Тикшерү сезне дошман җыю файлыннан яки агуланган кэштан сакламый. AnTT яки Bazel кэшларын ышанмаган кешеләр яки эшләр белән уртаклашмагыз.
- Rattle исбатлаусыз җыелган программалар турында бернинди гарантия бирми.
- `tools` һәм `tests` эчендәге скриптлар бары ышанычлы кертүләр өчен.

## Ачык сораулар

- **Эффектлар**: спецификация функциянең нинди система чакырулары ясавын, паника ясый яки тәмамланмый аламы икәнен әйтә ала, ләкин һәр раслауның үз механизмы бар. Өслек телендәге эффект системасы аларны берләштерә алырмы?
- **Спецификацияләрнең укылышлылыгы**: спецификацияләрне AnTT белмәгән укучылар ничек аңласын? Һәм тактикаларны кабул итү өчен "уңыш чокыры"н ничек эшләргә?
- **Стек һәм heap бүлү белән deadlock'тан азатлыкны исбатлау**: Rattle семантикасы стек һәм heap бетүен модельли, ләкин аны кире кагу юлын әле бирми. Ресурс чикләре спецификацияләрдә ничек күренергә һәм оптимальләштерүче back end аша ничек узарга тиеш?
- **Liveness һәм даими вакыт исбатлаулары**: тәмамлануны исбатлап була, ләкин вакытка һәм ян каналларга кагылышлы liveness яки куркынычсызлык үзлекләрен белдереп булмый.
- **FFI исбатлаулары**: C'га чакырулар аксиома буларак белдерелгән спецификацияләр ала, һәм чыккан бинарны бер теорема да капламый. Телләр арасында теоремаларны җиңел берләштерү юлы бармы?
- **Ядро программалау өчен Rattle**: Rattle ышанычлы ядро программалауга туры килә, ләкин аңа freestanding максат, аппарат моделе һәм чакыру кагыйдәләрен үтәми торган ассемблер өлешләре кирәк.
- **Күбрәк максатлар**: китапханә crate'ларын күп җыю конфигурацияләре һәм операцион системалар өчен ничек исбатларга? Бүген бары glibc'сыз x86-64 Linux хуплана.
- **Зуррак масштабта тикшерү**: бүген Rattle бер Linux userspace процессын тикшерә. Зур таратылган системалар теоремаларына ничек барып җитәргә?
- **Этаплап кабул итү**: булган Rust crate графында, һәм JavaScript, JVM, .NET кебек башка экосистемалардан Rattle'ны әкренләп кабул итүне ничек җиңеләйтергә?
- **Кораллар һәм пакет идарәсе**: Rattle хәзергә Bazel идарә иткән monorepo'га охшаган урнашуны фаразлый һәм пакет реестры юк.

## Рәхмәт белдерүләр

Rattle программалау телләре җәмгыятенең дистәләгән еллык эшенә нигезләнә. Без иң күбе бурычлы:

- **Rust**: Rattle'ның синтаксисы, тип системасы, MIR'ы һәм төп китапханәсе Rust'ка иярә, ә borrow checker'ыбыз Polonius'ка иярә. Pinning дизайныбыз withoutboats язмаларыннан, бигрәк тә Pinned Places (withoutboats, 2024).
- **RustBelt һәм аның дәвамчылары**: программа логикабыз Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) һәм аның киңәйтүе (Gäher et al., OOPSLA 2026), һәм Nola (Matsushita et al., PLDI 2025) өстендә төзелә.
- **Семантика**: MIR семантикабыз MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) һәм VIP (Lepigre et al., POPL 2022)'ка таяна.
- **Тәмамлану һәм deadlock'тан азатлык**: без Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) һәм Ghost Signals (Reinhard et al., CAV 2021)'ка иярәбез.
- **Тикшерелгән җыю**: back end исбатлавыбыз CompCert (Leroy, CACM 2009) һәм Concurrent CompCert (Cuellar et al., Princeton TR 2020) мәкаләләренә, һәм Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022)'гә иярә.
- **Компилятор һәм runtime**: без Swift'ның generics алымын, LLVM'ның күп оптимизацияләрен, Zig компиляторының мәгълүматка юнәлтелгән дизайнын һәм Mimalloc бүлүчесе дизайнын (Leijen et al., APLAS 2019) кабул иттек.
- **Тип теориясе**: AnTT югары индуктив типлы (Cavallo et al., POPL 2019) Cartesian cubical type theory (Angiuli et al., MSCS 2021)'не гамәлгә ашыра. Ул cooltt, redtt, Agda, һәм András Kovács'ның cctt һәм smalltt өстендә төзелә, ә китапханәсе Lean һәм Mathlib'ка иярә.
- **Процессор һәм хәтер модельләре**: без x86 процессорларын тасвирлый торган стандарт детерминистик булмаган операцион семантиканы гамәлгә ашырабыз. Инструкция семантикасы Intel һәм AMD кулланмалары кушылмасына һәм Stratified Synthesis (Heule et al., PLDI 2016)'тагы кебек күзәтелгән тест мәгълүматына нигезләнә. Без x86-TSO хәтерен модельлибез (Sewell et al., CACM 2010).

Тулы исемлекләр өчен [Rattle'ның бәйле эшләрен](../../rattle/RELATED_WORK.md), [AnTT сылтамаларын](../../antt/docs/sources.md) һәм [notice](../../NOTICE)'ны карагыз.

## Рәхмәт

Open Rattle'ны хуплаганыгыз өчен рәхмәт, [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) һәм [Latchkey](https://latchkey.dev).

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Лицензия

Copyright 2026 Anthropic PBC

`NOTICE` яки файл яисә каталог лицензиясе башкача әйтмәсә, код [Apache 2.0 лицензиясе](../../LICENSE) астында. [`NOTICE`](../../NOTICE) өченче як эшләре турындагы белдерүләрне саный.
