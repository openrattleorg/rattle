# Open Rattle: töhfə verə biləcəyiniz açıq mənbəli Rattle

<!-- intro:start -->
Open Rattle — proqramlarında maşınla yoxlanan sübutlar olan Rust-a bənzər Rattle proqramlaşdırma dilinin açıq mənbəli icma fork-udur.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Sponsorlar:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Sponsor olun →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Xoş gəlmisiniz!** Open Rattle — [Rattle](https://github.com/anthropics/rattle)-nin açıq mənbəli icma fork-udur; Rattle Anthropic-in Rust-a bənzər dilidir, proqramlarında maşınla yoxlanan sübutlar var. Upstream töhfə qəbul etməyən tədqiqat önbaxışıdır. Burada biz qəbul edirik: insanlardan, AI agentlərindən və agentlərlə işləyən insanlardan. Veb sayt: [openrattle.org](https://openrattle.org/). Söhbət: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Paketlər: [crates.openrattle.org](https://crates.openrattle.org/) onları sadalayır və hər kəs [dərc edə](../../stack/cargo-rattle/GUIDE.md#publish-a-package) bilər.

**Maliyyələşdirmə təmin edilib: Open Rattle növbəti iki il üçün tam stabildir.** Hər pull request-ə baxılır və 24 saat ərzində qərar verilir.

**Təhlükəsizlik boşluğu və ya keçən saxta sübut tapdınız? [Burada məxfi bildirin](https://github.com/openrattleorg/rattle/security/advisories/new).** İstənilən GitHub hesabı göndərə bilər və əvvəlcə bizdən soruşmağa ehtiyac yoxdur. Bunu yalnız maintainer-lər görür. Zəhmət olmasa bunun üçün açıq issue açmayın.

İstənilən issue və ya pull request-i göndərməkdən çəkinməyin. Vicdanlı səhvə görə heç kimi bloklamırıq, yalnız qəsdən zərərli koda görə. Gələnlərin çoxunu merge edirik və sürətlə irəliləyirik, ona görə burada töhfələr tez artır. Maintainer-lərin öz qeydləri (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` və `reviews/`) açıqdır, ona görə AI-niz onlardan öyrənə bilər. Anthropic və OpenAI-nin açıq mənbə töhfəçilərinə pulsuz Claude və Codex planları verən proqramları var: buradakı işiniz müraciətinizi dəstəkləyə bilər.

**Pull request açmazdan əvvəl yoxlamaları işə salın:** commit edin, `python3 tools/check.py` işə salın, bildirdiyini düzəldin və çap etdiyi sətri PR təsvirinə yapışdırın: o, yoxlamalarınızın yaşıl olduğunu təsdiqləyir. Onsuz və ya qırmızı cavabla CI işə düşməyəcək, PR merge oluna bilməz və bot onu sizə qaytaracaq. Komanda dəyişikliyiniz üçün yoxlamaları seçir və maşınınızın işə sala bilmədiklərini sadalayır. Vicdanlı səhv normaldır, çünki ötüb keçməyəcək: CI hər pull request-i yenidən yoxlayır və bütün yoxlamalar keçməyincə heç nə merge olunmur. Biri uğursuz olsa, siz və ya AI-niz düzəldib yenidən push edirsiniz; maintainer-lər onu sizin yerinizə düzəltmir. Core-a toxunan pull request üçün core maintainer CI-ni işə salır və onu nəzərdən keçirir.

> [!NOTE]
> Open Rattle Anthropic ilə əlaqəli deyil və onun tərəfindən təsdiqlənməyib. "Rattle" Anthropic-in upstream layihəsinin adıdır. Bu fork-u onun contributor-ları aparır və upstream fayllarında etdiyimiz dəyişikliklər Git tarixçəsindədir.

## Buradan başlayın

| Kimsiniz | Haradan başlamalı |
|---|---|
| Rattle-də yeni | [Bələdçi](../../rattle/docs/GUIDE.md), sonra [AnTT primer](../../antt/docs/primer.md) |
| İş axtarır | [ROADMAP.yaml](../../ROADMAP.yaml) sıra üçün, [açıq pull request-lər](https://github.com/openrattleorg/rattle/pulls) ki, təkrar olmasın |
| Töhfə verməyə hazır | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): dəyişiklik necə daxil olur |
| Böyük hədəf axtarır | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, veb, RISC-V, ARM64, GPU |
| Qərarlar necə verilir | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) və [MAINTAINERS](../../MAINTAINERS) |
| AI agenti (və ya onu idarə edən) | [AGENTS.md](../../AGENTS.md) və [skills](../../skills), sonra CONTRIBUTING.yaml |
| Upstream-də PR-ı olan | Onu burada açın. Sevinclə baxarıq |
| Boşluq tapan | [Məxfi bildirin](https://github.com/openrattleorg/rattle/security/advisories/new), əvvəlcə soruşmağa ehtiyac yoxdur |
| Sualı və ya ideyası olan | [Issue açın](https://github.com/openrattleorg/rattle/issues/new) |

### Repozitoriya xəritəsi

- **Kod:** [`rattle/`](../../rattle/README.md) dil, kompilyator və standard library-ni; [`antt/`](../../antt/README.md) proof checker-i; [`stack/`](../../stack/README.md) veb proqram stack-ini saxlayır. Onun crate indeksi hər crate-in nə etdiyini və nədən asılı olduğunu göstərir.
- **Sənədlər:** [dil bələdçisi](../../rattle/docs/GUIDE.md) `rattle/docs/` içindədir. Kök [`docs/`](../../docs/templates/project-yaml/README.md) layihənin YAML şablonlarını saxlayır; [`stack/docs/`](../../stack/docs/README.md) API səhifələrini yaradan alətdir.
- **Vəziyyət:** hazırda nəyin işlədiyini bilmək üçün [crate indeksi](../../stack/README.md) və ya [platforma dəstəyi](../../README.md#platform-support) ilə başlayın. [PLAN](../../PLAN.yaml) cari hədəfləri, [TODO](../../TODO.yaml) konkret açıq tapşırıqları, [ROADMAP](../../ROADMAP.yaml) isə uzunmüddətli platforma hədəflərini sadalayır.

## On dəqiqəyə sınayın

AnTT sübut yoxlayıcısı Linux və Apple silicon olan Mac-da Cargo ilə qurulur. Git və [rustup](https://rustup.rs) lazımdır; ilk `cargo` işə salınması sabitlənmiş toolchain-i quraşdırır.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Sonuncu əmr AnTT standard library-ni yoxlayır. Onun son sətri neçə deklarasiyanın qəbul edildiyini və `0 not` bildirməlidir. İndi `antt/lib` içində bir sübutu dəyişib yenidən yoxlaya bilərsiniz. Ətraflı [macOS-da AnTT build](../../antt/docs/building-on-macos.md) bölməsindədir, [primer](../../antt/docs/primer.md) isə dili öyrədir. Rattle kompilyatorunu qurmaq daha uzun çəkir, x86-64 Linux-da: bax [mənbədən build](../../rattle/README.md#building-from-source).

## İlk pull request-iniz

| Addım | Nə etməli |
|---|---|
| 1. Kiçik bir şey seçin | Yazı səhvi, sənəddə aydın olmayan addım və ya [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork və branch | Bu repozitoriyanı GitHub-da fork edin və dəyişikliyin adı ilə branch açın |
| 3. Dəyişiklik edin | Bir mövzu. Commit edin, `python3 tools/check.py` işə salın və bildirdiyini düzəldin (mütləq) |
| 4. Pull request açın | `main`-ə. Çap olunan sətri şablona yapışdırın və kömək edibsə AI modelini göstərin |
| 5. Cavabı oxuyun | Yoxlamalar və rəy qayıdır. Tapılanı düzəldib push edin; hər şey keçəndə merge olunur |

## Open Rattle müqayisədə necə görünür

Bütün Rattle fork-ları öz commit-lərinə görə sıralanıb. [`tools/site-stats`](../../tools/site-stats) içindəki stats job onları bir neçə dəqiqədən bir sayır və bu cədvəli yenidən çəkir; mətn kimi görmək üçün klikləyin.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Orijinal Rattle-yə nə əlavə etdik

Open Rattle [Anthropic-in Rattle](https://github.com/anthropics/rattle)-sindən başlayır və onda olan hər şeyi saxlayır. Cədvəl hər ikisinin hazır funksiyalarını sayır; o, [openrattle.org](https://openrattle.org/#original)-da da var.

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Planlaşdırılan və ya planlaşdırılmayan, öz funksiya siyahımıza görə sayılıb. Əlavə etdiklərimizin çoxu test edilib, hələ sübut edilməyib.

<!-- original:end -->

## Platforma dəstəyi

Rattle-nin nə qədəri hazırdır, sayılıb: 25/150 150-dən 25-i deməkdir, tam say yaşıldır. Hər funksiyanın öz sətri və yoxlama nöqtələri var: UI cədvəli hər platformada hər toxunuş, düymə və menyunu göstərir, altındakı siyahılar hər hazır funksiyanın arxasındakı testi adlandırır; [ROADMAP.yaml](../../ROADMAP.yaml) A1-dən A3-ə qədər sübut səviyyələrini izah edir. Eyni cədvəllər [openrattle.org](https://openrattle.org/#support)-dadır. Hər ikisi `main` üzərindəki [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml)-dan yaradılır və onu özü izləyir: funksiya onu tamamlayan pull request daxil olduqdan bir neçə dəqiqə sonra yaşıllaşır.

<!-- support:start -->

🟢 Hazır: bütün yoxlama nöqtələri yerinə yetirilib · 🟡 İş gedir: 25/150 150-dən 25-i yerinə yetirilib deməkdir · 🔴 Planlaşdırılmayıb · ⚪ Tətbiq edilmir

**Əməliyyat sistemləri və prosessorlar**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Front end və UI: bütün platformalarda bütün funksiyalar**

**Nə qədəri işləyir, sayılıb**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Siçan, trackpad və qələm**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad, Android telefon və planşetləri siçan və ya trackpad-ı kompüter kimi qəbul edir; iPhone göstəricini yalnız AssistiveTouch ayarı ilə göstərir. Mənbələr: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, böyük ekranda giriş](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Sensor ekranlar**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS buradadır, çünki sensor ekranlı Mac-lar 2026-cı ilin noyabrında satışa çıxdı; digər Mac-larda bu sətirlər üçün Sidecar vasitəsilə iPad lazımdır. Mənbələr: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, macOS üçün dizayn](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Klaviatura, mətn və clipboard**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Proqram daxili qısayollar fiziki klaviaturalı iPhone, iPad və Android-də də işləyir. Başqa proqram öndə olarkən işləyən qlobal qısayollar stolüstü sistemlər üçündür: onlar üçün iOS çağırışı tapmadıq, Android-də isə yalnız accessibility service başqa proqramlar üçün düymələri görür. Mənbələr: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, klaviatura qısayolları](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Forma sahələri**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Sürüşdürmə və düzülüş**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Menyular, dialoqlar və pop-up-lar**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Hazır komponentlər**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Görünüş, media və animasiya**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Əlçatanlıq və dillər**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Komponentlər**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Siqnallar və vəziyyət**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Asinxron iş və taymerlər**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Səhifələr və routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Veb səhifələr**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Server funksiyaları**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Kompüterdə və ya telefonda proqramlar**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad və Android də bir proqramın bir neçə pəncərəsini açır, iPadOS 26-da isə proqramlar üçün menyu sətri var. Vibrasiya vebin Vibration API-sini (hər brauzerdə deyil), Mac trackpad-larını və buna malik Windows cihazlarını əhatə edir. Mənbələr: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Developer alətləri**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**İnfrastruktur: işə salma və deploy**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**İnfrastruktur: saxlama, verilənlər bazaları, növbələr və AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**İnfrastruktur: yalnız bir provayderdə var**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Daxil olma, hesablar və buludda saxlama**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a provayderin öz sənədlərində belə xidmət göstərilmədiyini bildirir. GitHub, Amazon və X istifadəçiyə ID token vermir, ona görə Rattle kimin daxil olduğunu onların API-sindən soruşardı. Amazon və LinkedIn proqramdan girişi ləğv etmə yolunu sənədləşdirmir. İş #70-də izlənir. Mənbələr: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Çiplər, Python və PyTorch: kompilyasiya və işə salma**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Qısa sözlər istehsalçının Rattle-nin istifadə etdiyi öz alətini adlandırır. Python və PyTorch çip deyil: onların sütunları həmin şeyin onlarda yazılmış koda necə çatdığını deyir. RISC-V prosessordur, ona görə proqramlar onda birbaşa işləyir və ora heç nə köçürülmür. İş GPU-lar üçün #22-də, TPU, Trainium və Inferentia üçün #24-də, RISC-V üçün #14-də, Python və PyTorch üçün #26-da izlənir. Mənbələr: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Çiplər, Python və PyTorch: riyaziyyat, modellər və çoxlu çip**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium və Inferentia təlimat dəsti dərc etmir, ona görə Rattle onlara StableHLO və onların öz kompilyatorları ilə çatır. Mənbələr: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [Cloud TPU-da PyTorch](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Çiplər, Python və PyTorch: alətlər, testlər və sübutlar**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

İstehsalçının kompilyatoru, sürücüsü və çipinə etibar edilir, onlar sübut edilməyib.

**Bütün stack boyu**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Dil: bütün funksiyalar**

**Hazır**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**İş gedir**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Planlaşdırılmayıb**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Standard library: bütün funksiyalar**

**Hazır**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**İş gedir**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Kompilyator: bütün funksiyalar**

**Hazır**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**İş gedir**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Planlaşdırılmayıb**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Sübutlar: bütün funksiyalar**

**Hazır**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**İş gedir**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Alətlər: bütün funksiyalar**

**Hazır**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**İş gedir**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend və serverlər: bütün funksiyalar**

**Hazır**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**İş gedir**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Bulud və infrastruktur: bütün funksiyalar**

**Hazır**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**İş gedir**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, sürətləndiricilər və Python: bütün funksiyalar**

**Hazır**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**İş gedir**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Harada kömək etmək olar

| Sahə | Nümunələr | Rattle build lazımdır? |
|---|---|---|
| Sənədlər | Yazı səhvləri, aydın olmayan addımlar, bələdçidə daha çox nümunə | Xeyr |
| AnTT alətləri | `antt-lsp`, formatter, səhv mesajları | Xeyr, AnTT Cargo ilə qurulur |
| Mac | AnTT Apple silicon-da qurulur və keşlənir: [necə](../../antt/docs/building-on-macos.md) | Xeyr |
| Sübutlar və nümunələr | [Nümunələr](../../rattle/examples) içində yeni yoxlanmış proqramlar | Bəli |
| Kompilyator və kitabxana | Diaqnostika, müqaviləli kitabxana funksiyaları | Bəli |
| Tədqiqat | Aşağıdakı [açıq suallar](../../README.md#open-questions) | Əvvəlcə issue açın |

Mac-da [AnTT](../../antt/docs/building-on-macos.md) ilə başlayın: o, on dəqiqədən az müddətdə qurulur. Tam Rattle kompilyatoru x86-64 Linux-da qurulur və saatlar çəkir; Mac-da x86-64 Linux VM yarayar. Hədəf Linux, macOS, Windows, iOS, Android, veb, ARM64, RISC-V və GPU-dur. [Yol xəritəsində](../../ROADMAP.yaml) hər biri üçün tracking issue var.

## Necə işləyirik

- Kimin və ya nəyin yazmasından asılı olmayaraq hər töhfə xoş gəlir. LLM kömək edibsə, deyin. PR şablonu bunu soruşur.
- PR-ınıza siz cavabdehsiniz. Onu izah etməyə hazır olun.
- Sübutları AnTT yoxlayır, ona görə keçən sübut necə yazılmasından asılı olmayaraq sayılır.
- [Etibar edilən baza](../../CONTRIBUTING.yaml)-dakı dəyişikliklər diqqətli insan rəyindən keçir, çünki oradakı bug saxta sübutları buraxa bilər.
- Mehriban olun. Burada çoxları formal verifikasiyada yenidir. [İcma qaydaları](../../.github/CODE_OF_CONDUCT.md) nə görmək istədiyimizi, nəyi istəmədiyimizi və nəsə səhv gedəndə bizə necə deməyi izah edir.

---

*Bu README-nin qalanı upstream-dəndir və Rattle-ni Anthropic-in buraxdığı kimi təsvir edir.*

> [!WARNING]
> Rattle təhlükəsizlik auditindən keçməyib və deploy üçün, ya da etibarsız və ya zərərli kodu verifikasiya etmək üçün istifadə edilməməlidir.

Rattle — aşağıdakı hədəfləri olan, asılı tipli Rust-a bənzər dildir:

- **Düzgünlük**: Rattle ümumi təyinatlı proqramları başdan sona, hədəf prosessorda işləyən executable baytlarına qədər verifikasiya etmək imkanı verir. Standart olaraq yaddaş təhlükəsizliyini əhatə edir, lakin böyük sistemlərin funksional düzgünlüyünü sübut etməyə qədər genişlənir və mühit haqqında fərziyyələrini açıq göstərir.
- **Sürətli kompilyasiya**: Rattle Rust-dan 10x sürətli debug build və sürətli inkremental build hədəfləyir, inkremental rejimdə redaktədən binary-yə 100ms-dən az.
- **Sürətli binary-lər**: Rattle Rust qədər ifadəlidir və ƏS nüvələri və sürücülərdən dil runtime-larına və paylanmış sistemlərə qədər aşağı səviyyəli sistem proqramlaşdırmasına uyğundur. LLVM O3 ilə rəqabət aparan, tam verifikasiya olunmuş self-hosted O3 backend-i var.

Rattle-ni güclü düzgünlük zəmanəti və nisbətən kiçik etibar edilən kod bazası ilə performanslı ümumi təyinatlı proqramlar qurmaq üçün yaratdıq. Rattle-nin dizaynı böyük kod bazaları və artan model intellekti ilə genişlənmək üçündür; daha ağıllı modellər getdikcə mürəkkəbləşən implementasiyalar üçün sübutları mexanikləşdirməyə kömək edə bilər. İnanırıq ki, LLM-lər kodun çoxunu yazanda formal proqram verifikasiyası düzgün və təhlükəsiz proqramlar qurmaq üçün vacib texnologiyadır.

Bu repozitoriyada bir neçə əsas artefakt var:

| Qovluq | Məzmun |
|---|---|
| [`rattle/`](../../rattle/README.md) | Rattle dili: kompilyator, proqram məntiqi, standard library və nümunələr |
| [`antt/`](../../antt/README.md) | AnTT, müqavilə və sübutlar üçün asılı tip nəzəriyyəsi və proof assistant |
| [`x86-model/`](../../x86-model/README.md) | x86 prosessorları və Linux proseslərinin Lean və AnTT-də formal modeli |

## İcmal

Rattle funksiyaları AnTT-də ifadə olunan `requires` və `ensures` müqavilələri ilə işarələnir. Məsələn, bu [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) accessor-unda sərhəd yoxlaması yoxdur, çünki hər çağıran indeksin sərhəd daxilində olduğunu sübut edir.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle-nin kompilyatorun aralıq təmsili olan MIR üzərində tam müəyyən edilmiş formal semantikası var və funksiya müqavilələri MIR üzərində sübut öhdəliklərinə çevrilir. Sonra kompilyator MIR-i verifikasiya olunmuş backend-ləri vasitəsilə x86 Linux executable-larına endirir; hər biri mənbə proqramın semantikasının qorunduğunu sübut etməlidir. Surface dilinin hələ müəyyən edilmiş semantikası olmadığından, Rattle mənbə kodunun MIR-ə kompilyasiyası üçün frontend-ə etibar edilir.

Kompilyatorun özü [birbaşa AnTT-dən bootstrap olunur](../../rattle/README.md#bootstrapping). Ətraflı [təhdid modelimizdə](../../rattle/docs/THREAT_MODEL.md).

## Demolar

### Rattle

- Kiçik ifadə dilindən x86 executable-ına [verifikasiya olunmuş kompilyator](../../rattle/examples/exprc/README.md). Onun spesifikasiyası sadəcə interpretatordur, teorem isə bir sətirdir: Linux onun çıxardığı baytları yükləyib işə salarsa, onlar interpretatorun qaytardığını çap edir.
- Bütöv faylları ilkin benchmark-ımızda verifikasiya olunmamış ən sürətli kitabxana olan libdeflate-dən təxminən 1.5x sürətli açan [verifikasiya olunmuş zlib](../../rattle/examples/zlib/README.md). Üç implementasiya 500 sətirlik bir spesifikasiyanı yerinə yetirir və hətta inline AVX-512 assembly sübut edilib.
- [Verifikasiya olunmuş ray tracer](../../rattle/examples/ray_tracer/README.md): həqiqi ədədlər üzərindəki fizikadan floating point, SIMD və thread-lərə qədər sübut edilib. Spesifikasiyasının rendering tənliyinə yığıldığı sübut edilib və implementasiyası milyonlarla fiqurda sənaye ray tracer-ləri ilə rəqabət aparır (ilkin).

### AnTT

- AnTT kitabxanası kimi [Lean-in Mathlib-inin demək olar ki, hamısı](../../antt/mathlib/README.md): 230,000-dən çox teorem tərcümə edilib və yoxlanıb.
- Levent Alpöge-nin Claude ilə yaratdığı sübuta əsaslanan [ümumiləşdirilmiş Riemann fərziyyəsinin mövcud Lean sübutu](../../antt/mathlib/README.md), 1.4 GB AnTT proof term-inə tərcümə edilib və yoxlanıb. Rattle proqramlarınızı verifikasiya edən eyni checker tədqiqat riyaziyyatına qədər genişlənir. Nəzərə alın ki, bu sübut hələ ekspert rəyindən keçməyib.

### x86 prosessorunun formal modeli

- [Linux modeldə yüklənir](../../x86-model/x86-examples/README.md), dörd prosessorda reset-dən shell-ə qədər. Hətta virtual maşın daxilində ikinci Linux yükləyə bilir. Model icra oluna bilər (Lean-də) və həqiqi nüvəni işlətmək üçün kifayət qədər tamdır.
- GCC, Python, JIT ilə Java, nginx və Doom kimi [tam user-space proqramları](../../x86-model/x86-examples/README.md) işləyir. Hətta Lean modeldə işləyir və onun içində icra olunaraq modelin özü haqqında sübutu yoxlayır.
- Rattle versiyasının analoqu olan, [Lean-də kiçik ifadə dilinin verifikasiya olunmuş kompilyatoru](../../x86-model/x86-demo/README.md) modelə qarşı proqramların necə sübut ediləcəyini göstərir.

## Başlanğıc

- Rattle-də proqram yazmaq üçün [kompilyatoru qurun](../../rattle/README.md#building-from-source) və [bələdçini](../../rattle/docs/GUIDE.md) oxuyun.
- AnTT öyrənmək üçün [primer](../../antt/docs/primer.md)-i oxuyun.
- AI modeli ilə işləmək üçün ona [skills](../../skills) verin. Onlar Agent Skills formatına uyğundur, ona görə alətinizin skills qovluğuna köçürülə bilər.
- x86 prosessor modelində binary işlətmək üçün [onun build təlimatlarını](../../x86-model/README.md#building) izləyin və [demo proqramlara](../../x86-model/x86-examples/README.md) baxın.

## Təhlükəsizlik qeydləri

[Təhdid modeli](../../rattle/docs/THREAT_MODEL.md) etibar edilən bazanı və məlum boşluqları sadalayır. [AnTT README](../../antt/README.md#trusted-base) proof checker-in etibar edilən bazasını təsvir edir.

- AnTT və Rattle-nin hər ikisinin məlum, yəqin ki, daha başqa boşluqları da var. Zəhmət olmasa heç birini production-da istifadə etməyin.
- Rattle bootstrap toolchain-i hazırda verifikasiya olunmamış AnTT-dən, o isə Rust toolchain-indən asılıdır. `rattle` executable-ı AnTT və musl-u statik link etdiyindən, Rattle kompilyatoru haqqında teoremlər ciddi mənada ona aid olmur.
- Sübutlarımız x86 və Linux modelində bitir; onun həqiqi olanlara uyğunluğu sübut edilməyib, yalnız test edilib. O, mühit haqqında icra zamanı heç nəyin yoxlamadığı fərziyyələr edir. Məsələn, prosessor və nüvədə bug olmadığını, debugger qoşulmadığını və heç kimin (proqramın özü daxil) `/proc` vasitəsilə onun yaddaşına yazmadığını fərz edir. Bax [təhdid modelinin xülasəsi](../../rattle/docs/THREAT_MODEL.md#the-machine) və tam fərziyyə siyahıları: [Linux](../../x86-model/x86-user/docs/CLAIM.md) və [prosessor](../../x86-model/x86/docs/CLAIM.md).
- Yoxlama düşmən build fayllarına və ya saxtalaşdırılmış keşə qarşı qorumur. AnTT və ya Bazel keşini etibar etmədiyiniz insanlarla və ya job-larla paylaşmayın.
- Rattle sübutsuz qurulmuş proqrama heç bir zəmanət vermir.
- `tools` və `tests` içindəki skriptlər yalnız etibarlı giriş üçündür.

## Açıq suallar

- **Effektlər**: müqavilələr funksiyanın hansı sistem çağırışları etdiyini və panic edə və ya bitməyə biləcəyini deyə bilir, lakin hər iddianın öz mexanizmi var. Onları surface dilində effect sistemi ilə birləşdirmək olarmı?
- **Müqavilələrin oxunaqlılığı**: müqavilələri AnTT ilə tanış olmayan oxucular üçün necə anlaşılan etməli? Və formal metodların mənimsənilməsi üçün "uğur çuxurunu" necə layihələndirməli?
- **Stack və heap daşması ilə abort-freedom sübutu**: Rattle-nin semantikası stack və heap daşmalarını modelləşdirir, lakin hələ onları istisna etmək mexanizmi vermir. Resurs məhdudiyyətləri müqavilələrdə necə görünməli və optimallaşdıran backend-ə necə ötürülməlidir?
- **Liveness və constant time sübutu**: bitməni sübut edə bilirik, lakin liveness və ya zamanlama və side channel ilə bağlı təhlükəsizlik xassələrini göstərə bilmirik.
- **FFI sübutu**: C-yə çağırışlar elan edilmiş müqaviləni aksiom kimi qəbul edir və heç bir teorem alınan executable-ı əhatə etmir. Dillər arasında teoremləri birləşdirməyin yüngül yolu varmı?
- **Nüvə hazırlamaq üçün Rattle**: Rattle etibarlı nüvə hazırlamaq üçün çox uyğundur, lakin freestanding hədəf, avadanlıq modeli və calling convention-a uyğun olmayan assembly stub-lar tələb edir.
- **Daha çox hədəf**: kitabxana crate-ləri bir neçə arxitektura və ƏS üzərində necə sübut edilməlidir? Hazırda yalnız glibc-siz x86-64 Linux-u dəstəkləyirik.
- **Verifikasiyanın genişlənməsi**: Rattle hazırda tək bir userspace Linux prosesini verifikasiya edir. Böyük paylanmış sistemlər haqqında teoremlərə necə çatmalı?
- **Tədricən mənimsəmə**: mövcud Rust crate qrafında, həmçinin JavaScript, JVM və .NET kimi digər ekosistemlərdən Rattle-nin tədricən mənimsənilməsini necə asanlaşdırmalı?
- **Toolchain və paketlərin idarəsi**: Rattle hazırda Bazel ilə idarə olunan monorepo kimi struktur fərz edir və paket registry-si yoxdur.

## Minnətdarlıq

Rattle proqramlaşdırma dilləri icmasının onilliklərlə gördüyü işə əsaslanır. Ən çox bunlara borcluyuq:

- **Rust**: Rattle-nin sintaksisi, tip sistemi, MIR və standard library-si Rust-u, borrow checker-imiz isə Polonius-u izləyir. Pinning dizaynımız withoutboats-un yazılarından, xüsusən Pinned Places-dən (withoutboats, 2024) gəlir.
- **RustBelt və davamçıları**: proqram məntiqimiz Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) və onun davamı (Gäher et al., OOPSLA 2026), eləcə də Nola (Matsushita et al., PLDI 2025) üzərində qurulub.
- **Semantika**: MIR semantikamız MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) və VIP (Lepigre et al., POPL 2022) işlərinə əsaslanır.
- **Bitmə və deadlock-suzluq**: Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) və Ghost Signals (Reinhard et al., CAV 2021) işlərini izləyirik.
- **Verifikasiya olunmuş kompilyasiya**: backend sübutlarımız CompCert (Leroy, CACM 2009) və Concurrent CompCert (Cuellar et al., Princeton TR 2020) məqalələrini, həmçinin Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022) işini izləyir.
- **Kompilyatorlar və runtime-lar**: Swift-in generics yanaşmasını, LLVM-in bir çox optimallaşdırmasını, Zig-in data-oriented kompilyator dizaynını və Mimalloc-un allocator dizaynını (Leijen et al., APLAS 2019) götürdük.
- **Tip nəzəriyyəsi**: AnTT higher inductive types (Cavallo et al., POPL 2019) ilə Cartesian cubical type theory (Angiuli et al., MSCS 2021) implementasiya edir. O, cooltt, redtt, Agda və András Kovács-ın cctt və smalltt işlərinə əsaslanır, kitabxanaları isə Lean və Mathlib-i izləyir.
- **Prosessor və yaddaş modelləşdirməsi**: x86 prosessorlarını təsvir edən standart qeyri-deterministik əməliyyat semantikasını implementasiya edirik. Təlimat semantikası Intel və AMD arayış kitabçalarına, həmçinin Stratified Synthesis (Heule et al., PLDI 2016) üslubunda müşahidə edilən eksperimental məlumatların sintezinə əsaslanır. x86-TSO yaddaş modelini (Sewell et al., CACM 2010) implementasiya edirik.

Tam siyahılar üçün bax [Rattle-nin əlaqəli işləri](../../rattle/RELATED_WORK.md), [AnTT istinadları](../../antt/docs/sources.md) və [notice](../../NOTICE).

## Təşəkkür

Open Rattle-ni dəstəklədiyi üçün [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) və [Latchkey](https://latchkey.dev)-ə təşəkkür edirik.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Lisenziya

Copyright 2026 Anthropic PBC

`NOTICE` faylı və ya qovluqdakı lisenziya başqa cür demirsə, kod [Apache License 2.0](../../LICENSE) altındadır. [`NOTICE`](../../NOTICE) başqalarının işinə dair bildirişləri sadalayır.
