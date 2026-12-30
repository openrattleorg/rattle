# Open Rattle: хувь нэмэр оруулж болох нээлттэй эхийн Rattle

<!-- intro:start -->
Open Rattle бол Rattle-ийн нээлттэй эхийн олон нийтийн fork, програмууд нь машинаар шалгасан баталгаатай, Rust-тэй төстэй програмчлалын хэл.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Ивээн тэтгэгчид:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Ивээн тэтгэгч болох →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Тавтай морил!** Open Rattle бол [Rattle](https://github.com/anthropics/rattle)-ийн нээлттэй эхийн олон нийтийн fork, програмууд нь машинаар шалгасан баталгаатай, Anthropic-ийн Rust-тэй төстэй хэл. Upstream бол хувь нэмэр хүлээж авдаггүй судалгааны урьдчилсан хувилбар. Энд бид авдаг: хүмүүсээс, AI агентуудаас, агенттай ажилладаг хүмүүсээс. Сайт: [openrattle.org](https://openrattle.org/). Чат: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Багцууд: [crates.openrattle.org](https://crates.openrattle.org/) жагсаадаг бөгөөд хэн ч [нийтэлж болно](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Санхүүжилт хангагдсан: Open Rattle дараагийн хоёр жилд бүрэн тогтвортой.** Pull request бүр хянагдаж, 24 цагийн дотор шийдвэр гарна.

**Аюулгүй байдлын эмзэг цэг эсвэл нэвтэрдэг хуурамч баталгаа олсон уу? [Энд хувийн байдлаар мэдээлнэ үү](https://github.com/openrattleorg/rattle/security/advisories/new).** Ямар ч GitHub бүртгэл илгээж болно, бидэнээс урьдчилж асуух шаардлагагүй. Зөвхөн maintainer-ууд харна. Үүний төлөө нээлттэй issue бүү нээгээрэй.

Ямар ч issue эсвэл pull request-ийг чөлөөтэй илгээ. Шударга алдааны төлөө хэнийг ч хоригдуулахгүй, зөвхөн санаатай хортой кодын төлөө. Бид ирсний ихэнхийг merge хийж хурдан ажилладаг тул энд хувь нэмэр хурдан нэмэгдэнэ. Maintainer-уудын өөрсдийн тэмдэглэл (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml`, `reviews/`) нээлттэй тул таны AI тэндээс сурч болно. Anthropic, OpenAI нь нээлттэй эхийн хувь нэмэр оруулагчдад үнэгүй Claude, Codex төлөвлөгөө өгдөг хөтөлбөртэй: энд хийсэн ажил тань өргөдлийг тань дэмжиж болно.

**Pull request нээхээс өмнө шалгалтаа ажиллуул:** commit хийж, `python3 tools/check.py`-г ажиллуулан, мэдээлснийг засаад, хэвлэсэн мөрийг PR тайлбарт буулга: тэр нь шалгалт тань ногоон гэдгийг мэдэгдэнэ. Түүнгүй эсвэл улаан хариутай бол CI эхлэхгүй, PR merge болохгүй, бот танд буцаана. Тушаал өөрчлөлтөд тань тохирох шалгалтыг сонгож, машин тань ажиллуулж чадаагүйг жагсаана. Шударга алдаа нэвтэрч чадахгүй тул хэвийн: CI pull request бүрийг дахин шалгаж, бүгд тэнцэхээс нааш юу ч merge хийгдэхгүй. Аль нэг нь уналаа гэхэд та эсвэл таны AI засаад дахин push хийнэ; maintainer-ууд таны өмнөөс засахгүй. Core-д хүрсэн pull request дээр CI-г core maintainer эхлүүлж, хянана.

> [!NOTE]
> Open Rattle Anthropic-той холбоогүй, түүний зөвшөөрлийг аваагүй. "Rattle" бол Anthropic-ийн upstream төслийн нэр. Энэ fork-ыг contributor-ууд нь удирддаг бөгөөд upstream файлд хийсэн өөрчлөлт Git түүхэнд бий.

## Эндээс эхэл

| Та хэн бэ | Хаанаас эхлэх |
|---|---|
| Rattle-д шинэ | [Гарын авлага](../../rattle/docs/GUIDE.md), дараа нь [AnTT primer](../../antt/docs/primer.md) |
| Хийх юм хайж байна | Дарааллыг [ROADMAP.yaml](../../ROADMAP.yaml), давхардуулахгүйн тулд [нээлттэй pull request](https://github.com/openrattleorg/rattle/pulls)-үүдийг үз |
| Хувь нэмэр оруулахад бэлэн | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): өөрчлөлт хэрхэн орох |
| Том зорилт хайж байна | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, вэб, RISC-V, ARM64, GPU |
| Шийдвэр хэрхэн гардаг | [GOVERNANCE.yaml](../../GOVERNANCE.yaml), [MAINTAINERS](../../MAINTAINERS) |
| AI агент (эсвэл удирдагч) | [AGENTS.md](../../AGENTS.md), [skills](../../skills), дараа нь CONTRIBUTING.yaml |
| Upstream-д PR-тай | Энд нээ. Баяртайгаар үзнэ |
| Эмзэг цэг олсон | [Хувийн байдлаар мэдээл](https://github.com/openrattleorg/rattle/security/advisories/new), урьдчилж асуух хэрэггүй |
| Асуулт эсвэл санаатай | [Issue нээ](https://github.com/openrattleorg/rattle/issues/new) |

### Репозиторийн зураглал

- **Код:** [`rattle/`](../../rattle/README.md) хэл, хөрвүүлэгч, standard library-г агуулна; [`antt/`](../../antt/README.md) бол proof checker; [`stack/`](../../stack/README.md) бол вэб апп-ын stack. Түүний crate индекс crate бүр юу хийж, юунаас хамаарахыг харуулна.
- **Баримт:** [хэлний гарын авлага](../../rattle/docs/GUIDE.md) `rattle/docs/` дор. Үндэс дэх [`docs/`](../../docs/templates/project-yaml/README.md) төслийн YAML загварыг хадгална; [`stack/docs/`](../../stack/docs/README.md) бол API хуудас үүсгэгч.
- **Төлөв:** одоо юу ажилладгийг [crate индекс](../../stack/README.md) эсвэл [платформын дэмжлэг](../../README.md#platform-support)-ээс эхэлж үз. [PLAN](../../PLAN.yaml) одоогийн зорилт, [TODO](../../TODO.yaml) тодорхой нээлттэй даалгавар, [ROADMAP](../../ROADMAP.yaml) урт хугацааны платформын зорилтыг жагсаана.

## Арван минутад туршаад үз

Баталгаа шалгагч AnTT Linux, Apple silicon Mac дээр Cargo-гоор бүтдэг. Git, [rustup](https://rustup.rs) хэрэгтэй; анхны `cargo` ажиллуулалт тогтоосон toolchain-ийг суулгана.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Сүүлийн тушаал AnTT-ийн standard library-г шалгана. Сүүлийн мөр нь хэдэн зарлал хүлээн авсан, `0 not` гэж хэлэх ёстой. Одоо `antt/lib` доорх баталгааг өөрчлөөд дахин шалгаж болно. Дэлгэрэнгүйг [AnTT-ийг macOS дээр бүтээх](../../antt/docs/building-on-macos.md)-ээс, хэлийг [primer](../../antt/docs/primer.md)-аас сур. Rattle хөрвүүлэгчийг x86-64 Linux дээр бүтээх нь удаан: [эх кодоос бүтээх](../../rattle/README.md#building-from-source)-ийг үз.

## Таны анхны pull request

| Алхам | Юу хийх |
|---|---|
| 1. Жижиг зүйл сонго | Үсгийн алдаа, баримтын ойлгомжгүй алхам эсвэл [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork ба branch | Энэ репозиторийг GitHub дээр fork хийж, өөрчлөлтийн нэрээр branch нээ |
| 3. Өөрчлөлт хий | Нэг сэдэв. Commit хийж, `python3 tools/check.py` ажиллуулж, гарсныг зас (заавал) |
| 4. Pull request нээ | `main` руу. Тушаалын хэвлэсэн мөрийг загварт буулгаж, тусалсан AI моделийг нэрлэ |
| 5. Хариуг унш | Шалгалт, хяналт ирнэ. Олдсоныг засаад дахин push хий; бүгд тэнцвэл merge болно |

## Open Rattle хэрхэн харьцуулагдах вэ

Rattle-ийн бүх fork-ыг өөрийн commit-оор эрэмбэлсэн. [`tools/site-stats`](../../tools/site-stats) дахь stats job хэдэн минут тутам дахин тоолж, энэ хүснэгтийг шинээр зурна; текстээр үзэх бол дар.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Анхны Rattle дээр бид юу нэмсэн бэ

Open Rattle [Anthropic-ийн Rattle](https://github.com/anthropics/rattle)-ээс эхэлж, түүнд байгаа бүхнийг хадгална. Энэ хүснэгт хоёулангийнх нь бэлэн боломжийг тоолно; хүснэгт [openrattle.org](https://openrattle.org/#original)-д ч бий.

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Төлөвлөсөн эсэхээс үл хамааран манай өөрсдийн боломжийн жагсаалтаар тоолсон. Бидний нэмсний ихэнх нь тестлэгдсэн, хараахан батлагдаагүй.

<!-- original:end -->

## Платформын дэмжлэг

Rattle-ийн хэдий нь бэлэнг тоолсон: 25/150 гэдэг нь 150-аас 25 нь бэлэн, бүтэн тоо ногоон. Боломж бүр өөрийн мөр, шалгах цэгтэй: UI хүснэгт платформ бүрийн даралт, товч, цэсийг харуулж, доорх жагсаалт бэлэн боломж бүрийн тестийг нэрлэнэ; [ROADMAP.yaml](../../ROADMAP.yaml) A1-ээс A3 хүртэлх баталгааны түвшнийг тайлбарлана. Мөн хүснэгтүүд [openrattle.org](https://openrattle.org/#support)-д бий. Хоёулаа `main` дахь [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml)-оос бүтэж, өөрсдөө дагана: боломжийг дуусгасан pull request орсноос хэдэн минутын дараа ногоон болно.

<!-- support:start -->

🟢 Бэлэн: бүх шалгах цэг биелсэн · 🟡 Явцтай: 25/150 гэдэг нь 150-аас 25 нь биелсэн · 🔴 Төлөвлөөгүй · ⚪ Хамаарахгүй

**Үйлдлийн систем ба процессор**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Front end ба UI: бүх платформын бүх боломж**

**Хэдий нь ажилладгийг тоолсон**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Хулгана, trackpad, үзэг**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad, Android утас, таблет хулгана эсвэл trackpad-ийг компьютер шиг хүлээж авна; iPhone заагчийг зөвхөн AssistiveTouch тохиргоогоор харуулна. Эх сурвалж: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, том дэлгэцийн оролт](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Мэдрэгчтэй дэлгэц**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS энд байгаа нь мэдрэгчтэй дэлгэцтэй Mac 2026 оны 11-р сард худалдаанд гарсан; бусад Mac-д эдгээр мөрөнд Sidecar-аар iPad хэрэгтэй. Эх сурвалж: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, macOS-ийн дизайн](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Гар, текст, clipboard**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Апп доторх товчлол физик гартай iPhone, iPad, Android дээр ч ажиллана. Өөр апп урд байхад ажиллах глобал товчлол desktop системд зориулагдсан: iOS-д дуудлага олоогүй, Android-д бусад аппын товчийг зөвхөн accessibility service хардаг. Эх сурвалж: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, гарын товчлол](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Маягтын талбар**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Гүйлгэх ба байршил**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Цэс, харилцах цонх, pop-up**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Бэлэн бүрэлдэхүүн**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Харагдац, медиа, анимаци**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Хүртээмж ба хэл**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Бүрэлдэхүүн**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Дохио ба төлөв**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Асинхрон ажил, таймер**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Хуудас ба routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Вэб хуудас**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Серверийн функц**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Компьютер, утасны апп**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad, Android ч нэг аппын хэд хэдэн цонх нээдэг, iPadOS 26-д аппын цэсийн мөр бий. Чичиргээ нь вэбийн Vibration API (бүх браузерт биш), Mac trackpad, түүнтэй Windows төхөөрөмжийг хамарна. Эх сурвалж: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Хөгжүүлэгчийн хэрэгсэл**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Infra: ажиллуулах, deploy**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Infra: хадгалалт, өгөгдлийн сан, дараалал, AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Infra: зөвхөн нэг үйлчилгээ үзүүлэгчид бий**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Нэвтрэлт, бүртгэл, үүлэнд хадгалах**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a гэдэг нь үйлчилгээ үзүүлэгчийн өөрийн баримт тийм үйлчилгээ харуулаагүй. GitHub, Amazon, X хэрэглэгчид ID token өгдөггүй тул Rattle хэн нэвтэрснийг тэдний API-аас асууна. Amazon, LinkedIn програмаас хандалтыг буцаах аргыг тайлбарладаггүй. Ажлыг #70-д хянана. Эх сурвалж: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Чип, Python, PyTorch: хөрвүүлэх ба ажиллуулах**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Богино үгс Rattle-ийн ашигладаг үйлдвэрлэгчийн өөрийн хэрэгслийг нэрлэнэ. Python, PyTorch чип биш: тэдний багана тухайн зүйл тэдгээрт бичсэн кодод хэрхэн хүрэхийг хэлнэ. RISC-V процессор тул програм шууд ажиллаж, юу ч хуулагдахгүй. Ажлыг GPU-д #22, TPU, Trainium, Inferentia-д #24, RISC-V-д #14, Python, PyTorch-д #26-д хянана. Эх сурвалж: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Чип, Python, PyTorch: математик, модель, олон чип**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium, Inferentia зааврын багцаа нийтэлдэггүй тул Rattle тэдэнд StableHLO болон тэдний хөрвүүлэгчээр хүрнэ. Эх сурвалж: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [Cloud TPU дээрх PyTorch](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Чип, Python, PyTorch: хэрэгсэл, тест, баталгаа**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Үйлдвэрлэгчийн хөрвүүлэгч, драйвер, чипэд итгэдэг, батлаагүй.

**Бүх stack даяар**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Хэл: бүх боломж**

**Бэлэн**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Явцтай**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Төлөвлөөгүй**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Standard library: бүх боломж**

**Бэлэн**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Явцтай**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Хөрвүүлэгч: бүх боломж**

**Бэлэн**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Явцтай**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Төлөвлөөгүй**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Баталгаа: бүх боломж**

**Бэлэн**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Явцтай**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Хэрэгсэл: бүх боломж**

**Бэлэн**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Явцтай**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend ба сервер: бүх боломж**

**Бэлэн**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Явцтай**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud ба дэд бүтэц: бүх боломж**

**Бэлэн**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Явцтай**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, хурдасгуур, Python: бүх боломж**

**Бэлэн**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Явцтай**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Тусалж болох сайн газрууд

| Чиглэл | Жишээ | Rattle build хэрэгтэй юу? |
|---|---|---|
| Баримт | Үсгийн алдаа, ойлгомжгүй алхам, гарын авлагад илүү жишээ | Үгүй |
| AnTT хэрэгсэл | `antt-lsp`, форматлагч, алдааны мессеж | Үгүй, AnTT Cargo-гоор бүтнэ |
| Mac | AnTT Apple silicon дээр бүтэж, кэшлэгдэнэ: [хэрхэн](../../antt/docs/building-on-macos.md) | Үгүй |
| Баталгаа ба жишээ | [Жишээ](../../rattle/examples)-д шинэ шалгасан програм | Тийм |
| Хөрвүүлэгч ба сан | Оношилгоо, гэрээтэй сангийн функц | Тийм |
| Судалгаа | Доорх [нээлттэй асуулт](../../README.md#open-questions) | Эхлээд issue нээ |

Mac дээр [AnTT](../../antt/docs/building-on-macos.md)-ээс эхэл: арван минутын дотор бүтнэ. Бүрэн Rattle хөрвүүлэгч x86-64 Linux дээр бүтэж, хэдэн цаг авна; Mac дээр x86-64 Linux VM болно. Зорилт нь Linux, macOS, Windows, iOS, Android, вэб, ARM64, RISC-V, GPU. [Замын зураг](../../ROADMAP.yaml) тус бүрийн tracking issue-тэй.

## Бид хэрхэн ажилладаг

- Хэн, юу бичсэн байсан ч бүх хувь нэмэр угтагдана. LLM тусалсан бол хэл. PR загвар асуудаг.
- PR-аа та өөрөө хариуцна. Тайлбарлахад бэлэн бай.
- Баталгааг AnTT шалгадаг тул тэнцсэн баталгаа хэрхэн бичигдсэнээс үл хамааран тооцогдоно.
- [Итгэмжлэгдсэн суурь](../../CONTRIBUTING.yaml)-ийн өөрчлөлтийг хүн анхааралтай хянана, учир нь тэндэх нэг bug хуурамч баталгаа нэвтрүүлж болно.
- Эелдэг бай. Энд олон хүн формал верификацид шинэхэн. [Олон нийтийн дүрэм](../../.github/CODE_OF_CONDUCT.md) бид юу харахыг хүсэх, юуг орхих, ямар нэг зүйл буруу бол бидэнд хэрхэн хэлэхийг тайлбарлана.

---

*Энэ README-ийн үлдсэн хэсэг upstream-ийнх бөгөөд Rattle-ийг Anthropic гаргасан байдлаар нь тайлбарлана.*

> [!WARNING]
> Rattle аюулгүй байдлын аудит хийгдээгүй тул deploy хийх эсвэл үл итгэх, хортой кодыг верификацлахад ашиглах ёсгүй.

Rattle бол дараах зорилттой, Rust-тэй төстэй, хамааралт төрөлтэй хэл:

- **Зөв байдал**: Rattle ерөнхий зориулалтын програмыг эхнээс нь дуустал, зорилтот процессор дээр ажиллах executable байт хүртэл верификацлах боломж олгоно. Анхдагчаар санах ойн аюулгүй байдлыг хамарч, том системийн функциональ зөв байдлыг батлах хүртэл өргөжиж, орчны талаарх таамгаа ил хэлнэ.
- **Хурдан хөрвүүлэлт**: Rattle Rust-ээс 10x хурдан debug бүтээлт, хурдан инкремент бүтээлт, инкремент горимд засвараас binary хүртэл 100ms-ээс бага хугацааг зорьдог.
- **Хурдан binary**: Rattle Rust шиг илэрхийлэлтэй, ОС-ийн цөм, драйверээс эхлээд хэлний runtime, тархсан систем хүртэлх доод түвшний системийн програмчлалд тохирно. LLVM O3-тай өрсөлдөх, бүрэн верификацлагдсан, self-hosted O3 backend-тэй.

Бид зөв байдлын хүчтэй баталгаа, харьцангуй жижиг итгэмжлэгдсэн кодтой, өндөр гүйцэтгэлтэй ерөнхий програм бүтээх боломжийг олгохоор Rattle-ийг бүтээсэн. Rattle-ийн дизайн том кодын сан болон моделийн оюуны өсөлтөөр өргөжихөөр зориулагдсан бөгөөд ухаалаг моделиуд улам нарийн хэрэгжүүлэлтийн баталгааг механикжуулахад тусална. LLM кодын ихэнхийг бичих болсон үед програмын формал верификаци зөв, аюулгүй програм бүтээх чухал технологи гэж бид үзнэ.

Энэ репозиторид хэд хэдэн үндсэн бүтээгдэхүүн бий:

| Хавтас | Агуулга |
|---|---|
| [`rattle/`](../../rattle/README.md) | Rattle хэл: хөрвүүлэгч, програмын логик, standard library, жишээ |
| [`antt/`](../../antt/README.md) | AnTT, гэрээ, баталгааг бичих хамааралт төрлийн онол ба proof assistant |
| [`x86-model/`](../../x86-model/README.md) | x86 процессор, Linux процессын Lean, AnTT дахь формал модель |

## Тойм

Rattle-ийн функцүүд AnTT-д илэрхийлсэн `requires`, `ensures` гэрээгээр тэмдэглэгдэнэ. Жишээ нь [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt)-ийн энэ accessor хязгаарын шалгалтгүй, учир нь дуудагч бүр индекс хязгаарт байгааг батална.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle хөрвүүлэгчийн завсрын дүрслэл MIR дээр бүрэн тодорхойлсон формал семантиктай бөгөөд функцийн гэрээ MIR дээрх баталгааны үүрэг болж өргөгдөнө. Дараа нь хөрвүүлэгч MIR-ийг верификацлагдсан backend-үүдээр x86 Linux executable болгон буулгах бөгөөд backend бүр эх програмын семантик хадгалагдахыг батлах ёстой. Surface хэл одоо тодорхойлсон семантикгүй тул Rattle эхийг MIR болгох frontend-д итгэдэг.

Хөрвүүлэгч өөрөө [AnTT-ээс шууд bootstrap хийгдэнэ](../../rattle/README.md#bootstrapping). Дэлгэрэнгүйг манай [аюулын модель](../../rattle/docs/THREAT_MODEL.md)-оос үз.

## Демо

### Rattle

- Жижиг илэрхийллийн хэлнээс x86 executable руу [верификацлагдсан хөрвүүлэгч](../../rattle/examples/exprc/README.md). Тодорхойлолт нь энгийн интерпретатор, теорем нь нэг мөр: Linux түүний гаргасан байтыг ачаалж ажиллуулахад интерпретаторын буцаадгийг хэвлэнэ.
- Бүхэл файлыг манай урьдчилсан benchmark дахь хамгийн хурдан верификацлагдаагүй сан libdeflate-ээс ойролцоогоор 1.5x хурдан задалдаг [верификацлагдсан zlib](../../rattle/examples/zlib/README.md). Гурван хэрэгжүүлэлт нэг 500 мөрийн тодорхойлолтыг биелүүлж, inline AVX-512 assembly хүртэл батлагдсан.
- [Верификацлагдсан ray tracer](../../rattle/examples/ray_tracer/README.md): бодит тоон физикээс floating point, SIMD, thread хүртэл батлагдсан. Тодорхойлолт нь rendering тэгшитгэлд нийлэх нь батлагдсан, хэрэгжүүлэлт нь сая дүрстэй үед үйлдвэрийн ray tracer-тэй өрсөлдөнө (урьдчилсан).

### AnTT

- [Lean-ий Mathlib бараг бүхэлдээ](../../antt/mathlib/README.md) AnTT сан болж: 230,000 гаруй теорем орчуулж шалгасан.
- Levent Alpöge Claude-тай гаргасан баталгаан дээр үндэслэсэн [Ерөнхийлсөн Риманы таамаглалын одоо байгаа Lean баталгаа](../../antt/mathlib/README.md)-г 1.4 GB AnTT proof term болгон орчуулж шалгасан. Таны Rattle програмыг верификацладаг тэр л checker судалгааны математик хүртэл өргөжинө. Энэ баталгаа шүүмжлэгдээгүйг анхаар.

### x86 процессорын формал модель

- [Linux модель дээр ачаалагдана](../../x86-model/x86-examples/README.md), reset-ээс дөрвөн процессор дээрх shell хүртэл. Виртуал машин дотор хоёр дахь Linux ч ачаалж чадна. Модель ажиллах боломжтой (Lean-д), бодит цөм ажиллуулахад хангалттай бүрэн.
- GCC, Python, JIT-тэй Java, nginx, Doom зэрэг [бүрэн user-space апп](../../x86-model/x86-examples/README.md) ажиллана. Lean хүртэл модель дээр ажиллаж, тэнд ажиллахдаа моделийн өөрийнх нь тухай баталгааг шалгадаг.
- Rattle хувилбарын адил [Lean дахь жижиг илэрхийллийн хэлний верификацлагдсан хөрвүүлэгч](../../x86-model/x86-demo/README.md) програмыг моделийн эсрэг хэрхэн батлахыг харуулна.

## Эхлэх

- Rattle програм бичихийн тулд [хөрвүүлэгчийг бүтээж](../../rattle/README.md#building-from-source), [гарын авлага](../../rattle/docs/GUIDE.md)-ыг унш.
- AnTT сурахын тулд [primer](../../antt/docs/primer.md)-ийг унш.
- AI модельтой ажиллахдаа түүнд [skills](../../skills) өг. Тэдгээр Agent Skills форматыг дагадаг тул хэрэгслийнхээ skills хавтас руу хуулж болно.
- Binary-г x86 процессорын модель дээр ажиллуулахдаа [бүтээх заавар](../../x86-model/README.md#building)-ыг дагаж, [демо апп](../../x86-model/x86-examples/README.md)-уудыг үз.

## Аюулгүй байдлын тэмдэглэл

[Аюулын модель](../../rattle/docs/THREAT_MODEL.md) итгэмжлэгдсэн суурийг тоочиж, мэдэгдэх цоорхойг жагсаана. [AnTT README](../../antt/README.md#trusted-base) proof checker-ийн итгэмжлэгдсэн суурийг тайлбарлана.

- AnTT, Rattle аль аль нь мэдэгдэх цоорхойтой, магадгүй өөр ч бий. Аль алийг нь production-д бүү ашигла.
- Rattle toolchain-ийг bootstrap хийх нь одоо верификацлагдаагүй AnTT-ээс, тэр нь Rust toolchain-ээс хамаарна. `rattle` executable AnTT, musl-ийг статикаар холбодог тул Rattle хөрвүүлэгчийн теоремууд түүнд хатуу утгаараа шилжихгүй.
- Манай баталгаа x86, Linux модель дээр төгсөх бөгөөд бодиттой тохирох нь батлагдаагүй, зөвхөн тестлэгдсэн. Орчны талаар таамаг гаргаж, ажиллах үед юу ч шалгадаггүй. Жишээ нь процессор, цөм bug-гүй, debugger холбогдоогүй, хэн ч (програм өөрөө ч) `/proc`-оор санах ойд нь бичихгүй гэж үзнэ. [Аюулын моделийн хураангуй](../../rattle/docs/THREAT_MODEL.md#the-machine), [Linux](../../x86-model/x86-user/docs/CLAIM.md), [процессор](../../x86-model/x86/docs/CLAIM.md)-ын таамгийн бүрэн жагсаалтыг үз.
- Шалгалт дайсагнасан build файл, хуурамч кэшээс хамгаалахгүй. AnTT эсвэл Bazel кэшийг итгэдэггүй хүн, job-той бүү хуваалц.
- Rattle баталгаагүй бүтээсэн програмд ямар ч баталгаа өгөхгүй.
- `tools`, `tests` хавтсын скрипт зөвхөн итгэмжлэгдсэн оролтод зориулагдсан.

## Нээлттэй асуултууд

- **Эффект**: гэрээ функц ямар системийн дуудлага хийж, panic хийх эсвэл дуусахгүй байж болохыг хэлж чадах ч мэдэгдэл бүр өөрийн механизмтай. Surface хэлэнд effect системээр нэгтгэж болох уу?
- **Гэрээний уншигдах чадвар**: AnTT мэдэхгүй уншигчдад гэрээг яаж ойлгомжтой болгох вэ? Формал аргыг нэвтрүүлэхэд "амжилтын нүх"-ийг яаж зохиох вэ?
- **Stack, heap overflow-той abort-freedom батлах**: Rattle семантик overflow-г загварчилдаг ч одоогоор хасах механизмгүй. Нөөцийн хязгаар гэрээнд хэрхэн гарч, оновчлогч backend-д хэрхэн дамжих вэ?
- **Liveness, constant time батлах**: дуусахыг баталж чадах ч liveness эсвэл timing, side channel-тэй холбоотой аюулгүй шинжийг харуулж чаддаггүй.
- **FFI батлах**: C руу дуудлага зарласан гэрээгээ аксиом болгон авч, гарсан executable-ийг ямар ч теорем хамрахгүй. Хэл хоорондын теоремыг холбох амар арга бий юу?
- **Цөм хөгжүүлэхэд Rattle**: Rattle өндөр баталгаатай цөм хөгжүүлэхэд маш тохиромжтой ч freestanding бай, тоног төхөөрөмжийн модель, calling convention-д тохирохгүй assembly stub хэрэгтэй.
- **Илүү олон бай**: сангийн crate олон архитектур, ОС дээр хэрхэн батлагдах ёстой вэ? Одоо зөвхөн glibc-гүй x86-64 Linux-ийг дэмжинэ.
- **Верификацийг өргөжүүлэх**: Rattle одоо нэг userspace Linux процессыг верификацладаг. Том тархсан системийн теорем хүртэл хэрхэн өргөжих вэ?
- **Аажмаар нэвтрүүлэх**: Rattle-ийг одоо байгаа Rust crate граф, мөн JavaScript, JVM, .NET зэрэг экосистемд хэрхэн амар нэвтрүүлэх вэ?
- **Toolchain, багцын удирдлага**: Rattle одоо Bazel удирддаг monorepo маягийн бүтэц гэж үздэг бөгөөд багцын registry өгдөггүй.

## Талархал

Rattle програмчлалын хэлний хамтын нийгэмлэгийн хэдэн арван жилийн ажилд тулгуурладаг. Хамгийн их өртэй нь:

- **Rust**: Rattle-ийн синтакс, төрлийн систем, MIR, standard library бүгд Rust-ийг, borrow checker маань Polonius-ийг дагана. Pinning дизайн withoutboats-ийн бичлэг, ялангуяа Pinned Places (withoutboats, 2024)-оос гаралтай.
- **RustBelt ба залгамжлагчид**: манай програмын логик Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) ба үргэлжлэл (Gäher et al., OOPSLA 2026), мөн Nola (Matsushita et al., PLDI 2025) дээр бүтсэн.
- **Семантик**: MIR семантик MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023), VIP (Lepigre et al., POPL 2022)-д тулгуурлана.
- **Дуусах ба deadlock-гүй байдал**: бид Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015), Ghost Signals (Reinhard et al., CAV 2021)-ийг дагана.
- **Верификацлагдсан хөрвүүлэлт**: backend баталгаа CompCert (Leroy, CACM 2009), Concurrent CompCert (Cuellar et al., Princeton TR 2020)-ийн өгүүлэл, мөн Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022)-ийг дагана.
- **Хөрвүүлэгч ба runtime**: generics хандлагыг Swift-ээс, олон оновчлолыг LLVM-ээс, data-oriented дизайныг Zig-ээс, allocator дизайныг Mimalloc (Leijen et al., APLAS 2019)-оос авсан.
- **Төрлийн онол**: AnTT higher inductive type (Cavallo et al., POPL 2019)-тай Cartesian cubical type theory (Angiuli et al., MSCS 2021)-г хэрэгжүүлнэ. cooltt, redtt, Agda, András Kovács-ийн cctt, smalltt-д тулгуурлаж, сангууд нь Lean, Mathlib-ийг дагана.
- **Процессор, санах ойн загварчлал**: x86 процессорыг тайлбарладаг стандарт детерминист бус үйлдлийн семантикийг хэрэгжүүлнэ. Зааврын семантик Intel, AMD гарын авлага болон Stratified Synthesis (Heule et al., PLDI 2016) маягийн ажиглагдсан туршилтын өгөгдлөөс нийлэгжүүлэлтэд суурилна. x86-TSO санах ойн модель (Sewell et al., CACM 2010)-ийг хэрэгжүүлнэ.

Бүрэн жагсаалтыг [Rattle-тэй холбоотой ажил](../../rattle/RELATED_WORK.md), [AnTT лавлагаа](../../antt/docs/sources.md), [notice](../../NOTICE)-ээс үз.

## Баярлалаа

Open Rattle-ийг дэмжсэн [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai), [Latchkey](https://latchkey.dev)-д баярлалаа.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Лиценз

Copyright 2026 Anthropic PBC

Хавтас дахь `NOTICE` эсвэл лицензийн файл өөрөөр заагаагүй бол код [Apache License 2.0](../../LICENSE)-ийн дагуу. [`NOTICE`](../../NOTICE) бусдын ажлын мэдэгдлийг жагсаана.
