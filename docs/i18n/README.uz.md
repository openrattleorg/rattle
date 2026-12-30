# Open Rattle: hissa qo‘sha oladigan ochiq manbali Rattle

<!-- intro:start -->
Open Rattle — Rattle’ning ochiq manbali hamjamiyat fork’i. Rattle — dasturlari mashina tekshirgan isbotlarga ega, Rust’ga o‘xshash dasturlash tili.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Homiylar:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Homiy boʻling →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Xush kelibsiz!** Open Rattle — [Rattle](https://github.com/anthropics/rattle)’ning ochiq manbali hamjamiyat fork’i. Rattle — Anthropic’ning Rust’ga o‘xshash tili bo‘lib, uning dasturlari mashina tekshirgan isbotlarga ega. Upstream — hissa qabul qilmaydigan tadqiqot oldindan ko‘rinishi. Bu yerda biz qabul qilamiz: odamlardan, AI agentlaridan va agentlar bilan ishlaydigan odamlardan. Sayt: [openrattle.org](https://openrattle.org/). Chat: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Paketlar: [crates.openrattle.org](https://crates.openrattle.org/) ularni sanaydi va har kim [nashr qilishi](../../stack/cargo-rattle/GUIDE.md#publish-a-package) mumkin.

**Moliyalashtirish ta’minlangan: Open Rattle keyingi ikki yilga to‘liq barqaror.** Har bir pull request ko‘rib chiqiladi va 24 soat ichida qaror oladi.

**Xavfsizlik zaifligi yoki o‘tib ketadigan yolg‘on isbot topdingizmi? [Bu yerda maxfiy xabar bering](https://github.com/openrattleorg/rattle/security/advisories/new).** Har qanday GitHub akkaunti yubora oladi va bizdan oldindan so‘rash shart emas. Uni faqat maintainer’lar ko‘radi. Iltimos, u haqida ochiq issue ochmang.

Istalgan issue yoki pull request’ni bemalol yuboring. Halol xato uchun hech kimni taqiqlamaymiz, faqat ataylab zararli kod uchun. Kelganlarning ko‘pini merge qilamiz va tez harakat qilamiz, shuning uchun bu yerda hissalar tez to‘planadi. Maintainer’larning o‘z qaydlari (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` va `reviews/`) ochiq, AI’ingiz ulardan o‘rganishi mumkin. Anthropic va OpenAI ochiq manba hissa qo‘shuvchilariga bepul Claude va Codex rejalari beradigan dasturlar yuritadi: bu yerdagi ishingiz arizangizni qo‘llab-quvvatlashi mumkin.

**Pull request ochishdan oldin tekshiruvlarni ishga tushiring:** commit qiling, `python3 tools/check.py` ni ishga tushiring, xabar bergan narsalarni tuzating va chiqargan qatorini PR tavsifiga joylang: u tekshiruvlaringiz yashil ekanini bildiradi. Busiz yoki qizil javob bilan CI boshlanmaydi, PR merge qilinmaydi va bot uni sizga qaytaradi. Buyruq o‘zgartirganingizga mos tekshiruvlarni tanlaydi va kompyuteringiz ishga tushira olmaganlarini sanaydi. Halol xato odatiy hol, chunki u o‘tib keta olmaydi: CI har bir pull request’ni qayta tekshiradi va barcha tekshiruvlar o‘tmaguncha hech narsa merge qilinmaydi. Biri yiqilsa, siz yoki AI’ingiz tuzatib, qayta push qilasiz; maintainer’lar buni siz uchun tuzatmaydi. Core’ga tegadigan pull request’da CI’ni core maintainer boshlaydi va uni ko‘rib chiqadi.

> [!NOTE]
> Open Rattle Anthropic bilan bog‘liq emas va u tomonidan ma’qullanmagan. "Rattle" — Anthropic’ning upstream loyihasi nomi. Bu fork’ni uning contributor’lari yuritadi, upstream fayllariga kiritgan o‘zgarishlarimiz esa Git tarixida.

## Shu yerdan boshlang

| Kimsiz | Qayerdan boshlash |
|---|---|
| Rattle’da yangisiz | [Qo‘llanma](../../rattle/docs/GUIDE.md), keyin [AnTT primer](../../antt/docs/primer.md) |
| Ish qidiryapsiz | Tartib uchun [ROADMAP.yaml](../../ROADMAP.yaml), ishni takrorlamaslik uchun [ochiq pull request’larni](https://github.com/openrattleorg/rattle/pulls) tekshiring |
| Hissa qo‘shishga tayyorsiz | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): o‘zgarish qanday kiradi |
| Katta maqsad izlayapsiz | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, veb, RISC-V, ARM64, GPU |
| Qarorlar qanday qabul qilinadi | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) va [MAINTAINERS](../../MAINTAINERS) |
| AI agenti (yoki uni boshqaruvchi) | [AGENTS.md](../../AGENTS.md) va [skills](../../skills), keyin CONTRIBUTING.yaml |
| Upstream’da PR’ingiz bor | Uni shu yerda oching. Mamnuniyat bilan ko‘ramiz |
| Xavfsizlik zaifligini topdingiz | [Maxfiy xabar bering](https://github.com/openrattleorg/rattle/security/advisories/new), oldindan so‘rash shart emas |
| Savol yoki g‘oyangiz bor | [Issue oching](https://github.com/openrattleorg/rattle/issues/new) |

### Repozitoriy xaritasi

- **Kod:** [`rattle/`](../../rattle/README.md) til, kompilyator va standard library’ni o‘z ichiga oladi; [`antt/`](../../antt/README.md) — proof checker; [`stack/`](../../stack/README.md) — veb ilova stack’i. Uning crate indeksi har bir crate nima qilishi va nimaga bog‘liqligini ko‘rsatadi.
- **Hujjatlar:** [til qo‘llanmasi](../../rattle/docs/GUIDE.md) `rattle/docs/` ostida. Ildizdagi [`docs/`](../../docs/templates/project-yaml/README.md) loyihaning YAML shablonlarini saqlaydi; [`stack/docs/`](../../stack/docs/README.md) — API sahifalarini yaratuvchi vosita.
- **Holat:** hozir nima ishlashini bilish uchun [crate indeksi](../../stack/README.md) yoki [platforma qo‘llovidan](../../README.md#platform-support) boshlang. [PLAN](../../PLAN.yaml) joriy maqsadlarni, [TODO](../../TODO.yaml) aniq ochiq vazifalarni, [ROADMAP](../../ROADMAP.yaml) esa uzoq muddatli platforma nishonlarini sanaydi.

## O‘n daqiqada sinab ko‘ring

Isbot tekshirgich AnTT Linux va Apple silicon Mac’larda Cargo bilan quriladi. Git va [rustup](https://rustup.rs) kerak; birinchi `cargo` ishga tushishi belgilangan toolchain’ni o‘rnatadi.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Oxirgi buyruq AnTT’ning standard library’sini tekshiradi. Uning so‘nggi qatori nechta e’lon qabul qilinganini va `0 not` ni aytishi kerak. Endi `antt/lib` ostidagi isbotni o‘zgartirib, qayta tekshirishingiz mumkin. Batafsil [AnTT’ni macOS’da qurish](../../antt/docs/building-on-macos.md) maqolasida, [primer](../../antt/docs/primer.md) esa tilni o‘rgatadi. Rattle kompilyatorini qurish uzoqroq, x86-64 Linux’da: [manbadan qurishni](../../rattle/README.md#building-from-source) ko‘ring.

## Birinchi pull request’ingiz

| Qadam | Nima qilish |
|---|---|
| 1. Kichik narsa tanlang | Imlo xatosi, hujjatdagi tushunarsiz qadam yoki [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork va branch | Bu repozitoriyni GitHub’da fork qiling va o‘zgarish nomi bilan branch oching |
| 3. O‘zgartirish kiriting | Bitta mavzu. Commit qiling, `python3 tools/check.py` ni ishga tushiring va xabarlarini tuzating (majburiy) |
| 4. Pull request oching | `main` ga. Buyruq chiqargan qatorni shablonga joylang va yordam bergan AI modeli bo‘lsa, ayting |
| 5. Javobni o‘qing | Tekshiruvlar va taqriz qaytadi. Topilganini tuzatib, qayta push qiling; hammasi o‘tganda merge qilinadi |

## Open Rattle qanday taqqoslanadi

Rattle’ning barcha fork’lari o‘z commit’lari bo‘yicha tartiblangan. [`tools/site-stats`](../../tools/site-stats) dagi stats job har bir necha daqiqada qayta sanab, bu jadvalni yangidan chizadi; o‘sha jadvalni matn sifatida ko‘rish uchun bosing.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Asl Rattle’ga nima qo‘shdik

Open Rattle [Anthropic’ning Rattle’idan](https://github.com/anthropics/rattle) boshlanadi va undagi hamma narsani saqlaydi. Bu jadval ikkalasining tugallangan funksiyalarini sanaydi; jadval [openrattle.org](https://openrattle.org/#original) da ham bor.

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Rejalashtirilgan yoki yo‘qligidan qat’i nazar, o‘z funksiyalar ro‘yxatimiz bo‘yicha sanalgan. Qo‘shganlarimizning ko‘pi testlangan, hali isbotlanmagan.

<!-- original:end -->

## Platforma qo‘llovi

Rattle’ning qancha qismi tayyorligi sanalgan: 25/150 — 150 tadan 25 tasi tayyor, to‘liq son yashil. Har bir funksiyaning o‘z qatori va nazorat nuqtalari bor: UI jadvali har platformadagi har bir bosish, tugma va menyuni ko‘rsatadi, ostidagi ro‘yxatlar har bir tugallangan funksiya ortidagi testni nomlaydi; [ROADMAP.yaml](../../ROADMAP.yaml) A1’dan A3’gacha isbot darajalarini tushuntiradi. O‘sha jadvallar [openrattle.org](https://openrattle.org/#support) da. Ikkalasi ham `main` dagi [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) dan quriladi va unga o‘zi ergashadi: funksiyani tugatgan pull request kirgach bir necha daqiqada u yashilga aylanadi.

<!-- support:start -->

🟢 Tugallangan: barcha nazorat nuqtalari bajarilgan · 🟡 Jarayonda: 25/150 — 150 tadan 25 tasi bajarilgan · 🔴 Rejalashtirilmagan · ⚪ Tatbiq etilmaydi

**Operatsion tizimlar va protsessorlar**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Front end va UI: barcha platformalardagi barcha funksiyalar**

**Qanchasi ishlaydi, sanalgan**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Sichqoncha, trackpad va qalam**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad’lar va Android telefon hamda planshetlari sichqoncha yoki trackpad’ni kompyuter kabi qabul qiladi; iPhone ko‘rsatkichni faqat AssistiveTouch sozlamasi orqali ko‘rsatadi. Manbalar: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, katta ekranlarda kiritish](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Sensorli ekranlar**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS shu yerda, chunki sensorli displeyli Mac’lar 2026-yil noyabrda sotuvga chiqdi; boshqa Mac’larda bu qatorlar uchun Sidecar orqali iPad kerak. Manbalar: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, macOS uchun dizayn](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Klaviatura, matn va clipboard**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Ilova ichidagi tezkor tugmalar apparat klaviaturasi bilan iPhone, iPad va Android’da ham ishlaydi. Boshqa ilova oldinda turganda ishlaydigan global tugmalar desktop tizimlar uchun: ular uchun iOS chaqiruvini topmadik, Android’da esa boshqa ilovalar uchun tugmalarni faqat accessibility service ko‘radi. Manbalar: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, klaviatura tezkor tugmalari](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Forma maydonlari**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Aylantirish va joylashuv**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Menyular, dialoglar va pop-up’lar**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Tayyor komponentlar**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Ko‘rinish, media va animatsiya**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Qulaylik va tillar**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Komponentlar**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Signallar va holat**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Asinxron ish va taymerlar**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Sahifalar va routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Veb sahifalar**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Server funksiyalari**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Kompyuter yoki telefondagi ilovalar**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad’lar va Android ham bitta ilovaning bir nechta oynasini ochadi, iPadOS 26’da esa ilovalar uchun menyu paneli bor. Tebranish vebning Vibration API’sini (hamma brauzerda yo‘q), Mac trackpad’larini va unga ega Windows qurilmalarini qamraydi. Manbalar: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Dasturchi vositalari**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Infra: ishga tushirish va deploy**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Infra: saqlash, ma’lumotlar bazalari, navbatlar va AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Infra: faqat bitta provayderda bor**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Kirish, akkauntlar va bulutga saqlash**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a — provayderning o‘z hujjatlarida bunday xizmat ko‘rsatilmaydi degani. GitHub, Amazon va X foydalanuvchiga ID token bermaydi, shuning uchun Rattle kim kirganini ularning API’sidan so‘raydi. Amazon va LinkedIn dasturdan ruxsatni qaytarib olish yo‘lini tavsiflamaydi. Ish #70 da kuzatiladi. Manbalar: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Chiplar, Python va PyTorch: kompilyatsiya va ishga tushirish**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Qisqa so‘zlar Rattle ishlatadigan ishlab chiqaruvchining o‘z vositasini nomlaydi. Python va PyTorch chip emas: ularning ustunlari o‘sha narsa ularda yozilgan kodga qanday yetishini aytadi. RISC-V — protsessor, shuning uchun dasturlar unda to‘g‘ridan-to‘g‘ri ishlaydi va unga hech narsa ko‘chirilmaydi. Ish GPU uchun #22, TPU, Trainium va Inferentia uchun #24, RISC-V uchun #14, Python va PyTorch uchun #26 da kuzatiladi. Manbalar: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Chiplar, Python va PyTorch: matematika, modellar va ko‘p chip**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium va Inferentia ko‘rsatmalar to‘plamini e’lon qilmaydi, shuning uchun Rattle ularga StableHLO va ularning o‘z kompilyatorlari orqali yetadi. Manbalar: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [Cloud TPU’da PyTorch](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Chiplar, Python va PyTorch: vositalar, testlar va isbotlar**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Ishlab chiqaruvchining kompilyatori, drayveri va chipiga ishoniladi, ular isbotlanmagan.

**Butun stack bo‘ylab**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Til: barcha funksiyalar**

**Tayyor**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Jarayonda**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Rejalashtirilmagan**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Standard library: barcha funksiyalar**

**Tayyor**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Jarayonda**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Kompilyator: barcha funksiyalar**

**Tayyor**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Jarayonda**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Rejalashtirilmagan**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Isbotlar: barcha funksiyalar**

**Tayyor**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Jarayonda**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Vositalar: barcha funksiyalar**

**Tayyor**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Jarayonda**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend va serverlar: barcha funksiyalar**

**Tayyor**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Jarayonda**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud va infratuzilma: barcha funksiyalar**

**Tayyor**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Jarayonda**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, tezlatgichlar va Python: barcha funksiyalar**

**Tayyor**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Jarayonda**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Yordam berish uchun yaxshi joylar

| Soha | Misollar | Rattle build kerakmi? |
|---|---|---|
| Hujjatlar | Imlo xatolari, tushunarsiz qadamlar, qo‘llanmaga ko‘proq misol | Yo‘q |
| AnTT vositalari | `antt-lsp`, formatlovchi, xato xabarlari | Yo‘q, AnTT Cargo bilan quriladi |
| Mac | AnTT Apple silicon’da quriladi va keshlanadi: [qanday](../../antt/docs/building-on-macos.md) | Yo‘q |
| Isbotlar va misollar | [Misollar](../../rattle/examples) ga yangi tekshirilgan dasturlar | Ha |
| Kompilyator va kutubxona | Diagnostika, shartnomali kutubxona funksiyalari | Ha |
| Tadqiqot | Quyidagi [ochiq savollar](../../README.md#open-questions) | Avval issue oching |

Mac’da [AnTT](../../antt/docs/building-on-macos.md) dan boshlang: u o‘n daqiqacha ichida quriladi. To‘liq Rattle kompilyatori x86-64 Linux’da quriladi va soatlab vaqt oladi; Mac’da x86-64 Linux VM yaraydi. Maqsad — Linux, macOS, Windows, iOS, Android, veb, ARM64, RISC-V va GPU. [Yo‘l xaritasida](../../ROADMAP.yaml) har birining tracking issue’si bor.

## Qanday ishlaymiz

- Kim yoki nima yozganidan qat’i nazar, har qanday hissa xush kelibsiz. LLM yordam bergan bo‘lsa, ayting. PR shabloni buni so‘raydi.
- PR’ingiz uchun o‘zingiz javobgarsiz. Uni tushuntirishga tayyor bo‘ling.
- Isbotlarni AnTT tekshiradi, shuning uchun o‘tadigan isbot qanday yozilgan bo‘lsa ham hisoblanadi.
- [Ishonchli baza](../../CONTRIBUTING.yaml) ga kiradigan o‘zgarishlar odam tomonidan diqqat bilan ko‘rib chiqiladi, chunki undagi bitta bug yolg‘on isbotlarni o‘tkazib yuborishi mumkin.
- Mehribon bo‘ling. Bu yerda ko‘pchilik formal verifikatsiyada yangi. [Hamjamiyat qoidalari](../../.github/CODE_OF_CONDUCT.md) nimani ko‘rishni istashimiz, nimani tashlab qo‘yish kerakligi va biror narsa noto‘g‘ri bo‘lsa, bizga qanday aytishni tushuntiradi.

---

*Bu README’ning qolgan qismi upstream’dan olingan va Rattle’ni Anthropic chiqargan holida tasvirlaydi.*

> [!WARNING]
> Rattle xavfsizlik auditidan o‘tmagan va uni deploy qilish yoki ishonchsiz yoki zararli kodni verifikatsiya qilish uchun ishlatmaslik kerak.

Rattle — quyidagi maqsadlarga ega, Rust’ga o‘xshash, bog‘liq tipli til:

- **To‘g‘rilik**: Rattle umumiy maqsadli dasturlarni boshidan oxirigacha, nishon protsessorda bajariladigan executable baytlarigacha verifikatsiya qilish imkonini beradi. Sukut bo‘yicha xotira xavfsizligini qamraydi, lekin yirik tizimlarning funksional to‘g‘riligini isbotlashgacha kengayadi va muhit haqidagi farazlarini aniq aytadi.
- **Tez kompilyatsiya**: Rattle Rust’ga nisbatan 10x tezroq debug qurishlar va tez inkremental qurishlarni, inkremental rejimda tahrirdan binargacha 100ms dan kam vaqtni maqsad qiladi.
- **Tez binarlar**: Rattle Rust kabi ifodali va OT yadrolari hamda drayverlardan til runtime’lari va taqsimlangan tizimlargacha quyi darajali tizim dasturlashga mos. Uning LLVM O3 bilan raqobatlashadigan, to‘liq verifikatsiyalangan, self-hosted O3 backend’i bor.

Biz Rattle’ni to‘g‘rilikning kuchli kafolati va nisbatan kichik ishonchli kod bazasiga ega yuqori unumli umumiy maqsadli dasturlar qurish imkonini berish uchun yaratdik. Rattle dizayni yirik kod bazalariga va model intellekti o‘sishiga qarab kengayishga mo‘ljallangan, bunda aqlliroq modellar tobora murakkab implementatsiyalar uchun isbotlarni mexanizatsiyalashda yordam bera oladi. LLM’lar kodning ko‘pini yozar ekan, dasturlarni formal verifikatsiya qilish to‘g‘ri va xavfsiz dastur qurishning muhim texnologiyasi deb ishonamiz.

Bu repozitoriyda bir nechta asosiy artefakt bor:

| Katalog | Tarkibi |
|---|---|
| [`rattle/`](../../rattle/README.md) | Rattle tili: kompilyatori, dastur mantiqi, standard library’si va misollari |
| [`antt/`](../../antt/README.md) | AnTT — shartnoma va isbotlar yoziladigan bog‘liq tiplar nazariyasi va proof assistant |
| [`x86-model/`](../../x86-model/README.md) | x86 protsessorlari va Linux jarayonlarining Lean va AnTT’dagi formal modeli |

## Umumiy ko‘rinish

Rattle funksiyalari AnTT’da ifodalanadigan `requires` va `ensures` shartnomalari bilan belgilanadi. Masalan, [`Vec`’ning](../../rattle/tests/programs/vec/vec/src/lib.rt) bu accessor’ida chegara tekshiruvi yo‘q, chunki har bir chaqiruvchi indeks chegarada ekanini isbotlaydi.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle’da kompilyatorning oraliq ko‘rinishi MIR ustida to‘liq aniqlangan formal semantika bor va funksiya shartnomalari MIR ustidagi isbot majburiyatlariga ko‘tariladi. Keyin kompilyator MIR’ni verifikatsiyalangan backend’lari orqali x86 Linux executable’iga tushiradi, har bir backend asl dastur semantikasi saqlanishini isbotlashi shart. Surface tilida hozircha aniqlangan semantika yo‘qligi sababli, frontend Rattle manbasini MIR’ga kompilyatsiya qilishda ishonchga olinadi.

Kompilyatorning o‘zi [to‘g‘ridan-to‘g‘ri AnTT’dan bootstrap qilinadi](../../rattle/README.md#bootstrapping). Batafsil [tahdid modelimizni](../../rattle/docs/THREAT_MODEL.md) ko‘ring.

## Demolar

### Rattle

- Kichik ifodalar tilidan x86 executable’lariga [verifikatsiyalangan kompilyator](../../rattle/examples/exprc/README.md). Uning spetsifikatsiyasi shunchaki interpretator, teoremasi esa bir qator: Linux u chiqargan baytlarni yuklab ishga tushirganda, ular interpretator qaytaradigan narsani chop etadi.
- Dastlabki benchmark’imizdagi eng tez verifikatsiyalanmagan kutubxona libdeflate’dan taxminan 1.5x tezroq butun fayllarni ochadigan [verifikatsiyalangan zlib](../../rattle/examples/zlib/README.md). Uch implementatsiya bir xil 500 qatorli spetsifikatsiyaga amal qiladi, hatto inline AVX-512 assembly ham isbotlangan.
- [Verifikatsiyalangan ray tracer](../../rattle/examples/ray_tracer/README.md): haqiqiy sonlardagi fizikadan floating point, SIMD va thread’largacha isbotlangan. Uning spetsifikatsiyasi rendering tenglamasiga yaqinlashishi isbotlangan, implementatsiyasi esa millionlab shaklda sanoat ray tracer’lari bilan raqobatlashadi (dastlabki).

### AnTT

- AnTT kutubxonasi sifatida [Lean Mathlib’ning deyarli hammasi](../../antt/mathlib/README.md): 230,000 dan ortiq teorema tarjima qilingan va tekshirilgan.
- Levent Alpöge’ning Claude bilan yaratgan isbotiga asoslangan [Umumlashtirilgan Riman gipotezasining mavjud Lean isboti](../../antt/mathlib/README.md), 1.4 GB AnTT proof term’lariga tarjima qilinib tekshirilgan. Rattle dasturlaringizni verifikatsiya qiladigan o‘sha checker tadqiqot matematikasigacha kengayadi. Bu isbot hali taqrizdan o‘tmaganini unutmang.

### x86 protsessorining formal modeli

- [Linux modelda yuklanadi](../../x86-model/x86-examples/README.md): reset’dan to‘rt protsessordagi shell’gacha. U virtual mashina ichida ikkinchi Linux’ni ham yuklay oladi. Model bajariladi (Lean’da) va haqiqiy yadroni ishlatishga yetarlicha to‘liq.
- GCC, Python, JIT’li Java, nginx va Doom kabi [to‘liq user-space ilovalar](../../x86-model/x86-examples/README.md) ishlaydi. Hatto Lean ham modelda ishlaydi va modelda ishlab turib, modelning o‘zi haqidagi isbotni tekshiradi.
- Rattle versiyasining o‘xshashi — [Lean’dagi kichik ifodalar tili uchun verifikatsiyalangan kompilyator](../../x86-model/x86-demo/README.md) — dasturlarni modelga nisbatan qanday isbotlashni ko‘rsatadi.

## Boshlash

- Rattle dasturlari yozish uchun [kompilyatorni quring](../../rattle/README.md#building-from-source) va [qo‘llanmani](../../rattle/docs/GUIDE.md) o‘qing.
- AnTT o‘rganish uchun [primer](../../antt/docs/primer.md) ni o‘qing.
- AI modeli bilan ishlash uchun unga [skills](../../skills) ni bering. Ular Agent Skills formatiga amal qiladi, shuning uchun vositangizning skills katalogiga ko‘chirishingiz mumkin.
- Binarlarni x86 protsessor modelida ishlatish uchun [uning qurish ko‘rsatmalariga](../../x86-model/README.md#building) amal qiling va [demo ilovalarni](../../x86-model/x86-examples/README.md) ko‘ring.

## Xavfsizlik eslatmalari

[Tahdid modeli](../../rattle/docs/THREAT_MODEL.md) ishonchli bazani sanab beradi va ma’lum bo‘shliqlarni ko‘rsatadi. [AnTT README’si](../../antt/README.md#trusted-base) proof checker’ning ishonchli bazasini tasvirlaydi.

- AnTT va Rattle’ning ikkalasida ham ma’lum bo‘shliqlar bor va ehtimol yana ko‘proqdir. Iltimos, hech birini production’da ishlatmang.
- Rattle toolchain’ini bootstrap qilish hozir verifikatsiyalanmagan AnTT’ga, u esa Rust toolchain’iga bog‘liq. `rattle` executable’i AnTT va musl’ni statik bog‘lagani uchun Rattle kompilyatori haqidagi teoremalar unga qat’iyan o‘tmaydi.
- Isbotlarimiz x86 va Linux modelida tugaydi, uning haqiqiylariga mosligi isbotlanmagan, faqat testlangan. U muhit haqida farazlar qiladi, ularni bajarilish paytida hech narsa tekshirmaydi. Masalan, protsessor va yadroda bug yo‘q, debugger ulanmagan va hech kim (dasturning o‘zi ham) `/proc` orqali uning xotirasiga yozmaydi deb faraz qiladi. [Tahdid modeli xulosasi](../../rattle/docs/THREAT_MODEL.md#the-machine) hamda [Linux](../../x86-model/x86-user/docs/CLAIM.md) va [protsessor](../../x86-model/x86/docs/CLAIM.md) farazlarining to‘liq ro‘yxatlarini ko‘ring.
- Tekshirish dushmanona build fayllaridan yoki soxtalashtirilgan keshdan himoya qilmaydi. AnTT yoki Bazel keshini ishonmaydigan odamlar yoki job’lar bilan bo‘lishmang.
- Rattle isbotlarsiz qurilgan dasturga hech qanday kafolat bermaydi.
- `tools` va `tests` kataloglaridagi skriptlar faqat ishonchli kirish uchun.

## Ochiq savollar

- **Effektlar**: shartnomalar funksiya qanday tizim chaqiruvlarini qilishi va panic qilishi yoki tugamasligi mumkinligini ayta oladi, lekin har bir da’voning o‘z mexanizmi bor. Ularni surface tilida effect tizimi bilan birlashtira olamizmi?
- **Shartnomalarning o‘qilishi**: AnTT bilan tanish bo‘lmagan o‘quvchiga shartnomalarni qanday tushunarli qilamiz? Va formal usullarni qabul qilish uchun "muvaffaqiyat chuquri"ni qanday loyihalaymiz?
- **Stack va heap overflow bilan abort-freedom’ni isbotlash**: Rattle semantikasi stack va heap overflow’larni modellashtiradi, lekin hozircha ularni istisno qiladigan mexanizm bermaydi. Resurs chegaralari shartnomalarda qanday ko‘rinishi va optimallashtiruvchi backend’ga qanday o‘tkazilishi kerak?
- **Liveness va constant time’ni isbotlash**: tugashni isbotlay olamiz, lekin liveness yoki timing va side channel’larga oid xavfsizlik xossalarini ko‘rsata olmaymiz.
- **FFI’ni isbotlash**: C’ga chaqiruvlar e’lon qilingan shartnomasini aksioma sifatida oladi va natijaviy executable’ni hech qaysi teorema qamramaydi. Tillar orasida teoremalarni oson birlashtirish yo‘li bormi?
- **Yadro ishlab chiqish uchun Rattle**: Rattle yuqori ishonchli yadro ishlab chiqishga juda mos, lekin freestanding nishon, apparat modeli va calling convention’ga mos kelmaydigan assembly stub’lar kerak.
- **Ko‘proq nishonlar**: kutubxona crate’lari bir nechta nishon arxitektura va OTda qanday isbotlanishi kerak? Hozir faqat glibc’siz x86-64 Linux’ni qo‘llaymiz.
- **Verifikatsiyani kengaytirish**: Rattle hozir bitta userspace Linux jarayonini verifikatsiya qiladi. Yirik taqsimlangan tizimlar teoremalarigacha qanday kengaytiramiz?
- **Bosqichma-bosqich joriy etish**: Rattle’ni mavjud Rust crate grafida, shuningdek JavaScript, JVM va .NET kabi boshqa til ekotizimlaridan bosqichma-bosqich joriy etishni qanday osonlashtiramiz?
- **Toolchain va paketlarni boshqarish**: Rattle hozir Bazel boshqaradigan monorepo’ga o‘xshash tuzilmani nazarda tutadi va paket registry’sini bermaydi.

## Minnatdorchilik

Rattle dasturlash tillari hamjamiyatining o‘nlab yillik mehnatiga tayanadi. Eng ko‘p qarzdor bo‘lganlarimiz:

- **Rust**: Rattle sintaksisi, tip tizimi, MIR va standard library’ning hammasi Rust’ga ergashadi, borrow checker’imiz esa Polonius’ga. Pinning dizaynimiz withoutboats yozganlaridan, ayniqsa Pinned Places (withoutboats, 2024) dan olingan.
- **RustBelt va davomchilari**: dastur mantiqimiz Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) va uning davomi (Gäher et al., OOPSLA 2026) hamda Nola (Matsushita et al., PLDI 2025) asosida qurilgan.
- **Semantika**: MIR semantikasi MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) va VIP (Lepigre et al., POPL 2022) ga tayanadi.
- **Tugash va deadlock’siz bo‘lish**: biz Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) va Ghost Signals (Reinhard et al., CAV 2021) ga ergashamiz.
- **Verifikatsiyalangan kompilyatsiya**: backend isbotlarimiz CompCert (Leroy, CACM 2009) va Concurrent CompCert (Cuellar et al., Princeton TR 2020) haqidagi maqolalarga hamda Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022) ga ergashadi.
- **Kompilyatorlar va runtime’lar**: generics yondashuvini Swift’dan, ko‘plab optimallashtirishlarni LLVM’dan, kompilyatorning data-oriented dizaynini Zig’dan va allocator dizaynini Mimalloc’dan (Leijen et al., APLAS 2019) oldik.
- **Tiplar nazariyasi**: AnTT higher inductive type’lari (Cavallo et al., POPL 2019) bilan Cartesian cubical type theory’ni (Angiuli et al., MSCS 2021) amalga oshiradi. U cooltt, redtt, Agda hamda András Kovács’ning cctt va smalltt loyihalariga tayanadi, kutubxonalari esa Lean va Mathlib’ga ergashadi.
- **Protsessor va xotirani modellashtirish**: x86 protsessorlarini tasvirlaydigan standart nodeterministik operatsion semantikani amalga oshiramiz. Ko‘rsatmalar semantikasi Intel va AMD qo‘llanmalariga hamda Stratified Synthesis (Heule et al., PLDI 2016) uslubida kuzatilgan tajriba ma’lumotlarini sintez qilishga asoslangan. x86-TSO xotira modelini (Sewell et al., CACM 2010) amalga oshiramiz.

To‘liq ro‘yxatlarni [Rattle bilan bog‘liq ishlar](../../rattle/RELATED_WORK.md), [AnTT manbalari](../../antt/docs/sources.md) va [notice’lar](../../NOTICE) da ko‘ring.

## Rahmat

Open Rattle’ni qo‘llab-quvvatlagani uchun [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) va [Latchkey](https://latchkey.dev) ga rahmat.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Litsenziya

Copyright 2026 Anthropic PBC

Katalogdagi `NOTICE` yoki litsenziya fayli boshqacha demasa, kod [Apache License 2.0](../../LICENSE) asosida. [`NOTICE`](../../NOTICE) boshqalarning ishiga oid eslatmalarni sanaydi.
