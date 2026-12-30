# Open Rattle: katkıda bulunabileceğiniz açık Rattle

<!-- intro:start -->
Open Rattle, Rattle'ın topluluk tarafından yürütülen açık çatalıdır. Rattle, programları makinece denetlenen kanıtlar taşıyan Rust benzeri bir programlama dilidir.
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

**Hoş geldiniz!** Open Rattle, Anthropic'in Rust benzeri dili [Rattle'ın](https://github.com/anthropics/rattle) açık topluluk çatalıdır; programları makinece denetlenen kanıtlarla gelir. Asıl sürüm katkı kabul etmeyen bir araştırma önizlemesidir. Burada ediyoruz: insanlardan, yapay zekâ ajanlarından ve ajanlarla çalışan insanlardan. Web sitesi: [openrattle.org](https://openrattle.org/). Sohbet: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Paketler: [crates.openrattle.org](https://crates.openrattle.org/) listeler; herkes [kendininkini yayımlayabilir](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Finanse edildi: Open Rattle önümüzdeki iki yıl boyunca tamamen sürdürülebilir.** Her pull request 24 saat içinde incelenir ve karara bağlanır.

**Bir güvenlik açığı veya geçen yanlış bir kanıt mı buldunuz? [Buradan gizlice bildirin](https://github.com/openrattleorg/rattle/security/advisories/new).** Her GitHub hesabı gönderebilir, önce bize sormanız gerekmez. Bildirimi yalnızca bakımcılar görür. Lütfen bunun için herkese açık issue açmayın.

Her türlü issue ve pull request'i gönderebilirsiniz. Dürüst hata yüzünden asla yasaklamayız, yalnızca bilerek kötü amaçlı kod için. Gelenlerin çoğunu birleştiririz ve hızlı ilerleriz; katkılar burada çabuk birikir. Bakımcıların kendi çalışma notları (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` ve `reviews/`) herkese açıktır; yapay zekânız onlardan öğrenebilir. Anthropic ve OpenAI'ın açık kaynak katkıcılarına ücretsiz Claude ve Codex planları veren programları vardır: buradaki işiniz başvurunuzu destekleyebilir.

**Pull request açmadan önce denetimleri çalıştırın:** commit edin, `python3 tools/check.py` çalıştırın, bildirdiklerini düzeltin ve yazdırdığı satırı PR açıklamasına yapıştırın: o satır denetimlerinizin geçtiğini bildirir. O olmadan veya kırmızı sonuçla CI çalışmaz, PR birleştirilemez ve bot size geri gönderir. Komut, değişikliğinize uygun denetimleri seçer ve makinenizin çalıştıramadıklarını listeler. Dürüst hata sorun değildir çünkü içeri giremez: CI her pull request'i yeniden denetler ve tüm denetimler geçmeden hiçbir şey birleştirilmez. Biri başarısız olursa siz veya yapay zekânız düzeltip yeniden push edersiniz; bakımcılar sizin yerinize düzeltmez. Çekirdeğe dokunan bir pull request için CI'ı çekirdek bakımcısı başlatır ve inceler.

> [!NOTE]
> Open Rattle, Anthropic ile bağlantılı değildir ve onun onayını taşımaz. "Rattle" asıl Anthropic projesinin adıdır. Bu çatalın bakımını katkıcıları yapar ve asıl dosyalardaki değişikliklerimiz Git geçmişinde görünür.

## Nereden başlamalı

| Siz | Başlangıç |
|---|---|
| Rattle'da yenisiniz | [Kılavuz](../../rattle/docs/GUIDE.md), ardından [AnTT'ye giriş](../../antt/docs/primer.md) |
| Yapacak iş arıyorsunuz | Sıra [ROADMAP.yaml](../../ROADMAP.yaml) içinde; yinelemeyin: [açık pull request'ler](https://github.com/openrattleorg/rattle/pulls) |
| Katkıya hazırsınız | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): bir değişiklik nasıl girer |
| Büyük bir hedef arıyorsunuz | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, web, RISC-V, ARM64, GPU |
| Kararlar nasıl alınır | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) ve [MAINTAINERS](../../MAINTAINERS) |
| Yapay zekâ ajanı (veya kullanıcısı) | [AGENTS.md](../../AGENTS.md) ve [skills](../../skills), sonra CONTRIBUTING.yaml |
| Asıl depoda PR'ınız var | Burada açın. Seve seve inceleriz |
| Bir açık buldunuz | [Gizlice bildirin](https://github.com/openrattleorg/rattle/security/advisories/new), sormanız gerekmez |
| Sorunuz veya fikriniz var | [Issue açın](https://github.com/openrattleorg/rattle/issues/new) |

### Depo haritası

- **Kod:** [`rattle/`](../../rattle/README.md) dil, derleyici ve standart kitaplığı; [`antt/`](../../antt/README.md) kanıt denetleyicisini; [`stack/`](../../stack/README.md) web uygulama yığınını içerir. Crate dizini her crate'in ne yaptığını ve neye bağlı olduğunu gösterir.
- **Belgeler:** [dil kılavuzu](../../rattle/docs/GUIDE.md) `rattle/docs/` içindedir. Kökteki [`docs/`](../../docs/templates/project-yaml/README.md) projenin YAML şablonlarını, [`stack/docs/`](../../stack/docs/README.md) ise API sayfalarını üreten aracı içerir.
- **Durum:** bugün neyin çalıştığı için [crate dizinine](../../stack/README.md) veya [platform desteğine](../../README.md#platform-support) bakın. [PLAN](../../PLAN.yaml) güncel hedefleri, [TODO](../../TODO.yaml) somut açık işleri, [ROADMAP](../../ROADMAP.yaml) uzun vadeli platform hedeflerini içerir.

## On dakikada deneyin

Kanıt denetleyicisi AnTT, Linux'ta ve Apple silicon Mac'lerde Cargo ile derlenir. Git ve [rustup](https://rustup.rs) gerekir; ilk `cargo` çalıştırması sabitlenmiş araç zincirini kurar.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Son komut AnTT'nin standart kitaplığını denetler. Son satırı kaç bildirimin kabul edildiğini ve `0 not` yazmalıdır. Şimdi `antt/lib` içinde bir kanıtı değiştirip yeniden denetleyin. [AnTT'yi macOS'ta derleme](../../antt/docs/building-on-macos.md) ayrıntıları içerir, [giriş](../../antt/docs/primer.md) dili öğretir. Rattle derleyicisi x86-64 Linux'ta daha uzun sürede derlenir: bkz. [kaynaktan derleme](../../rattle/README.md#building-from-source).

## İlk pull request'iniz

| Adım | Yapılacak |
|---|---|
| 1. Küçük bir iş seçin | Yazım hatası, kafa karıştıran adım veya [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Çatal ve dal | GitHub'da depoyu çatallayın, değişikliğe göre adlı dal açın |
| 3. Değişikliği yapın | Tek konu. Commit, `python3 tools/check.py`, bildirileni düzeltin (zorunlu) |
| 4. Pull request açın | `main` dalına. Çıktı satırını şablona yapıştırın, yapay zekâ modelini yazın |
| 5. Yanıtı okuyun | Denetim ve inceleme gelir. Düzeltip push edin; hepsi geçince birleşir |

## Open Rattle karşılaştırması

Tüm Rattle çatalları, kendi commit'lerine göre sıralanmıştır. [`tools/site-stats`](../../tools/site-stats) içindeki istatistik görevi bu tabloyu birkaç dakikada bir yeniden sayıp çizer; aynı tablonun metin hâli için tıklayın.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Asıl Rattle'a eklediklerimiz

Open Rattle, [Anthropic'in Rattle'ından](https://github.com/anthropics/rattle) yola çıkar ve içindeki her şeyi korur. Bu tablo her ikisinde biten özellikleri sayar; [openrattle.org](https://openrattle.org/#original) adresinde de vardır.

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Planlanan ve planlanmayan özellik listemize göre sayılmıştır. Eklenenlerin çoğu test edildi, henüz kanıtlanmadı.

<!-- original:end -->

## Platform desteği

Rattle'ın ne kadar tamam olduğu, sayılarla: 25/150, 150'de 25'inin bittiği anlamına gelir; tamamı biten yeşildir. Her özellik denetim noktalarıyla bir satırdır: arayüz tablosu her platformdaki her tıklama, tuş ve menüyü gösterir, altındaki listeler biten her özelliğin ardındaki testi adlandırır; A1–A3 kanıt düzeyleri [ROADMAP.yaml](../../ROADMAP.yaml) içinde anlatılır. Aynı tablolar [openrattle.org](https://openrattle.org/#support) adresindedir. İkisi de `main` dalındaki [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) dosyasından oluşturulur ve onu kendiliğinden izler: bir özellik, onu tamamlayan pull request birleştikten birkaç dakika sonra yeşile döner.

<!-- support:start -->

🟢 Bitti: tüm noktalar geçti · 🟡 Sürüyor: 25/150, 150'de 25 bitti · 🔴 Planlanmıyor · ⚪ Geçerli değil

**İşletim sistemleri ve işlemciler**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Ön yüz ve arayüz: her platformda her işlev**

**Ne kadarı çalışıyor, sayılarla**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Fare, izleme dörtgeni ve kalem**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad ile Android telefon ve tabletler bilgisayar gibi fare veya izleme dörtgeni kabul eder; iPhone imleci yalnızca AssistiveTouch ayarıyla gösterir. Kaynaklar: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Dokunmatik ekranlar**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

Kasım 2026'dan beri dokunmatik ekranlı Mac satıldığı için macOS burada listelenir; diğer Mac'lerde bu satırlar Sidecar ile bağlı bir iPad ister. Kaynaklar: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Klavye, metin ve pano**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Uygulama içi kısayollar, donanım klavyeli iPhone, iPad ve Android'de de çalışır. Başka uygulama öndeyken çalışan genel kısayollar masaüstü içindir: iOS'ta bunun için bir çağrı bulamadık, Android'de ise diğer uygulamaların tuşlarını yalnızca accessibility service görür. Kaynaklar: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Form alanları**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Kaydırma ve yerleşim**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Menüler, iletişim kutuları ve açılır pencereler**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Hazır bileşenler**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Görünüm, ortam ve animasyon**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Erişilebilirlik ve diller**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Bileşenler**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Sinyaller ve durum**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Eşzamansız işler ve zamanlayıcılar**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Sayfalar ve yönlendirme**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Web sayfaları**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Sunucu fonksiyonları**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Bilgisayar ve telefon uygulamaları**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad ve Android de bir uygulamanın birkaç penceresini açar; iPadOS 26'da uygulamaların menü çubuğu vardır. Titreşim, web'in Vibration API'sini (her tarayıcıda değil), Mac izleme dörtgenlerini ve destekleyen Windows aygıtlarını sürer. Kaynaklar: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Geliştirici araçları**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Altyapı: çalıştırma ve dağıtım**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Altyapı: depolama, veritabanları, kuyruklar ve yapay zekâ**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Altyapı: yalnızca tek sağlayıcıda olanlar**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Oturum açma, hesaplar ve bulut kayıtları**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a, sağlayıcının belgelerinde böyle bir hizmet olmadığı anlamına gelir. GitHub, Amazon ve X kullanıcı ID token'ı vermez; bu yüzden Rattle kimin oturum açtığını API'lerine sorar. Amazon ve LinkedIn, erişimin programdan nasıl iptal edileceğini belgelemez. İş #70'te izlenir. Kaynaklar: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Çipler, Python ve PyTorch: derleme ve çalıştırma**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Küçük yazı, Rattle'ın kullanacağı üretici araçlarını adlandırır. Python ve PyTorch çip değildir: sütunları aynı şeyin oradaki koda nasıl ulaştığını gösterir. RISC-V bir işlemcidir; programlar doğrudan onda çalışır, oraya kopyalanacak bir şey yoktur. İş GPU'lar için #22'de, TPU, Trainium ve Inferentia için #24'te, RISC-V için #14'te, Python ve PyTorch için #26'da izlenir. Kaynaklar: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Çipler, Python ve PyTorch: matematik, modeller ve çok çip**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium ve Inferentia komut kümelerini yayımlamaz; Rattle onlara StableHLO ve derleyicileri üzerinden ulaşır. Kaynaklar: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Çipler, Python ve PyTorch: araçlar, testler ve kanıtlar**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Üreticinin derleyicisine, sürücüsüne ve çipine güvenilir; bunlar kanıtlanmamıştır.

**Tüm yığında**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Dil: tüm özellikler**

**Bitti**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Sürüyor**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Planlanmıyor**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Standart kitaplık: tüm özellikler**

**Bitti**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Sürüyor**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Derleyici: tüm özellikler**

**Bitti**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Sürüyor**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Planlanmıyor**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Kanıtlar: tüm özellikler**

**Bitti**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Sürüyor**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Araçlar: tüm özellikler**

**Bitti**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Sürüyor**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Arka uç ve sunucular: tüm özellikler**

**Bitti**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Sürüyor**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Bulut ve altyapı: tüm özellikler**

**Bitti**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Sürüyor**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU'lar, hızlandırıcılar ve Python: tüm özellikler**

**Bitti**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Sürüyor**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Yardımın en çok işe yaradığı yerler

| Alan | Örnekler | Rattle derlemesi gerekir mi? |
|---|---|---|
| Belgeler | Yazım hataları, belirsiz adımlar, kılavuza yeni örnekler | Hayır |
| AnTT araçları | `antt-lsp`, biçimleyici, hata iletileri | Hayır, AnTT Cargo ile derlenir |
| Mac | AnTT Apple silicon'da derlenir ve önbelleklenir: [nasıl](../../antt/docs/building-on-macos.md) | Hayır |
| Kanıtlar ve örnekler | [Örnekler](../../rattle/examples) arasında yeni doğrulanmış programlar | Evet |
| Derleyici ve kitaplık | Tanılar, sözleşmeli kitaplık fonksiyonları | Evet |
| Araştırma | Aşağıdaki [açık sorunlar](../../README.md#open-questions) | Önce issue açın |

Mac'te [AnTT](../../antt/docs/building-on-macos.md) ile başlayın: yaklaşık on dakikada derlenir. Tam Rattle derleyicisi x86-64 Linux'ta derlenir ve saatler sürer; Mac'te x86-64 Linux sanal makinesi olur. Hedef Linux, macOS, Windows, iOS, Android, web, ARM64, RISC-V ve GPU'lardır. [Yol haritasında](../../ROADMAP.yaml) her biri için izleme issue'su vardır.

## Nasıl çalışırız

- Kim veya ne yazmış olursa olsun katkılar hoş karşılanır. Bir LLM yardım ettiyse belirtin. PR şablonu sorar.
- PR'ınızdan siz sorumlusunuz. Açıklamaya hazır olun.
- Kanıtları AnTT denetler; bu yüzden geçen bir kanıt, nasıl yazılmış olursa olsun sayılır.
- [Güvenilen temel](../../CONTRIBUTING.yaml) üzerindeki değişiklikler bir insan tarafından dikkatle incelenir, çünkü oradaki tek bir hata yanlış kanıtları geçirir.
- Nazik olun. Buradaki pek çok kişi biçimsel doğrulamayla yeni tanışıyor. [Davranış kurallarımız](../../.github/CODE_OF_CONDUCT.md) neyi hoş karşıladığımızı, nelerden kaçınılacağını ve sorunun nasıl bildirileceğini söyler.

---

*Bu README'nin kalanı asıl depodan gelir ve Rattle'ı Anthropic'in yayımladığı hâliyle anlatır.*

> [!WARNING]
> Rattle güvenlik denetiminden geçmemiştir; güvenilmeyen veya kötü amaçlı kodun dağıtımında ya da doğrulanmasında kullanılmamalıdır.

Rattle, şu hedeflere sahip, bağımlı tipli, Rust benzeri bir dildir:

- **Doğruluk**: Rattle, genel amaçlı programların hedef işlemcideki çalıştırılabilir dosyanın baytlarına kadar uçtan uca doğrulanmasını sağlar. Bellek güvenliği varsayılan olarak açıktır, büyük sistemlerin işlevsel doğruluk kanıtlarına ölçeklenir ve ortama dair varsayımlarını açıkça belirtir.
- **Hızlı derleme**: Rattle, Rust'tan 10× hızlı hata ayıklama derlemeleri ve hızlı artımlı derlemeler hedefler: artımlı kipte düzenlemeden ikiliye 100ms'den az.
- **Hızlı ikililer**: Rattle, Rust kadar ifade gücüne sahiptir ve işletim sistemi çekirdekleri ve sürücülerden dil çalışma zamanlarına ve dağıtık sistemlere kadar alt düzey sistem programlamaya uygundur. LLVM O3 ile yarışabilen, tümüyle doğrulanmış, kendine yeten bir O3 arka ucu vardır.

Rattle'ı, güçlü doğruluk garantileri ve görece küçük bir güvenilen kod tabanıyla yüksek başarımlı genel amaçlı programlar geliştirilebilsin diye yaptık. Tasarımı, büyük kod tabanları ve artan model zekâsıyla ölçeklenmek üzere kuruldu: daha akıllı modeller giderek karmaşıklaşan gerçekleştirimlerin kanıtlarını makineleştirmeye yardım eder. Kodun çoğunu LLM'ler yazarken doğru ve güvenli yazılım için biçimsel doğrulamanın kilit teknoloji olduğuna inanıyoruz.

Depoda birkaç ana parça vardır:

| Klasör | İçerik |
|---|---|
| [`rattle/`](../../rattle/README.md) | Rattle dili: derleyici, program mantığı, standart kitaplık ve örnekler |
| [`antt/`](../../antt/README.md) | AnTT: sözleşme ve kanıtlar için bağımlı tip kuramı ve kanıt yardımcısı |
| [`x86-model/`](../../x86-model/README.md) | Lean ve AnTT ile x86 işlemcilerinin ve Linux süreçlerinin biçimsel modeli |

## Gezinti

Rattle fonksiyonları AnTT ile yazılan `requires` ve `ensures` sözleşmeleriyle işaretlenir. Örneğin [bu `Vec` erişimcisinde](../../rattle/tests/programs/vec/vec/src/lib.rt) sınır denetimi yoktur, çünkü her çağıran dizinin aralıkta olduğunu kanıtlar.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle, derleyicinin ara gösterimi MIR için tam tanımlı bir biçimsel anlambilime sahiptir ve bir fonksiyonun sözleşmeleri MIR'i üzerinde kanıt yükümlülüğüne dönüşür. Derleyici ardından MIR'i doğrulanmış arka uçlarla x86 Linux çalıştırılabilirine indirger ve her arka uç kaynak programın anlambilimini koruduğunu kanıtlamak zorundadır. Yüzey dilinin henüz tanımlı bir anlambilimi yoktur; ön ucun Rattle kaynağını MIR'e çevirişine güvenilir.

Derleyicinin kendisi [doğrudan AnTT'den önyüklenir](../../rattle/README.md#bootstrapping). Daha fazlası [tehdit modelinde](../../rattle/docs/THREAT_MODEL.md).

## Gösterimler

### Rattle

- Küçük bir ifade dilinden x86 çalıştırılabilirlerine [doğrulanmış bir derleyici](../../rattle/examples/exprc/README.md). Belirtimi yalnızca bir yorumlayıcıdır ve teoremi tek satırdır: Linux üretilen baytları yükleyip çalıştırdığında, yorumlayıcının döndürdüğünü yazdırırlar.
- Tüm dosya açmada ön ölçümlerimizdeki en hızlı doğrulanmamış kitaplık libdeflate'ten yaklaşık 1,5× hızlı [doğrulanmış bir zlib](../../rattle/examples/zlib/README.md). Üç gerçekleştirim 500 satırlık tek bir belirtimi karşılar; AVX-512 satır içi assembly bile kanıtlıdır.
- Gerçek sayılar üzerinde fizikten kayan nokta, SIMD ve iş parçacıklarına dek kanıtlanmış [doğrulanmış bir ışın izleyici](../../rattle/examples/ray_tracer/README.md). Belirtiminin işleme denklemine yakınsadığı kanıtlı, gerçekleştirimi milyonlarca şekilde üretim izleyicileriyle yarışıyor (ön sonuç).

### AnTT

- AnTT kitaplığı olarak [Lean'in Mathlib'inin neredeyse tamamı](../../antt/mathlib/README.md): 230.000'den fazla teorem çevrildi ve denetlendi.
- [Genelleştirilmiş Riemann hipotezinin mevcut bir Lean kanıtı](../../antt/mathlib/README.md), Levent Alpöge'nin Claude ile yaptığı kanıta dayanır; 1,4 GB AnTT terimine çevrilip denetlendi. Rattle programlarınızı denetleyen aynı denetleyici araştırma matematiğine de uzanır. Bu kanıtın henüz hakem değerlendirmesinden geçmediğini unutmayın.

### x86 işlemcilerinin biçimsel modeli

- [Linux modelde açılır](../../x86-model/x86-examples/README.md): dört işlemcide sıfırlamadan kabuğa. Sanal makinede ikinci bir Linux da açabilir. Model çalıştırılabilirdir (Lean'de) ve gerçek bir çekirdeği çalıştıracak kadar tamdır.
- [Tam kullanıcı uygulamaları](../../x86-model/x86-examples/README.md) çalışır: GCC, Python, JIT'li Java, nginx ve Doom. Lean bile model üzerinde çalışır ve modelin kendisi hakkındaki bir kanıtı orada denetler.
- Rattle derleyicisinin eşi olan [küçük bir ifade dili için Lean'de doğrulanmış derleyici](../../x86-model/x86-demo/README.md), modele karşı program kanıtlamayı gösterir.

## Başlarken

- Rattle programı yazmak için [derleyiciyi derleyin](../../rattle/README.md#building-from-source) ve [kılavuzu](../../rattle/docs/GUIDE.md) okuyun.
- AnTT öğrenmek için [girişi](../../antt/docs/primer.md) okuyun.
- Bir yapay zekâ modeliyle çalışmak için ona [skills](../../skills) verin. Agent Skills biçimindedir; aracınızın skills klasörüne kopyalayabilirsiniz.
- İkilileri x86 işlemci modelinde çalıştırmak için [derleme talimatlarını](../../x86-model/README.md#building) izleyin ve [örnek uygulamalara](../../x86-model/x86-examples/README.md) bakın.

## Güvenlik notları

[Tehdit modeli](../../rattle/docs/THREAT_MODEL.md) güvenilen temeli ve bilinen açıkları listeler. [AnTT README](../../antt/README.md#trusted-base) kanıt denetleyicisinin güvenilen temelini anlatır.

- AnTT'de de Rattle'da da bilinen açıklar var, başkaları da olabilir. Lütfen üretimde kullanmayın.
- Rattle araçlarının önyüklenmesi, henüz doğrulanmamış ve Rust araçları kullanan AnTT'ye dayanır. Rattle derleyicisi hakkındaki teoremler `rattle` çalıştırılabilirine katı biçimde aktarılmaz, çünkü AnTT ve musl ile statik bağlanır.
- Kanıtlarımız, gerçeklikle uyumu test edilmiş ama kanıtlanmamış bir x86 ve Linux modelinde biter. Model, çalışma sırasında kimsenin denetlemediği ortam varsayımları yapar. Örneğin CPU ve çekirdeğin hatasız olduğunu, hata ayıklayıcı takılı olmadığını ve (program dahil) kimsenin `/proc` üzerinden belleğine yazmadığını varsayar. [Tehdit modeli özetine](../../rattle/docs/THREAT_MODEL.md#the-machine) ve [Linux](../../x86-model/x86-user/docs/CLAIM.md) ile [işlemci](../../x86-model/x86/docs/CLAIM.md) için tam varsayım listelerine bakın.
- Denetim, düşmanca derleme dosyalarına veya sahte önbelleklere karşı korumaz. AnTT veya Bazel önbelleğini güvenmediğiniz kişi veya işlerle paylaşmayın.
- Rattle, kanıtsız derlenen programlar için hiçbir şey garanti etmez.
- `tools` ve `tests` klasörlerindeki betikler yalnızca güvenilen girdi içindir.

## Açık sorunlar

- **Etkiler**: sözleşmeler bir fonksiyonun hangi sistem çağrılarını yaptığını, panik yapıp yapmayacağını veya bitmeyebileceğini söyleyebilir, ama her iddianın ayrı bir mekanizması var. Yüzey dilinde bir etki sistemiyle birleştirilebilir mi?
- **Sözleşme okunabilirliği**: AnTT bilmeyenler sözleşmeleri nasıl anlar? Biçimsel yöntemlerin benimsenmesi için "başarı çukuru" nasıl kurulur?
- **Yığın ve öbek tükenmesinden durma olmadığını kanıtlamak**: Rattle'ın anlambilimi bunları modeller ama henüz dışlayamaz. Kaynak sınırları sözleşmelerde nasıl görünmeli ve iyileştiren arka uca nasıl aktarılmalı?
- **Canlılık ve sabit zaman kanıtı**: sonlanmayı kanıtlayabiliyoruz, ama canlılığı veya zamanlama ve yan kanallarla ilgili güvenlik özelliklerini henüz değil.
- **FFI için kanıtlar**: C çağrıları bildirilen sözleşmeyi aksiyom sayar ve hiçbir teorem son dosyayı kapsamaz. Diller arası teoremler kolayca bağlanabilir mi?
- **Çekirdek geliştirme için Rattle**: Rattle yüksek güvenceli çekirdekler için idealdir, ama bağımsız bir hedef, donanım modeli ve çağrı kuralı dışında assembly parçaları gerekir.
- **Daha çok hedef**: kitaplık crate'leri farklı mimari ve işletim sistemleri için nasıl kanıtlanmalı? Şimdilik yalnızca glibc'siz x86-64 Linux destekleniyor.
- **Doğrulamayı ölçekleme**: Rattle bugün tek bir Linux kullanıcı sürecini doğrular. Büyük dağıtık sistemler hakkında teoremlere nasıl varılır?
- **Aşamalı benimseme**: Rattle'ın mevcut Rust crate çizgesine ve JavaScript, JVM, .NET gibi ekosistemlerden aşamalı benimsenmesi nasıl kolaylaşır?
- **Araçlar ve paketler**: Rattle hâlâ Bazel ile yönetilen bir tek depo varsayar ve paket kayıt deposu sunmaz.

## Teşekkür

Rattle, programlama dilleri topluluğunun onlarca yıllık çalışmasına dayanır. En çok borçlu olduklarımız:

- **Rust**: Rattle'ın sözdizimi, tip sistemi, MIR'i ve standart kitaplığı Rust'ı, ödünç denetimi Polonius'u izler. Pinning tasarımı withoutboats'un yazılarından, özellikle Pinned Places'tan (withoutboats, 2024) gelir.
- **RustBelt ve ardılları**: program mantığımız Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) ve devamı (Gäher et al., OOPSLA 2026) ile Nola'ya (Matsushita et al., PLDI 2025) dayanır.
- **Anlambilim**: MIR anlambilimi MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) ve VIP'ten (Lepigre et al., POPL 2022) yararlanır.
- **Sonlanma ve kilitlenmesizlik**: Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) ve Ghost Signals (Reinhard et al., CAV 2021) çalışmalarını izleriz.
- **Doğrulanmış derleme**: arka uç kanıtlarımız CompCert (Leroy, CACM 2009) ve Concurrent CompCert (Cuellar et al., Princeton TR 2020) makaleleri ile Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency'yi (Cho et al., PLDI 2022) izler.
- **Derleyiciler ve çalışma zamanları**: jeneriklere yaklaşımımız Swift'ten, birçok iyileştirme LLVM'den, veri odaklı derleyici tasarımı Zig'den, ayırıcı tasarımı Mimalloc'tan (Leijen et al., APLAS 2019) gelir.
- **Tip kuramı**: AnTT, yüksek tümevarımlı tiplerle (Cavallo et al., POPL 2019) Cartesian cubical type theory (Angiuli et al., MSCS 2021) uygular. cooltt, redtt, Agda, cctt ve András Kovács'ın smalltt'sinden yararlanır; kitaplıkları Lean ve Mathlib'i izler.
- **İşlemci ve bellek modelleme**: x86 işlemcilerinin standart belirlenimci olmayan işlemsel anlambilimini uygularız. Komut anlambilimi Intel ve AMD kılavuzlarına ve Stratified Synthesis'e (Heule et al., PLDI 2016) benzer biçimde gözlenen deney verilerinin sentezine dayanır. Bellek modeli x86-TSO'dur (Sewell et al., CACM 2010).

Tam listeler: [Rattle'ın ilgili çalışmaları](../../rattle/RELATED_WORK.md), [AnTT kaynakları](../../antt/docs/sources.md) ve [notices](../../NOTICE).

## Teşekkürler

Open Rattle'ı destekledikleri için [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) ve [Latchkey](https://latchkey.dev)'e teşekkürler.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Lisans

Copyright 2026 Anthropic PBC

`NOTICE` dosyası veya bir klasörün lisansı aksini söylemedikçe kod [Apache License 2.0](../../LICENSE) ile lisanslıdır. [`NOTICE`](../../NOTICE) başkalarının işlerine ait bildirimleri içerir.
