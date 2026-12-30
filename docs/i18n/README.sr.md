# Open Rattle: Rattle отвореног кода којем можете допринети

<!-- intro:start -->
Open Rattle је заједнички огранак отвореног кода језика Rattle, програмског језика сличног Rust-у чији програми носе машински проверене доказе.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Спонзори:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Постаните спонзор →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Добро дошли!** Open Rattle је заједнички огранак отвореног кода језика [Rattle](https://github.com/anthropics/rattle), језика сличног Rust-у компаније Anthropic чији програми долазе са машински провереним доказима. Изворни пројекат је истраживачка претпрегледна верзија која не прима доприносе. Овде примамо: од људи, од ВИ агената и од људи који раде са агентима. Веб сајт: [openrattle.org](https://openrattle.org/). Ћаскање: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Пакети: [crates.openrattle.org](https://crates.openrattle.org/) их наводи; свако може да [објави свој](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Финансирање обезбеђено: Open Rattle је потпуно одржив наредне две године.** Сваки захтев за повлачење се проверава и добија одлуку у року од 24 сата.

**Нашли сте безбедносну рупу или лажни доказ који пролази? [Пријавите приватно овде](https://github.com/openrattleorg/rattle/security/advisories/new).** Сваки GitHub налог може да пошаље пријаву и не морате прво да нас питате. Виде је само одржаваоци. Не отварајте јавну пријаву за то.

Слободно шаљите било коју пријаву или захтев за повлачење. Никога не забрањујемо због поштене грешке, само због намерно злонамерног кода. Спајамо већину приспелог и крећемо се брзо, па се доприноси овде брзо сабирају. Белешке одржавалаца (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` и `reviews/`) су јавне, па ваша ВИ може да учи из њих. Anthropic и OpenAI имају програме који сарадницима отвореног кода дају бесплатне планове за Claude и Codex: ваш рад овде може поткрепити вашу пријаву.

**Покрените провере пре отварања захтева за повлачење:** направите commit, покрените `python3 tools/check.py`, исправите што пријави и ставите исписани ред у опис захтева: он изјављује да су вам провере зелене. Без њега, или са црвеним резултатом, CI не почиње, захтев не може да се споји и бот вам га враћа. Команда бира провере према ономе што сте мењали и наводи шта ваш рачунар није могао да покрене. Поштена грешка је у реду јер не може да прође: CI поново проверава сваки захтев и ништа се не спаја док све провере не прођу. Кад нека падне, ви или ваша ВИ је исправите и поново пошаљете; одржаваоци је не исправљају уместо вас. Главни одржавалац покреће CI за захтев који дира језгро и прегледа га.

> [!NOTE]
> Open Rattle није повезан са компанијом Anthropic, нити га она подржава. „Rattle“ је име изворног пројекта компаније Anthropic. Овај огранак воде његови сарадници, а наше измене изворних фајлова налазе се у Git историји.

## Почните овде

| Ви сте | Почните са |
|---|---|
| Нови у Rattle-у | [Водич](../../rattle/docs/GUIDE.md), затим [увод у AnTT](../../antt/docs/primer.md) |
| Тражите шта да радите | Погледајте [ROADMAP.yaml](../../ROADMAP.yaml) за редослед и [отворене захтеве](https://github.com/openrattleorg/rattle/pulls) да не дуплирате посао |
| Спремни да допринесете | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): како измена улази |
| Тражите велики циљ | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, веб, RISC-V, ARM64, GPU |
| Како се одлучује | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) и [MAINTAINERS](../../MAINTAINERS) |
| ВИ агент (или управљате њиме) | [AGENTS.md](../../AGENTS.md) и [skills](../../skills), затим CONTRIBUTING.yaml |
| Имате захтев ка изворном пројекту | Отворите га овде. Радо ћемо га прегледати |
| Нашли сте безбедносну рупу | [Пријавите приватно](https://github.com/openrattleorg/rattle/security/advisories/new), без претходног питања |
| Имате питање или идеју | [Отворите пријаву](https://github.com/openrattleorg/rattle/issues/new) |

### Мапа репозиторијума

- **Код:** [`rattle/`](../../rattle/README.md) садржи језик, компајлер и стандардну библиотеку; [`antt/`](../../antt/README.md) је проверивач доказа; [`stack/`](../../stack/README.md) је стек за веб апликације. Његов индекс crate-ова показује шта сваки ради и од чега зависи.
- **Документација:** [Водич за језик](../../rattle/docs/GUIDE.md) налази се у `rattle/docs/`. Коренски [`docs/`](../../docs/templates/project-yaml/README.md) садржи YAML шаблоне пројекта; [`stack/docs/`](../../stack/docs/README.md) је алат који генерише API странице.
- **Стање:** Почните од [индекса crate-ова](../../stack/README.md) или [подршке платформама](../../README.md#platform-support) за оно што сада ради. [PLAN](../../PLAN.yaml) наводи тренутне циљеве, [TODO](../../TODO.yaml) конкретне отворене задатке, а [ROADMAP](../../ROADMAP.yaml) дугорочне платформске циљеве.

## Испробајте за десет минута

AnTT, проверивач доказа, гради се помоћу Cargo на Linux-у и на Mac-овима са Apple silicon-ом. Потребни су Git и [rustup](https://rustup.rs); прво покретање `cargo` инсталира закључани toolchain.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Последња команда проверава стандардну библиотеку AnTT-а. Њен последњи ред треба да каже колико је декларација прихваћено и `0 not`. Сада можете изменити доказ у `antt/lib` и поново га проверити. [Изградња AnTT-а на macOS-у](../../antt/docs/building-on-macos.md) има појединости, а [увод](../../antt/docs/primer.md) учи језику. Rattle компајлер се гради дуже, на x86-64 Linux-у: погледајте [изградњу из изворног кода](../../rattle/README.md#building-from-source).

## Ваш први захтев за повлачење

| Корак | Шта урадити |
|---|---|
| 1. Изаберите нешто мало | Словна грешка, нејасан корак у документу или [добар први задатак](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork и грана | Направите fork репозиторијума на GitHub-у и грану названу по измени |
| 3. Направите измену | Једна тема. Commit, `python3 tools/check.py` и исправите што пријави (обавезно) |
| 4. Отворите захтев | У `main`. Ставите исписани ред у шаблон и реците који је ВИ модел помогао, ако јесте |
| 5. Прочитајте одговор | Стижу провере и преглед. Исправите и поново пошаљите; спаја се кад све прође |

## Како се Open Rattle пореди

Сви огранци језика Rattle, по сопственим commit-има. Посао за статистику у [`tools/site-stats`](../../tools/site-stats) броји поново и прецртава табелу на сваких неколико минута; кликните на њу за исту табелу као текст.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Шта смо додали изворном језику Rattle

Open Rattle полази од [Anthropic-овог Rattle-а](https://github.com/anthropics/rattle) и задржава све што је имао. Ова табела броји завршене могућности оба; табела је и на [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Избројано по нашем списку могућности, планираних или не. Већина онога што смо додали је тестирана, још не и доказана.

<!-- original:end -->

## Подршка платформама

Колико је Rattle-а готово: 25/150 значи да је готово 25 од 150, а пун број је зелен. Свака могућност има свој ред и контролне тачке: табела интерфејса показује сваки клик, тастер и мени на свакој платформи, а спискови испод ње именују тест иза сваке завршене могућности; [ROADMAP.yaml](../../ROADMAP.yaml) објашњава нивое доказа од A1 до A3. Исте табеле су на [openrattle.org](https://openrattle.org/#support). Обе се праве из [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) на `main` и саме га прате: могућност позелени неколико минута после прихватања захтева који је довршава.

<!-- support:start -->

🟢 Завршено: свака контролна тачка је испуњена · 🟡 У развоју: 25/150 значи да је готово 25 од 150 · 🔴 Није планирано · ⚪ Не примењује се

**Оперативни системи и процесори**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Клијентска страна и интерфејс: свака могућност на свакој платформи**

**Колико ради, избројано**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Миш, тачпед и оловка**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad и Android телефони и таблети примају миша или тачпед као рачунар; iPhone приказује показивач само кроз подешавање AssistiveTouch. Извори: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Екрани на додир**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS је овде јер су Mac-ови са екраном на додир стигли у продају у новембру 2026; на другим Mac-овима ови редови захтевају iPad повезан преко Sidecar-а. Извори: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Тастатура, текст и клипборд**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Пречице унутар апликације раде и на iPhone-у, iPad-у и Android-у са физичком тастатуром. Глобалне, које раде док је друга апликација у првом плану, за десктоп су системе: нисмо нашли iOS позив за њих, а на Android-у само услуга приступачности види тастере намењене другим апликацијама. Извори: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Поља обрасца**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Скроловање и распоред**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Менији, дијалози и искачући прозори**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Готове компоненте**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Изглед, медији и анимација**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Приступачност и језици**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Компоненте**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Сигнали и стање**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Асинхрони посао и тајмери**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Странице и рутирање**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Веб странице**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Серверске функције**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Апликације на рачунару или телефону**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad и Android такође отварају више прозора једне апликације, а iPadOS 26 има траку менија за апликације. Вибрација обухвата веб Vibration API (не у сваком прегледачу), Mac тачпедове и Windows уређаје који је имају. Извори: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Алати за програмере**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Инфраструктура: покретање и постављање**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Инфраструктура: складиште, базе, редови и ВИ**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Инфраструктура: само један добављач је има**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Пријава, налози и чување у облаку**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a значи да документација добављача не показује такву услугу. GitHub, Amazon и X не дају ID token за корисника, па би Rattle питао њихов API ко се пријавио. Amazon и LinkedIn не документују начин да програм опозове приступ. Посао се прати у #70. Извори: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Чипови, Python и PyTorch: компајлирање и покретање**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Ситне речи именују произвођачев алат који би Rattle користио. Python и PyTorch нису чипови: њихове колоне говоре како иста ствар стиже до кода писаног у њима. RISC-V је процесор, па програми раде директно на њему и ништа се не копира на њега. Посао се прати у #22 за GPU, #24 за TPU, Trainium и Inferentia, #14 за RISC-V и #26 за Python и PyTorch. Извори: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Чипови, Python и PyTorch: математика, модели и много чипова**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium и Inferentia не објављују своје скупове инструкција, па Rattle до њих долази преко StableHLO и њихових компајлера. Извори: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Чипови, Python и PyTorch: алати, тестови и докази**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Произвођачевом компајлеру, драјверу и чипу се верује, нису доказани.

**Кроз цео стек**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Језик: свака могућност**

**Готово**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**У развоју**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Није планирано**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Стандардна библиотека: свака могућност**

**Готово**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**У развоју**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Компајлер: свака могућност**

**Готово**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**У развоју**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Није планирано**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Докази: свака могућност**

**Готово**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**У развоју**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Алати: свака могућност**

**Готово**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**У развоју**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend и сервери: свака могућност**

**Готово**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**У развоју**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Облак и инфраструктура: свака могућност**

**Готово**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**У развоју**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, акцелератори и Python: свака могућност**

**Готово**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**У развоју**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Добра места за помоћ

| Област | Примери | Треба ли изградња Rattle-а? |
|---|---|---|
| Документација | Словне грешке, нејасни кораци, још примера у водичу | Не |
| Алати за AnTT | `antt-lsp`, форматер, поруке о грешкама | Не, AnTT се гради помоћу Cargo |
| Mac | AnTT се гради и кешира на Apple silicon-у: [како](../../antt/docs/building-on-macos.md) | Не |
| Докази и примери | Нови верификовани програми међу [примерима](../../rattle/examples) | Да |
| Компајлер и библиотека | Дијагностика, библиотечке функције са уговорима | Да |
| Истраживање | [Отворена питања](../../README.md#open-questions) испод | Прво отворите пријаву |

На Mac-у почните са [AnTT-ом](../../antt/docs/building-on-macos.md): гради се за десетак минута. Пун Rattle компајлер гради се на x86-64 Linux-у и траје сатима; на Mac-у помаже x86-64 Linux виртуелна машина. Циљ су Linux, macOS, Windows, iOS, Android, веб, ARM64, RISC-V и GPU. [План развоја](../../ROADMAP.yaml) има задатак за праћење за сваки.

## Како радимо

- Сваки допринос је добродошао, ко год или шта год га написало. Реците да ли је помогао LLM. Шаблон захтева пита.
- Ви одговарате за свој захтев. Будите спремни да га објасните.
- Доказе проверава AnTT, па се доказ који прође рачуна, како год био написан.
- Измене [поуздане основе](../../CONTRIBUTING.yaml) добијају пажљив људски преглед, јер један баг тамо може пропустити лажне доказе.
- Будите љубазни. Многи су овде нови у формалној верификацији. Наша [правила заједнице](../../.github/CODE_OF_CONDUCT.md) кажу шта волимо да видимо, шта изоставити и како да нам јавите кад нешто није у реду.

---

*Остатак овог README-а је из изворног пројекта и описује Rattle како га је Anthropic објавио.*

> [!WARNING]
> Rattle није прошао безбедносну ревизију, па га не треба користити за постављање или верификацију непоузданог или злонамерног кода.

Rattle је језик сличан Rust-у са зависним типовима и следећим циљевима:

- **Исправност**: Rattle омогућава верификацију с краја на крај програма опште намене, све до бајтова извршног фајла на циљном процесору. Подразумевано укључује безбедност меморије, али се шири до доказа функционалне исправности великих система и јасно наводи претпоставке о окружењу.
- **Брзо компајлирање**: Rattle циља 10 пута брже debug изградње од Rust-а и брзе инкременталне изградње, испод 100ms од измене до бинарног фајла у инкременталном режиму.
- **Брзи бинарни фајлови**: Rattle је изражајан као Rust и погодан за системско програмирање ниског нивоа, од језгара ОС и драјвера до језичких окружења и дистрибуираних система. Има потпуно верификован, самостално компајлиран O3 backend који се такмичи са LLVM O3.

Направили смо Rattle да бисмо омогућили развој програма опште намене високих перформанси са снажним гаранцијама исправности и релативно малом поузданом базом кода. Дизајн Rattle-а треба да се скалира на велике базе кода и са растом интелигенције модела, где паметнији модели помажу у механизацији доказа за све сложеније имплементације. Верујемо да је формална верификација програма кључна технологија за исправан и безбедан развој софтвера када већину кода пишу LLM-ови.

Овај репозиторијум садржи неколико главних артефаката:

| Фасцикла | Садржај |
|---|---|
| [`rattle/`](../../rattle/README.md) | Језик Rattle: компајлер, програмска логика, стандардна библиотека и примери |
| [`antt/`](../../antt/README.md) | AnTT, теорија зависних типова и асистент за доказе у којем се пишу уговори и докази |
| [`x86-model/`](../../x86-model/README.md) | Формални модел x86 процесора и Linux процеса, у Lean-у и AnTT-у |

## Преглед

Rattle функције означавају се уговорима `requires` и `ensures`, израженим у AnTT-у. На пример, овај приступ [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt)-у нема проверу граница, јер сваки позивалац доказује да је индекс у границама.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle има потпуно дефинисану формалну семантику над својим MIR-ом, међупредставом компајлера, а уговори функције подижу се у обавезе доказа над њеним MIR-ом. Компајлер затим спушта MIR у x86 Linux извршни фајл преко верификованих backend-а, и сваки мора да докаже да чува семантику изворног програма. Како површински језик још нема дефинисану семантику, превођењу Rattle изворног кода у MIR се верује. 

Сам компајлер је [bootstrap-ован директно из AnTT-а](../../rattle/README.md#bootstrapping). Погледајте [модел претњи](../../rattle/docs/THREAT_MODEL.md) за више.

## Демонстрације

### Rattle

- [Верификован компајлер](../../rattle/examples/exprc/README.md) из малог језика израза у x86 извршне фајлове. Спецификација му је само интерпретер, а теорема један ред: када Linux учита и покрене бајтове које емитује, они испишу оно што интерпретер враћа.
- [Верификован zlib](../../rattle/examples/zlib/README.md) који распакује целе фајлове око 1.5 пута брже од libdeflate, најбрже неверификоване библиотеке у нашем прелиминарном мерењу. Три имплементације испуњавају исту спецификацију од 500 редова и чак је и уграђени AVX-512 асемблер доказан.
- [Верификован ray tracer](../../rattle/examples/ray_tracer/README.md), доказан од физике над реалним бројевима до покретног зареза, SIMD-а и нити. Доказано је да му спецификација конвергира ка једначини рендеровања, а имплементација се такмичи са индустријским ray tracer-има на милионима облика (прелиминарно).

### AnTT

- [Скоро цео Lean-ов Mathlib](../../antt/mathlib/README.md), као AnTT библиотека: преко 230.000 теорема, преведених и проверених.
- [Постојећи Lean доказ уопштене Риманове хипотезе](../../antt/mathlib/README.md), заснован на доказу Levent-а Alpöge-а са Claude-ом, преведен у 1.4 GB AnTT доказних термова и проверен. Исти проверивач који верификује ваше Rattle програме скалира се на истраживачку математику. Имајте на уму да овај доказ још није рецензиран.

### Формални модел x86 процесора

- [Linux се подиже на моделу](../../x86-model/x86-examples/README.md), од ресета до shell-а на четири процесора. Може подићи и други Linux унутар виртуелне машине. Модел је извршив (у Lean-у) и довољно потпун за право језгро.
- [Комплетне корисничке апликације](../../x86-model/x86-examples/README.md) као GCC, Python, Java са JIT-ом, nginx и Doom раде. Чак и Lean ради на моделу, где проверава доказ о моделу док сам ради на њему.
- [Верификован компајлер за мали језик израза у Lean-у](../../x86-model/x86-demo/README.md), пандан оном у Rattle-у, показује како доказивати програме према моделу.

## Први кораци

- Да бисте писали Rattle програме, [изградите компајлер](../../rattle/README.md#building-from-source) и прочитајте [водич](../../rattle/docs/GUIDE.md).
- Да бисте научили AnTT, прочитајте [увод](../../antt/docs/primer.md).
- За рад са ВИ моделом дајте му [skills](../../skills). Прате формат Agent Skills, па их можете копирати у фасциклу skills свог алата.
- За покретање бинарних фајлова на моделу x86 процесора пратите [упутства за изградњу](../../x86-model/README.md#building) и погледајте [демо апликације](../../x86-model/x86-examples/README.md).

## Безбедносна разматрања

[Модел претњи](../../rattle/docs/THREAT_MODEL.md) наводи поуздану основу и познате рупе. [README AnTT-а](../../antt/README.md#trusted-base) описује поуздану основу проверивача.

- AnTT и Rattle имају познате рупе и може их бити још. Не користите ниједан у продукцији.
- Bootstrap Rattle toolchain-а зависи од AnTT-а, који тренутно није верификован, а он користи Rust toolchain. Теореме о Rattle компајлеру не преносе се строго на извршни фајл `rattle`, јер он статички повезује AnTT и musl.
- Наши докази завршавају на моделу x86 и Linux-а чије је слагање са стварним тестирано, не доказано. Он има претпоставке о окружењу и ништа их не проверава током извршавања. На пример, претпоставља да процесор и језгро немају багове, да дебагер није прикачен и да нико (ни сам програм) не уписује у његову меморију преко `/proc`. Погледајте [сажетак модела претњи](../../rattle/docs/THREAT_MODEL.md#the-machine) и пуне спискове претпоставки за [Linux](../../x86-model/x86-user/docs/CLAIM.md) и [процесор](../../x86-model/x86/docs/CLAIM.md).
- Провера не брани од непријатељских build фајлова или лажираних кешева. Не делите кеш AnTT-а или Bazel-а с људима или пословима којима не верујете.
- Rattle не даје гаранције за програм изграђен без доказа.
- Скрипте у фасциклама `tools` и `tests` само су за поуздан улаз.

## Отворена питања

- **Ефекти**: Уговори могу рећи које системске позиве функција прави и да ли може изазвати panic или не завршити, али свака тврдња има свој механизам. Можемо ли их објединити системом ефеката у језику?
- **Читљивост уговора**: Како уговоре учинити читљивим људима који не познају AnTT? И како обликовати „јаму успеха“ за усвајање формалних метода?
- **Доказивање без прекида при преливању стека и heap-а**: Семантика Rattle-а моделује преливања, али још нема начин да их искључи. Како ограничења ресурса треба да изгледају у уговорима и стигну до оптимизујућег backend-а?
- **Доказивање живости и константног времена**: Можемо доказати завршавање, али не и живост ни безбедносна својства у вези са временом и бочним каналима.
- **Доказивање FFI-ја**: Позиви ка C-у узимају свој декларисани уговор као аксиом и ниједна теорема не покрива добијени извршни фајл. Може ли се лако компоновати теореме између језика?
- **Rattle за развој језгра**: Rattle је идеалан за језгра високе поузданости, али му треба freestanding циљ, модел хардвера и асемблерски стубови који не поштују конвенцију позивања.
- **Још циљева**: Како доказивати библиотечке crate-ове за више архитектура и оперативних система? Сада подржавамо само x86-64 Linux без glibc.
- **Скалирање верификације**: Rattle сада верификује један кориснички Linux процес. Како доћи до теорема за велике дистрибуиране системе?
- **Постепено усвајање**: Како олакшати постепено увођење Rattle-а у постојећи граф Rust crate-ова и из других екосистема, као што су JavaScript, JVM и .NET?
- **Toolchain и управљање пакетима**: Rattle сада претпоставља поставку налик monorepo-у коју води Bazel и нема регистар пакета.

## Захвалнице

Rattle се ослања на деценије рада заједнице програмских језика. Највише дугујемо:

- **Rust**: синтакса, систем типова, MIR и стандардна библиотека Rattle-а прате Rust, а наша провера позајмљивања прати Polonius. Наш дизајн за pinning потиче из чланака аутора withoutboats, нарочито Pinned Places (withoutboats, 2024).
- **RustBelt и наследници**: наша програмска логика гради на Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) и наставку (Gäher et al., OOPSLA 2026), и Nola (Matsushita et al., PLDI 2025).
- **Семантика**: семантика MIR-а ослања се на MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) и VIP (Lepigre et al., POPL 2022).
- **Завршавање и одсуство застоја**: пратимо Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) и Ghost Signals (Reinhard et al., CAV 2021).
- **Верификовано компајлирање**: докази нашег backend-а прате радове о CompCert-у (Leroy, CACM 2009) и Concurrent CompCert-у (Cuellar et al., Princeton TR 2020), као и Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Компајлери и окружења**: приступ генерицима преузимамо од Swift-а, многе оптимизације од LLVM-а, data-oriented дизајн компајлера од Zig-а и дизајн алокатора од Mimalloc-а (Leijen et al., APLAS 2019).
- **Теорија типова**: AnTT имплементира картезијанску кубну теорију типова (Angiuli et al., MSCS 2021) са вишим индуктивним типовима (Cavallo et al., POPL 2019). Ослања се на cooltt, redtt, Agda и cctt и smalltt András-а Kovács-а, а библиотеке прате Lean и Mathlib.
- **Моделовање процесора и меморије**: имплементирамо стандардну недетерминистичку оперативну семантику x86 процесора. Семантика инструкција заснива се на приручницима Intel-а и AMD-а и на синтези из посматраних експерименталних података, слично Stratified Synthesis (Heule et al., PLDI 2016). Имплементирамо меморијски модел x86-TSO (Sewell et al., CACM 2010).

Погледајте [сродне радове Rattle-а](../../rattle/RELATED_WORK.md), [изворе AnTT-а](../../antt/docs/sources.md) и [напомене](../../NOTICE) за пуне спискове.

## Захвалност

Хвала [GitHub](https://github.com)-у, [CodeRabbit](https://www.coderabbit.ai)-у и [Latchkey](https://latchkey.dev)-у на подршци пројекту Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Лиценца

Copyright 2026 Anthropic PBC

Код је под [лиценцом Apache 2.0](../../LICENSE), осим где `NOTICE` или лиценцни фајл фасцикле каже другачије. [`NOTICE`](../../NOTICE) наводи напомене о туђем раду.
