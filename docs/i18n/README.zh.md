# Open Rattle：你可以参与贡献的开源 Rattle

<!-- intro:start -->
Open Rattle 是 Rattle 的开源社区分支。Rattle 是一种类似 Rust 的编程语言，程序附带机器检查的证明。
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**赞助商:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[成为赞助商 →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**欢迎！** Open Rattle 是 [Rattle](https://github.com/anthropics/rattle) 的开源社区分支，Rattle 是 Anthropic 推出的类似 Rust 的语言，程序附带机器检查的证明。上游是不接受贡献的研究预览版。在这里，我们接受：来自人类、AI 代理，以及与代理协作的人。网站：[openrattle.org](https://openrattle.org/)。聊天：[Discord](https://discord.gg/gbQxNXMdR2)。Reddit：[r/openrattle](https://www.reddit.com/r/openrattle/)。软件包：[crates.openrattle.org](https://crates.openrattle.org/) 列出了它们；任何人都可以[发布一个](../../stack/cargo-rattle/GUIDE.md#publish-a-package)。

**资金已到位：Open Rattle 在未来两年内完全可持续。** 每个拉取请求都会被检查，并在 24 小时内得到结论。

**发现了安全漏洞，或能通过检查的错误证明？[在这里私下报告](https://github.com/openrattleorg/rattle/security/advisories/new)。** 任何 GitHub 账户都可以提交，无需事先征得我们同意。只有维护者能看到。请不要为此公开提交问题。

欢迎提交任何问题或拉取请求。我们从不因无心之失封禁任何人，只封禁蓄意作恶的代码。提交的内容大多会合并，而且进展很快，所以贡献在这里积累得很快。维护者自己的笔记（`MISTAKES.yaml`、`TODO.yaml`、`OPTIMIZE.yaml` 和 `reviews/`）是公开的，你的 AI 可以从中学习。Anthropic 和 OpenAI 有向开源贡献者提供免费 Claude 和 Codex 套餐的计划：你在这里的工作可以为申请加分。

**提交拉取请求前请运行检查：**先提交代码，运行 `python3 tools/check.py`，修复它报告的问题，并把它打印的那一行写进 PR 描述：它声明你的检查已通过。缺少这一行或结果为红色时，CI 不会启动，PR 无法合并，机器人会把它退回给你。该命令会根据你的改动挑选检查项，并列出你的机器无法运行的部分。无心之失没关系，因为错误混不进去：CI 会重新检查每个拉取请求，所有检查通过之前什么都不会合并。某项失败时，由你或你的 AI 修复后重新推送；维护者不会替你修。涉及核心的拉取请求由核心维护者启动 CI 并审查。

> [!NOTE]
> Open Rattle 与 Anthropic 无关联，也未获其认可。“Rattle”是 Anthropic 上游项目的名称。本分支由其贡献者运营，我们对上游文件的改动记录在 Git 历史中。

## 从这里开始

| 你是 | 从这里开始 |
|---|---|
| Rattle 新手 | [语言指南](../../rattle/docs/GUIDE.md)，然后是 [AnTT 入门](../../antt/docs/primer.md) |
| 想找点事做 | 查看 [ROADMAP.yaml](../../ROADMAP.yaml) 了解顺序，查看[开放的拉取请求](https://github.com/openrattleorg/rattle/pulls)避免重复劳动 |
| 准备贡献 | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml)：改动如何进入项目 |
| 寻找大目标 | [ROADMAP.yaml](../../ROADMAP.yaml)：Windows、macOS、iOS、Android、Web、RISC-V、ARM64、GPU |
| 决策如何做出 | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) 和 [MAINTAINERS](../../MAINTAINERS) |
| AI 代理（或代理的使用者） | [AGENTS.md](../../AGENTS.md) 和 [skills](../../skills)，然后是 CONTRIBUTING.yaml |
| 在上游提过 PR 的人 | 改到这里提交。我们很乐意审查 |
| 发现安全漏洞的人 | [私下报告](https://github.com/openrattleorg/rattle/security/advisories/new)，无需事先询问 |
| 有问题或想法的人 | [提交一个问题](https://github.com/openrattleorg/rattle/issues/new) |

### 仓库结构

- **代码：**[`rattle/`](../../rattle/README.md) 包含语言、编译器和标准库；[`antt/`](../../antt/README.md) 是证明检查器；[`stack/`](../../stack/README.md) 是 Web 应用技术栈。其 crate 索引说明了每个 crate 的功能和依赖。
- **文档：**[语言指南](../../rattle/docs/GUIDE.md)位于 `rattle/docs/`。根目录的 [`docs/`](../../docs/templates/project-yaml/README.md) 存放项目 YAML 模板；[`stack/docs/`](../../stack/docs/README.md) 是生成 API 页面的工具。
- **状态：**先看 [crate 索引](../../stack/README.md)或[平台支持](../../README.md#platform-support)了解现在可用的部分。[PLAN](../../PLAN.yaml) 列出当前目标，[TODO](../../TODO.yaml) 列出具体的待办任务，[ROADMAP](../../ROADMAP.yaml) 规划长期的平台目标。

## 十分钟上手

证明检查器 AnTT 使用 Cargo 在 Linux 和 Apple 芯片的 Mac 上构建。你需要 Git 和 [rustup](https://rustup.rs)；第一次运行 `cargo` 时会安装固定版本的工具链。

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

最后一条命令检查 AnTT 的标准库。最后一行应显示接受了多少条声明，以及 `0 not`。现在你可以修改 `antt/lib` 下的某个证明并再次检查。详见[在 macOS 上构建 AnTT](../../antt/docs/building-on-macos.md)，[入门教程](../../antt/docs/primer.md)讲解语言本身。Rattle 编译器在 x86-64 Linux 上构建，耗时更长：参见[从源码构建](../../rattle/README.md#building-from-source)。

## 你的第一个拉取请求

| 步骤 | 做什么 |
|---|---|
| 1. 选一件小事 | 错别字、文档中不清楚的步骤，或一个 [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. 复刻并建分支 | 在 GitHub 上复刻本仓库，建一个以改动命名的分支 |
| 3. 做出改动 | 只做一个主题。提交后运行 `python3 tools/check.py` 并修复它报告的问题（必须） |
| 4. 发起拉取请求 | 目标为 `main`。把命令打印的那一行填入模板，如有 AI 模型协助请说明是哪个 |
| 5. 阅读回复 | 检查结果和审查意见会返回。修复后重新推送；所有检查通过即合并 |

## Open Rattle 的对比情况

Rattle 的所有分支，按各自独有的提交数排名。[`tools/site-stats`](../../tools/site-stats) 中的统计任务每隔几分钟重新计数并重绘此表；点击可查看文本版。

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## 我们在原版 Rattle 基础上增加了什么

Open Rattle 从 [Anthropic 的 Rattle](https://github.com/anthropics/rattle) 起步，并保留了它的全部内容。下表统计两者已完成的功能；该表也在 [openrattle.org](https://openrattle.org/#original) 上。

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

按我们自己的功能清单统计，无论是否在计划中。我们新增的大部分内容经过测试，但尚未证明。

<!-- original:end -->

## 平台支持

Rattle 完成了多少，逐项计数：25/150 表示 150 项中完成了 25 项，全部完成时显示绿色。每个功能都有自己的行和检查点：UI 表展示各平台上的每个点击、按键和菜单，其下的列表写明每个已完成功能背后的测试；[ROADMAP.yaml](../../ROADMAP.yaml) 说明 A1 到 A3 的证明级别。同样的表格见 [openrattle.org](https://openrattle.org/#support)。两者都由 `main` 上的 [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) 生成并自动跟随：完成某功能的拉取请求合入几分钟后，它就会变绿。

<!-- support:start -->

🟢 已完成：所有检查点完成 · 🟡 开发中：25/150 表示 150 项中完成 25 项 · 🔴 不在计划内 · ⚪ 不适用

**操作系统和处理器**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**前端与 UI：每个平台上的每项功能**

**可用程度统计**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**鼠标、触控板和手写笔**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad 以及 Android 手机和平板可像电脑一样使用鼠标或触控板；iPhone 只有开启 AssistiveTouch 设置才显示指针。来源：[Apple，指针交互](https://developer.apple.com/documentation/uikit/pointer-interactions)、[Apple，iPhone 指针](https://support.apple.com/en-us/111775)、[Android，大屏输入](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens)。

**触摸屏**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS 列在此处是因为带触摸屏的 Mac 已于 2026 年 11 月上市；在其他 Mac 上，这些行需要通过随航连接 iPad。来源：[Apple，手势](https://developer.apple.com/design/human-interface-guidelines/gestures)、[Apple，为 macOS 设计](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos)。

**键盘、文本和剪贴板**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

应用内快捷键在接硬件键盘的 iPhone、iPad 和 Android 上同样有效。全局快捷键（当其他应用在前台时仍生效）适用于桌面系统：我们没有找到对应的 iOS 接口，而在 Android 上只有无障碍服务能看到发给其他应用的按键。来源：[Apple，UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand)、[Android，键盘快捷键](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands)、[Android，AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService)、[Windows，RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey)、[Linux，GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html)。

**表单字段**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**滚动和布局**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**菜单、对话框和弹出窗口**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**现成组件**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**外观、媒体和动画**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**无障碍和多语言**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**组件**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**信号与状态**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**异步任务和定时器**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**页面和路由**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**网页**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**服务器函数**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**电脑或手机上的应用**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad 和 Android 也能打开同一应用的多个窗口，iPadOS 26 还为应用提供菜单栏。振动功能涵盖 Web 的 Vibration API（并非所有浏览器支持）、Mac 触控板以及具备该功能的 Windows 设备。来源：[Apple，OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction)、[Apple，UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem)、[Android，多窗口](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode)、[MDN，Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API)、[Apple，NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager)、[Windows，触觉反馈](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics)。

**开发者工具**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**基础设施：运行与部署**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**基础设施：存储、数据库、队列和 AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**基础设施：仅一家提供商具备**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**登录、账户和云存档**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a 表示提供商自己的文档中没有此类服务。GitHub、Amazon 和 X 不为用户签发 ID 令牌，因此 Rattle 会通过它们的 API 查询登录者身份。Amazon 和 LinkedIn 的文档中没有从程序撤销访问权限的方法。该工作在 #70 中跟踪。来源：[Google](https://developers.google.com/identity/openid-connect/openid-connect)、[Apple](https://developer.apple.com/documentation/signinwithapplerestapi)、[Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc)、[GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps)、[Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html)、[Steam](https://partner.steamgames.com/doc/features/auth)、[Play Games 存档](https://developer.android.com/games/pgs/savedgames)、[Game Center 存档](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account)、[OneDrive 应用文件夹](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder)、[Xbox 存储](https://devdocs.xbox.com/services/xbox-services/storage)、[Steam Cloud](https://partner.steamgames.com/doc/features/cloud)。

**芯片、Python 和 PyTorch：编译和运行**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

小字注明 Rattle 将使用的厂商自有工具。Python 和 PyTorch 不是芯片：它们的列说明同样的能力如何提供给用它们编写的代码。RISC-V 是处理器，程序直接在其上运行，无需向它复制任何内容。相关工作跟踪于：GPU 见 #22，TPU、Trainium 和 Inferentia 见 #24，RISC-V 见 #14，Python 和 PyTorch 见 #26。来源：[CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html)、[Intel，Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html)、[Apple，同步事件](https://developer.apple.com/documentation/metal/about-synchronization-events)、[AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html)。

**芯片、Python 和 PyTorch：数学、模型和多芯片**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU、Trainium 和 Inferentia 不公开指令集，因此 Rattle 通过 StableHLO 和它们自己的编译器使用它们。来源：[AMD ROCm 发行说明](https://rocm.docs.amd.com/en/latest/about/release-notes.html)、[Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html)、[RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html)、[Cloud TPU 上的 PyTorch](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu)。

**芯片、Python 和 PyTorch：工具、测试和证明**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

厂商的编译器、驱动和芯片是被信任的，未经证明。

**整个技术栈**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**语言：全部功能**

**已完成**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**开发中**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**不在计划内**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**标准库：全部功能**

**已完成**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**开发中**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**编译器：全部功能**

**已完成**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**开发中**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**不在计划内**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**证明：全部功能**

**已完成**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**开发中**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**工具：全部功能**

**已完成**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**开发中**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**后端和服务器：全部功能**

**已完成**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**开发中**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**云和基础设施：全部功能**

**已完成**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**开发中**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU、加速器和 Python：全部功能**

**已完成**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**开发中**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## 适合帮忙的地方

| 领域 | 示例 | 需要构建 Rattle 吗？ |
|---|---|---|
| 文档 | 错别字、不清楚的步骤、指南中更多示例 | 否 |
| AnTT 工具 | `antt-lsp`、格式化器、错误信息 | 否，AnTT 用 Cargo 构建 |
| Mac | AnTT 可在 Apple 芯片上构建和缓存：[方法](../../antt/docs/building-on-macos.md) | 否 |
| 证明和示例 | 在[示例](../../rattle/examples)中添加新的已验证程序 | 是 |
| 编译器和库 | 诊断信息、带契约的库函数 | 是 |
| 研究 | 下面的[开放问题](../../README.md#open-questions) | 请先提交问题讨论 |

在 Mac 上请从 [AnTT](../../antt/docs/building-on-macos.md) 开始：约十分钟即可构建。完整的 Rattle 编译器在 x86-64 Linux 上构建，需要数小时；在 Mac 上可使用 x86-64 Linux 虚拟机。目标是 Linux、macOS、Windows、iOS、Android、Web、ARM64、RISC-V 和 GPU。[路线图](../../ROADMAP.yaml)为每一项设有跟踪问题。

## 我们的工作方式

- 欢迎任何贡献，无论由谁或由什么编写。如有大语言模型协助请说明，PR 模板中会询问。
- 你对自己的 PR 负责。请准备好解释它。
- 证明由 AnTT 检查，因此通过检查的证明就算数，无论它是怎么写出来的。
- 对[可信基](../../CONTRIBUTING.yaml)的改动会经过仔细的人工审查，因为那里的一个错误就可能让虚假证明通过。
- 请友善待人。这里很多人是形式化验证新手。我们的[社区规则](../../.github/CODE_OF_CONDUCT.md)说明了我们乐见什么、应避免什么，以及出问题时如何告诉我们。

---

*本 README 的其余部分来自上游，描述的是 Anthropic 发布时的 Rattle。*

> [!WARNING]
> Rattle 未经安全审计，因此不应用于部署或验证不受信任或恶意的代码。

Rattle 是一种类似 Rust 的依赖类型语言，目标如下：

- **正确性**：Rattle 支持对通用程序进行端到端验证，一直到在目标处理器上运行的可执行文件字节。它默认包含内存安全，并可扩展到大型系统的功能正确性证明，同时明确说明对运行环境的假设。
- **快速编译**：Rattle 的目标是调试构建比 Rust 快 10 倍，并支持快速增量构建，增量模式下从编辑到生成二进制不到 100 毫秒。
- **快速的二进制**：Rattle 的表达能力与 Rust 相当，适合底层系统编程，从操作系统内核、驱动到语言运行时和分布式系统。它拥有经过完整验证、自举的 O3 后端，性能可与 LLVM O3 竞争。

我们构建 Rattle，是为了能够开发具有强正确性保证、且可信代码量相对较小的高性能通用程序。Rattle 的设计面向大型代码库，也面向不断提升的模型智能：更聪明的模型可以协助为日益复杂的实现机械化地构造证明。我们认为，当大部分代码由大语言模型编写时，程序的形式化验证是开发正确且安全软件的关键技术。

本仓库包含几个主要组成部分：

| 文件夹 | 内容 |
|---|---|
| [`rattle/`](../../rattle/README.md) | Rattle 语言：编译器、程序逻辑、标准库和示例 |
| [`antt/`](../../antt/README.md) | AnTT，编写契约和证明所用的依赖类型论和证明助手 |
| [`x86-model/`](../../x86-model/README.md) | x86 处理器和 Linux 进程的形式化模型，同时用 Lean 和 AnTT 编写 |

## 概览

Rattle 函数用 `requires` 和 `ensures` 契约标注，契约用 AnTT 表达。例如，[`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) 的这个访问方法没有边界检查，因为每个调用者都证明了索引在范围内。

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle 在其编译器中间表示 MIR 上有完整定义的形式语义，函数契约被提升为针对其 MIR 的证明义务。编译器随后通过经过验证的后端将 MIR 降级为 x86 Linux 可执行文件，每个后端都必须证明它保持原程序的语义。由于表层语言目前没有定义语义，前端从 Rattle 源码到 MIR 的编译是被信任的。

编译器本身[直接从 AnTT 自举](../../rattle/README.md#bootstrapping)。详见[威胁模型](../../rattle/docs/THREAT_MODEL.md)。

## 演示

### Rattle

- [经过验证的编译器](../../rattle/examples/exprc/README.md)，把一个小型表达式语言编译为 x86 可执行文件。它的规约只是一个解释器，定理只有一行：当 Linux 加载并运行它输出的字节时，打印结果与解释器返回值一致。
- [经过验证的 zlib](../../rattle/examples/zlib/README.md)，在我们的初步基准中解压整个文件的速度约为最快的未验证库 libdeflate 的 1.5 倍。三种实现满足同一份 500 行规约，连内联 AVX-512 汇编也经过证明。
- [经过验证的光线追踪器](../../rattle/examples/ray_tracer/README.md)，从实数上的物理一直证明到浮点数、SIMD 和线程。其规约被证明收敛于渲染方程，实现在数百万图形上可与工业级光线追踪器竞争（初步结果）。

### AnTT

- [几乎全部的 Lean Mathlib](../../antt/mathlib/README.md)，作为 AnTT 库提供：超过 230,000 条定理，已翻译并检查。
- [一个现有的广义黎曼猜想 Lean 证明](../../antt/mathlib/README.md)，基于 Levent Alpöge 与 Claude 合作的证明，翻译为 1.4 GB 的 AnTT 证明项并通过检查。验证你的 Rattle 程序的同一个检查器可以扩展到研究级数学。请注意该证明尚未经过同行评审。

### 形式化的 x86 处理器模型

- [Linux 可在该模型上启动](../../x86-model/x86-examples/README.md)，在四个处理器上从复位一直到 shell。它还能在虚拟机中启动第二个 Linux。该模型可执行（在 Lean 中），完整到足以运行真实内核。
- [完整的用户态应用](../../x86-model/x86-examples/README.md)，如 GCC、Python、带 JIT 的 Java、nginx 和 Doom 都能运行。甚至 Lean 也能在模型上运行，在其上一边运行一边检查关于该模型的证明。
- [用 Lean 为小型表达式语言编写的已验证编译器](../../x86-model/x86-demo/README.md)，对应 Rattle 版本，展示如何针对该模型证明程序。

## 入门

- 要编写 Rattle 程序，请[构建编译器](../../rattle/README.md#building-from-source)并阅读[指南](../../rattle/docs/GUIDE.md)。
- 要学习 AnTT，请阅读[入门教程](../../antt/docs/primer.md)。
- 要与 AI 模型协作，请把[这些技能](../../skills)交给它。它们遵循 Agent Skills 格式，可直接复制到你所用工具的技能文件夹中。
- 要在 x86 处理器模型上运行二进制文件，请按照[它的构建说明](../../x86-model/README.md#building)操作，并查看[演示应用](../../x86-model/x86-examples/README.md)。

## 安全注意事项

[威胁模型](../../rattle/docs/THREAT_MODEL.md)列举了可信基和已知漏洞。[AnTT 的 README](../../antt/README.md#trusted-base) 描述了证明检查器的可信基。

- AnTT 和 Rattle 都有已知漏洞，可能还有更多。请不要将二者用于生产。
- Rattle 工具链的自举依赖目前尚未验证的 AnTT，而 AnTT 又使用 Rust 工具链。关于 Rattle 编译器的定理并不严格适用于 `rattle` 可执行文件，因为它静态链接了 AnTT 和 musl。
- 我们的证明止于 x86 和 Linux 的模型，该模型与真实系统是否一致经过测试而非证明。它对运行环境做出假设，运行时没有任何机制检查这些假设。例如，它假设处理器和内核没有缺陷、未附加调试器，且没有任何人（包括程序自身）通过 `/proc` 写入其内存。参见[威胁模型摘要](../../rattle/docs/THREAT_MODEL.md#the-machine)，以及 [Linux](../../x86-model/x86-user/docs/CLAIM.md) 和[处理器](../../x86-model/x86/docs/CLAIM.md)的完整假设列表。
- 检查无法防御恶意的构建文件或伪造的缓存。请勿与你不信任的人或任务共享 AnTT 或 Bazel 的缓存。
- 对于不带证明构建的程序，Rattle 不作任何保证。
- `tools` 和 `tests` 文件夹下的脚本只适用于可信输入。

## 开放问题

- **效应**：契约可以说明函数进行哪些系统调用、是否可能 panic 或不终止，但每种说法各有机制。能否用表层语言中的效应系统将它们统一？
- **契约可读性**：如何让不熟悉 AnTT 的人类读者看懂契约？又如何为采用形式化方法设计出“成功的深坑”？
- **在栈和堆溢出下证明不中止**：Rattle 的语义对栈和堆溢出建模，但目前没有排除它们的机制。资源上限应如何写进契约并传给优化后端？
- **证明活性和恒定时间**：我们可以证明终止性，但无法表达活性，或与时序、侧信道有关的安全性质。
- **证明 FFI**：对 C 的调用把声明的契约当作公理，没有定理覆盖最终的可执行文件。能否轻松地跨语言组合定理？
- **用 Rattle 开发内核**：Rattle 非常适合高保证内核开发，但需要独立运行（freestanding）目标、硬件模型，以及不遵循调用约定的汇编桩。
- **更多目标**：库 crate 应如何跨多种目标架构和操作系统进行证明？目前只支持不带 glibc 的 x86-64 Linux。
- **扩展验证规模**：Rattle 目前验证单个用户态 Linux 进程。如何扩展到大型分布式系统的定理？
- **渐进采用**：如何让人在现有的 Rust crate 依赖图中，以及 JavaScript、JVM、.NET 等其他语言生态中，轻松地逐步采用 Rattle？
- **工具链和包管理**：Rattle 目前假设由 Bazel 驱动的类似单一仓库的布局，不提供任何软件包注册表。

## 致谢

Rattle 建立在编程语言社区数十年的工作之上。我们最应感谢：

- **Rust**：Rattle 的语法、类型系统、MIR 和标准库都沿袭 Rust，我们的借用检查器遵循 Polonius。我们的 pinning 设计来自 withoutboats 的文章，尤其是 Pinned Places（withoutboats，2024）。
- **RustBelt 及其后续工作**：我们的程序逻辑建立在 Iris（Jung 等，JFP 2018）、RustBelt（Jung 等，POPL 2018）、RustBelt Meets Relaxed Memory（Dang 等，POPL 2020）、RustHornBelt（Matsushita 等，PLDI 2022）、RefinedRust（Gäher 等，PLDI 2024）及其后续（Gäher 等，OOPSLA 2026）和 Nola（Matsushita 等，PLDI 2025）之上。
- **语义**：MIR 的语义借鉴了 MiniRust、Miri（Jung 等，POPL 2026）、Interaction Trees（Xia 等，POPL 2020）、Choice Trees（Chappe 等，POPL 2023）和 VIP（Lepigre 等，POPL 2022）。
- **终止性和无死锁**：我们遵循 Deadlock-Free Channels and Locks（Leino 等，ESOP 2010）、Modular Termination Verification（Jacobs 等，ECOOP 2015）和 Ghost Signals（Reinhard 等，CAV 2021）。
- **经过验证的编译**：我们后端的证明遵循 CompCert（Leroy，CACM 2009）和 Concurrent CompCert（Cuellar 等，Princeton TR 2020）的论文，以及 Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency（Cho 等，PLDI 2022）。
- **编译器和运行时**：我们的泛型做法来自 Swift，许多优化来自 LLVM，编译器的面向数据设计来自 Zig，分配器设计来自 Mimalloc（Leijen 等，APLAS 2019）。
- **类型论**：AnTT 实现了带高阶归纳类型（Cavallo 等，POPL 2019）的笛卡尔立方类型论（Angiuli 等，MSCS 2021）。它借鉴了 cooltt、redtt、Agda 以及 András Kovács 的 cctt 和 smalltt，其库参照 Lean 和 Mathlib。
- **处理器和内存建模**：我们实现了描述 x86 处理器的标准非确定性操作语义。指令语义基于 Intel 和 AMD 手册，并综合了观测到的实验数据，类似于 Stratified Synthesis（Heule 等，PLDI 2016）。我们实现了 x86-TSO 内存模型（Sewell 等，CACM 2010）。

完整列表见 [Rattle 的相关工作](../../rattle/RELATED_WORK.md)、[AnTT 的参考来源](../../antt/docs/sources.md)和[声明文件](../../NOTICE)。

## 鸣谢

感谢 [GitHub](https://github.com)、[CodeRabbit](https://www.coderabbit.ai) 和 [Latchkey](https://latchkey.dev) 对 Open Rattle 的支持。

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## 许可证

版权所有 2026 Anthropic PBC

除非某文件夹的 `NOTICE` 或许可证文件另有说明，代码采用 [Apache 许可证 2.0](../../LICENSE)。[`NOTICE`](../../NOTICE) 列出了他人作品的声明。
