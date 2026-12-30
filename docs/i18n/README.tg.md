# Open Rattle: Rattle-и кушодаасос, ки ба он саҳм гузошта метавонед

<!-- intro:start -->
Open Rattle fork-и кушодаасоси ҷамъиятии Rattle аст, забони барномасозии ба Rust монанд, ки барномаҳояш далелҳои аз ҷониби мошин санҷидашуда доранд.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Сарпарастон:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Сарпараст шавед →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Хуш омадед!** Open Rattle fork-и кушодаасоси ҷамъиятии [Rattle](https://github.com/anthropics/rattle) аст, забони ба Rust монанди Anthropic, ки барномаҳояш далелҳои санҷидаи мошинӣ доранд. Upstream пешнамоиши тадқиқотӣ аст, ки саҳм қабул намекунад. Дар ин ҷо мо қабул мекунем: аз одамон, аз агентҳои AI ва аз одамоне, ки бо агентҳо кор мекунанд. Сомона: [openrattle.org](https://openrattle.org/). Чат: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Бастаҳо: [crates.openrattle.org](https://crates.openrattle.org/) онҳоро номбар мекунад ва ҳар кас метавонад [нашр кунад](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Маблағгузорӣ таъмин аст: Open Rattle барои ду соли оянда комилан устувор аст.** Ҳар pull request баррасӣ мешавад ва дар давоми 24 соат қарор мегирад.

**Осебпазирии амниятӣ ё далели бардурӯғе ёфтед, ки мегузарад? [Дар ин ҷо махфӣ хабар диҳед](https://github.com/openrattleorg/rattle/security/advisories/new).** Ҳар аккаунти GitHub метавонад фиристад ва аз мо пешакӣ пурсидан лозим нест. Онро танҳо maintainer-ҳо мебинанд. Лутфан барои он issue-и кушода накушоед.

Ҳар issue ё pull request-ро озодона фиристед. Мо ҳеҷ касро барои хатои самимӣ манъ намекунем, танҳо барои коди дидаю дониста зараровар. Аксари он чи меояд, merge мекунем ва тез ҳаракат мекунем, бинобар ин саҳмҳо дар ин ҷо зуд ҷамъ мешаванд. Қайдҳои худи maintainer-ҳо (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` ва `reviews/`) кушодаанд, то AI-и шумо аз онҳо омӯзад. Anthropic ва OpenAI барномаҳое доранд, ки ба саҳмгузорони кушодаасос нақшаҳои ройгони Claude ва Codex медиҳанд: кори шумо дар ин ҷо метавонад дархости шуморо дастгирӣ кунад.

**Пеш аз кушодани pull request санҷишҳоро иҷро кунед:** commit кунед, `python3 tools/check.py`-ро иҷро кунед, чизеро, ки гузориш медиҳад, ислоҳ намоед ва сатри чопкардаашро ба тавсифи PR гузоред: он эълон мекунад, ки санҷишҳоятон сабзанд. Бе он ё бо ҷавоби сурх CI оғоз намешавад, PR merge шуда наметавонад ва бот онро ба шумо бармегардонад. Фармон санҷишҳоро мувофиқи тағйироти шумо интихоб мекунад ва он чиро, ки компютери шумо иҷро карда натавонист, номбар менамояд. Хатои самимӣ муқаррарист, чунки гузашта наметавонад: CI ҳар pull request-ро аз нав месанҷад ва то ҳамаи санҷишҳо нагузаранд, ҳеҷ чиз merge намешавад. Агар яке ноком шавад, шумо ё AI-и шумо ислоҳ карда, аз нав push мекунед; maintainer-ҳо онро барои шумо ислоҳ намекунанд. Дар pull request-е, ки ба core дахл дорад, CI-ро core maintainer оғоз мекунад ва онро баррасӣ менамояд.

> [!NOTE]
> Open Rattle бо Anthropic вобаста нест ва аз ҷониби он тасдиқ нашудааст. "Rattle" номи лоиҳаи upstream-и Anthropic аст. Ин fork-ро contributor-ҳои он пеш мебаранд ва тағйироти мо ба файлҳои upstream дар таърихи Git аст.

## Аз ин ҷо оғоз кунед

| Шумо кистед | Аз куҷо оғоз кардан |
|---|---|
| Дар Rattle нав | [Дастур](../../rattle/docs/GUIDE.md), сипас [AnTT primer](../../antt/docs/primer.md) |
| Кор меҷӯед | [ROADMAP.yaml](../../ROADMAP.yaml) барои тартиб, [pull request-ҳои кушода](https://github.com/openrattleorg/rattle/pulls) барои такрор накардани кор |
| Омодаи саҳм гузоштан | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): тағйирот чӣ гуна ворид мешавад |
| Ҳадафи калон меҷӯед | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, веб, RISC-V, ARM64, GPU |
| Қарорҳо чӣ гуна қабул мешаванд | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) ва [MAINTAINERS](../../MAINTAINERS) |
| Агенти AI (ё идоракунандаи он) | [AGENTS.md](../../AGENTS.md) ва [skills](../../skills), сипас CONTRIBUTING.yaml |
| Дар upstream PR доред | Онро дар ин ҷо кушоед. Бо хурсандӣ дида мебароем |
| Осебпазирии амниятӣ ёфтед | [Махфӣ хабар диҳед](https://github.com/openrattleorg/rattle/security/advisories/new), пешакӣ пурсидан лозим нест |
| Савол ё идея доред | [Issue кушоед](https://github.com/openrattleorg/rattle/issues/new) |

### Харитаи репозиторий

- **Код:** [`rattle/`](../../rattle/README.md) забон, компилятор ва standard library-ро дар бар мегирад; [`antt/`](../../antt/README.md) proof checker аст; [`stack/`](../../stack/README.md) stack-и барномаи веб. Индекси crate-и он нишон медиҳад, ки ҳар crate чӣ мекунад ва ба чӣ вобаста аст.
- **Ҳуҷҷатҳо:** [дастури забон](../../rattle/docs/GUIDE.md) зери `rattle/docs/`. [`docs/`](../../docs/templates/project-yaml/README.md) дар реша қолабҳои YAML-и лоиҳаро нигоҳ медорад; [`stack/docs/`](../../stack/docs/README.md) абзорест, ки саҳифаҳои API месозад.
- **Ҳолат:** барои донистани он чи ҳоло кор мекунад, аз [индекси crate](../../stack/README.md) ё [дастгирии платформаҳо](../../README.md#platform-support) оғоз кунед. [PLAN](../../PLAN.yaml) ҳадафҳои ҷориро, [TODO](../../TODO.yaml) вазифаҳои мушаххаси кушодаро, [ROADMAP](../../ROADMAP.yaml) бошад ҳадафҳои дарозмуддати платформаҳоро номбар мекунад.

## Дар даҳ дақиқа санҷед

Санҷандаи далел AnTT бо Cargo дар Linux ва Mac-ҳои Apple silicon сохта мешавад. Ба шумо Git ва [rustup](https://rustup.rs) лозим; иҷрои якуми `cargo` toolchain-и муқарраршударо насб мекунад.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Фармони охирин standard library-и AnTT-ро месанҷад. Сатри охираш бояд гӯяд, ки чанд эълон қабул шуд ва `0 not`. Акнун метавонед далелро зери `antt/lib` тағйир дода, аз нав санҷед. Муфассал дар [сохтани AnTT дар macOS](../../antt/docs/building-on-macos.md), [primer](../../antt/docs/primer.md) бошад забонро меомӯзонад. Сохтани компилятори Rattle дарозтар аст, дар x86-64 Linux: [сохтан аз манбаъ](../../rattle/README.md#building-from-source)-ро бинед.

## Аввалин pull request-и шумо

| Қадам | Чӣ кор кардан |
|---|---|
| 1. Чизи хурд интихоб кунед | Хатои имло, қадами норавшани ҳуҷҷат ё [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork ва branch | Ин репозиторийро дар GitHub fork кунед ва branch бо номи тағйирот кушоед |
| 3. Тағйирот ворид кунед | Як мавзӯъ. Commit кунед, `python3 tools/check.py`-ро иҷро ва гузоришашро ислоҳ кунед (ҳатмӣ) |
| 4. Pull request кушоед | Ба `main`. Сатри чопкардаи фармонро ба қолаб гузоред ва модели AI-и ёридодаро номбар кунед |
| 5. Ҷавобро хонед | Санҷишҳо ва тақриз бармегарданд. Ёфтаҳоро ислоҳ карда, аз нав push кунед; вақте ҳама мегузарад, merge мешавад |

## Open Rattle чӣ гуна муқоиса мешавад

Ҳамаи fork-ҳои Rattle аз рӯи commit-ҳои худашон тартиб дода шудаанд. Stats job дар [`tools/site-stats`](../../tools/site-stats) ҳар чанд дақиқа аз нав шумурда, ин ҷадвалро аз нав мекашад; барои дидани ҳамон ҷадвал ба шакли матн пахш кунед.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Мо ба Rattle-и аслӣ чӣ илова кардем

Open Rattle аз [Rattle-и Anthropic](https://github.com/anthropics/rattle) оғоз мешавад ва ҳама чизи онро нигоҳ медорад. Ин ҷадвал функсияҳои тайёри ҳардуро мешуморад; ҷадвал дар [openrattle.org](https://openrattle.org/#original) низ ҳаст.

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Аз рӯи рӯйхати функсияҳои худи мо шумурда шудааст, хоҳ ба нақша гирифта шуда бошад, хоҳ не. Аксари иловаҳои мо тест шудаанд, ҳанӯз исбот нашудаанд.

<!-- original:end -->

## Дастгирии платформаҳо

Чӣ қадари Rattle тайёр аст, шумурда шуда: 25/150 маънои 25 аз 150 тайёрро дорад, шумораи пурра сабз аст. Ҳар функсия сатр ва нуқтаҳои назоратии худро дорад: ҷадвали UI ҳар пахш, тугма ва менюро дар ҳар платформа нишон медиҳад, рӯйхатҳои зери он тести паси ҳар функсияи тайёрро номбар мекунанд; [ROADMAP.yaml](../../ROADMAP.yaml) сатҳҳои исботи A1 то A3-ро мефаҳмонад. Ҳамон ҷадвалҳо дар [openrattle.org](https://openrattle.org/#support) ҳастанд. Ҳарду аз [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml)-и `main` сохта мешаванд ва онро худашон пайравӣ мекунанд: функсия чанд дақиқа пас аз ворид шудани pull request-и анҷомдиҳанда сабз мешавад.

<!-- support:start -->

🟢 Тайёр: ҳамаи нуқтаҳои назоратӣ иҷро шуданд · 🟡 Дар кор: 25/150 маънои 25 аз 150 иҷрошуда · 🔴 Ба нақша гирифта нашуда · ⚪ Татбиқ намешавад

**Системаҳои амалиётӣ ва протсессорҳо**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Front end ва UI: ҳамаи функсияҳо дар ҳамаи платформаҳо**

**Чӣ қадараш кор мекунад, шумурда**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Муш, trackpad ва қалам**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad-ҳо ва телефону планшетҳои Android муш ё trackpad-ро мисли компютер қабул мекунанд; iPhone нишондиҳандаро танҳо тавассути танзимоти AssistiveTouch нишон медиҳад. Манбаъҳо: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, воридкунӣ дар экранҳои калон](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Экранҳои сенсорӣ**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS дар ин ҷост, чунки Mac-ҳои дорои экрани сенсорӣ ноябри 2026 ба фурӯш баромаданд; дар Mac-ҳои дигар барои ин сатрҳо iPad тавассути Sidecar лозим. Манбаъҳо: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, тарроҳӣ барои macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Клавиатура, матн ва clipboard**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Тугмаҳои зуди дохили барнома бо клавиатураи аппаратӣ дар iPhone, iPad ва Android низ кор мекунанд. Тугмаҳои глобалӣ, ки ҳангоми дар пеш будани барномаи дигар кор мекунанд, барои системаҳои desktop-анд: барои онҳо даъвати iOS наёфтем, дар Android бошад тугмаҳои барномаҳои дигарро танҳо accessibility service мебинад. Манбаъҳо: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, тугмаҳои зуди клавиатура](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Майдонҳои форма**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Ҳаракатдиҳӣ ва ҷойгиршавӣ**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Менюҳо, диалогҳо ва pop-up-ҳо**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Компонентҳои тайёр**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Намуд, медиа ва аниматсия**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Дастрасӣ ва забонҳо**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Компонентҳо**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Сигналҳо ва ҳолат**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Кори асинхронӣ ва таймерҳо**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Саҳифаҳо ва routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Саҳифаҳои веб**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Функсияҳои сервер**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Барномаҳо дар компютер ё телефон**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad-ҳо ва Android низ чанд равзанаи як барномаро мекушоянд ва iPadOS 26 барои барномаҳо сатри меню дорад. Ларзиш Vibration API-и веб (на дар ҳар браузер), trackpad-ҳои Mac ва дастгоҳҳои Windows-и дорои онро фаро мегирад. Манбаъҳо: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Абзорҳои таҳиягар**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Инфра: иҷро ва deploy**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Инфра: нигоҳдорӣ, пойгоҳи додаҳо, навбатҳо ва AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Инфра: танҳо дар як провайдер ҳаст**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Воридшавӣ, аккаунтҳо ва нигоҳдорӣ дар абр**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a маънои онро дорад, ки ҳуҷҷатҳои худи провайдер чунин хидматро нишон намедиҳанд. GitHub, Amazon ва X ба корбар ID token намедиҳанд, бинобар ин Rattle аз API-и онҳо мепурсад, ки кӣ ворид шуд. Amazon ва LinkedIn роҳи аз барнома бозпас гирифтани дастрасиро тавсиф намекунанд. Кор дар #70 пайгирӣ мешавад. Манбаъҳо: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Чипҳо, Python ва PyTorch: компиляция ва иҷро**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Калимаҳои кӯтоҳ абзори худи истеҳсолкунандаро, ки Rattle истифода мебарад, ном мебаранд. Python ва PyTorch чип нестанд: сутунҳои онҳо мегӯянд, ки он чиз ба коди дар онҳо навишташуда чӣ гуна мерасад. RISC-V протсессор аст, бинобар ин барномаҳо дар он рост иҷро мешаванд ва ба он чизе нусха намешавад. Кор дар #22 барои GPU, #24 барои TPU, Trainium ва Inferentia, #14 барои RISC-V ва #26 барои Python ва PyTorch пайгирӣ мешавад. Манбаъҳо: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Чипҳо, Python ва PyTorch: математика, моделҳо ва чандин чип**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium ва Inferentia маҷмӯи дастурҳоро нашр намекунанд, бинобар ин Rattle ба онҳо тавассути StableHLO ва компиляторҳои худашон мерасад. Манбаъҳо: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch дар Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Чипҳо, Python ва PyTorch: абзорҳо, тестҳо ва далелҳо**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Ба компилятор, драйвер ва чипи истеҳсолкунанда бовар карда мешавад, на исбот.

**Дар тамоми stack**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Забон: ҳамаи функсияҳо**

**Тайёр**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Дар кор**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Ба нақша гирифта нашуда**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Standard library: ҳамаи функсияҳо**

**Тайёр**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Дар кор**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Компилятор: ҳамаи функсияҳо**

**Тайёр**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Дар кор**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Ба нақша гирифта нашуда**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Далелҳо: ҳамаи функсияҳо**

**Тайёр**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Дар кор**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Абзорҳо: ҳамаи функсияҳо**

**Тайёр**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Дар кор**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend ва серверҳо: ҳамаи функсияҳо**

**Тайёр**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Дар кор**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud ва инфрасохтор: ҳамаи функсияҳо**

**Тайёр**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Дар кор**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, суръатбахшҳо ва Python: ҳамаи функсияҳо**

**Тайёр**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Дар кор**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Ҷойҳои хуб барои ёрӣ

| Соҳа | Мисолҳо | Rattle build лозим? |
|---|---|---|
| Ҳуҷҷатҳо | Хатоҳои имло, қадамҳои норавшан, мисолҳои бештар дар дастур | Не |
| Абзорҳои AnTT | `antt-lsp`, форматкунанда, паёмҳои хато | Не, AnTT бо Cargo сохта мешавад |
| Mac | AnTT дар Apple silicon сохта ва кэш мешавад: [чӣ гуна](../../antt/docs/building-on-macos.md) | Не |
| Далелҳо ва мисолҳо | Барномаҳои нави санҷидашуда дар [мисолҳо](../../rattle/examples) | Ҳа |
| Компилятор ва китобхона | Диагностика, функсияҳои китобхона бо шартнома | Ҳа |
| Тадқиқот | [Саволҳои кушода](../../README.md#open-questions) дар поён | Аввал issue кушоед |

Дар Mac аз [AnTT](../../antt/docs/building-on-macos.md) оғоз кунед: он дар зери даҳ дақиқа сохта мешавад. Компилятори пурраи Rattle дар x86-64 Linux сохта мешавад ва соатҳо мегирад; дар Mac VM-и x86-64 Linux мешавад. Ҳадаф Linux, macOS, Windows, iOS, Android, веб, ARM64, RISC-V ва GPU аст. [Нақшаи роҳ](../../ROADMAP.yaml) барои ҳар яке tracking issue дорад.

## Мо чӣ гуна кор мекунем

- Ҳар саҳм хуш омадааст, ҳар кӣ ё ҳар чӣ онро навишта бошад. Агар LLM ёрӣ дода бошад, бигӯед. Қолаби PR инро мепурсад.
- Шумо барои PR-и худ масъул ҳастед. Омодаи фаҳмондани он бошед.
- Далелҳоро AnTT месанҷад, бинобар ин далеле, ки мегузарад, чӣ гуна навишта шуда бошад ҳам, ҳисоб аст.
- Тағйирот ба [пойгоҳи боваринок](../../CONTRIBUTING.yaml) баррасии бодиққати инсонӣ мегирад, чунки як bug дар он метавонад далелҳои бардурӯғро гузаронад.
- Меҳрубон бошед. Дар ин ҷо бисёриҳо ба верификатсияи формалӣ навҳоянд. [Қоидаҳои ҷамъият](../../.github/CODE_OF_CONDUCT.md) мефаҳмонанд, ки чиро дидан мехоҳем, чиро набояд кард ва агар чизе нодуруст бошад, ба мо чӣ гуна гӯед.

---

*Боқимондаи ин README аз upstream аст ва Rattle-ро чунон тавсиф мекунад, ки Anthropic нашр кард.*

> [!WARNING]
> Rattle аудити амниятиро нагузаштааст ва набояд барои deploy ё верификатсияи коди боварнашаванда ё зараровар истифода шавад.

Rattle забони ба Rust монанд бо типҳои вобаста аст, бо ҳадафҳои зерин:

- **Дурустӣ**: Rattle имкон медиҳад барномаҳои таъиноти умумӣ аз аввал то охир, то байтҳои executable, ки дар протсессори ҳадаф иҷро мешаванд, верификатсия шаванд. Он бо нобаёнӣ бехатарии хотираро фаро мегирад, вале то исботи дурустии функсионалии низомҳои калон васеъ мешавад ва фарзияҳояшро дар бораи муҳит ошкор мегӯяд.
- **Компиляцияи тез**: Rattle сохтани debug-ро 10x тезтар аз Rust ва сохтани тези инкременталиро ҳадаф мегирад, дар ҳолати инкременталӣ аз таҳрир то бинарӣ камтар аз 100ms.
- **Бинарҳои тез**: Rattle мисли Rust ифоданок аст ва барои барномасозии системавии сатҳи паст мувофиқ, аз ядроҳои ОС ва драйверҳо то runtime-ҳои забон ва низомҳои тақсимшуда. Он backend-и O3-и пурра верификатсияшуда ва self-hosted дорад, ки бо LLVM O3 рақобат мекунад.

Мо Rattle-ро сохтем, то сохтани барномаҳои таъиноти умумии сермаҳсулро бо кафолати қавии дурустӣ ва пойгоҳи коди боваринокнисбатан хурд имконпазир созем. Тарҳи Rattle барои миқёс гирифтан ба пойгоҳҳои коди калон ва афзоиши зеҳни моделҳо пешбинӣ шудааст, ки дар он моделҳои зеҳнноктар метавонанд дар механиконии далелҳо барои татбиқҳои торафт мураккаб ёрӣ диҳанд. Вақте LLM-ҳо бештари кодро менависанд, бовар дорем, ки верификатсияи формалии барномаҳо технологияи муҳим барои сохтани барномаҳои дуруст ва бехатар аст.

Ин репозиторий чанд артефакти асосӣ дорад:

| Феҳрист | Мундариҷа |
|---|---|
| [`rattle/`](../../rattle/README.md) | Забони Rattle: компилятор, мантиқи барнома, standard library ва мисолҳо |
| [`antt/`](../../antt/README.md) | AnTT, назарияи типҳои вобаста ва proof assistant, ки дар он шартномаву далелҳо навишта мешаванд |
| [`x86-model/`](../../x86-model/README.md) | Модели формалии протсессорҳои x86 ва равандҳои Linux дар Lean ва AnTT |

## Шарҳи умумӣ

Функсияҳои Rattle бо шартномаҳои `requires` ва `ensures`, ки дар AnTT ифода мешаванд, аннотатсия мешаванд. Масалан, ин accessor-и [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) санҷиши ҳудуд надорад, чунки ҳар даъваткунанда исбот мекунад, ки индекс дар ҳудуд аст.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle семантикаи формалии пурра муайянро аз рӯи MIR, намояндагии мобайнии компилятор, дорад ва шартномаҳои функсияҳо ба ӯҳдадориҳои исбот аз рӯи MIR бардошта мешаванд. Сипас компилятор MIR-ро тавассути backend-ҳои верификатсияшудааш ба executable-и x86 Linux мефарорад, ки ҳар яки онҳо бояд исбот кунад, ки семантикаи барномаи аслӣ ҳифз мешавад. Азбаски забони surface ҳоло семантикаи муайян надорад, ба frontend бовар карда мешавад, ки манбаи Rattle-ро ба MIR компиляция мекунад.

Худи компилятор [рост аз AnTT bootstrap мешавад](../../rattle/README.md#bootstrapping). Муфассал дар [модели таҳдиди](../../rattle/docs/THREAT_MODEL.md) мо.

## Демоҳо

### Rattle

- [Компилятори верификатсияшуда](../../rattle/examples/exprc/README.md) аз забони хурди ифодаҳо ба executable-ҳои x86. Мушаххасоти он танҳо интерпретатор аст ва теоремааш як сатр: вақте Linux байтҳои баровардаи онро бор карда иҷро мекунад, онҳо он чиро чоп мекунанд, ки интерпретатор бармегардонад.
- [zlib-и верификатсияшуда](../../rattle/examples/zlib/README.md), ки файлҳои пурраро тақрибан 1.5x тезтар аз libdeflate, тезтарин китобхонаи верификатсиянашуда дар benchmark-и пешакии мо, мекушояд. Се татбиқ як мушаххасоти 500-сатраро иҷро мекунанд ва ҳатто assembly-и inline AVX-512 исбот шудааст.
- [Ray tracer-и верификатсияшуда](../../rattle/examples/ray_tracer/README.md): аз физика бо ададҳои ҳақиқӣ то floating point, SIMD ва thread-ҳо исбот шудааст. Мушаххасоти он исбот шудааст, ки ба муодилаи rendering наздик мешавад, ва татбиқаш дар миллионҳо шакл бо ray tracer-ҳои саноатӣ рақобат мекунад (пешакӣ).

### AnTT

- [Қариб тамоми Mathlib-и Lean](../../antt/mathlib/README.md) ҳамчун китобхонаи AnTT: зиёда аз 230,000 теорема тарҷума ва санҷида шудааст.
- [Исботи мавҷудаи Lean барои фарзияи умумишудаи Риман](../../antt/mathlib/README.md), бар асоси исботи Levent Alpöge, ки бо Claude сохта шуд, ба 1.4 GB proof term-ҳои AnTT тарҷума ва санҷида шуд. Ҳамон checker, ки барномаҳои Rattle-и шуморо верификатсия мекунад, то математикаи тадқиқотӣ миқёс мегирад. Дар хотир доред, ки ин исбот ҳанӯз тақриз нашудааст.

### Модели формалии протсессори x86

- [Linux дар модел бор мешавад](../../x86-model/x86-examples/README.md), аз reset то shell дар чаҳор протсессор. Он ҳатто Linux-и дуюмро дар дохили мошини виртуалӣ бор карда метавонад. Модел иҷрошаванда аст (дар Lean) ва барои иҷрои ядрои воқеӣ кофӣ пурра.
- [Барномаҳои пурраи user-space](../../x86-model/x86-examples/README.md) мисли GCC, Python, Java бо JIT, nginx ва Doom кор мекунанд. Ҳатто Lean дар модел кор мекунад ва ҳангоми иҷро дар модел далелеро дар бораи худи модел месанҷад.
- Монанди версияи Rattle, [компилятори верификатсияшуда барои забони хурди ифодаҳо дар Lean](../../x86-model/x86-demo/README.md), нишон медиҳад, ки барномаҳоро нисбат ба модел чӣ гуна исбот кардан мумкин.

## Оғоз

- Барои навиштани барномаҳои Rattle [компиляторро созед](../../rattle/README.md#building-from-source) ва [дастурро](../../rattle/docs/GUIDE.md) хонед.
- Барои омӯхтани AnTT [primer](../../antt/docs/primer.md)-ро хонед.
- Барои кор бо модели AI ба он [skills](../../skills) диҳед. Онҳо формати Agent Skills-ро пайравӣ мекунанд, бинобар ин метавонед ба феҳристи skills-и абзори худ нусха кунед.
- Барои иҷрои бинарҳо дар модели протсессори x86 [дастурҳои сохтани он](../../x86-model/README.md#building)-ро иҷро кунед ва [барномаҳои демо](../../x86-model/x86-examples/README.md)-ро бинед.

## Эзоҳҳои амниятӣ

[Модели таҳдид](../../rattle/docs/THREAT_MODEL.md) пойгоҳи боваринокро мешуморад ва камбудиҳои маълумро номбар мекунад. [README-и AnTT](../../antt/README.md#trusted-base) пойгоҳи боваринокии proof checker-ро тавсиф менамояд.

- AnTT ва Rattle ҳарду камбудиҳои маълум доранд ва эҳтимол боз бештар. Лутфан ҳеҷ кадомро дар production истифода набаред.
- Bootstrap-и toolchain-и Rattle ҳоло ба AnTT-и верификатсиянашуда вобаста аст, ки он ба toolchain-и Rust вобаста мебошад. Азбаски executable-и `rattle` AnTT ва musl-ро статикӣ мепайвандад, теоремаҳо дар бораи компилятори Rattle ба маънои қатъӣ ба он намегузаранд.
- Далелҳои мо дар модели x86 ва Linux ба охир мерасанд, ки мувофиқаташ бо воқеӣ исбот нашуда, танҳо тест шудааст. Он дар бораи муҳит фарзияҳо мекунад, ки ҳангоми иҷро ҳеҷ чиз онҳоро намесанҷад. Масалан, фарз мекунад, ки протсессор ва ядро bug надоранд, debugger пайваст нест ва ҳеҷ кас (аз ҷумла худи барнома) ба хотираи он тавассути `/proc` наменависад. [Хулосаи модели таҳдид](../../rattle/docs/THREAT_MODEL.md#the-machine) ва рӯйхатҳои пурраи фарзияҳои [Linux](../../x86-model/x86-user/docs/CLAIM.md) ва [протсессор](../../x86-model/x86/docs/CLAIM.md)-ро бинед.
- Санҷиш аз файлҳои build-и душманона ё кэши сохта муҳофизат намекунад. Кэши AnTT ё Bazel-ро бо одамон ё job-ҳое, ки бовар надоред, нубоҳам надиҳед.
- Rattle барои барномаи бе далел сохташуда ҳеҷ кафолате намедиҳад.
- Скриптҳои феҳристҳои `tools` ва `tests` танҳо барои вуруди боваринокианд.

## Саволҳои кушода

- **Эффектҳо**: шартномаҳо гуфта метавонанд, ки функсия кадом даъватҳои системавӣ мекунад ва оё panic ё анҷом наёфтанаш мумкин, вале ҳар иддао механизми худро дорад. Оё онҳоро дар забони surface бо низоми effect якҷоя карда метавонем?
- **Хонданшавандагии шартномаҳо**: шартномаҳоро барои хонандагоне, ки бо AnTT ошно нестанд, чӣ гуна фаҳмо кунем? Ва "чоҳи муваффақият"-ро барои қабули усулҳои формалӣ чӣ гуна тарҳ кашем?
- **Исботи abort-freedom бо stack ва heap overflow**: семантикаи Rattle stack ва heap overflow-ро моделсозӣ мекунад, вале ҳоло механизме барои истиснои онҳо намедиҳад. Ҳудудҳои захира дар шартномаҳо чӣ гуна намоён шаванд ва ба backend-и оптимизатсиякунанда чӣ гуна расонда шаванд?
- **Исботи liveness ва constant time**: мо анҷом ёфтанро исбот карда метавонем, вале liveness ё хосиятҳои амниятии марбут ба timing ва side channel-ро нишон дода наметавонем.
- **Исботи FFI**: даъватҳо ба C шартномаи эълоншудаашонро ҳамчун аксиома мегиранд ва ҳеҷ теорема executable-и натиҷаро фаро намегирад. Оё роҳи осон пайваст кардани теоремаҳо байни забонҳо ҳаст?
- **Rattle барои таҳияи ядро**: Rattle барои таҳияи ядрои боваринок хеле мувофиқ аст, вале ҳадафи freestanding, модели таҷҳизот ва assembly stub-ҳое лозим, ки ба calling convention мувофиқ нестанд.
- **Ҳадафҳои бештар**: crate-ҳои китобхона дар чанд меъмории ҳадаф ва ОС чӣ гуна исбот шаванд? Ҳоло мо танҳо x86-64 Linux-и бе glibc-ро дастгирӣ мекунем.
- **Миқёси верификатсия**: Rattle ҳоло як раванди userspace-и Linux-ро верификатсия мекунад. То теоремаҳои низомҳои калони тақсимшуда чӣ гуна миқёс гирем?
- **Ҷорӣ кардани тадриҷӣ**: ҷорӣ кардани Rattle-ро дар графи мавҷудаи crate-ҳои Rust, инчунин аз экосистемаҳои дигар мисли JavaScript, JVM ва .NET чӣ гуна осон кунем?
- **Идораи toolchain ва бастаҳо**: Rattle ҳоло сохтори ба monorepo монандеро, ки Bazel идора мекунад, фарз мекунад ва registry-и баста пешниҳод намекунад.

## Сипосгузорӣ

Rattle бар даҳсолаҳои кори ҷамъияти забонҳои барномасозӣ такя мекунад. Бештар аз ҳама қарздорем:

- **Rust**: синтаксис, низоми типҳо, MIR ва standard library-и Rattle ҳама Rust-ро пайравӣ мекунанд, borrow checker-и мо бошад Polonius-ро. Тарҳи pinning-и мо аз навиштаҳои withoutboats, хусусан Pinned Places (withoutboats, 2024), омадааст.
- **RustBelt ва идомадиҳандагони он**: мантиқи барномаи мо бар Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) ва идомаи он (Gäher et al., OOPSLA 2026), инчунин Nola (Matsushita et al., PLDI 2025) сохта шудааст.
- **Семантика**: семантикаи MIR бар MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) ва VIP (Lepigre et al., POPL 2022) такя мекунад.
- **Анҷомёбӣ ва бедедлокӣ**: мо Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) ва Ghost Signals (Reinhard et al., CAV 2021)-ро пайравӣ мекунем.
- **Компиляцияи верификатсияшуда**: далелҳои backend-и мо мақолаҳои CompCert (Leroy, CACM 2009) ва Concurrent CompCert (Cuellar et al., Princeton TR 2020), инчунин Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022)-ро пайравӣ мекунанд.
- **Компиляторҳо ва runtime-ҳо**: равиши generics-ро аз Swift, бисёр оптимизатсияҳоро аз LLVM, тарҳи data-oriented-и компиляторро аз Zig ва тарҳи allocator-ро аз Mimalloc (Leijen et al., APLAS 2019) гирифтем.
- **Назарияи типҳо**: AnTT Cartesian cubical type theory (Angiuli et al., MSCS 2021)-ро бо higher inductive type-ҳо (Cavallo et al., POPL 2019) татбиқ мекунад. Он бар cooltt, redtt, Agda ва cctt ва smalltt-и András Kovács такя мекунад ва китобхонаҳояш Lean ва Mathlib-ро пайравӣ менамоянд.
- **Моделсозии протсессор ва хотира**: мо семантикаи амалиётии стандартии ғайридетерминистиро татбиқ мекунем, ки протсессорҳои x86-ро тавсиф мекунад. Семантикаи дастурҳо ба дастурномаҳои Intel ва AMD ва синтези маълумоти таҷрибавии мушоҳидашуда ба услуби Stratified Synthesis (Heule et al., PLDI 2016) асос ёфтааст. Мо модели хотираи x86-TSO (Sewell et al., CACM 2010)-ро татбиқ мекунем.

Рӯйхатҳои пурраро дар [корҳои марбут ба Rattle](../../rattle/RELATED_WORK.md), [истинодҳои AnTT](../../antt/docs/sources.md) ва [notice-ҳо](../../NOTICE) бинед.

## Ташаккур

Ташаккур ба [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) ва [Latchkey](https://latchkey.dev) барои дастгирии Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Литсензия

Copyright 2026 Anthropic PBC

Ба ғайр аз ҳолатҳое, ки файли `NOTICE` ё литсензия дар феҳрист дигар мегӯяд, код таҳти [Apache License 2.0](../../LICENSE) аст. [`NOTICE`](../../NOTICE) эзоҳҳоро дар бораи кори дигарон номбар мекунад.
