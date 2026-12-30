# Open Rattle: Rattle mai buɗaɗɗen tushe da za ka iya ba da gudummawa a kai

<!-- intro:start -->
Open Rattle reshen al'umma ne na Rattle mai buɗaɗɗen tushe, harshen shirye-shirye mai kama da Rust wanda shirye-shiryensa ke ɗauke da hujjoji da na'ura ke tantancewa.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Masu ɗaukar nauyi:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Zama mai ɗaukar nauyi →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Barka da zuwa!** Open Rattle reshen al'umma ne mai buɗaɗɗen tushe daga [Rattle](https://github.com/anthropics/rattle), harshen Anthropic mai kama da Rust wanda shirye-shiryensa ke ɗauke da hujjoji da na'ura ke tantancewa. Upstream samfotin bincike ne da ba ya karɓar gudummawa. Mu muna karɓa a nan: daga mutane, daga wakilan AI, da daga mutanen da ke aiki da wakilai. Shafin yanar gizo: [openrattle.org](https://openrattle.org/). Hira: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Fakitoci: [crates.openrattle.org](https://crates.openrattle.org/) yana jera su, kuma kowa zai iya [wallafa ɗaya](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**An tabbatar da tallafin kuɗi: Open Rattle yana da cikakken kwanciyar hankali na shekaru biyu masu zuwa.** Ana duba kowace buƙatar pull kuma a yanke shawara cikin awa 24.

**Ka sami rami na tsaro, ko hujjar ƙarya da ta wuce? [Ka ba da rahoto a sirri a nan](https://github.com/openrattleorg/rattle/security/advisories/new).** Kowane asusun GitHub zai iya aikawa, kuma ba sai ka fara tambayarmu ba. Masu kula ne kaɗai ke gani. Don Allah kada ka buɗe issue na fili game da shi.

Kada ka yi jinkirin aika kowane issue ko buƙatar pull. Ba mu toshe kowa saboda kuskuren gaskiya, sai lambar mugunta da gangan. Muna haɗa yawancin abin da ke shigowa kuma muna tafiya da sauri, don haka gudummawa tana girma da sauri a nan. Bayanan masu kula na kansu (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` da `reviews/`) a bayyane suke, don AI ɗinka ta koya daga gare su. Anthropic da OpenAI suna da shirye-shiryen da ke ba masu gudummawar buɗaɗɗen tushe tsare-tsaren Claude da Codex kyauta: aikinka a nan zai iya tallafa wa neman ka.

**Kafin ka buɗe buƙatar pull, gudanar da tantancewa:** yi commit, gudanar da `python3 tools/check.py`, gyara abin da ya ruwaito, sannan ka liƙa layin da aka buga a bayanin PR: yana tabbatar da cewa tantancewarka kore ce. Idan babu shi, ko da amsa ja, CI ba ya gudana, ba za a iya haɗa PR ba kuma bot zai mayar maka da ita. Umarnin yana zaɓar tantancewar canjinka kuma yana jera abin da na'urarka ta kasa gudanarwa. Kuskuren gaskiya ba laifi, domin ba zai kuɓuce ba: CI yana sake tantance kowace buƙatar pull kuma ba a haɗa komai sai kowace tantancewa ta wuce. Idan ɗaya ta kasa, kai ko AI ɗinka ku gyara ta sannan ku sake yin push; masu kula ba sa gyara maka. A buƙatar pull ta tsakiya, mai kula na tsakiya yana gudanar da CI ya duba ta.

> [!NOTE]
> Open Rattle ba shi da alaƙa da Anthropic kuma ba ta amince da shi ba. "Rattle" sunan aikin upstream na Anthropic ne. Masu gudummawarsa ne ke kula da wannan reshe, kuma an rubuta canje-canjenmu ga fayilolin upstream a tarihin Git.

## Fara a nan

| Kai ne | Fara a |
|---|---|
| Sabo a Rattle | [Jagora](../../rattle/docs/GUIDE.md), sannan [gabatarwar AnTT](../../antt/docs/primer.md) |
| Mai neman aiki | [ROADMAP.yaml](../../ROADMAP.yaml) don tsari, [buƙatun pull da ke buɗe](https://github.com/openrattleorg/rattle/pulls) don guje wa maimaitawa |
| A shirye don ba da gudummawa | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): yadda canji ke shiga |
| Mai neman babbar manufa | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, yanar gizo, RISC-V, ARM64, GPU |
| Yadda ake yanke shawara | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) da [MAINTAINERS](../../MAINTAINERS) |
| Wakilin AI (ko kana aika ɗaya) | [AGENTS.md](../../AGENTS.md) da [skills](../../skills), sannan CONTRIBUTING.yaml |
| Kana da PR na upstream | Buɗe ta a nan. Muna son dubawa |
| Ka sami rami | [Ba da rahoto a sirri](https://github.com/openrattleorg/rattle/security/advisories/new), ba tare da fara tambaya ba |
| Kana da tambaya ko ra'ayi | [Buɗe issue](https://github.com/openrattleorg/rattle/issues/new) |

### Taswirar ma'ajiya

- **Lamba:** harshen, compiler da ɗakin karatu na yau da kullum suna cikin [`rattle/`](../../rattle/README.md); mai tantance hujja a [`antt/`](../../antt/README.md); tarin manhajojin yanar gizo a [`stack/`](../../stack/README.md). Fihirisar crate ɗinsa tana nuna abin da kowane crate ke yi da abin da ya dogara a kai.
- **Takardu:** [jagorar harshe](../../rattle/docs/GUIDE.md) tana cikin `rattle/docs/`. Tushen [`docs/`](../../docs/templates/project-yaml/README.md) yana ɗauke da samfuran YAML na aikin; [`stack/docs/`](../../stack/docs/README.md) kayan aiki ne da ke samar da shafukan API.
- **Matsayi:** fara da [fihirisar crate](../../stack/README.md) ko [tallafin dandali](../../README.md#platform-support) don ganin abin da ke aiki yanzu. [PLAN](../../PLAN.yaml) yana jera manufofin yanzu, [TODO](../../TODO.yaml) takamaiman ayyuka da ke buɗe, da [ROADMAP](../../ROADMAP.yaml) manufofin dandali na dogon lokaci.

## Gwada shi cikin minti goma

Mai tantance hujja AnTT yana ginuwa da Cargo a Linux da Mac masu Apple silicon. Kana bukatar Git da [rustup](https://rustup.rs); gudanar da `cargo` na farko yana shigar da toolchain da aka kafa.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Umarni na ƙarshe yana tantance ɗakin karatu na yau da kullum na AnTT. Layinsa na ƙarshe ya kamata ya ruwaito adadin bayanan da aka karɓa da `0 not`. Yanzu za ka iya canza hujja a `antt/lib` ka sake tantancewa. Ƙarin bayani a [gina AnTT a macOS](../../antt/docs/building-on-macos.md), kuma [gabatarwa](../../antt/docs/primer.md) tana koyar da harshen. Gina compiler na Rattle yana ɗaukar lokaci, a x86-64 Linux: duba [ginawa daga tushe](../../rattle/README.md#building-from-source).

## Buƙatar pull ɗinka ta farko

| Mataki | Abin da za a yi |
|---|---|
| 1. Zaɓi ƙaramin abu | Kuskuren rubutu, mataki maras bayyani a takardu, ko [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Yi fork da reshe | Yi fork na wannan ma'ajiya a GitHub ka ƙirƙiri reshe mai sunan canjin |
| 3. Yi canjin | Batu ɗaya. Yi commit, gudanar da `python3 tools/check.py` ka gyara abin da ya ruwaito (wajibi ne) |
| 4. Buɗe buƙatar pull | A kan `main`. Liƙa layin da aka buga a samfurin ka faɗi model na AI idan wani ya taimaka |
| 5. Karanta amsar | Tantancewa da dubawa suna dawowa. Gyara abin da suka samu ka yi push; idan komai ya wuce, ana haɗawa |

## Yadda Open Rattle ke kwatantawa

Kowane reshen Rattle, an jera su bisa commits nasu. Aikin ƙididdiga a [`tools/site-stats`](../../tools/site-stats) yana sake ƙirga su kowane ƴan mintuna kuma ya sake zana wannan tebur; danna don ganinsa a matsayin rubutu.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Abin da muka ƙara wa Rattle na asali

Open Rattle yana farawa daga [Rattle na Anthropic](https://github.com/anthropics/rattle) kuma yana riƙe da komai a ciki. Teburin yana ƙirga fasalolin da aka kammala na duka biyun; yana kuma a [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

An ƙirga bisa jerin fasalolinmu, ko an tsara su ko a'a. Yawancin abin da muka ƙara an gwada shi, ba a tabbatar da shi ba tukuna.

<!-- original:end -->

## Tallafin dandali

Nawa ne na Rattle ya shirya, an ƙirga: 25/150 yana nufin 25 cikin 150, jimillar kore ce. Kowane fasali yana da layinsa da wuraren tantancewa: teburin UI yana nuna kowane taɓawa, maɓalli da menu a kowane dandali, jerin da ke ƙasa suna ambaton gwajin da ke bayan kowane fasali da ya shirya; [ROADMAP.yaml](../../ROADMAP.yaml) yana bayyana matakan hujja A1 zuwa A3. Teburan iri ɗaya a [openrattle.org](https://openrattle.org/#support). Ana yin duka biyun daga [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) a `main` kuma suna bin sa da kansu: fasali yana zama kore mintuna kaɗan bayan buƙatar pull da ta kammala shi ta shiga.

<!-- support:start -->

🟢 Ya shirya: an cika kowane wurin tantancewa · 🟡 Yana kan hanya: 25/150 yana nufin an cika 25 cikin 150 · 🔴 Ba a tsara ba · ⚪ Bai shafa ba

**Manhajojin gudanarwa da processors**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Front-end da UI: kowane fasali a kowane dandali**

**Nawa ne aikin, an ƙirga**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Linzami, trackpad da alƙalami**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad, wayoyi da allunan Android suna karɓar linzami ko trackpad kamar kwamfuta; iPhone yana nuna mai nuni ne kawai ta saitin AssistiveTouch. Tushe: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, shigarwa a babban allo](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Allon taɓawa**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS yana nan domin an fara sayar da Mac mai allon taɓawa a Nuwamba 2026; a sauran Mac waɗannan layuka suna bukatar iPad ta Sidecar. Tushe: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, ƙira don macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Madannai, rubutu da allon kwafi**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Gajerun hanyoyi cikin manhaja suna aiki a iPhone, iPad da Android mai madannai na zahiri ma. Gajerun hanyoyi na duniya, masu aiki yayin da wata manhaja ke gaba, na manhajojin kwamfuta ne: ba mu sami kira na iOS ba, kuma a Android sabis na sauƙin amfani ne kaɗai ke ganin maɓallan wasu manhajoji. Tushe: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, gajerun hanyoyin madannai](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Filayen fom**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Gungurawa da shimfiɗa**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Menu, akwatunan tattaunawa da popovers**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Sassan da aka shirya**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Kamanni, kafofin watsa labarai da motsi**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Sauƙin amfani da harsuna**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Sassa**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Siginoni da yanayi**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Aikin async da masu ƙidayar lokaci**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Shafuka da jagorantar hanya**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Shafukan yanar gizo**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Ayyukan sabar**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Manhajoji a kwamfuta ko waya**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad da Android ma suna buɗe tagogi da yawa na manhaja ɗaya, kuma iPadOS 26 yana da sandar menu don manhajoji. Girgiza tana rufe Vibration API na yanar gizo (ba a kowane mai bincike ba), trackpads na Mac da na'urorin Windows masu ita. Tushe: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Kayan aikin masu haɓakawa**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Kayayyakin more rayuwa: gudanarwa da girkawa**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Kayayyakin more rayuwa: ajiya, rumbunan bayanai, layuka da AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Kayayyakin more rayuwa: mai bayarwa ɗaya ne kawai ke bayarwa**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Shiga, asusu da ajiyar girgije**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a yana nufin takardun mai bayarwa ba su nuna irin wannan sabis ba. GitHub, Amazon da X ba sa ba da ID token na mai amfani, don haka Rattle zai tambayi API ɗinsu wanda ya shiga. Amazon da LinkedIn ba su rubuta hanyar da manhaja za ta soke damarta ba. Ana bin aikin a #70. Tushe: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Chips, Python da PyTorch: compile da gudanarwa**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Gajerun kalmomin suna ambaton kayan aikin mai ƙerawa da Rattle ke amfani da su. Python da PyTorch ba chips ba ne: ginshiƙinsu yana faɗin yadda wannan abu ke kaiwa ga lambar da aka rubuta dominsa. RISC-V processor ne, don haka shirye-shirye suna gudana a kai kai tsaye kuma ba a kwafar komai zuwa gare shi. Ana bin aikin a #22 don GPU, #24 don TPU, Trainium da Inferentia, #14 don RISC-V da #26 don Python da PyTorch. Tushe: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Chips, Python da PyTorch: lissafi, models da chips da yawa**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium da Inferentia ba sa wallafa saitin umarni, don haka Rattle yana kaiwa gare su ta StableHLO da compilers ɗinsu. Tushe: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch a Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Chips, Python da PyTorch: kayan aiki, gwaje-gwaje da hujjoji**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Ana amincewa da compiler, driver da chip na mai ƙerawa, ba a tabbatar da su ba.

**A duk tarin**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Harshe: kowane fasali**

**Ya shirya**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Yana kan hanya**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Ba a tsara ba**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Ɗakin karatu na yau da kullum: kowane fasali**

**Ya shirya**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Yana kan hanya**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Compiler: kowane fasali**

**Ya shirya**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Yana kan hanya**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Ba a tsara ba**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Hujjoji: kowane fasali**

**Ya shirya**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Yana kan hanya**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Kayan aiki: kowane fasali**

**Ya shirya**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Yana kan hanya**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Back-end da sabobi: kowane fasali**

**Ya shirya**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Yana kan hanya**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Girgije da kayayyakin more rayuwa: kowane fasali**

**Ya shirya**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Yana kan hanya**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, accelerators da Python: kowane fasali**

**Ya shirya**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Yana kan hanya**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Wuraren taimako masu kyau

| Fanni | Misalai | Ana bukatar a gina Rattle? |
|---|---|---|
| Takardu | Kurakuran rubutu, matakai marasa bayyani, ƙarin misalai a jagora | A'a |
| Kayan aikin AnTT | `antt-lsp`, mai tsarawa, saƙonnin kuskure | A'a, AnTT yana ginuwa da Cargo |
| Mac | Gina ka ajiye AnTT a cache a Apple silicon: [yadda](../../antt/docs/building-on-macos.md) | A'a |
| Hujjoji da misalai | Sababbin shirye-shirye da aka tantance a [misalai](../../rattle/examples) | Eh |
| Compiler da ɗakin karatu | Bayanan kuskure, ayyukan ɗakin karatu masu kwangiloli | Eh |
| Bincike | [Tambayoyin da ke buɗe](../../README.md#open-questions) a ƙasa | Fara buɗe issue |

A Mac, fara da [AnTT](../../antt/docs/building-on-macos.md): yana ginuwa cikin ƙasa da minti goma. Cikakken compiler na Rattle yana ginuwa a x86-64 Linux kuma yana ɗaukar sa'o'i; a Mac, VM na x86-64 Linux yana aiki. Manufar ita ce Linux, macOS, Windows, iOS, Android, yanar gizo, ARM64, RISC-V da GPU. [Taswirar hanya](../../ROADMAP.yaml) tana da issue na bin diddigi ga kowanne.

## Yadda muke aiki

- Ana maraba da duk gudummawa, ko wane ne ko me ya rubuta ta. Idan LLM ta taimaka, faɗa. Samfurin PR yana tambaya.
- Kai ke da alhakin PR ɗinka. Ka kasance a shirye ka bayyana ta.
- AnTT yana tantance hujjoji, don haka hujjar da ta wuce tana da amfani ko yaya aka rubuta ta.
- Canje-canje ga [tushen da aka amince da shi](../../CONTRIBUTING.yaml) suna samun dubawar mutum mai kula sosai, domin kuskure a can zai iya barin hujjojin ƙarya su wuce.
- Ka kasance mai kirki. Mutane da yawa a nan sababbi ne a tabbatarwa ta hukuma. [Jagororin al'umma](../../.github/CODE_OF_CONDUCT.md) suna bayyana abin da muke son gani, abin da ba ma so, da yadda za ka sanar da mu idan wani abu ya lalace.

---

*Sauran wannan README daga upstream ne kuma yana bayyana Rattle kamar yadda Anthropic ta fitar da shi.*

> [!WARNING]
> Ba a yi wa Rattle binciken tsaro ba kuma bai kamata a yi amfani da shi don girkawa ko tabbatar da lambar da ba a amince da ita ko ta mugunta ba.

Rattle harshe ne mai kama da Rust mai nau'o'i masu dogaro, mai waɗannan manufofi:

- **Daidaito**: Rattle yana ba da damar a tabbatar da shirye-shirye na gaba ɗaya daga farko zuwa ƙarshe, har zuwa bytes na fayil mai gudana da ke aiki a processor da aka nufa. Wannan yana rufe tsaron ƙwaƙwalwa ta tsohuwa, amma yana kaiwa ga tabbatar da daidaiton aiki na manyan tsare-tsare, kuma yana faɗin zatonsa game da muhalli a fili.
- **Compile mai sauri**: Rattle yana nufin gine-ginen debug masu sauri sau 10 fiye da Rust da gine-ginen ƙari masu sauri, ƙasa da 100ms daga gyara zuwa binary a yanayin ƙari.
- **Binaries masu sauri**: Rattle yana da ikon bayyanawa kamar Rust kuma ya dace da shirye-shiryen tsarin ƙananan matakai, daga kernels na OS da drivers zuwa runtimes na harsuna da tsare-tsare da aka rarraba. Yana da back-end na O3 da aka tabbatar gaba ɗaya, mai ɗaukar kansa, wanda ke gogayya da LLVM O3.

Mun gina Rattle don ya yiwu a gina shirye-shirye masu amfani na gaba ɗaya tare da tabbacin daidaito mai ƙarfi da ƙaramin tushen lamba da aka amince da shi. An ƙera Rattle don ya girma zuwa manyan tushen lamba da ƙaruwar wayon model, inda models mafi wayo za su iya taimakawa wajen sarrafa hujjojin aiwatarwa masu rikitarwa sosai. Mun yi imani cewa, idan LLM ne ke rubuta yawancin lamba, tabbatarwa ta hukuma na shirye-shirye wata muhimmiyar fasaha ce don gina shirye-shirye daidai kuma masu tsaro.

Wannan ma'ajiya tana ɗauke da manyan abubuwa da dama:

| Kundi | Abun ciki |
|---|---|
| [`rattle/`](../../rattle/README.md) | Harshen Rattle: compiler, ma'anar shirye-shirye, ɗakin karatu na yau da kullum da misalai |
| [`antt/`](../../antt/README.md) | AnTT, ka'idar nau'i mai dogaro da mataimakin hujja don kwangiloli da hujjoji |
| [`x86-model/`](../../x86-model/README.md) | Samfurin hukuma na processors x86 da tafiyar Linux a Lean da AnTT |

## Bayani na gaba ɗaya

Ana yi wa ayyukan Rattle bayani da kwangilolin `requires` da `ensures` da aka bayyana a AnTT. Misali, wannan aikin samun dama na [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) ba shi da tantance iyaka, domin kowane mai kira yana tabbatar da cewa index yana cikin iyaka.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle yana da ma'ana ta hukuma da aka ayyana gaba ɗaya a kan MIR, wakilcin tsakiya na compiler, kuma ana ɗaga kwangilolin aiki zuwa nauyin hujja a kan MIR. Sannan compiler yana saukar da MIR zuwa fayiloli masu gudana na x86 Linux ta back-ends ɗinsa da aka tabbatar, kowanne dole ya tabbatar cewa yana kiyaye ma'anar shirin tushe. Tunda harshen saman bai da ma'ana da aka ayyana ba tukuna, ana amincewa da front-end ya yi compile na tushen Rattle zuwa MIR.

Compiler ɗin kansa [yana farawa kai tsaye daga AnTT](../../rattle/README.md#bootstrapping). Ƙarin bayani a [samfurin barazananmu](../../rattle/docs/THREAT_MODEL.md).

## Nune-nune

### Rattle

- [Compiler da aka tabbatar](../../rattle/examples/exprc/README.md) daga ƙaramin harshen lissafi zuwa fayil mai gudana na x86. Ƙayyadewarsa mai fassara ne kawai, kuma ka'idar layi ɗaya ce: idan Linux ta loda ta gudanar da bytes da yake fitarwa, suna buga abin da mai fassarar ya mayar.
- [zlib da aka tabbatar](../../rattle/examples/zlib/README.md) da ke buɗe cikakkun fayiloli kusan sau 1.5 da sauri fiye da libdeflate, ɗakin karatu mafi sauri da ba a tabbatar ba a ma'aunin farko namu. Aiwatarwa uku suna cika ƙayyadewa ɗaya mai layuka 500, har ma assembly na AVX-512 na cikin layi an tabbatar da shi.
- [Ray tracer da aka tabbatar](../../rattle/examples/ray_tracer/README.md): an tabbatar da shi daga kimiyyar lissafi a kan lambobi na gaske har zuwa floating point, SIMD da threads. Ƙayyadewarsa tana kusantar lissafin samar da hoto ta hanyar da za a iya tabbatarwa, kuma aiwatarwar tana gogayya da ray tracers na masana'antu a kan miliyoyin siffofi (sakamakon farko).

### AnTT

- [Kusan dukan Lean Mathlib](../../antt/mathlib/README.md) a matsayin ɗakin karatu na AnTT: an fassara kuma an tantance ka'idoji fiye da 230,000.
- [Hujjar Lean da ake da ita ta Riemann hypothesis na gaba ɗaya](../../antt/mathlib/README.md), bisa hujjar Levent Alpöge da aka mayar ta hukuma da Claude, an fassara ta zuwa kalmar hujja ta AnTT mai 1.4 GB kuma an tantance ta. Mai tantancewa ɗaya da ke tabbatar da shirye-shiryenka na Rattle yana kaiwa ga lissafin bincike. Lura cewa wannan hujja ba a yi mata bitar ƙwararru ba tukuna.

### Samfurin hukuma na processor x86

- [Linux yana tashi a cikin samfurin](../../x86-model/x86-examples/README.md), daga reset zuwa shell a processors huɗu. Zai iya tayar da wata Linux ta biyu a cikin na'urar kama-da-wane. Samfurin yana iya gudana (a Lean) kuma ya cika isa don gudanar da kernels na gaske.
- [Cikakkun shirye-shiryen userspace](../../x86-model/x86-examples/README.md) kamar GCC, Python, Java tare da JIT, nginx da Doom suna gudana. Har ma Lean yana gudana a samfurin, yana tantance hujja game da samfurin kansa yayin da yake gudana a ciki.
- Kwatankwacin Lean na nunin Rattle, [compiler da aka tabbatar don ƙaramin harshen lissafi a Lean](../../x86-model/x86-demo/README.md), yana nuna yadda ake tabbatar da shirye-shirye bisa samfurin.

## Farawa

- Don rubuta shirye-shirye da Rattle, [gina compiler](../../rattle/README.md#building-from-source) ka karanta [jagora](../../rattle/docs/GUIDE.md).
- Don koyon AnTT, karanta [gabatarwa](../../antt/docs/primer.md).
- Don aiki da model na AI, ba shi [skills](../../skills). Suna bin tsarin Agent Skills, don haka ana iya kwafe su zuwa kundin skills na kayan aikinka.
- Don gudanar da binary a samfurin processor x86, bi [umarnin ginawa](../../x86-model/README.md#building) kuma duba [shirye-shiryen nuni](../../x86-model/x86-examples/README.md).

## Bayanan tsaro

[Samfurin barazana](../../rattle/docs/THREAT_MODEL.md) yana jera tushen da aka amince da shi da giɓin da aka sani. [README na AnTT](../../antt/README.md#trusted-base) yana bayyana tushen da aka amince da shi na mai tantance hujja.

- AnTT da Rattle duk suna da giɓi da aka sani kuma wataƙila da ƙari. Don Allah kada ka yi amfani da ɗayansu a aikin gaske.
- Toolchain na bootstrap na Rattle a yanzu ya dogara ga AnTT da ba a tabbatar ba, wanda ya dogara ga toolchain na Rust. Tunda fayil mai gudana na `rattle` yana haɗa AnTT da musl a tsaye, ka'idoji game da compiler na Rattle ba sa shafarsa sosai.
- Hujjojinmu suna ƙarewa ne a samfurin x86 da Linux da ba a tabbatar yana da aminci ga na gaske ba, an gwada shi kawai. Yana yin zato game da muhalli da babu abin da ke tantancewa yayin gudanarwa. Misali, yana ɗauka cewa processor da kernel ba su da kurakurai, ba a haɗa debugger ba, kuma babu wanda (har da shirin kansa) ke rubutu cikin ƙwaƙwalwarsa ta `/proc`. Duba [taƙaitaccen samfurin barazana](../../rattle/docs/THREAT_MODEL.md#the-machine) da cikakkun jerin zato na [Linux](../../x86-model/x86-user/docs/CLAIM.md) da [processor](../../x86-model/x86/docs/CLAIM.md).
- Tantancewa ba ta kare daga fayilolin gini na abokan gaba ko cache na jabu. Kada ka raba cache na AnTT ko Bazel da mutane ko ayyukan da ba ka amince da su ba.
- Rattle ba ya ba da tabbaci game da shirin da aka gina ba tare da hujjoji ba.
- Scripts da ke `tools` da `tests` don shigarwa da aka amince da ita ne kawai.

## Tambayoyin da ke buɗe

- **Tasiri**: kwangiloli za su iya faɗin waɗanne kiran tsarin aiki ke yi da ko zai iya firgita ko ya ƙi ƙarewa, amma kowane iƙirari yana da injinsa. Ana iya haɗa su a harshen saman da tsarin tasiri?
- **Sauƙin karanta kwangiloli**: ta yaya za a sa masu karatu da ba su san AnTT ba su fahimci kwangiloli? Kuma ta yaya za a ƙera "ramin nasara" don karɓar hanyoyin hukuma?
- **Tabbatar da rashin tsayawa bazata tare da cikar stack da heap**: ma'anar Rattle tana kwaikwayon cikar stack da heap amma ba ta ba da hanyar kawar da shi ba tukuna. Yaya iyakokin albarkatu a kwangiloli ya kamata su kasance, kuma yaya za a miƙa su ga back-end mai ingantawa?
- **Tabbatar da rayuwa da lokaci mara canzawa**: za mu iya tabbatar da ƙarewa amma ba za mu iya nuna rayuwa ko halayen tsaro da suka shafi lokaci da hanyoyin gefe ba.
- **Tabbatar da FFI**: kira zuwa C yana ɗaukar kwangilar da aka bayyana a matsayin axiom, kuma babu ka'ida da ta rufe fayil mai gudana da ya fito. Akwai hanya mai sauƙi ta haɗa ka'idoji tsakanin harsuna?
- **Rattle don haɓaka kernel**: Rattle ya dace da haɓaka kernel mai aminci amma yana bukatar manufa mai tsayawa da kanta, samfurin kayan aiki da stubs na assembly da ba sa bin yarjejeniyar kira.
- **Ƙarin manufofi**: ta yaya za a tabbatar da library crates a gine-gine da manhajojin gudanarwa daban-daban? A yanzu muna tallafa wa x86-64 Linux ne kawai ba tare da glibc ba.
- **Faɗaɗa tabbatarwa**: a yanzu Rattle yana tabbatar da tafiya guda ɗaya ta userspace na Linux. Ta yaya za a faɗaɗa zuwa ka'idoji game da manyan tsare-tsare da aka rarraba?
- **Karɓa a hankali**: ta yaya za a sauƙaƙa karɓar Rattle a hankali a cikin jadawalin crate na Rust da ake da shi, da daga sauran ecosystems kamar JavaScript, JVM da .NET?
- **Sarrafa toolchain da fakitoci**: Rattle a yanzu yana ɗaukar tsari irin na monorepo da Bazel ke sarrafawa, kuma ba shi da rajistar fakitoci.

## Godiya ga ayyukan baya

Rattle ya ginu a kan shekaru da dama na aikin al'ummar harsunan shirye-shirye. Mun fi bin bashi ga:

- **Rust**: tsarin rubutu na Rattle, tsarin nau'i, MIR da ɗakin karatu na yau da kullum suna bin Rust, kuma borrow checker ɗinmu yana bin Polonius. Ƙirar pinning ɗinmu ta fito ne daga rubuce-rubucen withoutboats, musamman Pinned Places (withoutboats, 2024).
- **RustBelt da magadansa**: ma'anar shirye-shiryenmu ta ginu a kan Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) da mai biye masa (Gäher et al., OOPSLA 2026), da Nola (Matsushita et al., PLDI 2025).
- **Ma'ana**: ma'anar MIR ɗinmu ta dogara ga MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) da VIP (Lepigre et al., POPL 2022).
- **Ƙarewa da rashin kullewa**: muna bin Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) da Ghost Signals (Reinhard et al., CAV 2021).
- **Compile da aka tabbatar**: hujjojin back-end ɗinmu suna bin takardun CompCert (Leroy, CACM 2009) da Concurrent CompCert (Cuellar et al., Princeton TR 2020), da Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Compilers da runtimes**: mun ɗauki hanyar Swift ta generics, ingantawa da yawa na LLVM, ƙirar compiler na Zig mai mayar da hankali ga bayanai da ƙirar mai rabawa na Mimalloc (Leijen et al., APLAS 2019).
- **Ka'idar nau'i**: AnTT yana aiwatar da Cartesian cubical type theory (Angiuli et al., MSCS 2021) tare da manyan nau'o'i na inductive (Cavallo et al., POPL 2019). Ya ginu a kan cooltt, redtt, Agda da cctt da smalltt na András Kovács, kuma ɗakunan karatunsa suna bin Lean da Mathlib.
- **Kwaikwayon processor da ƙwaƙwalwa**: muna aiwatar da ma'anar aiki ta yau da kullum mara tabbaci da ke bayyana processors x86. Ma'anar umarni ta dogara ne ga littattafan Intel da AMD, da haɗawa daga bayanan gwaji da aka lura kamar Stratified Synthesis (Heule et al., PLDI 2016). Muna aiwatar da samfurin ƙwaƙwalwa na x86-TSO (Sewell et al., CACM 2010).

Don cikakkun jerin, duba [ayyuka masu alaƙa na Rattle](../../rattle/RELATED_WORK.md), [nassoshin AnTT](../../antt/docs/sources.md) da [notice](../../NOTICE).

## Na gode

Mun gode, [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) da [Latchkey](https://latchkey.dev), saboda tallafa wa Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Lasisi

Copyright 2026 Anthropic PBC

Sai dai idan `NOTICE` ko lasisin fayil ko kundi ya faɗi akasin haka, lambar tana ƙarƙashin [Apache License 2.0](../../LICENSE). [`NOTICE`](../../NOTICE) yana jera sanarwar aikin wasu.
