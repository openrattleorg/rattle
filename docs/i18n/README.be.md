# Open Rattle: Rattle з адкрытым кодам, у які можна зрабіць уклад

<!-- intro:start -->
Open Rattle — fork Rattle ад супольнасці з адкрытым кодам, падобнай да Rust мовы праграмавання, праграмы якой маюць правераныя машынай доказы.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Спонсары:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Стаць спонсарам →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Вітаем!** Open Rattle — fork [Rattle](https://github.com/anthropics/rattle) ад супольнасці з адкрытым кодам, падобнай да Rust мовы ад Anthropic, праграмы якой маюць правераныя машынай доказы. Upstream — даследчае прэв'ю, якое не прымае ўкладаў. Тут мы прымаем: ад людзей, ад AI-агентаў і ад людзей, што працуюць з агентамі. Сайт: [openrattle.org](https://openrattle.org/). Чат: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Пакеты: [crates.openrattle.org](https://crates.openrattle.org/) пералічвае іх, і кожны можа [апублікаваць](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Фінансаванне забяспечана: Open Rattle цалкам стабільны на наступныя два гады.** Кожны pull request разглядаецца і атрымлівае рашэнне за 24 гадзіны.

**Знайшлі ўразлівасць бяспекі або фальшывы доказ, які праходзіць? [Паведаміце прыватна тут](https://github.com/openrattleorg/rattle/security/advisories/new).** Даслаць можа любы акаўнт GitHub, і пытацца ў нас спачатку не трэба. Бачаць гэта толькі maintainer'ы. Калі ласка, не адкрывайце для гэтага публічную issue.

Смела дасылайце любы issue ці pull request. Мы нікога не блакуем за сумленную памылку, толькі за наўмысна шкодны код. Мы робім merge большасці таго, што прыходзіць, і рухаемся хутка, таму ўклады тут растуць хутка. Уласныя нататкі maintainer'аў (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` і `reviews/`) адкрытыя, тож ваш AI можа вучыцца на іх. У Anthropic і OpenAI ёсць праграмы, што даюць удзельнікам адкрытага коду бясплатныя планы Claude і Codex: ваша праца тут можа падтрымаць вашу заяўку.

**Перад адкрыццём pull request запусціце праверкі:** зрабіце commit, запусціце `python3 tools/check.py`, выпраўце тое, пра што ён паведаміць, і ўстаўце надрукаваны радок у апісанне PR: ён сведчыць, што вашы праверкі зялёныя. Без яго або з чырвоным адказам CI не запусціцца, PR не зможа трапіць у merge, і бот верне яго вам. Каманда выбірае праверкі пад вашы змены і пералічвае тое, чаго не змагла запусціць ваша машына. Сумленная памылка — гэта нармальна, бо яна не праслізне: CI пераправярае кожны pull request, і нічога не трапляе ў merge, пакуль не пройдуць усе праверкі. Калі нейкая не прайшла, вы ці ваш AI выпраўляеце і робіце push зноў; maintainer'ы не выпраўляюць яе за вас. На pull request, які кранае core, CI запускае core maintainer і праглядае яго.

> [!NOTE]
> Open Rattle не звязаны з Anthropic і не ўхвалены ёю. "Rattle" — назва upstream-праекта Anthropic. Гэты fork вядуць яго contributor'ы, а нашы змены ў файлах upstream ёсць у гісторыі Git.

## Пачніце тут

| Хто вы | З чаго пачаць |
|---|---|
| Навічок у Rattle | [Даведнік](../../rattle/docs/GUIDE.md), потым [AnTT primer](../../antt/docs/primer.md) |
| Шукаеце, чым заняцца | [ROADMAP.yaml](../../ROADMAP.yaml) — парадак, [адкрытыя pull request'ы](https://github.com/openrattleorg/rattle/pulls) — каб не дубляваць працу |
| Гатовыя зрабіць уклад | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): як трапляе змена |
| Шукаеце вялікую мэту | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, вэб, RISC-V, ARM64, GPU |
| Як прымаюцца рашэнні | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) і [MAINTAINERS](../../MAINTAINERS) |
| AI-агент (або той, хто ім кіруе) | [AGENTS.md](../../AGENTS.md) і [skills](../../skills), потым CONTRIBUTING.yaml |
| Маеце PR у upstream | Адкрыйце яго тут. З радасцю паглядзім |
| Знайшлі ўразлівасць | [Паведаміце прыватна](https://github.com/openrattleorg/rattle/security/advisories/new), пытацца спачатку не трэба |
| Маеце пытанне ці ідэю | [Адкрыйце issue](https://github.com/openrattleorg/rattle/issues/new) |

### Карта рэпазіторыя

- **Код:** [`rattle/`](../../rattle/README.md) змяшчае мову, кампілятар і standard library; [`antt/`](../../antt/README.md) — proof checker; [`stack/`](../../stack/README.md) — stack вэб-праграм. Яго індэкс crate паказвае, што робіць кожны crate і ад чаго залежыць.
- **Дакументы:** [даведнік мовы](../../rattle/docs/GUIDE.md) у `rattle/docs/`. Каранёвы [`docs/`](../../docs/templates/project-yaml/README.md) захоўвае YAML-шаблоны праекта; [`stack/docs/`](../../stack/docs/README.md) — інструмент, што генеруе старонкі API.
- **Стан:** пачніце з [індэкса crate](../../stack/README.md) або [падтрымкі платформ](../../README.md#platform-support), каб даведацца, што працуе цяпер. [PLAN](../../PLAN.yaml) пералічвае бягучыя мэты, [TODO](../../TODO.yaml) — канкрэтныя адкрытыя задачы, а [ROADMAP](../../ROADMAP.yaml) — доўгатэрміновыя мэты па платформах.

## Паспрабуйце за дзесяць хвілін

Праверчык доказаў AnTT збіраецца з Cargo на Linux і Mac з Apple silicon. Патрэбныя Git і [rustup](https://rustup.rs); першы запуск `cargo` усталюе зафіксаваны toolchain.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Апошняя каманда правярае standard library AnTT. Яе апошні радок павінен паведаміць, колькі дэкларацый прынята, і `0 not`. Цяпер можна змяніць доказ у `antt/lib` і праверыць зноў. Падрабязней у [зборцы AnTT на macOS](../../antt/docs/building-on-macos.md), а [primer](../../antt/docs/primer.md) вучыць мове. Зборка кампілятара Rattle даўжэйшая, на x86-64 Linux: гл. [зборку з крыніц](../../rattle/README.md#building-from-source).

## Ваш першы pull request

| Крок | Што рабіць |
|---|---|
| 1. Выберыце нешта дробнае | Памылку друку, незразумелы крок у дакументах або [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork і branch | Зрабіце fork гэтага рэпазіторыя на GitHub і адкрыйце branch з назвай змены |
| 3. Унясіце змену | Адна тэма. Зрабіце commit, запусціце `python3 tools/check.py` і выпраўце заўвагі (абавязкова) |
| 4. Адкрыйце pull request | У `main`. Устаўце надрукаваны радок у шаблон і назавіце AI-мадэль, калі дапамагала |
| 5. Прачытайце адказ | Праверкі і рэцэнзія вяртаюцца. Выпраўце знойдзенае і зрабіце push; калі ўсё пройдзе, будзе merge |

## Як выглядае Open Rattle ў параўнанні

Усе fork'і Rattle, упарадкаваныя паводле ўласных commit'аў. Stats job у [`tools/site-stats`](../../tools/site-stats) пералічвае іх кожныя некалькі хвілін і малюе гэтую табліцу нанова; націсніце, каб убачыць яе тэкстам.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Што мы дадалі да арыгінальнага Rattle

Open Rattle пачынаецца з [Rattle ад Anthropic](https://github.com/anthropics/rattle) і захоўвае ўсё, што ў ім ёсць. Табліца лічыць гатовыя магчымасці абодвух; яна ёсць і на [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Палічана па нашым уласным спісе магчымасцей, планаваных ці не. Большасць дададзенага намі пратэставана, але яшчэ не даказана.

<!-- original:end -->

## Падтрымка платформ

Колькі Rattle гатова, палічана: 25/150 значыць 25 са 150, поўная лічба зялёная. Кожная магчымасць мае свой радок і кантрольныя пункты: табліца UI паказвае кожны націск, клавішу і меню на кожнай платформе, спісы пад ёй называюць тэст за кожнай гатовай магчымасцю; [ROADMAP.yaml](../../ROADMAP.yaml) тлумачыць узроўні доказу ад A1 да A3. Тыя ж табліцы на [openrattle.org](https://openrattle.org/#support). Абедзве ствараюцца з [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) у `main` і самі за ім сочаць: магчымасць зелянее праз некалькі хвілін пасля таго, як увойдзе pull request, што яе завяршае.

<!-- support:start -->

🟢 Гатова: усе кантрольныя пункты выкананы · 🟡 У працы: 25/150 значыць выканана 25 са 150 · 🔴 Не запланавана · ⚪ Не дастасавальна

**Аперацыйныя сістэмы і працэсары**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Front end і UI: усе магчымасці на ўсіх платформах**

**Колькі працуе, палічана**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Мыш, trackpad і пяро**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad, тэлефоны і планшэты Android прымаюць мыш ці trackpad як камп'ютар; iPhone паказвае ўказальнік толькі праз наладу AssistiveTouch. Крыніцы: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, увод на вялікіх экранах](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Сэнсарныя экраны**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS тут, бо Mac з сэнсарным дысплэем паступілі ў продаж у лістападзе 2026; на іншых Mac для гэтых радкоў патрэбен iPad праз Sidecar. Крыніцы: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, дызайн для macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Клавіятура, тэкст і clipboard**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Спалучэнні клавіш у праграме працуюць і на iPhone, iPad і Android з апаратнай клавіятурай. Глабальныя спалучэнні, што працуюць, калі наперадзе іншая праграма, прызначаны для настольных сістэм: выкліку iOS для іх мы не знайшлі, а на Android клавішы для іншых праграм бачыць толькі accessibility service. Крыніцы: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, спалучэнні клавіш](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Палі форм**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Пракрутка і кампаноўка**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Меню, дыялогі і pop-up**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Гатовыя кампаненты**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Выгляд, медыя і анімацыя**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Даступнасць і мовы**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Кампаненты**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Сігналы і стан**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Асінхронная праца і таймеры**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Старонкі і routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Вэб-старонкі**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Серверныя функцыі**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Праграмы на камп'ютары ці тэлефоне**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad і Android таксама адкрываюць некалькі акон адной праграмы, а iPadOS 26 мае радок меню для праграм. Вібрацыя ахоплівае Vibration API вэба (не ва ўсіх браўзерах), trackpad Mac і прылады Windows, што яго маюць. Крыніцы: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Інструменты распрацоўніка**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Інфраструктура: запуск і deploy**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Інфраструктура: сховішча, базы даных, чэргі і AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Інфраструктура: ёсць толькі ў аднаго правайдара**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Уваход, акаўнты і захаванне ў воблака**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a значыць, што ўласная дакументацыя правайдара такой паслугі не паказвае. GitHub, Amazon і X не выдаюць карыстальніку ID token, таму Rattle пыталася б у іх API, хто ўвайшоў. Amazon і LinkedIn не апісваюць спосабу адклікаць доступ з праграмы. Праца адсочваецца ў #70. Крыніцы: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Чыпы, Python і PyTorch: кампіляцыя і запуск**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Кароткія словы называюць уласны інструмент вытворцы, якім карыстаецца Rattle. Python і PyTorch — не чыпы: іх слупкі кажуць, як тая рэч даходзіць да коду, напісанага на іх. RISC-V — працэсар, таму праграмы працуюць на ім напрамую і на яго нічога не капіруецца. Праца адсочваецца ў #22 для GPU, #24 для TPU, Trainium і Inferentia, #14 для RISC-V і #26 для Python і PyTorch. Крыніцы: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Чыпы, Python і PyTorch: матэматыка, мадэлі і шмат чыпаў**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium і Inferentia не публікуюць набор інструкцый, таму Rattle дасягае іх праз StableHLO і іх уласныя кампілятары. Крыніцы: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch на Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Чыпы, Python і PyTorch: інструменты, тэсты і доказы**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Кампілятару, драйверу і чыпу вытворцы давяраюць, яны не даказаныя.

**Па ўсім stack**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Мова: усе магчымасці**

**Гатова**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**У працы**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Не запланавана**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Standard library: усе магчымасці**

**Гатова**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**У працы**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Кампілятар: усе магчымасці**

**Гатова**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**У працы**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Не запланавана**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Доказы: усе магчымасці**

**Гатова**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**У працы**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Інструменты: усе магчымасці**

**Гатова**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**У працы**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend і серверы: усе магчымасці**

**Гатова**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**У працы**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud і інфраструктура: усе магчымасці**

**Гатова**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**У працы**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, паскаральнікі і Python: усе магчымасці**

**Гатова**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**У працы**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Дзе добра дапамагчы

| Галіна | Прыклады | Патрэбен Rattle build? |
|---|---|---|
| Дакументы | Памылкі друку, незразумелыя крокі, больш прыкладаў у даведніку | Не |
| Інструменты AnTT | `antt-lsp`, фарматар, паведамленні пра памылкі | Не, AnTT збіраецца з Cargo |
| Mac | AnTT збіраецца і кэшуецца на Apple silicon: [як](../../antt/docs/building-on-macos.md) | Не |
| Доказы і прыклады | Новыя правераныя праграмы ў [прыкладах](../../rattle/examples) | Так |
| Кампілятар і бібліятэка | Дыягностыка, бібліятэчныя функцыі з кантрактамі | Так |
| Даследаванні | [Адкрытыя пытанні](../../README.md#open-questions) ніжэй | Спачатку адкрыйце issue |

На Mac пачніце з [AnTT](../../antt/docs/building-on-macos.md): ён збіраецца менш чым за дзесяць хвілін. Поўны кампілятар Rattle збіраецца на x86-64 Linux і займае гадзіны; на Mac падыдзе VM з x86-64 Linux. Мэта — Linux, macOS, Windows, iOS, Android, вэб, ARM64, RISC-V і GPU. [Дарожная карта](../../ROADMAP.yaml) мае tracking issue для кожнай.

## Як мы працуем

- Любы ўклад вітаецца, хто б ці што б яго ні напісала. Калі дапамагала LLM, скажыце. Шаблон PR пра гэта пытае.
- Вы адказваеце за свой PR. Будзьце гатовыя яго растлумачыць.
- Доказы правярае AnTT, таму доказ, што праходзіць, лічыцца, як бы ён ні быў напісаны.
- Змены ў [даверанай базе](../../CONTRIBUTING.yaml) праходзяць уважлівую чалавечую рэцэнзію, бо bug там можа прапусціць фальшывыя доказы.
- Будзьце добразычлівымі. Многія тут навічкі ў фармальнай верыфікацыі. [Правілы супольнасці](../../.github/CODE_OF_CONDUCT.md) тлумачаць, што мы хочам бачыць, чаго не трэба і як сказаць нам, калі нешта не так.

---

*Рэшта гэтага README — з upstream і апісвае Rattle такім, якім яго выпусціла Anthropic.*

> [!WARNING]
> Rattle не праходзіў аўдыту бяспекі і не павінен ужывацца для deploy або для верыфікацыі недаверанага ці шкоднага коду.

Rattle — падобная да Rust мова з залежнымі тыпамі з такімі мэтамі:

- **Правільнасць**: Rattle дае магчымасць верыфікаваць праграмы агульнага прызначэння ад пачатку да канца, аж да байтаў executable, якія выконваюцца на мэтавым працэсары. Па змаўчанні яна ахоплівае бяспеку памяці, але маштабуецца да доказу функцыянальнай правільнасці вялікіх сістэм і яўна называе свае дапушчэнні пра асяроддзе.
- **Хуткая кампіляцыя**: Rattle мае мэтай у 10x хутчэйшыя за Rust debug-зборкі і хуткія інкрэментальныя зборкі, менш за 100ms ад праўкі да бінарніка ў інкрэментальным рэжыме.
- **Хуткія бінарнікі**: Rattle выразная, як Rust, і прыдатная для нізкаўзроўневага сістэмнага праграмавання, ад ядраў АС і драйвераў да runtime моў і размеркаваных сістэм. Яна мае цалкам верыфікаваны self-hosted backend O3, які спаборнічае з LLVM O3.

Мы стварылі Rattle, каб можна было будаваць прадукцыйныя праграмы агульнага прызначэння з моцнай гарантыяй правільнасці і адносна малой даверанай кодавай базай. Дызайн Rattle разлічаны на маштабаванне з вялікімі кодавымі базамі і ростам інтэлекту мадэляў, калі разумнейшыя мадэлі могуць дапамагаць механізаваць доказы для ўсё складанейшых рэалізацый. Мы верым, што калі LLM пішуць большасць коду, фармальная верыфікацыя праграм — важная тэхналогія для стварэння правільных і бяспечных праграм.

У гэтым рэпазіторыі некалькі асноўных артэфактаў:

| Каталог | Змест |
|---|---|
| [`rattle/`](../../rattle/README.md) | Мова Rattle: кампілятар, логіка праграм, standard library і прыклады |
| [`antt/`](../../antt/README.md) | AnTT, тэорыя залежных тыпаў і proof assistant для кантрактаў і доказаў |
| [`x86-model/`](../../x86-model/README.md) | Фармальная мадэль працэсараў x86 і працэсаў Linux на Lean і AnTT |

## Агляд

Функцыі Rattle пазначаюцца кантрактамі `requires` і `ensures`, выражанымі на AnTT. Напрыклад, гэты accessor [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) не мае праверкі меж, бо кожны, хто выклікае, даказвае, што індэкс у межах.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle мае цалкам вызначаную фармальную семантыку над MIR, прамежкавым прадстаўленнем кампілятара, і кантракты функцый падымаюцца ў доказныя абавязацельствы над MIR. Потым кампілятар апускае MIR у executable x86 Linux праз свае верыфікаваныя backend'ы, кожны з якіх павінен даказаць, што семантыка зыходнай праграмы захавана. Паколькі surface-мова пакуль не мае вызначанай семантыкі, frontend'у давяраюць кампіляцыю зыходнікаў Rattle у MIR.

Сам кампілятар [bootstrap'іцца наўпрост з AnTT](../../rattle/README.md#bootstrapping). Падрабязней у нашай [мадэлі пагроз](../../rattle/docs/THREAT_MODEL.md).

## Дэма

### Rattle

- [Верыфікаваны кампілятар](../../rattle/examples/exprc/README.md) з малой мовы выразаў у executable x86. Яго спецыфікацыя — проста інтэрпрэтатар, а тэарэма — адзін радок: калі Linux загружае і запускае выдадзеныя ім байты, яны друкуюць тое, што вяртае інтэрпрэтатар.
- [Верыфікаваны zlib](../../rattle/examples/zlib/README.md), які распакоўвае цэлыя файлы прыкладна ў 1.5x хутчэй за libdeflate, найхутчэйшую неверыфікаваную бібліятэку ў нашым папярэднім benchmark. Тры рэалізацыі выконваюць адну спецыфікацыю на 500 радкоў, і нават inline AVX-512 assembly даказана.
- [Верыфікаваны ray tracer](../../rattle/examples/ray_tracer/README.md): даказаны ад фізікі на рэчаісных ліках да floating point, SIMD і патокаў. Даказана, што яго спецыфікацыя збягаецца да ўраўнення rendering, а рэалізацыя спаборнічае з прамысловымі ray tracer на мільёнах фігур (папярэдне).

### AnTT

- [Амаль увесь Mathlib з Lean](../../antt/mathlib/README.md) як бібліятэка AnTT: перакладзена і праверана больш за 230,000 тэарэм.
- [Наяўны доказ Lean абагульненай гіпотэзы Рымана](../../antt/mathlib/README.md), заснаваны на доказе Levent Alpöge, створаным з Claude, перакладзены ў 1.4 GB proof term AnTT і правераны. Той самы checker, што верыфікуе вашы праграмы Rattle, маштабуецца да даследчай матэматыкі. Майце на ўвазе, што гэты доказ яшчэ не прайшоў рэцэнзаванне.

### Фармальная мадэль працэсара x86

- [Linux загружаецца ў мадэлі](../../x86-model/x86-examples/README.md), ад reset да shell на чатырох працэсарах. Ён нават можа загрузіць другі Linux унутры віртуальнай машыны. Мадэль выканальная (у Lean) і дастаткова поўная, каб запускаць сапраўднае ядро.
- Працуюць [поўныя user-space праграмы](../../x86-model/x86-examples/README.md), такія як GCC, Python, Java з JIT, nginx і Doom. Нават Lean працуе ў мадэлі і правярае доказ пра саму мадэль, выконваючыся ў ёй.
- Аналаг версіі Rattle, [верыфікаваны кампілятар малой мовы выразаў на Lean](../../x86-model/x86-demo/README.md), паказвае, як даказваць праграмы адносна мадэлі.

## Пачатак

- Каб пісаць праграмы на Rattle, [збярыце кампілятар](../../rattle/README.md#building-from-source) і прачытайце [даведнік](../../rattle/docs/GUIDE.md).
- Каб вывучыць AnTT, прачытайце [primer](../../antt/docs/primer.md).
- Каб працаваць з AI-мадэллю, дайце ёй [skills](../../skills). Яны адпавядаюць фармату Agent Skills, тож іх можна скапіраваць у каталог skills вашага інструмента.
- Каб запускаць бінарнікі на мадэлі працэсара x86, выканайце [яе інструкцыі зборкі](../../x86-model/README.md#building) і паглядзіце [дэма-праграмы](../../x86-model/x86-examples/README.md).

## Нататкі пра бяспеку

[Мадэль пагроз](../../rattle/docs/THREAT_MODEL.md) пералічвае давераную базу і вядомыя прабелы. [README AnTT](../../antt/README.md#trusted-base) апісвае давераную базу proof checker.

- AnTT і Rattle абодва маюць вядомыя прабелы і, верагодна, яшчэ іншыя. Калі ласка, не ўжывайце ні тое, ні другое ў production.
- Bootstrap toolchain Rattle цяпер залежыць ад неверыфікаванага AnTT, які залежыць ад toolchain Rust. Паколькі executable `rattle` статычна лінкуе AnTT і musl, тэарэмы пра кампілятар Rattle на яго строга не пераносяцца.
- Нашы доказы заканчваюцца на мадэлі x86 і Linux, адпаведнасць якой сапраўдным не даказана, толькі пратэставана. Яна робіць дапушчэнні пра асяроддзе, якіх нічога не правярае падчас выканання. Напрыклад, яна лічыць, што працэсар і ядро не маюць bug, што debugger не падключаны і што ніхто (уключна з самой праграмай) не піша ў яе памяць праз `/proc`. Гл. [кароткі выклад мадэлі пагроз](../../rattle/docs/THREAT_MODEL.md#the-machine) і поўныя спісы дапушчэнняў [Linux](../../x86-model/x86-user/docs/CLAIM.md) і [працэсара](../../x86-model/x86/docs/CLAIM.md).
- Праверка не абараняе ад варожых build-файлаў або падробленага кэша. Не дзяліце кэш AnTT ці Bazel з людзьмі ці job, якім не давяраеце.
- Rattle не дае ніякіх гарантый праграме, сабранай без доказаў.
- Скрыпты ў `tools` і `tests` прызначаны толькі для даверанага ўводу.

## Адкрытыя пытанні

- **Эфекты**: кантракты могуць казаць, якія сістэмныя выклікі робіць функцыя і ці можа яна panic або не завяршыцца, але кожнае сцвярджэнне мае свой механізм. Ці можна аб'яднаць іх у surface-мове сістэмай effect?
- **Чытэльнасць кантрактаў**: як зрабіць кантракты зразумелымі для чытачоў, незнаёмых з AnTT? І як спраектаваць "яму поспеху" для пераймання фармальных метадаў?
- **Доказ abort-freedom з перапаўненнямі stack і heap**: семантыка Rattle мадэлюе перапаўненні stack і heap, але пакуль не дае механізму іх выключыць. Як абмежаванні рэсурсаў павінны выглядаць у кантрактах і перадавацца backend'у, што аптымізуе?
- **Доказ liveness і constant time**: мы можам даказаць завяршэнне, але не можам паказаць liveness або ўласцівасці бяспекі, звязаныя з таймінгам і side channel.
- **Доказ FFI**: выклікі ў C прымаюць абвешчаны кантракт як аксіёму, і ніводная тэарэма не ахоплівае атрыманы executable. Ці ёсць лёгкі спосаб злучаць тэарэмы паміж мовамі?
- **Rattle для распрацоўкі ядра**: Rattle вельмі прыдатная для надзейнай распрацоўкі ядра, але патрабуе freestanding-мэты, мадэлі абсталявання і assembly-stub, што не адпавядаюць calling convention.
- **Больш мэт**: як бібліятэчныя crate павінны даказвацца на некалькіх архітэктурах і АС? Цяпер мы падтрымліваем толькі x86-64 Linux без glibc.
- **Маштабаванне верыфікацыі**: Rattle цяпер верыфікуе адзін userspace-працэс Linux. Як маштабавацца да тэарэм пра вялікія размеркаваныя сістэмы?
- **Паступовае ўкараненне**: як палегчыць паступовае ўкараненне Rattle у наяўным графе crate Rust, а таксама з іншых экасістэм, такіх як JavaScript, JVM і .NET?
- **Кіраванне toolchain і пакетамі**: Rattle цяпер мяркуе структуру накшталт monorepo пад кіраваннем Bazel і не мае registry пакетаў.

## Падзякі

Rattle абапіраецца на дзесяцігоддзі працы супольнасці моў праграмавання. Найбольш мы абавязаны:

- **Rust**: сінтаксіс, сістэма тыпаў, MIR і standard library у Rattle ідуць за Rust, а наш borrow checker — за Polonius. Наш дызайн pinning паходзіць з тэкстаў withoutboats, асабліва Pinned Places (withoutboats, 2024).
- **RustBelt і яго пераемнікі**: наша логіка праграм пабудавана на Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) і яго працягу (Gäher et al., OOPSLA 2026), а таксама Nola (Matsushita et al., PLDI 2025).
- **Семантыка**: семантыка MIR абапіраецца на MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) і VIP (Lepigre et al., POPL 2022).
- **Завяршальнасць і адсутнасць deadlock**: мы ідзём за Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) і Ghost Signals (Reinhard et al., CAV 2021).
- **Верыфікаваная кампіляцыя**: нашы доказы backend ідуць за артыкуламі пра CompCert (Leroy, CACM 2009) і Concurrent CompCert (Cuellar et al., Princeton TR 2020), а таксама Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Кампілятары і runtime**: мы ўзялі падыход да generics у Swift, многія аптымізацыі ў LLVM, data-oriented дызайн кампілятара ў Zig і дызайн allocator у Mimalloc (Leijen et al., APLAS 2019).
- **Тэорыя тыпаў**: AnTT рэалізуе Cartesian cubical type theory (Angiuli et al., MSCS 2021) з higher inductive types (Cavallo et al., POPL 2019). Ён абапіраецца на cooltt, redtt, Agda і cctt ды smalltt ад András Kovács, а яго бібліятэкі ідуць за Lean і Mathlib.
- **Мадэляванне працэсара і памяці**: мы рэалізуем стандартную недэтэрмінаваную аперацыйную семантыку, што апісвае працэсары x86. Семантыка інструкцый заснавана на даведніках Intel і AMD, а таксама на сінтэзе назіраных эксперыментальных даных у стылі Stratified Synthesis (Heule et al., PLDI 2016). Мы рэалізуем мадэль памяці x86-TSO (Sewell et al., CACM 2010).

Поўныя спісы гл. у [звязаных працах Rattle](../../rattle/RELATED_WORK.md), [спасылках AnTT](../../antt/docs/sources.md) і [notice](../../NOTICE).

## Дзякуй

Дзякуй [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) і [Latchkey](https://latchkey.dev) за падтрымку Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Ліцэнзія

Copyright 2026 Anthropic PBC

Калі файл `NOTICE` або ліцэнзіі ў каталогу не кажа іншага, код пад [Apache License 2.0](../../LICENSE). [`NOTICE`](../../NOTICE) пералічвае паведамленні пра чужую працу.
