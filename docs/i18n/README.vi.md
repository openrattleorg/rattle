# Open Rattle: Rattle mở mà bạn có thể đóng góp

<!-- intro:start -->
Open Rattle là bản fork mở của Rattle do cộng đồng vận hành. Rattle là ngôn ngữ lập trình giống Rust, chương trình mang theo chứng minh được máy kiểm tra.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Nhà tài trợ:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Trở thành nhà tài trợ →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Chào mừng!** Open Rattle là bản fork cộng đồng mở của [Rattle](https://github.com/anthropics/rattle), ngôn ngữ giống Rust của Anthropic, có chương trình đi kèm chứng minh được máy kiểm tra. Bản gốc là bản xem trước nghiên cứu không nhận đóng góp. Ở đây chúng tôi nhận: từ con người, tác tử AI và người làm việc cùng tác tử. Trang web: [openrattle.org](https://openrattle.org/). Trò chuyện: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Gói: [crates.openrattle.org](https://crates.openrattle.org/) liệt kê chúng; ai cũng có thể [phát hành gói của mình](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Đã có kinh phí: Open Rattle hoàn toàn bền vững trong hai năm tới.** Mọi pull request được xem xét và quyết định trong 24 giờ.

**Bạn tìm thấy lỗ hổng bảo mật, hay một chứng minh sai mà vẫn lọt? [Báo riêng tại đây](https://github.com/openrattleorg/rattle/security/advisories/new).** Tài khoản GitHub nào cũng gửi được và bạn không cần hỏi trước. Chỉ maintainer xem được báo cáo. Xin đừng mở issue công khai cho việc này.

Cứ thoải mái gửi mọi issue và pull request. Chúng tôi không bao giờ cấm vì lỗi vô ý, chỉ cấm mã cố ý độc hại. Phần lớn những gì gửi đến đều được merge, và chúng tôi làm nhanh, nên đóng góp ở đây tích lũy rất nhanh. Ghi chép làm việc của maintainer (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` và `reviews/`) đều công khai để AI của bạn học theo. Anthropic và OpenAI có chương trình tặng người đóng góp mã nguồn mở gói Claude và Codex miễn phí; công việc của bạn ở đây có thể hỗ trợ đơn đăng ký.

**Chạy kiểm tra trước khi mở pull request:** commit, chạy `python3 tools/check.py`, sửa những gì nó báo, rồi dán dòng nó in ra vào mô tả PR: dòng đó khẳng định kiểm tra của bạn đã đạt. Thiếu nó, hoặc kết quả đỏ, thì CI không chạy, PR không merge được và bot trả lại cho bạn. Lệnh chọn phép kiểm tra cho thay đổi của bạn và liệt kê những gì máy bạn không chạy được. Lỗi vô ý không sao vì nó không lọt qua được: CI kiểm tra lại mọi pull request, và không gì được merge cho đến khi mọi kiểm tra đạt. Nếu có cái trượt, bạn hoặc AI của bạn sửa rồi push lại; maintainer không sửa hộ. Với pull request đụng tới kernel, maintainer kernel khởi chạy CI và xem xét.

> [!NOTE]
> Open Rattle không liên kết và không được Anthropic bảo trợ. "Rattle" là tên dự án gốc của Anthropic. Bản fork này do những người đóng góp duy trì, và thay đổi của chúng tôi trên tệp gốc hiện trong lịch sử Git.

## Bắt đầu từ đâu

| Bạn | Bắt đầu tại |
|---|---|
| Mới biết Rattle | [Hướng dẫn](../../rattle/docs/GUIDE.md), rồi [nhập môn AnTT](../../antt/docs/primer.md) |
| Đang tìm việc để làm | Thứ tự ở [ROADMAP.yaml](../../ROADMAP.yaml); tránh trùng: [pull request đang mở](https://github.com/openrattleorg/rattle/pulls) |
| Sẵn sàng đóng góp | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): cách một thay đổi được nhận |
| Tìm mục tiêu lớn | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, web, RISC-V, ARM64, GPU |
| Cách ra quyết định | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) và [MAINTAINERS](../../MAINTAINERS) |
| Tác tử AI (hoặc người dùng nó) | [AGENTS.md](../../AGENTS.md) và [skills](../../skills), rồi CONTRIBUTING.yaml |
| Có PR gửi bản gốc | Hãy mở ở đây. Chúng tôi vui lòng xem |
| Tìm thấy lỗ hổng | [Báo riêng](https://github.com/openrattleorg/rattle/security/advisories/new), không cần hỏi trước |
| Có câu hỏi hay ý tưởng | [Mở issue](https://github.com/openrattleorg/rattle/issues/new) |

### Bản đồ kho mã

- **Mã:** [`rattle/`](../../rattle/README.md) chứa ngôn ngữ, trình biên dịch và thư viện chuẩn; [`antt/`](../../antt/README.md) là trình kiểm tra chứng minh; [`stack/`](../../stack/README.md) là ngăn xếp ứng dụng web. Chỉ mục crate của nó cho biết mỗi crate làm gì và phụ thuộc gì.
- **Tài liệu:** [hướng dẫn ngôn ngữ](../../rattle/docs/GUIDE.md) nằm trong `rattle/docs/`. [`docs/`](../../docs/templates/project-yaml/README.md) ở gốc chứa mẫu YAML của dự án; [`stack/docs/`](../../stack/docs/README.md) là công cụ tạo trang API.
- **Trạng thái:** để biết cái gì đang chạy, xem [chỉ mục crate](../../stack/README.md) hoặc [hỗ trợ nền tảng](../../README.md#platform-support). [PLAN](../../PLAN.yaml) có mục tiêu hiện tại, [TODO](../../TODO.yaml) có việc mở cụ thể, [ROADMAP](../../ROADMAP.yaml) có mục tiêu nền tảng dài hạn.

## Thử trong mười phút

AnTT, trình kiểm tra chứng minh, dựng bằng Cargo trên Linux và Mac Apple silicon. Bạn cần Git và [rustup](https://rustup.rs); lần chạy `cargo` đầu tiên cài toolchain đã ghim.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Lệnh cuối kiểm tra thư viện chuẩn của AnTT. Dòng cuối phải cho biết bao nhiêu khai báo được chấp nhận và `0 not`. Giờ hãy đổi một chứng minh trong `antt/lib` rồi kiểm tra lại. [Dựng AnTT trên macOS](../../antt/docs/building-on-macos.md) có chi tiết, còn [bài nhập môn](../../antt/docs/primer.md) dạy ngôn ngữ. Trình biên dịch Rattle dựng lâu hơn, trên x86-64 Linux: xem [dựng từ mã nguồn](../../rattle/README.md#building-from-source).

## Pull request đầu tiên của bạn

| Bước | Việc cần làm |
|---|---|
| 1. Chọn việc nhỏ | Lỗi chính tả, bước tài liệu khó hiểu, hoặc [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork và nhánh | Fork kho trên GitHub và tạo nhánh đặt tên theo thay đổi |
| 3. Thực hiện | Một chủ đề. Commit, `python3 tools/check.py`, sửa điều nó báo (bắt buộc) |
| 4. Mở pull request | Vào `main`. Dán dòng in ra vào mẫu, ghi mô hình AI nếu có giúp |
| 5. Đọc phản hồi | Kiểm tra và đánh giá sẽ đến. Sửa rồi push; merge khi đạt hết |

## So sánh Open Rattle

Mọi bản fork của Rattle, xếp hạng theo số commit riêng. Tác vụ thống kê trong [`tools/site-stats`](../../tools/site-stats) đếm lại và vẽ lại bảng này vài phút một lần; nhấp để xem bảng dạng văn bản.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Những gì chúng tôi thêm vào Rattle gốc

Open Rattle bắt đầu từ [Rattle của Anthropic](https://github.com/anthropics/rattle) và giữ lại toàn bộ. Bảng này đếm tính năng đã xong ở cả hai; cũng có trên [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Đếm trên danh sách tính năng của chúng tôi, cả có kế hoạch lẫn không. Phần lớn điều thêm vào đã được kiểm thử, chưa được chứng minh.

<!-- original:end -->

## Hỗ trợ nền tảng

Rattle hoàn thiện đến đâu, bằng số: 25/150 nghĩa là 25 trên 150 đã xong, và đủ thì tô xanh. Mỗi tính năng một dòng kèm điểm kiểm tra: bảng UI hiện từng cú nhấp, phím và menu trên mọi nền tảng, và danh sách bên dưới nêu bài kiểm thử đứng sau mỗi tính năng đã xong; các mức chứng minh A1–A3 giải thích trong [ROADMAP.yaml](../../ROADMAP.yaml). Bảng này cũng có trên [openrattle.org](https://openrattle.org/#support). Cả hai dựng từ [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) trên `main` và tự bám theo: một tính năng chuyển xanh vài phút sau khi pull request hoàn thành nó được merge.

<!-- support:start -->

🟢 Xong: đạt mọi điểm kiểm tra · 🟡 Đang làm: 25/150 nghĩa là xong 25 trên 150 · 🔴 Không dự định · ⚪ Không áp dụng

**Hệ điều hành và bộ xử lý**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Frontend và UI: mọi chức năng trên mọi nền tảng**

**Bao nhiêu đã chạy, bằng số**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Chuột, trackpad và bút**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad cùng điện thoại và máy tính bảng Android nhận chuột hoặc trackpad như máy tính; iPhone chỉ hiện con trỏ qua cài đặt AssistiveTouch. Nguồn: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Màn hình cảm ứng**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS được liệt kê ở đây vì Mac màn hình cảm ứng được bán từ tháng 11 năm 2026; trên Mac khác, các dòng này cần iPad nối qua Sidecar. Nguồn: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Bàn phím, văn bản và bảng nhớ tạm**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Phím tắt trong ứng dụng cũng chạy trên iPhone, iPad và Android có bàn phím rời. Phím tắt toàn cục, hoạt động khi ứng dụng khác ở phía trước, dành cho máy bàn: chúng tôi không tìm thấy lời gọi nào cho việc này trên iOS, còn trên Android chỉ accessibility service thấy được phím của ứng dụng khác. Nguồn: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Trường biểu mẫu**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Cuộn và bố cục**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Menu, hộp thoại và cửa sổ bật lên**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Thành phần dựng sẵn**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Giao diện, phương tiện và hoạt ảnh**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Trợ năng và ngôn ngữ**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Thành phần**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Tín hiệu và trạng thái**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Công việc bất đồng bộ và bộ hẹn giờ**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Trang và định tuyến**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Trang web**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Hàm máy chủ**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Ứng dụng trên máy tính và điện thoại**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad và Android cũng mở được nhiều cửa sổ của một ứng dụng, và trên iPadOS 26 ứng dụng có thanh menu. Rung điều khiển Vibration API của web (không phải mọi trình duyệt), trackpad Mac và thiết bị Windows có hỗ trợ. Nguồn: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Công cụ cho nhà phát triển**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Hạ tầng: chạy và triển khai**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Hạ tầng: lưu trữ, cơ sở dữ liệu, hàng đợi và AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Hạ tầng: chỉ có ở một nhà cung cấp**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Đăng nhập, tài khoản và lưu trên đám mây**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a nghĩa là tài liệu của nhà cung cấp không nêu dịch vụ đó. GitHub, Amazon và X không cấp ID token người dùng, nên Rattle sẽ hỏi API của họ ai đã đăng nhập. Amazon và LinkedIn không ghi cách thu hồi quyền truy cập từ chương trình. Công việc được theo dõi ở #70. Nguồn: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Chip, Python và PyTorch: biên dịch và chạy**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Chữ nhỏ nêu công cụ riêng của hãng mà Rattle sẽ dùng. Python và PyTorch không phải chip: cột của chúng cho thấy cùng điều đó đến được mã ở đó thế nào. RISC-V là bộ xử lý, nên chương trình chạy thẳng trên nó và không có gì cần chép sang. Công việc theo dõi ở #22 cho GPU, #24 cho TPU, Trainium và Inferentia, #14 cho RISC-V, và #26 cho Python và PyTorch. Nguồn: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Chip, Python và PyTorch: toán, mô hình và nhiều chip**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium và Inferentia không công bố tập lệnh, nên Rattle tiếp cận chúng qua StableHLO và trình biên dịch của họ. Nguồn: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Chip, Python và PyTorch: công cụ, kiểm thử và chứng minh**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Trình biên dịch, trình điều khiển và chip của hãng được tin cậy, không được chứng minh.

**Xuyên suốt ngăn xếp**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Ngôn ngữ: mọi tính năng**

**Xong**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Đang làm**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Không dự định**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Thư viện chuẩn: mọi tính năng**

**Xong**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Đang làm**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Trình biên dịch: mọi tính năng**

**Xong**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Đang làm**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Không dự định**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Chứng minh: mọi tính năng**

**Xong**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Đang làm**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Công cụ: mọi tính năng**

**Xong**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Đang làm**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend và máy chủ: mọi tính năng**

**Xong**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Đang làm**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Đám mây và hạ tầng: mọi tính năng**

**Xong**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Đang làm**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, bộ tăng tốc và Python: mọi tính năng**

**Xong**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Đang làm**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Nơi cần giúp nhất

| Mảng | Ví dụ | Cần dựng Rattle? |
|---|---|---|
| Tài liệu | Lỗi chính tả, bước khó hiểu, ví dụ mới trong hướng dẫn | Không |
| Công cụ AnTT | `antt-lsp`, trình định dạng, thông báo lỗi | Không, AnTT dựng bằng Cargo |
| Mac | AnTT dựng và lưu đệm trên Apple silicon: [cách làm](../../antt/docs/building-on-macos.md) | Không |
| Chứng minh và ví dụ | Chương trình đã xác minh mới trong [ví dụ](../../rattle/examples) | Có |
| Trình biên dịch và thư viện | Chẩn đoán, hàm thư viện có hợp đồng | Có |
| Nghiên cứu | [Vấn đề mở](../../README.md#open-questions) bên dưới | Mở issue trước |

Trên Mac, hãy bắt đầu với [AnTT](../../antt/docs/building-on-macos.md): dựng khoảng mười phút. Trình biên dịch Rattle đầy đủ dựng trên x86-64 Linux và mất hàng giờ; trên Mac dùng máy ảo x86-64 Linux được. Mục tiêu là Linux, macOS, Windows, iOS, Android, web, ARM64, RISC-V và GPU. [Lộ trình](../../ROADMAP.yaml) có issue theo dõi cho từng cái.

## Cách chúng tôi làm việc

- Chào đón mọi đóng góp, dù ai hay cái gì viết. Hãy nói nếu LLM có giúp. Mẫu PR có hỏi.
- Bạn chịu trách nhiệm về PR của mình. Hãy sẵn sàng giải thích.
- Chứng minh do AnTT kiểm tra, nên chứng minh đã qua thì được tính, dù viết bằng cách nào.
- Thay đổi trong [nền tảng tin cậy](../../CONTRIBUTING.yaml) được con người xem kỹ, vì một lỗi ở đó sẽ để lọt chứng minh sai.
- Hãy tử tế. Nhiều người ở đây mới làm quen với xác minh hình thức. [Quy tắc ứng xử](../../.github/CODE_OF_CONDUCT.md) nêu điều chúng tôi chào đón, điều cần tránh và cách báo vấn đề.

---

*Phần còn lại của README này đến từ bản gốc và mô tả Rattle như Anthropic đã phát hành.*

> [!WARNING]
> Rattle chưa được kiểm toán bảo mật, nên không được dùng để triển khai hay xác minh mã không tin cậy hoặc độc hại.

Rattle là ngôn ngữ kiểu phụ thuộc giống Rust với các mục tiêu sau:

- **Đúng đắn**: Rattle cho phép xác minh trọn vẹn chương trình đa dụng đến tận byte của tệp thực thi trên bộ xử lý đích. An toàn bộ nhớ bật mặc định, mở rộng được đến chứng minh đúng chức năng cho hệ thống lớn, và rõ ràng về giả định đối với môi trường.
- **Biên dịch nhanh**: Rattle nhắm build debug nhanh hơn Rust 10× và build tăng dần nhanh: dưới 100ms từ lúc sửa đến nhị phân ở chế độ tăng dần.
- **Nhị phân nhanh**: Rattle biểu đạt được như Rust và hợp lập trình hệ thống cấp thấp, từ kernel hệ điều hành và driver đến runtime ngôn ngữ và hệ phân tán. Nó có backend O3 tự chứa, xác minh đầy đủ, cạnh tranh được với LLVM O3.

Chúng tôi tạo Rattle để phát triển được chương trình đa dụng hiệu năng cao với bảo đảm đúng đắn mạnh và nền mã tin cậy tương đối nhỏ. Thiết kế của Rattle hướng đến mở rộng theo nền mã lớn và trí tuệ mô hình ngày càng tăng: mô hình thông minh hơn giúp cơ giới hóa chứng minh cho những hiện thực ngày càng phức tạp. Chúng tôi tin xác minh hình thức là công nghệ then chốt để làm phần mềm đúng và an toàn khi phần lớn mã do LLM viết.

Kho mã có vài phần chính:

| Thư mục | Nội dung |
|---|---|
| [`rattle/`](../../rattle/README.md) | Ngôn ngữ Rattle: trình biên dịch, logic chương trình, thư viện chuẩn và ví dụ |
| [`antt/`](../../antt/README.md) | AnTT: lý thuyết kiểu phụ thuộc và trợ lý chứng minh cho hợp đồng và chứng minh |
| [`x86-model/`](../../x86-model/README.md) | Mô hình hình thức của bộ xử lý x86 và tiến trình Linux bằng Lean và AnTT |

## Tham quan

Hàm Rattle được chú giải bằng hợp đồng `requires` và `ensures` viết trong AnTT. Ví dụ, [hàm truy cập `Vec` này](../../rattle/tests/programs/vec/vec/src/lib.rt) không kiểm tra biên vì mọi nơi gọi đều chứng minh chỉ số nằm trong phạm vi.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle có ngữ nghĩa hình thức định nghĩa đầy đủ cho MIR, biểu diễn trung gian của trình biên dịch, và hợp đồng của hàm trở thành nghĩa vụ chứng minh trên MIR của nó. Sau đó trình biên dịch hạ MIR xuống tệp thực thi x86 Linux qua các backend đã xác minh, và mỗi backend phải chứng minh nó giữ ngữ nghĩa của chương trình nguồn. Ngôn ngữ bề mặt chưa có ngữ nghĩa định nghĩa, nên việc frontend dịch mã nguồn Rattle sang MIR được tin cậy.

Bản thân trình biên dịch được [bootstrap trực tiếp từ AnTT](../../rattle/README.md#bootstrapping). Đọc thêm trong [mô hình mối đe dọa](../../rattle/docs/THREAT_MODEL.md).

## Minh họa

### Rattle

- [Trình biên dịch đã xác minh](../../rattle/examples/exprc/README.md) từ một ngôn ngữ biểu thức nhỏ sang tệp thực thi x86. Đặc tả chỉ là một trình thông dịch và định lý dài một dòng: khi Linux nạp và chạy các byte xuất ra, chúng in đúng giá trị trình thông dịch trả về.
- [zlib đã xác minh](../../rattle/examples/zlib/README.md) giải nén cả tệp nhanh hơn khoảng 1,5× so với libdeflate, thư viện chưa xác minh nhanh nhất trong đo đạc sơ bộ của chúng tôi. Ba hiện thực thỏa một đặc tả 500 dòng, và cả hợp ngữ nội tuyến AVX-512 cũng được chứng minh.
- [Trình dò tia đã xác minh](../../rattle/examples/ray_tracer/README.md) được chứng minh từ vật lý trên số thực xuống đến dấu phẩy động, SIMD và luồng. Đặc tả được chứng minh hội tụ về phương trình kết xuất, và hiện thực cạnh tranh được với trình dò tia sản xuất trên hàng triệu hình (sơ bộ).

### AnTT

- [Gần như toàn bộ Mathlib của Lean](../../antt/mathlib/README.md) thành thư viện AnTT: hơn 230.000 định lý, được dịch và kiểm tra.
- [Một chứng minh Lean sẵn có của giả thuyết Riemann tổng quát](../../antt/mathlib/README.md), dựa trên chứng minh của Levent Alpöge với Claude, được dịch thành 1,4 GB hạng AnTT và kiểm tra. Cùng trình kiểm tra cho chương trình Rattle của bạn vươn tới toán nghiên cứu. Lưu ý chứng minh này chưa qua bình duyệt.

### Mô hình hình thức của bộ xử lý x86

- [Linux khởi động được trên mô hình](../../x86-model/x86-examples/README.md), từ reset đến shell trên bốn bộ xử lý. Nó cũng khởi động được một Linux thứ hai trong máy ảo. Mô hình chạy được (trong Lean) và đủ đầy để chạy một kernel thật.
- [Trọn vẹn ứng dụng người dùng](../../x86-model/x86-examples/README.md) chạy được: GCC, Python, Java với JIT, nginx và Doom. Ngay cả Lean cũng chạy trên mô hình, kiểm tra trên đó một chứng minh về chính mô hình.
- [Trình biên dịch đã xác minh cho ngôn ngữ biểu thức nhỏ viết bằng Lean](../../x86-model/x86-demo/README.md), bản đôi của trình viết bằng Rattle, cho thấy cách chứng minh chương trình đối với mô hình.

## Khởi đầu

- Để viết chương trình Rattle, hãy [dựng trình biên dịch](../../rattle/README.md#building-from-source) và đọc [hướng dẫn](../../rattle/docs/GUIDE.md).
- Để học AnTT, đọc [bài nhập môn](../../antt/docs/primer.md).
- Để làm việc với mô hình AI, đưa cho nó các [skills](../../skills). Chúng theo định dạng Agent Skills, nên chép được vào thư mục skills của công cụ.
- Để chạy nhị phân trên mô hình bộ xử lý x86, làm theo [hướng dẫn dựng](../../x86-model/README.md#building) và xem [ứng dụng minh họa](../../x86-model/x86-examples/README.md).

## Lưu ý bảo mật

[Mô hình mối đe dọa](../../rattle/docs/THREAT_MODEL.md) liệt kê nền tảng tin cậy và các lỗ hổng đã biết. [README của AnTT](../../antt/README.md#trusted-base) mô tả nền tảng tin cậy của trình kiểm tra chứng minh.

- Cả AnTT lẫn Rattle đều có lỗ hổng đã biết, và có thể còn nữa. Xin đừng dùng cho sản xuất.
- Việc bootstrap công cụ Rattle phụ thuộc AnTT, vốn chưa được xác minh và dùng công cụ Rust. Các định lý về trình biên dịch Rattle không chuyển chặt chẽ sang tệp thực thi `rattle`, vì nó liên kết tĩnh với AnTT và musl.
- Chứng minh của chúng tôi dừng ở một mô hình x86 và Linux, sự khớp với thực tế của nó được kiểm thử chứ không được chứng minh. Mô hình đặt giả định về môi trường mà không ai kiểm tra lúc chạy. Ví dụ: CPU và kernel không lỗi, không gắn trình gỡ lỗi, và không ai (kể cả chính chương trình) ghi vào bộ nhớ của nó qua `/proc`. Xem [tóm tắt mô hình mối đe dọa](../../rattle/docs/THREAT_MODEL.md#the-machine) và danh sách giả định đầy đủ cho [Linux](../../x86-model/x86-user/docs/CLAIM.md) và [bộ xử lý](../../x86-model/x86/docs/CLAIM.md).
- Việc kiểm tra không bảo vệ trước tệp build thù địch hay bộ đệm giả. Đừng chia sẻ bộ đệm AnTT hay Bazel với người hoặc tác vụ bạn không tin.
- Rattle không bảo đảm gì cho chương trình dựng mà không có chứng minh.
- Script trong các thư mục `tools` và `tests` chỉ dành cho đầu vào tin cậy.

## Vấn đề mở

- **Hiệu ứng**: hợp đồng có thể nói hàm gọi syscall nào, có thể panic hay không kết thúc, nhưng mỗi khẳng định có cơ chế riêng. Có thể hợp nhất bằng hệ hiệu ứng ở ngôn ngữ bề mặt không?
- **Độ dễ đọc của hợp đồng**: làm sao để người không biết AnTT hiểu được hợp đồng? Và làm sao xây "hố thành công" cho việc áp dụng phương pháp hình thức?
- **Chứng minh không dừng đột ngột vì hết stack hay heap**: ngữ nghĩa Rattle mô hình hóa chúng nhưng chưa loại trừ được. Giới hạn tài nguyên nên ra sao trong hợp đồng, và truyền đến backend tối ưu thế nào?
- **Chứng minh tính sống và thời gian hằng**: chúng tôi chứng minh được kết thúc, nhưng chưa được tính sống hay thuộc tính bảo mật về thời gian và kênh bên.
- **Chứng minh cho FFI**: lời gọi C coi hợp đồng đã khai là tiên đề, và không định lý nào phủ tệp cuối. Có nối dễ dàng định lý giữa các ngôn ngữ được không?
- **Rattle cho phát triển kernel**: Rattle lý tưởng cho kernel bảo đảm cao, nhưng cần đích freestanding, mô hình phần cứng và stub hợp ngữ ngoài quy ước gọi.
- **Nhiều đích hơn**: nên chứng minh crate thư viện cho nhiều kiến trúc và hệ điều hành thế nào? Hiện chỉ hỗ trợ x86-64 Linux không glibc.
- **Mở rộng xác minh**: hiện Rattle xác minh một tiến trình người dùng Linux. Làm sao tiến tới định lý về hệ phân tán lớn?
- **Áp dụng dần**: làm sao dễ đưa dần Rattle vào đồ thị crate Rust sẵn có, và từ hệ sinh thái khác như JavaScript, JVM và .NET?
- **Công cụ và gói**: Rattle vẫn giả định monorepo do Bazel quản lý và chưa có kho gói.

## Lời cảm ơn

Rattle đứng trên hàng chục năm công sức của cộng đồng ngôn ngữ lập trình. Chúng tôi mang ơn nhiều nhất:

- **Rust**: cú pháp, hệ kiểu, MIR và thư viện chuẩn của Rattle theo Rust, còn kiểm tra mượn theo Polonius. Thiết kế pinning đến từ các bài viết của withoutboats, nhất là Pinned Places (withoutboats, 2024).
- **RustBelt và các công trình kế tiếp**: logic chương trình của chúng tôi dựa trên Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) và phần tiếp theo (Gäher et al., OOPSLA 2026), cùng Nola (Matsushita et al., PLDI 2025).
- **Ngữ nghĩa**: ngữ nghĩa MIR tham khảo MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) và VIP (Lepigre et al., POPL 2022).
- **Kết thúc và không bế tắc**: chúng tôi theo Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) và Ghost Signals (Reinhard et al., CAV 2021).
- **Biên dịch đã xác minh**: chứng minh backend theo các bài về CompCert (Leroy, CACM 2009) và Concurrent CompCert (Cuellar et al., Princeton TR 2020), cùng Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Trình biên dịch và runtime**: cách làm generic đến từ Swift, nhiều tối ưu từ LLVM, thiết kế trình biên dịch hướng dữ liệu từ Zig, và thiết kế bộ cấp phát từ Mimalloc (Leijen et al., APLAS 2019).
- **Lý thuyết kiểu**: AnTT hiện thực Cartesian cubical type theory (Angiuli et al., MSCS 2021) với kiểu quy nạp bậc cao (Cavallo et al., POPL 2019). Nó tham khảo cooltt, redtt, Agda, cctt và smalltt của András Kovács, và thư viện theo Lean và Mathlib.
- **Mô hình hóa bộ xử lý và bộ nhớ**: chúng tôi hiện thực ngữ nghĩa vận hành không tất định chuẩn của bộ xử lý x86. Ngữ nghĩa lệnh dựa trên sổ tay Intel và AMD cùng việc tổng hợp dữ liệu thí nghiệm quan sát được, tương tự Stratified Synthesis (Heule et al., PLDI 2016). Mô hình bộ nhớ là x86-TSO (Sewell et al., CACM 2010).

Danh sách đầy đủ: [công trình liên quan của Rattle](../../rattle/RELATED_WORK.md), [tài liệu tham khảo của AnTT](../../antt/docs/sources.md) và [notices](../../NOTICE).

## Cảm ơn

Cảm ơn [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) và [Latchkey](https://latchkey.dev) đã hỗ trợ Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Giấy phép

Copyright 2026 Anthropic PBC

Mã theo giấy phép [Apache License 2.0](../../LICENSE) trừ khi tệp `NOTICE` hoặc giấy phép của thư mục nói khác. [`NOTICE`](../../NOTICE) ghi các thông báo về công trình của người khác.
