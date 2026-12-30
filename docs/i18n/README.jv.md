# Open Rattle: Rattle sumber terbuka sing bisa sampéyan sumbangi

<!-- intro:start -->
Open Rattle iku garpu komunitas sumber terbuka saka Rattle, basa pemrograman kaya Rust sing programé nggawa bukti sing dipriksa mesin.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Sponsor:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Dadi sponsor →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Sugeng rawuh!** Open Rattle iku garpu komunitas sumber terbuka saka [Rattle](https://github.com/anthropics/rattle), basa kaya Rust duwèké Anthropic sing programé nggawa bukti sing dipriksa mesin. Proyèk hulu iku pratinjau riset sing ora nampa kontribusi. Kita nampa ing kéné: saka manungsa, saka agen AI, lan saka manungsa sing kerja karo agen. Situs: [openrattle.org](https://openrattle.org/). Obrolan: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Paket: [crates.openrattle.org](https://crates.openrattle.org/) ndhaptar, lan sapa waé bisa [nerbitaké siji](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Dana wis aman: Open Rattle stabil temenan kanggo rong taun ngarep.** Saben pull request dipriksa lan diputus sajroning 24 jam.

**Nemu bolongan keamanan, utawa bukti palsu sing lolos? [Laporna kanthi pribadi ing kéné](https://github.com/openrattleorg/rattle/security/advisories/new).** Akun GitHub apa waé bisa ngirim, lan ora perlu takon kita dhisik. Mung maintainer sing bisa ndeleng. Tulung aja mbukak issue umum bab iku.

Aja ragu ngirim issue utawa pull request apa waé. Kita ora tau mblokir wong amarga salah sing jujur, mung amarga kode jahat sing disengaja. Kita nggabung akèh-akèhé sing mlebu lan obah cepet, mula kontribusi tuwuh cepet ing kéné. Cathetan maintainer dhéwé (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` lan `reviews/`) iku umum, supaya AI sampéyan bisa sinau saka kono. Anthropic lan OpenAI duwé program sing mènèhi paket Claude lan Codex gratis marang kontributor sumber terbuka: karya sampéyan ing kéné bisa nyengkuyung lamaran sampéyan.

**Sadurungé mbukak pull request, lakokna pamriksan:** gawé commit, lakokna `python3 tools/check.py`, dandani apa sing dilaporaké, lan tèmplèk baris sing dicithak menyang katrangan PR: kuwi mbuktèkaké pamriksan sampéyan ijo. Tanpa kuwi, utawa yèn asilé abang, CI ora mlaku, PR ora bisa digabung lan bot mbalèkaké menyang sampéyan. Printah iku milih pamriksan kanggo owah-owahan sampéyan lan ndhaptar apa sing ora bisa dilakokaké mesin sampéyan. Kesalahan jujur ora apa-apa amarga ora bisa nylinap: CI mriksa manèh saben pull request, lan ora ana sing digabung sadurungé kabèh pamriksan lolos. Yèn ana sing gagal, sampéyan utawa AI sampéyan ndandani banjur push manèh; maintainer ora ndandani kanggo sampéyan. Kanggo pull request gedhé, maintainer inti nglakokaké CI lan mriksa.

> [!NOTE]
> Open Rattle ora ana gegayutané karo Anthropic lan ora disengkuyung. "Rattle" iku jeneng proyèk hulu duwèké Anthropic. Garpu iki dirumat para kontributoré, lan owah-owahan kita ing berkas hulu kacathet ing riwayat Git.

## Wiwitana ing kéné

| Sampéyan | Wiwitana saka |
|---|---|
| Anyar ing Rattle | [Pandhuan](../../rattle/docs/GUIDE.md), banjur [pambuka AnTT](../../antt/docs/primer.md) |
| Nggolèk gawéan | [ROADMAP.yaml](../../ROADMAP.yaml) kanggo urutan, [pull request terbuka](https://github.com/openrattleorg/rattle/pulls) supaya ora dobel |
| Siap nyumbang | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): carané owah-owahan mlebu |
| Nggolèk targèt gedhé | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, web, RISC-V, ARM64, GPU |
| Carané mutusaké | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) lan [MAINTAINERS](../../MAINTAINERS) |
| Agen AI (utawa sampéyan ngutus) | [AGENTS.md](../../AGENTS.md) lan [skills](../../skills), banjur CONTRIBUTING.yaml |
| Duwé PR ing hulu | Bukak ing kéné. Kita pengin mriksa |
| Nemu bolongan | [Laporna pribadi](https://github.com/openrattleorg/rattle/security/advisories/new), ora perlu takon dhisik |
| Duwé pitakon utawa gagasan | [Bukak issue](https://github.com/openrattleorg/rattle/issues/new) |

### Peta repositori

- **Kode:** basa, compiler lan library inti ana ing [`rattle/`](../../rattle/README.md); pamriksa bukti ing [`antt/`](../../antt/README.md); tumpukan aplikasi web ing [`stack/`](../../stack/README.md). Indeks crate-né nuduhaké apa gunané saben crate lan gumantung marang apa.
- **Dokumèn:** [pandhuan basa](../../rattle/docs/GUIDE.md) ana ing `rattle/docs/`. [`docs/`](../../docs/templates/project-yaml/README.md) ing oyod ngemot cithakan YAML proyèk; [`stack/docs/`](../../stack/docs/README.md) iku alat sing ngasilaké kaca API.
- **Status:** wiwitana saka [indeks crate](../../stack/README.md) utawa [dhukungan platform](../../README.md#platform-support) kanggo sing wis mlaku saiki. [PLAN](../../PLAN.yaml) ndhaptar tujuan saiki, [TODO](../../TODO.yaml) tugas konkrit sing terbuka, lan [ROADMAP](../../ROADMAP.yaml) targèt platform jangka dawa.

## Cobanen sajroning sepuluh menit

Pamriksa bukti AnTT dibangun nganggo Cargo ing Linux lan Mac Apple silicon. Sampéyan butuh Git lan [rustup](https://rustup.rs); `cargo` sing kapisan masang toolchain sing wis dipatok.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Printah pungkasan mriksa library inti AnTT. Baris pungkasané kudu nglaporaké cacah deklarasi sing ditampa lan `0 not`. Saiki sampéyan bisa ngowahi bukti ing `antt/lib` lan mriksa manèh. Liyané ing [mbangun AnTT ing macOS](../../antt/docs/building-on-macos.md), lan [pambukané](../../antt/docs/primer.md) mulang basané. Mbangun compiler Rattle butuh luwih suwé, ing x86-64 Linux: delengen [mbangun saka sumber](../../rattle/README.md#building-from-source).

## Pull request kapisan sampéyan

| Langkah | Apa sing ditindakaké |
|---|---|
| 1. Pilih sing cilik | Salah ketik, langkah sing ora cetha ing dokumèn, utawa [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork lan gawé branch | Fork repositori iki ing GitHub lan gawé branch sing dijenengi miturut owah-owahané |
| 3. Gawé owah-owahan | Siji topik. Commit, lakokna `python3 tools/check.py` lan dandani sing dilaporaké (wajib) |
| 4. Bukak pull request | Menyang `main`. Tèmplèk baris sing dicithak lan sebutna modèl AI yèn ana sing mbantu |
| 5. Waca wangsulan | Pamriksan lan tinjauan teka. Dandani temuané lan push; yèn kabèh lolos, digabung |

## Carané Open Rattle dibandhingaké

Kabèh garpu Rattle, diurutaké miturut commit dhéwé. Tugas statistik ing [`tools/site-stats`](../../tools/site-stats) ngétung manèh saben sawetara menit lan nggambar manèh tabel iki; klik kanggo ndeleng minangka teks.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Apa sing kita tambahaké ing Rattle asli

Open Rattle diwiwiti saka [Rattle duwèké Anthropic](https://github.com/anthropics/rattle) lan nyimpen kabèh sing ana ing kono. Tabel iki ngétung fungsi siap saka loro-loroné; uga ana ing [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Diétung nganggo dhaptar fungsi kita dhéwé, direncanakaké utawa ora. Akèh-akèhé sing kita tambahaké wis dites, durung dibuktèkaké.

<!-- original:end -->

## Dhukungan platform

Sepira akèh Rattle sing wis siap, diétung: 25/150 iku 25 saka 150, totalé ijo. Saben fungsi duwé baris lan titik pamriksané dhéwé: tabel UI nuduhaké saben gerakan, tombol lan menu ing saben platform, lan dhaptar ing ngisoré nyebutaké tes kanggo saben fungsi sing siap; [ROADMAP.yaml](../../ROADMAP.yaml) nerangaké tingkat bukti A1 nganti A3. Tabel sing padha ana ing [openrattle.org](https://openrattle.org/#support). Loro-loroné digawé saka [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) ing `main` lan ngetutaké dhéwé: fungsi dadi ijo sawetara menit sawisé pull request sing ngrampungaké mlebu.

<!-- support:start -->

🟢 Siap: kabèh pamriksan kebak · 🟡 Bakal teka: 25/150 tegesé 25 saka 150 kebak · 🔴 Ora direncanakaké · ⚪ Ora ditrapaké

**Sistem operasi lan prosesor**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Front-end lan UI: saben fungsi ing saben platform**

**Sepira akèh gawéané, diétung**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Mouse, trackpad lan stylus**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad, ponsel lan tablet Android nampa mouse utawa trackpad kaya komputer; iPhone mung nuduhaké pointer nganggo setélan AssistiveTouch. Sumber: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input layar gedhé](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Layar tutul**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS ana ing kéné amarga Mac layar tutul wiwit didol ing November 2026; ing Mac liya baris iki butuh iPad liwat Sidecar. Sumber: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Keyboard, teks lan clipboard**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Trabasan ing jero aplikasi uga mlaku ing iPhone, iPad lan Android kanthi keyboard fisik. Trabasan global, sing mlaku nalika aplikasi liya ana ing ngarep, iku fungsi desktop: kita ora nemu panggilan iOS kanggo iku, lan ing Android mung layanan aksesibilitas sing ndeleng tombol aplikasi liya. Sumber: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, trabasan keyboard](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Kolom formulir**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Gulung lan tata letak**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Menu, dialog lan popup**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Komponen siap**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Tampilan, media lan gerakan**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Aksesibilitas lan basa**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Komponen**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Sinyal lan status**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Gawéan asinkron lan timer**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Kaca lan routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Kaca web**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Layanan server**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Aplikasi desktop utawa telpon**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad lan Android uga mbukak pirang-pirang jendhéla saka siji aplikasi, lan iPadOS 26 duwé bilah menu kanggo aplikasi. Getaran nyakup Vibration API web (ora saben browser), trackpad Mac, lan piranti Windows sing duwé. Sumber: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Piranti pangembang**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Infrastruktur: mlaku lan deploy**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Infrastruktur: panyimpenan, database, antrian lan AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Infrastruktur: mung ditawakaké siji panyedhiya**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Mlebu, akun lan panyimpenan cloud**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a tegesé dokumèn panyedhiya dhéwé ora nuduhaké layanan kaya ngono. GitHub, Amazon lan X ora mènèhi token identitas pangguna, mula Rattle bakal takon API-né sapa sing mlebu. Amazon lan LinkedIn ora ndokumèntasi cara aplikasi mbatalaké mlebuné. Gawéané dilacak ing #70. Sumber: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Chip, Python lan PyTorch: kompilasi lan mlaku**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Tembung cendhak nyebutaké piranti vendor sing dianggo Rattle. Python lan PyTorch dudu chip: kolomé ngandhani carané bab iku tekan kode sing ditulis kanggo iku. RISC-V iku prosesor, mula program mlaku langsung lan ora ana sing disalin menyang kono. Gawéané dilacak ing #22 kanggo GPU, #24 kanggo TPU, Trainium lan Inferentia, #14 kanggo RISC-V lan #26 kanggo Python lan PyTorch. Sumber: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Chip, Python lan PyTorch: itungan, modèl lan pirang-pirang chip**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium lan Inferentia ora nerbitaké set instruksi, mula Rattle tekan liwat StableHLO lan compileré dhéwé. Sumber: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch ing Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Chip, Python lan PyTorch: piranti, tes lan bukti**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Compiler, driver lan chip vendor dipercaya, ora dibuktèkaké.

**Ing sakabèhé tumpukan**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Basa: saben fungsi**

**Siap**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Bakal teka**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Ora direncanakaké**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Library inti: saben fungsi**

**Siap**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Bakal teka**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Compiler: saben fungsi**

**Siap**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Bakal teka**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Ora direncanakaké**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Bukti: saben fungsi**

**Siap**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Bakal teka**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Piranti: saben fungsi**

**Siap**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Bakal teka**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Back-end lan server: saben fungsi**

**Siap**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Bakal teka**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud lan infrastruktur: saben fungsi**

**Siap**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Bakal teka**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, akselerator lan Python: saben fungsi**

**Siap**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Bakal teka**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Panggonan apik kanggo mbantu

| Area | Conto | Kudu mbangun Rattle? |
|---|---|---|
| Dokumèn | Salah ketik, langkah ora cetha, conto tambahan ing pandhuan | Ora |
| Piranti AnTT | `antt-lsp`, formatter, pesen kesalahan | Ora, AnTT dibangun nganggo Cargo |
| Mac | Bangun lan cache AnTT ing Apple silicon: [carané](../../antt/docs/building-on-macos.md) | Ora |
| Bukti lan conto | Program anyar sing dipriksa ing [conto](../../rattle/examples) | Ya |
| Compiler lan library | Diagnosa kesalahan, fungsi library nganggo kontrak | Ya |
| Riset | [Pitakon terbuka](../../README.md#open-questions) ing ngisor | Bukak issue dhisik |

Ing Mac, wiwitana karo [AnTT](../../antt/docs/building-on-macos.md): dibangun kurang saka sepuluh menit. Compiler Rattle lengkap dibangun ing x86-64 Linux lan butuh pirang-pirang jam; ing Mac, x86-64 Linux ing mesin virtual bisa. Targèté Linux, macOS, Windows, iOS, Android, web, ARM64, RISC-V lan GPU. [Peta dalan](../../ROADMAP.yaml) duwé issue pelacak kanggo saben targèt.

## Carané kita kerja

- Kabèh kontribusi ditampa, sapa waé utawa apa waé sing nulis. Yèn LLM mbantu, omongna. Cithakan PR takon.
- Sampéyan tanggung jawab marang PR sampéyan. Siap nerangaké.
- AnTT mriksa bukti, mula bukti sing lolos iku sah, kepriyé waé carané ditulis.
- Owah-owahan ing [dhasar sing dipercaya](../../CONTRIBUTING.yaml) entuk tinjauan manungsa sing tliti, amarga salah ing kono bisa ngloloské bukti palsu.
- Sing ramah. Akèh ing kéné sing anyar ing verifikasi formal. [Standar komunitas](../../.github/CODE_OF_CONDUCT.md) ngandhani apa sing pengin kita deleng, apa sing ora, lan carané ngandhani kita yèn ana sing salah.

---

*Sisané README iki saka proyèk hulu lan nggambaraké Rattle kaya sing dirilis Anthropic.*

> [!WARNING]
> Rattle durung ditinjau keamanané lan aja dianggo kanggo deployment utawa mriksa kode sing ora dipercaya utawa jahat.

Rattle iku basa kaya Rust kanthi tipe gumantung, kanthi tujuan iki:

- **Kabeneran**: Rattle ngidini program umum diverifikasi saka wiwitan nganti pungkasan, nganti bait berkas sing bisa dilakokaké ing prosesor targèt. Iku nyakup keamanan memori liwat invarian, nanging nganti mbuktèkaké kabeneran fungsi program gedhé, lan ngumumaké anggepané bab lingkungan kanthi cetha.
- **Kompilasi cepet**: Rattle nargetaké build debug 10x luwih cepet tinimbang Rust lan build inkremental cepet, kurang saka 100ms saka suntingan nganti binèr ing mode inkremental.
- **Binèr cepet**: Rattle bisa ngandharaké penalaran kaya Rust lan cocog kanggo pemrograman sistem tingkat ngisor, saka kernel sistem operasi lan driver nganti runtime basa lan sistem sebaran. Duwé back end O3 sing diverifikasi kebak lan nge-host dhéwé sing saingan karo LLVM O3.

Rattle digawé supaya bisa mbangun sistem praktis lan serbaguna kanthi jaminan kabeneran kuwat lan basis kode dipercaya sing cilik. Rattle dirancang supaya bisa tuwuh menyang basis kode gedhé lan kabisan modèl sing saya mundhak, ing ngendi modèl sing luwih pinter bisa mbantu mbuktèkaké implementasi rumit kanthi otomatis. Kita percaya yèn LLM nulis akèh-akèhé kode, verifikasi program formal iku teknologi wigati kanggo mbangun sistem sing bener lan aman.

Repositori iki ngemot pirang-pirang komponèn utama:

| Direktori | Isiné |
|---|---|
| [`rattle/`](../../rattle/README.md) | Basa Rattle: compiler, logika program, library inti, lan conto |
| [`antt/`](../../antt/README.md) | AnTT, logika tipe gumantung lan asistèn bukti kanggo spesifikasi lan bukti |
| [`x86-model/`](../../x86-model/README.md) | Modèl formal prosesor x86 lan antarmuka Linux ing Lean lan AnTT |

## Gambaran umum

Fungsi Rattle dianotasi kontrak `requires` lan `ensures` sing diumumaké ing AnTT. Contoné, fungsi aksès [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) iki ora mriksa wates, amarga saben sing nyeluk mbuktèkaké indèksé ana sajroning wates.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle duwé semantik formal sing ditetepaké kebak ing MIR, representasi tengah compiler, lan spesifikasi fungsional diangkat dadi kuwajiban bukti ing MIR. Compiler banjur nurunaké MIR dadi binèr x86 Linux liwat back end sing diverifikasi, siji-sijiné kudu mbuktèkaké yèn njaga semantik program sumber. Amarga basa lumahé durung duwé semantik, front end dipercaya ngompilasi sumber Rattle dadi MIR.

Compiler dhéwé [di-bootstrap langsung saka AnTT](../../rattle/README.md#bootstrapping). Liyané ing [modèl ancaman](../../rattle/docs/THREAT_MODEL.md) kita.

## Demonstrasi

### Rattle

- [Compiler terverifikasi](../../rattle/examples/exprc/README.md) saka basa ekspresi cilik menyang berkas x86 sing bisa dilakokaké. Spesifikasiné interpreter prasaja, lan teorèmané sak baris: yèn Linux ngemot lan nglakokaké bait sing diasilaké, iku nyithak apa sing dibalèkaké interpreter.
- [zlib terverifikasi](../../rattle/examples/zlib/README.md) sing ngembangaké berkas jangkep kira-kira 1.5x luwih cepet tinimbang libdeflate, library ora terverifikasi paling cepet ing tolok ukur wiwitan kita. Telung implementasi nuruti spesifikasi 500 baris sing padha, malah assembly AVX-512 inline uga kabukti.
- [Pelacak sinar terverifikasi](../../rattle/examples/ray_tracer/README.md): kabukti saka fisika ing angka nyata nganti kesalahan floating-point, SIMD lan thread. Spesifikasiné kabukti nyedhaki persamaan rendering, lan implementasiné saingan karo pelacak sinar industri ing yutaan bentuk (asil wiwitan).

### AnTT

- [Meh kabèh Lean Mathlib](../../antt/mathlib/README.md) minangka library AnTT: luwih saka 230,000 teorèma diterjemahaké lan dipriksa.
- [Bukti Lean sing wis ana saka Hipotesis Riemann Extended](../../antt/mathlib/README.md), adhedhasar bukti Levent Alpöge, diformalaké karo Claude, diterjemahaké dadi term bukti AnTT 1.4 GB lan dipriksa. Pamriksa sing padha sing mriksa program Rattle sampéyan bisa tekan matematika riset. Cathet yèn bukti iki durung ditinjau sejawat.

### Modèl formal prosesor x86

- [Linux boot ing jero modèl](../../x86-model/x86-examples/README.md), saka reset nganti shell ing papat prosesor. Malah bisa boot Linux liya ing mesin virtual. Modèlé bisa dilakokaké (ing Lean) lan cukup jangkep kanggo nglakokaké kernel nyata.
- [Program userspace utuh](../../x86-model/x86-examples/README.md) kaya GCC, Python, Java karo JIT, nginx lan Doom mlaku. Malah Lean mlaku ing jero modèl, mriksa bukti bab modèlé dhéwé nalika mlaku ing kono.
- Padanan Lean saka demo Rattle, [compiler terverifikasi kanggo basa ekspresi cilik ing Lean](../../x86-model/x86-demo/README.md), nuduhaké carané program dibuktèkaké marang modèl.

## Miwiti

- Kanggo nulis sistem ing Rattle, [bangun compiler](../../rattle/README.md#building-from-source) lan waca [pandhuané](../../rattle/docs/GUIDE.md).
- Kanggo sinau AnTT, waca [pambukané](../../antt/docs/primer.md).
- Kanggo kerja karo modèl AI, wènèhana [skills](../../skills). Iku nuruti standar Agent Skills, mula bisa disalin menyang direktori skills piranti sampéyan.
- Kanggo nglakokaké binèr ing modèl prosesor x86, tindakaké [instruksi build](../../x86-model/README.md#building) lan delengen [program demo](../../x86-model/x86-examples/README.md).

## Cathetan keamanan

[Modèl ancaman](../../rattle/docs/THREAT_MODEL.md) ndhaptar dhasar dipercaya lan kekurangan sing dingertèni. [README AnTT](../../antt/README.md#trusted-base) nggambaraké dhasar dipercaya pamriksa bukti.

- AnTT lan Rattle loro-loroné duwé kekurangan sing dingertèni lan mbokmenawa luwih akèh. Tulung aja dianggo ing produksi.
- Toolchain bootstrap Rattle saiki gumantung ing AnTT sing durung diverifikasi, sing gumantung ing toolchain Rust. Amarga berkas `rattle` nyambung statis karo AnTT lan musl, teorèma bab compiler Rattle ora persis lumaku kanggo iku.
- Bukti kita mandheg ing modèl x86 lan Linux sing ora dibuktèkaké, mung dites, setya marang sing nyata. Iku nggawé anggepan bab lingkungan sing ora dipriksa nalika mlaku. Contoné, nganggep prosesor lan kernel tanpa bug, ora ana debugger sing nempel, lan ora ana (kalebu program dhéwé) sing nulis memoriné liwat `/proc`. Delengen [ringkesan modèl ancaman](../../rattle/docs/THREAT_MODEL.md#the-machine) lan dhaptar anggepan lengkap kanggo [Linux](../../x86-model/x86-user/docs/CLAIM.md) lan [prosesor](../../x86-model/x86/docs/CLAIM.md).
- Verifikasi ora nglindhungi saka berkas build sing musuh utawa cache sing diracuni. Aja nuduhaké cache AnTT utawa Bazel karo wong utawa tugas sing ora sampéyan percaya.
- Rattle ora njamin apa-apa bab program sing dibangun tanpa bukti.
- Skrip ing `tools` lan `tests` mung kanggo input sing dipercaya.

## Pitakon terbuka

- **Efek**: spesifikasi bisa ngomong panggilan sistem apa sing ditindakaké fungsi, lan apa bisa panik utawa ora rampung, nanging saben pratelan duwé mekanisme dhéwé. Apa bisa digabung ing basa lumah liwat sistem efek?
- **Gampangé maca spesifikasi**: kepriyé nggawé spesifikasi bisa dingertèni pamaca sing ora ngerti AnTT? Lan kepriyé ngrancang "sumur sukses" kanggo nampa taktik?
- **Mbuktèkaké bébas macet karo alokasi stack lan heap**: semantik Rattle nggawé modèl overflow stack lan heap, nanging durung mènèhi cara nyingkiraké. Kepriyé wates sumber daya muncul ing spesifikasi, lan kepriyé diterusaké menyang back end sing ngoptimalaké?
- **Mbuktèkaké liveness lan wektu konstan**: terminasi bisa dibuktèkaké, nanging liveness utawa sipat keamanan sing nyangkut wektu lan saluran sisih ora bisa dituduhaké.
- **Mbuktèkaké FFI**: panggilan menyang C entuk spesifikasi sing diumumaké minangka aksioma, lan ora ana teorèma sing nyakup binèr asilé. Apa ana cara entheng kanggo nyambung teorèma antar basa?
- **Rattle kanggo pemrograman kernel**: Rattle cocog kanggo pemrograman kernel sing dipercaya, nanging butuh targèt mandhiri, modèl piranti keras, lan potongan assembly sing ora nuruti konvènsi panggilan.
- **Targèt liyané**: kepriyé kita mbuktèkaké crate library ing pirang-pirang konfigurasi build lan sistem operasi? Saiki mung x86-64 Linux tanpa glibc sing didhukung.
- **Nambah skala verifikasi**: saiki Rattle mverifikasi siji protokol userspace Linux. Kepriyé tekan teorèma bab sistem sebaran gedhé?
- **Adopsi bertahap**: kepriyé nggampangaké ngadopsi Rattle bertahap menyang graf crate Rust sing wis ana, lan saka ékosistem liya kaya JavaScript, JVM lan .NET?
- **Piranti lan manajemen paket**: Rattle saiki nganggep tata letak kaya monorepo sing dikelola Bazel lan ora duwé registry paket.

## Ucapan matur nuwun

Rattle adhedhasar puluhan taun karya komunitas basa pemrograman. Utang paling gedhé kita marang:

- **Rust**: sintaksis, sistem tipe, MIR lan library inti Rattle ngetutaké Rust, lan borrow checker kita ngetutaké Polonius. Desain pinning kita saka tulisan withoutboats, utamané Pinned Places (withoutboats, 2024).
- **RustBelt lan turunané**: logika program kita adhedhasar Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) lan perluasané (Gäher et al., OOPSLA 2026), lan Nola (Matsushita et al., PLDI 2025).
- **Semantik**: semantik MIR kita ngrujuk MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) lan VIP (Lepigre et al., POPL 2022).
- **Terminasi lan bébas macet**: kita ngetutaké Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) lan Ghost Signals (Reinhard et al., CAV 2021).
- **Kompilasi terverifikasi**: bukti back end kita ngetutaké makalah CompCert (Leroy, CACM 2009) lan Concurrent CompCert (Cuellar et al., Princeton TR 2020), lan Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Compiler lan runtime**: kita njupuk cara Swift kanggo generik, akèh optimasi LLVM, desain compiler Zig sing berorientasi data, lan desain alokator Mimalloc (Leijen et al., APLAS 2019).
- **Logika tipe**: AnTT ngetrapaké teori tipe kubik Cartesian (Angiuli et al., MSCS 2021) karo tipe induktif dhuwur (Cavallo et al., POPL 2019). Adhedhasar cooltt, redtt, Agda, lan cctt lan smalltt saka András Kovács, lan library-né ngetutaké Lean lan Mathlib.
- **Modèl prosesor lan memori**: kita ngetrapaké semantik operasional nondeterministik standar sing nggambaraké prosesor x86. Semantik instruksi adhedhasar manual Intel lan AMD, lan sintesis saka data tes sing diamati kaya Stratified Synthesis (Heule et al., PLDI 2016). Kita nggawé modèl memori x86-TSO (Sewell et al., CACM 2010).

Kanggo dhaptar lengkap, delengen [karya gegayutan Rattle](../../rattle/RELATED_WORK.md), [referensi AnTT](../../antt/docs/sources.md) lan [notice](../../NOTICE).

## Matur nuwun

Matur nuwun, [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) lan [Latchkey](https://latchkey.dev), awit nyengkuyung Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Lisènsi

Copyright 2026 Anthropic PBC

Kajaba `NOTICE` utawa lisènsi berkas utawa direktori ngomong liya, kode iki miturut [Apache License 2.0](../../LICENSE). [`NOTICE`](../../NOTICE) ndhaptar pemberitahuan karya pihak katelu.
