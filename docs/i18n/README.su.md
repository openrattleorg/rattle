# Open Rattle: Rattle sumber kabuka anu tiasa anjeun sumbang

<!-- intro:start -->
Open Rattle mangrupa garpu komunitas sumber kabuka tina Rattle, basa pamrograman siga Rust anu programna mawa bukti anu dipariksa mesin.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Sponsor:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Janten sponsor →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Wilujeng sumping!** Open Rattle mangrupa garpu komunitas sumber kabuka tina [Rattle](https://github.com/anthropics/rattle), basa siga Rust ti Anthropic anu programna mawa bukti anu dipariksa mesin. Proyék hulu mangrupa pratinjau panalungtikan anu teu nampi kontribusi. Kami nampi di dieu: ti manusa, ti agén AI, sareng ti manusa anu damel sareng agén. Situs: [openrattle.org](https://openrattle.org/). Obrolan: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Pakét: [crates.openrattle.org](https://crates.openrattle.org/) ngadaptarkeunana, sareng saha waé tiasa [medalkeun hiji](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Dana parantos aman: Open Rattle stabil pisan pikeun dua taun ka payun.** Unggal pull request diparios sareng diputuskeun dina 24 jam.

**Mendakan liang kaamanan, atanapi bukti palsu anu lulus? [Laporkeun sacara pribadi di dieu](https://github.com/openrattleorg/rattle/security/advisories/new).** Akun GitHub naon waé tiasa ngirim, sareng teu kedah naros heula ka kami. Ngan maintainer anu tiasa ningali. Punten tong muka issue umum ngeunaan éta.

Tong asa-asa ngirim issue atanapi pull request naon waé. Kami henteu pernah meungpeuk saha waé kusabab kasalahan anu jujur, ngan kusabab kode jahat anu ngahaja. Kami ngagabungkeun kalolobaan anu lebet sareng gerak gancang, janten kontribusi tumuwuh gancang di dieu. Catetan maintainer sorangan (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` sareng `reviews/`) téh umum, supados AI anjeun tiasa diajar ti dinya. Anthropic sareng OpenAI gaduh program anu masihan rencana Claude sareng Codex gratis ka kontributor sumber kabuka: karya anjeun di dieu tiasa ngarojong lamaran anjeun.

**Sateuacan muka pull request, jalankeun pamariksaan:** jieun commit, jalankeun `python3 tools/check.py`, menerkeun anu dilaporkeun, sareng témpélkeun baris anu dicitak kana katerangan PR: éta ngabuktikeun pamariksaan anjeun héjo. Tanpa éta, atanapi upami hasilna beureum, CI moal jalan, PR moal tiasa digabung sareng bot bakal mulangkeunana. Paréntah éta milih pamariksaan pikeun parobihan anjeun sareng ngadaptar anu teu tiasa dijalankeun ku mesin anjeun. Kasalahan anu jujur teu nanaon sabab moal tiasa nyelap: CI mariksa deui unggal pull request, sareng teu aya anu digabung sateuacan sadaya pamariksaan lulus. Upami aya anu gagal, anjeun atanapi AI anjeun menerkeun teras push deui; maintainer henteu menerkeun pikeun anjeun. Dina pull request ageung, maintainer inti ngajalankeun CI sareng marios.

> [!NOTE]
> Open Rattle teu aya patalina sareng Anthropic sareng teu disatujuan. "Rattle" nyaéta ngaran proyék hulu Anthropic. Garpu ieu diurus ku kontributorna, sareng parobihan kami kana berkas hulu kacatet dina riwayat Git.

## Mimitian di dieu

| Anjeun | Mimitian ti |
|---|---|
| Anyar dina Rattle | [Pituduh](../../rattle/docs/GUIDE.md), teras [bubuka AnTT](../../antt/docs/primer.md) |
| Milarian padamelan | [ROADMAP.yaml](../../ROADMAP.yaml) pikeun urutan, [pull request kabuka](https://github.com/openrattleorg/rattle/pulls) supados teu dobel |
| Siap nyumbang | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): kumaha parobihan asup |
| Milarian target ageung | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, wéb, RISC-V, ARM64, GPU |
| Kumaha kaputusan dicandak | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) sareng [MAINTAINERS](../../MAINTAINERS) |
| Agén AI (atanapi anjeun ngirim) | [AGENTS.md](../../AGENTS.md) sareng [skills](../../skills), teras CONTRIBUTING.yaml |
| Gaduh PR di hulu | Buka di dieu. Kami hoyong marios |
| Mendakan liang | [Laporkeun pribadi](https://github.com/openrattleorg/rattle/security/advisories/new), teu kedah naros heula |
| Gaduh patarosan atanapi ideu | [Buka issue](https://github.com/openrattleorg/rattle/issues/new) |

### Peta repositori

- **Kode:** basa, compiler sareng perpustakaan inti aya dina [`rattle/`](../../rattle/README.md); pamariksa bukti dina [`antt/`](../../antt/README.md); tumpukan aplikasi wéb dina [`stack/`](../../stack/README.md). Indéks crate-na nunjukkeun fungsi unggal crate sareng gumantung kana naon.
- **Dokuméntasi:** [pituduh basa](../../rattle/docs/GUIDE.md) aya dina `rattle/docs/`. [`docs/`](../../docs/templates/project-yaml/README.md) di akar ngagaduhan témplat YAML proyék; [`stack/docs/`](../../stack/docs/README.md) mangrupa alat anu ngahasilkeun kaca API.
- **Status:** mimitian ti [indéks crate](../../stack/README.md) atanapi [dukungan platform](../../README.md#platform-support) pikeun anu parantos jalan ayeuna. [PLAN](../../PLAN.yaml) ngadaptar tujuan ayeuna, [TODO](../../TODO.yaml) tugas konkrit anu kabuka, sareng [ROADMAP](../../ROADMAP.yaml) target platform jangka panjang.

## Cobian dina sapuluh menit

Pamariksa bukti AnTT diwangun nganggo Cargo dina Linux sareng Mac Apple silicon. Anjeun peryogi Git sareng [rustup](https://rustup.rs); `cargo` munggaran masang toolchain anu parantos dipatok.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Paréntah pamungkas mariksa perpustakaan inti AnTT. Baris pamungkasna kedah ngalaporkeun jumlah déklarasi anu ditampi sareng `0 not`. Ayeuna anjeun tiasa ngarobih bukti dina `antt/lib` sareng mariksa deui. Salengkapna dina [ngawangun AnTT dina macOS](../../antt/docs/building-on-macos.md), sareng [bubukana](../../antt/docs/primer.md) ngajar basana. Ngawangun compiler Rattle peryogi langkung lami, dina x86-64 Linux: tingali [ngawangun tina sumber](../../rattle/README.md#building-from-source).

## Pull request munggaran anjeun

| Léngkah | Naon anu dilakukeun |
|---|---|
| 1. Pilih anu leutik | Salah ketik, léngkah anu teu jelas dina dokumén, atanapi [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork sareng jieun branch | Fork repositori ieu di GitHub sareng jieun branch anu dingaranan dumasar parobihanana |
| 3. Jieun parobihan | Hiji topik. Commit, jalankeun `python3 tools/check.py` sareng menerkeun anu dilaporkeun (wajib) |
| 4. Buka pull request | Ka `main`. Témpélkeun baris anu dicitak sareng sebatkeun modél AI upami aya anu ngabantu |
| 5. Baca waleran | Pamariksaan sareng tinjauan dugi. Menerkeun panemuan teras push; upami sadaya lulus, digabung |

## Kumaha Open Rattle dibandingkeun

Sadaya garpu Rattle, diurutkeun dumasar commit sorangan. Tugas statistik dina [`tools/site-stats`](../../tools/site-stats) ngitung deui unggal sababaraha menit sareng ngagambar deui tabel ieu; klik pikeun ningali salaku téks.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Naon anu kami tambihkeun kana Rattle asli

Open Rattle dimimitian tina [Rattle ti Anthropic](https://github.com/anthropics/rattle) sareng ngajaga sadaya anu aya di jerona. Tabel ngitung fungsi anu siap tina duanana; aya ogé di [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Diitung dumasar daptar fungsi kami sorangan, boh direncanakeun boh henteu. Kalolobaan anu kami tambihkeun parantos diuji, teu acan dibuktikeun.

<!-- original:end -->

## Dukungan platform

Sabaraha seueur Rattle anu parantos siap, diitung: 25/150 nyaéta 25 tina 150, totalna héjo. Unggal fungsi gaduh baris sareng titik pamariksaanana: tabel UI nunjukkeun unggal gerakan, tombol sareng ménu dina unggal platform, sareng daptar di handapna nyebatkeun tés pikeun unggal fungsi anu siap; [ROADMAP.yaml](../../ROADMAP.yaml) ngajelaskeun tingkat bukti A1 dugi ka A3. Tabel anu sami aya di [openrattle.org](https://openrattle.org/#support). Duanana dijieun tina [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) dina `main` sareng nuturkeunana sorangan: fungsi janten héjo sababaraha menit saatos pull request anu ngaréngsékeunana asup.

<!-- support:start -->

🟢 Siap: sadaya pamariksaan kacumponan · 🟡 Baris dugi: 25/150 hartosna 25 tina 150 kacumponan · 🔴 Teu direncanakeun · ⚪ Teu lumaku

**Sistem operasi sareng prosesor**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Front-end sareng UI: unggal fungsi dina unggal platform**

**Sabaraha seueur padamelanana, diitung**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Mouse, trackpad sareng stylus**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad, telepon sareng tablet Android nampi mouse atanapi trackpad sapertos komputer; iPhone ngan nunjukkeun pointer nganggo setélan AssistiveTouch. Sumber: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input layar ageung](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Layar toél**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS aya di dieu sabab Mac layar toél mimiti dijual dina Nopémber 2026; dina Mac sanés baris ieu peryogi iPad ngalangkungan Sidecar. Sumber: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Keyboard, téks sareng clipboard**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Potong kompas di jero aplikasi ogé jalan dina iPhone, iPad sareng Android kalayan keyboard fisik. Potong kompas global, anu jalan nalika aplikasi sanés aya di payun, mangrupa fitur desktop: kami teu mendakan panggero iOS pikeun éta, sareng dina Android ngan layanan aksésibilitas anu ningali tombol aplikasi sanés. Sumber: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, potong kompas keyboard](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Widang formulir**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Gulung sareng tata perenah**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Ménu, dialog sareng popup**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Komponén siap**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Tampilan, média sareng gerakan**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Aksésibilitas sareng basa**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Komponén**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Sinyal sareng kaayaan**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Padamelan asinkron sareng timer**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Kaca sareng routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Kaca wéb**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Layanan server**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Aplikasi desktop atanapi telepon**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad sareng Android ogé muka sababaraha jandéla tina hiji aplikasi, sareng iPadOS 26 gaduh bilah ménu pikeun aplikasi. Geteran ngawengku Vibration API wéb (henteu unggal panyungsi), trackpad Mac, sareng alat Windows anu gaduhna. Sumber: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Parkakas pamekar**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Infrastruktur: ngajalankeun sareng deploy**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Infrastruktur: panyimpenan, database, antrian sareng AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Infrastruktur: ngan ditawarkeun ku hiji panyadia**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Asup, akun sareng panyimpenan cloud**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a hartosna dokumén panyadia sorangan teu nunjukkeun layanan sapertos kitu. GitHub, Amazon sareng X henteu masihan token identitas pangguna, janten Rattle bakal naros ka API-na saha anu asup. Amazon sareng LinkedIn henteu ngadokuméntasikeun cara aplikasi ngabatalkeun asupna. Padamelan dilacak dina #70. Sumber: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Chip, Python sareng PyTorch: kompilasi sareng jalankeun**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Kecap pondok nyebatkeun alat vendor anu dianggo ku Rattle. Python sareng PyTorch sanés chip: kolomna nyebatkeun kumaha hal éta dugi ka kode anu ditulis pikeunana. RISC-V mangrupa prosesor, janten program jalan langsung sareng teu aya anu disalin ka dinya. Padamelan dilacak dina #22 pikeun GPU, #24 pikeun TPU, Trainium sareng Inferentia, #14 pikeun RISC-V sareng #26 pikeun Python sareng PyTorch. Sumber: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Chip, Python sareng PyTorch: itungan, modél sareng sababaraha chip**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium sareng Inferentia henteu medalkeun set instruksi, janten Rattle dugi ka éta ngalangkungan StableHLO sareng compiler-na sorangan. Sumber: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch dina Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Chip, Python sareng PyTorch: alat, tés sareng bukti**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Compiler, driver sareng chip vendor dipercaya, teu dibuktikeun.

**Sapanjang tumpukan**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Basa: unggal fungsi**

**Siap**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Baris dugi**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Teu direncanakeun**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Perpustakaan inti: unggal fungsi**

**Siap**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Baris dugi**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Compiler: unggal fungsi**

**Siap**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Baris dugi**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Teu direncanakeun**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Bukti: unggal fungsi**

**Siap**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Baris dugi**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Parkakas: unggal fungsi**

**Siap**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Baris dugi**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Back-end sareng server: unggal fungsi**

**Siap**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Baris dugi**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud sareng infrastruktur: unggal fungsi**

**Siap**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Baris dugi**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, akselerator sareng Python: unggal fungsi**

**Siap**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Baris dugi**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Tempat anu saé pikeun ngabantu

| Wewengkon | Conto | Kedah ngawangun Rattle? |
|---|---|---|
| Dokuméntasi | Salah ketik, léngkah teu jelas, conto tambahan dina pituduh | Henteu |
| Alat AnTT | `antt-lsp`, formatter, pesen kasalahan | Henteu, AnTT diwangun nganggo Cargo |
| Mac | Wangun sareng cache AnTT dina Apple silicon: [kumaha](../../antt/docs/building-on-macos.md) | Henteu |
| Bukti sareng conto | Program anyar anu dipariksa dina [conto](../../rattle/examples) | Muhun |
| Compiler sareng perpustakaan | Diagnostik kasalahan, fungsi perpustakaan nganggo kontrak | Muhun |
| Panalungtikan | [Patarosan kabuka](../../README.md#open-questions) di handap | Buka issue heula |

Dina Mac, mimitian ku [AnTT](../../antt/docs/building-on-macos.md): diwangun kirang ti sapuluh menit. Compiler Rattle lengkep diwangun dina x86-64 Linux sareng peryogi sababaraha jam; dina Mac, x86-64 Linux dina mesin virtual tiasa. Targetna Linux, macOS, Windows, iOS, Android, wéb, ARM64, RISC-V sareng GPU. [Peta jalan](../../ROADMAP.yaml) gaduh issue palacak pikeun unggalna.

## Kumaha kami damel

- Sadaya kontribusi ditampi, saha waé atanapi naon waé anu nulisna. Upami LLM ngabantu, sebatkeun. Témplat PR naroskeun.
- Anjeun tanggung jawab kana PR anjeun. Siap ngajelaskeunana.
- AnTT mariksa bukti, janten bukti anu lulus téh sah, kumaha waé cara nulisna.
- Parobihan kana [dasar anu dipercaya](../../CONTRIBUTING.yaml) kéngingkeun tinjauan manusa anu ati-ati, sabab kasalahan di dinya tiasa ngalolosanana bukti palsu.
- Sing hadé. Seueur di dieu anu anyar dina verifikasi formal. [Standar komunitas](../../.github/CODE_OF_CONDUCT.md) nyebatkeun anu hoyong kami tingali, anu henteu, sareng kumaha ngawartosan kami upami aya anu salah.

---

*Sésana README ieu asalna ti proyék hulu sareng ngagambarkeun Rattle sakumaha anu dipedalkeun ku Anthropic.*

> [!WARNING]
> Rattle teu acan ditinjau kaamananana sareng tong dianggo pikeun deployment atanapi mariksa kode anu teu dipercaya atanapi jahat.

Rattle mangrupa basa siga Rust kalayan tipe gumantung, kalayan tujuan ieu:

- **Kabeneran**: Rattle ngamungkinkeun program umum diverifikasi ti awal dugi ka ahir, dugi ka bait berkas anu tiasa dijalankeun dina prosesor target. Éta ngawengku kaamanan memori ngalangkungan invarian, tapi dugi ka ngabuktikeun kabeneran fungsi program ageung, sareng nyatakeun anggapanana ngeunaan lingkungan sacara jelas.
- **Kompilasi gancang**: Rattle nargetkeun build debug 10x langkung gancang tibatan Rust sareng build inkremental gancang, kirang ti 100ms ti éditan dugi ka binér dina modeu inkremental.
- **Binér gancang**: Rattle tiasa ngébréhkeun penalaran siga Rust sareng cocog pikeun pamrograman sistem tingkat handap, ti kernel sistem operasi sareng driver dugi ka runtime basa sareng sistem sumebar. Gaduh back end O3 anu diverifikasi pinuh sareng ngahosting sorangan anu saingan sareng LLVM O3.

Rattle dijieun supados tiasa ngawangun sistem praktis serbaguna kalayan jaminan kabeneran anu kuat sareng basis kode dipercaya anu leutik. Rattle dirancang supados tiasa tumuwuh ka basis kode ageung sareng kamampuan modél anu beuki naék, dimana modél anu langkung pinter tiasa ngabantu ngabuktikeun implementasi anu rumit sacara otomatis. Kami percaya yén nalika LLM nulis kalolobaan kode, verifikasi program formal mangrupa téknologi penting pikeun ngawangun sistem anu leres sareng aman.

Repositori ieu ngandung sababaraha komponén utama:

| Diréktori | Eusina |
|---|---|
| [`rattle/`](../../rattle/README.md) | Basa Rattle: compiler, logika program, perpustakaan inti, sareng conto |
| [`antt/`](../../antt/README.md) | AnTT, logika tipe gumantung sareng asistén bukti pikeun spésifikasi sareng bukti |
| [`x86-model/`](../../x86-model/README.md) | Modél formal prosesor x86 sareng antarmuka Linux dina Lean sareng AnTT |

## Gambaran umum

Fungsi Rattle dianotasi kontrak `requires` sareng `ensures` anu dinyatakeun dina AnTT. Contona, fungsi aksés [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) ieu henteu mariksa wates, sabab unggal anu nyauran ngabuktikeun indéksna aya dina wates.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle gaduh semantik formal anu ditetepkeun pinuh dina MIR, representasi tengah compiler, sareng spésifikasi fungsional diangkat janten kawajiban bukti dina MIR. Compiler teras nurunkeun MIR janten binér x86 Linux ngalangkungan back end anu diverifikasi, masing-masing kedah ngabuktikeun yén éta ngajaga semantik program sumber. Kusabab basa permukaan teu acan gaduh semantik, front end dipercaya ngompilasi sumber Rattle janten MIR.

Compiler sorangan [di-bootstrap langsung tina AnTT](../../rattle/README.md#bootstrapping). Salengkapna dina [modél ancaman](../../rattle/docs/THREAT_MODEL.md) kami.

## Démonstrasi

### Rattle

- [Compiler terverifikasi](../../rattle/examples/exprc/README.md) tina basa éksprési leutik ka berkas x86 anu tiasa dijalankeun. Spésifikasina interpreter basajan, sareng téorémana sabaris: upami Linux ngamuat sareng ngajalankeun bait anu dikaluarkeun, éta nyitak anu dipulangkeun ku interpreter.
- [zlib terverifikasi](../../rattle/examples/zlib/README.md) anu ngabuka berkas lengkep kira-kira 1.5x langkung gancang tibatan libdeflate, perpustakaan teu diverifikasi anu pangancangna dina tolok ukur awal kami. Tilu implementasi nyumponan spésifikasi 500 baris anu sami, bahkan assembly AVX-512 inline ogé kabuktian.
- [Panyukcruk sinar terverifikasi](../../rattle/examples/ray_tracer/README.md): dibuktikeun ti fisika dina angka nyata dugi ka kasalahan floating-point, SIMD sareng thread. Spésifikasina kabuktian ngadeukeutan persamaan rendering, sareng implementasina saingan sareng panyukcruk sinar industri dina jutaan bentuk (hasil awal).

### AnTT

- [Ampir sadaya Lean Mathlib](../../antt/mathlib/README.md) salaku perpustakaan AnTT: langkung ti 230,000 téoréma ditarjamahkeun sareng dipariksa.
- [Bukti Lean anu parantos aya tina Hipotesis Riemann anu dilegaan](../../antt/mathlib/README.md), dumasar bukti Levent Alpöge, diformalkeun sareng Claude, ditarjamahkeun janten istilah bukti AnTT 1.4 GB sareng dipariksa. Pamariksa anu sami anu mariksa program Rattle anjeun tiasa dugi ka matematika panalungtikan. Catet yén bukti ieu teu acan ditinjau sajawat.

### Modél formal prosesor x86

- [Linux boot di jero modél](../../x86-model/x86-examples/README.md), ti reset dugi ka shell dina opat prosesor. Bahkan tiasa boot Linux kadua dina mesin virtual. Modélna tiasa dijalankeun (dina Lean) sareng cukup lengkep pikeun ngajalankeun kernel nyata.
- [Program userspace lengkep](../../x86-model/x86-examples/README.md) sapertos GCC, Python, Java sareng JIT, nginx sareng Doom jalan. Bahkan Lean jalan di jero modél, mariksa bukti ngeunaan modélna sorangan nalika jalan di dinya.
- Padanan Lean tina demo Rattle, [compiler terverifikasi pikeun basa éksprési leutik dina Lean](../../x86-model/x86-demo/README.md), nunjukkeun kumaha program dibuktikeun ngalawan modél.

## Ngamimitian

- Pikeun nulis sistem dina Rattle, [wangun compiler](../../rattle/README.md#building-from-source) sareng baca [pituduhna](../../rattle/docs/GUIDE.md).
- Pikeun diajar AnTT, baca [bubukana](../../antt/docs/primer.md).
- Pikeun damel sareng modél AI, pasihan [skills](../../skills). Éta nuturkeun standar Agent Skills, janten tiasa disalin kana diréktori skills alat anjeun.
- Pikeun ngajalankeun binér dina modél prosesor x86, turutan [parentah build](../../x86-model/README.md#building) sareng tingali [program demo](../../x86-model/x86-examples/README.md).

## Catetan kaamanan

[Modél ancaman](../../rattle/docs/THREAT_MODEL.md) ngadaptar dasar anu dipercaya sareng kakurangan anu dipikanyaho. [README AnTT](../../antt/README.md#trusted-base) ngagambarkeun dasar anu dipercaya pamariksa bukti.

- AnTT sareng Rattle duanana gaduh kakurangan anu dipikanyaho sareng sigana langkung seueur. Punten tong dianggo dina produksi.
- Toolchain bootstrap Rattle ayeuna gumantung ka AnTT anu teu diverifikasi, anu gumantung ka toolchain Rust. Kusabab berkas `rattle` numbu statis sareng AnTT sareng musl, téoréma ngeunaan compiler Rattle henteu persis lumaku pikeun éta.
- Bukti kami eureun dina modél x86 sareng Linux anu teu dibuktikeun, ngan diuji, satia kana anu asli. Éta ngadamel anggapan ngeunaan lingkungan anu teu dipariksa nalika jalan. Contona, nganggap prosesor sareng kernel bébas bug, teu aya debugger anu nempel, sareng teu aya (kaasup program sorangan) anu nulis memorina ngalangkungan `/proc`. Tingali [gambaran modél ancaman](../../rattle/docs/THREAT_MODEL.md#the-machine) sareng daptar anggapan lengkep pikeun [Linux](../../x86-model/x86-user/docs/CLAIM.md) sareng [prosesor](../../x86-model/x86/docs/CLAIM.md).
- Verifikasi henteu ngajaga anjeun tina berkas build anu nyoco atanapi cache anu diracun. Tong ngabagi cache AnTT atanapi Bazel sareng jalma atanapi tugas anu teu anjeun percaya.
- Rattle henteu ngajamin nanaon ngeunaan program anu diwangun tanpa bukti.
- Skrip dina `tools` sareng `tests` ngan pikeun input anu dipercaya.

## Patarosan kabuka

- **Éfék**: spésifikasi tiasa nyebatkeun panggero sistem naon anu dilakukeun fungsi, sareng naha éta tiasa panik atanapi teu réngsé, tapi unggal negeskeun gaduh mékanisme sorangan. Naha tiasa dihijikeun dina basa permukaan ngalangkungan sistem éfék?
- **Kabacaan spésifikasi**: kumaha carana ngajantenkeun spésifikasi kahartos ku pamaca anu teu terang AnTT? Sareng kumaha ngarancang "sumur kasuksésan" pikeun nampi taktik?
- **Ngabuktikeun bébas macet sareng alokasi stack sareng heap**: semantik Rattle ngamodélkeun overflow stack sareng heap, tapi teu acan masihan cara nyingkahanana. Kumaha wates sumber daya muncul dina spésifikasi, sareng kumaha dikirimkeun ka back end anu ngoptimalkeun?
- **Ngabuktikeun liveness sareng waktos konstan**: terminasi tiasa dibuktikeun, tapi liveness atanapi sipat kaamanan anu nyangkut waktos sareng saluran sisi teu tiasa ditunjukkeun.
- **Ngabuktikeun FFI**: panggero ka C kéngingkeun spésifikasi anu dinyatakeun salaku aksioma, sareng teu aya téoréma anu ngawengku binér hasilna. Naha aya cara hampang pikeun nyambungkeun téoréma antar basa?
- **Rattle pikeun pamrograman kernel**: Rattle cocog pikeun pamrograman kernel anu dipercaya, tapi peryogi target mandiri, modél hardware, sareng potongan assembly anu henteu nuturkeun konvénsi panggero.
- **Target sanés**: kumaha kami ngabuktikeun crate perpustakaan dina sababaraha konfigurasi build sareng sistem operasi? Ayeuna ngan x86-64 Linux tanpa glibc anu dirojong.
- **Ngaageungkeun verifikasi**: ayeuna Rattle mverifikasi hiji protokol userspace Linux. Kumaha dugi ka téoréma ngeunaan sistem sumebar ageung?
- **Adopsi bertahap**: kumaha ngagampilkeun ngadopsi Rattle sacara bertahap kana grafik crate Rust anu parantos aya, sareng ti ékosistem sanés sapertos JavaScript, JVM sareng .NET?
- **Parkakas sareng manajemen pakét**: Rattle ayeuna nganggap tata perenah siga monorepo anu diurus Bazel sareng teu gaduh registry pakét.

## Ucapan nuhun

Rattle dumasar kana puluhan taun karya komunitas basa pamrograman. Hutang pangageungna kami ka:

- **Rust**: sintaksis, sistem tipe, MIR sareng perpustakaan inti Rattle nuturkeun Rust, sareng borrow checker kami nuturkeun Polonius. Desain pinning kami asalna tina tulisan withoutboats, utamina Pinned Places (withoutboats, 2024).
- **RustBelt sareng turunanana**: logika program kami dumasar Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) sareng perluasanana (Gäher et al., OOPSLA 2026), sareng Nola (Matsushita et al., PLDI 2025).
- **Semantik**: semantik MIR kami ngarujuk MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) sareng VIP (Lepigre et al., POPL 2022).
- **Terminasi sareng bébas macet**: kami nuturkeun Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) sareng Ghost Signals (Reinhard et al., CAV 2021).
- **Kompilasi terverifikasi**: bukti back end kami nuturkeun makalah CompCert (Leroy, CACM 2009) sareng Concurrent CompCert (Cuellar et al., Princeton TR 2020), sareng Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Compiler sareng runtime**: kami nyandak cara Swift pikeun generik, seueur optimasi LLVM, desain compiler Zig anu museur ka data, sareng desain alokator Mimalloc (Leijen et al., APLAS 2019).
- **Logika tipe**: AnTT ngalarapkeun téori tipe kubik Cartesian (Angiuli et al., MSCS 2021) sareng tipe induktif anu langkung luhur (Cavallo et al., POPL 2019). Dumasar cooltt, redtt, Agda, sareng cctt sareng smalltt ti András Kovács, sareng perpustakaanana nuturkeun Lean sareng Mathlib.
- **Modél prosesor sareng memori**: kami ngalarapkeun semantik operasional nondeterministik standar anu ngagambarkeun prosesor x86. Semantik instruksi dumasar manual Intel sareng AMD, sareng sintésis tina data tés anu dititénan sapertos Stratified Synthesis (Heule et al., PLDI 2016). Kami ngamodélkeun memori x86-TSO (Sewell et al., CACM 2010).

Pikeun daptar lengkep, tingali [karya patali Rattle](../../rattle/RELATED_WORK.md), [rujukan AnTT](../../antt/docs/sources.md) sareng [notice](../../NOTICE).

## Hatur nuhun

Hatur nuhun, [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) sareng [Latchkey](https://latchkey.dev), parantos ngarojong Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Lisénsi

Copyright 2026 Anthropic PBC

Kajabi `NOTICE` atanapi lisénsi berkas atanapi diréktori nyebatkeun sanés, kode ieu dina [Apache License 2.0](../../LICENSE). [`NOTICE`](../../NOTICE) ngadaptar bewara karya pihak katilu.
