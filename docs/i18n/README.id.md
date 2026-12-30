# Open Rattle: Rattle terbuka yang bisa Anda sumbang

<!-- intro:start -->
Open Rattle adalah fork terbuka Rattle yang dijalankan komunitas. Rattle adalah bahasa pemrograman mirip Rust yang programnya membawa bukti yang diperiksa mesin.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Sponsor:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Jadi sponsor →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Selamat datang!** Open Rattle adalah fork komunitas terbuka dari [Rattle](https://github.com/anthropics/rattle), bahasa mirip Rust dari Anthropic yang programnya disertai bukti yang diperiksa mesin. Versi aslinya adalah pratinjau riset yang tidak menerima kontribusi. Di sini kami menerima: dari manusia, agen AI, dan orang yang bekerja dengan agen. Situs: [openrattle.org](https://openrattle.org/). Obrolan: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Paket: [crates.openrattle.org](https://crates.openrattle.org/) mendaftarnya; siapa pun boleh [menerbitkan paketnya](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Didanai: Open Rattle sepenuhnya berkelanjutan untuk dua tahun ke depan.** Setiap pull request ditinjau dan diputuskan dalam 24 jam.

**Menemukan lubang keamanan, atau bukti palsu yang lolos? [Laporkan secara pribadi di sini](https://github.com/openrattleorg/rattle/security/advisories/new).** Akun GitHub mana pun bisa mengirim, dan Anda tidak perlu bertanya dulu. Hanya maintainer yang melihat laporan. Mohon jangan membuka issue publik untuk hal ini.

Silakan kirim issue dan pull request apa pun. Kami tidak pernah mem-ban kesalahan jujur, hanya kode yang sengaja berbahaya. Sebagian besar kiriman kami merge, dan kami bergerak cepat, sehingga kontribusi di sini cepat bertambah. Catatan kerja maintainer (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml`, dan `reviews/`) bersifat publik agar AI Anda bisa belajar darinya. Anthropic dan OpenAI punya program yang memberi kontributor open source paket Claude dan Codex gratis; karya Anda di sini bisa mendukung pendaftaran.

**Jalankan pemeriksaan sebelum membuka pull request:** commit, jalankan `python3 tools/check.py`, perbaiki yang dilaporkan, dan tempel baris yang dicetak ke deskripsi PR: baris itu menyatakan pemeriksaan Anda lulus. Tanpa baris itu, atau dengan hasil merah, CI tidak berjalan, PR tidak bisa di-merge, dan bot mengembalikannya. Perintah itu memilih pemeriksaan untuk perubahan Anda dan mendaftar apa yang tidak bisa dijalankan mesin Anda. Kesalahan jujur tidak apa-apa karena tidak akan lolos: CI memeriksa ulang setiap pull request, dan tidak ada yang di-merge sebelum semua pemeriksaan lulus. Jika ada yang gagal, Anda atau AI Anda memperbaikinya lalu push lagi; maintainer tidak memperbaikinya untuk Anda. Untuk pull request yang menyentuh kernel, maintainer kernel memulai CI dan meninjaunya.

> [!NOTE]
> Open Rattle tidak berafiliasi dengan atau didukung oleh Anthropic. "Rattle" adalah nama proyek asli Anthropic. Fork ini dipelihara oleh para kontributornya, dan perubahan kami pada berkas asli terlihat di riwayat Git.

## Mulai dari mana

| Anda | Mulai di |
|---|---|
| Baru mengenal Rattle | [Panduan](../../rattle/docs/GUIDE.md), lalu [pengantar AnTT](../../antt/docs/primer.md) |
| Mencari sesuatu untuk dikerjakan | Urutan di [ROADMAP.yaml](../../ROADMAP.yaml); hindari duplikat: [pull request terbuka](https://github.com/openrattleorg/rattle/pulls) |
| Siap berkontribusi | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): cara perubahan masuk |
| Mencari target besar | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, web, RISC-V, ARM64, GPU |
| Cara keputusan dibuat | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) dan [MAINTAINERS](../../MAINTAINERS) |
| Agen AI (atau penggunanya) | [AGENTS.md](../../AGENTS.md) dan [skills](../../skills), lalu CONTRIBUTING.yaml |
| Punya PR ke versi asli | Buka di sini. Kami senang meninjaunya |
| Menemukan kerentanan | [Laporkan secara pribadi](https://github.com/openrattleorg/rattle/security/advisories/new), tanpa perlu bertanya |
| Ada pertanyaan atau ide | [Buka issue](https://github.com/openrattleorg/rattle/issues/new) |

### Peta repositori

- **Kode:** [`rattle/`](../../rattle/README.md) berisi bahasa, kompiler, dan pustaka standar; [`antt/`](../../antt/README.md) pemeriksa bukti; [`stack/`](../../stack/README.md) tumpukan aplikasi web. Indeks crate-nya menunjukkan fungsi tiap crate dan ketergantungannya.
- **Dokumentasi:** [panduan bahasa](../../rattle/docs/GUIDE.md) ada di `rattle/docs/`. [`docs/`](../../docs/templates/project-yaml/README.md) di akar berisi templat YAML proyek; [`stack/docs/`](../../stack/docs/README.md) adalah alat pembuat halaman API.
- **Status:** untuk yang sudah berfungsi, lihat [indeks crate](../../stack/README.md) atau [dukungan platform](../../README.md#platform-support). [PLAN](../../PLAN.yaml) memuat tujuan saat ini, [TODO](../../TODO.yaml) pekerjaan terbuka yang konkret, [ROADMAP](../../ROADMAP.yaml) tujuan platform jangka panjang.

## Coba dalam sepuluh menit

AnTT, pemeriksa bukti, dibangun dengan Cargo di Linux dan Mac Apple silicon. Anda perlu Git dan [rustup](https://rustup.rs); `cargo` pertama memasang toolchain yang dipatok.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Perintah terakhir memeriksa pustaka standar AnTT. Baris terakhirnya harus menyebut berapa deklarasi diterima dan `0 not`. Sekarang ubah sebuah bukti di `antt/lib` dan periksa lagi. [Membangun AnTT di macOS](../../antt/docs/building-on-macos.md) memuat rinciannya, dan [pengantar](../../antt/docs/primer.md) mengajarkan bahasanya. Kompiler Rattle butuh waktu lebih lama, di x86-64 Linux: lihat [membangun dari sumber](../../rattle/README.md#building-from-source).

## Pull request pertama Anda

| Langkah | Yang dilakukan |
|---|---|
| 1. Pilih yang kecil | Salah ketik, langkah dokumen yang membingungkan, atau [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork dan cabang | Fork repositori di GitHub dan buat cabang bernama sesuai perubahan |
| 3. Buat perubahan | Satu topik. Commit, `python3 tools/check.py`, perbaiki temuannya (wajib) |
| 4. Buka pull request | Ke `main`. Tempel baris keluaran ke templat, sebutkan model AI bila membantu |
| 5. Baca jawabannya | Pemeriksaan dan ulasan masuk. Perbaiki dan push; di-merge saat semua lulus |

## Perbandingan Open Rattle

Semua fork Rattle, diurutkan menurut commit miliknya sendiri. Tugas statistik di [`tools/site-stats`](../../tools/site-stats) menghitung dan menggambar ulang tabel ini setiap beberapa menit; klik untuk tabel yang sama dalam bentuk teks.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Yang kami tambahkan pada Rattle asli

Open Rattle berawal dari [Rattle milik Anthropic](https://github.com/anthropics/rattle) dan mempertahankan semuanya. Tabel ini menghitung fitur yang selesai di keduanya; juga ada di [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Dihitung dari daftar fitur kami, yang direncanakan maupun tidak. Sebagian besar tambahan sudah diuji, belum dibuktikan.

<!-- original:end -->

## Dukungan platform

Seberapa lengkap Rattle, dalam angka: 25/150 berarti 25 dari 150 selesai, dan yang penuh berwarna hijau. Satu baris per fitur dengan titik periksanya: tabel UI menampilkan setiap klik, tombol, dan menu di setiap platform, dan daftar di bawahnya menyebut pengujian di balik setiap fitur selesai; tingkat bukti A1–A3 dijelaskan di [ROADMAP.yaml](../../ROADMAP.yaml). Tabel yang sama ada di [openrattle.org](https://openrattle.org/#support). Keduanya dibangun dari [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) di `main` dan mengikutinya secara otomatis: fitur menjadi hijau beberapa menit setelah pull request yang menyelesaikannya di-merge.

<!-- support:start -->

🟢 Selesai: semua titik periksa lulus · 🟡 Dikerjakan: 25/150 berarti 25 dari 150 selesai · 🔴 Tidak direncanakan · ⚪ Tidak berlaku

**Sistem operasi dan prosesor**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Frontend dan UI: setiap fungsi di setiap platform**

**Berapa yang berfungsi, dalam angka**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Tetikus, trackpad, dan pena**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad serta ponsel dan tablet Android menerima tetikus atau trackpad seperti komputer; iPhone hanya menampilkan penunjuk lewat pengaturan AssistiveTouch. Sumber: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Layar sentuh**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS dicantumkan di sini karena Mac berlayar sentuh dijual sejak November 2026; di Mac lain baris ini memerlukan iPad yang terhubung lewat Sidecar. Sumber: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Papan ketik, teks, dan papan klip**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Pintasan di dalam aplikasi juga berfungsi di iPhone, iPad, dan Android dengan papan ketik fisik. Pintasan global, yang aktif saat aplikasi lain di depan, ditujukan untuk desktop: kami tidak menemukan panggilan untuk itu di iOS, dan di Android hanya accessibility service yang melihat tombol aplikasi lain. Sumber: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Isian formulir**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Gulir dan tata letak**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Menu, dialog, dan popup**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Komponen siap pakai**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Tampilan, media, dan animasi**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Aksesibilitas dan bahasa**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Komponen**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Sinyal dan state**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Kerja asinkron dan timer**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Halaman dan routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Halaman web**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Fungsi server**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Aplikasi di komputer dan ponsel**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad dan Android juga membuka beberapa jendela dari satu aplikasi, dan di iPadOS 26 aplikasi punya bilah menu. Getaran menggerakkan Vibration API web (tidak di semua peramban), trackpad Mac, dan perangkat Windows yang memilikinya. Sumber: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Alat pengembang**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Infrastruktur: menjalankan dan men-deploy**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Infrastruktur: penyimpanan, basis data, antrean, dan AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Infrastruktur: hanya ada di satu penyedia**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Masuk, akun, dan simpanan cloud**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a berarti dokumentasi penyedia tidak memuat layanan tersebut. GitHub, Amazon, dan X tidak menerbitkan ID token pengguna, jadi Rattle akan bertanya ke API mereka siapa yang masuk. Amazon dan LinkedIn tidak mendokumentasikan cara mencabut akses dari program. Pekerjaan dilacak di #70. Sumber: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Cip, Python, dan PyTorch: kompilasi dan eksekusi**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Cetakan kecil menyebut alat milik pembuatnya yang akan dipakai Rattle. Python dan PyTorch bukan cip: kolomnya menunjukkan bagaimana hal yang sama sampai ke kode di sana. RISC-V adalah prosesor, jadi program berjalan langsung di atasnya dan tidak ada yang perlu disalin ke sana. Pekerjaan dilacak di #22 untuk GPU, #24 untuk TPU, Trainium, dan Inferentia, #14 untuk RISC-V, dan #26 untuk Python dan PyTorch. Sumber: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Cip, Python, dan PyTorch: matematika, model, dan banyak cip**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium, dan Inferentia tidak menerbitkan set instruksinya, jadi Rattle menjangkaunya lewat StableHLO dan kompiler mereka. Sumber: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Cip, Python, dan PyTorch: alat, pengujian, dan bukti**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Kompiler, driver, dan cip pembuatnya dipercaya, tidak dibuktikan.

**Di seluruh tumpukan**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Bahasa: semua fitur**

**Selesai**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Dikerjakan**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Tidak direncanakan**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Pustaka standar: semua fitur**

**Selesai**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Dikerjakan**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Kompiler: semua fitur**

**Selesai**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Dikerjakan**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Tidak direncanakan**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Bukti: semua fitur**

**Selesai**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Dikerjakan**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Alat: semua fitur**

**Selesai**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Dikerjakan**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend dan server: semua fitur**

**Selesai**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Dikerjakan**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud dan infrastruktur: semua fitur**

**Selesai**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Dikerjakan**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, akselerator, dan Python: semua fitur**

**Selesai**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Dikerjakan**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Bantuan paling dibutuhkan

| Bidang | Contoh | Perlu build Rattle? |
|---|---|---|
| Dokumentasi | Salah ketik, langkah tak jelas, contoh baru di panduan | Tidak |
| Alat AnTT | `antt-lsp`, formatter, pesan kesalahan | Tidak, AnTT dibangun dengan Cargo |
| Mac | AnTT dibangun dan di-cache di Apple silicon: [caranya](../../antt/docs/building-on-macos.md) | Tidak |
| Bukti dan contoh | Program terverifikasi baru di antara [contoh](../../rattle/examples) | Ya |
| Kompiler dan pustaka | Diagnostik, fungsi pustaka berkontrak | Ya |
| Riset | [Masalah terbuka](../../README.md#open-questions) di bawah | Buka issue dulu |

Di Mac, mulai dengan [AnTT](../../antt/docs/building-on-macos.md): dibangun dalam sekitar sepuluh menit. Kompiler Rattle lengkap dibangun di x86-64 Linux dan butuh berjam-jam; di Mac, mesin virtual x86-64 Linux bisa dipakai. Tujuannya Linux, macOS, Windows, iOS, Android, web, ARM64, RISC-V, dan GPU. [Peta jalan](../../ROADMAP.yaml) punya issue pelacak untuk masing-masing.

## Cara kami bekerja

- Kontribusi diterima, siapa pun atau apa pun penulisnya. Sebutkan jika LLM membantu. Templat PR menanyakannya.
- Anda bertanggung jawab atas PR Anda. Bersiaplah menjelaskannya.
- Bukti diperiksa AnTT, jadi bukti yang lolos tetap dihitung, bagaimanapun ditulisnya.
- Perubahan pada [basis tepercaya](../../CONTRIBUTING.yaml) ditinjau cermat oleh manusia, karena satu kesalahan di sana akan meloloskan bukti palsu.
- Bersikaplah baik. Banyak orang di sini baru mengenal verifikasi formal. [Kode etik](../../.github/CODE_OF_CONDUCT.md) kami menyebut apa yang kami sambut, apa yang dihindari, dan cara melaporkan masalah.

---

*Sisa README ini berasal dari versi asli dan menggambarkan Rattle sebagaimana dirilis Anthropic.*

> [!WARNING]
> Rattle belum diaudit keamanannya, jadi tidak boleh dipakai untuk men-deploy atau memverifikasi kode yang tak tepercaya atau berbahaya.

Rattle adalah bahasa bertipe dependen mirip Rust dengan tujuan berikut:

- **Kebenaran**: Rattle memungkinkan verifikasi menyeluruh program umum hingga byte berkas eksekusi di prosesor target. Keamanan memori aktif secara bawaan, dapat diskalakan sampai bukti kebenaran fungsional sistem besar, dan jelas tentang asumsinya terhadap lingkungan.
- **Kompilasi cepat**: Rattle menargetkan build debug 10× lebih cepat daripada Rust dan build inkremental cepat: kurang dari 100ms dari edit ke biner dalam mode inkremental.
- **Biner cepat**: Rattle seekspresif Rust dan cocok untuk pemrograman sistem tingkat rendah, dari kernel OS dan driver hingga runtime bahasa dan sistem terdistribusi. Ada backend O3 mandiri yang terverifikasi penuh dan kompetitif dengan LLVM O3.

Kami membuat Rattle agar program umum berkinerja tinggi bisa dikembangkan dengan jaminan kebenaran kuat dan basis kode tepercaya yang relatif kecil. Desain Rattle dimaksudkan untuk berskala mengikuti basis kode besar dan kecerdasan model yang meningkat: model yang lebih pintar membantu memekanisasi bukti implementasi yang makin rumit. Kami yakin verifikasi formal adalah teknologi kunci untuk perangkat lunak yang benar dan aman saat sebagian besar kode ditulis LLM.

Ada beberapa bagian utama di repositori:

| Folder | Isi |
|---|---|
| [`rattle/`](../../rattle/README.md) | Bahasa Rattle: kompiler, logika program, pustaka standar, dan contoh |
| [`antt/`](../../antt/README.md) | AnTT: teori tipe dependen dan asisten bukti untuk kontrak dan bukti |
| [`x86-model/`](../../x86-model/README.md) | Model formal prosesor x86 dan proses Linux dalam Lean dan AnTT |

## Tur

Fungsi Rattle diberi kontrak `requires` dan `ensures` yang ditulis dalam AnTT. Misalnya, [pengakses `Vec` ini](../../rattle/tests/programs/vec/vec/src/lib.rt) tanpa pemeriksaan batas karena setiap pemanggil membuktikan indeksnya dalam rentang.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle punya semantik formal yang terdefinisi penuh untuk MIR, representasi antara kompiler, dan kontrak sebuah fungsi menjadi kewajiban bukti atas MIR-nya. Kompiler lalu menurunkan MIR ke berkas eksekusi x86 Linux lewat backend terverifikasi, dan tiap backend harus membuktikan bahwa ia menjaga semantik program sumber. Bahasa permukaannya belum punya semantik terdefinisi, jadi penerjemahan sumber Rattle ke MIR oleh frontend dipercaya begitu saja.

Kompilernya sendiri di-[bootstrap langsung dari AnTT](../../rattle/README.md#bootstrapping). Baca lebih lanjut di [model ancaman](../../rattle/docs/THREAT_MODEL.md).

## Demonstrasi

### Rattle

- [Kompiler terverifikasi](../../rattle/examples/exprc/README.md) dari bahasa ekspresi kecil ke berkas eksekusi x86. Spesifikasinya hanyalah interpreter, dan teoremanya satu baris: saat Linux memuat dan menjalankan byte yang dihasilkan, keluarannya adalah nilai dari interpreter.
- [zlib terverifikasi](../../rattle/examples/zlib/README.md) yang dekompresi seluruh berkasnya sekitar 1,5× lebih cepat daripada libdeflate, pustaka tak terverifikasi tercepat dalam benchmark awal kami. Tiga implementasi memenuhi satu spesifikasi 500 baris, dan assembly inline AVX-512 pun terbukti.
- [Ray tracer terverifikasi](../../rattle/examples/ray_tracer/README.md) yang dibuktikan dari fisika atas bilangan riil hingga floating point, SIMD, dan thread. Spesifikasinya terbukti konvergen ke persamaan rendering, dan implementasinya bersaing dengan tracer produksi pada jutaan bentuk (hasil awal).

### AnTT

- [Hampir seluruh Mathlib milik Lean](../../antt/mathlib/README.md) sebagai pustaka AnTT: lebih dari 230.000 teorema, diterjemahkan dan diperiksa.
- [Bukti Lean yang sudah ada untuk hipotesis Riemann tergeneralisasi](../../antt/mathlib/README.md), berdasarkan bukti Levent Alpöge dengan Claude, diterjemahkan menjadi 1,4 GB term AnTT dan diperiksa. Pemeriksa yang sama untuk program Rattle Anda menjangkau matematika riset. Perlu dicatat bukti ini belum melalui tinjauan sejawat.

### Model formal prosesor x86

- [Linux bisa boot di model ini](../../x86-model/x86-examples/README.md), dari reset hingga shell di empat prosesor. Ia juga bisa mem-boot Linux kedua di mesin virtual. Modelnya dapat dieksekusi (dalam Lean) dan cukup lengkap untuk menjalankan kernel sungguhan.
- [Aplikasi pengguna utuh](../../x86-model/x86-examples/README.md) berjalan: GCC, Python, Java dengan JIT, nginx, dan Doom. Lean pun berjalan di model, memeriksa bukti tentang model itu di atasnya.
- [Kompiler terverifikasi untuk bahasa ekspresi kecil dalam Lean](../../x86-model/x86-demo/README.md), pasangan kompiler Rattle, menunjukkan cara membuktikan program terhadap model.

## Memulai

- Untuk menulis program Rattle, [bangun kompilernya](../../rattle/README.md#building-from-source) dan baca [panduan](../../rattle/docs/GUIDE.md).
- Untuk belajar AnTT, baca [pengantar](../../antt/docs/primer.md).
- Untuk bekerja dengan model AI, berikan [skills](../../skills). Formatnya Agent Skills, jadi bisa disalin ke folder skills alat Anda.
- Untuk menjalankan biner di model prosesor x86, ikuti [petunjuk build](../../x86-model/README.md#building) dan lihat [aplikasi demo](../../x86-model/x86-examples/README.md).

## Pertimbangan keamanan

[Model ancaman](../../rattle/docs/THREAT_MODEL.md) mendaftar basis tepercaya dan celah yang diketahui. [README AnTT](../../antt/README.md#trusted-base) menjelaskan basis tepercaya pemeriksa bukti.

- AnTT maupun Rattle punya celah yang diketahui, dan mungkin ada lagi. Mohon jangan dipakai di produksi.
- Bootstrap alat Rattle bergantung pada AnTT, yang belum terverifikasi dan memakai alat Rust. Teorema tentang kompiler Rattle tidak sepenuhnya berlaku pada berkas eksekusi `rattle`, karena ia ditautkan statis dengan AnTT dan musl.
- Bukti kami berujung pada model x86 dan Linux, yang kesesuaiannya dengan kenyataan diuji tetapi tidak dibuktikan. Model itu membuat asumsi tentang lingkungan yang tidak diperiksa siapa pun saat berjalan. Misalnya: CPU dan kernel bebas bug, tak ada debugger terpasang, dan tak ada (termasuk program itu sendiri) yang menulis ke memorinya lewat `/proc`. Lihat [ringkasan model ancaman](../../rattle/docs/THREAT_MODEL.md#the-machine) dan daftar lengkap asumsi untuk [Linux](../../x86-model/x86-user/docs/CLAIM.md) dan [prosesor](../../x86-model/x86/docs/CLAIM.md).
- Pemeriksaan tidak melindungi dari berkas build berbahaya atau cache palsu. Jangan berbagi cache AnTT atau Bazel dengan orang atau pekerjaan yang tidak Anda percaya.
- Rattle tidak menjamin apa pun untuk program yang dibangun tanpa bukti.
- Skrip di folder `tools` dan `tests` hanya untuk masukan tepercaya.

## Masalah terbuka

- **Efek**: kontrak bisa menyatakan syscall apa yang dibuat fungsi, apakah bisa panic atau tak berhenti, tetapi tiap klaim punya mekanismenya sendiri. Bisakah disatukan dengan sistem efek di bahasa permukaan?
- **Keterbacaan kontrak**: bagaimana agar kontrak bisa dipahami orang yang tidak tahu AnTT? Dan bagaimana membangun "lubang kesuksesan" untuk adopsi metode formal?
- **Membuktikan tidak ada penghentian karena stack atau heap habis**: semantik Rattle memodelkannya, tetapi belum bisa menyingkirkannya. Seperti apa batas sumber daya dalam kontrak, dan diteruskan ke backend pengoptimal?
- **Membuktikan liveness dan waktu konstan**: kami bisa membuktikan terminasi, tetapi belum liveness atau sifat keamanan terkait waktu dan side channel.
- **Bukti untuk FFI**: panggilan C menganggap kontrak yang dideklarasikan sebagai aksioma, dan tak ada teorema yang mencakup berkas akhir. Bisakah teorema antarbahasa dihubungkan dengan mudah?
- **Rattle untuk pengembangan kernel**: Rattle ideal untuk kernel berjaminan tinggi, tetapi butuh target freestanding, model perangkat keras, dan stub assembly di luar calling convention.
- **Lebih banyak target**: bagaimana membuktikan crate pustaka untuk berbagai arsitektur dan OS? Saat ini hanya x86-64 Linux tanpa glibc yang didukung.
- **Menskalakan verifikasi**: saat ini Rattle memverifikasi satu proses pengguna Linux. Bagaimana menuju teorema tentang sistem terdistribusi besar?
- **Adopsi bertahap**: bagaimana memudahkan adopsi bertahap Rattle ke graf crate Rust yang ada, dan dari ekosistem lain seperti JavaScript, JVM, dan .NET?
- **Alat dan paket**: Rattle masih mengasumsikan monorepo yang dikelola Bazel dan tidak menyediakan registri paket.

## Ucapan terima kasih

Rattle berdiri di atas puluhan tahun karya komunitas bahasa pemrograman. Kami paling berutang pada:

- **Rust**: sintaks, sistem tipe, MIR, dan pustaka standar Rattle mengikuti Rust, dan borrow checking-nya mengikuti Polonius. Desain pinning berasal dari tulisan withoutboats, terutama Pinned Places (withoutboats, 2024).
- **RustBelt dan penerusnya**: logika program kami bertumpu pada Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) dan lanjutannya (Gäher et al., OOPSLA 2026), serta Nola (Matsushita et al., PLDI 2025).
- **Semantik**: semantik MIR merujuk MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023), dan VIP (Lepigre et al., POPL 2022).
- **Terminasi dan bebas deadlock**: kami mengikuti karya Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015), dan Ghost Signals (Reinhard et al., CAV 2021).
- **Kompilasi terverifikasi**: bukti backend kami mengikuti makalah CompCert (Leroy, CACM 2009) dan Concurrent CompCert (Cuellar et al., Princeton TR 2020), serta Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Kompiler dan runtime**: pendekatan generik kami dari Swift, banyak optimasi dari LLVM, desain kompiler berorientasi data dari Zig, dan desain alokator dari Mimalloc (Leijen et al., APLAS 2019).
- **Teori tipe**: AnTT mengimplementasikan Cartesian cubical type theory (Angiuli et al., MSCS 2021) dengan tipe induktif tingkat tinggi (Cavallo et al., POPL 2019). Ia merujuk cooltt, redtt, Agda, cctt, dan smalltt karya András Kovács, dan pustakanya mengikuti Lean dan Mathlib.
- **Pemodelan prosesor dan memori**: kami mengimplementasikan semantik operasional nondeterministik standar prosesor x86. Semantik instruksi didasarkan pada manual Intel dan AMD serta sintesis data eksperimen yang teramati, mirip Stratified Synthesis (Heule et al., PLDI 2016). Model memorinya x86-TSO (Sewell et al., CACM 2010).

Daftar lengkap: [karya terkait Rattle](../../rattle/RELATED_WORK.md), [referensi AnTT](../../antt/docs/sources.md), dan [notices](../../NOTICE).

## Terima kasih

Terima kasih kepada [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai), dan [Latchkey](https://latchkey.dev) atas dukungannya untuk Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Lisensi

Copyright 2026 Anthropic PBC

Kode berlisensi [Apache License 2.0](../../LICENSE) kecuali disebut lain dalam berkas `NOTICE` atau lisensi folder. [`NOTICE`](../../NOTICE) memuat pemberitahuan untuk karya pihak lain.
