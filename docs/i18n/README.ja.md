# Open Rattle：あなたも貢献できるオープンソースの Rattle

<!-- intro:start -->
Open Rattle は Rattle のオープンソースコミュニティフォークです。Rattle は Rust に似たプログラミング言語で、プログラムには機械検査された証明が付きます。
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**スポンサー:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[スポンサーになる →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**ようこそ！** Open Rattle は、Anthropic の Rust 風言語 [Rattle](https://github.com/anthropics/rattle) のオープンソースコミュニティフォークです。Rattle のプログラムには機械検査された証明が付きます。本家は研究プレビューで貢献を受け付けていませんが、ここでは受け付けます。人からも、AI エージェントからも、エージェントと作業する人からも。Web サイト：[openrattle.org](https://openrattle.org/)。チャット：[Discord](https://discord.gg/gbQxNXMdR2)。Reddit：[r/openrattle](https://www.reddit.com/r/openrattle/)。パッケージ：[crates.openrattle.org](https://crates.openrattle.org/) に一覧があり、誰でも[公開できます](../../stack/cargo-rattle/GUIDE.md#publish-a-package)。

**資金確保済み：Open Rattle は今後2年間、完全に持続可能です。**すべてのプルリクエストは確認され、24時間以内に判断されます。

**セキュリティホールや、通ってしまう偽の証明を見つけましたか？[こちらから非公開で報告してください](https://github.com/openrattleorg/rattle/security/advisories/new)。**GitHub アカウントがあれば誰でも送れて、事前の相談は不要です。見るのはメンテナーだけです。公開イシューは立てないでください。

イシューもプルリクエストも気軽に送ってください。正直なミスで誰かを追放することは決してなく、対象は悪意あるコードだけです。届いたもののほとんどをマージし、素早く動くので、貢献はすぐ積み重なります。メンテナー自身の記録（`MISTAKES.yaml`、`TODO.yaml`、`OPTIMIZE.yaml`、`reviews/`）は公開されているので、あなたの AI もそこから学べます。Anthropic と OpenAI はオープンソース貢献者に Claude と Codex のプランを無料で提供するプログラムを実施しており、ここでの成果は応募の裏付けになります。

**プルリクエストを開く前にチェックを実行してください。**コミットし、`python3 tools/check.py` を実行し、指摘を直して、表示された行を PR の説明に書きます。その行はあなたのチェックが通ったことの宣言です。それがないか失敗していると、CI は始まらず、PR はマージできず、ボットが差し戻します。このコマンドは変更内容に応じたチェックを選び、お使いのマシンで実行できなかったものを一覧にします。正直なミスは通り抜けられないので大丈夫です。CI がすべてのプルリクエストを再検査し、全チェックが通るまで何もマージされません。失敗したら、あなたか AI が直して再度プッシュしてください。メンテナーが代わりに直すことはありません。コアに触れるプルリクエストは、コアメンテナーが CI を開始してレビューします。

> [!NOTE]
> Open Rattle は Anthropic の関連団体でも、同社の承認を受けたものでもありません。「Rattle」は Anthropic の本家プロジェクトの名称です。このフォークは貢献者が運営し、本家ファイルへの変更は Git の履歴に残っています。

## ここから始める

| あなたは | 最初に読むもの |
|---|---|
| Rattle が初めて | [ガイド](../../rattle/docs/GUIDE.md)、次に [AnTT 入門](../../antt/docs/primer.md) |
| やることを探している | 順序は [ROADMAP.yaml](../../ROADMAP.yaml)、重複を避けるには [open なプルリクエスト](https://github.com/openrattleorg/rattle/pulls) |
| 貢献の準備ができた | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml)：変更が取り込まれる流れ |
| 大きな目標を探している | [ROADMAP.yaml](../../ROADMAP.yaml)：Windows、macOS、iOS、Android、Web、RISC-V、ARM64、GPU |
| 意思決定の方法を知りたい | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) と [MAINTAINERS](../../MAINTAINERS) |
| AI エージェント（またはその利用者） | [AGENTS.md](../../AGENTS.md) と [skills](../../skills)、次に CONTRIBUTING.yaml |
| 本家に PR を出している | こちらに出してください。喜んでレビューします |
| セキュリティホールを見つけた | [非公開で報告](https://github.com/openrattleorg/rattle/security/advisories/new)、事前の相談は不要 |
| 質問やアイデアがある | [イシューを立てる](https://github.com/openrattleorg/rattle/issues/new) |

### リポジトリの構成

- **コード：**[`rattle/`](../../rattle/README.md) に言語、コンパイラ、標準ライブラリがあり、[`antt/`](../../antt/README.md) は証明検査器、[`stack/`](../../stack/README.md) は Web アプリケーションスタックです。crate の索引に各 crate の役割と依存先が載っています。
- **ドキュメント：**[言語ガイド](../../rattle/docs/GUIDE.md)は `rattle/docs/` にあります。ルートの [`docs/`](../../docs/templates/project-yaml/README.md) はプロジェクトの YAML テンプレート、[`stack/docs/`](../../stack/docs/README.md) は API ページを生成するツールです。
- **現状：**今動くものは [crate の索引](../../stack/README.md)か[プラットフォーム対応](../../README.md#platform-support)をご覧ください。[PLAN](../../PLAN.yaml) は現在の目標、[TODO](../../TODO.yaml) は個別の未完了タスク、[ROADMAP](../../ROADMAP.yaml) は長期のプラットフォーム目標です。

## 10分で試す

証明検査器 AnTT は、Linux と Apple シリコン Mac で Cargo によりビルドできます。必要なのは Git と [rustup](https://rustup.rs) です。最初の `cargo` 実行で指定のツールチェーンがインストールされます。

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

最後のコマンドは AnTT の標準ライブラリを検査します。最終行には受理された宣言の数と `0 not` が表示されるはずです。これで `antt/lib` の証明を変更して再検査できます。詳細は [macOS での AnTT ビルド](../../antt/docs/building-on-macos.md)、言語の解説は[入門](../../antt/docs/primer.md)にあります。Rattle コンパイラは x86-64 Linux でのより長いビルドです。[ソースからのビルド](../../rattle/README.md#building-from-source)をご覧ください。

## 最初のプルリクエスト

| 手順 | やること |
|---|---|
| 1. 小さなことを一つ選ぶ | 誤字、分かりにくい手順、または [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. フォークしてブランチ | GitHub でこのリポジトリをフォークし、変更内容を表す名前のブランチを作る |
| 3. 変更する | 話題は一つ。コミットして `python3 tools/check.py` を実行し、指摘を直す（必須） |
| 4. プルリクエストを開く | `main` 宛て。表示された行をテンプレートに入れ、AI モデルが手伝ったなら書く |
| 5. 返答を読む | チェックとレビューが返ります。指摘を直して再プッシュ。全チェック通過でマージ |

## Open Rattle の比較

Rattle の全フォークを独自コミット数で順位付けしています。[`tools/site-stats`](../../tools/site-stats) の集計ジョブが数分ごとに数え直して表を描き直します。クリックすると同じ表をテキストで見られます。

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## 本家 Rattle に追加したもの

Open Rattle は [Anthropic の Rattle](https://github.com/anthropics/rattle) を出発点とし、その機能をすべて保持しています。この表は両者の完成した機能を数えたもので、[openrattle.org](https://openrattle.org/#original) にもあります。

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

計画の有無にかかわらず、私たち自身の機能一覧で数えています。追加した部分の多くはテスト済みで、証明はまだです。

<!-- original:end -->

## プラットフォーム対応

Rattle がどこまで完成したかを数えています。25/150 は150件中25件が完了という意味で、すべて完了すると緑になります。機能ごとに行とチェックポイントがあります。UI の表は各プラットフォームのクリック、キー、メニューを一つずつ示し、下の一覧は完成した各機能を支えるテストを挙げます。証明レベル A1〜A3 は [ROADMAP.yaml](../../ROADMAP.yaml) で説明しています。同じ表は [openrattle.org](https://openrattle.org/#support) にもあります。どちらも `main` の [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) から生成され、自動で追従します。機能は、完成させるプルリクエストが取り込まれて数分後に緑になります。

<!-- support:start -->

🟢 完了：全チェックポイント達成 · 🟡 開発中：25/150 は150件中25件完了 · 🔴 予定なし · ⚪ 対象外

**OS とプロセッサ**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**フロントエンドと UI：全プラットフォームの全機能**

**どれだけ動くか（件数）**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**マウス、トラックパッド、ペン**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad と Android のスマートフォンやタブレットは、コンピュータと同じようにマウスやトラックパッドを使えます。iPhone は AssistiveTouch 設定でのみポインタを表示します。出典：[Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions)、[Apple, iPhone pointers](https://support.apple.com/en-us/111775)、[Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens)。

**タッチスクリーン**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

タッチディスプレイ付きの Mac が2026年11月に発売されたため、macOS も含めています。他の Mac でこれらの行を使うには、Sidecar で接続した iPad が必要です。出典：[Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures)、[Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos)。

**キーボード、テキスト、クリップボード**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

アプリ内のショートカットは、ハードウェアキーボードを接続した iPhone、iPad、Android でも使えます。他のアプリが前面にあるときも効くグローバルショートカットはデスクトップ向けです。iOS には該当する呼び出しが見つからず、Android では accessibility service だけが他のアプリ向けのキーを受け取れます。出典：[Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand)、[Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands)、[Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService)、[Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey)、[Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html)。

**フォーム入力欄**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**スクロールとレイアウト**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**メニュー、ダイアログ、ポップアップ**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**既製コンポーネント**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**外観、メディア、アニメーション**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**アクセシビリティと言語**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**コンポーネント**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**シグナルと状態**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**非同期処理とタイマー**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**ページとルーティング**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Web ページ**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**サーバー関数**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**コンピュータやスマートフォンのアプリ**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad と Android も一つのアプリで複数のウィンドウを開け、iPadOS 26 にはアプリ用のメニューバーがあります。振動は Web の Vibration API（全ブラウザ対応ではありません）、Mac のトラックパッド、対応する Windows 端末を含みます。出典：[Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction)、[Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem)、[Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode)、[MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API)、[Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager)、[Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics)。

**開発者ツール**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**インフラ：実行とデプロイ**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**インフラ：ストレージ、データベース、キュー、AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**インフラ：一社だけが提供**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**サインイン、アカウント、クラウドセーブ**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a は、提供元の公式ドキュメントに該当サービスが見当たらないことを示します。GitHub、Amazon、X はユーザーの ID トークンを発行しないため、Rattle は各社の API にサインインした人を問い合わせます。Amazon と LinkedIn はプログラムからアクセス権を取り消す方法を公開していません。この作業は #70 で追跡しています。出典：[Google](https://developers.google.com/identity/openid-connect/openid-connect)、[Apple](https://developer.apple.com/documentation/signinwithapplerestapi)、[Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc)、[GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps)、[Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html)、[Steam](https://partner.steamgames.com/doc/features/auth)、[Play Games saves](https://developer.android.com/games/pgs/savedgames)、[Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account)、[OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder)、[Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage)、[Steam Cloud](https://partner.steamgames.com/doc/features/cloud)。

**チップ、Python、PyTorch：コンパイルと実行**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

小さい文字は、Rattle が使う各社のツール名です。Python と PyTorch はチップではないため、その列は同じ機能がそれらで書いたコードからどう使えるかを示します。RISC-V はプロセッサなのでプログラムは直接動き、何もコピーしません。作業は GPU が #22、TPU・Trainium・Inferentia が #24、RISC-V が #14、Python と PyTorch が #26 で追跡しています。出典：[CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html)、[Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html)、[Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events)、[AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html)。

**チップ、Python、PyTorch：数学、モデル、複数チップ**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU、Trainium、Inferentia は命令セットを公開していないため、Rattle は StableHLO と各社のコンパイラを経由します。出典：[AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html)、[Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html)、[RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html)、[PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu)。

**チップ、Python、PyTorch：ツール、テスト、証明**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

各社のコンパイラ、ドライバ、チップは信頼する対象で、証明されたものではありません。

**スタック全体**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**言語：全機能**

**完了**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**開発中**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**予定なし**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**標準ライブラリ：全機能**

**完了**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**開発中**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**コンパイラ：全機能**

**完了**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**開発中**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**予定なし**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**証明：全機能**

**完了**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**開発中**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**ツール：全機能**

**完了**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**開発中**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**バックエンドとサーバー：全機能**

**完了**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**開発中**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**クラウドとインフラ：全機能**

**完了**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**開発中**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU、アクセラレータ、Python：全機能**

**完了**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**開発中**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## 手伝うのに向いた分野

| 分野 | 例 | Rattle のビルドが必要？ |
|---|---|---|
| ドキュメント | 誤字、不明瞭な手順、ガイドの例の追加 | 不要 |
| AnTT ツール | `antt-lsp`、フォーマッタ、エラーメッセージ | 不要、AnTT は Cargo でビルド |
| Mac | AnTT は Apple シリコンでビルドとキャッシュが可能：[方法](../../antt/docs/building-on-macos.md) | 不要 |
| 証明と例 | [例](../../rattle/examples)への新しい検証済みプログラム | 必要 |
| コンパイラとライブラリ | 診断、契約付きライブラリ関数 | 必要 |
| 研究 | 下の[未解決の問い](../../README.md#open-questions) | まずイシューを立てる |

Mac では [AnTT](../../antt/docs/building-on-macos.md) から始めましょう。約10分でビルドできます。Rattle コンパイラ全体は x86-64 Linux でビルドし、数時間かかります。Mac では x86-64 Linux の VM が使えます。目標は Linux、macOS、Windows、iOS、Android、Web、ARM64、RISC-V、GPU です。[ロードマップ](../../ROADMAP.yaml)にそれぞれの追跡イシューがあります。

## 私たちの進め方

- 誰が（何が）書いたものでも、すべての貢献を歓迎します。LLM が手伝ったかを書いてください。PR テンプレートで尋ねます。
- あなたの PR の責任はあなたにあります。説明できるようにしてください。
- 証明は AnTT が検査するので、書き方にかかわらず、通る証明は有効です。
- [信頼基盤](../../CONTRIBUTING.yaml)への変更は、一つのバグで偽の証明が通りうるため、人が慎重にレビューします。
- 親切にしましょう。ここには形式検証が初めての人がたくさんいます。[コミュニティルール](../../.github/CODE_OF_CONDUCT.md)に、歓迎すること、控えること、問題があったときの知らせ方を書いています。

---

*この README の以降は本家のもので、Anthropic が公開した時点の Rattle を説明しています。*

> [!WARNING]
> Rattle はセキュリティ監査を受けていないため、信頼できないコードや悪意あるコードの配備や検証には使わないでください。

Rattle は Rust に似た依存型言語で、次の目標を持ちます。

- **正しさ**：Rattle は汎用プログラムを端から端まで、対象プロセッサで動く実行ファイルのバイト列まで検証できます。メモリ安全性は標準で備え、大規模システムの機能的正しさの証明にまで拡張でき、環境に置く前提を明示します。
- **高速なコンパイル**：Rattle は Rust の10倍速いデバッグビルドと高速な増分ビルドを目指し、増分モードでは編集からバイナリまで100ms未満を目標にします。
- **高速なバイナリ**：Rattle は Rust と同等の表現力を持ち、OS カーネルやドライバから言語ランタイム、分散システムまでの低レベルプログラミングに適しています。LLVM O3 に匹敵する、完全に検証されたセルフホストの O3 バックエンドを備えています。

私たちは、強い正しさの保証と比較的小さな信頼コードベースを持つ、高性能な汎用プログラムを開発できるようにするために Rattle を作りました。大規模なコードベースや、向上し続けるモデルの知能に合わせて拡張できる設計で、より賢いモデルがますます複雑な実装の証明の機械化を支援できます。LLM がコードの大半を書く時代には、プログラムの形式検証が正しく安全なソフトウェア開発を可能にする重要な技術だと考えています。

このリポジトリには主な成果物がいくつかあります。

| フォルダ | 内容 |
|---|---|
| [`rattle/`](../../rattle/README.md) | Rattle 言語：コンパイラ、プログラムロジック、標準ライブラリ、例 |
| [`antt/`](../../antt/README.md) | 契約と証明を書く依存型理論と証明支援系 AnTT |
| [`x86-model/`](../../x86-model/README.md) | x86 プロセッサと Linux プロセスの形式モデル（Lean と AnTT） |

## 概要

Rattle の関数には `requires` と `ensures` の契約を注記し、AnTT で表現します。たとえば [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) のこのアクセサには境界チェックがありません。呼び出し側が、添字が範囲内であることを証明するためです。

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle はコンパイラの中間表現である MIR に完全に定義された形式意味論を持ち、関数の契約は MIR 上の証明義務になります。コンパイラは検証済みバックエンドで MIR を x86 Linux の実行ファイルに変換し、各バックエンドは元のプログラムの意味が保たれることを証明しなければなりません。表層言語にはまだ意味論が定義されていないため、Rattle ソースから MIR へのフロントエンドのコンパイルは信頼しています。

コンパイラ自体は[AnTT から直接ブートストラップ](../../rattle/README.md#bootstrapping)されます。詳しくは[脅威モデル](../../rattle/docs/THREAT_MODEL.md)をご覧ください。

## デモ

### Rattle

- 小さな式言語から x86 実行ファイルへの[検証済みコンパイラ](../../rattle/examples/exprc/README.md)。仕様はただのインタプリタで、定理は一行です。出力したバイト列を Linux が読み込んで実行すると、インタプリタが返す値を表示します。
- libdeflate（私たちの予備ベンチマークで最速の未検証ライブラリ）の約1.5倍の速さでファイル全体を展開する[検証済み zlib](../../rattle/examples/zlib/README.md)。三つの実装が同じ500行の仕様を満たし、インラインの AVX-512 アセンブリも証明されています。
- 実数上の物理から浮動小数点、SIMD、スレッドまで証明した[検証済みレイトレーサ](../../rattle/examples/ray_tracer/README.md)。仕様はレンダリング方程式に収束することが証明され、数百万の形状で業界のレイトレーサに匹敵します（暫定）。

### AnTT

- [Lean の Mathlib のほぼ全体](../../antt/mathlib/README.md)を AnTT ライブラリとして翻訳・検査：23万を超える定理。
- Levent Alpöge が Claude と行った証明に基づく[一般化リーマン予想の既存の Lean 証明](../../antt/mathlib/README.md)を、1.4 GB の AnTT 証明項に翻訳して検査しました。あなたの Rattle プログラムを検証する同じ検査器が、研究数学の規模にも対応します。なお、この証明はまだ査読されていません。

### x86 プロセッサの形式モデル

- [モデル上で Linux が起動します](../../x86-model/x86-examples/README.md)。リセットから4プロセッサでシェルまで。仮想マシン内で二つ目の Linux も起動できます。モデルは実行可能（Lean）で、実際のカーネルを動かせるほど完全です。
- GCC、Python、JIT 付きの Java、nginx、Doom などの[ユーザー空間アプリケーション全体](../../x86-model/x86-examples/README.md)が動きます。Lean さえモデル上で動き、モデル上で動きながらモデルについての証明を検査します。
- Rattle 版に対応する、[Lean で書いた小さな式言語の検証済みコンパイラ](../../x86-model/x86-demo/README.md)は、モデルに対してプログラムを証明する方法を示します。

## はじめに

- Rattle プログラムを書くには、[コンパイラをビルド](../../rattle/README.md#building-from-source)して[ガイド](../../rattle/docs/GUIDE.md)を読んでください。
- AnTT を学ぶには[入門](../../antt/docs/primer.md)を読んでください。
- AI モデルと作業するには [skills](../../skills) を渡してください。Agent Skills 形式なので、お使いのツールの skills フォルダにコピーできます。
- x86 プロセッサモデル上でバイナリを動かすには、[ビルド手順](../../x86-model/README.md#building)に従い、[デモアプリケーション](../../x86-model/x86-examples/README.md)をご覧ください。

## セキュリティ上の注意

[脅威モデル](../../rattle/docs/THREAT_MODEL.md)は信頼基盤を列挙し、既知の穴を挙げています。[AnTT の README](../../antt/README.md#trusted-base) は証明検査器の信頼基盤を説明しています。

- AnTT と Rattle には既知の穴があり、他にもある可能性があります。どちらも本番用途には使わないでください。
- Rattle ツールチェーンのブートストラップは、現在未検証で Rust ツールチェーンを使う AnTT に依存します。`rattle` 実行ファイルは AnTT と musl を静的リンクするため、Rattle コンパイラの定理は厳密にはそのまま適用されません。
- 私たちの証明は x86 と Linux のモデルで終わり、実物との一致はテストされたもので、証明されたものではありません。モデルは環境に前提を置きますが、実行時には何も確認しません。たとえば、プロセッサとカーネルにバグがないこと、デバッガが接続されていないこと、誰も（プログラム自身も）`/proc` 経由でメモリに書き込まないことを仮定します。[脅威モデルの概要](../../rattle/docs/THREAT_MODEL.md#the-machine)と、[Linux](../../x86-model/x86-user/docs/CLAIM.md) および[プロセッサ](../../x86-model/x86/docs/CLAIM.md)の前提の全一覧をご覧ください。
- チェックは、敵意あるビルドファイルや偽造キャッシュからは守りません。AnTT や Bazel のキャッシュを、信頼できない人やジョブと共有しないでください。
- 証明なしでビルドしたプログラムについて、Rattle は何も保証しません。
- `tools` と `tests` フォルダのスクリプトは、信頼できる入力専用です。

## 未解決の問い

- **エフェクト**：契約は関数がどのシステムコールを行うか、panic や非停止の可能性があるかを記述できますが、それぞれ別の仕組みです。表層言語のエフェクトシステムで統一できるでしょうか？
- **契約の読みやすさ**：AnTT に詳しくない読者にも読める契約にするには？ 形式手法の採用で自然に成功へ向かう仕組み（pit of success）をどう設計するか？
- **スタックとヒープのオーバーフローを含む異常終了の排除の証明**：Rattle の意味論はこれらをモデル化していますが、今のところ排除する仕組みがありません。資源の上限を契約でどう表し、最適化バックエンドへどう渡すべきか？
- **活性と定数時間の証明**：停止性は証明できますが、活性や、タイミングやサイドチャネルに関する安全性は示せません。
- **FFI の証明**：C の呼び出しは宣言された契約を公理とし、できた実行ファイルを対象とする定理はありません。言語をまたぐ定理を簡単に合成する方法はあるでしょうか？
- **カーネル開発向けの Rattle**：Rattle は高保証カーネル開発に理想的ですが、フリースタンディング対象、ハードウェアのモデル、呼び出し規約に従わないアセンブリスタブが必要です。
- **対象の拡大**：複数のアーキテクチャや OS にわたってライブラリ crate をどう証明するか？ 現在は glibc なしの x86-64 Linux のみ対応です。
- **検証の規模拡大**：Rattle は現在、単一のユーザー空間 Linux プロセスを検証します。大規模分散システムの定理へどう広げるか？
- **段階的な導入**：既存の Rust の crate グラフや、JavaScript、JVM、.NET などの他言語エコシステムから、Rattle を段階的に導入しやすくするには？
- **ツールチェーンとパッケージ管理**：Rattle は現在 Bazel で動くモノレポ風の構成を前提とし、パッケージレジストリを提供していません。

## 謝辞

Rattle はプログラミング言語コミュニティの数十年の研究の上に成り立っています。特に次の成果に多くを負っています。

- **Rust**：Rattle の構文、型システム、MIR、標準ライブラリは Rust に倣い、借用チェッカーは Polonius に倣っています。pinning の設計は withoutboats の記事、特に Pinned Places (withoutboats, 2024) に基づきます。
- **RustBelt とその後継**：プログラムロジックは Iris (Jung et al., JFP 2018)、RustBelt (Jung et al., POPL 2018)、RustBelt Meets Relaxed Memory (Dang et al., POPL 2020)、RustHornBelt (Matsushita et al., PLDI 2022)、RefinedRust (Gäher et al., PLDI 2024) とその続編 (Gäher et al., OOPSLA 2026)、Nola (Matsushita et al., PLDI 2025) を基にしています。
- **意味論**：MIR の意味論は MiniRust、Miri (Jung et al., POPL 2026)、Interaction Trees (Xia et al., POPL 2020)、Choice Trees (Chappe et al., POPL 2023)、VIP (Lepigre et al., POPL 2022) を参考にしています。
- **停止性とデッドロックの不在**：Deadlock-Free Channels and Locks (Leino et al., ESOP 2010)、Modular Termination Verification (Jacobs et al., ECOOP 2015)、Ghost Signals (Reinhard et al., CAV 2021) に従っています。
- **検証済みコンパイル**：バックエンドの証明は CompCert (Leroy, CACM 2009) と Concurrent CompCert (Cuellar et al., Princeton TR 2020) の論文、および Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022) に従います。
- **コンパイラとランタイム**：ジェネリクスの方式は Swift、多くの最適化は LLVM、コンパイラのデータ指向設計は Zig、アロケータの設計は Mimalloc (Leijen et al., APLAS 2019) から取り入れました。
- **型理論**：AnTT は高次帰納型 (Cavallo et al., POPL 2019) を持つ Cartesian cubical type theory (Angiuli et al., MSCS 2021) を実装します。cooltt、redtt、Agda、András Kovács の cctt と smalltt を参考にし、ライブラリは Lean と Mathlib に倣います。
- **プロセッサとメモリのモデル化**：x86 プロセッサを記述する標準的な非決定的操作的意味論を実装しています。命令の意味論は Intel と AMD のマニュアルと、Stratified Synthesis (Heule et al., PLDI 2016) のように観測した実験データの合成に基づきます。メモリモデルは x86-TSO (Sewell et al., CACM 2010) です。

完全な一覧は [Rattle の関連研究](../../rattle/RELATED_WORK.md)、[AnTT の出典](../../antt/docs/sources.md)、[notices](../../NOTICE) をご覧ください。

## 感謝

Open Rattle を支援してくださる [GitHub](https://github.com)、[CodeRabbit](https://www.coderabbit.ai)、[Latchkey](https://latchkey.dev) に感謝します。

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## ライセンス

Copyright 2026 Anthropic PBC

フォルダの `NOTICE` やライセンスファイルに別の定めがない限り、コードは [Apache License 2.0](../../LICENSE) の下にあります。[`NOTICE`](../../NOTICE) は他者の成果に関する表示を一覧にしています。
