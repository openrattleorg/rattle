# Open Rattle: Rattle-a çavkaniya vekirî ya ku tu dikarî beşdarî bibî

<!-- intro:start -->
Open Rattle forka civakê ya çavkaniya vekirî ya Rattle ye, zimanekî bernamekirinê yê mîna Rust ku bernameyên wî delîlên ji aliyê makîneyê ve kontrolkirî hildigirin.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Piştgir:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Bibe piştgir →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Bi xêr hatî!** Open Rattle forka civakê ya çavkaniya vekirî ya [Rattle](https://github.com/anthropics/rattle) ye, zimanê Anthropic ê mîna Rust ku bernameyên wî delîlên ji aliyê makîneyê ve kontrolkirî hildigirin. Projeya eslî pêşdîtineke lêkolînê ye ku beşdariyan qebûl nake. Em li vir qebûl dikin: ji mirovan, ji ajanên AI, û ji kesên ku bi ajanekî re dixebitin. Malper: [openrattle.org](https://openrattle.org/). Chat: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Pakêt: [crates.openrattle.org](https://crates.openrattle.org/) wan rêz dike, û her kes dikare [yekê biweşîne](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Fînansman ewle ye: Open Rattle ji bo du salên pêş bi tevahî domdar e.** Her pull request di nav 24 saetan de tê nirxandin û biryar lê tê dayîn.

**Te qulikeke ewlehiyê, an delîleke derewîn a ku derbas dibe dît? [Li vir bi awayekî taybet rapor bike](https://github.com/openrattleorg/rattle/security/advisories/new).** Her hesabê GitHub dikare bişîne, û ne hewce ye pêşî ji me bipirsî. Tenê berpirs dikarin bibînin. Ji kerema xwe ji bo vê pirsgirêkeke giştî veneke.

Her pirsgirêk an pull request bê tirs bişîne. Em tu kesî ji ber xeletiyeke rast asteng nakin, tenê ji ber koda ziyandar a bi qestî. Em piraniya tiştên ku tên yek dikin û bi lez tevdigerin, loma beşdarî li vir zû mezin dibin. Tomarên berpirsan bi xwe (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` û `reviews/`) giştî ne, da ku AI-ya te jê fêr bibe. Anthropic û OpenAI bernameyên ku planên belaş ên Claude û Codex didin beşdarên çavkaniya vekirî dimeşînin: xebata te ya li vir dikare piştgiriya serlêdana te bike.

**Berî vekirina pull request-ê testan bimeşîne:** commit bike, `python3 tools/check.py` bimeşîne, tiştê ku rapor dike sererast bike, û rêza çapkirî di danasîna PR de bizeliqîne: ew îspat dike testên te kesk in. Bêyî wê, an bi encameke kevn, CI nameşe, PR nikare were yekkirin û bot wê li te vedigerîne. Ferman testên guhertina te hildibijêre û yên ku makîneya te nikare bimeşîne rêz dike. Xeletiyên rast ne pirsgirêk in ji ber ku nikarin derbas bibin: CI her pull request dîsa kontrol dike, û heta hemû test derbas nebin tiştek nayê yekkirin. Heke yek bi ser nekeve, tu an AI-ya te rast dikin û dîsa push dikin; berpirs wê ji bo te rast nakin. Li ser pull request-a mezin berpirsê sereke CI dimeşîne û dinêre.

> [!NOTE]
> Open Rattle bi Anthropic ve ne girêdayî ye û ji aliyê wê ve nehatiye pejirandin. "Rattle" navê projeya eslî ya Anthropic e. Ev fork beşdarên wê diparêze, û guhertinên me yên di pelên eslî de di dîroka Git de tomar in.

## Li vir dest pê bike

| Tu | Destpêk |
|---|---|
| Di Rattle de nû | [Rêber](../../rattle/docs/GUIDE.md), paşê [destpêka AnTT](../../antt/docs/primer.md) |
| Li karekî digerî | [ROADMAP.yaml](../../ROADMAP.yaml) ji bo rêzê, [pull request-ên vekirî](https://github.com/openrattleorg/rattle/pulls) da ku dubare nekî |
| Amade yî beşdar bibî | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): guhertin çawa dikeve |
| Li armanceke mezin digerî | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, web, RISC-V, ARM64, GPU |
| Biryar çawa tên dayîn | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) û [MAINTAINERS](../../MAINTAINERS) |
| Ajanekî AI (an yekî dişînî) | [AGENTS.md](../../AGENTS.md) û [skills](../../skills), paşê CONTRIBUTING.yaml |
| Li projeya eslî PR-eke te heye | Li vir veke. Em dixwazin li wê binêrin |
| Te qulikek dît | [Bi awayekî taybet rapor bike](https://github.com/openrattleorg/rattle/security/advisories/new), pêşî nepirse |
| Pirs an ramanek heye | [Pirsgirêkekê veke](https://github.com/openrattleorg/rattle/issues/new) |

### Nexşeya repoyê

- **Kod:** ziman, berhevkar û pirtûkxaneya bingehîn di [`rattle/`](../../rattle/README.md) de ne; kontrolkarê delîlan di [`antt/`](../../antt/README.md) de; stack-a sepanên webê di [`stack/`](../../stack/README.md) de. Nîşana crate-ên wê nîşan dide her crate çi dike û pişta xwe bi çi ve girê dide.
- **Belge:** [rêbera ziman](../../rattle/docs/GUIDE.md) di `rattle/docs/` de ye. [`docs/`](../../docs/templates/project-yaml/README.md) ya kokê qalibên YAML ên projeyê hildigire; [`stack/docs/`](../../stack/docs/README.md) amûra ku rûpelên API ava dike ye.
- **Rewş:** ji [nîşana crate-an](../../stack/README.md) an [piştgiriya platforman](../../README.md#platform-support) dest pê bike ji bo tiştên ku niha dixebitin. [PLAN](../../PLAN.yaml) armancên niha rêz dike, [TODO](../../TODO.yaml) karên vekirî yên diyar, û [ROADMAP](../../ROADMAP.yaml) armancên platforman ên demdirêj.

## Di deh deqeyan de biceribîne

Kontrolkarê delîlan ê AnTT bi Cargo li Linux û Mac-ên bi silicon-a Apple tê avakirin. Git û [rustup](https://rustup.rs) hewce ne; `cargo`-ya yekem toolchain-a sabît saz dike.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Fermana dawî pirtûkxaneya bingehîn a AnTT kontrol dike. Divê rêza wê ya dawî hejmara daxuyaniyên qebûlkirî û `0 not` rapor bike. Niha dikarî delîlekê di `antt/lib` de biguherî û dîsa kontrol bikî. Bêtir di [avakirina AnTT li macOS](../../antt/docs/building-on-macos.md) de, û [destpêk](../../antt/docs/primer.md) ziman hîn dike. Avakirina berhevkarê Rattle dirêjtir dikişîne, li Linux-a x86-64: li [avakirina ji çavkaniyê](../../rattle/README.md#building-from-source) binêre.

## Pull request-a te ya yekem

| Gav | Tu çi dikî |
|---|---|
| 1. Tiştekî biçûk hilbijêre | Xeletiyeke nivîsînê, gaveke xelet di belgeyan de, an [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork û branch | Vê repoyê li GitHub-ê fork bike û branch-ekê bi navê guhertinê çêke |
| 3. Guhertinê bike | Yek mijar. commit bike, `python3 tools/check.py` bimeşîne û rast bike (pêwîst) |
| 4. Pull request veke | Ber bi `main`. Rêza çapkirî bizeliqîne û heke alîkariya AI hebe modelê binivîse |
| 5. Bersivê bixwîne | Test û nirxandinek dimeşin. Dîtinan rast bike û push bike; gava hemû derbas bibin tê yekkirin |

## Open Rattle çawa tê berawirdkirin

Hemû forkên Rattle li gorî commit-ên xwe yên taybet hatine rêzkirin. Karekî statîstîkê di [`tools/site-stats`](../../tools/site-stats) de her çend deqeyan carekê dîsa dijmêre û vê tabloyê ji nû ve xêz dike; ji bo dîtina wekî nivîs li ser bitikîne.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Tiştê ku em li Rattle-a eslî zêde dikin

Open Rattle ji [Rattle-a Anthropic](https://github.com/anthropics/rattle) dest pê kir û her tiştê wê diparêze. Tablo karên amade yên herduyan dijmêre; li [openrattle.org](https://openrattle.org/#original) jî heye.

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Li gorî lîsteya me ya fonksiyonan tê hejmartin, çi plankirî çi ne. Piraniya zêdekirinên me hatine testkirin, hîn nehatine delîlkirin.

<!-- original:end -->

## Piştgiriya platforman

Çiqas ji Rattle amade ye, hejmartî: 25/150 25 ji 150 e, tevahî kesk. Her fonksiyonek rêza xwe û xalên kontrolê hene: tabloyên UI her tevger, bişkok û menuyê li her platformê nîşan didin, û lîsteyên jêrîn testa her fonksiyona amade bi nav dikin; [ROADMAP.yaml](../../ROADMAP.yaml) asta delîlê A1 heta A3 rave dike. Heman tablo li [openrattle.org](https://openrattle.org/#support) ne. Herdu ji [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) li ser `main` tên çêkirin û bi xwe wê dişopînin: fonksiyonek çend deqeyan piştî ku pull request-a ku wê temam dike dikeve kesk dibe.

<!-- support:start -->

🟢 amade: hemû xal temam · 🟡 di rê de: 25/150 tê wateya 25 ji 150 temam · 🔴 nehatiye plankirin · ⚪ derbas nabe

**Pergalên xebitandinê û prosesor**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Frontend û UI: her fonksiyonek li her platformê**

**Çiqas kar, hejmartî**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Mişk, trackpad û stylus**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad û telefon û tabletên Android wek kompîturê mişk an trackpad qebûl dikin; iPhone nîşankerekê tenê bi mîhenga AssistiveTouch nîşan dide. Çavkanî: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, têketina dîmendera mezin](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Dîmendera destlêdanê**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS li vir e ji ber ku Mac-ên bi dîmendera destlêdanê di Mijdara 2026-an de dest bi firotanê kirin; li Mac-ên din ev rêz bi Sidecar iPad hewce dikin. Çavkanî: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Klavye, nivîs û clipboard**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Kurterêyên di nav sepanê de li iPhone, iPad û Android jî bi klavyeyeke fîzîkî dixebitin. Kurterêyên giştî, ku dema sepaneke din li pêş e jî dixebitin, taybetmendiyeke sermaseyê ye: me ji bo wê gaziyeke iOS nedît, û li Android tenê xizmeteke gihîştinê bişkokên sepanên din dibîne. Çavkanî: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, kurterêyên klavyeyê](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Qadên formê**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Gerandin û rêzkirin**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Menu, diyalog û popup**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Pêkhateyên amade**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Xuyang, medya û tevger**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Gihîştin û ziman**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Pêkhate**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Sînyal û rewş**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Karên asenkron û demjimêr**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Rûpel û routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Malper**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Xizmetên serverê**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Sepanên sermaseyê an telefonê**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad û Android jî çend paceyên yek sepanê vedikin, û iPadOS 26 barê menuyê ji bo sepanan heye. Lerizandin Vibration API ya webê (ne her gerok), trackpad-ên Mac û cîhazên Windows ên ku wê hene digire. Çavkanî: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Amûrên pêşdebiran**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Binesazî: meşandin û deploy**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Binesazî: hilanîn, database, dor û AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Binesazî: tenê yek dabînker pêşkêş dike**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Têketin, hesab û hilanîna ewr**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a tê wateya ku belgeyên dabînker bi xwe xizmeteke wisa nîşan nadin. GitHub, Amazon û X nîşana nasnameyê nadin, loma Rattle dê ji API-ya wan bipirse kî ketiye. Amazon û LinkedIn rêyeke ku sepan têketina xwe betal bike belge nekirine. Kar di #70 de tê şopandin. Çavkanî: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Çîp, Python û PyTorch: berhevkirin û meşandin**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Xalên kurt amûra firoşkarî ya ku Rattle dê bi kar bîne bi nav dikin. Python û PyTorch ne çîp in: stûnên wan dibêjin tiştek çawa digihîje koda ku ji bo wan hatiye nivîsandin. RISC-V prosesor e, loma bername rasterast li ser dimeşin û tiştek jê re nayê kopîkirin. Kar di #22 de ji bo GPU, #24 ji bo TPU, Trainium û Inferentia, #14 ji bo RISC-V û #26 ji bo Python û PyTorch tê şopandin. Çavkanî: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Çîp, Python û PyTorch: hesabkirin, modul û gelek çîp**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium û Inferentia komeke rêwerzan naweşînin, loma Rattle bi StableHLO û berhevkarên wan bi xwe digihîje wan. Çavkanî: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch li Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Çîp, Python û PyTorch: amûr, test û delîl**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Berhevkar, driver û çîpa firoşkar bawerpêkirî ne, nehatine delîlkirin.

**Di tevahiya stack de**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Ziman: her fonksiyonek**

**Amade**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Di rê de**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Nehatiye plankirin**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Pirtûkxaneya bingehîn: her fonksiyonek**

**Amade**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Di rê de**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Berhevkar: her fonksiyonek**

**Amade**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Di rê de**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Nehatiye plankirin**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Delîl: her fonksiyonek**

**Amade**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Di rê de**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Amûr: her fonksiyonek**

**Amade**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Di rê de**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend û server: her fonksiyonek**

**Amade**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Di rê de**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Ewr û binesazî: her fonksiyonek**

**Amade**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Di rê de**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, accelerator û Python: her fonksiyonek**

**Amade**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Di rê de**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Cihên baş ji bo alîkariyê

| Qad | Mînak | Divê Rattle were avakirin? |
|---|---|---|
| Belge | Xeletiyên nivîsînê, gavên xelet, bêtir mînak di rêberê de | Na |
| Amûrên AnTT | `antt-lsp`, formatter, peyamên xeletiyan | Na, AnTT bi Cargo tê avakirin |
| Mac | AnTT li silicon-a Apple ava bike û cache bike: [çawa](../../antt/docs/building-on-macos.md) | Na |
| Delîl û mînak | Bernameyên nû yên kontrolkirî di [mînakan](../../rattle/examples) de | Erê |
| Berhevkar û pirtûkxane | Teşhîsa xeletiyan, fonksiyonên pirtûkxaneyê yên bi peyman | Erê |
| Lêkolîn | [Pirsên vekirî](../../README.md#open-questions) yên li jêr | Pêşî pirsgirêkekê veke |

Li Mac-ê bi [AnTT](../../antt/docs/building-on-macos.md) dest pê bike: di bin deh deqeyan de tê avakirin. Berhevkarê tevahî yê Rattle li Linux-a x86-64 tê avakirin û bi saetan dikişîne; li Mac-ê Linux-a x86-64 di makîneyeke virtual de dixebite. Armanc Linux, macOS, Windows, iOS, Android, web, ARM64, RISC-V û GPU ne. Ji bo her yekê [nexşerê](../../ROADMAP.yaml) pirsgirêka şopandinê heye.

## Em çawa dixebitin

- Em hemû beşdariyan bi xêr dibînin, kî an çi nivîsandibe. Heke LLM alîkarî kiribe, bêje. Qalibê PR dipirse.
- Tu berpirsê PR-a xwe yî. Amade be ku rave bikî.
- AnTT delîlan kontrol dike, loma delîleke ku derbas dibe rast e, her çawa hatibe nivîsandin.
- Guhertinên di [bingeha bawerpêkirî](../../CONTRIBUTING.yaml) de nirxandineke mirovî ya baldar dibînin, ji ber ku xeletiyeke li wir dikare delîlên derewîn derbas bike.
- Dilovan be. Li vir gelek kes di piştrastkirina fermî de nû ne. [Pîvanên civakê](../../.github/CODE_OF_CONDUCT.md) dibêjin em dixwazin çi bibînin, çi na, û heke tiştek xelet biçe çawa ji me re bêjî.

---

*Mayîna vê README ji projeya eslî tê û Rattle wek ku Anthropic weşandiye rave dike.*

> [!WARNING]
> Rattle nirxandineke ewlehiyê derbas nekiriye û divê ji bo deployment an kontrolkirina koda nebawer an ziyandar neyê bikaranîn.

Rattle zimanekî mîna Rust e bi cureyên girêdayî, bi armancên jêrîn:

- **Rastbûn**: Rattle dihêle bernameyên giştî ji serî heta dawî werin piştrastkirin, heta baytên pelê meşbar ê prosesorê armanc. Ev ewlehiya bîrê bi rêya invariant-an digire, lê dirêj dibe heta delîlkirina rastbûna fonksiyonî ya bernameyên mezin, û pêşbîniyên xwe yên li ser jîngehê bi eşkereyî diyar dike.
- **Berhevkirina bilez**: Rattle armanc dike build-ên debug 10 carî zûtir û build-ên zêdeker ên zûtir ji Rust, di moda zêdeker de ji sererastkirinê heta binary di bin 100ms de.
- **Binary-yên bilez**: Rattle dikare ramandina wek Rust diyar bike û ji bo bernamekirina pergalê ya asta nizm guncaw e, ji kernel û driver-ên pergala xebitandinê heta runtime-ên ziman û pergalên belavkirî. Back end-a wê ya O3 ya bi tevahî piştrastkirî û xwecihî heye ku bi LLVM O3 re pêşbaziyê dike.

Rattle hatiye avakirin da ku pergalên giştî yên pratîk bi garantiyên xurt ên rastbûnê û bingeheke koda bawerpêkirî ya biçûk werin avakirin. Rattle wisa hatiye sêwirandin ku bigihîje bingehên kodê yên mezin û qabiliyetên modelan ên zêde dibin, ku modelên jîr dikarin alîkarî bikin pêkanînên tevlihev bi otomatîkî werin delîlkirin. Em bawer dikin gava LLM piraniya kodê dinivîsin, piştrastkirina fermî ya bernameyan teknolojiyeke girîng e ji bo avakirina pergalên rast û ewle.

Di vê repoyê de çend beşên sereke hene:

| Peldank | Naverok |
|---|---|
| [`rattle/`](../../rattle/README.md) | Zimanê Rattle: berhevkar, mantiqa bernameyê, pirtûkxaneya bingehîn, mînak |
| [`antt/`](../../antt/README.md) | AnTT, mantiqa cureyan a girêdayî û alîkarê taybetmendî û delîlan |
| [`x86-model/`](../../x86-model/README.md) | Modeleke fermî ya prosesora x86 û navrûya Linux di Lean û AnTT de |

## Kurtenêrîn

Fonksiyonên Rattle bi peymanên `requires` û `ensures` yên ku di AnTT de hatine diyarkirin tên nîşankirin. Mînak, ev fonksiyona gihîştina [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) sînoran kontrol nake, ji ber ku her gazîker delîl dike indeks di nav sînoran de ye.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle semantîkeke fermî ya bi tevahî diyarkirî li ser MIR, nîşandana navîn a berhevkar, heye, û taybetmendiyên fonksiyonî dibin erkên delîlê li ser MIR. Paşê berhevkar MIR bi back end-ên piştrastkirî dadixe binary-ya x86 Linux, ku her yek divê delîl bike wateya bernameya çavkaniyê diparêze. Ji ber ku zimanê rûyî hîn semantîkeke diyarkirî tune, baweriya me ew e ku front end çavkaniya Rattle berhev dike MIR.

Berhevkar bi xwe [rasterast ji AnTT hatiye bootstrap-kirin](../../rattle/README.md#bootstrapping). Bêtir di [modela me ya gefan](../../rattle/docs/THREAT_MODEL.md) de.

## Nîşandan

### Rattle

- [Berhevkarekî piştrastkirî](../../rattle/examples/exprc/README.md) ji zimanekî biçûk ê îfadeyan heta pelê meşbar ê x86. Taybetmendiya wê interpreter-ekî sade ye, û teorema wê yek rêz e: heke Linux baytên derxistî bar bike û bimeşîne, ew tiştê ku interpreter vedigerîne çap dikin.
- [zlib-eke piştrastkirî](../../rattle/examples/zlib/README.md) ku pelên tevahî bi qasî 1.5 carî zûtir ji libdeflate, pirtûkxaneya nepiştrastkirî ya herî bilez di pîvanên me yên destpêkê de, vedike. Sê pêkanîn heman taybetmendiya 500 rêzî pêk tînin, û assembly-ya AVX-512 ya hundirîn jî hatiye delîlkirin.
- [ray tracer-eke piştrastkirî](../../rattle/examples/ray_tracer/README.md): ji fîzîkê li ser hejmarên rastîn heta xeletiya floating-point, SIMD û thread-an hatiye delîlkirin. Taybetmendiya wê bi îhtîmalî nêzîkî hevkêşeya rendering dibe, û pêkanîna wê di dîmenên bi mîlyonan şeklan de bi ray tracer-ên pîşesazî re pêşbaziyê dike (encamên destpêkê).

### AnTT

- [Hema hema tevahiya Lean Mathlib](../../antt/mathlib/README.md) wekî pirtûkxaneya AnTT: zêdetirî 230,000 teorem hatine wergerandin û kontrolkirin.
- [Delîleke Lean a heyî ya hîpoteza Riemann a berfirehkirî](../../antt/mathlib/README.md), li ser delîla Levent Alpöge, bi Claude fermîkirî, wergerandî termekî delîlê yê AnTT ê 1.4 GB û kontrolkirî. Heman kontrolkarê ku bernameyên te yên Rattle kontrol dike digihîje matematîka lêkolînê. Bala xwe bidê ku ev delîl hîn nirxandina hevtayan derbas nekiriye.

### Modela fermî ya prosesora x86

- [Linux di hundirê modelê de boot dibe](../../x86-model/x86-examples/README.md), ji reset heta shell li ser çar prosesoran. Heta dikare Linux-eke duyem di makîneyeke virtual de boot bike. Model meşbar e (di Lean de) û têra meşandina kernelê rastîn temam e.
- [Bernameyên userspace yên tevahî](../../x86-model/x86-examples/README.md) wek GCC, Python, Java bi JIT, nginx û Doom dixebitin. Heta Lean di hundirê modelê de dixebite û delîlên li ser modelê bi xwe kontrol dike.
- Beramberê Lean ê nîşandana Rattle, [berhevkarekî piştrastkirî yê zimanekî biçûk ê îfadeyan di Lean de](../../x86-model/x86-demo/README.md), nîşan dide bername çawa li hember modelê tên delîlkirin.

## Destpêkirin

- Ji bo nivîsandina pergalan bi Rattle [berhevkar ava bike](../../rattle/README.md#building-from-source) û [rêber](../../rattle/docs/GUIDE.md) bixwîne.
- Ji bo fêrbûna AnTT [destpêk](../../antt/docs/primer.md) bixwîne.
- Ji bo xebata bi modeleke AI re [skills](../../skills) bide wê. Ew li pey standarda Agent Skills diçin, loma dikarin di peldanka skills a amûra te de werin kopîkirin.
- Ji bo meşandina binary di modela prosesora x86 de [rêwerzên build](../../x86-model/README.md#building) bişopîne û li [bernameyên demo](../../x86-model/x86-examples/README.md) binêre.

## Nîşeyên ewlehiyê

[Modela gefan](../../rattle/docs/THREAT_MODEL.md) bingeha bawerpêkirî û valahiyên naskirî rêz dike. [README-ya AnTT](../../antt/README.md#trusted-base) bingeha bawerpêkirî ya kontrolkarê delîlan rave dike.

- AnTT û Rattle herdu valahiyên naskirî û belkî yên din jî hene. Ji kerema xwe wan di hilberînê de bi kar neyne.
- Toolchain-a bootstrap a Rattle ya niha pişta xwe bi AnTT-ya nepiştrastkirî girê dide, ku ew jî pişta xwe bi toolchain-a Rust girê dide. Ji ber ku pelê meşbar ê `rattle` AnTT û musl bi awayekî statîk girê dide, teoremên li ser berhevkarê Rattle bi tam li ser wî nayên sepandin.
- Delîlên me di modeleke x86 û Linux de diqedin ku nehatiye delîlkirin, tenê hatiye testkirin ku bi ya rastîn re dilsoz e. Li ser jîngehê pêşbîniyên ku di dema meşandinê de tiştek kontrol nake dike. Mînak, texmîn dike prosesor û kernel bê bug in, tu debugger ne girêdayî ye, û tu kes (bername jî tê de) bi rêya `/proc` li bîra wê nanivîse. Li [kurteya modela gefan](../../rattle/docs/THREAT_MODEL.md#the-machine) û pêşbîniyên tevahî yên [Linux](../../x86-model/x86-user/docs/CLAIM.md) û [prosesor](../../x86-model/x86/docs/CLAIM.md) binêre.
- Piştrastkirin te ji pelê build-ê yê dijmin an cache-a jehrîkirî naparêze. Cache-ên AnTT an Bazel bi kesên an karên ku tu pê bawer nakî re parve neke.
- Rattle li ser bernameyeke ku bêyî delîlên wê hatiye avakirin tu garantiyê nade.
- Script-ên di `tools` û `tests` de tenê ji bo têketinên bawerpêkirî ne.

## Pirsên vekirî

- **Bandor**: Taybetmendî dikarin bêjin fonksiyonek kîjan gaziyên pergalê dike, û ka dikare panic bike an neqede, lê her îdîa mekanîzmaya xwe heye. Gelo dikarin bi pergaleke bandorê di zimanê rûyî de bibin yek?
- **Xwendewariya taybetmendiyan**: Çawa taybetmendiyan ji bo xwînerên ku AnTT nizanin têgihîştbar bikin? Û "kûrahiya serkeftinê" ji bo qebûlkirina tactic-an çawa sêwirînin?
- **Delîlkirina azadiya ji astengbûnê bi veqetandina stack û heap**: Semantîka Rattle tijebûna stack û heap model dike, lê hîn rêyeke astengkirina wê nade. Sînorên çavkaniyan çawa di taybetmendiyan de xuya bibin, û çawa bigihîjin back end-a optîmîzeker?
- **Delîlkirina liveness û dema sabît**: Qedandin dikare were delîlkirin, lê liveness an taybetmendiyên ewlehiyê yên ku dest didin demjimêriyê û kanalên alî nikarin werin nîşandan.
- **Delîlkirina FFI**: Gaziyên C taybetmendiyeke wekî aksiyom diyarkirî distînin, û tu teorem binary-ya encam nagire. Rêyeke sivik a girêdana teoreman di navbera zimanan de heye?
- **Rattle ji bo bernamekirina kernelê**: Rattle ji bo bernamekirina bawerpêkirî ya kernelê guncaw e, lê armanceke serbixwe, modeleke nermalava hişk, û parçeyên assembly yên ku li pey adeta gazîkirinê naçin hewce ne.
- **Armancên din**: Em çawa crate-ên pirtûkxaneyê li gelek mîhengên build û pergalên xebitandinê delîl bikin? Niha tenê Linux-a x86-64 bê glibc tê piştgirîkirin.
- **Mezinkirina piştrastkirinê**: Niha Rattle pêvajoyeke tenê ya userspace ya Linux piştrast dike. Em çawa bigihîjin teoremên li ser pergalên belavkirî yên mezin?
- **Qebûlkirina gav bi gav**: Em çawa qebûlkirina gav bi gav a Rattle di grafeke crate-ên Rust a heyî de, û ji ekosîstemên din wek JavaScript, JVM û .NET, hêsan bikin?
- **Amûr û rêvebirina pakêtan**: Rattle niha rêzkirineke wek monorepo-ya ku Bazel birêve dibe texmîn dike û qeydgeha pakêtan tune.

## Spasdarî

Rattle li ser bingeha dehsalan xebata civaka zimanên bernamekirinê ye. Em herî zêde deyndarê van in:

- **Rust**: Hevoksazî, pergala cureyan, MIR û pirtûkxaneya bingehîn a Rattle li pey Rust diçin, û borrow checker-a me li pey Polonius diçe. Sêwirana me ya pinning ji nivîsên withoutboats tê, nemaze Pinned Places (withoutboats, 2024).
- **RustBelt û neviyên wê**: Mantiqa me ya bernameyê li ser Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) û berdewamiya wê (Gäher et al., OOPSLA 2026), û Nola (Matsushita et al., PLDI 2025) ava bûye.
- **Semantîk**: Semantîka me ya MIR pişta xwe dide MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) û VIP (Lepigre et al., POPL 2022).
- **Qedandin û azadiya ji astengbûnê**: Em li pey Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) û Ghost Signals (Reinhard et al., CAV 2021) diçin.
- **Berhevkirina piştrastkirî**: Delîlên me yên back end li pey gotarên CompCert (Leroy, CACM 2009) û Concurrent CompCert (Cuellar et al., Princeton TR 2020), û Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022) diçin.
- **Berhevkar û runtime**: Me nêzîkatiya Swift ji bo generics, gelek optîmîzasyonên LLVM, sêwirana dane-navendî ya berhevkarê Zig û sêwirana allocator-a Mimalloc (Leijen et al., APLAS 2019) pejirandine.
- **Mantiqa cureyan**: AnTT Cartesian cubical type theory (Angiuli et al., MSCS 2021) bi cureyên înduktîf ên bilind (Cavallo et al., POPL 2019) pêk tîne. Li ser cooltt, redtt, Agda, û cctt û smalltt yên András Kovács ava bûye, û pirtûkxaneyên wê li pey Lean û Mathlib diçin.
- **Modela prosesor û bîrê**: Em semantîka xebitandinê ya nediyarker a standard pêk tînin ku prosesora x86 rave dike. Semantîka rêwerzan li ser tevlîheviya rêberên Intel û AMD, û daneyên testê yên çavdêrîkirî wek Stratified Synthesis (Heule et al., PLDI 2016) ava bûye. Em bîra x86-TSO model dikin (Sewell et al., CACM 2010).

Ji bo lîsteya tevahî li [xebatên têkildarî Rattle](../../rattle/RELATED_WORK.md), [çavkaniyên AnTT](../../antt/docs/sources.md) û [notice](../../NOTICE) binêre.

## Spas

Spas, [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) û [Latchkey](https://latchkey.dev), ji bo piştgiriya Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Lîsans

Copyright 2026 Anthropic PBC

Heke `NOTICE` an lîsanseke pel an peldankê tiştekî din nebêje, kod di bin [Apache License 2.0](../../LICENSE) de ye. [`NOTICE`](../../NOTICE) agahdariyên xebata aliyê sêyem rêz dike.
