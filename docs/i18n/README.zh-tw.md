# Open Rattle：你可以參與貢獻的開源 Rattle

<!-- intro:start -->
Open Rattle 是 Rattle 的開源社群分支。Rattle 是一種類似 Rust 的程式語言，程式附帶機器檢查的證明。
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**贊助商:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[成為贊助商 →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**歡迎！** Open Rattle 是 [Rattle](https://github.com/anthropics/rattle) 的開源社群分支，Rattle 是 Anthropic 推出的類似 Rust 的語言，程式附帶機器檢查的證明。上游是不接受貢獻的研究預覽版。在這裡，我們接受：來自人類、AI 代理，以及與代理協作的人。網站：[openrattle.org](https://openrattle.org/)。聊天：[Discord](https://discord.gg/gbQxNXMdR2)。Reddit：[r/openrattle](https://www.reddit.com/r/openrattle/)。套件：[crates.openrattle.org](https://crates.openrattle.org/) 列出了它們；任何人都可以[發布一個](../../stack/cargo-rattle/GUIDE.md#publish-a-package)。

**資金已到位：Open Rattle 在未來兩年內完全永續。** 每個拉取請求都會被檢查，並在 24 小時內得到結果。

**發現了安全漏洞，或能通過檢查的錯誤證明？[在這裡私下回報](https://github.com/openrattleorg/rattle/security/advisories/new)。** 任何 GitHub 帳號都可以提交，不需事先徵得我們同意。只有維護者能看到。請不要為此公開提交議題。

歡迎提交任何問題或拉取請求。我們從不因無心之失封鎖任何人，只封鎖蓄意作惡的程式碼。提交的內容大多會合併，而且進展很快，所以貢獻在這裡累積得很快。維護者自己的筆記（`MISTAKES.yaml`、`TODO.yaml`、`OPTIMIZE.yaml` 和 `reviews/`）是公開的，你的 AI 可以從中學習。Anthropic 和 OpenAI 有向開源貢獻者提供免費 Claude 和 Codex 訂閱的方案：你在這裡的成果可以為申請加分。

**提交拉取請求前請執行檢查：**先提交程式碼，執行 `python3 tools/check.py`，修正它回報的問題，並把它印出的那一行寫進 PR 描述：它聲明你的檢查已通過。缺少這一行或結果為紅色時，CI 不會啟動，PR 無法合併，機器人會把它退回給你。該指令會根據你的改動挑選檢查項目，並列出你的機器無法執行的部分。無心之失沒關係，因為錯誤混不進去：CI 會重新檢查每個拉取請求，所有檢查通過之前什麼都不會合併。某項失敗時，由你或你的 AI 修正後重新推送；維護者不會替你修。涉及核心的拉取請求由核心維護者啟動 CI 並審查。

> [!NOTE]
> Open Rattle 與 Anthropic 無關聯，也未獲其認可。「Rattle」是 Anthropic 上游專案的名稱。本分支由其貢獻者營運，我們對上游檔案的改動記錄在 Git 歷史中。

## 從這裡開始

| 你是 | 從這裡開始 |
|---|---|
| Rattle 新手 | [語言指南](../../rattle/docs/GUIDE.md)，接著是 [AnTT 入門](../../antt/docs/primer.md) |
| 想找點事做 | 查看 [ROADMAP.yaml](../../ROADMAP.yaml) 了解順序，查看[開放中的拉取請求](https://github.com/openrattleorg/rattle/pulls)避免重複勞動 |
| 準備貢獻 | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml)：改動如何進入專案 |
| 尋找大目標 | [ROADMAP.yaml](../../ROADMAP.yaml)：Windows、macOS、iOS、Android、Web、RISC-V、ARM64、GPU |
| 決策如何做出 | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) 和 [MAINTAINERS](../../MAINTAINERS) |
| AI 代理（或代理的使用者） | [AGENTS.md](../../AGENTS.md) 和 [skills](../../skills)，接著是 CONTRIBUTING.yaml |
| 在上游提過 PR 的人 | 改到這裡提交。我們很樂意審查 |
| 發現安全漏洞的人 | [私下回報](https://github.com/openrattleorg/rattle/security/advisories/new)，不需事先詢問 |
| 有問題或想法的人 | [提交一個議題](https://github.com/openrattleorg/rattle/issues/new) |

### 儲存庫結構

- **程式碼：**[`rattle/`](../../rattle/README.md) 包含語言、編譯器和標準函式庫；[`antt/`](../../antt/README.md) 是證明檢查器；[`stack/`](../../stack/README.md) 是 Web 應用技術堆疊。其 crate 索引說明了每個 crate 的功能和相依關係。
- **文件：**[語言指南](../../rattle/docs/GUIDE.md)位於 `rattle/docs/`。根目錄的 [`docs/`](../../docs/templates/project-yaml/README.md) 存放專案 YAML 範本；[`stack/docs/`](../../stack/docs/README.md) 是產生 API 頁面的工具。
- **狀態：**先看 [crate 索引](../../stack/README.md)或[平台支援](../../README.md#platform-support)了解現在可用的部分。[PLAN](../../PLAN.yaml) 列出目前目標，[TODO](../../TODO.yaml) 列出具體的待辦工作，[ROADMAP](../../ROADMAP.yaml) 規劃長期的平台目標。

## 十分鐘上手

證明檢查器 AnTT 使用 Cargo 在 Linux 和 Apple 晶片的 Mac 上建置。你需要 Git 和 [rustup](https://rustup.rs)；第一次執行 `cargo` 時會安裝固定版本的工具鏈。

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

最後一個指令檢查 AnTT 的標準函式庫。最後一行應顯示接受了多少條宣告，以及 `0 not`。現在你可以修改 `antt/lib` 下的某個證明並再次檢查。詳見[在 macOS 上建置 AnTT](../../antt/docs/building-on-macos.md)，[入門教學](../../antt/docs/primer.md)講解語言本身。Rattle 編譯器在 x86-64 Linux 上建置，耗時更長：參見[從原始碼建置](../../rattle/README.md#building-from-source)。

## 你的第一個拉取請求

| 步驟 | 做什麼 |
|---|---|
| 1. 選一件小事 | 錯字、文件中不清楚的步驟，或一個 [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. 分叉並建分支 | 在 GitHub 上分叉本儲存庫，建一個以改動命名的分支 |
| 3. 做出改動 | 只做一個主題。提交後執行 `python3 tools/check.py` 並修正它回報的問題（必須） |
| 4. 發起拉取請求 | 目標為 `main`。把指令印出的那一行填入範本，如有 AI 模型協助請說明是哪個 |
| 5. 閱讀回覆 | 檢查結果和審查意見會回傳。修正後重新推送；所有檢查通過即合併 |

## Open Rattle 的比較情況

Rattle 的所有分支，依各自獨有的提交數排名。[`tools/site-stats`](../../tools/site-stats) 中的統計工作每隔幾分鐘重新計數並重繪此表；點擊可查看文字版。

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## 我們在原版 Rattle 基礎上增加了什麼

Open Rattle 從 [Anthropic 的 Rattle](https://github.com/anthropics/rattle) 起步，並保留了它的全部內容。下表統計兩者已完成的功能；該表也在 [openrattle.org](https://openrattle.org/#original) 上。

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

依我們自己的功能清單統計，無論是否在計畫中。我們新增的大部分內容經過測試，但尚未證明。

<!-- original:end -->

## 平台支援

Rattle 完成了多少，逐項計數：25/150 表示 150 項中完成了 25 項，全部完成時顯示綠色。每個功能都有自己的列和檢查點：UI 表展示各平台上的每個點擊、按鍵和選單，其下的清單寫明每個已完成功能背後的測試；[ROADMAP.yaml](../../ROADMAP.yaml) 說明 A1 到 A3 的證明等級。同樣的表格見 [openrattle.org](https://openrattle.org/#support)。兩者都由 `main` 上的 [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) 產生並自動跟隨：完成某功能的拉取請求合入幾分鐘後，它就會變綠。

<!-- support:start -->

🟢 已完成：所有檢查點完成 · 🟡 開發中：25/150 表示 150 項中完成 25 項 · 🔴 不在計畫內 · ⚪ 不適用

**作業系統和處理器**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**前端與 UI：每個平台上的每項功能**

**可用程度統計**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**滑鼠、觸控板和手寫筆**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad 以及 Android 手機和平板可像電腦一樣使用滑鼠或觸控板；iPhone 只有開啟 AssistiveTouch 設定才顯示指標。來源：[Apple，指標互動](https://developer.apple.com/documentation/uikit/pointer-interactions)、[Apple，iPhone 指標](https://support.apple.com/en-us/111775)、[Android，大螢幕輸入](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens)。

**觸控螢幕**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS 列在此處是因為附觸控螢幕的 Mac 已於 2026 年 11 月上市；在其他 Mac 上，這些列需要透過並排連接 iPad。來源：[Apple，手勢](https://developer.apple.com/design/human-interface-guidelines/gestures)、[Apple，為 macOS 設計](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos)。

**鍵盤、文字和剪貼簿**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

應用程式內快速鍵在接實體鍵盤的 iPhone、iPad 和 Android 上同樣有效。全域快速鍵（當其他應用程式在前景時仍生效）適用於桌面系統：我們沒有找到對應的 iOS 介面，而在 Android 上只有無障礙服務能看到傳給其他應用程式的按鍵。來源：[Apple，UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand)、[Android，鍵盤快速鍵](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands)、[Android，AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService)、[Windows，RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey)、[Linux，GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html)。

**表單欄位**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**捲動和版面配置**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**選單、對話方塊和彈出視窗**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**現成元件**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**外觀、媒體和動畫**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**無障礙和多語言**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**元件**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**訊號與狀態**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**非同步工作和計時器**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**頁面和路由**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**網頁**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**伺服器函式**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**電腦或手機上的應用程式**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad 和 Android 也能開啟同一應用程式的多個視窗，iPadOS 26 還為應用程式提供選單列。震動功能涵蓋 Web 的 Vibration API（並非所有瀏覽器支援）、Mac 觸控板以及具備該功能的 Windows 裝置。來源：[Apple，OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction)、[Apple，UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem)、[Android，多視窗](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode)、[MDN，Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API)、[Apple，NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager)、[Windows，觸覺回饋](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics)。

**開發者工具**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**基礎設施：執行與部署**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**基礎設施：儲存、資料庫、佇列和 AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**基礎設施：僅一家供應商具備**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**登入、帳號和雲端存檔**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a 表示供應商自己的文件中沒有此類服務。GitHub、Amazon 和 X 不為使用者簽發 ID 權杖，因此 Rattle 會透過它們的 API 查詢登入者身分。Amazon 和 LinkedIn 的文件中沒有從程式撤銷存取權限的方法。這項工作在 #70 中追蹤。來源：[Google](https://developers.google.com/identity/openid-connect/openid-connect)、[Apple](https://developer.apple.com/documentation/signinwithapplerestapi)、[Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc)、[GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps)、[Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html)、[Steam](https://partner.steamgames.com/doc/features/auth)、[Play Games 存檔](https://developer.android.com/games/pgs/savedgames)、[Game Center 存檔](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account)、[OneDrive 應用程式資料夾](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder)、[Xbox 儲存](https://devdocs.xbox.com/services/xbox-services/storage)、[Steam Cloud](https://partner.steamgames.com/doc/features/cloud)。

**晶片、Python 和 PyTorch：編譯和執行**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

小字註明 Rattle 將使用的廠商自有工具。Python 和 PyTorch 不是晶片：它們的欄位說明同樣的能力如何提供給用它們撰寫的程式。RISC-V 是處理器，程式直接在其上執行，不需向它複製任何內容。相關工作追蹤於：GPU 見 #22，TPU、Trainium 和 Inferentia 見 #24，RISC-V 見 #14，Python 和 PyTorch 見 #26。來源：[CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html)、[Intel，Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html)、[Apple，同步事件](https://developer.apple.com/documentation/metal/about-synchronization-events)、[AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html)。

**晶片、Python 和 PyTorch：數學、模型和多晶片**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU、Trainium 和 Inferentia 不公開指令集，因此 Rattle 透過 StableHLO 和它們自己的編譯器使用它們。來源：[AMD ROCm 版本資訊](https://rocm.docs.amd.com/en/latest/about/release-notes.html)、[Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html)、[RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html)、[Cloud TPU 上的 PyTorch](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu)。

**晶片、Python 和 PyTorch：工具、測試和證明**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

廠商的編譯器、驅動程式和晶片是被信任的，未經證明。

**整個技術堆疊**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**語言：全部功能**

**已完成**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**開發中**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**不在計畫內**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**標準函式庫：全部功能**

**已完成**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**開發中**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**編譯器：全部功能**

**已完成**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**開發中**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**不在計畫內**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**證明：全部功能**

**已完成**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**開發中**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**工具：全部功能**

**已完成**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**開發中**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**後端和伺服器：全部功能**

**已完成**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**開發中**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**雲端和基礎設施：全部功能**

**已完成**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**開發中**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU、加速器和 Python：全部功能**

**已完成**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**開發中**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## 適合幫忙的地方

| 領域 | 範例 | 需要建置 Rattle 嗎？ |
|---|---|---|
| 文件 | 錯字、不清楚的步驟、指南中更多範例 | 否 |
| AnTT 工具 | `antt-lsp`、格式化工具、錯誤訊息 | 否，AnTT 用 Cargo 建置 |
| Mac | AnTT 可在 Apple 晶片上建置和快取：[方法](../../antt/docs/building-on-macos.md) | 否 |
| 證明和範例 | 在[範例](../../rattle/examples)中新增已驗證的程式 | 是 |
| 編譯器和函式庫 | 診斷訊息、帶合約的函式庫函式 | 是 |
| 研究 | 下面的[開放問題](../../README.md#open-questions) | 請先開議題討論 |

在 Mac 上請從 [AnTT](../../antt/docs/building-on-macos.md) 開始：約十分鐘即可建置。完整的 Rattle 編譯器在 x86-64 Linux 上建置，需要數小時；在 Mac 上可使用 x86-64 Linux 虛擬機。目標是 Linux、macOS、Windows、iOS、Android、Web、ARM64、RISC-V 和 GPU。[路線圖](../../ROADMAP.yaml)為每一項設有追蹤議題。

## 我們的工作方式

- 歡迎任何貢獻，無論由誰或由什麼撰寫。如有大型語言模型協助請說明，PR 範本中會詢問。
- 你對自己的 PR 負責。請準備好解釋它。
- 證明由 AnTT 檢查，因此通過檢查的證明就算數，無論它是怎麼寫出來的。
- 對[可信基底](../../CONTRIBUTING.yaml)的改動會經過仔細的人工審查，因為那裡的一個錯誤就可能讓假證明通過。
- 請友善待人。這裡很多人是形式化驗證新手。我們的[社群規則](../../.github/CODE_OF_CONDUCT.md)說明了我們樂見什麼、應避免什麼，以及出問題時如何告訴我們。

---

*本 README 的其餘部分來自上游，描述的是 Anthropic 發布時的 Rattle。*

> [!WARNING]
> Rattle 未經安全稽核，因此不應用於部署或驗證不受信任或惡意的程式碼。

Rattle 是一種類似 Rust 的依值型別語言，目標如下：

- **正確性**：Rattle 支援對通用程式進行端到端驗證，一路到在目標處理器上執行的可執行檔位元組。它預設包含記憶體安全，並可擴展到大型系統的功能正確性證明，同時明確說明對執行環境的假設。
- **快速編譯**：Rattle 的目標是除錯建置比 Rust 快 10 倍，並支援快速增量建置，增量模式下從編輯到產生二進位檔不到 100 毫秒。
- **快速的二進位檔**：Rattle 的表達能力與 Rust 相當，適合底層系統程式設計，從作業系統核心、驅動程式到語言執行階段和分散式系統。它擁有經過完整驗證、自舉的 O3 後端，效能可與 LLVM O3 競爭。

我們打造 Rattle，是為了能夠開發具有強正確性保證、且可信程式碼量相對較小的高效能通用程式。Rattle 的設計面向大型程式碼庫，也面向不斷提升的模型智慧：更聰明的模型可以協助為日益複雜的實作機械化地建構證明。我們認為，當大部分程式碼由大型語言模型撰寫時，程式的形式化驗證是開發正確且安全軟體的關鍵技術。

本儲存庫包含幾個主要組成部分：

| 資料夾 | 內容 |
|---|---|
| [`rattle/`](../../rattle/README.md) | Rattle 語言：編譯器、程式邏輯、標準函式庫和範例 |
| [`antt/`](../../antt/README.md) | AnTT，撰寫合約和證明所用的依值型別論和證明助手 |
| [`x86-model/`](../../x86-model/README.md) | x86 處理器和 Linux 行程的形式化模型，同時用 Lean 和 AnTT 撰寫 |

## 概覽

Rattle 函式以 `requires` 和 `ensures` 合約標註，合約用 AnTT 表達。例如，[`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) 的這個存取方法沒有邊界檢查，因為每個呼叫者都證明了索引在範圍內。

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle 在其編譯器中介表示 MIR 上有完整定義的形式語意，函式合約被提升為針對其 MIR 的證明義務。編譯器接著透過經過驗證的後端將 MIR 降階為 x86 Linux 可執行檔，每個後端都必須證明它保持原程式的語意。由於表層語言目前沒有定義語意，前端從 Rattle 原始碼到 MIR 的編譯是被信任的。

編譯器本身[直接從 AnTT 自舉](../../rattle/README.md#bootstrapping)。詳見[威脅模型](../../rattle/docs/THREAT_MODEL.md)。

## 示範

### Rattle

- [經過驗證的編譯器](../../rattle/examples/exprc/README.md)，把一個小型運算式語言編譯為 x86 可執行檔。它的規格只是一個直譯器，定理只有一行：當 Linux 載入並執行它輸出的位元組時，印出的結果與直譯器回傳值一致。
- [經過驗證的 zlib](../../rattle/examples/zlib/README.md)，在我們的初步基準測試中解壓縮整個檔案的速度約為最快的未驗證函式庫 libdeflate 的 1.5 倍。三種實作符合同一份 500 行規格，連內嵌 AVX-512 組合語言也經過證明。
- [經過驗證的光線追蹤器](../../rattle/examples/ray_tracer/README.md)，從實數上的物理一路證明到浮點數、SIMD 和執行緒。其規格被證明收斂於渲染方程式，實作在數百萬圖形上可與工業級光線追蹤器競爭（初步結果）。

### AnTT

- [幾乎全部的 Lean Mathlib](../../antt/mathlib/README.md)，作為 AnTT 函式庫提供：超過 230,000 條定理，已翻譯並檢查。
- [一個現有的廣義黎曼猜想 Lean 證明](../../antt/mathlib/README.md)，基於 Levent Alpöge 與 Claude 合作的證明，翻譯為 1.4 GB 的 AnTT 證明項並通過檢查。驗證你的 Rattle 程式的同一個檢查器可以擴展到研究級數學。請注意該證明尚未經過同儕審查。

### 形式化的 x86 處理器模型

- [Linux 可在該模型上開機](../../x86-model/x86-examples/README.md)，在四個處理器上從重置一直到 shell。它還能在虛擬機中啟動第二個 Linux。該模型可執行（在 Lean 中），完整到足以執行真實核心。
- [完整的使用者空間應用程式](../../x86-model/x86-examples/README.md)，如 GCC、Python、帶 JIT 的 Java、nginx 和 Doom 都能執行。甚至 Lean 也能在模型上執行，在其上一邊執行一邊檢查關於該模型的證明。
- [用 Lean 為小型運算式語言撰寫的已驗證編譯器](../../x86-model/x86-demo/README.md)，對應 Rattle 版本，展示如何針對該模型證明程式。

## 入門

- 要撰寫 Rattle 程式，請[建置編譯器](../../rattle/README.md#building-from-source)並閱讀[指南](../../rattle/docs/GUIDE.md)。
- 要學習 AnTT，請閱讀[入門教學](../../antt/docs/primer.md)。
- 要與 AI 模型協作，請把[這些技能](../../skills)交給它。它們遵循 Agent Skills 格式，可直接複製到你所用工具的技能資料夾中。
- 要在 x86 處理器模型上執行二進位檔，請依照[它的建置說明](../../x86-model/README.md#building)操作，並查看[示範應用](../../x86-model/x86-examples/README.md)。

## 安全注意事項

[威脅模型](../../rattle/docs/THREAT_MODEL.md)列舉了可信基底和已知漏洞。[AnTT 的 README](../../antt/README.md#trusted-base) 描述了證明檢查器的可信基底。

- AnTT 和 Rattle 都有已知漏洞，可能還有更多。請不要將兩者用於正式環境。
- Rattle 工具鏈的自舉依賴目前尚未驗證的 AnTT，而 AnTT 又使用 Rust 工具鏈。關於 Rattle 編譯器的定理並不嚴格適用於 `rattle` 可執行檔，因為它靜態連結了 AnTT 和 musl。
- 我們的證明止於 x86 和 Linux 的模型，該模型與真實系統是否一致經過測試而非證明。它對執行環境做出假設，執行時沒有任何機制檢查這些假設。例如，它假設處理器和核心沒有缺陷、未附加除錯器，且沒有任何人（包括程式本身）透過 `/proc` 寫入其記憶體。參見[威脅模型摘要](../../rattle/docs/THREAT_MODEL.md#the-machine)，以及 [Linux](../../x86-model/x86-user/docs/CLAIM.md) 和[處理器](../../x86-model/x86/docs/CLAIM.md)的完整假設清單。
- 檢查無法防禦惡意的建置檔案或偽造的快取。請勿與你不信任的人或工作共享 AnTT 或 Bazel 的快取。
- 對於不帶證明建置的程式，Rattle 不作任何保證。
- `tools` 和 `tests` 資料夾下的腳本只適用於可信輸入。

## 開放問題

- **效應**：合約可以說明函式進行哪些系統呼叫、是否可能 panic 或不終止，但每種說法各有機制。能否用表層語言中的效應系統將它們統一？
- **合約可讀性**：如何讓不熟悉 AnTT 的人類讀者看懂合約？又如何為採用形式化方法設計出「成功的深坑」？
- **在堆疊和堆積溢位下證明不中止**：Rattle 的語意對堆疊和堆積溢位建模，但目前沒有排除它們的機制。資源上限應如何寫進合約並傳給最佳化後端？
- **證明活性和常數時間**：我們可以證明終止性，但無法表達活性，或與時序、旁通道有關的安全性質。
- **證明 FFI**：對 C 的呼叫把宣告的合約當作公理，沒有定理涵蓋最終的可執行檔。能否輕鬆地跨語言組合定理？
- **用 Rattle 開發核心**：Rattle 非常適合高保證核心開發，但需要獨立執行（freestanding）目標、硬體模型，以及不遵循呼叫慣例的組合語言樁。
- **更多目標**：函式庫 crate 應如何跨多種目標架構和作業系統進行證明？目前只支援不帶 glibc 的 x86-64 Linux。
- **擴大驗證規模**：Rattle 目前驗證單一使用者空間 Linux 行程。如何擴展到大型分散式系統的定理？
- **漸進採用**：如何讓人在現有的 Rust crate 相依圖中，以及 JavaScript、JVM、.NET 等其他語言生態系中，輕鬆地逐步採用 Rattle？
- **工具鏈和套件管理**：Rattle 目前假設由 Bazel 驅動的類似單一儲存庫的配置，不提供任何套件登錄庫。

## 致謝

Rattle 建立在程式語言社群數十年的成果之上。我們最應感謝：

- **Rust**：Rattle 的語法、型別系統、MIR 和標準函式庫都沿襲 Rust，我們的借用檢查器遵循 Polonius。我們的 pinning 設計來自 withoutboats 的文章，尤其是 Pinned Places（withoutboats，2024）。
- **RustBelt 及其後續工作**：我們的程式邏輯建立在 Iris（Jung 等，JFP 2018）、RustBelt（Jung 等，POPL 2018）、RustBelt Meets Relaxed Memory（Dang 等，POPL 2020）、RustHornBelt（Matsushita 等，PLDI 2022）、RefinedRust（Gäher 等，PLDI 2024）及其後續（Gäher 等，OOPSLA 2026）和 Nola（Matsushita 等，PLDI 2025）之上。
- **語意**：MIR 的語意借鑑了 MiniRust、Miri（Jung 等，POPL 2026）、Interaction Trees（Xia 等，POPL 2020）、Choice Trees（Chappe 等，POPL 2023）和 VIP（Lepigre 等，POPL 2022）。
- **終止性和無死結**：我們遵循 Deadlock-Free Channels and Locks（Leino 等，ESOP 2010）、Modular Termination Verification（Jacobs 等，ECOOP 2015）和 Ghost Signals（Reinhard 等，CAV 2021）。
- **經過驗證的編譯**：我們後端的證明遵循 CompCert（Leroy，CACM 2009）和 Concurrent CompCert（Cuellar 等，Princeton TR 2020）的論文，以及 Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency（Cho 等，PLDI 2022）。
- **編譯器和執行階段**：我們的泛型做法來自 Swift，許多最佳化來自 LLVM，編譯器的資料導向設計來自 Zig，配置器設計來自 Mimalloc（Leijen 等，APLAS 2019）。
- **型別論**：AnTT 實作了帶高階歸納型別（Cavallo 等，POPL 2019）的笛卡兒立方型別論（Angiuli 等，MSCS 2021）。它借鑑了 cooltt、redtt、Agda 以及 András Kovács 的 cctt 和 smalltt，其函式庫參照 Lean 和 Mathlib。
- **處理器和記憶體建模**：我們實作了描述 x86 處理器的標準非確定性操作語意。指令語意基於 Intel 和 AMD 手冊，並綜合了觀測到的實驗資料，類似於 Stratified Synthesis（Heule 等，PLDI 2016）。我們實作了 x86-TSO 記憶體模型（Sewell 等，CACM 2010）。

完整清單見 [Rattle 的相關工作](../../rattle/RELATED_WORK.md)、[AnTT 的參考來源](../../antt/docs/sources.md)和[聲明檔案](../../NOTICE)。

## 鳴謝

感謝 [GitHub](https://github.com)、[CodeRabbit](https://www.coderabbit.ai) 和 [Latchkey](https://latchkey.dev) 對 Open Rattle 的支持。

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## 授權條款

版權所有 2026 Anthropic PBC

除非某資料夾的 `NOTICE` 或授權條款檔案另有說明，程式碼採用 [Apache 授權條款 2.0](../../LICENSE)。[`NOTICE`](../../NOTICE) 列出了他人作品的聲明。
