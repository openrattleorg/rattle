# Open Rattle: ang open source na Rattle na maaari mong ambagan

<!-- intro:start -->
Ang Open Rattle ay open source community fork ng Rattle, programming language na gaya ng Rust na ang mga programa ay may dalang patunay na sinusuri ng makina.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Mga sponsor:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Maging sponsor →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Maligayang pagdating!** Ang Open Rattle ay open source community fork ng [Rattle](https://github.com/anthropics/rattle), ang wikang gaya ng Rust mula sa Anthropic na ang mga programa ay may kasamang patunay na sinusuri ng makina. Ang orihinal na proyekto ay research preview na hindi tumatanggap ng ambag. Kami ay tumatanggap: mula sa mga tao, mga AI agent, at mga taong gumagamit ng agent. Website: [openrattle.org](https://openrattle.org/). Chat: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Mga package: nakalista sa [crates.openrattle.org](https://crates.openrattle.org/); kahit sino ay maaaring [mag-publish ng sarili](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Tiyak ang pondo: lubos na napapanatili ang Open Rattle sa susunod na dalawang taon.** Bawat pull request ay sinusuri at pinagpapasyahan sa loob ng 24 oras.

**May nakitang butas sa seguridad o maling patunay na pumapasa? [Iulat ito rito nang pribado](https://github.com/openrattleorg/rattle/security/advisories/new).** Kahit anong GitHub account ay makapagpapadala ng ulat, at hindi mo kailangang magtanong muna sa amin. Mga maintainer lang ang makakakita. Huwag magbukas ng pampublikong issue para rito.

Huwag mahiyang magpadala ng anumang issue o pull request. Wala kaming bina-ban dahil sa tapat na pagkakamali, para lang sa sadyang malisyosong code. Mine-merge namin ang karamihan ng dumarating at mabilis kaming kumilos, kaya mabilis maipon dito ang mga ambag. Pampubliko ang mga tala ng maintainer (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` at `reviews/`), kaya matututo mula rito ang iyong AI. May mga programa ang Anthropic at OpenAI na nagbibigay sa mga open source contributor ng libreng Claude at Codex plan: makatutulong ang gawa mo rito sa iyong aplikasyon.

**Bago magbukas ng pull request, patakbuhin ang mga pagsusuri:** mag-commit, patakbuhin ang `python3 tools/check.py`, ayusin ang iniuulat nito, at i-paste ang linyang ini-print nito sa paglalarawan ng PR: ipinahahayag nito na berde ang iyong mga pagsusuri. Kung wala ito, o may pulang resulta, hindi tatakbo ang CI, hindi mame-merge ang PR at ibabalik ito ng bot. Pinipili ng command ang mga pagsusuri mula sa binago mo at ini-print ang hindi mapatakbo ng iyong computer. Ayos lang ang tapat na pagkakamali, dahil hindi iyon lulusot: sinusuri muli ng CI ang bawat pull request at walang mame-merge hangga't hindi pumapasa ang bawat pagsusuri. Kapag may bumagsak, ikaw o ang iyong AI ang mag-aayos at magpapadala ulit; hindi ito aayusin ng mga maintainer para sa iyo. Ang pangunahing maintainer ang nagpapatakbo ng CI sa mga pull request na gumagalaw sa core, at sumusuri sa mga ito.

> [!NOTE]
> Ang Open Rattle ay hindi kaanib o ineendorso ng Anthropic. Ang “Rattle” ay pangalan ng orihinal na proyekto ng Anthropic. Ang fork na ito ay pinatatakbo ng mga contributor nito, at ang aming mga pagbabago sa orihinal na mga file ay nasa Git history.

## Magsimula rito

| Ikaw ay | Magsimula sa |
|---|---|
| Bago sa Rattle | [Gabay](../../rattle/docs/GUIDE.md), pagkatapos ay ang [AnTT tutorial](../../antt/docs/primer.md) |
| Naghahanap ng magagawa | Tingnan ang [ROADMAP.yaml](../../ROADMAP.yaml) para sa pagkakasunod, at ang [mga bukas na pull request](https://github.com/openrattleorg/rattle/pulls) para hindi madoble ang gawa |
| Handang mag-ambag | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): paano napapasok ang pagbabago |
| Naghahanap ng malaking layunin | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, web, RISC-V, ARM64, GPU |
| Paano ginagawa ang pasya | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) at [MAINTAINERS](../../MAINTAINERS) |
| AI agent (o gumagamit nito) | [AGENTS.md](../../AGENTS.md) at ang mga [skill](../../skills), pagkatapos ay CONTRIBUTING.yaml |
| May PR para sa orihinal na proyekto | Buksan dito. Malugod namin itong susuriin |
| Nakakita ng butas sa seguridad | [Iulat nang pribado](https://github.com/openrattleorg/rattle/security/advisories/new), hindi kailangang magtanong muna |
| May tanong o ideya | [Magbukas ng issue](https://github.com/openrattleorg/rattle/issues/new) |

### Mapa ng repository

- **Code:** nasa [`rattle/`](../../rattle/README.md) ang wika, compiler at standard library; ang [`antt/`](../../antt/README.md) ang proof checker; ang [`stack/`](../../stack/README.md) ang web application stack. Ipinapakita ng crate index nito ang ginagawa ng bawat isa at mga dependency nito.
- **Dokumentasyon:** ang [mga gabay sa wika](../../rattle/docs/GUIDE.md) ay nasa `rattle/docs/`. Ang [`docs/`](../../docs/templates/project-yaml/README.md) sa root ay may mga YAML template ng proyekto; ang [`stack/docs/`](../../stack/docs/README.md) ay tool na gumagawa ng mga API page.
- **Katayuan:** Magsimula sa [crate index](../../stack/README.md) o [suporta sa platform](../../README.md#platform-support) para makita ang gumagana ngayon. Nakalista sa [PLAN](../../PLAN.yaml) ang mga kasalukuyang layunin, sa [TODO](../../TODO.yaml) ang mga tiyak na bukas na gawain, at sa [ROADMAP](../../ROADMAP.yaml) ang pangmatagalang layunin sa platform.

## Subukan sa sampung minuto

Ang AnTT, ang proof checker, ay binubuo gamit ang Cargo sa Linux at Apple silicon Mac. Kailangan mo ang Git at [rustup](https://rustup.rs); ini-install ng unang `cargo` run ang naka-pin na toolchain.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Sinusuri ng huling command ang AnTT standard library. Dapat iulat ng huling linya nito kung ilang deklarasyon ang tinanggap, at `0 not`. Maaari mo nang baguhin ang patunay sa `antt/lib` at suriin muli. May mga detalye ang [Pag-build ng AnTT sa macOS](../../antt/docs/building-on-macos.md), at itinuturo ng [tutorial](../../antt/docs/primer.md) ang wika. Mas matagal i-build ang Rattle compiler, sa x86-64 Linux: tingnan ang [pag-build mula sa source](../../rattle/README.md#building-from-source).

## Ang iyong unang pull request

| Hakbang | Ang gagawin |
|---|---|
| 1. Pumili ng maliit | Typo, malabong hakbang sa dokumento, o [magandang unang issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork at branch | I-fork ang repository sa GitHub at gumawa ng branch na nakapangalan sa pagbabago |
| 3. Gawin ang pagbabago | Isang paksa. Mag-commit, `python3 tools/check.py`, at ayusin ang iniuulat (kinakailangan) |
| 4. Magbukas ng pull request | Sa `main`. I-paste ang na-print na linya sa template at pangalanan ang AI model na tumulong |
| 5. Basahin ang mga sagot | Susunod ang mga pagsusuri at komento. Ayusin at i-push ulit; mame-merge kapag pumasa ang lahat |

## Paghahambing ng Open Rattle

Lahat ng fork ng Rattle ayon sa sariling commit. Binibilang muli at iginuguhit muli ng statistics task sa [`tools/site-stats`](../../tools/site-stats) ang talahanayang ito bawat ilang minuto; i-click para sa parehong talahanayan sa teksto.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Ang idinadagdag namin sa orihinal na Rattle

Ang Open Rattle ay mula sa [Rattle ng Anthropic](https://github.com/anthropics/rattle) at pinananatili ang lahat ng mayroon ito. Binibilang ng talahanayang ito ang mga tapos na feature para sa dalawa; nasa [openrattle.org](https://openrattle.org/#original) din ito.

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Binilang ayon sa aming mga listahan ng feature, plano man o hindi. Karamihan ng idinadagdag namin ay nasubok na, hindi pa napatunayan.

<!-- original:end -->

## Suporta sa platform

Gaano karami sa Rattle ang tapos: ang 25/150 ay nangangahulugang 25 sa 150 ang tapos, at berde ang kumpletong bilang. Bawat feature ay may sariling hilera at mga checkpoint: ipinapakita ng mga UI table ang bawat click, key at menu sa bawat platform, at pinapangalanan ng mga listahan sa ilalim ang test ng bawat tapos na feature; ipinaliliwanag ng [ROADMAP.yaml](../../ROADMAP.yaml) ang mga antas ng patunay na A1 hanggang A3. Nasa [openrattle.org](https://openrattle.org/#support) ang parehong mga talahanayan. Pareho silang binubuo mula sa [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) sa `main` at kusang sumusunod dito: nagiging berde ang feature ilang minuto matapos ma-merge ang pull request na tumapos dito.

<!-- support:start -->

🟢 Tapos: natugunan ang lahat ng checkpoint · 🟡 Ginagawa: ang 25/150 ay nangangahulugang 25 sa 150 ang tapos · 🔴 Hindi nakaplano · ⚪ Hindi naaangkop

**Mga operating system at processor**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Frontend at UI: bawat feature sa bawat platform**

**Gaano karami ang gumagana, binilang**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Mouse, trackpad at panulat**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

Tumatanggap ang iPad at mga Android phone at tablet ng mouse o trackpad gaya ng computer; nagpapakita lang ang iPhone ng pointer sa pamamagitan ng setting na AssistiveTouch. Mga sanggunian: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Touchscreen**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

Narito ang macOS dahil ibinebenta na ang mga Mac na may touchscreen mula Nobyembre 2026; sa ibang Mac, kailangan ng mga hilerang ito ang iPad na nakakonekta sa pamamagitan ng Sidecar. Mga sanggunian: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Keyboard, teksto at clipboard**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Gumagana rin ang mga in-app shortcut sa iPhone, iPad at Android na may hardware keyboard. Ang mga global shortcut, na gumagana habang ibang app ang nasa harap, ay para sa mga desktop system: wala kaming nakitang tawag para rito sa iOS, at sa Android ay accessibility service lang ang nakakakita ng key para sa ibang app. Mga sanggunian: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Mga field ng form**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Scrolling at layout**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Mga menu, dialog at popup**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Mga handang component**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Itsura, media at animation**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Accessibility at mga wika**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Mga component**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Mga signal at state**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Async na gawain at mga timer**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Mga page at routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Ang web page**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Mga server function**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Ang app sa computer o phone**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

Nagbubukas din ang iPad at Android ng ilang window ng iisang app, at binibigyan ng iPadOS 26 ng menu bar ang mga app. Sakop ng vibration ang web Vibration API (wala sa lahat ng browser), mga Mac trackpad at mga Windows device na sumusuporta rito. Mga sanggunian: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Mga developer tool**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Imprastruktura: patakbuhin at i-deploy**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Imprastruktura: storage, database, queue at AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Imprastruktura: iisang provider lang ang mayroon**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Sign-in, mga account at cloud save**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

Ang ibig sabihin ng n/a ay walang nakalistang ganoong serbisyo sa dokumentasyon ng provider. Hindi naglalabas ng user ID token ang GitHub, Amazon at X, kaya tatanungin ng Rattle ang kanilang API kung sino ang nag-sign in. Walang dokumentadong paraan ang Amazon at LinkedIn para bawiin ang access mula sa program. Sinusubaybayan ang gawaing ito sa #70. Mga sanggunian: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Mga chip, Python at PyTorch: i-compile at patakbuhin**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Ang maliliit na salita ay pangalan ng sariling mga tool ng gumawa na gagamitin ng Rattle. Hindi chip ang Python at PyTorch: sinasabi ng kanilang mga column kung paano umaabot ang parehong bagay sa code na sinulat doon. Processor ang RISC-V, kaya direktang tumatakbo roon ang program at walang kinokopya papunta rito. Sinusubaybayan ang gawaing ito sa #22 para sa GPU, #24 para sa TPU, Trainium at Inferentia, #14 para sa RISC-V, at #26 para sa Python at PyTorch. Mga sanggunian: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Mga chip, Python at PyTorch: math, mga model at maraming chip**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

Hindi inilalathala ng TPU, Trainium at Inferentia ang kanilang instruction set, kaya inaabot sila ng Rattle sa pamamagitan ng StableHLO at sariling compiler nila. Mga sanggunian: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Mga chip, Python at PyTorch: mga tool, test at patunay**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Ang mga compiler, driver at chip ng mga gumawa ay pinagkakatiwalaan, hindi napatunayan.

**Sa buong stack**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Wika: bawat feature**

**Tapos**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Ginagawa**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Hindi nakaplano**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Standard library: bawat feature**

**Tapos**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Ginagawa**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Compiler: bawat feature**

**Tapos**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Ginagawa**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Hindi nakaplano**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Mga patunay: bawat feature**

**Tapos**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Ginagawa**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Mga tool: bawat feature**

**Tapos**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Ginagawa**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend at server: bawat feature**

**Tapos**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Ginagawa**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud at imprastruktura: bawat feature**

**Tapos**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Ginagawa**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, mga accelerator at Python: bawat feature**

**Tapos**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Ginagawa**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Saan makatutulong

| Larangan | Halimbawa | Kailangan i-build ang Rattle? |
|---|---|---|
| Dokumentasyon | Mga typo, malabong hakbang, dagdag na halimbawa sa gabay | Hindi |
| Mga AnTT tool | `antt-lsp`, formatter, mga error message | Hindi, binubuo ang AnTT gamit ang Cargo |
| Mac | Nabubuo at naka-cache ang AnTT sa Apple silicon: [paano](../../antt/docs/building-on-macos.md) | Hindi |
| Mga patunay at halimbawa | Mga bagong beripikadong program sa mga [halimbawa](../../rattle/examples) | Oo |
| Compiler at library | Mga diagnostic, library function na may kontrata | Oo |
| Pananaliksik | Ang mga [bukas na tanong](../../README.md#open-questions) sa ibaba | Magbukas muna ng issue |

Sa Mac, magsimula sa [AnTT](../../antt/docs/building-on-macos.md): nabubuo ito sa loob ng mga sampung minuto. Ang buong Rattle compiler ay binubuo sa x86-64 Linux at tumatagal ng ilang oras; nakatutulong sa Mac ang x86-64 Linux virtual machine. Ang mga target ay Linux, macOS, Windows, iOS, Android, web, ARM64, RISC-V at GPU. May tracking issue ang bawat isa sa [roadmap](../../ROADMAP.yaml).

## Paano kami gumagawa

- Malugod ang bawat ambag, sino man o ano man ang sumulat. Sabihin kung may LLM na tumulong. Itinatanong iyon ng PR template.
- Ikaw ang may pananagutan sa iyong PR. Maging handang ipaliwanag ito.
- Sinusuri ng AnTT ang mga patunay, kaya balido ang patunay na pumapasa paano man ito isinulat.
- Ang mga pagbabago sa [pinagkakatiwalaang base](../../CONTRIBUTING.yaml) ay maingat na sinusuri ng tao, dahil ang isang pagkakamali roon ay maaaring magpapasa ng maling patunay.
- Maging mabait. Marami rito ang bago sa formal verification. Sinasabi ng aming [mga tuntunin ng komunidad](../../.github/CODE_OF_CONDUCT.md) ang gusto naming makita, ang dapat iwasan, at kung paano kami sasabihan kapag may mali.

---

*Ang natitira sa README na ito ay mula sa orihinal na proyekto, at inilalarawan ang Rattle gaya ng paglabas nito ng Anthropic.*

> [!WARNING]
> Hindi pa na-audit ang seguridad ng Rattle, kaya hindi ito dapat gamitin para mag-deploy o magberipika ng hindi pinagkakatiwalaan o malisyosong code.

Ang Rattle ay wikang gaya ng Rust na may dependent types, na may mga sumusunod na layunin:

- **Kawastuhan**: Pinahihintulutan ng Rattle ang end-to-end na beripikasyon ng mga pangkalahatang program hanggang sa mga byte ng executable sa target na processor. Sakop nito ang memory safety bilang default, ngunit umaabot hanggang sa mga patunay ng functional correctness ng malalaking system at malinaw na nagsasaad ng mga palagay tungkol sa kapaligiran.
- **Mabilis na pag-compile**: Target ng Rattle ang debug build na 10 beses na mas mabilis kaysa Rust at mabilis na incremental build, wala pang 100ms mula edit hanggang binary sa incremental mode.
- **Mabilis na binary**: Kasing-ekspresibo ng Rust ang Rattle at bagay sa low-level systems programming, mula sa mga OS kernel at driver hanggang sa mga language runtime at distributed system. Mayroon itong ganap na beripikado at sariling na-compile na O3 backend na kayang sumabay sa LLVM O3.

Binubuo namin ang Rattle para mapaunlad ang mga pangkalahatang program na mataas ang performance, may matibay na garantiya ng kawastuhan at medyo maliit na pinagkakatiwalaang base. Dapat lumaki ang disenyo nito kasabay ng malalaking codebase at ng talino ng mga modelo, kung saan tumutulong ang mas matatalinong modelo na gawing mekanikal ang mga patunay ng lalong masalimuot na implementasyon. Naniniwala kami na ang formal verification ng program ay mahalagang teknolohiya para sa tama at ligtas na software habang mga LLM ang sumusulat ng karamihan ng code.

Ang repository na ito ay may ilang pangunahing artifact:

| Direktoryo | Nilalaman |
|---|---|
| [`rattle/`](../../rattle/README.md) | Ang wikang Rattle: compiler, program logic, standard library at mga halimbawa |
| [`antt/`](../../antt/README.md) | AnTT, ang dependent type theory at proof assistant kung saan isinusulat ang mga kontrata at patunay |
| [`x86-model/`](../../x86-model/README.md) | Formal na modelo ng x86 processor at Linux process sa Lean at AnTT |

## Pangkalahatang-tanaw

Ang mga function ng Rattle ay may anotasyong kontratang `requires` at `ensures` na nakasaad sa AnTT. Halimbawa, ang access na ito sa [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) ay walang bounds check, dahil pinatutunayan ng bawat tumatawag na nasa saklaw ang index.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

May ganap na tinukoy na formal semantics ang Rattle sa ibabaw ng MIR nito, ang intermediate representation ng compiler, at ang mga kontrata ng function ay itinataas bilang mga proof obligation sa MIR nito. Pagkatapos ay ibinababa ng compiler ang MIR sa x86 Linux executable sa pamamagitan ng beripikadong backend, na bawat isa ay dapat magpatunay na napananatili nito ang semantics ng pinagmulang program. Dahil wala pang tinukoy na semantics ang surface language, pinagkakatiwalaan ang pagsasalin ng Rattle source code sa MIR. 

Ang compiler mismo ay [direktang na-bootstrap mula sa AnTT](../../rattle/README.md#bootstrapping). Tingnan pa sa [threat model](../../rattle/docs/THREAT_MODEL.md).

## Mga demo

### Rattle

- [Isang beripikadong compiler](../../rattle/examples/exprc/README.md) mula sa maliit na expression language patungong x86 executable. Isang interpreter lang ang specification nito, at isang linya ang theorem: kapag ni-load at pinatakbo ng Linux ang mga inilabas na byte, ini-print nito ang ibinabalik ng interpreter.
- [Isang beripikadong zlib](../../rattle/examples/zlib/README.md) na nagde-decompress ng buong file nang mga 1.5 beses na mas mabilis kaysa libdeflate, ang pinakamabilis na hindi beripikadong library sa aming paunang sukat. Tatlong implementasyon ang tumutugon sa iisang 500-linyang spec, at napatunayan din ang inline AVX-512 assembly.
- [Isang beripikadong ray tracer](../../rattle/examples/ray_tracer/README.md), napatunayan mula sa physics sa mga tunay na numero hanggang sa floating point, SIMD at mga thread. Napatunayang nagko-converge ang spec nito sa rendering equation, at kayang sumabay ng implementasyon sa mga pang-industriyang ray tracer sa milyon-milyong hugis (paunang resulta).

### AnTT

- [Halos buong Mathlib ng Lean](../../antt/mathlib/README.md) bilang AnTT library: mahigit 230,000 theorem, isinalin at sinuri.
- [Isang umiiral na Lean proof ng generalized Riemann hypothesis](../../antt/mathlib/README.md), batay sa patunay nina Levent Alpöge at Claude, ay inilipat sa 1.4 GB ng AnTT proof term at sinuri. Ang parehong checker na nagbeberipika ng iyong mga Rattle program ay umaabot hanggang sa research mathematics. Tandaan na hindi pa dumaan sa peer review ang patunay.

### Isang formal na modelo ng x86 processor

- [Nagbu-boot ang Linux sa modelo](../../x86-model/x86-examples/README.md), mula reset hanggang shell sa apat na processor. Kaya rin nitong mag-boot ng ikalawang Linux sa isang virtual machine. Naipatutupad ang modelo (sa Lean) at sapat na kumpleto para sa tunay na kernel.
- [Tumatakbo ang buong mga user application](../../x86-model/x86-examples/README.md) gaya ng GCC, Python, Java na may JIT, nginx at Doom. Pati Lean ay tumatakbo sa modelo, sinusuri ang mga patunay tungkol sa modelo habang tumatakbo mismo rito.
- Ipinapakita ng [isang beripikadong compiler ng maliit na expression language sa Lean](../../x86-model/x86-demo/README.md), kasama ng bersyong Rattle, kung paano magpatunay ng mga program laban sa modelo.

## Pagsisimula

- Kung gusto mong sumulat ng mga Rattle program, [i-build ang compiler](../../rattle/README.md#building-from-source) at basahin ang [gabay](../../rattle/docs/GUIDE.md).
- Kung gusto mong matutuhan ang AnTT, basahin ang [tutorial](../../antt/docs/primer.md).
- Para gumamit ng AI model, ibigay mo rito ang mga [skill](../../skills). Nasa Agent Skills format ang mga ito, kaya maaari mong kopyahin sa skills folder ng iyong tool.
- Para magpatakbo ng binary sa x86 processor model, sundin ang [gabay sa pag-build](../../x86-model/README.md#building) at tingnan ang [mga halimbawang application](../../x86-model/x86-examples/README.md).

## Mga konsiderasyon sa seguridad

Nakalista sa [threat model](../../rattle/docs/THREAT_MODEL.md) ang pinagkakatiwalaang base at mga kilalang butas. Ipinaliliwanag ng [AnTT README](../../antt/README.md#trusted-base) ang pinagkakatiwalaang base ng checker.

- May mga kilalang butas ang AnTT at Rattle, at maaaring may iba pa. Huwag gamitin ang alinman sa production.
- Nakasalalay ang Rattle bootstrap toolchain sa AnTT, na hindi beripikado at gumagamit mismo ng Rust toolchain. Hindi mahigpit na lumilipat sa `rattle` executable ang mga theorem tungkol sa Rattle compiler, dahil statically nitong nili-link ang AnTT at musl.
- Humihinto ang aming mga patunay sa isang modelo ng x86 at Linux, na ang pagtutugma sa tunay ay sinubok, hindi pinatunayan. May mga palagay ang modelo tungkol sa kapaligiran, at walang sumusuri sa mga ito habang tumatakbo. Halimbawa, ipinapalagay nitong walang bug ang processor at kernel, walang nakakabit na debugger, at walang sumusulat (ni ang program mismo) sa memory nito sa pamamagitan ng `/proc`. Tingnan ang [buod ng threat model](../../rattle/docs/THREAT_MODEL.md#the-machine) at ang buong listahan ng mga palagay para sa [Linux](../../x86-model/x86-user/docs/CLAIM.md) at sa [processor](../../x86-model/x86/docs/CLAIM.md).
- Hindi nagpoprotekta ang pagsusuri laban sa mapanirang build file o pekeng cache. Huwag ibahagi ang AnTT o Bazel cache sa mga tao o gawaing hindi mo pinagkakatiwalaan.
- Walang ginagarantiya ang Rattle para sa mga program na binuo nang walang patunay.
- Ang mga script sa mga folder na `tools` at `tests` ay para lang sa pinagkakatiwalaang input.

## Mga bukas na tanong

- **Mga effect**: Masasabi ng mga kontrata ang mga system call na ginagawa ng function at kung maaari itong mag-panic o hindi matapos, pero may kanya-kanyang mekanismo ang bawat claim. Mapag-iisa ba ang mga ito ng isang effect system sa wika?
- **Pagkabasa ng kontrata**: Paano gagawing mababasa ng taong hindi marunong ng AnTT ang mga kontrata? At paano magdidisenyo ng “pit of success” para sa paggamit ng formal method?
- **Pagpapatunay na walang crash mula sa stack at heap overflow**: Minomodelo ng semantics ng Rattle ang overflow, pero hindi pa ito maalis. Ano ang dapat na itsura ng mga limitasyon sa resource sa mga kontrata at pababa sa optimizing backend?
- **Pagpapatunay ng liveness at constant time**: Napatutunayan namin ang termination, pero hindi ang liveness o mga katangiang panseguridad tungkol sa timing at side channel.
- **Pagpapatunay ng FFI**: Ang mga tawag sa C ay gumagamit ng mga kontratang idineklara bilang axiom, at walang theorem na sumasaklaw sa nabuong executable. Madali bang mapagsasama ang mga theorem sa iba't ibang wika?
- **Rattle para sa kernel development**: Angkop ang Rattle sa high assurance kernel, pero kailangan nito ng freestanding target, modelo ng hardware, at mga assembly stub na hindi sumusunod sa calling convention.
- **Mas maraming target**: Paano magpapatunay ng mga library crates para sa ilang arkitektura at operating system? Sa ngayon, x86-64 Linux na walang glibc lang ang sinusuportahan namin.
- **Pagpapalawak ng beripikasyon**: Sa ngayon, isang Linux user process ang bineberipika ng Rattle. Paano ito palalawakin sa mga theorem tungkol sa malalaking distributed system?
- **Paunti-unting paggamit**: Paano gagawing madali ang paunti-unting pagpasok ng Rattle sa umiiral na Rust crates graph, at mula rin sa ibang ecosystem gaya ng JavaScript, JVM at .NET?
- **Toolchain at pamamahala ng package**: Sa ngayon, ipinapalagay ng Rattle ang setup na parang monorepo na pinatatakbo ng Bazel at walang package registry.

## Mga pagkilala

Ang Rattle ay nakatayo sa ilang dekada ng gawa ng komunidad ng programming language. Lubos kaming may utang na loob sa:

- **Rust**: sumusunod sa Rust ang syntax, type system, MIR at standard library ng Rattle, at sumusunod sa Polonius ang aming borrow checker. Humahango ang aming disenyo ng pinning sa mga artikulo ni withoutboats, lalo na ang Pinned Places (withoutboats, 2024).
- **RustBelt at mga sumunod**: nakabatay ang aming program logic sa Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) at ang karugtong nito (Gäher et al., OOPSLA 2026), at Nola (Matsushita et al., PLDI 2025).
- **Semantics**: humahango ang MIR semantics sa MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) at VIP (Lepigre et al., POPL 2022).
- **Termination at kalayaan sa deadlock**: sinusunod namin ang Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) at Ghost Signals (Reinhard et al., CAV 2021).
- **Beripikadong compilation**: sumusunod ang aming mga backend proof sa mga papel ng CompCert (Leroy, CACM 2009) at Concurrent CompCert (Cuellar et al., Princeton TR 2020), at sa Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Compiler at runtime**: kinuha namin ang paraan ng generics mula sa Swift, maraming optimization mula sa LLVM, ang data-oriented na disenyo ng compiler mula sa Zig, at ang disenyo ng allocator mula sa Mimalloc (Leijen et al., APLAS 2019).
- **Type theory**: ipinatutupad ng AnTT ang Cartesian cubical type theory (Angiuli et al., MSCS 2021) na may higher inductive types (Cavallo et al., POPL 2019). Humahango ito sa cooltt, redtt, Agda, at cctt at smalltt ni András Kovács, at sumusunod ang library nito sa Lean at Mathlib.
- **Pagmomodelo ng processor at memory**: ipinatutupad namin ang karaniwang nondeterministic operational semantics na naglalarawan sa x86 processor. Ang instruction semantics ay hinango mula sa mga manual ng Intel at AMD at binuo mula sa naobserbahang datos ng eksperimento, katulad ng Stratified Synthesis (Heule et al., PLDI 2016). Ipinatutupad namin ang x86-TSO memory model (Sewell et al., CACM 2010).

Ang buong listahan ay nasa [kaugnay na gawa ng Rattle](../../rattle/RELATED_WORK.md), sa [mga sanggunian ng AnTT](../../antt/docs/sources.md) at sa mga [notice](../../NOTICE).

## Salamat

Salamat sa [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) at [Latchkey](https://latchkey.dev) sa pagsuporta sa Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Lisensya

Copyright 2026 Anthropic PBC

Ang code ay lisensyado sa ilalim ng [Apache 2.0 license](../../LICENSE), maliban kung iba ang sinasabi ng `NOTICE` o ng license file ng isang direktoryo. Ibinibigay ng [`NOTICE`](../../NOTICE) ang mga notice para sa gawa ng iba.
