# Open Rattle: usa nga open source nga Rattle nga mahimo mo ambagan

<!-- intro:start -->
An Open Rattle amo an open source nga fork han komunidad han Rattle, an yinaknan han pagprograma nga sugad hin Rust nga an mga programa may dara nga mga pamatuod nga ginsusi han makina.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Mga sponsor:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Magin sponsor →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Maupay nga pag-abot!** An Open Rattle amo an open source nga fork han komunidad han [Rattle](https://github.com/anthropics/rattle), an yinaknan han Anthropic nga sugad hin Rust nga an mga programa may dara nga mga pamatuod nga ginsusi han makina. An orihinal nga proyekto usa nga research preview nga diri nakarawat hin mga kontribusyon. Dinhi ginkakarawat namon hira: tikang ha mga tawo, ha mga ahente han AI, ngan ha mga tawo nga nagtatrabaho upod an mga ahente. Site: [openrattle.org](https://openrattle.org/). Chat: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Mga pakete: nakalista ha [crates.openrattle.org](https://crates.openrattle.org/), ngan bisan hin-o mahimo [mag-publish hin usa](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Segurado an pundo: an Open Rattle bug-os nga magpapadayon para ha masunod nga duha ka tuig.** Kada pull request ginrerepaso ngan gindedesisyonan ha sulod hin 24 ka oras.

**Nakabiling ka hin buho ha seguridad, o buwa nga pamatuod nga nakakapasar? [I-report ini hin pribado dinhi](https://github.com/openrattleorg/rattle/security/advisories/new).** Bisan ano nga GitHub account mahimo magpadara hin usa, ngan diri mo kinahanglan magpakiana anay. An mga maintainer la an makakakita hini. Alayon ayaw pag-abri hin publiko nga issue para hini.

Ipadara an bisan ano nga problema o pull request nga waray kahadlok. Diri gud kami nagbablock hin bisan hin-o tungod hin matadong nga sayop, tungod la hin tinuyo nga maraot nga code. Gin-uurosa namon an kadam-an han naabot ngan madagmit kami, salit madagmit natitirok an mga kontribusyon dinhi. An mga rekord han mga maintainer (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` ngan `reviews/`) dayag ha publiko, basi an imo AI makaaram tikang hito. An Anthropic ngan OpenAI may mga programa nga nahatag ha mga open source kontributor hin libre nga subskripsyon han Claude ngan Codex: an imo trabaho dinhi mahimo makabulig ha imo aplikasyon.

**Padalagana an mga pagsusi san-o mag-abri hin pull request:** pag-commit, padalagana an `python3 tools/check.py`, ayada an iya igreport, ngan i-paste an linya nga iya igpipinta ha deskripsyon han PR: nagpapamatuod ito nga berde an imo mga pagsusi. Kon waray ini, o may daan nga resulta, waray CI nga nadalagan, diri maurosa an PR ngan igbabalik ito han bot ha imo. An komando nagpipili han mga pagsusi para ha imo pagbag-o ngan naglilista han diri napadalagan han imo makina. An matadong nga mga sayop diri problema kay diri hira makakapasar: an CI nagsususi utro han kada pull request, ngan waray igsasagol tubtob nga an ngatanan nakapasar. Kon may napakyas, ikaw o an imo AI an mag-aayad ngan mag-push utro; diri ito aayadon han mga maintainer para ha imo. An dagko nga pull request ginkikita han mga panguna nga maintainer libot han CI.

> [!NOTE]
> An Open Rattle diri konektado ha Anthropic ngan diri gin-uyon hira. An "Rattle" amo an ngaran han orihinal nga proyekto han Anthropic. Ini nga fork naghuhupot han iya kalugaringon nga mga kontributor, ngan an amon mga pagbag-o ha orihinal nga mga file nakarekord ha kasaysayan han Git.

## Tikang dinhi

| Ikaw | Kadto ha |
|---|---|
| Bag-o ha Rattle | [An giya](../../rattle/docs/GUIDE.md), katapos [an AnTT tutorial](../../antt/docs/primer.md) |
| Nangingita hin trabaho | [ROADMAP.yaml](../../ROADMAP.yaml) para ha pagkasunod, [abrido nga pull request](https://github.com/openrattleorg/rattle/pulls) basi diri magdoble |
| Andam mag-ambag | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): kon paonan-o nasulod an mga pagbag-o |
| Nangingita hin dagko nga katuyoan | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, web, RISC-V, ARM64, mga GPU |
| Kon paonan-o ginhihimo an mga desisyon | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) ngan [MAINTAINERS](../../MAINTAINERS) |
| Ahente han AI (o nagpapadara hin usa) | [AGENTS.md](../../AGENTS.md) ngan [skills](../../skills), katapos CONTRIBUTING.yaml |
| May PR ka ha orihinal nga proyekto | Abrihi ito dinhi. Karuyag namon ito kitaon |
| Nakabiling hin buho | [I-report hin pribado](https://github.com/openrattleorg/rattle/security/advisories/new), ayaw anay pagpakiana |
| May pakiana o ideya | [Abrihi an issue](https://github.com/openrattleorg/rattle/issues/new) |

### Mapa han repository

- **Code:** an yinaknan, compiler ngan panguna nga mga librarya aada ha [`rattle/`](../../rattle/README.md); an nagsususi han pamatuod ha [`antt/`](../../antt/README.md); an web app nga stack ha [`stack/`](../../stack/README.md). An iya crate index nagpapakita han ginbubuhat han kada crate ngan han iya ginsasarigan.
- **Mga dokumento:** an [giya ha yinaknan](../../rattle/docs/GUIDE.md) aada ha `rattle/docs/`. An [`docs/`](../../docs/templates/project-yaml/README.md) ha gamot may mga porma nga YAML han proyekto; an [`stack/docs/`](../../stack/docs/README.md) amo an galamiton nga naghihimo han mga panid han API.
- **Kahimtang:** basi makita kon ano an nadalagan yana, tikang ha [crate index](../../stack/README.md) o ha [suporta ha plataporma](../../README.md#platform-support). An [PLAN](../../PLAN.yaml) amo an yana nga mga katuyoan, an [TODO](../../TODO.yaml) an konkreto nga abrido nga trabaho, ngan an [ROADMAP](../../ROADMAP.yaml) naglilista han maiha nga mga katuyoan ha plataporma.

## Sariha ha napulo ka minuto

An AnTT nga nagsususi han pamatuod nahihimo upod an Cargo ha Linux ngan ha Mac nga may Apple silicon. Kinahanglan mo an Git ngan [rustup](https://rustup.rs); an siyahan nga `cargo` nag-iinstall han pinned nga toolchain.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

An urhi nga komando nagsususi han panguna nga librarya han AnTT. An urhi nga linya hito sadang magreport han ihap han mga nakarawat nga deklarasyon ngan `0 not`. Yana bag-oha an pamatuod ha `antt/lib` ngan susiha utro. Dugang pa ha [paghimo han AnTT ha macOS](../../antt/docs/building-on-macos.md), ngan an [tutorial](../../antt/docs/primer.md) nagtututdo han yinaknan. An paghimo han Rattle compiler mas maiha, ha x86-64 Linux: kitaa an [paghimo tikang ha source](../../rattle/README.md#building-from-source).

## An imo siyahan nga pull request

| Lakang | Ano an buhaton |
|---|---|
| 1. Pili hin gutiay | Sayop ha pagsurat, sayop nga lakang ha docs, o [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork ngan branch | I-fork ini nga repository ha GitHub ngan himo hin branch nga nginaranan ha pagbag-o |
| 3. Himoa an pagbag-o | Usa nga topiko. Commit, padalagana an `python3 tools/check.py` ngan ayada (kinahanglanon) |
| 4. Abri hin pull request | Ngadto ha `main`. I-paste an linya ngan ngaranan an modelo kon nagbulig an AI |
| 5. Basaha an baton | Nadalagan an mga pagsusi ngan repaso. Ayada ngan i-push; naurosa kon napasar an ngatanan |

## Paonan-o ginkukumpara an Open Rattle

An ngatanan nga fork han Rattle, ginpasunod sumala ha ira kalugaringon nga mga commit. An stats nga job ha [`tools/site-stats`](../../tools/site-stats) nag-iihap ngan nagdodrowing utro hini nga talaan kada pira ka minuto; i-klik basi makita ini sugad nga teksto.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## An amon gindudugang ha orihinal nga Rattle

An Open Rattle nagtikang ha [Rattle han Anthropic](https://github.com/anthropics/rattle) ngan ginhuhuptan an ngatanan nga aada hito. An talaan nag-iihap han mga natapos nga feature han duha; aada liwat ini ha [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Gin-ihap kontra ha amon kalugaringon nga listahan hin mga feature, planado man o diri. An kadam-an han amon mga integrasyon nasari na, diri pa napamatud-an.

<!-- original:end -->

## Suporta ha plataporma

Pira na han Rattle an natapos, gin-ihap: an 25/150 nagpapasabot nga 25 han 150, berde para ha ngatanan. An kada feature may kalugaringon nga linya ngan mga checkpoint: an mga UI nga talaan nagpapakita han kada gesture, button ngan menu ha kada plataporma, ngan an listahan ha ilarom nagngangaran han test han kada natapos nga feature; an [ROADMAP.yaml](../../ROADMAP.yaml) nagsasaysay han mga lebel han pamatuod A1 tubtob A3. An pareho nga mga talaan aada ha [openrattle.org](https://openrattle.org/#support). An duha ginhimo tikang ha [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) han `main` ngan nasunod nga kalugaringon: an pull request nga nagtatapos hin feature naghihimo hito nga berde pira ka minuto katapos ito sumulod.

<!-- support:start -->

🟢 natapos: ngatanan nga punto natuman · 🟡 maabot: an 25/150 nagpapasabot nga 25 han 150 an natuman · 🔴 diri planado · ⚪ diri angay

**Mga operating system ngan processor**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Frontend ngan UI: kada feature ha kada plataporma**

**Pira nga trabaho, gin-ihap**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Mouse, trackpad ngan stylus**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

An mga iPad ngan Android nga telepono ngan tablet nakarawat hin mouse o trackpad sugad hin kompyuter; an iPhone nagpapakita hin pointer la upod an AssistiveTouch nga setting. Mga tinikangan: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input ha dagko nga screen](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Touch screen**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

Aada dinhi an macOS kay usa nga Mac nga may touch screen an ginbaligya han Nobyembre 2026; ha iba nga Mac ini nga mga linya kinahanglan hin iPad pinaagi han Sidecar. Mga tinikangan: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Keyboard, teksto ngan clipboard**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

An mga shortcut ha sulod hin app nadalagan liwat ha iPhone, iPad ngan Android nga may pisikal nga keyboard. An global nga mga shortcut, nga nadalagan samtang iba nga app an aada ha atubangan, desktop nga feature: waray kami nakabiling nga iOS nga tawag para hito, ngan ha Android an accessibility service la an nakakakita han mga key han iba nga app. Mga tinikangan: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, mga keyboard shortcut](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Mga field han porma**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Pag-scroll ngan pagkahan-ay**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Mga menu, dialog ngan popup**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Andam nga mga component**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Hitsura, media ngan paggios**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Accessibility ngan mga yinaknan**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Mga component**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Mga signal ngan state**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Async nga trabaho ngan mga timer**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Mga panid ngan routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Website**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Serbisyo ha server**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**App ha desktop o telepono**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

An mga iPad ngan Android nagbubukas liwat hin pira nga window han usa nga app, ngan an iPadOS 26 may menu bar para ha mga app. An vibration nagsasakop han Vibration API han web (diri ngatanan nga browser), han trackpad han Mac ngan han Windows nga hardware nga mayda hito. Mga tinikangan: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Mga galamiton han developer**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Imprastraktura: pagpadalagan ngan pag-deploy**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Imprastraktura: storage, database, queue ngan AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Imprastraktura: usa la nga provider an nahatag**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Pag-sign in, mga account ngan cloud storage**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

An n/a nagpapasabot nga waray sugad nga serbisyo nga makikita ha kalugaringon nga dokumentasyon han provider. An GitHub, Amazon ngan X diri nahatag hin identity token, salit an Rattle nagpapakiana ha ira API kon hin-o an nag-sign in. An Amazon ngan LinkedIn waray gin-dokumento nga paagi basi an app makabawi han iya pag-sign in. Ginsusubay an trabaho ha #70. Mga tinikangan: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Mga chip, Python ngan PyTorch: pag-compile ngan pagpadalagan**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

An haklit nga mga punto nagngangaran han mga galamiton han vendor nga sadang gamiton han Rattle. An Python ngan PyTorch diri chip: an ira mga kolum nasiring kon paonan-o an usa nga butang nakakaabot ha code nga ginsurat para ha ira. An RISC-V usa nga processor, salit an programa diretso nga nadalagan didto ngan waray gin-kokopya. Ginsusubay an trabaho ha #22 para ha mga GPU, #24 para ha TPU, Trainium ngan Inferentia, #14 para ha RISC-V ngan #26 para ha Python ngan PyTorch. Mga tinikangan: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Mga chip, Python ngan PyTorch: compute, module ngan damo nga chip**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

An TPU, Trainium ngan Inferentia diri nag-pupublish hin instruction set, salit naaabot hira han Rattle pinaagi han StableHLO ngan han ira kalugaringon nga compiler. Mga tinikangan: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch ha Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Mga chip, Python ngan PyTorch: galamiton, test ngan pamatuod**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

An mga compiler, driver ngan chip han mga vendor gin-tatapuran, diri napamatud-an.

**Ha bug-os nga stack**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Yinaknan: kada feature**

**Natapos**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Maabot**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Diri planado**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Panguna nga librarya: kada feature**

**Natapos**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Maabot**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Compiler: kada feature**

**Natapos**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Maabot**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Diri planado**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Mga pamatuod: kada feature**

**Natapos**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Maabot**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Mga galamiton: kada feature**

**Natapos**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Maabot**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend ngan server: kada feature**

**Natapos**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Maabot**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud ngan imprastraktura: kada feature**

**Natapos**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Maabot**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**Mga GPU, accelerator ngan Python: kada feature**

**Natapos**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Maabot**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Maupay nga lugar basi makabulig

| Bahin | Mga pananglitan | Kinahanglan himoon an Rattle? |
|---|---|---|
| Mga dokumento | Sayop ha pagsurat, sayop nga lakang, dugang nga pananglitan | diri |
| Mga galamiton han AnTT | `antt-lsp`, formatter, mga mensahe han sayop | diri, nahihimo an AnTT upod an Cargo |
| Mac | Himoa ngan i-cache an AnTT ha Apple silicon: [paonan-o](../../antt/docs/building-on-macos.md) | diri |
| Mga pamatuod ngan pananglitan | Bag-o nga ginsusi nga mga programa ha [mga pananglitan](../../rattle/examples) | oo |
| Compiler ngan mga librarya | Diagnostics, mga function han librarya nga may kontrata | oo |
| Research | An [abrido nga mga pakiana](../../README.md#open-questions) ha ubos | abrihi anay an issue |

Ha Mac tikang ha [AnTT](../../antt/docs/building-on-macos.md): nahihimo ini ha ubos hin napulo ka minuto. An bug-os nga Rattle compiler nahihimo ha x86-64 Linux ngan naiha hin mga oras; ha Mac an x86-64 Linux nadalagan ha virtual machine. An mga katuyoan amo an Linux, macOS, Windows, iOS, Android, web, ARM64, RISC-V ngan mga GPU. An kada usa may tracking issue ha [roadmap](../../ROADMAP.yaml).

## Paonan-o kami nagtatrabaho

- Ginkakarawat an ngatanan nga kontributor, bisan hin-o hira o ano an nagsusurat. Isumat kon nagbulig an LLM. Nagpapakiana an porma han PR.
- Ikaw an may baratunon ha imo PR. Pag-andam ha pagsaysay hito.
- Ginsususi han AnTT an mga pamatuod, salit an pamatuod nga nakapasar husto, bisan paonan-o ito ginsurat.
- An mga pagbag-o ha [gin-tatapuran nga sarang](../../CONTRIBUTING.yaml) nakukuha hin mabinantayon nga repaso han tawo, kay an sayop didto mahimo magpalusot hin buwa nga pamatuod.
- Pagin maboot. Damo nga tawo dinhi an bag-o ha pormal nga beripikasyon. An [mga sumbanan han komunidad](../../.github/CODE_OF_CONDUCT.md) nasiring han amon ginlalaoman, han diri, ngan kon paonan-o mag-report kon may nasayop.

---

*An nahibibilin hini nga README tikang ha orihinal nga proyekto ngan naghuhulagway han Rattle sugad han pag-publish hito han Anthropic.*

> [!WARNING]
> An Rattle waray pa ma-audit para ha seguridad ngan diri sadang gamiton para ha deployment o ha pag-analisa hin diri matatapuran o maraot nga code.

An Rattle usa nga yinaknan nga sugad hin Rust nga may dependent types, nga may masunod nga mga katuyoan:

- **Pagkahusto**: Ginpapahinabo han Rattle an pagberipikar hin kasagaran nga mga programa tikang tumoy ngadto ha tumoy, tubtob ha mga byte han executable para ha target nga processor. Nalalakip hini an kaluwasan han memorya pinaagi hin mga invariant, pero nahaluag ngadto ha mga pamatuod han functional nga pagkahusto han dagko nga programa, nga dayag nga nagsusumat han mga pangagpas ha palibot.
- **Madagmit nga pag-compile**: An katuyoan han Rattle amo an pagkaada hin debug nga mga build nga 10 ka beses nga mas madagmit kay ha Rust ngan madagmit nga incremental nga mga build, nga may ubos hin 100ms tikang edit ngadto ha binary ha incremental nga mode.
- **Madagmit nga mga binary**: An Rattle makakasiring hin lohika sugad hin Rust ngan angay ha ubos nga lebel nga pagprograma han sistema, tikang ha mga kernel ngan driver han operating system ngadto ha mga runtime han yinaknan ngan distributed nga sistema. May kalugaringon ini nga O3 back end, bug-os nga gin-beripikar, nga nakikigkompetensya ha O3 han LLVM.

Ginhimo an Rattle basi maghimo hin praktikal nga kasagaran nga mga sistema nga may makusog nga garantiya han pagkahusto ngan gutiay nga sarang han gin-tatapuran nga code. Gindisenyo an Rattle basi mag-scale ngadto ha dagko nga codebase ngan ha natubo nga kapasidad han mga modelo, diin an maaram nga mga modelo mahimo magbulig pamatud-an hin awtomatiko an komplikado nga mga implementasyon. Natoo kami nga, kon an mga LLM an nagsusurat han kadam-an han code, an pormal nga beripikasyon han programa usa nga panguna nga teknolohiya basi maghimo hin husto ngan segurado nga mga sistema.

Ini nga repository may pira nga panguna nga component:

| Direktoryo | Sulod |
|---|---|
| [`rattle/`](../../rattle/README.md) | An yinaknan nga Rattle: compiler, lohika han programa, librarya, pananglitan |
| [`antt/`](../../antt/README.md) | AnTT, lohika nga may dependent types ngan katabang ha espesipikasyon ngan pamatuod |
| [`x86-model/`](../../x86-model/README.md) | Pormal nga mga modelo han x86 processor ngan Linux interface ha Lean ngan AnTT |

## Kabug-osan nga paglantaw

An mga function han Rattle ginmamarkahan hin `requires` ngan `ensures` nga mga kontrata nga ginsiring ha AnTT. Pananglitan, ini nga access nga function han [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) waray ginbubuhat nga bounds check, kay an kada nagtatawag nagpapamatuod nga an index aada ha sulod.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

An MIR han Rattle, an butnga nga representasyon han compiler, may bug-os nga gin-define nga pormal nga semantika, ngan an mga espesipikasyon han function ginsasaka ngadto ha mga obligasyon han pamatuod ha MIR. Katapos igpapanaog han compiler an MIR upod an gin-beripikar nga back end ngadto ha Linux x86 nga binary, nga sadang mapamatud-an nga naghuhupot han semantika han kada source nga programa. Tungod kay an surface nga yinaknan waray pa gin-define nga semantika, gin-tatapuran an front end ha pag-compile han Rattle source ngadto ha MIR.

An compiler mismo [diretso nga gin-bootstrap tikang ha AnTT](../../rattle/README.md#bootstrapping). Dugang pa ha amon [threat model](../../rattle/docs/THREAT_MODEL.md).

## Mga demonstrasyon

### Rattle

- [Usa nga gin-beripikar nga compiler](../../rattle/examples/exprc/README.md) tikang ha gutiay nga yinaknan han ekspresyon ngadto ha x86 nga executable. An iya espesipikasyon usa nga simple nga interpreter, ngan an iya teorema usa ka linya: kon ig-load ngan padalaganon han Linux an ginpagawas nga mga byte, igpipinta nira an igbabalik han interpreter.
- [Usa nga gin-beripikar nga zlib](../../rattle/examples/zlib/README.md) nga nagdedecompress hin bug-os nga mga file hin mga 1.5 ka beses nga mas madagmit kay ha libdeflate, an pinakamadagmit nga diri gin-beripikar nga librarya ha amon siyahan nga benchmark. Tulo nga implementasyon an nakakatuman han pareho nga 500 ka linya nga espesipikasyon, ngan bisan an inline AVX-512 assembly napamatud-an.
- [Usa nga gin-beripikar nga ray tracer](../../rattle/examples/ray_tracer/README.md): napamatud-an tikang ha pisika ha tinuod nga mga numero tubtob ha mga sayop han floating point, SIMD ngan thread. An iya espesipikasyon nagkokonberhe ha probabilidad ngadto ha rendering equation, ngan an iya implementasyon nakikigkompetensya ha industriyal nga mga ray tracer ha mga eksena nga may usa ka milyon nga porma (siyahan nga resulta).

### AnTT

- [Haros ngatanan han Mathlib han Lean](../../antt/mathlib/README.md) sugad nga AnTT nga librarya: sobra 230,000 nga teorema an gin-hubad ngan gin-susi.
- [Usa nga aada na nga Lean nga pamatuod han ginhaluag nga Riemann Hypothesis](../../antt/mathlib/README.md), nakabase ha pamatuod ni Levent Alpöge, gin-pormal upod an Claude, gin-hubad ngadto ha 1.4 GB nga AnTT nga proof term ngan gin-susi. An pareho nga checker nga nagsususi han imo mga Rattle nga programa naabot tubtob ha research nga matematika. Hinumdumi nga ini nga pamatuod waray pa umagi hin peer review.

### Pormal nga modelo han x86 processor

- [Nagboboot an Linux ha sulod han modelo](../../x86-model/x86-examples/README.md), ha upat nga processor, tikang ha reset ngadto ha shell. Makakaboot liwat ini hin ikaduha nga Linux ha virtual machine. An modelo napapadalagan (ha Lean) ngan kumpleto basi magpadalagan hin tinuod nga kernel.
- [Bug-os nga mga userspace nga programa](../../x86-model/x86-examples/README.md) sugad han GCC, Python, Java nga may JIT, nginx ngan Doom nadalagan. Bisan an Lean nadalagan ha sulod han modelo ngan nagsususi hin mga pamatuod mahitungod han modelo mismo.
- An katumbas ha Lean han demonstrasyon han Rattle, [usa nga gin-beripikar nga compiler hin gutiay nga yinaknan han ekspresyon ha Lean](../../x86-model/x86-demo/README.md), nagpapakita kon paonan-o pamatud-an an mga programa kontra ha modelo.

## Pagtikang

- Basi makasurat hin mga sistema ha Rattle, [himoa an compiler](../../rattle/README.md#building-from-source) ngan basaha [an giya](../../rattle/docs/GUIDE.md).
- Basi maaram han AnTT, basaha [an tutorial](../../antt/docs/primer.md).
- Basi makatrabaho upod hin modelo han AI, ihatag ha iya an [skills](../../skills). Nasunod hira ha Agent Skills nga sumbanan, salit mahimo mo hira kopyahon ngadto ha skills nga direktoryo han imo galamiton.
- Basi padalagan an mga binary ha modelo han x86 processor, sunda an [mga instruksyon ha paghimo](../../x86-model/README.md#building) ngan kitaa an [mga demo nga programa](../../x86-model/x86-examples/README.md).

## Mga nota ha seguridad

An [threat model](../../rattle/docs/THREAT_MODEL.md) naglilista han gin-tatapuran nga sarang ngan han kilala nga mga buho. An [README han AnTT](../../antt/README.md#trusted-base) naghuhulagway han gin-tatapuran nga sarang han nagsususi han pamatuod.

- An AnTT ngan Rattle pareho may kilala nga mga buho ngan posible iba pa. Alayon ayaw hira gamita ha produksyon.
- An yana nga bootstrap toolchain han Rattle nagsasarig hin diri gin-beripikar nga AnTT, nga nagsasarig ha Rust toolchain. Tungod kay an `rattle` nga mga executable static nga nag-lilink han AnTT ngan musl, an teorema han Rattle compiler diri maupay nga angay ha ira.
- An amon mga pamatuod natatapos ha mga modelo han x86 ngan Linux nga diri napamatud-an, gin-test la nga matinumanon ha reyalidad. Naghihimo hira hin mga pangagpas mahitungod han palibot nga waray nagsususi ha pagdalagan. Pananglitan, gin-aagpas nira nga waray bug an processor ngan kernel, waray debugger nga nakakabit, ngan waray (apil an programa mismo) nasurat ha iya memorya pinaagi han `/proc`. Kitaa an [katigoan han threat model](../../rattle/docs/THREAT_MODEL.md#the-machine) ngan an bug-os nga mga pangagpas para ha [Linux](../../x86-model/x86-user/docs/CLAIM.md) ngan [an processor](../../x86-model/x86/docs/CLAIM.md).
- Diri ka ginpapanalipdan han beripikasyon tikang ha kontra nga build file o may hilo nga cache. Ayaw ig-ambit an AnTT o Bazel nga cache ha mga tawo o buruhaton nga diri mo gin-tatapuran.
- Waray garantiya an Rattle mahitungod han mga programa nga ginhimo nga waray pamatuod.
- An mga script ha `tools` ngan `tests` para la ha gin-tatapuran nga input.

## Abrido nga mga pakiana

- **Mga epekto**: an espesipikasyon mahimo magsiring kon ano nga mga syscall an ginbubuhat hin function, ngan kon mahimo ba ini mag-panic o diri matapos, pero an kada pahayag may kalugaringon nga mekanismo. Mahimo ba an usa nga effect system ha surface nga yinaknan mag-urosa hira?
- **Kabasahon han mga espesipikasyon**: paonan-o namon hihimoon nga masasabtan an mga espesipikasyon han mga parabasa nga diri maaram hin AnTT? Ngan paonan-o namon ididisenyo an "buho han kalamposan" para ha pag-ampo han mga taktika?
- **Pagpamatuod han kalibrehan ha deadlock upod an pag-allocate han stack ngan heap**: an semantika han Rattle nagmomodelo nga mahimo maubos an stack ngan heap, pero waray pa paagi basi iwakli ito. Paonan-o sadang makita an mga limitasyon han resources ha mga espesipikasyon, ngan paonan-o hira makakaagi ha nag-ooptimize nga back end?
- **Liveness ngan constant-time nga mga pamatuod**: mapapamatud-an an pagtapos, pero an liveness o seguridad nga mga kinaiya nga nahihilabot ha oras ngan side channel diri masisiring.
- **FFI nga mga pamatuod**: an mga tawag ngadto ha C nakarawat hin mga espesipikasyon nga ginsiring sugad nga axiom, ngan waray teorema nga nagsasakop han nagawas nga binary. Mayda ba magaan nga paagi ha pag-urosa hin mga teorema ha butnga hin mga yinaknan?
- **Rattle para ha pagprograma han kernel**: An Rattle angay ha kasasarigan nga pagprograma han kernel, pero kinahanglan hini hin freestanding nga target, modelo han hardware, ngan mga piraso hin assembly nga diri nasunod ha mga kombensyon han pagtawag.
- **Dugang nga target**: paonan-o namon pamamatud-an an mga librarya nga crate para ha damo nga build configuration ngan operating system? Yana x86-64 Linux nga waray glibc la an ginsusuportahan.
- **Beripikasyon ha mas dako nga sukod**: yana an Rattle nagbeberipikar hin usa nga Linux userspace nga proseso. Paonan-o kita makakaabot ha mga teorema han dagko nga distributed nga sistema?
- **Hinay-hinay nga pag-ampo**: paonan-o namon pasasayonon an hinay-hinay nga pag-ampo han Rattle ha aada na nga graph hin Rust nga crate, ngan tikang ha iba nga ekosistema sugad han JavaScript, JVM ngan .NET?
- **Mga galamiton ngan pagdumara han pakete**: yana an Rattle nag-aagpas hin layout nga sugad hin monorepo nga gindudumara han Bazel ngan waray registry han pakete.

## Mga pagkilala

An Rattle nagtutukod ha mga dekada nga trabaho han komunidad han mga yinaknan han pagprograma. Labi kami nga may utang ha:

- **Rust**: an syntax, type system, MIR ngan panguna nga librarya han Rattle nasunod ha Rust, ngan an amon borrow checker nasunod ha Polonius. An amon disenyo han pinning tikang ha mga sinurat ni withoutboats, labi na an Pinned Places (withoutboats, 2024).
- **RustBelt ngan an iya mga sumunod**: an amon lohika han programa nagtutukod ha Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) ngan an iya pagpahaluag (Gäher et al., OOPSLA 2026), ngan Nola (Matsushita et al., PLDI 2025).
- **Semantika**: an amon MIR nga semantika nagsasarig ha MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) ngan VIP (Lepigre et al., POPL 2022).
- **Pagtapos ngan kalibrehan ha deadlock**: nasunod kami ha Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) ngan Ghost Signals (Reinhard et al., CAV 2021).
- **Gin-beripikar nga pag-compile**: an pamatuod han amon back end nasunod ha mga papel han CompCert (Leroy, CACM 2009) ngan Concurrent CompCert (Cuellar et al., Princeton TR 2020), ngan Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Compiler ngan runtime**: gin-ampo namon an paagi han Swift ha generics, damo nga optimisasyon han LLVM, an data-oriented nga disenyo han Zig compiler ngan an disenyo han Mimalloc allocator (Leijen et al., APLAS 2019).
- **Teorya han type**: An AnTT nag-iimplementar han Cartesian cubical type theory (Angiuli et al., MSCS 2021) nga may higher inductive types (Cavallo et al., POPL 2019). Nagtutukod ini ha cooltt, redtt, Agda, ngan cctt ngan smalltt ni András Kovács, ngan an iya librarya nasunod ha Lean ngan Mathlib.
- **Mga modelo han processor ngan memorya**: gin-iimplementar namon an sumbanan nga non-deterministic nga operational semantics nga naghuhulagway han mga x86 processor. An semantika han instruksyon nakabase ha sagol han mga manwal han Intel ngan AMD, ngan datos han test nga gin-obserbahan sugad ha Stratified Synthesis (Heule et al., PLDI 2016). Ginmomodelo namon an x86-TSO nga memorya (Sewell et al., CACM 2010).

Para ha bug-os nga mga listahan kitaa an [may kalabotan nga trabaho han Rattle](../../rattle/RELATED_WORK.md), an [mga reperensya han AnTT](../../antt/docs/sources.md) ngan an [notice](../../NOTICE).

## Salamat

Salamat han pagsuporta ha Open Rattle, [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) ngan [Latchkey](https://latchkey.dev).

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Lisensya

Copyright 2026 Anthropic PBC

Gawas kon an `NOTICE` o an lisensya hin file o direktoryo nasiring hin iba, an code aada ilarom han [Apache 2.0 nga Lisensya](../../LICENSE). An [`NOTICE`](../../NOTICE) naglilista han mga pahibaro para ha trabaho han ikatulo nga partido.
