# Open Rattle: салым кошо ала турган ачык булактуу Rattle

<!-- intro:start -->
Open Rattle — Rattle'дин ачык булактуу коомчулук fork'у; Rattle — программалары машина текшерген далилдер менен келген, Rust'ка окшош программалоо тили.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Демөөрчүлөр:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Демөөрчү болуңуз →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Кош келиңиз!** Open Rattle — [Rattle](https://github.com/anthropics/rattle)'дин ачык булактуу коомчулук fork'у; Rattle — Anthropic'тин Rust'ка окшош тили, анын программалары машина текшерген далилдер менен келет. Upstream — салым кабыл албаган изилдөө алдын ала версиясы. Бул жерде биз кабыл алабыз: адамдардан, AI агенттеринен жана агенттер менен иштеген адамдардан. Сайт: [openrattle.org](https://openrattle.org/). Чат: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Пакеттер: [crates.openrattle.org](https://crates.openrattle.org/) аларды тизмелейт жана ар ким [жарыялай алат](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Каржылоо камсыздалган: Open Rattle кийинки эки жылга толук туруктуу.** Ар бир pull request каралып, 24 сааттын ичинде чечим алат.

**Коопсуздук алсыздыгын же өтүп кеткен жалган далилди таптыңызбы? [Бул жерден жеке кабарлаңыз](https://github.com/openrattleorg/rattle/security/advisories/new).** Каалаган GitHub аккаунту жөнөтө алат жана бизден алдын ала суроонун кереги жок. Аны maintainer'лер гана көрөт. Ал үчүн ачык issue ачпаңыз.

Каалаган issue же pull request'ти эркин жөнөтүңүз. Чынчыл ката үчүн эч кимге тыюу салбайбыз, атайылап зыяндуу код үчүн гана. Келгендердин көбүн merge кылып, тез кыймылдайбыз, андыктан бул жерде салымдар тез топтолот. Maintainer'лердин өз жазуулары (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` жана `reviews/`) ачык, AI'ыңыз алардан үйрөнө алат. Anthropic жана OpenAI ачык булак салымчыларына акысыз Claude жана Codex пландарын берген программаларды жүргүзүшөт: бул жердеги ишиңиз арызыңызды колдой алат.

**Pull request ачардан мурун текшерүүлөрдү иштетиңиз:** commit кылып, `python3 tools/check.py` иштетиңиз, ал кабарлаганды оңдоп, чыгарган сабын PR сүрөттөмөсүнө чаптаңыз: ал текшерүүлөрүңүз жашыл экенин билдирет. Ансыз же кызыл жооп менен CI башталбайт, PR merge боло албайт жана бот аны сизге кайтарат. Буйрук өзгөрткөнүңүзгө ылайык текшерүүлөрдү тандайт жана компьютериңиз иштете албаганын тизмелейт. Чынчыл ката кадимки нерсе, анткени ал өтүп кете албайт: CI ар бир pull request'ти кайра текшерет жана бардык текшерүү өтмөйүнчө эч нерсе merge болбойт. Бирөө кулаганда, сиз же AI'ыңыз оңдоп, кайра push кыласыз; maintainer'лер аны сиз үчүн оңдошпойт. Core'го тийген pull request'те CI'ды core maintainer баштайт жана аны карап чыгат.

> [!NOTE]
> Open Rattle Anthropic менен байланышы жок жана анын жактыруусун алган эмес. "Rattle" — Anthropic'тин upstream долбоорунун аталышы. Бул fork'ту анын contributor'лары жүргүзөт, upstream файлдарына киргизген өзгөртүүлөрүбүз Git тарыхында.

## Ушул жерден баштаңыз

| Сиз кимсиз | Кайдан баштоо керек |
|---|---|
| Rattle'де жаңысыз | [Колдонмо](../../rattle/docs/GUIDE.md), анан [AnTT primer](../../antt/docs/primer.md) |
| Кыла турган иш издеп жатасыз | Тартиби үчүн [ROADMAP.yaml](../../ROADMAP.yaml), ишти кайталабоо үчүн [ачык pull request'терди](https://github.com/openrattleorg/rattle/pulls) караңыз |
| Салым кошууга даярсыз | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): өзгөртүү кантип кирет |
| Чоң максат издеп жатасыз | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, веб, RISC-V, ARM64, GPU |
| Чечимдер кантип кабыл алынат | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) жана [MAINTAINERS](../../MAINTAINERS) |
| AI агенти (же аны башкарган) | [AGENTS.md](../../AGENTS.md) жана [skills](../../skills), анан CONTRIBUTING.yaml |
| Upstream'де PR'ыңыз бар | Аны бул жерде ачыңыз. Кубануу менен карайбыз |
| Коопсуздук алсыздыгын таптыңыз | [Жеке кабарлаңыз](https://github.com/openrattleorg/rattle/security/advisories/new), алдын ала суроонун кереги жок |
| Сурооңуз же идеяңыз бар | [Issue ачыңыз](https://github.com/openrattleorg/rattle/issues/new) |

### Репозиторий картасы

- **Код:** [`rattle/`](../../rattle/README.md) тилди, компиляторду жана standard library'ни камтыйт; [`antt/`](../../antt/README.md) — proof checker; [`stack/`](../../stack/README.md) — веб колдонмо stack'и. Анын crate индекси ар бир crate эмне кыларын жана эмнеге көз каранды экенин көрсөтөт.
- **Документтер:** [тил колдонмосу](../../rattle/docs/GUIDE.md) `rattle/docs/` астында. Тамырдагы [`docs/`](../../docs/templates/project-yaml/README.md) долбоордун YAML үлгүлөрүн сактайт; [`stack/docs/`](../../stack/docs/README.md) — API барактарын жаратуучу курал.
- **Абалы:** азыр эмне иштээрин билүү үчүн [crate индексинен](../../stack/README.md) же [платформа колдоосунан](../../README.md#platform-support) баштаңыз. [PLAN](../../PLAN.yaml) учурдагы максаттарды, [TODO](../../TODO.yaml) так ачык тапшырмаларды, [ROADMAP](../../ROADMAP.yaml) болсо узак мөөнөттүү платформа максаттарын тизмелейт.

## Он мүнөттө байкап көрүңүз

Далил текшергич AnTT Linux жана Apple silicon Mac'тарда Cargo менен курулат. Git жана [rustup](https://rustup.rs) керек; биринчи `cargo` иштетүү бекитилген toolchain'ди орнотот.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Акыркы буйрук AnTT'тин standard library'син текшерет. Анын соңку сабы канча жарыялоо кабыл алынганын жана `0 not` деп айтышы керек. Эми `antt/lib` астындагы далилди өзгөртүп, кайра текшере аласыз. Толугураак [AnTT'ти macOS'то куруу](../../antt/docs/building-on-macos.md) макаласында, ал эми [primer](../../antt/docs/primer.md) тилди үйрөтөт. Rattle компиляторун куруу узагыраак, x86-64 Linux'та: [булактан курууну](../../rattle/README.md#building-from-source) караңыз.

## Биринчи pull request'иңиз

| Кадам | Эмне кылуу керек |
|---|---|
| 1. Кичинекей нерсе тандаңыз | Жазуу катасы, документтеги түшүнүксүз кадам же [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork жана branch | Бул репозиторийди GitHub'да fork кылып, өзгөртүүнүн аты менен branch ачыңыз |
| 3. Өзгөртүү киргизиңиз | Бир тема. Commit кылып, `python3 tools/check.py` иштетип, кабарларын оңдоңуз (милдеттүү) |
| 4. Pull request ачыңыз | `main` бутагына. Буйрук чыгарган сапты үлгүгө чаптап, жардам берген AI модели болсо, атаңыз |
| 5. Жоопту окуңуз | Текшерүүлөр жана рецензия кайтат. Табылганын оңдоп, кайра push кылыңыз; баары өткөндө merge болот |

## Open Rattle кантип салыштырылат

Rattle'дин бардык fork'тору өз commit'тери боюнча иреттелген. [`tools/site-stats`](../../tools/site-stats) ичиндеги stats job бир нече мүнөт сайын кайра санап, бул таблицаны жаңыдан тартат; ошол таблицаны текст түрүндө көрүү үчүн басыңыз.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Баштапкы Rattle'ге эмне коштук

Open Rattle [Anthropic'тин Rattle'инен](https://github.com/anthropics/rattle) башталат жана андагынын баарын сактайт. Бул таблица экөөнүн бүткөн функцияларын санайт; таблица [openrattle.org](https://openrattle.org/#original) сайтында да бар.

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Пландалганына же пландалбаганына карабай, өзүбүздүн функция тизмебиз боюнча саналган. Кошконубуздун көбү тесттелген, али далилдене элек.

<!-- original:end -->

## Платформа колдоосу

Rattle'дин канчасы даяр экени саналган: 25/150 — 150дүн 25и даяр, толук сан жашыл. Ар бир функциянын өз сабы жана текшерүү чекиттери бар: UI таблицасы ар бир платформадагы ар бир басуу, баскыч жана менюну көрсөтөт, астындагы тизмелер ар бир бүткөн функциянын артындагы тестти атайт; [ROADMAP.yaml](../../ROADMAP.yaml) A1ден A3кө чейинки далилдөө деңгээлдерин түшүндүрөт. Ошол таблицалар [openrattle.org](https://openrattle.org/#support) сайтында. Экөө тең `main` ичиндеги [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) негизинде курулуп, аны өздөрү ээрчийт: функцияны бүтүргөн pull request киргенден бир нече мүнөт өткөндө ал жашылга айланат.

<!-- support:start -->

🟢 Бүттү: бардык текшерүү чекиттери аткарылды · 🟡 Жүрүп жатат: 25/150 — 150дүн 25и аткарылды · 🔴 Пландалган эмес · ⚪ Колдонулбайт

**Операциялык системалар жана процессорлор**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Front end жана UI: бардык платформадагы бардык функция**

**Канчасы иштейт, саналган**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Чычкан, trackpad жана калем**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad'дер жана Android телефондору менен планшеттери чычканды же trackpad'ди компьютердей кабыл алат; iPhone көрсөткүчтү AssistiveTouch орнотуусу аркылуу гана көрсөтөт. Булактар: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, чоң экрандарда киргизүү](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Сенсордук экрандар**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS бул жерде, анткени сенсордук дисплейи бар Mac'тар 2026-жылы ноябрда сатыкка чыкты; башка Mac'тарда бул саптарга Sidecar аркылуу iPad керек. Булактар: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, macOS үчүн дизайн](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Клавиатура, текст жана clipboard**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Колдонмо ичиндеги тез баскычтар аппараттык клавиатура менен iPhone, iPad жана Android'до да иштейт. Башка колдонмо алдыда турганда иштеген глобалдык баскычтар десктоп системалары үчүн: алар үчүн iOS чакыруусун тапкан жокпуз, ал эми Android'до башка колдонмолорго арналган баскычтарды accessibility service гана көрөт. Булактар: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, клавиатура тез баскычтары](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Форма талаалары**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Жылдыруу жана жайгашуу**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Менюлар, диалогдор жана pop-up'тар**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Даяр компоненттер**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Көрүнүш, медиа жана анимация**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Жеткиликтүүлүк жана тилдер**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Компоненттер**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Сигналдар жана абал**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Асинхрондуу иш жана таймерлер**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Барактар жана routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Веб барактар**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Сервер функциялары**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Компьютердеги же телефондогу колдонмолор**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad'дер жана Android да бир колдонмонун бир нече терезесин ачат, ал эми iPadOS 26'да колдонмолор үчүн меню тилкеси бар. Дирилдөө вебдин Vibration API'син (бардык браузерде жок), Mac trackpad'дерин жана ага ээ Windows түзмөктөрүн камтыйт. Булактар: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Иштеп чыгуучу куралдары**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Инфра: иштетүү жана deploy**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Инфра: сактоо, маалымат базалары, кезектер жана AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Инфра: бир гана провайдерде бар**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Кирүү, аккаунттар жана булутка сактоо**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a — провайдердин өз документтеринде мындай кызмат көрсөтүлбөйт дегени. GitHub, Amazon жана X колдонуучуга ID token бербейт, андыктан Rattle ким киргенин алардын API'синен сурайт. Amazon жана LinkedIn программадан уруксатты кайтарып алуу жолун сүрөттөбөйт. Иш #70 ичинде көзөмөлдөнөт. Булактар: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Чиптер, Python жана PyTorch: компиляция жана иштетүү**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Кыска сөздөр Rattle колдонгон өндүрүүчүнүн өз куралын атайт. Python жана PyTorch чип эмес: алардын мамычалары ошол нерсе аларда жазылган кодго кантип жетерин айтат. RISC-V — процессор, андыктан программалар анда түз иштейт жана ага эч нерсе көчүрүлбөйт. Иш GPU үчүн #22, TPU, Trainium жана Inferentia үчүн #24, RISC-V үчүн #14, Python жана PyTorch үчүн #26 ичинде көзөмөлдөнөт. Булактар: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Чиптер, Python жана PyTorch: математика, моделдер жана көп чип**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium жана Inferentia нускамалар топтомун жарыялабайт, андыктан Rattle аларга StableHLO жана алардын өз компиляторлору аркылуу жетет. Булактар: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [Cloud TPU'дагы PyTorch](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Чиптер, Python жана PyTorch: куралдар, тесттер жана далилдер**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Өндүрүүчүнүн компиляторуна, драйверине жана чибине ишенилет, алар далилдене элек.

**Бүт stack боюнча**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Тил: бардык функция**

**Даяр**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Жүрүп жатат**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Пландалган эмес**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Standard library: бардык функция**

**Даяр**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Жүрүп жатат**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Компилятор: бардык функция**

**Даяр**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Жүрүп жатат**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Пландалган эмес**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Далилдер: бардык функция**

**Даяр**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Жүрүп жатат**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Куралдар: бардык функция**

**Даяр**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Жүрүп жатат**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend жана серверлер: бардык функция**

**Даяр**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Жүрүп жатат**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud жана инфраструктура: бардык функция**

**Даяр**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Жүрүп жатат**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, ылдамдаткычтар жана Python: бардык функция**

**Даяр**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Жүрүп жатат**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Жардам берүүгө жакшы жерлер

| Тармак | Мисалдар | Rattle build керекпи? |
|---|---|---|
| Документтер | Жазуу каталары, түшүнүксүз кадамдар, колдонмого көбүрөөк мисал | Жок |
| AnTT куралдары | `antt-lsp`, форматтоочу, ката билдирүүлөрү | Жок, AnTT Cargo менен курулат |
| Mac | AnTT Apple silicon'до курулат жана кэштелет: [кантип](../../antt/docs/building-on-macos.md) | Жок |
| Далилдер жана мисалдар | [Мисалдар](../../rattle/examples) ичине жаңы текшерилген программалар | Ооба |
| Компилятор жана китепкана | Диагностика, келишимдүү китепкана функциялары | Ооба |
| Изилдөө | Төмөндөгү [ачык суроолор](../../README.md#open-questions) | Адегенде issue ачыңыз |

Mac'та [AnTT](../../antt/docs/building-on-macos.md) менен баштаңыз: ал он мүнөткө жетпей курулат. Толук Rattle компилятору x86-64 Linux'та курулат жана сааттарды алат; Mac'та x86-64 Linux VM жарайт. Максат — Linux, macOS, Windows, iOS, Android, веб, ARM64, RISC-V жана GPU. [Жол картасында](../../ROADMAP.yaml) ар биринин tracking issue'су бар.

## Кантип иштейбиз

- Ким же эмне жазса да, ар кандай салым кош келет. LLM жардам берсе, айтыңыз. PR үлгүсү муну сурайт.
- PR'ыңызга өзүңүз жооптуусуз. Аны түшүндүрүүгө даяр болуңуз.
- Далилдерди AnTT текшерет, андыктан өткөн далил кандай жазылса да эсептелет.
- [Ишенимдүү базага](../../CONTRIBUTING.yaml) кирген өзгөртүүлөр адам тарабынан кылдат каралат, анткени андагы бир bug жалган далилдерди өткөрүп жибериши мүмкүн.
- Боорукер болуңуз. Бул жерде көпчүлүк формалдуу верификацияга жаңы. [Коомчулук эрежелери](../../.github/CODE_OF_CONDUCT.md) эмнени көргүбүз келерин, эмнени калтырыш керектигин жана бир нерсе туура эмес болсо, бизге кантип айтууну түшүндүрөт.

---

*Бул README'нин калган бөлүгү upstream'ден алынган жана Rattle'ди Anthropic чыгарган абалында сүрөттөйт.*

> [!WARNING]
> Rattle коопсуздук аудитинен өткөн эмес жана аны deploy үчүн же ишенимсиз же зыяндуу кодду верификациялоо үчүн колдонбоо керек.

Rattle — төмөнкү максаттары бар, Rust'ка окшош, көз каранды типтүү тил:

- **Тууралык**: Rattle жалпы максаттагы программаларды башынан аягына чейин, максаттуу процессордо аткарылуучу executable байттарына чейин верификациялоого мүмкүндүк берет. Демейде эс тутум коопсуздугун камтыйт, бирок чоң системалардын функционалдык тууралыгын далилдөөгө чейин кеңейет жана чөйрө жөнүндөгү божомолдорун ачык айтат.
- **Тез компиляция**: Rattle Rust'ка салыштырмалуу 10x тезирээк debug куруулорду жана тез инкременттик куруулорду, инкременттик режимде түзөтүүдөн бинарга чейин 100ms'ден аз убакытты максат кылат.
- **Тез бинарлар**: Rattle Rust сыяктуу туюндуруучу жана ОС ядролору менен драйверлерден тил runtime'дары жана бөлүштүрүлгөн системаларга чейинки төмөнкү деңгээлдеги системалык программалоого жарайт. Анын LLVM O3 менен атаандаша алган, толук верификацияланган, self-hosted O3 backend'и бар.

Биз Rattle'ди тууралыктын күчтүү кепилдиги жана салыштырмалуу кичине ишенимдүү код базасы бар жогорку өндүрүмдүү жалпы максаттагы программаларды курууга мүмкүндүк берүү үчүн жараттык. Rattle дизайны чоң код базаларына жана модель интеллектинин өсүшүнө жараша масштабданууга арналган, мында акылдуураак моделдер барган сайын татаал ишке ашыруулар үчүн далилдерди механикалаштырууга жардам бере алат. LLM'дер коддун көбүн жазганда, программаларды формалдуу верификациялоо туура жана коопсуз программа куруунун маанилүү технологиясы деп ишенебиз.

Бул репозиторийде бир нече негизги артефакт бар:

| Каталог | Мазмуну |
|---|---|
| [`rattle/`](../../rattle/README.md) | Rattle тили: компилятору, программа логикасы, standard library'си жана мисалдары |
| [`antt/`](../../antt/README.md) | AnTT — келишимдер менен далилдер жазылган көз каранды типтер теориясы жана proof assistant |
| [`x86-model/`](../../x86-model/README.md) | x86 процессорлору жана Linux процесстеринин Lean жана AnTT'теги формалдуу модели |

## Жалпы көрүнүш

Rattle функциялары AnTT'те туюнтулган `requires` жана `ensures` келишимдери менен белгиленет. Мисалы, [`Vec`'тин](../../rattle/tests/programs/vec/vec/src/lib.rt) бул accessor'унда чек ара текшерүүсү жок, анткени ар бир чакыруучу индекс чекте экенин далилдейт.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle'де компилятордун аралык өкүлчүлүгү MIR боюнча толук аныкталган формалдуу семантика бар жана функция келишимдери MIR боюнча далилдөө милдеттенмелерине көтөрүлөт. Андан соң компилятор MIR'ди верификацияланган backend'дери аркылуу x86 Linux executable'ына түшүрөт, ар бир backend баштапкы программанын семантикасы сакталарын далилдеши керек. Surface тилинде азырынча аныкталган семантика жок болгондуктан, frontend Rattle булагын MIR'ге компиляциялоодо ишенимге алынат.

Компилятордун өзү [түздөн-түз AnTT'тен bootstrap жасалат](../../rattle/README.md#bootstrapping). Толугураак [коркунуч моделибизди](../../rattle/docs/THREAT_MODEL.md) караңыз.

## Демолор

### Rattle

- Кичинекей туюнтмалар тилинен x86 executable'дарына [верификацияланган компилятор](../../rattle/examples/exprc/README.md). Анын спецификациясы жөн гана интерпретатор, ал эми теоремасы бир сап: Linux ал чыгарган байттарды жүктөп иштеткенде, алар интерпретатор кайтарганды басып чыгарат.
- Алдын ала benchmark'ыбыздагы эң тез верификацияланбаган китепкана libdeflate'тен болжол менен 1.5x тез бүт файлдарды ачкан [верификацияланган zlib](../../rattle/examples/zlib/README.md). Үч ишке ашыруу бирдей 500 саптуу спецификацияны аткарат, ал тургай inline AVX-512 assembly да далилденген.
- [Верификацияланган ray tracer](../../rattle/examples/ray_tracer/README.md): чыныгы сандардагы физикадан floating point, SIMD жана thread'дерге чейин далилденген. Анын спецификациясы rendering теңдемесине жакындашары далилденген, ал эми ишке ашыруусу миллиондогон формада өнөр жай ray tracer'лери менен атаандашат (алдын ала).

### AnTT

- AnTT китепканасы катары [Lean Mathlib'тин дээрлик баары](../../antt/mathlib/README.md): 230,000ден ашуун теорема которулуп, текшерилген.
- Levent Alpöge'нин Claude менен жасаган далилине негизделген [Жалпыланган Риман гипотезасынын бар Lean далили](../../antt/mathlib/README.md), 1.4 GB AnTT proof term'дерине которулуп текшерилген. Rattle программаларыңызды верификациялаган ошол checker изилдөө математикасына чейин масштабдалат. Бул далил али рецензиядан өтө элек экенин эске алыңыз.

### x86 процессорунун формалдуу модели

- [Linux моделде жүктөлөт](../../x86-model/x86-examples/README.md): reset'тен төрт процессордогу shell'ге чейин. Ал виртуалдык машинанын ичинде экинчи Linux'ту да жүктөй алат. Модель аткарылат (Lean'де) жана чыныгы ядрону иштетүүгө жетиштүү толук.
- GCC, Python, JIT'и бар Java, nginx жана Doom сыяктуу [толук user-space колдонмолор](../../x86-model/x86-examples/README.md) иштейт. Ал тургай Lean да моделде иштеп, моделде иштеп жатып, моделдин өзү тууралуу далилди текшерет.
- Rattle версиясынын окшошу — [Lean'деги кичинекей туюнтмалар тили үчүн верификацияланган компилятор](../../x86-model/x86-demo/README.md) — программаларды моделге карата кантип далилдөөнү көрсөтөт.

## Баштоо

- Rattle программаларын жазуу үчүн [компиляторду куруп](../../rattle/README.md#building-from-source), [колдонмону](../../rattle/docs/GUIDE.md) окуңуз.
- AnTT үйрөнүү үчүн [primer](../../antt/docs/primer.md) окуңуз.
- AI модели менен иштөө үчүн ага [skills](../../skills) бериңиз. Алар Agent Skills форматын ээрчийт, андыктан куралыңыздын skills каталогуна көчүрсөңүз болот.
- Бинарларды x86 процессор моделинде иштетүү үчүн [анын куруу көрсөтмөлөрүн](../../x86-model/README.md#building) аткарып, [демо колдонмолорду](../../x86-model/x86-examples/README.md) караңыз.

## Коопсуздук эскертүүлөрү

[Коркунуч модели](../../rattle/docs/THREAT_MODEL.md) ишенимдүү базаны санап, белгилүү кемчиликтерди тизмелейт. [AnTT README'си](../../antt/README.md#trusted-base) proof checker'дин ишенимдүү базасын сүрөттөйт.

- AnTT менен Rattle экөөндө тең белгилүү кемчиликтер бар, дагы көп болушу мүмкүн. Экөөнү тең production'до колдонбоңуз.
- Rattle toolchain'ин bootstrap жасоо азыр верификацияланбаган AnTT'ке, ал болсо Rust toolchain'ине көз каранды. `rattle` executable'ы AnTT жана musl'ду статикалык байланыштыргандыктан, Rattle компилятору жөнүндөгү теоремалар ага катуу маанисинде өтпөйт.
- Далилдерибиз x86 жана Linux моделинде аяктайт, анын чыныгыларына дал келиши далилденген эмес, тесттелген гана. Ал чөйрө жөнүндө божомолдорду жасайт жана аларды иштөө учурунда эч нерсе текшербейт. Мисалы, процессор менен ядродо bug жок, debugger туташкан эмес жана эч ким (программанын өзү да) `/proc` аркылуу анын эс тутумуна жазбайт деп божомолдойт. [Коркунуч моделинин кыскачасын](../../rattle/docs/THREAT_MODEL.md#the-machine) жана [Linux](../../x86-model/x86-user/docs/CLAIM.md) менен [процессор](../../x86-model/x86/docs/CLAIM.md) божомолдорунун толук тизмелерин караңыз.
- Текшерүү душмандык build файлдарынан же жасалма кэштен коргобойт. AnTT же Bazel кэшин ишенбеген адамдар же job'дор менен бөлүшпөңүз.
- Rattle далилсиз курулган программага эч кандай кепилдик бербейт.
- `tools` жана `tests` каталогдорундагы скрипттер ишенимдүү киргизүү үчүн гана.

## Ачык суроолор

- **Эффекттер**: келишимдер функция кандай система чакырууларын жасашы жана panic кылышы же бүтпөй калышы мүмкүн экенин айта алат, бирок ар бир дооматтын өз механизми бар. Аларды surface тилинде effect системасы менен бириктире алабызбы?
- **Келишимдердин окулушу**: AnTT менен тааныш эмес окурмандарга келишимдерди кантип түшүнүктүү кылабыз? Жана формалдуу ыкмаларды кабыл алуу үчүн "ийгилик чуңкурун" кантип долбоорлойбуз?
- **Stack жана heap overflow менен abort-freedom'ду далилдөө**: Rattle семантикасы stack жана heap overflow'лорду моделдейт, бирок азырынча аларды жокко чыгаруучу механизм бербейт. Ресурс чектери келишимдерде кандай көрүнүп, оптималдаштыруучу backend'ге кантип өткөрүлүшү керек?
- **Liveness жана constant time'ды далилдөө**: аяктоону далилдей алабыз, бирок liveness'ти же timing жана side channel'ге байланыштуу коопсуздук касиеттерин көрсөтө албайбыз.
- **FFI'ни далилдөө**: C'ге чакыруулар жарыяланган келишимин аксиома катары алат жана натыйжалык executable'ды эч бир теорема камтыбайт. Тилдер аралык теоремаларды оңой бириктирүүнүн жолу барбы?
- **Ядро иштеп чыгуу үчүн Rattle**: Rattle жогорку ишенимдүү ядро иштеп чыгууга абдан ылайыктуу, бирок freestanding максат, аппараттык модель жана calling convention'го туура келбеген assembly stub'дар керек.
- **Көбүрөөк максаттар**: китепкана crate'тери бир нече максаттуу архитектура жана ОСте кантип далилдениши керек? Азыр glibc'сиз x86-64 Linux'ту гана колдойбуз.
- **Верификацияны масштабдоо**: Rattle азыр бир userspace Linux процессин верификациялайт. Чоң бөлүштүрүлгөн системалардын теоремаларына чейин кантип масштабдайбыз?
- **Акырындык менен киргизүү**: Rattle'ди бар Rust crate графында, ошондой эле JavaScript, JVM жана .NET сыяктуу башка тил экосистемаларынан акырындык менен киргизүүнү кантип жеңилдетебиз?
- **Toolchain жана пакет башкаруу**: Rattle азыр Bazel башкарган monorepo сыяктуу түзүлүштү болжойт жана пакет registry'син бербейт.

## Ыраазычылык

Rattle программалоо тилдери коомчулугунун ондогон жылдык эмгегине таянат. Эң көп карыздар болгондорубуз:

- **Rust**: Rattle синтаксиси, тип системасы, MIR жана standard library'нин баары Rust'ты ээрчийт, ал эми borrow checker'ибиз Polonius'ту. Pinning дизайныбыз withoutboats жазгандарынан, айрыкча Pinned Places (withoutboats, 2024) эмгегинен келип чыккан.
- **RustBelt жана анын улантуучулары**: программа логикабыз Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) жана анын уландысы (Gäher et al., OOPSLA 2026), ошондой эле Nola (Matsushita et al., PLDI 2025) негизинде курулган.
- **Семантика**: MIR семантикасы MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) жана VIP (Lepigre et al., POPL 2022) эмгектерине таянат.
- **Аяктоо жана deadlock'суздук**: биз Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) жана Ghost Signals (Reinhard et al., CAV 2021) эмгектерин ээрчийбиз.
- **Верификацияланган компиляция**: backend далилдерибиз CompCert (Leroy, CACM 2009) жана Concurrent CompCert (Cuellar et al., Princeton TR 2020) тууралуу макалаларды, ошондой эле Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022) эмгегин ээрчийт.
- **Компиляторлор жана runtime'дар**: generics ыкмасын Swift'тен, көптөгөн оптималдаштыруулорду LLVM'ден, компилятордун data-oriented дизайнын Zig'ден жана allocator дизайнын Mimalloc'тон (Leijen et al., APLAS 2019) алдык.
- **Типтер теориясы**: AnTT higher inductive type'тары (Cavallo et al., POPL 2019) бар Cartesian cubical type theory'ни (Angiuli et al., MSCS 2021) ишке ашырат. Ал cooltt, redtt, Agda жана András Kovács'тин cctt жана smalltt долбоорлоруна таянат, ал эми китепканалары Lean менен Mathlib'ти ээрчийт.
- **Процессор жана эс тутумду моделдөө**: x86 процессорлорун сүрөттөгөн стандарттуу детерминисттик эмес операциялык семантиканы ишке ашырабыз. Нускамалар семантикасы Intel жана AMD колдонмолоруна, ошондой эле Stratified Synthesis (Heule et al., PLDI 2016) стилинде байкалган эксперимент маалыматтарын синтездөөгө негизделген. x86-TSO эс тутум моделин (Sewell et al., CACM 2010) ишке ашырабыз.

Толук тизмелерди [Rattle'ге байланыштуу эмгектер](../../rattle/RELATED_WORK.md), [AnTT шилтемелери](../../antt/docs/sources.md) жана [notice'тер](../../NOTICE) бөлүмдөрүнөн караңыз.

## Рахмат

Open Rattle'ди колдогону үчүн [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) жана [Latchkey](https://latchkey.dev) компанияларына рахмат.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Лицензия

Copyright 2026 Anthropic PBC

Каталогдогу `NOTICE` же лицензия файлы башкача айтпаса, код [Apache License 2.0](../../LICENSE) боюнча. [`NOTICE`](../../NOTICE) башкалардын эмгегине тиешелүү эскертмелерди тизмелейт.
