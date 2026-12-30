# Open Rattle: өзіңіз үлес қоса алатын ашық кодты Rattle

<!-- intro:start -->
Open Rattle — Rattle-дің ашық кодты қауымдастық fork-ы; Rattle — бағдарламалары машина тексерген дәлелдемелермен келетін Rust тәрізді бағдарламалау тілі.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Демеушілер:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Демеуші болыңыз →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Қош келдіңіз!** Open Rattle — [Rattle](https://github.com/anthropics/rattle)-дің ашық кодты қауымдастық fork-ы; Rattle — Anthropic-тің Rust тәрізді тілі, оның бағдарламалары машина тексерген дәлелдемелермен келеді. Upstream — үлес қабылдамайтын зерттеу алдын ала нұсқасы. Мұнда біз қабылдаймыз: адамдардан, AI агенттерінен және агенттермен жұмыс істейтін адамдардан. Сайт: [openrattle.org](https://openrattle.org/). Чат: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Пакеттер: [crates.openrattle.org](https://crates.openrattle.org/) оларды тізеді; кез келген адам [жариялай алады](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Қаржыландыру қамтамасыз етілген: Open Rattle келесі екі жылға толық тұрақты.** Әр pull request тексеріліп, 24 сағат ішінде шешім алады.

**Қауіпсіздік осалдығын немесе өтіп кететін жалған дәлелдемені таптыңыз ба? [Мұнда жеке хабарлаңыз](https://github.com/openrattleorg/rattle/security/advisories/new).** Кез келген GitHub аккаунты жібере алады, бізден алдын ала сұраудың қажеті жоқ. Оны тек maintainer-лер көреді. Ол үшін ашық issue ашпауыңызды өтінеміз.

Кез келген issue немесе pull request-ті еркін жіберіңіз. Адал қате үшін ешкімге тыйым салмаймыз, тек әдейі зиянды код үшін ғана. Келгеннің көбін merge жасап, жылдам қозғаламыз, сондықтан мұнда үлес тез жиналады. Maintainer-лердің өз жазбалары (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` және `reviews/`) ашық, сондықтан AI-ыңыз солардан үйрене алады. Anthropic мен OpenAI ашық код үлескерлеріне тегін Claude және Codex жоспарларын беретін бағдарламалар жүргізеді: мұндағы жұмысыңыз өтініміңізді қолдай алады.

**Pull request ашар алдында тексерулерді іске қосыңыз:** commit жасап, `python3 tools/check.py` іске қосыңыз, хабарлағанын түзетіп, басып шығарған жолын PR сипаттамасына салыңыз: ол тексерулеріңіздің жасыл екенін мәлімдейді. Онсыз немесе қызыл жауаппен CI басталмайды, PR merge бола алмайды және бот оны сізге қайтарады. Команда өзгерткеніңізге сай тексерулерді таңдап, машинаңыз іске қоса алмағанын тізеді. Адал қате қалыпты, себебі ол өтіп кете алмайды: CI әр pull request-ті қайта тексереді және барлық тексеру өтпейінше ештеңе merge болмайды. Біреуі құласа, сіз немесе AI-ыңыз түзетіп, қайта push жасайсыз; maintainer-лер оны сіз үшін түзетпейді. Core-ге тиетін pull request-те CI-ды core maintainer бастайды және оны қарайды.

> [!NOTE]
> Open Rattle Anthropic-пен байланысты емес және оның мақұлдауын алмаған. "Rattle" — Anthropic-тің upstream жобасының атауы. Бұл fork-ты оның contributor-лары жүргізеді, ал upstream файлдарына енгізген өзгерістеріміз Git тарихында.

## Осы жерден бастаңыз

| Сіз кімсіз | Неден бастау керек |
|---|---|
| Rattle-ге жаңасыз | [Нұсқаулық](../../rattle/docs/GUIDE.md), содан кейін [AnTT primer](../../antt/docs/primer.md) |
| Істейтін іс іздеп жүрсіз | Реті үшін [ROADMAP.yaml](../../ROADMAP.yaml), ал жұмысты қайталамау үшін [ашық pull request-терді](https://github.com/openrattleorg/rattle/pulls) қараңыз |
| Үлес қосуға дайынсыз | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): өзгеріс қалай кіреді |
| Үлкен мақсат іздеп жүрсіз | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, веб, RISC-V, ARM64, GPU |
| Шешімдер қалай қабылданады | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) және [MAINTAINERS](../../MAINTAINERS) |
| AI агенті (немесе оны басқарушы) | [AGENTS.md](../../AGENTS.md) мен [skills](../../skills), содан кейін CONTRIBUTING.yaml |
| Upstream-да PR-ыңыз бар | Оны осында ашыңыз. Қуана қараймыз |
| Қауіпсіздік осалдығын таптыңыз | [Жеке хабарлаңыз](https://github.com/openrattleorg/rattle/security/advisories/new), алдын ала сұраудың қажеті жоқ |
| Сұрағыңыз немесе идеяңыз бар | [Issue ашыңыз](https://github.com/openrattleorg/rattle/issues/new) |

### Репозиторий картасы

- **Код:** [`rattle/`](../../rattle/README.md) тілді, компиляторды және standard library-ді қамтиды; [`antt/`](../../antt/README.md) — proof checker; [`stack/`](../../stack/README.md) — веб қолданба stack-і. Оның crate индексі әр crate не істейтінін және неге тәуелді екенін көрсетеді.
- **Құжаттар:** [тіл нұсқаулығы](../../rattle/docs/GUIDE.md) `rattle/docs/` астында. Түбірдегі [`docs/`](../../docs/templates/project-yaml/README.md) жобаның YAML үлгілерін сақтайды; [`stack/docs/`](../../stack/docs/README.md) — API беттерін жасайтын құрал.
- **Күйі:** қазір не жұмыс істейтінін білу үшін [crate индексінен](../../stack/README.md) немесе [платформа қолдауынан](../../README.md#platform-support) бастаңыз. [PLAN](../../PLAN.yaml) ағымдағы мақсаттарды, [TODO](../../TODO.yaml) нақты ашық тапсырмаларды тізеді, ал [ROADMAP](../../ROADMAP.yaml) ұзақ мерзімді платформа нысаналарын көрсетеді.

## Он минутта байқап көріңіз

Дәлелдеме тексергіш AnTT Linux пен Apple silicon Mac-тарда Cargo арқылы құрастырылады. Git пен [rustup](https://rustup.rs) керек; алғашқы `cargo` іске қосуы бекітілген toolchain-ді орнатады.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Соңғы команда AnTT-тің standard library-ін тексереді. Оның соңғы жолы қанша declaration қабылданғанын және `0 not` деп айтуы тиіс. Енді `antt/lib` астындағы дәлелдемені өзгертіп, қайта тексере аласыз. Толығы [AnTT-ті macOS-та құрастыру](../../antt/docs/building-on-macos.md) мақаласында, ал [primer](../../antt/docs/primer.md) тілді үйретеді. Rattle компиляторын құрастыру ұзағырақ, x86-64 Linux-та: [бастапқы кодтан құрастыруды](../../rattle/README.md#building-from-source) қараңыз.

## Алғашқы pull request-іңіз

| Қадам | Не істеу керек |
|---|---|
| 1. Бір кішкентай нәрсе таңдаңыз | Әріп қатесі, құжаттағы түсініксіз қадам немесе [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork және branch | Бұл репозиторийді GitHub-та fork жасап, өзгеріс атымен branch ашыңыз |
| 3. Өзгерісті жасаңыз | Бір тақырып. Commit жасап, `python3 tools/check.py` іске қосып, хабарлағанын түзетіңіз (міндетті) |
| 4. Pull request ашыңыз | `main` тармағына. Команда басқан жолды үлгіге салып, көмектескен AI моделі болса, атаңыз |
| 5. Жауапты оқыңыз | Тексерулер мен шолу қайтады. Тапқанын түзетіп, қайта push жасаңыз; бәрі өткенде merge болады |

## Open Rattle қалай салыстырылады

Rattle-дің барлық fork-тары өз commit-тері бойынша реттелген. [`tools/site-stats`](../../tools/site-stats) ішіндегі stats job бірнеше минут сайын қайта санап, бұл кестені жаңадан сызады; сол кестені мәтін түрінде көру үшін басыңыз.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Бастапқы Rattle-ге не қостық

Open Rattle [Anthropic-тің Rattle-інен](https://github.com/anthropics/rattle) басталады және ондағының бәрін сақтайды. Бұл кесте екеуінің аяқталған мүмкіндіктерін санайды; кесте [openrattle.org](https://openrattle.org/#original) сайтында да бар.

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Жоспарланған-жоспарланбағанына қарамастан, өз мүмкіндіктер тізіміміз бойынша саналған. Қосқанымыздың көбі тестіленген, әлі дәлелденбеген.

<!-- original:end -->

## Платформа қолдауы

Rattle-дің қанша бөлігі дайын, саналған: 25/150 — 150-ден 25-і дайын деген сөз, толық сан жасыл. Әр мүмкіндіктің өз жолы мен бақылау нүктелері бар: UI кестесі әр платформадағы әр басу, перне мен мәзірді көрсетеді, астындағы тізімдер әр аяқталған мүмкіндіктің артындағы тестті атайды; [ROADMAP.yaml](../../ROADMAP.yaml) A1-ден A3-ке дейінгі дәлелдеу деңгейлерін түсіндіреді. Сол кестелер [openrattle.org](https://openrattle.org/#support) сайтында. Екеуі де `main` ішіндегі [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) негізінде жасалып, оны өздері қадағалайды: аяқтайтын pull request қосылғаннан бірнеше минут өткен соң мүмкіндік жасылға айналады.

<!-- support:start -->

🟢 Аяқталған: барлық бақылау нүктесі орындалды · 🟡 Әзірленуде: 25/150 — 150-ден 25-і орындалған · 🔴 Жоспарланбаған · ⚪ Қолданылмайды

**Операциялық жүйелер мен процессорлар**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Front end және UI: барлық платформадағы барлық мүмкіндік**

**Қаншасы жұмыс істейді, саналған**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Тінтуір, trackpad және қалам**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad-тар мен Android телефондары мен планшеттері тінтуір немесе trackpad-ты компьютер сияқты қабылдайды; iPhone меңзерді тек AssistiveTouch параметрі арқылы көрсетеді. Дереккөздер: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, үлкен экрандардағы енгізу](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Сенсорлық экрандар**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS мұнда, себебі сенсорлық дисплейі бар Mac-тар 2026 жылдың қарашасында сатылымға шықты; басқа Mac-тарда бұл жолдарға Sidecar арқылы қосылған iPad керек. Дереккөздер: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, macOS үшін дизайн](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Пернетақта, мәтін және clipboard**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Қолданба ішіндегі төте пернелер аппараттық пернетақтамен iPhone, iPad және Android-та да жұмыс істейді. Басқа қолданба алдыда тұрғанда жұмыс істейтін жаһандық пернелер десктоп жүйелеріне арналған: олар үшін iOS шақыруын таппадық, ал Android-та басқа қолданбаларға арналған пернелерді тек accessibility service көреді. Дереккөздер: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, пернетақта төте пернелері](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Форма өрістері**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Айналдыру және орналасу**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Мәзірлер, диалогтар және pop-up-тар**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Дайын компоненттер**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Көрініс, медиа және анимация**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Қолжетімділік және тілдер**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Компоненттер**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Сигналдар және күй**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Асинхронды жұмыс және таймерлер**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Беттер және routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Веб беттер**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Сервер функциялары**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Компьютердегі немесе телефондағы қолданбалар**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad-тар мен Android бір қолданбаның бірнеше терезесін де ашады, ал iPadOS 26-да қолданбаларға арналған мәзір жолағы бар. Діріл вебтің Vibration API-ін (барлық браузерде жоқ), Mac trackpad-тарын және оған ие Windows құрылғыларын қамтиды. Дереккөздер: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Әзірлеуші құралдары**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Инфра: іске қосу және deploy**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Инфра: сақтау, дерекқорлар, кезектер және AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Инфра: тек бір провайдерде бар**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Кіру, аккаунттар және бұлтқа сақтау**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a — провайдердің өз құжаттамасында мұндай қызмет көрсетілмейді деген сөз. GitHub, Amazon және X пайдаланушыға ID token бермейді, сондықтан Rattle кімнің кіргенін олардың API-інен сұрар еді. Amazon мен LinkedIn бағдарламадан қатынасты кері қайтарып алу жолын сипаттамайды. Жұмыс #70 ішінде бақыланады. Дереккөздер: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Чиптер, Python және PyTorch: компиляция және іске қосу**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Қысқа сөздер Rattle пайдаланатын өндірушінің өз құралын атайды. Python мен PyTorch чип емес: олардың бағандары сол нәрсенің оларда жазылған кодқа қалай жететінін айтады. RISC-V — процессор, сондықтан бағдарламалар онда тікелей жұмыс істейді және оған ештеңе көшірілмейді. Жұмыс GPU үшін #22, TPU, Trainium және Inferentia үшін #24, RISC-V үшін #14, Python мен PyTorch үшін #26 ішінде бақыланады. Дереккөздер: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Чиптер, Python және PyTorch: математика, модельдер және көп чип**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium және Inferentia нұсқаулар жиынын жарияламайды, сондықтан Rattle оларға StableHLO мен олардың өз компиляторлары арқылы жетеді. Дереккөздер: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [Cloud TPU-дағы PyTorch](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Чиптер, Python және PyTorch: құралдар, тесттер және дәлелдемелер**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Өндірушінің компиляторына, драйверіне және чипіне сенім артылады, олар дәлелденбеген.

**Бүкіл stack бойынша**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Тіл: барлық мүмкіндік**

**Дайын**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Әзірленуде**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Жоспарланбаған**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Standard library: барлық мүмкіндік**

**Дайын**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Әзірленуде**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Компилятор: барлық мүмкіндік**

**Дайын**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Әзірленуде**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Жоспарланбаған**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Дәлелдемелер: барлық мүмкіндік**

**Дайын**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Әзірленуде**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Құралдар: барлық мүмкіндік**

**Дайын**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Әзірленуде**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend және серверлер: барлық мүмкіндік**

**Дайын**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Әзірленуде**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud және инфрақұрылым: барлық мүмкіндік**

**Дайын**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Әзірленуде**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, үдеткіштер және Python: барлық мүмкіндік**

**Дайын**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Әзірленуде**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Көмектесуге жақсы жерлер

| Сала | Мысалдар | Rattle build керек пе? |
|---|---|---|
| Құжаттар | Әріп қателері, түсініксіз қадамдар, нұсқаулыққа көбірек мысал | Жоқ |
| AnTT құралдары | `antt-lsp`, пішімдегіш, қате хабарлары | Жоқ, AnTT Cargo-мен құрастырылады |
| Mac | AnTT Apple silicon-да құрастырылады және кэштеледі: [қалай](../../antt/docs/building-on-macos.md) | Жоқ |
| Дәлелдемелер мен мысалдар | [Мысалдар](../../rattle/examples) ішіне жаңа тексерілген бағдарламалар | Иә |
| Компилятор мен кітапхана | Диагностика, келісімшартты кітапхана функциялары | Иә |
| Зерттеу | Төмендегі [ашық сұрақтар](../../README.md#open-questions) | Алдымен issue ашыңыз |

Mac-та [AnTT](../../antt/docs/building-on-macos.md)-тен бастаңыз: он минуттай уақытта құрастырылады. Толық Rattle компиляторы x86-64 Linux-та құрастырылады және сағаттар алады; Mac-та x86-64 Linux VM жарайды. Мақсат — Linux, macOS, Windows, iOS, Android, веб, ARM64, RISC-V және GPU. [Жол картасында](../../ROADMAP.yaml) әрқайсысының tracking issue-і бар.

## Қалай жұмыс істейміз

- Кім немесе не жазса да, кез келген үлес қош көріледі. LLM көмектессе, айтыңыз. PR үлгісі соны сұрайды.
- Өз PR-ыңызға өзіңіз жауаптысыз. Оны түсіндіруге дайын болыңыз.
- Дәлелдемелерді AnTT тексереді, сондықтан өтетін дәлелдеме қалай жазылса да есептеледі.
- [Сенімді базаға](../../CONTRIBUTING.yaml) енетін өзгерістер адамның мұқият шолуынан өтеді, себебі ондағы бір bug жалған дәлелдемелерді өткізіп жіберуі мүмкін.
- Мейірімді болыңыз. Мұнда көпшілік формалды верификацияда жаңа. [Қауымдастық ережелері](../../.github/CODE_OF_CONDUCT.md) нені көргіміз келетінін, нені қалдыру керектігін және бірдеңе дұрыс болмаса, бізге қалай айтуды түсіндіреді.

---

*Бұл README-дің қалған бөлігі upstream-нан алынған және Rattle-ді Anthropic шығарған күйінде сипаттайды.*

> [!WARNING]
> Rattle қауіпсіздік аудитінен өтпеген, сондықтан оны deploy үшін немесе сенімсіз не зиянды кодты верификациялау үшін пайдаланбау керек.

Rattle — келесі мақсаттары бар, Rust тәрізді, тәуелді типті тіл:

- **Дұрыстық**: Rattle жалпы мақсаттағы бағдарламаларды басынан аяғына дейін, нысана процессорда орындалатын executable байттарына дейін верификациялауға мүмкіндік береді. Әдепкі бойынша жад қауіпсіздігін қамтиды, бірақ үлкен жүйелердің функционалдық дұрыстығын дәлелдеуге дейін кеңейеді және орта туралы болжамдарын анық айтады.
- **Жылдам компиляция**: Rattle Rust-тан 10x жылдам debug құрастыруды және жылдам инкременттік құрастыруды, инкременттік режимде өңдеуден бинарға дейін 100ms-тен аз уақытты көздейді.
- **Жылдам бинарлар**: Rattle Rust сияқты мәнерлі және OS ядролары мен драйверлерінен тіл runtime-дары мен таратылған жүйелерге дейінгі төмен деңгейлі жүйелік бағдарламалауға жарайды. Оның LLVM O3-пен бәсекеге түсетін, толық верификацияланған, self-hosted O3 backend-і бар.

Біз Rattle-ді дұрыстыққа берік кепілдігі және салыстырмалы түрде шағын сенімді код базасы бар, жоғары өнімді жалпы мақсаттағы бағдарламалар жасауға мүмкіндік беру үшін құрдық. Rattle дизайны үлкен код базаларына және модель интеллектінің өсуіне қарай масштабталуға арналған, онда ақылдырақ модельдер барған сайын күрделі іске асыруларға дәлелдемелерді механикаландыруға көмектесе алады. LLM-дер кодтың көбін жазғанда, бағдарламаларды формалды верификациялау дұрыс әрі қауіпсіз бағдарлама жасаудың маңызды технологиясы деп сенеміз.

Бұл репозиторийде бірнеше негізгі артефакт бар:

| Бума | Мазмұны |
|---|---|
| [`rattle/`](../../rattle/README.md) | Rattle тілі: компиляторы, бағдарлама логикасы, standard library-і және мысалдары |
| [`antt/`](../../antt/README.md) | AnTT — келісімшарттар мен дәлелдемелер жазылатын тәуелді типтер теориясы және proof assistant |
| [`x86-model/`](../../x86-model/README.md) | x86 процессорлары мен Linux процестерінің Lean мен AnTT-дегі формалды моделі |

## Шолу

Rattle функциялары AnTT-де өрнектелетін `requires` және `ensures` келісімшарттарымен белгіленеді. Мысалы, [`Vec`-тің](../../rattle/tests/programs/vec/vec/src/lib.rt) бұл accessor-ында шекара тексеруі жоқ, себебі әр шақырушы индекстің шекарада екенін дәлелдейді.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle-де компилятордың аралық өкілдігі MIR үстінде толық анықталған формалды семантика бар, ал функция келісімшарттары MIR үстіндегі дәлелдеу міндеттемелеріне көтеріледі. Содан кейін компилятор MIR-ды верификацияланған backend-тері арқылы x86 Linux executable-ына түсіреді, әр backend бастапқы бағдарлама семантикасын сақтайтынын дәлелдеуі тиіс. Surface тілінің қазір анықталған семантикасы жоқ болғандықтан, frontend-тің Rattle бастапқы кодын MIR-ға компиляциялауына сенім артылады.

Компилятордың өзі [тікелей AnTT-тен bootstrap жасалады](../../rattle/README.md#bootstrapping). Толығырақ [қауіп моделін](../../rattle/docs/THREAT_MODEL.md) қараңыз.

## Демолар

### Rattle

- Шағын өрнектер тілінен x86 executable-дарына [верификацияланған компилятор](../../rattle/examples/exprc/README.md). Оның спецификациясы жай ғана интерпретатор, ал теоремасы бір жол: Linux ол шығарған байттарды жүктеп іске қосқанда, олар интерпретатор қайтаратынды басып шығарады.
- Алдын ала benchmark-ымыздағы ең жылдам верификацияланбаған кітапхана libdeflate-тен шамамен 1.5x тез бүкіл файлдарды ашатын [верификацияланған zlib](../../rattle/examples/zlib/README.md). Үш іске асыру бірдей 500 жолдық спецификацияны орындайды, тіпті inline AVX-512 assembly де дәлелденген.
- [Верификацияланған ray tracer](../../rattle/examples/ray_tracer/README.md): нақты сандардағы физикадан floating point, SIMD және thread-терге дейін дәлелденген. Оның спецификациясы rendering теңдеуіне жинақталатыны дәлелденген, ал іске асыруы миллиондаған пішінде салалық ray tracer-лермен бәсекеге түседі (алдын ала).

### AnTT

- AnTT кітапханасы ретінде [Lean Mathlib-тің дерлік бәрі](../../antt/mathlib/README.md): 230,000-нан астам теорема аударылып, тексерілген.
- Levent Alpöge-тің Claude-пен жасаған дәлелдемесіне негізделген [Жалпыланған Риман гипотезасының бар Lean дәлелдемесі](../../antt/mathlib/README.md), 1.4 GB AnTT proof term-дерге аударылып тексерілген. Rattle бағдарламаларыңызды верификациялайтын сол checker зерттеу математикасына дейін масштабталады. Бұл дәлелдеме әлі рецензиядан өтпегенін ескеріңіз.

### x86 процессорының формалды моделі

- [Linux модельде жүктеледі](../../x86-model/x86-examples/README.md): reset-тен төрт процессордағы shell-ге дейін. Ол виртуалды машина ішінде екінші Linux-ты да жүктей алады. Модель орындалады (Lean-де) және нақты ядроны іске қосуға жеткілікті толық.
- GCC, Python, JIT-і бар Java, nginx және Doom сияқты [толық user-space қолданбалар](../../x86-model/x86-examples/README.md) жұмыс істейді. Тіпті Lean де модельде жұмыс істеп, модельде орындала отырып модельдің өзі туралы дәлелдемені тексереді.
- Rattle нұсқасының баламасы — [Lean-дегі шағын өрнектер тіліне арналған верификацияланған компилятор](../../x86-model/x86-demo/README.md) — бағдарламаларды модельге қатысты қалай дәлелдеуді көрсетеді.

## Бастау

- Rattle бағдарламаларын жазу үшін [компиляторды құрастырып](../../rattle/README.md#building-from-source), [нұсқаулықты](../../rattle/docs/GUIDE.md) оқыңыз.
- AnTT үйрену үшін [primer](../../antt/docs/primer.md) оқыңыз.
- AI моделімен жұмыс істеу үшін оған [skills](../../skills) беріңіз. Олар Agent Skills пішімін ұстанады, сондықтан құралыңыздың skills бумасына көшіре аласыз.
- Бинарларды x86 процессор моделінде іске қосу үшін [оның құрастыру нұсқауларын](../../x86-model/README.md#building) орындап, [демо қолданбаларды](../../x86-model/x86-examples/README.md) қараңыз.

## Қауіпсіздік ескертулері

[Қауіп моделі](../../rattle/docs/THREAT_MODEL.md) сенімді базаны санап шығады және белгілі олқылықтарды тізеді. [AnTT README-і](../../antt/README.md#trusted-base) proof checker-дің сенімді базасын сипаттайды.

- AnTT пен Rattle екеуінде де белгілі олқылықтар бар, одан көп болуы мүмкін. Екеуін де production-да пайдаланбауыңызды өтінеміз.
- Rattle toolchain-ін bootstrap жасау қазір верификацияланбаған AnTT-ке, ал ол Rust toolchain-іне тәуелді. `rattle` executable-ы AnTT пен musl-ді статикалық байланыстыратындықтан, Rattle компиляторы туралы теоремалар оған қатаң түрде ауыспайды.
- Дәлелдемелеріміз x86 пен Linux моделінде аяқталады, оның шынайыларымен сәйкестігі дәлелденбеген, тек тестіленген. Ол орта туралы болжамдар жасайды және орындалу кезінде оларды ештеңе тексермейді. Мысалы, процессор мен ядрода bug жоқ, debugger қосылмаған және ешкім (бағдарламаның өзін қоса) `/proc` арқылы оның жадына жазбайды деп болжайды. [Қауіп моделінің қысқашасын](../../rattle/docs/THREAT_MODEL.md#the-machine) және [Linux](../../x86-model/x86-user/docs/CLAIM.md) пен [процессор](../../x86-model/x86/docs/CLAIM.md) болжамдарының толық тізімдерін қараңыз.
- Тексеру дұшпандық build файлдарынан немесе қолдан жасалған кэштен қорғамайды. AnTT немесе Bazel кэшін сенбейтін адамдармен не job-тармен бөліспеңіз.
- Rattle дәлелдемесіз құрастырылған бағдарламаға ешқандай кепілдік бермейді.
- `tools` және `tests` бумаларындағы скрипттер тек сенімді кіріс үшін.

## Ашық сұрақтар

- **Эффектілер**: келісімшарттар функция қандай жүйелік шақырулар жасайтынын және panic жасай алатынын не аяқталмай қалатынын айта алады, бірақ әр тұжырымның өз механизмі бар. Оларды surface тілінде effect жүйесімен біріктіре аламыз ба?
- **Келісімшарттардың оқылымдылығы**: AnTT-пен таныс емес адам оқырмандарға келісімшарттарды қалай түсінікті етеміз? Және формалды әдістерді қабылдау үшін "табыс шұңқырын" қалай жобалаймыз?
- **Stack пен heap overflow бар abort-freedom-ды дәлелдеу**: Rattle семантикасы stack пен heap overflow-ларды модельдейді, бірақ қазір оларды болдырмайтын механизм бермейді. Ресурс шектері келісімшарттарда қалай көрініп, оңтайландырушы backend-ке қалай берілуі керек?
- **Liveness пен constant time-ды дәлелдеу**: аяқталуды дәлелдей аламыз, бірақ liveness-ты немесе timing мен side channel-ге қатысты қауіпсіздік қасиеттерін көрсете алмаймыз.
- **FFI-ді дәлелдеу**: C-ге шақырулар жарияланған келісімшартын аксиома ретінде алады, ал шыққан executable-ды ешбір теорема қамтымайды. Тілдер арасында теоремаларды оңай біріктірудің жолы бар ма?
- **Ядро әзірлеуге арналған Rattle**: Rattle жоғары сенімділікті ядро әзірлеуге өте қолайлы, бірақ freestanding нысана, аппаратура моделі және calling convention-ға сай келмейтін assembly stub-тер қажет.
- **Көбірек нысана**: кітапхана crate-тері бірнеше нысана архитектурасы мен операциялық жүйеде қалай дәлелденуі керек? Қазір glibc-сіз x86-64 Linux-ты ғана қолдаймыз.
- **Верификацияны масштабтау**: Rattle қазір бір userspace Linux процесін верификациялайды. Үлкен таратылған жүйелердің теоремаларына дейін қалай масштабтауға болады?
- **Біртіндеп енгізу**: Rattle-ді бар Rust crate графында, сондай-ақ JavaScript, JVM және .NET сияқты басқа тіл экожүйелерінен біртіндеп енгізуді қалай жеңілдетуге болады?
- **Toolchain және пакеттерді басқару**: Rattle қазір Bazel басқаратын monorepo тәрізді құрылымды болжайды және пакет registry-ін ұсынбайды.

## Алғыс

Rattle бағдарламалау тілдері қауымдастығының ондаған жылдық еңбегіне сүйенеді. Ең көп қарыздармыз:

- **Rust**: Rattle синтаксисі, тип жүйесі, MIR және standard library бәрі Rust-ты ұстанады, ал borrow checker-іміз Polonius-ты ұстанады. Pinning дизайнымыз withoutboats мақалаларынан, әсіресе Pinned Places (withoutboats, 2024) еңбегінен шыққан.
- **RustBelt және оның ізбасарлары**: бағдарлама логикамыз Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) және оның жалғасы (Gäher et al., OOPSLA 2026), сондай-ақ Nola (Matsushita et al., PLDI 2025) негізінде құрылған.
- **Семантика**: MIR семантикасы MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) және VIP (Lepigre et al., POPL 2022) еңбектеріне сүйенеді.
- **Аяқталу және deadlock-сыздық**: біз Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) және Ghost Signals (Reinhard et al., CAV 2021) еңбектерін ұстанамыз.
- **Верификацияланған компиляция**: backend дәлелдемелеріміз CompCert (Leroy, CACM 2009) пен Concurrent CompCert (Cuellar et al., Princeton TR 2020) туралы мақалаларды, сондай-ақ Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022) еңбегін ұстанады.
- **Компиляторлар мен runtime-дар**: generics тәсілін Swift-тен, көптеген оңтайландыруды LLVM-нен, компилятордың data-oriented дизайнын Zig-тен, ал allocator дизайнын Mimalloc-тан (Leijen et al., APLAS 2019) алдық.
- **Типтер теориясы**: AnTT higher inductive type-тары (Cavallo et al., POPL 2019) бар Cartesian cubical type theory-ді (Angiuli et al., MSCS 2021) іске асырады. Ол cooltt, redtt, Agda және András Kovács-тің cctt мен smalltt жобаларына сүйенеді, ал кітапханалары Lean мен Mathlib-ті ұстанады.
- **Процессор мен жадты модельдеу**: x86 процессорларын сипаттайтын стандартты детерминистік емес операциялық семантиканы іске асырамыз. Нұсқаулар семантикасы Intel мен AMD нұсқаулықтарына, сондай-ақ Stratified Synthesis (Heule et al., PLDI 2016) тәрізді, байқалған эксперимент деректерін синтездеуге негізделген. x86-TSO жад моделін (Sewell et al., CACM 2010) іске асырамыз.

Толық тізімдерді [Rattle-ге қатысты еңбектер](../../rattle/RELATED_WORK.md), [AnTT дереккөздері](../../antt/docs/sources.md) және [notice-тер](../../NOTICE) бөлімдерінен қараңыз.

## Рақмет

Open Rattle-ді қолдағаны үшін [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) және [Latchkey](https://latchkey.dev) компанияларына рақмет.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Лицензия

Copyright 2026 Anthropic PBC

Бума ішіндегі `NOTICE` немесе лицензия файлы басқаша айтпаса, код [Apache License 2.0](../../LICENSE) бойынша. [`NOTICE`](../../NOTICE) басқалардың еңбегіне қатысты ескертпелерді тізеді.
