# Open Rattle: Rattle sumber terbuka yang boleh anda sumbangkan

<!-- intro:start -->
Open Rattle ialah fork sumber terbuka komuniti bagi Rattle, bahasa pengaturcaraan seperti Rust yang programnya membawa bukti yang disemak mesin.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Penaja:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Jadi penaja →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Selamat datang!** Open Rattle ialah fork sumber terbuka komuniti bagi [Rattle](https://github.com/anthropics/rattle), bahasa seperti Rust daripada Anthropic yang programnya disertai bukti yang disemak mesin. Projek asal ialah pratonton penyelidikan yang tidak menerima sumbangan. Kami menerimanya: daripada manusia, ejen AI, dan orang yang bekerja dengan ejen. Laman web: [openrattle.org](https://openrattle.org/). Sembang: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Pakej: [crates.openrattle.org](https://crates.openrattle.org/) menyenaraikannya; sesiapa boleh [menerbitkan pakej sendiri](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Pembiayaan terjamin: Open Rattle mampan sepenuhnya untuk dua tahun akan datang.** Setiap pull request disemak dan diputuskan dalam masa 24 jam.

**Menemui lubang keselamatan atau bukti palsu yang lulus? [Laporkan di sini secara peribadi](https://github.com/openrattleorg/rattle/security/advisories/new).** Mana-mana akaun GitHub boleh menghantar laporan, dan anda tidak perlu bertanya kami dahulu. Hanya penyelenggara yang melihatnya. Jangan buka isu awam untuknya.

Jangan segan menghantar sebarang isu atau pull request. Kami tidak pernah menyekat sesiapa kerana kesilapan jujur, hanya kerana kod yang sengaja berniat jahat. Kami menggabungkan kebanyakan yang masuk dan bergerak pantas, jadi sumbangan cepat terkumpul di sini. Nota penyelenggara (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` dan `reviews/`) adalah awam, jadi AI anda boleh belajar daripadanya. Anthropic dan OpenAI mempunyai program yang memberi penyumbang sumber terbuka pelan Claude dan Codex percuma: kerja anda di sini boleh menyokong permohonan anda.

**Sebelum membuka pull request, jalankan semakan:** buat commit, jalankan `python3 tools/check.py`, baiki apa yang dilaporkannya, dan tampal baris yang dicetaknya ke dalam huraian PR: ia mengisytiharkan semakan anda hijau. Tanpanya, atau dengan keputusan merah, CI tidak dijalankan, PR tidak boleh digabungkan dan bot mengembalikannya. Arahan itu memilih semakan mengikut apa yang anda ubah dan mencetak apa yang komputer anda tidak dapat jalankan. Kesilapan jujur tidak mengapa, kerana ia tidak akan lulus: CI menyemak setiap pull request sekali lagi dan tiada apa digabungkan sehingga setiap semakan lulus. Apabila satu gagal, anda atau AI anda membaikinya dan menghantar semula; penyelenggara tidak membaikinya untuk anda. Penyelenggara utama menjalankan CI pada pull request yang menyentuh teras, dan menyemaknya.

> [!NOTE]
> Open Rattle tidak bergabung dengan atau disokong oleh Anthropic. “Rattle” ialah nama projek asal Anthropic. Fork ini dikendalikan oleh penyumbangnya, dan perubahan kami pada fail asal ada dalam sejarah Git.

## Mula di sini

| Anda | Mula dengan |
|---|---|
| Baharu dengan Rattle | [Panduan](../../rattle/docs/GUIDE.md), kemudian [pengenalan AnTT](../../antt/docs/primer.md) |
| Mencari kerja untuk dibuat | Lihat [ROADMAP.yaml](../../ROADMAP.yaml) untuk urutan, dan [pull request terbuka](https://github.com/openrattleorg/rattle/pulls) supaya kerja tidak berganda |
| Sedia menyumbang | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): bagaimana perubahan diterima |
| Mencari matlamat besar | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, web, RISC-V, ARM64, GPU |
| Cara keputusan dibuat | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) dan [MAINTAINERS](../../MAINTAINERS) |
| Ejen AI (atau memandunya) | [AGENTS.md](../../AGENTS.md) dan [skills](../../skills), kemudian CONTRIBUTING.yaml |
| Ada PR untuk projek asal | Buka di sini. Kami gembira menyemaknya |
| Menemui lubang keselamatan | [Laporkan secara peribadi](https://github.com/openrattleorg/rattle/security/advisories/new), tidak perlu bertanya dahulu |
| Ada soalan atau idea | [Buka isu](https://github.com/openrattleorg/rattle/issues/new) |

### Peta repositori

- **Kod:** [`rattle/`](../../rattle/README.md) mengandungi bahasa, penyusun dan pustaka standard; [`antt/`](../../antt/README.md) ialah penyemak bukti; [`stack/`](../../stack/README.md) ialah tindanan aplikasi web. Indeks cratesnya menunjukkan fungsi setiap satu dan kebergantungannya.
- **Dokumentasi:** [Panduan bahasa](../../rattle/docs/GUIDE.md) ada dalam `rattle/docs/`. [`docs/`](../../docs/templates/project-yaml/README.md) akar mengandungi templat YAML projek; [`stack/docs/`](../../stack/docs/README.md) ialah alat yang menjana halaman API.
- **Status:** Mula dengan [indeks crates](../../stack/README.md) atau [sokongan platform](../../README.md#platform-support) untuk melihat apa yang berfungsi sekarang. [PLAN](../../PLAN.yaml) menyenaraikan matlamat semasa, [TODO](../../TODO.yaml) tugas terbuka yang konkrit, dan [ROADMAP](../../ROADMAP.yaml) matlamat platform jangka panjang.

## Cuba dalam sepuluh minit

AnTT, penyemak bukti, dibina dengan Cargo pada Linux dan Mac Apple silicon. Anda perlukan Git dan [rustup](https://rustup.rs); larian `cargo` pertama memasang rantaian alat yang ditetapkan.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Arahan terakhir menyemak pustaka standard AnTT. Baris terakhirnya patut melaporkan berapa banyak pengisytiharan diterima, dan `0 not`. Kini anda boleh mengubah bukti dalam `antt/lib` dan menyemaknya semula. [Membina AnTT pada macOS](../../antt/docs/building-on-macos.md) ada butirannya, dan [pengenalan](../../antt/docs/primer.md) mengajar bahasanya. Penyusun Rattle mengambil masa lebih lama untuk dibina, pada x86-64 Linux: lihat [membina daripada sumber](../../rattle/README.md#building-from-source).

## Pull request pertama anda

| Langkah | Apa perlu dibuat |
|---|---|
| 1. Pilih sesuatu yang kecil | Salah taip, langkah dokumen yang tidak jelas, atau [isu pertama yang baik](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork dan cawangan | Fork repositori di GitHub dan buat cawangan yang dinamakan mengikut perubahan |
| 3. Buat perubahan | Satu topik. Commit, `python3 tools/check.py`, dan baiki apa yang dilaporkan (wajib) |
| 4. Buka pull request | Ke `main`. Tampal baris yang dicetak ke dalam templat dan nyatakan model AI yang membantu |
| 5. Baca balasan | Semakan dan ulasan menyusul. Baiki dan hantar lagi; digabungkan apabila semuanya lulus |

## Perbandingan Open Rattle

Semua fork Rattle mengikut commit sendiri. Tugas statistik dalam [`tools/site-stats`](../../tools/site-stats) mengira semula dan melukis semula jadual ini setiap beberapa minit; klik untuk jadual yang sama dalam teks.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Apa yang kami tambah pada Rattle asal

Open Rattle datang daripada [Rattle oleh Anthropic](https://github.com/anthropics/rattle) dan mengekalkan semua yang ada padanya. Jadual ini mengira ciri yang siap bagi kedua-duanya; ia juga ada di [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Dikira mengikut senarai ciri kami, yang dirancang atau tidak. Kebanyakan yang kami tambah telah diuji, belum dibuktikan.

<!-- original:end -->

## Sokongan platform

Berapa banyak Rattle telah siap: 25/150 bermaksud 25 daripada 150 siap, dan kiraan penuh berwarna hijau. Setiap ciri mempunyai baris dan titik semaknya sendiri: jadual UI menunjukkan setiap klik, kekunci dan menu pada setiap platform, dan senarai di bawahnya menamakan ujian bagi setiap ciri yang siap; [ROADMAP.yaml](../../ROADMAP.yaml) menerangkan tahap bukti A1 hingga A3. Jadual yang sama ada di [openrattle.org](https://openrattle.org/#support). Kedua-duanya dibina daripada [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) pada `main` dan mengikutinya dengan sendiri: ciri bertukar hijau beberapa minit selepas pull request yang menyiapkannya digabungkan.

<!-- support:start -->

🟢 Siap: semua titik semak dipenuhi · 🟡 Sedang dibuat: 25/150 bermaksud 25 daripada 150 siap · 🔴 Tidak dirancang · ⚪ Tidak berkenaan

**Sistem pengendalian dan pemproses**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Frontend dan UI: setiap ciri pada setiap platform**

**Berapa banyak berfungsi, dikira**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Tetikus, pad sentuh dan pen**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad serta telefon dan tablet Android menerima tetikus atau pad sentuh seperti komputer; iPhone hanya menunjukkan penuding melalui tetapan AssistiveTouch. Sumber: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Skrin sentuh**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS ada di sini kerana Mac skrin sentuh mula dijual pada November 2026; pada Mac lain baris ini memerlukan iPad yang disambung melalui Sidecar. Sumber: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Papan kekunci, teks dan papan keratan**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Pintasan dalam aplikasi turut berfungsi pada iPhone, iPad dan Android dengan papan kekunci perkakasan. Pintasan global, yang berfungsi semasa aplikasi lain di hadapan, adalah untuk sistem desktop: kami tidak menemui panggilan untuknya pada iOS, dan pada Android hanya perkhidmatan kebolehcapaian melihat kekunci untuk aplikasi lain. Sumber: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Medan borang**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Tatal dan susun atur**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Menu, dialog dan pop timbul**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Komponen sedia guna**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Rupa, media dan animasi**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Kebolehcapaian dan bahasa**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Komponen**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Isyarat dan keadaan**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Kerja tak segerak dan pemasa**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Halaman dan penghalaan**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Halaman web**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Fungsi pelayan**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Aplikasi pada komputer atau telefon**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad dan Android juga membuka beberapa tetingkap satu aplikasi, dan iPadOS 26 memberi aplikasi bar menu. Getaran termasuk Vibration API web (bukan dalam setiap pelayar), pad sentuh Mac dan peranti Windows yang menyokongnya. Sumber: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Alat pembangun**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Infrastruktur: menjalankan dan menggunakan**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Infrastruktur: storan, pangkalan data, baris gilir dan AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Infrastruktur: hanya satu penyedia memilikinya**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Log masuk, akaun dan simpan ke awan**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a bermaksud dokumentasi penyedia tidak menyenaraikan perkhidmatan itu. GitHub, Amazon dan X tidak mengeluarkan token ID untuk pengguna, jadi Rattle akan bertanya API mereka siapa yang log masuk. Amazon dan LinkedIn tidak mendokumenkan cara membatalkan akses daripada program. Kerja ini dijejaki dalam #70. Sumber: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Cip, Python dan PyTorch: susun dan jalankan**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Perkataan kecil menamakan alat pembuat itu sendiri yang akan digunakan Rattle. Python dan PyTorch bukan cip: lajurnya menyatakan bagaimana perkara yang sama sampai kepada kod yang ditulis dengannya. RISC-V ialah pemproses, jadi program berjalan terus padanya dan tiada apa disalin kepadanya. Kerja ini dijejaki dalam #22 untuk GPU, #24 untuk TPU, Trainium dan Inferentia, #14 untuk RISC-V, dan #26 untuk Python dan PyTorch. Sumber: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Cip, Python dan PyTorch: matematik, model dan banyak cip**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium dan Inferentia tidak menerbitkan set arahannya, jadi Rattle mencapainya melalui StableHLO dan penyusun mereka sendiri. Sumber: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Cip, Python dan PyTorch: alat, ujian dan bukti**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Penyusun, pemacu dan cip pembuat dipercayai, tidak dibuktikan.

**Merentas tindanan**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Bahasa: setiap ciri**

**Siap**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Sedang dibuat**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Tidak dirancang**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Pustaka standard: setiap ciri**

**Siap**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Sedang dibuat**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Penyusun: setiap ciri**

**Siap**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Sedang dibuat**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Tidak dirancang**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Bukti: setiap ciri**

**Siap**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Sedang dibuat**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Alat: setiap ciri**

**Siap**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Sedang dibuat**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend dan pelayan: setiap ciri**

**Siap**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Sedang dibuat**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Awan dan infrastruktur: setiap ciri**

**Siap**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Sedang dibuat**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, pemecut dan Python: setiap ciri**

**Siap**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Sedang dibuat**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Di mana boleh membantu

| Bidang | Contoh | Perlu membina Rattle? |
|---|---|---|
| Dokumentasi | Salah taip, langkah tidak jelas, lebih banyak contoh dalam panduan | Tidak |
| Alat AnTT | `antt-lsp`, pemformat, mesej ralat | Tidak, AnTT dibina dengan Cargo |
| Mac | AnTT dibina dan dicache pada Apple silicon: [cara](../../antt/docs/building-on-macos.md) | Tidak |
| Bukti dan contoh | Program baharu yang disahkan antara [contoh](../../rattle/examples) | Ya |
| Penyusun dan pustaka | Diagnostik, fungsi pustaka dengan kontrak | Ya |
| Penyelidikan | [Soalan terbuka](../../README.md#open-questions) di bawah | Buka isu dahulu |

Pada Mac, mula dengan [AnTT](../../antt/docs/building-on-macos.md): ia dibina dalam kira-kira sepuluh minit. Penyusun Rattle penuh dibina pada x86-64 Linux dan mengambil masa berjam-jam; mesin maya x86-64 Linux membantu pada Mac. Sasarannya ialah Linux, macOS, Windows, iOS, Android, web, ARM64, RISC-V dan GPU. [Peta jalan](../../ROADMAP.yaml) mempunyai isu penjejakan untuk setiap satu.

## Cara kami bekerja

- Setiap sumbangan dialu-alukan, tidak kira siapa atau apa yang menulisnya. Nyatakan jika LLM membantu. Templat PR bertanya.
- Anda bertanggungjawab atas PR anda. Bersedia untuk menerangkannya.
- AnTT menyemak bukti, jadi bukti yang lulus adalah sah walau bagaimanapun ia ditulis.
- Perubahan pada [asas dipercayai](../../CONTRIBUTING.yaml) mendapat semakan manusia yang teliti, kerana satu kesilapan di situ boleh membenarkan bukti palsu lulus.
- Bersikap baik. Ramai di sini baharu dalam pengesahan formal. [Peraturan komuniti](../../.github/CODE_OF_CONDUCT.md) kami menyatakan apa yang kami suka lihat, apa yang patut dielakkan, dan cara memberitahu kami apabila ada yang tidak kena.

---

*Selebihnya README ini daripada projek asal, dan menerangkan Rattle seperti yang dikeluarkan Anthropic.*

> [!WARNING]
> Rattle belum diaudit keselamatannya, maka ia tidak patut digunakan untuk menggunakan atau mengesahkan kod yang tidak dipercayai atau berniat jahat.

Rattle ialah bahasa seperti Rust dengan jenis bersandar, dengan matlamat berikut:

- **Ketepatan**: Rattle membolehkan pengesahan hujung ke hujung bagi program kegunaan umum hingga ke bait fail boleh laksana pada pemproses sasaran. Ia merangkumi keselamatan memori secara lalai, tetapi berkembang hingga bukti ketepatan fungsian bagi sistem besar dan menyatakan dengan jelas andaian tentang persekitaran.
- **Penyusunan pantas**: Rattle menyasarkan binaan debug 10 kali lebih pantas daripada Rust dan binaan tokokan yang pantas, kurang 100ms dari suntingan ke binari dalam mod tokokan.
- **Binari pantas**: Rattle seekspresif Rust dan sesuai untuk pengaturcaraan sistem aras rendah, daripada kernel OS dan pemacu hingga runtime bahasa dan sistem teragih. Ia mempunyai backend O3 yang disahkan sepenuhnya dan disusun sendiri, yang bersaing dengan LLVM O3.

Kami membina Rattle untuk membolehkan pembangunan program kegunaan umum berprestasi tinggi dengan jaminan ketepatan yang kukuh dan asas dipercayai yang agak kecil. Reka bentuknya patut berskala kepada pangkalan kod besar dan seiring kecerdasan model, di mana model lebih pintar membantu memekanikkan bukti bagi pelaksanaan yang semakin rumit. Kami percaya pengesahan formal program ialah teknologi penting untuk pembangunan perisian yang betul dan selamat apabila LLM menulis kebanyakan kod.

Repositori ini mengandungi beberapa artifak utama:

| Direktori | Kandungan |
|---|---|
| [`rattle/`](../../rattle/README.md) | Bahasa Rattle: penyusun, logik program, pustaka standard dan contoh |
| [`antt/`](../../antt/README.md) | AnTT, teori jenis bersandar dan pembantu bukti tempat kontrak dan bukti ditulis |
| [`x86-model/`](../../x86-model/README.md) | Model formal pemproses x86 dan proses Linux dalam Lean dan AnTT |

## Gambaran keseluruhan

Fungsi Rattle dianotasi dengan kontrak `requires` dan `ensures` yang dinyatakan dalam AnTT. Contohnya, capaian [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) ini tiada semakan sempadan, kerana setiap pemanggil membuktikan indeks berada dalam sempadan.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle mempunyai semantik formal yang ditakrifkan sepenuhnya di atas MIRnya, perwakilan perantaraan penyusun, dan kontrak fungsi diangkat menjadi kewajipan bukti ke atas MIRnya. Penyusun kemudian menurunkan MIR ke fail boleh laksana x86 Linux melalui backend yang disahkan, dan setiap satu mesti membuktikan ia mengekalkan semantik program asal. Memandangkan bahasa permukaan belum mempunyai semantik yang ditakrifkan, terjemahan kod sumber Rattle ke MIR dipercayai. 

Penyusun itu sendiri [dibootstrap terus daripada AnTT](../../rattle/README.md#bootstrapping). Lihat lagi dalam [model ancaman](../../rattle/docs/THREAT_MODEL.md).

## Demo

### Rattle

- [Penyusun yang disahkan](../../rattle/examples/exprc/README.md) daripada bahasa ungkapan kecil kepada fail boleh laksana x86. Spesifikasinya hanyalah penterjemah, dan teoremnya satu baris: apabila Linux memuat dan menjalankan bait yang dikeluarkan, ia mencetak apa yang dikembalikan penterjemah.
- [zlib yang disahkan](../../rattle/examples/zlib/README.md) yang menyahmampat seluruh fail kira-kira 1.5 kali lebih pantas daripada libdeflate, pustaka tidak disahkan terpantas dalam pengukuran awal kami. Tiga pelaksanaan memenuhi spesifikasi 500 baris yang sama, dan assembler AVX-512 sebaris juga terbukti.
- [Penjejak sinar yang disahkan](../../rattle/examples/ray_tracer/README.md), dibuktikan daripada fizik atas nombor nyata hingga titik terapung, SIMD dan bebenang. Spesifikasinya terbukti menumpu kepada persamaan pemaparan, dan pelaksanaannya bersaing dengan penjejak sinar industri pada berjuta bentuk (awalan).

### AnTT

- [Hampir semua Mathlib Lean](../../antt/mathlib/README.md) sebagai pustaka AnTT: lebih 230,000 teorem, diterjemah dan disemak.
- [Bukti Lean sedia ada bagi hipotesis Riemann umum](../../antt/mathlib/README.md), berdasarkan bukti Levent Alpöge dengan Claude, dipindahkan ke 1.4 GB istilah bukti AnTT dan disemak. Penyemak yang sama yang mengesahkan program Rattle anda berskala kepada matematik penyelidikan. Perhatikan bahawa bukti ini belum melalui semakan rakan sebaya.

### Model formal pemproses x86

- [Linux boot pada model itu](../../x86-model/x86-examples/README.md), daripada set semula hingga shell pada empat pemproses. Ia juga boleh boot Linux kedua dalam mesin maya. Model ini boleh dilaksanakan (dalam Lean) dan cukup lengkap untuk kernel sebenar.
- [Seluruh aplikasi pengguna](../../x86-model/x86-examples/README.md) seperti GCC, Python, Java dengan JIT, nginx dan Doom berjalan. Malah Lean berjalan pada model itu, menyemak bukti tentang model itu sambil ia sendiri berjalan padanya.
- [Penyusun yang disahkan bagi bahasa ungkapan kecil dalam Lean](../../x86-model/x86-demo/README.md), rakan kepada versi Rattle, menunjukkan cara membuktikan program terhadap model itu.

## Mula

- Jika anda mahu menulis program Rattle, [bina penyusun](../../rattle/README.md#building-from-source) dan baca [panduan](../../rattle/docs/GUIDE.md).
- Jika anda mahu belajar AnTT, baca [pengenalan](../../antt/docs/primer.md).
- Untuk bekerja dengan model AI, berikan [skills](../../skills) kepadanya. Ia dalam format Agent Skills, jadi anda boleh menyalinnya ke folder skills alat anda.
- Untuk menjalankan binari pada model pemproses x86, ikut [panduan binaan](../../x86-model/README.md#building) dan lihat [contoh aplikasi](../../x86-model/x86-examples/README.md).

## Pertimbangan keselamatan

[Model ancaman](../../rattle/docs/THREAT_MODEL.md) menyenaraikan asas dipercayai dan lubang yang diketahui. [README AnTT](../../antt/README.md#trusted-base) menerangkan asas dipercayai penyemak.

- AnTT dan Rattle mempunyai lubang yang diketahui, dan mungkin ada lagi. Jangan gunakan mana-mana dalam pengeluaran.
- Rantaian alat bootstrap Rattle bergantung pada AnTT, yang belum disahkan dan sendiri menggunakan rantaian alat Rust. Teorem tentang penyusun Rattle tidak berpindah secara ketat kepada fail boleh laksana `rattle`, kerana ia memaut AnTT dan musl secara statik.
- Bukti kami berhenti pada model x86 dan Linux, yang padanannya dengan yang sebenar telah diuji, bukan dibuktikan. Model ini mempunyai andaian tentang persekitaran, dan tiada apa menyemaknya semasa dijalankan. Contohnya, ia mengandaikan pemproses dan kernel tiada pepijat, tiada penyahpepijat dilampirkan, dan tiada siapa (atau program itu sendiri) menulis ke memorinya melalui `/proc`. Lihat [ringkasan model ancaman](../../rattle/docs/THREAT_MODEL.md#the-machine) dan senarai penuh andaian bagi [Linux](../../x86-model/x86-user/docs/CLAIM.md) dan [pemproses](../../x86-model/x86/docs/CLAIM.md).
- Semakan tidak melindungi daripada fail binaan bermusuhan atau cache palsu. Jangan berkongsi cache AnTT atau Bazel dengan orang atau tugas yang tidak anda percayai.
- Rattle tidak memberi jaminan bagi program yang dibina tanpa bukti.
- Skrip dalam folder `tools` dan `tests` hanya untuk input dipercayai.

## Soalan terbuka

- **Kesan**: Kontrak boleh menyatakan panggilan sistem yang dibuat fungsi dan sama ada ia boleh berakhir dengan panic atau tidak berakhir, tetapi setiap dakwaan mempunyai mekanismenya sendiri. Bolehkah sistem kesan dalam bahasa menyatukannya?
- **Kebolehbacaan kontrak**: Bagaimana menjadikan kontrak boleh dibaca oleh manusia yang tidak mengenali AnTT? Dan bagaimana mereka bentuk “lubang kejayaan” untuk menerima pakai kaedah formal?
- **Membuktikan tiada ranap akibat limpahan tindanan dan timbunan**: Semantik Rattle memodelkan limpahan, tetapi belum boleh menolaknya. Bagaimana kekangan sumber patut kelihatan dalam kontrak dan sampai ke backend pengoptimuman?
- **Membuktikan kehidupan dan masa malar**: Kami boleh membuktikan penamatan, tetapi bukan kehidupan atau sifat keselamatan tentang pemasaan dan saluran sisi.
- **Membuktikan FFI**: Panggilan ke C mengambil kontrak yang diisytiharkan sebagai aksiom, dan tiada teorem meliputi fail boleh laksana yang terhasil. Bolehkah teorem dikomposisi dengan mudah merentas bahasa?
- **Rattle untuk pembangunan kernel**: Rattle sesuai untuk kernel berjaminan tinggi, tetapi memerlukan sasaran berdiri sendiri, model perkakasan, dan stub assembly yang tidak mengikut konvensyen panggilan.
- **Lebih banyak sasaran**: Bagaimana membuktikan crates pustaka untuk beberapa seni bina dan sistem pengendalian? Kami kini hanya menyokong x86-64 Linux tanpa glibc.
- **Menskalakan pengesahan**: Hari ini Rattle mengesahkan satu proses pengguna Linux. Bagaimana menskalakannya kepada teorem tentang sistem teragih besar?
- **Penerimaan beransur**: Bagaimana memudahkan membawa Rattle secara beransur ke dalam graf crates Rust sedia ada, dan juga daripada ekosistem lain seperti JavaScript, JVM dan .NET?
- **Rantaian alat dan pengurusan pakej**: Hari ini Rattle mengandaikan persediaan seperti monorepo yang dipacu Bazel dan tidak menyediakan pendaftaran pakej.

## Penghargaan

Rattle dibina atas kerja puluhan tahun komuniti bahasa pengaturcaraan. Kami paling terhutang budi kepada:

- **Rust**: sintaks, sistem jenis, MIR dan pustaka standard Rattle mengikut Rust, dan penyemak peminjaman kami mengikut Polonius. Reka bentuk pinning kami merujuk artikel withoutboats, terutamanya Pinned Places (withoutboats, 2024).
- **RustBelt dan penerusnya**: logik program kami dibina atas Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) dan lanjutannya (Gäher et al., OOPSLA 2026), serta Nola (Matsushita et al., PLDI 2025).
- **Semantik**: semantik MIR mengambil daripada MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) dan VIP (Lepigre et al., POPL 2022).
- **Penamatan dan kebebasan kebuntuan**: kami mengikut Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) dan Ghost Signals (Reinhard et al., CAV 2021).
- **Penyusunan disahkan**: bukti backend kami mengikut kertas CompCert (Leroy, CACM 2009) dan Concurrent CompCert (Cuellar et al., Princeton TR 2020), serta Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Penyusun dan runtime**: kami mengambil pendekatan generik daripada Swift, banyak pengoptimuman daripada LLVM, reka bentuk penyusun berorientasikan data daripada Zig, dan reka bentuk pengagih daripada Mimalloc (Leijen et al., APLAS 2019).
- **Teori jenis**: AnTT melaksanakan teori jenis kubik Cartes (Angiuli et al., MSCS 2021) dengan jenis induktif lebih tinggi (Cavallo et al., POPL 2019). Ia mengambil daripada cooltt, redtt, Agda, serta cctt dan smalltt oleh András Kovács, dan pustakanya mengikut Lean dan Mathlib.
- **Pemodelan pemproses dan memori**: kami melaksanakan semantik operasi tidak deterministik standard yang menerangkan pemproses x86. Semantik arahan diperoleh daripada manual Intel dan AMD serta sintesis daripada data eksperimen yang diperhatikan, serupa dengan Stratified Synthesis (Heule et al., PLDI 2016). Kami melaksanakan model memori x86-TSO (Sewell et al., CACM 2010).

Senarai penuh ada dalam [kerja berkaitan Rattle](../../rattle/RELATED_WORK.md), [rujukan AnTT](../../antt/docs/sources.md) dan [notis](../../NOTICE).

## Terima kasih

Terima kasih kepada [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) dan [Latchkey](https://latchkey.dev) kerana menyokong Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Lesen

Copyright 2026 Anthropic PBC

Kod dilesenkan di bawah [lesen Apache 2.0](../../LICENSE), kecuali di mana `NOTICE` atau fail lesen direktori menyatakan sebaliknya. [`NOTICE`](../../NOTICE) memberikan notis bagi kerja orang lain.
