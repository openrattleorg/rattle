# Open Rattle. բաց կոդով Rattle, որտեղ կարող եք ներդրում անել

<!-- intro:start -->
Open Rattle-ը Rattle-ի բաց կոդով համայնքային fork-ն է. Rattle-ը Rust-ի նման ծրագրավորման լեզու է, որի ծրագրերն ունեն մեքենայով ստուգված ապացույցներ։
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Հովանավորներ:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Դարձեք հովանավոր →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Բարի գալուստ։** Open Rattle-ը [Rattle](https://github.com/anthropics/rattle)-ի բաց կոդով համայնքային fork-ն է. Rattle-ը Anthropic-ի Rust-ի նման լեզուն է, որի ծրագրերը գալիս են մեքենայով ստուգված ապացույցներով։ Upstream-ը research preview է, որը ներդրումներ չի ընդունում։ Այստեղ մենք ընդունում ենք՝ մարդկանցից, AI գործակալներից և գործակալների հետ աշխատող մարդկանցից։ Կայք՝ [openrattle.org](https://openrattle.org/)։ Զրույց՝ [Discord](https://discord.gg/gbQxNXMdR2)։ Reddit՝ [r/openrattle](https://www.reddit.com/r/openrattle/)։ Փաթեթներ՝ [crates.openrattle.org](https://crates.openrattle.org/)-ը թվարկում է դրանք, ցանկացած մարդ կարող է [հրապարակել](../../stack/cargo-rattle/GUIDE.md#publish-a-package)։

**Ֆինանսավորումն ապահովված է. Open Rattle-ը լիովին կայուն է առաջիկա երկու տարիներին։** Յուրաքանչյուր pull request ստուգվում է և որոշում ստանում 24 ժամվա ընթացքում։

**Գտե՞լ եք անվտանգության խոցելիություն կամ կեղծ ապացույց, որն անցնում է։ [Հաղորդեք գաղտնի այստեղ](https://github.com/openrattleorg/rattle/security/advisories/new)։** Ցանկացած GitHub հաշիվ կարող է ուղարկել, և նախապես մեզ հարցնելու կարիք չկա։ Տեսնում են միայն maintainer-ները։ Խնդրում ենք դրա համար հրապարակային issue չբացել։

Ազատորեն ուղարկեք ցանկացած issue կամ pull request։ Ազնիվ սխալի համար ոչ մեկին չենք արգելափակում, միայն միտումնավոր վնասակար կոդի համար։ Ստացվածի մեծ մասը merge ենք անում և արագ շարժվում, ուստի ներդրումներն այստեղ արագ կուտակվում են։ Maintainer-ների սեփական նշումները (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` և `reviews/`) հրապարակային են, այնպես որ ձեր AI-ն կարող է դրանցից սովորել։ Anthropic-ն ու OpenAI-ը ունեն ծրագրեր, որոնք բաց կոդի ներդրողներին տալիս են անվճար Claude և Codex պլաններ. այստեղի ձեր աշխատանքը կարող է աջակցել ձեր դիմումին։

**Pull request բացելուց առաջ գործարկեք ստուգումները.** արեք commit, գործարկեք `python3 tools/check.py`, ուղղեք այն, ինչ հաղորդում է, և նրա տպած տողը դրեք PR-ի նկարագրության մեջ. այն հայտարարում է, որ ձեր ստուգումները կանաչ են։ Առանց դրա կամ կարմիր պատասխանով CI-ն չի սկսվում, PR-ը չի կարող merge լինել, և բոտն այն հետ է ուղարկում ձեզ։ Հրամանն ընտրում է ստուգումները ըստ ձեր փոփոխությունների և թվարկում այն, ինչ ձեր մեքենան չկարողացավ գործարկել։ Ազնիվ սխալը նորմալ է, որովհետև այն չի կարող անցնել. CI-ն կրկին ստուգում է յուրաքանչյուր pull request, և ոչինչ չի merge-վում, քանի դեռ բոլոր ստուգումները չեն անցել։ Երբ որևէ մեկը ձախողվում է, դուք կամ ձեր AI-ն ուղղում եք և կրկին push անում. maintainer-ները ձեր փոխարեն չեն ուղղում։ Core maintainer-ը սկսում է CI-ն core-ին դիպչող pull request-ի վրա և վերանայում այն։

> [!NOTE]
> Open Rattle-ը կապված չէ Anthropic-ի հետ և չի հաստատվել նրա կողմից։ "Rattle"-ը Anthropic-ի upstream նախագծի անունն է։ Այս fork-ը ղեկավարում են նրա contributor-ները, իսկ upstream ֆայլերի մեր փոփոխությունները Git-ի պատմության մեջ են։

## Սկսեք այստեղից

| Դուք | Սկսեք |
|---|---|
| Նոր եք Rattle-ում | [Ուղեցույցը](../../rattle/docs/GUIDE.md), ապա [AnTT primer-ը](../../antt/docs/primer.md) |
| Գործ եք փնտրում | Տեսեք [ROADMAP.yaml](../../ROADMAP.yaml)-ը հերթականության համար և [բաց pull request-ները](https://github.com/openrattleorg/rattle/pulls)՝ աշխատանքը չկրկնելու համար |
| Պատրաստ եք ներդրում անել | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml). ինչպես է փոփոխությունը ներս մտնում |
| Մեծ նպատակ եք փնտրում | [ROADMAP.yaml](../../ROADMAP.yaml). Windows, macOS, iOS, Android, վեբ, RISC-V, ARM64, GPU |
| Ինչպես են կայացվում որոշումները | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) և [MAINTAINERS](../../MAINTAINERS) |
| AI գործակալ եք (կամ ղեկավարում եք) | [AGENTS.md](../../AGENTS.md) և [skills](../../skills), ապա CONTRIBUTING.yaml |
| PR ունեք upstream-ում | Փոխարենը բացեք այստեղ։ Սիրով կվերանայենք |
| Գտել եք անվտանգության խոցելիություն | [Հաղորդեք գաղտնի](https://github.com/openrattleorg/rattle/security/advisories/new), նախապես հարցնելու կարիք չկա |
| Հարց կամ գաղափար ունեք | [Բացեք issue](https://github.com/openrattleorg/rattle/issues/new) |

### Ռեպոզիտորիայի քարտեզ

- **Կոդ.** [`rattle/`](../../rattle/README.md)-ը պարունակում է լեզուն, կոմպիլյատորը և standard library-ն, [`antt/`](../../antt/README.md)-ը proof checker-ն է, [`stack/`](../../stack/README.md)-ը՝ վեբ հավելվածի stack-ը։ Նրա crate-երի ցանկը ցույց է տալիս, թե ամեն crate ինչ է անում և ինչից է կախված։
- **Փաստաթղթեր.** [լեզվի ուղեցույցը](../../rattle/docs/GUIDE.md) գտնվում է `rattle/docs/`-ում։ Արմատային [`docs/`](../../docs/templates/project-yaml/README.md)-ը պահում է նախագծի YAML ձևանմուշները, [`stack/docs/`](../../stack/docs/README.md)-ը API էջեր ստեղծող գործիքն է։
- **Կարգավիճակ.** հիմա աշխատողի համար սկսեք [crate-երի ցանկից](../../stack/README.md) կամ [հարթակների աջակցությունից](../../README.md#platform-support)։ [PLAN](../../PLAN.yaml)-ը թվարկում է ընթացիկ նպատակները, [TODO](../../TODO.yaml)-ն՝ կոնկրետ բաց խնդիրները, իսկ [ROADMAP](../../ROADMAP.yaml)-ը ցույց է տալիս երկարաժամկետ հարթակային թիրախները։

## Փորձեք տասը րոպեում

AnTT-ն՝ ապացույցների ստուգիչը, կառուցվում է Cargo-ով Linux-ում և Apple silicon Mac-երում։ Պետք են Git և [rustup](https://rustup.rs). առաջին `cargo` գործարկումը տեղադրում է ամրագրված toolchain-ը։

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Վերջին հրամանն ստուգում է AnTT-ի standard library-ն։ Նրա վերջին տողը պետք է ասի, թե քանի declaration է ընդունվել, և `0 not`։ Հիմա կարող եք փոխել ապացույց `antt/lib`-ում և կրկին ստուգել։ [AnTT-ի կառուցումը macOS-ում](../../antt/docs/building-on-macos.md) ունի մանրամասները, իսկ [primer-ը](../../antt/docs/primer.md) սովորեցնում է լեզուն։ Rattle կոմպիլյատորի build-ն ավելի երկար է՝ x86-64 Linux-ում. տեսեք [կառուցումը սկզբնակոդից](../../rattle/README.md#building-from-source)։

## Ձեր առաջին pull request-ը

| Քայլ | Ինչ անել |
|---|---|
| 1. Ընտրեք մեկ փոքր բան | Տառասխալ, անհասկանալի քայլ փաստաթղթում կամ [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork և branch | Արեք այս ռեպոզիտորիայի fork GitHub-ում և ստեղծեք փոփոխության անունով branch |
| 3. Արեք փոփոխությունը | Մեկ թեմա։ Արեք commit, գործարկեք `python3 tools/check.py` և ուղղեք հաղորդածը (պարտադիր) |
| 4. Բացեք pull request | `main`-ի մեջ։ Հրամանի տպած տողը դրեք ձևանմուշում և նշեք, թե որ AI մոդելն է օգնել, եթե օգնել է |
| 5. Կարդացեք պատասխանը | Վերադառնում են ստուգումներն ու վերանայումը։ Ուղղեք գտածը և կրկին push արեք. merge է լինում, երբ բոլոր ստուգումներն անցնեն |

## Ինչպես է Open Rattle-ը համեմատվում

Rattle-ի բոլոր fork-երը՝ դասակարգված ըստ սեփական commit-ների։ [`tools/site-stats`](../../tools/site-stats)-ի stats job-ը մի քանի րոպեն մեկ նորից հաշվում և վերագծում է այս աղյուսակը. սեղմեք՝ նույն աղյուսակը տեքստով տեսնելու համար։

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Ինչ ենք ավելացրել բնօրինակ Rattle-ին

Open Rattle-ը սկսվում է [Anthropic-ի Rattle-ից](https://github.com/anthropics/rattle) և պահպանում այն ամենը, ինչ այն ուներ։ Այս աղյուսակը հաշվում է երկուսի ավարտված հատկությունները. աղյուսակը նաև [openrattle.org](https://openrattle.org/#original)-ում է։

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Հաշվված մեր սեփական հատկությունների ցանկով՝ պլանավորված թե ոչ։ Մեր ավելացրածի մեծ մասը թեստավորված է, դեռ ապացուցված չէ։

<!-- original:end -->

## Հարթակների աջակցություն

Rattle-ի որքան մասն է արված՝ հաշված. 25/150 նշանակում է, որ 150-ից 25-ն արված է, իսկ լրիվ թիվը կանաչ է։ Ամեն հատկություն ունի իր տողը և ստուգակետերը. UI աղյուսակը ցույց է տալիս յուրաքանչյուր սեղմում, ստեղն և ցանկ ամեն հարթակում, իսկ դրա տակի ցանկերն անվանում են ամեն ավարտված հատկության հետևում կանգնած թեստը. [ROADMAP.yaml](../../ROADMAP.yaml)-ը բացատրում է A1-ից A3 ապացույցի մակարդակները։ Նույն աղյուսակները [openrattle.org](https://openrattle.org/#support)-ում են։ Երկուսն էլ ստեղծվում են `main`-ի [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml)-ից և ինքնուրույն հետևում դրան. հատկությունը կանաչում է այն ավարտող pull request-ի միանալուց րոպեներ անց։

<!-- support:start -->

🟢 Ավարտված. բոլոր ստուգակետերն արված են · 🟡 Մշակման մեջ. 25/150 նշանակում է, որ 150-ից 25-ն արված է · 🔴 Չի նախատեսվում · ⚪ Չի կիրառվում

**Օպերացիոն համակարգեր և պրոցեսորներ**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Front end և UI. բոլոր հատկությունները բոլոր հարթակներում**

**Որքանն է աշխատում՝ հաշված**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Մկնիկ, trackpad և գրիչ**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad-ները և Android հեռախոսներն ու պլանշետները մկնիկ կամ trackpad ընդունում են համակարգչի պես. iPhone-ը ցուցիչ է ցույց տալիս միայն AssistiveTouch կարգավորմամբ։ Աղբյուրներ՝ [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, մուտքագրում մեծ էկրաններին](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens)։

**Հպման էկրաններ**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS-ն այստեղ է, որովհետև հպման էկրանով Mac-երը վաճառքի են հանվել 2026 թ. նոյեմբերին. մյուս Mac-երում այս տողերին պետք է Sidecar-ով միացված iPad։ Աղբյուրներ՝ [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, դիզայն macOS-ի համար](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos)։

**Ստեղնաշար, տեքստ և clipboard**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Հավելվածի ներսի դյուրանցումներն աշխատում են նաև iPhone-ում, iPad-ում և Android-ում՝ ֆիզիկական ստեղնաշարով։ Գլոբալները, որոնք աշխատում են, երբ առջևում այլ հավելված է, desktop համակարգերի համար են. դրանց համար iOS կանչ չգտանք, իսկ Android-ում այլ հավելվածների համար նախատեսված ստեղները տեսնում է միայն accessibility service-ը։ Աղբյուրներ՝ [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, ստեղնաշարի դյուրանցումներ](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html)։

**Ձևի դաշտեր**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Ոլորում և դասավորություն**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Ցանկեր, երկխոսություններ և pop-up-ներ**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Պատրաստի component-ներ**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Տեսք, մեդիա և անիմացիա**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Մատչելիություն և լեզուներ**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Component-ներ**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Ազդանշաններ և վիճակ**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Ասինխրոն աշխատանք և ժամաչափեր**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Էջեր և routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Վեբ էջեր**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Server ֆունկցիաներ**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Հավելվածներ համակարգչում կամ հեռախոսում**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad-ները և Android-ը նաև բացում են մեկ հավելվածի մի քանի պատուհան, իսկ iPadOS 26-ն ունի ցանկագոտի հավելվածների համար։ Թրթռոցը ներառում է վեբի Vibration API-ն (ոչ բոլոր բրաուզերներում), Mac-ի trackpad-ները և այն ունեցող Windows սարքերը։ Աղբյուրներ՝ [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics)։

**Մշակողի գործիքներ**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Infra. գործարկում և deploy**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Infra. պահեստ, տվյալների բազաներ, հերթեր և AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Infra. ունի միայն մեկ մատակարար**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Մուտք, հաշիվներ և ամպային պահպանում**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a նշանակում է, որ մատակարարի սեփական փաստաթղթերը նման ծառայություն ցույց չեն տալիս։ GitHub-ը, Amazon-ը և X-ը օգտատիրոջ համար ID token չեն տալիս, ուստի Rattle-ը նրանց API-ին կհարցներ, թե ով է մուտք գործել։ Amazon-ը և LinkedIn-ը չեն նկարագրում ծրագրից մուտքի իրավունքը չեղարկելու եղանակ։ Աշխատանքը հետևվում է #70-ում։ Աղբյուրներ՝ [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud)։

**Չիպեր, Python և PyTorch. կոմպիլյացիա և գործարկում**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Փոքր բառերն անվանում են արտադրողի սեփական գործիքը, որը Rattle-ը կօգտագործեր։ Python-ը և PyTorch-ը չիպեր չեն. նրանց սյունակներն ասում են, թե ինչպես է նույն բանը հասնում դրանցով գրված կոդին։ RISC-V-ը պրոցեսոր է, ուստի ծրագրերն ուղղակի աշխատում են դրա վրա, և ոչինչ չի պատճենվում։ Աշխատանքը հետևվում է #22-ում GPU-ների, #24-ում TPU-ի, Trainium-ի և Inferentia-ի, #14-ում RISC-V-ի և #26-ում Python-ի ու PyTorch-ի համար։ Աղբյուրներ՝ [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html)։

**Չիպեր, Python և PyTorch. մաթեմատիկա, մոդելներ և շատ չիպեր**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU-ն, Trainium-ը և Inferentia-ն չեն հրապարակում իրենց հրահանգների հավաքածուները, ուստի Rattle-ը դրանց հասնում է StableHLO-ի և նրանց սեփական կոմպիլյատորների միջոցով։ Աղբյուրներ՝ [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch Cloud TPU-ում](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu)։

**Չիպեր, Python և PyTorch. գործիքներ, թեստեր և ապացույցներ**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Արտադրողի կոմպիլյատորին, driver-ին և չիպին վստահում են, դրանք ապացուցված չեն։

**Ամբողջ stack-ում**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Լեզու. բոլոր հատկությունները**

**Արված**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Մշակման մեջ**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Չի նախատեսվում**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Standard library. բոլոր հատկությունները**

**Արված**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Մշակման մեջ**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Կոմպիլյատոր. բոլոր հատկությունները**

**Արված**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Մշակման մեջ**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Չի նախատեսվում**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Ապացույցներ. բոլոր հատկությունները**

**Արված**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Մշակման մեջ**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Գործիքներ. բոլոր հատկությունները**

**Արված**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Մշակման մեջ**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend և սերվերներ. բոլոր հատկությունները**

**Արված**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Մշակման մեջ**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud և ենթակառուցվածք. բոլոր հատկությունները**

**Արված**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Մշակման մեջ**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, արագացուցիչներ և Python. բոլոր հատկությունները**

**Արված**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Մշակման մեջ**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Որտեղ լավ է օգնել

| Ոլորտ | Օրինակներ | Պետք է Rattle build՞ |
|---|---|---|
| Փաստաթղթեր | Տառասխալներ, անհասկանալի քայլեր, ավելի շատ օրինակներ ուղեցույցում | Ոչ |
| AnTT գործիքներ | `antt-lsp`, ֆորմատավորիչ, սխալի հաղորդագրություններ | Ոչ, AnTT-ն կառուցվում է Cargo-ով |
| Mac | AnTT-ն կառուցվում և քեշավորվում է Apple silicon-ում. [ինչպես](../../antt/docs/building-on-macos.md) | Ոչ |
| Ապացույցներ և օրինակներ | Նոր վերիֆիկացված ծրագրեր [օրինակներում](../../rattle/examples) | Այո |
| Կոմպիլյատոր և գրադարան | Ախտորոշումներ, գրադարանային ֆունկցիաներ պայմանագրերով | Այո |
| Հետազոտություն | Ստորև [բաց հարցերը](../../README.md#open-questions) | Նախ բացեք issue |

Mac-ում սկսեք [AnTT](../../antt/docs/building-on-macos.md)-ից. այն կառուցվում է մոտ տասը րոպեում։ Ամբողջական Rattle կոմպիլյատորը կառուցվում է x86-64 Linux-ում և տևում ժամեր. Mac-ում աշխատում է x86-64 Linux VM-ը։ Նպատակն են Linux, macOS, Windows, iOS, Android, վեբ, ARM64, RISC-V և GPU։ [Ճանապարհային քարտեզը](../../ROADMAP.yaml) ունի tracking issue ամեն մեկի համար։

## Ինչպես ենք աշխատում

- Ցանկացած ներդրում ողջունելի է, ով կամ ինչ էլ այն գրած լինի։ Ասեք, եթե LLM է օգնել։ PR-ի ձևանմուշը հարցնում է։
- Դուք եք պատասխանատու ձեր PR-ի համար։ Պատրաստ եղեք բացատրել այն։
- Ապացույցները ստուգում է AnTT-ն, ուստի անցնող ապացույցը հաշվվում է, ինչպես էլ գրված լինի։
- [Վստահելի հիմքի](../../CONTRIBUTING.yaml) փոփոխությունները մարդու կողմից մանրակրկիտ վերանայվում են, որովհետև այնտեղի մեկ սխալը կարող է թույլ տալ, որ կեղծ ապացույցներ անցնեն։
- Եղեք բարի։ Այստեղ շատերը նոր են ֆորմալ վերիֆիկացիայում։ Մեր [համայնքի կանոնները](../../.github/CODE_OF_CONDUCT.md) ասում են, թե ինչ ենք սիրում տեսնել, ինչը բաց թողնել և ինչպես ասել մեզ, երբ ինչ-որ բան այն չէ։

---

*Այս README-ի մնացած մասը upstream-ից է և նկարագրում է Rattle-ը այնպես, ինչպես Anthropic-ն է թողարկել։*

> [!WARNING]
> Rattle-ը անվտանգության audit չի անցել, ուստի այն չպետք է օգտագործել deploy-ի կամ անվստահելի կամ վնասակար կոդի վերիֆիկացիայի համար։

Rattle-ը Rust-ի նման, կախյալ տիպերով լեզու է հետևյալ նպատակներով.

- **Ճշտություն**. Rattle-ը հնարավորություն է տալիս ընդհանուր նշանակության ծրագրերի ծայրից ծայր վերիֆիկացիա՝ ընդհուպ մինչև թիրախային պրոցեսորում աշխատող կատարվող ֆայլի բայթերը։ Այն լռելյայն ներառում է հիշողության անվտանգությունը, բայց ընդլայնվում է մինչև մեծ համակարգերի ֆունկցիոնալ ճշտության ապացույցներ և հստակ նշում է միջավայրի վերաբերյալ իր ենթադրությունները։
- **Արագ կոմպիլյացիա**. Rattle-ը նպատակ ունի Rust-ից 10x արագ debug build-եր և արագ ինկրեմենտալ build-եր՝ ինկրեմենտալ ռեժիմում խմբագրումից բինար 100ms-ից պակաս։
- **Արագ բինարներ**. Rattle-ը նույնքան արտահայտիչ է, որքան Rust-ը, և հարմար է ցածր մակարդակի համակարգային ծրագրավորման համար՝ OS միջուկներից և driver-ներից մինչև լեզվի runtime-եր և բաշխված համակարգեր։ Ունի լիովին վերիֆիկացված, self-hosted O3 backend, որը մրցունակ է LLVM O3-ի հետ։

Մենք ստեղծեցինք Rattle-ը, որպեսզի հնարավոր լինի մշակել բարձր արտադրողականությամբ, ընդհանուր նշանակության ծրագրեր՝ ճշտության ուժեղ երաշխիքներով և համեմատաբար փոքր վստահելի կոդային բազայով։ Rattle-ի մեր նախագիծը նախատեսված է մասշտաբավորվելու մեծ կոդային բազաների և մոդելների աճող ինտելեկտի հետ, որտեղ ավելի խելացի մոդելները կարող են օգնել մեքենայացնել ապացույցները գնալով ավելի բարդ իրականացումների համար։ Կարծում ենք, որ ծրագրերի ֆորմալ վերիֆիկացիան առանցքային տեխնոլոգիա է ճիշտ և անվտանգ ծրագրային ապահովում մշակելու համար, երբ կոդի մեծ մասը գրում են LLM-ները։

Այս ռեպոզիտորիան պարունակում է մի քանի հիմնական բաղադրիչ.

| Թղթապանակ | Բովանդակություն |
|---|---|
| [`rattle/`](../../rattle/README.md) | Rattle լեզուն՝ կոմպիլյատորը, ծրագրային տրամաբանությունը, standard library-ն և օրինակները |
| [`antt/`](../../antt/README.md) | AnTT՝ կախյալ տիպերի տեսություն և proof assistant, որով գրվում են պայմանագրերն ու ապացույցները |
| [`x86-model/`](../../x86-model/README.md) | x86 պրոցեսորների և Linux պրոցեսների ֆորմալ մոդել՝ Lean-ով և AnTT-ով |

## Ընդհանուր ակնարկ

Rattle-ի ֆունկցիաները նշվում են `requires` և `ensures` պայմանագրերով, որոնք արտահայտվում են AnTT-ով։ Օրինակ՝ [`Vec`-ի](../../rattle/tests/programs/vec/vec/src/lib.rt) այս accessor-ը սահմանների ստուգում չունի, որովհետև ամեն կանչող ապացուցում է, որ ինդեքսը սահմաններում է։

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle-ն ունի լիովին սահմանված ֆորմալ սեմանտիկա իր MIR-ի՝ կոմպիլյատորի միջանկյալ ներկայացման վրա, իսկ ֆունկցիայի պայմանագրերը բարձրացվում են MIR-ի վրա ապացուցման պարտավորությունների։ Ապա կոմպիլյատորը MIR-ն իջեցնում է x86 Linux կատարվող ֆայլի իր վերիֆիկացված backend-ների միջոցով, և ամեն backend պետք է ապացուցի, որ պահպանում է բնօրինակ ծրագրի սեմանտիկան։ Քանի որ surface լեզուն ներկայումս սահմանված սեմանտիկա չունի, frontend-ի կողմից Rattle սկզբնակոդի կոմպիլյացիան MIR-ի վստահության վրա է։

Ինքը կոմպիլյատորը [bootstrap է արվում անմիջապես AnTT-ից](../../rattle/README.md#bootstrapping)։ Մանրամասների համար տեսեք [սպառնալիքների մոդելը](../../rattle/docs/THREAT_MODEL.md)։

## Դեմոներ

### Rattle

- [Վերիֆիկացված կոմպիլյատոր](../../rattle/examples/exprc/README.md) փոքր արտահայտությունների լեզվից դեպի x86 կատարվող ֆայլեր։ Նրա սպեցիֆիկացիան պարզապես ինտերպրետատոր է, իսկ թեորեմը մեկ տող է. երբ Linux-ը բեռնում և գործարկում է նրա արտադրած բայթերը, դրանք տպում են այն, ինչ վերադարձնում է ինտերպրետատորը։
- [Վերիֆիկացված zlib](../../rattle/examples/zlib/README.md), որը ամբողջ ֆայլերը բացում է մոտ 1.5x ավելի արագ, քան libdeflate-ը՝ մեր նախնական benchmark-ի ամենաարագ չվերիֆիկացված գրադարանը։ Երեք իրականացում բավարարում է նույն 500 տողանոց սպեցիֆիկացիան, և նույնիսկ inline AVX-512 assembly-ն ապացուցված է։
- [Վերիֆիկացված ray tracer](../../rattle/examples/ray_tracer/README.md), ապացուցված իրական թվերի վրա ֆիզիկայից մինչև floating point, SIMD և thread-եր։ Նրա սպեցիֆիկացիան ապացուցված զուգամիտում է rendering հավասարմանը, իսկ իրականացումը միլիոնավոր ձևերի վրա մրցունակ է արդյունաբերական ray tracer-ների հետ (նախնական)։

### AnTT

- [Lean-ի գրեթե ամբողջ Mathlib-ը](../../antt/mathlib/README.md)՝ որպես AnTT գրադարան. ավելի քան 230,000 թեորեմ՝ թարգմանված և ստուգված։
- [Ռիմանի ընդհանրացված վարկածի առկա Lean ապացույցը](../../antt/mathlib/README.md), հիմնված Levent Alpöge-ի՝ Claude-ի հետ արված ապացույցի վրա, թարգմանված 1.4 GB AnTT proof term-երի և ստուգված։ Նույն checker-ը, որ վերիֆիկացնում է ձեր Rattle ծրագրերը, մասշտաբավորվում է մինչև հետազոտական մաթեմատիկա։ Նկատի ունեցեք, որ այս ապացույցը դեռ գրախոսված չէ։

### x86 պրոցեսորի ֆորմալ մոդելը

- [Linux-ը բեռնվում է մոդելի վրա](../../x86-model/x86-examples/README.md)՝ reset-ից մինչև shell չորս պրոցեսորով։ Այն կարող է նաև երկրորդ Linux բեռնել վիրտուալ մեքենայի ներսում։ Մոդելը կատարվող է (Lean-ով) և բավական ամբողջական՝ իրական միջուկ գործարկելու համար։
- [Ամբողջական user-space հավելվածներ](../../x86-model/x86-examples/README.md), ինչպիսիք են GCC-ն, Python-ը, Java-ն իր JIT-ով, nginx-ը և Doom-ը, աշխատում են։ Նույնիսկ Lean-ն է աշխատում մոդելի վրա, որտեղ մոդելի վրա աշխատելով ստուգում է հենց մոդելի մասին ապացույց։
- [Վերիֆիկացված կոմպիլյատոր փոքր արտահայտությունների լեզվի համար Lean-ով](../../x86-model/x86-demo/README.md)՝ Rattle-ի տարբերակի համարժեքը, ցույց է տալիս, թե ինչպես ապացուցել ծրագրերը մոդելի նկատմամբ։

## Սկսել

- Rattle ծրագրեր գրելու համար [կառուցեք կոմպիլյատորը](../../rattle/README.md#building-from-source) և կարդացեք [ուղեցույցը](../../rattle/docs/GUIDE.md)։
- AnTT սովորելու համար կարդացեք [primer-ը](../../antt/docs/primer.md)։
- AI մոդելի հետ աշխատելու համար տվեք նրան [skills-երը](../../skills)։ Դրանք հետևում են Agent Skills ձևաչափին, այնպես որ կարող եք պատճենել ձեր գործիքի skills թղթապանակ։
- x86 պրոցեսորի մոդելի վրա բինարներ գործարկելու համար հետևեք [դրա build-ի հրահանգներին](../../x86-model/README.md#building) և տեսեք [դեմո հավելվածները](../../x86-model/x86-examples/README.md)։

## Անվտանգության նկատառումներ

[Սպառնալիքների մոդելը](../../rattle/docs/THREAT_MODEL.md) թվարկում է վստահելի հիմքը և հայտնի բացերը։ [AnTT-ի README-ն](../../antt/README.md#trusted-base) նկարագրում է proof checker-ի վստահելի հիմքը։

- AnTT-ն և Rattle-ը երկուսն էլ ունեն հայտնի բացեր, և կարող են լինել ավելին։ Խնդրում ենք ոչ մեկը չօգտագործել production-ում։
- Rattle toolchain-ի bootstrap-ը կախված է AnTT-ից, որը ներկայումս վերիֆիկացված չէ և իր հերթին օգտագործում է Rust toolchain-ը։ Rattle կոմպիլյատորի մասին թեորեմները խստորեն չեն փոխանցվում `rattle` կատարվող ֆայլին, քանի որ այն ստատիկ կերպով կապում է AnTT-ն և musl-ը։
- Մեր ապացույցներն ավարտվում են x86-ի և Linux-ի մոդելով, որի համապատասխանությունը իրականներին թեստավորված է, ոչ թե ապացուցված։ Այն ենթադրություններ է անում միջավայրի մասին, և կատարման ժամանակ ոչինչ դրանք չի ստուգում։ Օրինակ՝ ենթադրում է, որ պրոցեսորն ու միջուկը սխալներ չունեն, debugger միացված չէ, և ոչ ոք (ներառյալ հենց ծրագիրը) `/proc`-ի միջոցով չի գրում նրա հիշողության մեջ։ Տեսեք [սպառնալիքների մոդելի ամփոփումը](../../rattle/docs/THREAT_MODEL.md#the-machine) և [Linux](../../x86-model/x86-user/docs/CLAIM.md)-ի ու [պրոցեսորի](../../x86-model/x86/docs/CLAIM.md) ենթադրությունների ամբողջական ցանկերը։
- Ստուգումը չի պաշտպանում թշնամական build ֆայլերից կամ կեղծված cache-ից։ AnTT-ի կամ Bazel-ի cache-ը մի կիսեք մարդկանց կամ job-երի հետ, որոնց չեք վստահում։
- Rattle-ը ոչ մի երաշխիք չի տալիս առանց ապացույցների կառուցված ծրագրի համար։
- `tools` և `tests` թղթապանակների սկրիպտները միայն վստահելի մուտքի համար են։

## Բաց հարցեր

- **Էֆեկտներ**. պայմանագրերը կարող են ասել, թե ֆունկցիան ինչ համակարգային կանչեր է անում և կարող է արդյոք panic անել կամ չավարտվել, բայց ամեն պնդում ունի իր մեխանիզմը։ Կարո՞ղ ենք դրանք միավորել surface լեզվում effect համակարգով։
- **Պայմանագրերի ընթեռնելիություն**. ինչպե՞ս պայմանագրերը ընթեռնելի դարձնել AnTT-ին ծանոթ չլինող մարդ ընթերցողների համար։ Եվ ինչպե՞ս նախագծել "հաջողության փոսը" ֆորմալ մեթոդներն ընդունելու համար։
- **Abort-freedom-ի ապացուցում stack և heap overflow-ներով**. Rattle-ի սեմանտիկան մոդելավորում է stack և heap overflow-ները, բայց ներկայումս դրանք բացառելու մեխանիզմ չի տալիս։ Ինչպե՞ս պետք է ռեսուրսների սահմանները երևան պայմանագրերում և փոխանցվեն օպտիմիզացնող backend-ին։
- **Liveness-ի և constant time-ի ապացուցում**. կարող ենք ապացուցել ավարտվելը, բայց չենք կարող ցույց տալ liveness կամ անվտանգության հատկություններ timing-ի կամ side channel-ների շուրջ։
- **FFI-ի ապացուցում**. C-ի կանչերը իրենց հայտարարված պայմանագիրն ընդունում են որպես աքսիոմ, և ոչ մի թեորեմ չի ծածկում ստացված կատարվող ֆայլը։ Կա՞ եղանակ հեշտությամբ համադրել թեորեմները լեզուների միջև։
- **Rattle միջուկի մշակման համար**. Rattle-ը իդեալական է բարձր վստահելիության միջուկի մշակման համար, բայց պետք են freestanding թիրախ, սարքավորման մոդել և assembly stub-եր, որոնք չեն հետևում calling convention-ին։
- **Ավելի շատ թիրախներ**. ինչպե՞ս ապացուցել գրադարանային crate-երը մի քանի թիրախային ճարտարապետությունների և օպերացիոն համակարգերի վրա։ Ներկայումս աջակցում ենք միայն x86-64 Linux առանց glibc-ի։
- **Վերիֆիկացիայի մասշտաբավորում**. Rattle-ը ներկայումս վերիֆիկացնում է մեկ userspace Linux պրոցես։ Ինչպե՞ս այն մասշտաբավորել մինչև մեծ բաշխված համակարգերի թեորեմներ։
- **Աստիճանական ներդրում**. ինչպե՞ս հեշտացնել Rattle-ի աստիճանական ընդունումը առկա Rust crate գրաֆում, ինչպես նաև այլ լեզվային էկոհամակարգերից, ինչպիսիք են JavaScript-ը, JVM-ը և .NET-ը։
- **Toolchain և փաթեթների կառավարում**. Rattle-ը ներկայումս ենթադրում է Bazel-ով վարվող monorepo-ի նման կառուցվածք և փաթեթների registry չի տրամադրում։

## Երախտագիտություն

Rattle-ը հիմնվում է ծրագրավորման լեզուների համայնքի տասնամյակների աշխատանքի վրա։ Ամենաշատը պարտական ենք.

- **Rust**. Rattle-ի շարահյուսությունը, տիպերի համակարգը, MIR-ը և standard library-ն հետևում են Rust-ին, իսկ մեր borrow checker-ը՝ Polonius-ին։ Pinning-ի մեր նախագիծը գալիս է withoutboats-ի հոդվածներից, հատկապես Pinned Places (withoutboats, 2024)։
- **RustBelt-ը և նրա հաջորդները**. մեր ծրագրային տրամաբանությունը հիմնվում է Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) և դրա շարունակության (Gäher et al., OOPSLA 2026), և Nola (Matsushita et al., PLDI 2025) աշխատանքների վրա։
- **Սեմանտիկա**. MIR-ի սեմանտիկան օգտվում է MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) և VIP (Lepigre et al., POPL 2022) աշխատանքներից։
- **Ավարտվելիություն և deadlock-ից ազատություն**. հետևում ենք Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) և Ghost Signals (Reinhard et al., CAV 2021) աշխատանքներին։
- **Վերիֆիկացված կոմպիլյացիա**. մեր backend-ի ապացույցները հետևում են CompCert-ի (Leroy, CACM 2009) և Concurrent CompCert-ի (Cuellar et al., Princeton TR 2020) հոդվածներին, ինչպես նաև Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency-ին (Cho et al., PLDI 2022)։
- **Կոմպիլյատորներ և runtime-եր**. generics-ի մոտեցումը վերցրել ենք Swift-ից, շատ օպտիմիզացիաներ LLVM-ից, կոմպիլյատորի data-oriented նախագիծը Zig-ից, իսկ allocator-ի նախագիծը Mimalloc-ից (Leijen et al., APLAS 2019)։
- **Տիպերի տեսություն**. AnTT-ն իրականացնում է Cartesian cubical type theory (Angiuli et al., MSCS 2021)՝ higher inductive type-երով (Cavallo et al., POPL 2019)։ Այն օգտվում է cooltt-ից, redtt-ից, Agda-ից և András Kovács-ի cctt-ից ու smalltt-ից, իսկ գրադարանները հետևում են Lean-ին և Mathlib-ին։
- **Պրոցեսորի և հիշողության մոդելավորում**. իրականացնում ենք ստանդարտ ոչ դետերմինիստական օպերացիոն սեմանտիկա, որը նկարագրում է x86 պրոցեսորները։ Հրահանգների սեմանտիկան հիմնված է Intel-ի և AMD-ի ձեռնարկների, ինչպես նաև դիտարկված փորձարարական տվյալների սինթեզի վրա, Stratified Synthesis-ի նման (Heule et al., PLDI 2016)։ Իրականացնում ենք x86-TSO հիշողության մոդել (Sewell et al., CACM 2010)։

Ամբողջական ցանկերի համար տեսեք [Rattle-ի առնչվող աշխատանքները](../../rattle/RELATED_WORK.md), [AnTT-ի աղբյուրները](../../antt/docs/sources.md) և [notice-ները](../../NOTICE)։

## Շնորհակալություն

Շնորհակալություն [GitHub](https://github.com)-ին, [CodeRabbit](https://www.coderabbit.ai)-ին և [Latchkey](https://latchkey.dev)-ին Open Rattle-ին աջակցելու համար։

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Լիցենզիա

Copyright 2026 Anthropic PBC

Կոդը [Apache License 2.0](../../LICENSE)-ի ներքո է, բացառությամբ այն դեպքերի, երբ թղթապանակի `NOTICE` կամ լիցենզիայի ֆայլը այլ բան է ասում։ [`NOTICE`](../../NOTICE)-ը թվարկում է ուրիշների աշխատանքի վերաբերյալ ծանուցումները։
