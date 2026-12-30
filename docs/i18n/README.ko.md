# Open Rattle: 기여할 수 있는 열린 Rattle

<!-- intro:start -->
Open Rattle은 커뮤니티가 운영하는 Rattle의 열린 포크입니다. Rattle은 기계가 검사하는 증명을 프로그램에 담는 Rust 계열 프로그래밍 언어입니다.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**스폰서:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[스폰서 되기 →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**환영합니다!** Open Rattle은 Anthropic의 Rust 계열 언어 [Rattle](https://github.com/anthropics/rattle)의 열린 커뮤니티 포크입니다. Rattle 프로그램은 기계가 검사하는 증명을 함께 담습니다. 원본은 기여를 받지 않는 연구 프리뷰입니다. 여기서는 사람, AI 에이전트, 에이전트와 함께 일하는 사람의 기여를 모두 받습니다. 웹사이트: [openrattle.org](https://openrattle.org/). 채팅: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). 패키지: [crates.openrattle.org](https://crates.openrattle.org/)에 목록이 있으며, 누구나 [자신의 것을 게시](../../stack/cargo-rattle/GUIDE.md#publish-a-package)할 수 있습니다.

**자금 확보: Open Rattle은 앞으로 2년간 온전히 지속할 수 있습니다.** 모든 pull request는 24시간 안에 검토하고 결정합니다.

**보안 구멍이나 통과되는 거짓 증명을 찾으셨나요? [여기에서 비공개로 알려 주세요](https://github.com/openrattleorg/rattle/security/advisories/new).** GitHub 계정이 있으면 누구나 신고할 수 있고, 미리 물어볼 필요는 없습니다. 메인테이너만 신고 내용을 봅니다. 이런 내용으로는 공개 issue를 열지 말아 주세요.

어떤 issue든 pull request든 편하게 보내 주세요. 정직한 실수로는 절대 차단하지 않으며, 의도적인 악성 코드만 차단합니다. 보내 주신 것 대부분을 병합하고 빠르게 움직이므로 여기서는 기여가 빨리 쌓입니다. 메인테이너의 작업 노트(`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml`, `reviews/`)는 공개되어 있어 여러분의 AI가 배울 수 있습니다. Anthropic과 OpenAI에는 오픈 소스 기여자에게 무료 Claude, Codex 요금제를 주는 프로그램이 있으며, 여기서의 작업이 신청에 도움이 될 수 있습니다.

**pull request를 열기 전에 검사를 실행하세요.** 커밋한 뒤 `python3 tools/check.py`를 실행하고, 지적한 것을 고치고, 출력된 줄을 PR 설명에 붙여 넣으세요. 이 줄은 검사가 통과했다고 선언합니다. 이 줄이 없거나 결과가 실패면 CI가 실행되지 않고 PR은 병합할 수 없으며 봇이 돌려보냅니다. 명령은 변경에 맞는 검사를 고르고, 여러분의 컴퓨터에서 실행하지 못한 항목을 알려 줍니다. 정직한 실수는 통과되지 않으니 괜찮습니다. CI가 모든 pull request를 다시 검사하며, 모든 검사가 통과하기 전에는 아무것도 병합되지 않습니다. 하나라도 실패하면 여러분이나 AI가 고쳐서 다시 push하세요. 메인테이너가 대신 고쳐 주지는 않습니다. 커널을 건드리는 pull request는 커널 메인테이너가 CI를 시작하고 검토합니다.

> [!NOTE]
> Open Rattle은 Anthropic과 관련이 없으며 Anthropic의 승인을 받지 않았습니다. "Rattle"은 원본 Anthropic 프로젝트의 이름입니다. 이 포크는 기여자들이 관리하며, 원본 파일에 대한 우리의 변경은 Git 기록에서 볼 수 있습니다.

## 어디서 시작할까

| 당신은 | 시작할 곳 |
|---|---|
| Rattle이 처음 | [안내서](../../rattle/docs/GUIDE.md), 그다음 [AnTT 입문](../../antt/docs/primer.md) |
| 할 일을 찾는 중 | 순서는 [ROADMAP.yaml](../../ROADMAP.yaml), 중복을 피하려면 [열린 pull request](https://github.com/openrattleorg/rattle/pulls) |
| 기여할 준비 완료 | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): 변경이 반영되는 방법 |
| 큰 목표를 찾는 중 | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, 웹, RISC-V, ARM64, GPU |
| 결정 방식이 궁금함 | [GOVERNANCE.yaml](../../GOVERNANCE.yaml)과 [MAINTAINERS](../../MAINTAINERS) |
| AI 에이전트(또는 그 사용자) | [AGENTS.md](../../AGENTS.md)와 [skills](../../skills), 그다음 CONTRIBUTING.yaml |
| 원본에 PR을 열어 둠 | 여기에 열어 주세요. 기꺼이 검토하겠습니다 |
| 취약점을 발견함 | [비공개로 신고](https://github.com/openrattleorg/rattle/security/advisories/new), 먼저 물어볼 필요 없음 |
| 질문이나 아이디어가 있음 | [issue 열기](https://github.com/openrattleorg/rattle/issues/new) |

### 저장소 지도

- **코드:** [`rattle/`](../../rattle/README.md)에 언어, 컴파일러, 표준 라이브러리, [`antt/`](../../antt/README.md)에 증명 검사기, [`stack/`](../../stack/README.md)에 웹 애플리케이션 스택이 있습니다. 스택의 crate 색인이 각 crate가 하는 일과 의존 관계를 보여 줍니다.
- **문서:** [언어 안내서](../../rattle/docs/GUIDE.md)는 `rattle/docs/`에 있습니다. 루트의 [`docs/`](../../docs/templates/project-yaml/README.md)에는 프로젝트의 YAML 템플릿이, [`stack/docs/`](../../stack/docs/README.md)에는 API 페이지를 만드는 도구가 있습니다.
- **상태:** 지금 무엇이 동작하는지는 [crate 색인](../../stack/README.md)이나 [플랫폼 지원](../../README.md#platform-support)에서 보세요. [PLAN](../../PLAN.yaml)에는 현재 목표, [TODO](../../TODO.yaml)에는 구체적인 열린 작업, [ROADMAP](../../ROADMAP.yaml)에는 장기 플랫폼 목표가 있습니다.

## 10분 만에 해 보기

증명 검사기 AnTT는 Linux와 Apple silicon Mac에서 Cargo로 빌드합니다. Git과 [rustup](https://rustup.rs)이 필요하며, 처음 `cargo`를 실행하면 고정된 툴체인이 설치됩니다.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

마지막 명령은 AnTT의 표준 라이브러리를 검사합니다. 마지막 줄에 몇 개의 선언이 승인됐는지와 `0 not`이 나와야 합니다. 이제 `antt/lib`의 증명을 바꾸고 다시 검사해 보세요. 자세한 내용은 [macOS에서 AnTT 빌드](../../antt/docs/building-on-macos.md)를, 언어는 [입문서](../../antt/docs/primer.md)를 보세요. Rattle 컴파일러는 x86-64 Linux에서 더 오래 빌드됩니다. [소스에서 빌드](../../rattle/README.md#building-from-source)를 보세요.

## 첫 pull request

| 단계 | 할 일 |
|---|---|
| 1. 작은 것 고르기 | 오타, 헷갈리는 문서 단계, 또는 [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. 포크와 브랜치 | GitHub에서 저장소를 포크하고 변경 이름으로 브랜치 생성 |
| 3. 변경하기 | 한 주제. 커밋, `python3 tools/check.py`, 지적 사항 수정(필수) |
| 4. pull request 열기 | `main`으로. 출력 줄을 템플릿에 붙이고 AI 모델이 도왔으면 기재 |
| 5. 답변 읽기 | 검사와 리뷰가 옵니다. 고쳐서 push하면 모두 통과 시 병합 |

## Open Rattle 비교

모든 Rattle 포크를 자체 커밋 수로 순위를 매겼습니다. [`tools/site-stats`](../../tools/site-stats)의 통계 작업이 몇 분마다 이 표를 다시 세고 다시 그립니다. 클릭하면 같은 표를 텍스트로 볼 수 있습니다.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## 원본 Rattle에 더한 것

Open Rattle은 [Anthropic의 Rattle](https://github.com/anthropics/rattle)에서 시작하며 그 모든 것을 유지합니다. 이 표는 양쪽의 완성된 기능을 세며, [openrattle.org](https://openrattle.org/#original)에도 있습니다.

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

계획됐거나 계획되지 않은 우리의 기능 목록을 기준으로 셌습니다. 추가된 것 대부분은 테스트됐지만 아직 증명되지는 않았습니다.

<!-- original:end -->

## 플랫폼 지원

Rattle의 완성도를 숫자로 보면 25/150은 150개 중 25개가 완성됐다는 뜻이며, 전부 완성되면 초록색입니다. 기능마다 한 줄과 점검 항목이 있습니다. UI 표는 모든 플랫폼의 클릭, 키, 메뉴를 하나하나 보여 주고, 그 아래 목록은 완성된 기능 뒤의 테스트를 명시합니다. 증명 단계 A1`A3은 [ROADMAP.yaml](../../ROADMAP.yaml)에서 설명합니다. 같은 표가 [openrattle.org](https://openrattle.org/#support)에도 있습니다. 둘 다 `main`의 [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml)로 만들어지며 자동으로 따라갑니다. 기능을 완성하는 pull request가 병합되면 몇 분 안에 초록색이 됩니다.

<!-- support:start -->

🟢 완성: 모든 점검 통과 · 🟡 작업 중: 25/150은 150개 중 25개 완성 · 🔴 계획 없음 · ⚪ 해당 없음

**운영 체제와 프로세서**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**프런트엔드와 UI: 플랫폼별 모든 기능**

**숫자로 보는 동작 현황**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**마우스, 트랙패드, 펜**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad와 Android 휴대폰·태블릿은 컴퓨터처럼 마우스나 트랙패드를 받습니다. iPhone은 AssistiveTouch 설정을 통해서만 포인터를 표시합니다. 출처: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**터치 화면**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

2026년 11월부터 터치 디스플레이가 있는 Mac이 판매되므로 macOS를 여기에 넣었습니다. 다른 Mac에서는 이 항목에 Sidecar로 연결한 iPad가 필요합니다. 출처: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**키보드, 텍스트, 클립보드**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

앱 내부 단축키는 하드웨어 키보드를 연결한 iPhone, iPad, Android에서도 동작합니다. 다른 앱이 앞에 있을 때 동작하는 전역 단축키는 데스크톱용입니다. iOS에서는 이를 위한 호출을 찾지 못했고, Android에서는 accessibility service만 다른 앱의 키 입력을 볼 수 있습니다. 출처: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**입력 양식**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**스크롤과 레이아웃**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**메뉴, 대화 상자, 팝업**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**기본 제공 컴포넌트**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**모양, 미디어, 애니메이션**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**접근성과 언어**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**컴포넌트**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**시그널과 상태**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**비동기 작업과 타이머**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**페이지와 라우팅**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**웹 페이지**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**서버 함수**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**데스크톱 앱과 휴대폰 앱**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad와 Android도 한 앱의 창을 여러 개 열 수 있고, iPadOS 26에서는 앱에 메뉴 막대가 있습니다. 진동은 웹의 Vibration API(모든 브라우저는 아님), Mac 트랙패드, 진동을 지원하는 Windows 장치를 구동합니다. 출처: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**개발자 도구**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**인프라: 실행과 배포**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**인프라: 스토리지, 데이터베이스, 큐, AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**인프라: 한 제공업체에만 있는 것**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**로그인, 계정, 클라우드 저장**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a는 제공업체의 문서에 해당 서비스가 없다는 뜻입니다. GitHub, Amazon, X는 사용자 ID 토큰을 발급하지 않으므로 Rattle은 누가 로그인했는지 그들의 API에 묻습니다. Amazon과 LinkedIn은 프로그램에서 접근 권한을 철회하는 방법을 문서화하지 않았습니다. 작업은 #70에서 추적합니다. 출처: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**칩, Python, PyTorch: 컴파일과 실행**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

작은 글씨는 Rattle이 사용할 제조사의 자체 도구 이름입니다. Python과 PyTorch는 칩이 아니며, 해당 열은 같은 기능이 그쪽 코드에 어떻게 전달되는지 보여 줍니다. RISC-V는 프로세서이므로 프로그램이 직접 실행되고 복사할 것이 없습니다. GPU는 #22, TPU·Trainium·Inferentia는 #24, RISC-V는 #14, Python과 PyTorch는 #26에서 추적합니다. 출처: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**칩, Python, PyTorch: 수학, 모델, 다중 칩**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium, Inferentia는 명령어 집합을 공개하지 않으므로 Rattle은 StableHLO와 해당 컴파일러를 통해 접근합니다. 출처: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**칩, Python, PyTorch: 도구, 테스트, 증명**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

제조사의 컴파일러, 드라이버, 칩은 신뢰하는 것이며 증명한 것이 아닙니다.

**스택 전반**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**언어: 모든 기능**

**완성**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**작업 중**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**계획 없음**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**표준 라이브러리: 모든 기능**

**완성**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**작업 중**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**컴파일러: 모든 기능**

**완성**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**작업 중**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**계획 없음**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**증명: 모든 기능**

**완성**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**작업 중**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**도구: 모든 기능**

**완성**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**작업 중**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**백엔드와 서버: 모든 기능**

**완성**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**작업 중**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**클라우드와 인프라: 모든 기능**

**완성**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**작업 중**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, 가속기, Python: 모든 기능**

**완성**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**작업 중**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## 특히 도움이 필요한 곳

| 분야 | 예 | Rattle 빌드 필요? |
|---|---|---|
| 문서 | 오타, 불분명한 단계, 안내서의 새 예제 | 아니요 |
| AnTT 도구 | `antt-lsp`, 포매터, 오류 메시지 | 아니요, AnTT는 Cargo로 빌드 |
| Mac | AnTT는 Apple silicon에서 빌드·캐시됨: [방법](../../antt/docs/building-on-macos.md) | 아니요 |
| 증명과 예제 | [예제](../../rattle/examples) 가운데 새로운 검증된 프로그램 | 예 |
| 컴파일러와 라이브러리 | 진단, 계약이 있는 라이브러리 함수 | 예 |
| 연구 | 아래의 [열린 문제](../../README.md#open-questions) | 먼저 issue를 여세요 |

Mac에서는 [AnTT](../../antt/docs/building-on-macos.md)부터 시작하세요. 약 10분이면 빌드됩니다. 전체 Rattle 컴파일러는 x86-64 Linux에서 빌드하며 몇 시간이 걸립니다. Mac에서는 x86-64 Linux 가상 머신을 쓰면 됩니다. 목표는 Linux, macOS, Windows, iOS, Android, 웹, ARM64, RISC-V, GPU입니다. [로드맵](../../ROADMAP.yaml)에 각각의 추적 issue가 있습니다.

## 일하는 방식

- 누가 또는 무엇이 작성했든 기여를 환영합니다. LLM이 도왔는지 적어 주세요. PR 템플릿이 묻습니다.
- PR에 대한 책임은 여러분에게 있습니다. 설명할 준비를 해 주세요.
- 증명은 AnTT가 검사하므로, 통과한 증명은 어떻게 작성됐든 인정됩니다.
- [신뢰 기반](../../CONTRIBUTING.yaml)의 변경은 사람이 꼼꼼히 검토합니다. 거기의 실수 하나로 거짓 증명이 통과될 수 있기 때문입니다.
- 친절하게 대해 주세요. 많은 사람이 여기서 형식 검증을 처음 접합니다. [행동 강령](../../.github/CODE_OF_CONDUCT.md)에 우리가 반기는 것, 피해야 할 것, 문제를 알리는 방법이 있습니다.

---

*이 README의 나머지는 원본에서 온 것으로, Anthropic이 공개한 상태의 Rattle을 설명합니다.*

> [!WARNING]
> Rattle은 보안 감사를 받지 않았으므로 신뢰할 수 없거나 악의적인 코드의 배포나 검증에 사용해서는 안 됩니다.

Rattle은 의존 타입을 가진 Rust 계열 언어로, 다음을 목표로 합니다.

- **정확성**: Rattle은 범용 프로그램을 대상 프로세서의 실행 파일 바이트까지 종단 간 검증할 수 있게 합니다. 메모리 안전은 기본으로 켜져 있고, 대규모 시스템의 기능 정확성 증명까지 확장되며, 환경에 대한 가정을 명확히 합니다.
- **빠른 컴파일**: Rust보다 10배 빠른 디버그 빌드와 빠른 증분 빌드, 즉 증분 모드에서 수정부터 바이너리까지 100ms 미만이 목표입니다.
- **빠른 바이너리**: Rattle은 Rust만큼 표현력이 있어 OS 커널과 드라이버부터 언어 런타임과 분산 시스템까지 저수준 시스템 프로그래밍에 적합합니다. LLVM O3와 경쟁할 만한, 완전히 검증된 자립형 O3 백엔드가 있습니다.

우리는 강한 정확성 보장과 비교적 작은 신뢰 코드 기반을 갖춘 고성능 범용 프로그램을 개발할 수 있도록 Rattle을 만들었습니다. Rattle의 설계는 큰 코드 기반과 높아지는 모델 지능에 맞춰 확장되도록 했습니다. 더 똑똑한 모델은 점점 복잡한 구현의 증명을 기계화하는 데 도움이 됩니다. 코드 대부분을 LLM이 쓸 때, 형식 검증은 정확하고 안전한 소프트웨어를 만드는 핵심 기술이라고 믿습니다.

저장소에는 큰 부분이 몇 가지 있습니다.

| 폴더 | 내용 |
|---|---|
| [`rattle/`](../../rattle/README.md) | Rattle 언어: 컴파일러, 프로그램 논리, 표준 라이브러리, 예제 |
| [`antt/`](../../antt/README.md) | AnTT: 계약과 증명을 위한 의존 타입 이론과 증명 보조기 |
| [`x86-model/`](../../x86-model/README.md) | Lean과 AnTT로 작성한 x86 프로세서와 Linux 프로세스의 형식 모델 |

## 둘러보기

Rattle 함수에는 AnTT로 쓴 `requires`와 `ensures` 계약이 붙습니다. 예를 들어 [`Vec`의 이 접근 함수](../../rattle/tests/programs/vec/vec/src/lib.rt)는 모든 호출자가 인덱스가 범위 안임을 증명하므로 경계 검사가 없습니다.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle은 컴파일러의 중간 표현인 MIR에 대해 완전히 정의된 형식 의미론을 가지며, 함수의 계약은 MIR에 대한 증명 의무가 됩니다. 이어서 컴파일러가 검증된 백엔드를 통해 MIR을 x86 Linux 실행 파일로 낮추고, 각 백엔드는 원본 프로그램의 의미를 보존함을 증명해야 합니다. 표면 언어에는 아직 정의된 의미론이 없어, 프런트엔드가 Rattle 소스를 MIR로 옮기는 과정은 신뢰에 맡깁니다.

컴파일러 자체는 [AnTT에서 곧바로 부트스트랩](../../rattle/README.md#bootstrapping)됩니다. 자세한 내용은 [위협 모델](../../rattle/docs/THREAT_MODEL.md)을 보세요.

## 데모

### Rattle

- 작은 수식 언어를 x86 실행 파일로 바꾸는 [검증된 컴파일러](../../rattle/examples/exprc/README.md). 명세는 단순한 인터프리터이고 정리는 한 줄입니다. Linux가 출력된 바이트를 적재해 실행하면, 인터프리터가 반환하는 값을 출력합니다.
- 파일 전체 압축 해제가 우리의 예비 벤치마크에서 가장 빠른 비검증 라이브러리인 libdeflate보다 약 1.5배 빠른 [검증된 zlib](../../rattle/examples/zlib/README.md). 세 구현이 500줄짜리 명세 하나를 만족하며, AVX-512 인라인 어셈블리까지 증명되어 있습니다.
- 실수 위의 물리에서 부동소수점, SIMD, 스레드까지 증명한 [검증된 레이 트레이서](../../rattle/examples/ray_tracer/README.md). 명세가 렌더링 방정식에 수렴함이 증명됐고, 구현은 수백만 개 도형에서 상용 트레이서와 겨룰 만합니다(예비 결과).

### AnTT

- [Lean의 Mathlib 거의 전부](../../antt/mathlib/README.md)를 AnTT 라이브러리로: 23만 개가 넘는 정리를 변환하고 검사했습니다.
- Levent Alpöge의 Claude를 이용한 증명에 기반한 [일반화 리만 가설의 기존 Lean 증명](../../antt/mathlib/README.md)을 1.4 GB의 AnTT 항으로 변환해 검사했습니다. 여러분의 Rattle 프로그램을 검사하는 바로 그 검사기가 연구 수학도 다룹니다. 이 증명은 아직 동료 평가를 거치지 않았다는 점에 유의하세요.

### x86 프로세서의 형식 모델

- [이 모델에서 Linux가 부팅](../../x86-model/x86-examples/README.md)합니다. 프로세서 4개에서 리셋부터 셸까지 가며, 가상 머신 안에서 두 번째 Linux도 부팅할 수 있습니다. 모델은 (Lean에서) 실행 가능하고 실제 커널을 돌릴 만큼 완전합니다.
- [완전한 사용자 애플리케이션](../../x86-model/x86-examples/README.md)이 실행됩니다: GCC, Python, JIT를 갖춘 Java, nginx, Doom. 심지어 Lean도 모델에서 실행되어, 모델 자체에 대한 증명을 그 위에서 검사합니다.
- Rattle 컴파일러의 짝인 [Lean으로 작성한 작은 수식 언어의 검증된 컴파일러](../../x86-model/x86-demo/README.md)는 이 모델에 대해 프로그램을 증명하는 방법을 보여 줍니다.

## 시작하기

- Rattle 프로그램을 작성하려면 [컴파일러를 빌드](../../rattle/README.md#building-from-source)하고 [안내서](../../rattle/docs/GUIDE.md)를 읽으세요.
- AnTT를 배우려면 [입문서](../../antt/docs/primer.md)를 읽으세요.
- AI 모델과 작업하려면 [skills](../../skills)를 주세요. Agent Skills 형식이므로 도구의 skills 폴더에 복사하면 됩니다.
- x86 프로세서 모델에서 바이너리를 실행하려면 [빌드 안내](../../x86-model/README.md#building)를 따르고 [데모 애플리케이션](../../x86-model/x86-examples/README.md)을 보세요.

## 보안 고려 사항

[위협 모델](../../rattle/docs/THREAT_MODEL.md)에 신뢰 기반과 알려진 허점이 정리되어 있습니다. [AnTT README](../../antt/README.md#trusted-base)는 증명 검사기의 신뢰 기반을 설명합니다.

- AnTT와 Rattle 모두 알려진 허점이 있고 더 있을 수 있습니다. 프로덕션에 사용하지 마세요.
- Rattle 도구의 부트스트랩은 AnTT에 의존하는데, AnTT는 아직 검증되지 않았고 Rust 도구를 사용합니다. Rattle 컴파일러에 관한 정리는 `rattle` 실행 파일에 엄밀히 적용되지 않습니다. AnTT 및 musl과 정적 링크되기 때문입니다.
- 우리의 증명은 x86과 Linux의 모델에서 끝납니다. 그 모델과 현실의 일치는 테스트했지만 증명하지는 않았습니다. 모델은 실행 중에 아무도 확인하지 않는 환경 가정을 둡니다. 예를 들어 CPU와 커널에 버그가 없고, 디버거가 붙어 있지 않으며, 누구도(프로그램 자신 포함) `/proc`을 통해 메모리에 쓰지 않는다고 가정합니다. [위협 모델 요약](../../rattle/docs/THREAT_MODEL.md#the-machine)과 [Linux](../../x86-model/x86-user/docs/CLAIM.md), [프로세서](../../x86-model/x86/docs/CLAIM.md)의 전체 가정 목록을 보세요.
- 검사는 적대적인 빌드 파일이나 위조된 캐시를 막아 주지 않습니다. 신뢰하지 않는 사람이나 작업과 AnTT 또는 Bazel 캐시를 공유하지 마세요.
- 증명 없이 빌드한 프로그램에 대해 Rattle은 아무것도 보장하지 않습니다.
- `tools`와 `tests` 폴더의 스크립트는 신뢰할 수 있는 입력 전용입니다.

## 열린 문제

- **효과**: 계약은 함수가 어떤 시스템 호출을 하는지, panic하거나 종료하지 않을 수 있는지 말할 수 있지만, 주장마다 별도의 장치가 있습니다. 표면 언어의 효과 시스템으로 통합할 수 있을까요?
- **계약의 가독성**: AnTT를 모르는 사람도 계약을 이해하게 하려면? 그리고 형식 기법 도입을 위한 "성공의 구덩이"는 어떻게 만들까요?
- **스택과 힙 초과로 인한 중단이 없음을 증명**: Rattle의 의미론은 이를 모델링하지만 아직 배제하지는 못합니다. 자원 제한은 계약에서 어떤 모습이어야 하고, 최적화 백엔드로 어떻게 전달해야 할까요?
- **활성과 상수 시간 증명**: 종료는 증명할 수 있지만, 활성이나 타이밍·부채널 관련 보안 속성은 아직 못 합니다.
- **FFI 증명**: C 호출은 선언된 계약을 공리로 받아들이며, 최종 파일을 다루는 정리는 없습니다. 언어 간 정리를 쉽게 연결할 수 있을까요?
- **커널 개발용 Rattle**: Rattle은 높은 보증의 커널에 이상적이지만, 프리스탠딩 타깃, 하드웨어 모델, 호출 규약 밖의 어셈블리 스텁이 필요합니다.
- **더 많은 타깃**: 여러 아키텍처와 OS를 위한 라이브러리 crate는 어떻게 증명해야 할까요? 지금은 glibc 없는 x86-64 Linux만 지원합니다.
- **검증 확장**: 지금 Rattle은 Linux 사용자 프로세스 하나를 검증합니다. 대규모 분산 시스템에 대한 정리로는 어떻게 갈까요?
- **점진적 도입**: Rust의 기존 crate 그래프와 JavaScript, JVM, .NET 같은 다른 생태계에 Rattle을 점진적으로 도입하기 쉽게 하려면?
- **도구와 패키지**: Rattle은 아직 Bazel이 관리하는 모노레포를 전제로 하며 패키지 저장소를 제공하지 않습니다.

## 감사의 글

Rattle은 프로그래밍 언어 커뮤니티의 수십 년에 걸친 성과 위에 서 있습니다. 특히 다음에 크게 빚지고 있습니다.

- **Rust**: Rattle의 문법, 타입 시스템, MIR, 표준 라이브러리는 Rust를 따르고, 빌림 검사는 Polonius를 따릅니다. pinning 설계는 withoutboats의 글, 특히 Pinned Places(withoutboats, 2024)에서 가져왔습니다.
- **RustBelt와 그 후속 연구**: 우리의 프로그램 논리는 Iris(Jung et al., JFP 2018), RustBelt(Jung et al., POPL 2018), RustBelt Meets Relaxed Memory(Dang et al., POPL 2020), RustHornBelt(Matsushita et al., PLDI 2022), RefinedRust(Gäher et al., PLDI 2024)와 그 후속(Gäher et al., OOPSLA 2026), Nola(Matsushita et al., PLDI 2025)에 기반합니다.
- **의미론**: MIR 의미론은 MiniRust, Miri(Jung et al., POPL 2026), Interaction Trees(Xia et al., POPL 2020), Choice Trees(Chappe et al., POPL 2023), VIP(Lepigre et al., POPL 2022)를 참고했습니다.
- **종료와 교착 상태 없음**: Deadlock-Free Channels and Locks(Leino et al., ESOP 2010), Modular Termination Verification(Jacobs et al., ECOOP 2015), Ghost Signals(Reinhard et al., CAV 2021)의 연구를 따릅니다.
- **검증된 컴파일**: 백엔드 증명은 CompCert(Leroy, CACM 2009)와 Concurrent CompCert(Cuellar et al., Princeton TR 2020) 논문, 그리고 Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency(Cho et al., PLDI 2022)를 따릅니다.
- **컴파일러와 런타임**: 제네릭 방식은 Swift에서, 많은 최적화는 LLVM에서, 데이터 지향 컴파일러 설계는 Zig에서, 할당자 설계는 Mimalloc(Leijen et al., APLAS 2019)에서 가져왔습니다.
- **타입 이론**: AnTT는 고차 귀납 타입(Cavallo et al., POPL 2019)을 갖춘 Cartesian cubical type theory(Angiuli et al., MSCS 2021)를 구현합니다. cooltt, redtt, Agda, cctt, András Kovács의 smalltt를 참고했으며, 라이브러리는 Lean과 Mathlib을 따릅니다.
- **프로세서와 메모리 모델링**: x86 프로세서의 표준 비결정적 연산 의미론을 구현합니다. 명령어 의미는 Intel과 AMD의 매뉴얼, 그리고 Stratified Synthesis(Heule et al., PLDI 2016)와 비슷하게 관측한 실험 데이터의 합성에 기반합니다. 메모리 모델은 x86-TSO(Sewell et al., CACM 2010)입니다.

전체 목록: [Rattle의 관련 연구](../../rattle/RELATED_WORK.md), [AnTT의 참고 문헌](../../antt/docs/sources.md), [notices](../../NOTICE).

## 감사합니다

Open Rattle을 지원해 주신 [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai), [Latchkey](https://latchkey.dev)에 감사드립니다.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## 라이선스

Copyright 2026 Anthropic PBC

`NOTICE` 파일이나 폴더의 라이선스에 달리 명시되지 않는 한, 코드는 [Apache License 2.0](../../LICENSE)을 따릅니다. [`NOTICE`](../../NOTICE)에는 다른 저작물의 고지가 담겨 있습니다.
