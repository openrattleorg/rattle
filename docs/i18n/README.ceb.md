# Open Rattle: ang open source nga Rattle nga imong maamotan

<!-- intro:start -->
Ang Open Rattle mao ang open source nga fork sa komunidad sa Rattle, usa ka pinulongan sa pagprograma nga sama sa Rust kansang mga programa nagdala og mga pruweba nga gisusi sa makina.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Mga sponsor:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Mahimong sponsor →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Maayong pag-abot!** Ang Open Rattle mao ang open source nga fork sa komunidad sa [Rattle](https://github.com/anthropics/rattle), ang pinulongan sa Anthropic nga sama sa Rust kansang mga programa nagdala og mga pruweba nga gisusi sa makina. Ang upstream nga proyekto usa ka research preview nga dili modawat og mga amot. Kami modawat dinhi: gikan sa mga tawo, gikan sa mga AI agent, ug gikan sa mga tawo nga nagtrabaho uban sa agent. Site: [openrattle.org](https://openrattle.org/). Chat: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Mga pakete: [crates.openrattle.org](https://crates.openrattle.org/) naglista niini, ug bisan kinsa [makapublish og usa](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Segurado ang pondo: lig-on kaayo ang Open Rattle alang sa sunod nga duha ka tuig.** Ang matag pull request ma-review ug madesisyonan sulod sa 24 oras.

**Nakakita og buslot sa seguridad, o bakak nga pruweba nga nakapasar? [I-report kini nga pribado dinhi](https://github.com/openrattleorg/rattle/security/advisories/new).** Bisan unsang GitHub account makapadala niini, ug dili kinahanglan nga mangutana una kanamo. Ang mga maintainer lamang ang makakita niini. Palihug ayaw pag-abli og publikong issue bahin niini.

Ayaw pagduhaduha sa pagpadala og bisan unsang issue o pull request. Wala kami mo-block og bisan kinsa tungod sa matinud-anong sayop, tungod lamang sa tinuyong malisyosong code. Kadaghanan sa moabot among i-merge ug paspas kami molihok, busa paspas motubo ang mga amot dinhi. Ang kaugalingong rekord sa mga maintainer (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` ug `reviews/`) publiko, aron makakat-on ang imong AI gikan niini. Ang Anthropic ug OpenAI adunay mga programa nga naghatag og libreng plano sa Claude ug Codex sa mga contributor sa open source: ang imong trabaho dinhi makapalig-on sa imong aplikasyon.

**Sa dili pa moabli og pull request, padagana ang mga pagsusi:** pag-commit, padagana ang `python3 tools/check.py`, ayoha ang gireport niini, ug i-paste ang giimprinta nga linya sa deskripsyon sa PR: nagpamatuod kini nga berde ang imong mga pagsusi. Kung wala kini, o pula ang resulta, dili modagan ang CI, dili ma-merge ang PR ug ibalik kini sa bot kanimo. Ang command mopili sa mga pagsusi sa imong kausaban ug maglista sa dili mapadagan sa imong makina. Okey ra ang matinud-anong sayop kay dili kini makalusot: susihon pag-usab sa CI ang matag pull request, ug walay i-merge hangtod makapasar ang tanan. Kung adunay mapakyas, ikaw o ang imong AI moayo niini ug mo-push pag-usab; dili kini ayohon sa mga maintainer alang kanimo. Sa dakong pull request, usa ka core maintainer ang mopadagan sa CI ug mo-review niini.

> [!NOTE]
> Ang Open Rattle wala kalabotan sa Anthropic ug wala giendorso niini. Ang "Rattle" mao ang ngalan sa upstream nga proyekto sa Anthropic. Kining fork giatiman sa mga contributor niini, ug ang among mga kausaban sa upstream nga file narekord sa Git history.

## Sugod dinhi

| Ikaw | Sugod sa |
|---|---|
| Bag-o sa Rattle | [Ang giya](../../rattle/docs/GUIDE.md), dayon [ang pasiuna sa AnTT](../../antt/docs/primer.md) |
| Nangitag trabaho | [ROADMAP.yaml](../../ROADMAP.yaml) alang sa han-ay, [bukas nga pull request](https://github.com/openrattleorg/rattle/pulls) aron dili madoble |
| Andam moamot | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): giunsa pagsulod sa kausaban |
| Nangitag dakong tumong | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, web, RISC-V, ARM64, GPU |
| Giunsa pagdesisyon | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) ug [MAINTAINERS](../../MAINTAINERS) |
| AI agent (o nagpadala ka) | [AGENTS.md](../../AGENTS.md) ug [skills](../../skills), dayon CONTRIBUTING.yaml |
| Adunay PR sa upstream | Ablihi kini dinhi. Gusto namo kining i-review |
| Nakakita og buslot | [I-report nga pribado](https://github.com/openrattleorg/rattle/security/advisories/new), dili kinahanglan mangutana una |
| Adunay pangutana o ideya | [Pag-abli og issue](https://github.com/openrattleorg/rattle/issues/new) |

### Mapa sa repositoryo

- **Code:** ang pinulongan, compiler ug core library anaa sa [`rattle/`](../../rattle/README.md); ang proof checker sa [`antt/`](../../antt/README.md); ang web application stack sa [`stack/`](../../stack/README.md). Ang crate index niini nagpakita kung unsa ang buhat sa matag crate ug unsa ang gisaligan niini.
- **Dokumentasyon:** ang [giya sa pinulongan](../../rattle/docs/GUIDE.md) anaa sa `rattle/docs/`. Ang [`docs/`](../../docs/templates/project-yaml/README.md) sa gamot adunay mga YAML template sa proyekto; ang [`stack/docs/`](../../stack/docs/README.md) mao ang tool nga naghimo og mga panid sa API.
- **Kahimtang:** sugdi sa [crate index](../../stack/README.md) o [suporta sa plataporma](../../README.md#platform-support) alang sa naglihok karon. Ang [PLAN](../../PLAN.yaml) naglista sa kasamtangang tumong, ang [TODO](../../TODO.yaml) sa kongkretong bukas nga buluhaton, ug ang [ROADMAP](../../ROADMAP.yaml) sa dugay nga tumong sa plataporma.

## Sulayi sulod sa napulo ka minuto

Ang proof checker nga AnTT matukod gamit ang Cargo sa Linux ug Apple silicon Mac. Kinahanglan nimo ang Git ug [rustup](https://rustup.rs); ang unang `cargo` mag-install sa gi-pin nga toolchain.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Ang katapusang command mosusi sa core library sa AnTT. Ang katapusang linya niini kinahanglan mo-report sa ihap sa gidawat nga deklarasyon ug `0 not`. Karon mausab nimo ang pruweba sa `antt/lib` ug masusi pag-usab. Dugang sa [pagtukod sa AnTT sa macOS](../../antt/docs/building-on-macos.md), ug ang [pasiuna](../../antt/docs/primer.md) nagtudlo sa pinulongan. Mas dugay ang pagtukod sa Rattle compiler, sa x86-64 Linux: tan-awa ang [pagtukod gikan sa source](../../rattle/README.md#building-from-source).

## Imong unang pull request

| Lakang | Imong buhaton |
|---|---|
| 1. Pagpili og gamay | Typo, dili klaro nga lakang sa docs, o [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork ug branch | I-fork kining repositoryo sa GitHub ug paghimo og branch nga ginganlan sumala sa kausaban |
| 3. Himoa ang kausaban | Usa ka hilisgutan. Commit, padagana `python3 tools/check.py` ug ayoha (kinahanglanon) |
| 4. Abli og pull request | Ngadto sa `main`. I-paste ang giimprinta nga linya ug nganli ang AI model kung mitabang |
| 5. Basaha ang tubag | Moabot ang pagsusi ug review. Ayoha ug i-push; kung makapasar tanan, ma-merge |

## Giunsa pagtandi ang Open Rattle

Ang tanang fork sa Rattle, gihan-ay sumala sa kaugalingong commit. Usa ka stats job sa [`tools/site-stats`](../../tools/site-stats) mo-ihap pag-usab matag pipila ka minuto ug modrowing pag-usab niining talaan; i-klik aron makita isip teksto.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Unsa ang among gidugang sa orihinal nga Rattle

Ang Open Rattle nagsugod gikan sa [Rattle sa Anthropic](https://github.com/anthropics/rattle) ug gitipigan ang tanang anaa niini. Ang talaan nag-ihap sa andam nga feature sa duha; anaa usab sa [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Giihap batok sa among kaugalingong listahan sa feature, giplano man o wala. Kadaghanan sa among gidugang na-test, wala pa napamatud-an.

<!-- original:end -->

## Suporta sa plataporma

Pila na sa Rattle ang andam, giihap: ang 25/150 kay 25 sa 150, berde ang total. Ang matag feature adunay kaugalingong linya ug mga checkpoint: ang mga talaan sa UI nagpakita sa matag gesture, butones ug menu sa matag plataporma, ug ang mga listahan sa ubos nagngalan sa test sa matag andam nga feature; ang [ROADMAP.yaml](../../ROADMAP.yaml) nagpasabot sa mga lebel sa pruweba A1 hangtod A3. Ang parehas nga talaan anaa sa [openrattle.org](https://openrattle.org/#support). Duha gihimo gikan sa [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) sa `main` ug nagsunod niini sa kaugalingon: ang feature mahimong berde pipila ka minuto human masulod ang pull request nga nakahuman niini.

<!-- support:start -->

🟢 Andam: nakab-ot ang tanang checkpoint · 🟡 Moabot: ang 25/150 nagpasabot 25 sa 150 ang nakab-ot · 🔴 Wala giplano · ⚪ Dili angay

**Mga operating system ug processor**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Front-end ug UI: matag function sa matag plataporma**

**Pila ka trabaho, giihap**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Mouse, trackpad ug stylus**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

Ang iPad, Android nga telepono ug tablet modawat og mouse o trackpad sama sa computer; ang iPhone magpakita lang og pointer uban sa AssistiveTouch nga setting. Mga tinubdan: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input sa dakong screen](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Touchscreen**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

Ang macOS anaa dinhi kay ang touchscreen nga Mac nagsugod pagbaligya niadtong Nobyembre 2026; sa ubang Mac kining mga linya nagkinahanglan og iPad pinaagi sa Sidecar. Mga tinubdan: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Keyboard, teksto ug clipboard**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Ang mga shortcut sulod sa app molihok usab sa iPhone, iPad ug Android nga adunay pisikal nga keyboard. Ang global nga shortcut, nga molihok samtang lain nga app ang naa sa atubangan, usa ka feature sa desktop: wala kami nakakita og iOS nga tawag alang niini, ug sa Android ang accessibility service ra ang makakita sa mga yawe sa ubang app. Mga tinubdan: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, mga shortcut sa keyboard](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Mga field sa porma**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Pag-scroll ug layout**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Mga menu, dialog ug popup**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Andam nga mga component**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Hitsura, media ug lihok**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Accessibility ug mga pinulongan**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Mga component**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Mga signal ug kahimtang**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Async nga trabaho ug mga timer**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Mga panid ug routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Mga web page**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Mga serbisyo sa server**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Mga app sa desktop o telepono**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

Ang iPad ug Android moabli usab og daghang window sa usa ka app, ug ang iPadOS 26 adunay menu bar alang sa mga app. Ang vibration naglangkob sa Vibration API sa web (dili tanang browser), sa trackpad sa Mac, ug sa mga Windows device nga adunay niini. Mga tinubdan: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Mga tool sa developer**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Imprastraktura: pagpadagan ug deploy**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Imprastraktura: storage, database, queue ug AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Imprastraktura: usa ra ka provider ang nagtanyag**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Pag-sign in, account ug cloud storage**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

Ang n/a nagpasabot nga ang kaugalingong docs sa provider walay gipakita nga maong serbisyo. Ang GitHub, Amazon ug X walay gihatag nga identity token sa user, busa mangutana ang Rattle sa ilang API kung kinsa ang ni-sign in. Ang Amazon ug LinkedIn walay gidokumento nga paagi aron bawion sa app ang sign-in niini. Gisubay ang trabaho sa #70. Mga tinubdan: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Chips, Python ug PyTorch: pag-compile ug pagpadagan**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Ang mubong mga pulong nagngalan sa tool sa vendor nga gigamit sa Rattle. Ang Python ug PyTorch dili chip: ang ilang kolum nagsulti kung giunsa pag-abot niana sa code nga gisulat alang niini. Ang RISC-V usa ka processor, busa direkta modagan ang programa niini ug walay kopyahon ngadto niini. Gisubay ang trabaho sa #22 alang sa GPU, #24 alang sa TPU, Trainium ug Inferentia, #14 alang sa RISC-V ug #26 alang sa Python ug PyTorch. Mga tinubdan: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Chips, Python ug PyTorch: kompyutasyon, modelo ug daghang chip**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

Ang TPU, Trainium ug Inferentia walay gipatik nga instruction set, busa maabot sila sa Rattle pinaagi sa StableHLO ug sa ilang kaugalingong compiler. Mga tinubdan: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch sa Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Chips, Python ug PyTorch: mga tool, test ug pruweba**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Ang compiler, driver ug chip sa vendor gisaligan, wala napamatud-an.

**Sa tibuok stack**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Pinulongan: matag function**

**Andam**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Moabot**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Wala giplano**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Core library: matag function**

**Andam**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Moabot**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Compiler: matag function**

**Andam**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Moabot**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Wala giplano**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Mga pruweba: matag function**

**Andam**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Moabot**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Mga tool: matag function**

**Andam**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Moabot**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Back-end ug server: matag function**

**Andam**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Moabot**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud ug imprastraktura: matag function**

**Andam**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Moabot**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, accelerator ug Python: matag function**

**Andam**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Moabot**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Maayong lugar nga makatabang

| Bahin | Mga pananglitan | Kinahanglan itukod ang Rattle? |
|---|---|---|
| Dokumentasyon | Typo, dili klaro nga lakang, dugang pananglitan sa giya | Dili |
| Mga tool sa AnTT | `antt-lsp`, formatter, mga mensahe sa sayop | Dili, ang AnTT matukod sa Cargo |
| Mac | Tukora ug i-cache ang AnTT sa Apple silicon: [unsaon](../../antt/docs/building-on-macos.md) | Dili |
| Pruweba ug pananglitan | Bag-ong gisusi nga programa sa [mga pananglitan](../../rattle/examples) | Oo |
| Compiler ug library | Diagnostic sa sayop, function sa library nga may kontrata | Oo |
| Research | Ang [bukas nga pangutana](../../README.md#open-questions) sa ubos | Abli una og issue |

Sa Mac, sugdi sa [AnTT](../../antt/docs/building-on-macos.md): matukod sa ubos sa napulo ka minuto. Ang tibuok Rattle compiler matukod sa x86-64 Linux ug modugay og mga oras; sa Mac, molihok ang x86-64 Linux sa virtual machine. Ang mga tumong mao ang Linux, macOS, Windows, iOS, Android, web, ARM64, RISC-V ug GPU. Ang [roadmap](../../ROADMAP.yaml) adunay tracking issue sa matag usa.

## Giunsa namo pagtrabaho

- Gidawat ang tanang amot, bisan kinsa o unsa ang misulat niini. Kung mitabang ang LLM, isulti. Mangutana ang PR template.
- Ikaw ang responsable sa imong PR. Andam sa pagpasabot niini.
- Gisusi sa AnTT ang mga pruweba, busa ang pruweba nga nakapasar balido, bisan giunsa kini pagsulat.
- Ang mga kausaban sa [gisaligang base](../../CONTRIBUTING.yaml) makadawat og mabinantayong review sa tawo, kay ang sayop didto makapalusot og bakak nga pruweba.
- Pagmaayo. Daghan dinhi ang bag-o sa pormal nga beripikasyon. Ang [mga sumbanan sa komunidad](../../.github/CODE_OF_CONDUCT.md) nagsulti kung unsa ang gusto namong makita, unsa ang dili, ug giunsa pagsulti kanamo kung adunay masayop.

---

*Ang nahibilin niining README gikan sa upstream nga proyekto ug naghulagway sa Rattle sumala sa gipagawas sa Anthropic.*

> [!WARNING]
> Ang Rattle wala pa na-review sa seguridad ug dili angay gamiton sa deployment o sa pagsusi og dili kasaligan o malisyosong code.

Ang Rattle usa ka pinulongan nga sama sa Rust nga adunay dependent types, nga may mosunod nga tumong:

- **Pagkahusto**: Gitugotan sa Rattle nga ma-verify ang mga kinatibuk-ang programa gikan sa sinugdanan hangtod sa katapusan, hangtod sa mga byte sa executable sa target nga processor. Apil ang memory safety pinaagi sa mga invariant, apan moabot sa pagpamatuod sa functional correctness sa dagkong programa, ug klaro nga nagpahayag sa mga pangagpas bahin sa palibot.
- **Paspas nga pag-compile**: Tumong sa Rattle ang debug build nga 10x mas paspas kay sa Rust ug paspas nga incremental build, ubos sa 100ms gikan sa edit ngadto sa binary sa incremental mode.
- **Paspas nga binary**: Makapahayag ang Rattle og pangatarungan sama sa Rust ug haom sa ubos-lebel nga pagprograma sa sistema, gikan sa kernel sa operating system ug driver hangtod sa runtime sa pinulongan ug distributed system. Adunay bug-os nga verified, self-hosting nga O3 back end nga nakigkompetensya sa LLVM O3.

Gihimo ang Rattle aron matukod ang praktikal nga kinatibuk-ang sistema nga may lig-on nga garantiya sa pagkahusto ug gamay nga gisaligang codebase. Gidisenyo ang Rattle aron motubo ngadto sa dagkong codebase ug sa nagkataas nga abilidad sa mga modelo, diin ang mas maalamon nga modelo makatabang pagpamatuod sa komplikado nga implementasyon nga awtomatiko. Nagtuo kami nga kung LLM ang mosulat sa kadaghanan sa code, ang pormal nga beripikasyon usa ka importanteng teknolohiya aron matukod ang husto ug luwas nga sistema.

Kining repositoryo adunay daghang dagkong bahin:

| Direktoryo | Sulod |
|---|---|
| [`rattle/`](../../rattle/README.md) | Ang pinulongan nga Rattle: compiler, program logic, core library, mga pananglitan |
| [`antt/`](../../antt/README.md) | AnTT, ang dependent type logic ug proof assistant alang sa spec ug pruweba |
| [`x86-model/`](../../x86-model/README.md) | Pormal nga modelo sa x86 processor ug sa Linux interface sa Lean ug AnTT |

## Kinatibuk-ang pagtan-aw

Ang mga function sa Rattle adunay `requires` ug `ensures` nga kontrata nga gipahayag sa AnTT. Pananglitan, kining [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) access function wala mosusi sa utlanan, kay ang matag nagtawag nagpamatuod nga ang index anaa sulod sa utlanan.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Ang Rattle adunay bug-os nga gihubit nga pormal nga semantics sa MIR, usa ka tunga-tunga nga representasyon sa compiler, ug ang functional specification gipataas ngadto sa mga obligasyon sa pruweba sa MIR. Dayon ang compiler mopaubos sa MIR ngadto sa x86 Linux binary pinaagi sa verified nga back end, nga ang matag usa kinahanglan mopamatuod nga gipreserbar niini ang semantics sa source program. Tungod kay wala pay gihubit nga semantics ang surface language, gisaligan ang front end nga mo-compile sa Rattle source ngadto sa MIR.

Ang compiler mismo [gi-bootstrap direkta gikan sa AnTT](../../rattle/README.md#bootstrapping). Dugang sa among [threat model](../../rattle/docs/THREAT_MODEL.md).

## Mga demonstrasyon

### Rattle

- Usa ka [verified nga compiler](../../rattle/examples/exprc/README.md) gikan sa gamayng expression language ngadto sa x86 executable. Ang spec niini usa ka yano nga interpreter, ug usa ra ka linya ang theorem: kung i-load ug padaganon sa Linux ang mga byte nga gipagula niini, iimprinta niini ang gibalik sa interpreter.
- Usa ka [verified nga zlib](../../rattle/examples/zlib/README.md) nga mo-decompress sa kompletong file mga 1.5x mas paspas kay sa libdeflate, ang pinakapaspas nga unverified library sa among unang benchmark. Tulo ka implementasyon motuman sa parehas nga 500-linya nga spec, ug bisan ang inline AVX-512 assembly napamatud-an.
- Usa ka [verified nga ray tracer](../../rattle/examples/ray_tracer/README.md): napamatud-an gikan sa physics sa real numbers hangtod sa floating-point error, SIMD ug threads. Ang spec niini probable nga moduol sa rendering equation, ug ang implementasyon nakigkompetensya sa industriyal nga ray tracer sa milyon-milyon nga porma (unang resulta).

### AnTT

- [Hapit tanan sa Lean Mathlib](../../antt/mathlib/README.md) isip AnTT library: kapin sa 230,000 ka theorem nahubad ug nasusi.
- [Kasamtangang Lean nga pruweba sa Extended Riemann Hypothesis](../../antt/mathlib/README.md), base sa pruweba ni Levent Alpöge, giformalisar uban sa Claude, gihubad ngadto sa 1.4 GB nga AnTT proof term ug nasusi. Ang parehas nga checker nga mosusi sa imong Rattle program moabot sa research nga matematika. Timan-i nga wala pa kini nga pruweba miagi sa peer review.

### Pormal nga modelo sa x86 processor

- [Mo-boot ang Linux sulod sa modelo](../../x86-model/x86-examples/README.md), gikan sa reset hangtod sa shell sa upat ka processor. Makaboot pa gani kini og laing Linux sa virtual machine. Ang modelo mapadagan (sa Lean) ug igo nga kompleto aron modagan ang tinuod nga kernel.
- [Kompletong userspace program](../../x86-model/x86-examples/README.md) sama sa GCC, Python, Java nga may JIT, nginx ug Doom molihok. Bisan ang Lean molihok sulod sa modelo, mosusi sa pruweba bahin sa modelo mismo samtang nagdagan niini.
- Usa ka Lean nga katumbas sa Rattle demo, [verified nga compiler alang sa gamayng expression language sa Lean](../../x86-model/x86-demo/README.md), nagpakita kung giunsa pagpamatuod ang programa batok sa modelo.

## Pagsugod

- Aron makasulat og sistema sa Rattle, [tukora ang compiler](../../rattle/README.md#building-from-source) ug basaha ang [giya](../../rattle/docs/GUIDE.md).
- Aron makakat-on sa AnTT, basaha ang [pasiuna](../../antt/docs/primer.md).
- Aron magtrabaho uban sa AI model, hatagi kini sa [skills](../../skills). Nagsunod kini sa Agent Skills standard, busa makopya sa skills directory sa imong tool.
- Aron mapadagan ang binary sa modelo sa x86 processor, sunda ang [instruksyon sa pag-build](../../x86-model/README.md#building) niini ug tan-awa ang [demo program](../../x86-model/x86-examples/README.md).

## Mga nota sa seguridad

Ang [threat model](../../rattle/docs/THREAT_MODEL.md) naglista sa gisaligang base ug nahibaloan nga kakulangan. Ang [AnTT README](../../antt/README.md#trusted-base) naghulagway sa gisaligang base sa proof checker.

- Ang AnTT ug Rattle pareho adunay nahibaloan nga kakulangan ug lagmit daghan pa. Palihug ayaw gamita sa produksyon.
- Ang kasamtangang bootstrap toolchain sa Rattle nagsalig sa unverified AnTT, nga nagsalig sa Rust toolchain. Tungod kay ang `rattle` executable statically nag-link sa AnTT ug musl, ang mga theorem bahin sa Rattle compiler dili eksakto nga magamit niini.
- Ang among pruweba matapos sa modelo sa x86 ug Linux nga wala napamatud-an, na-test lang, nga matinud-anon sa tinuod. Naghimo kini og pangagpas bahin sa palibot nga walay mosusi sa pagdagan. Pananglitan, giagpas nga walay bug ang processor ug kernel, walay naka-attach nga debugger, ug walay (apil ang programa mismo) mosulat sa memorya niini pinaagi sa `/proc`. Tan-awa ang [overview sa threat model](../../rattle/docs/THREAT_MODEL.md#the-machine) ug bug-os nga listahan sa pangagpas alang sa [Linux](../../x86-model/x86-user/docs/CLAIM.md) ug sa [processor](../../x86-model/x86/docs/CLAIM.md).
- Ang beripikasyon dili manalipod kanimo batok sa hostile nga build file o gi-poison nga cache. Ayaw ipaambit ang AnTT o Bazel cache sa mga tawo o trabaho nga wala nimo saligi.
- Walay garantiya ang Rattle bahin sa programa nga gitukod nga walay pruweba.
- Ang mga script sa `tools` ug `tests` alang lamang sa kasaligan nga input.

## Bukas nga mga pangutana

- **Mga epekto**: ang spec makasulti kung unsang syscall ang buhaton sa function, ug kung mahimo ba kining mo-panic o dili matapos, apan ang matag pahayag adunay kaugalingong mekanismo. Mahiusa ba kini sa surface language pinaagi sa effect system?
- **Kabasahan sa spec**: unsaon paghimo sa spec nga masabtan sa magbabasa nga wala kahibalo sa AnTT? Ug unsaon pagdisenyo og "success sink" aron modawat og tactic?
- **Pagpamatuod og deadlock-freedom uban sa stack ug heap allocation**: ang semantics sa Rattle nagmodelo sa stack ug heap overflow, apan wala pa maghatag og paagi sa paglikay. Giunsa pagpakita sa resource limit sa spec, ug giunsa pagpasa sa optimizing back end?
- **Pagpamatuod sa liveness ug constant time**: mapamatud-an ang termination, apan dili mapakita ang liveness o mga kabtangan sa seguridad nga naghisgot og oras ug side channel.
- **Pagpamatuod sa FFI**: ang tawag sa C makakuha og spec nga gipahayag isip axiom, ug walay theorem nga naglangkob sa resulta nga binary. Aduna bay gaan nga paagi sa pagkonektar sa theorem tali sa mga pinulongan?
- **Rattle alang sa kernel programming**: haom ang Rattle alang sa kasaligan nga kernel programming, apan nagkinahanglan og standalone target, hardware model, ug assembly snippet nga dili mosunod sa calling convention.
- **Dugang target**: giunsa namo pagpamatuod sa library crate sa daghang build configuration ug operating system? Karon x86-64 Linux nga walay glibc lang ang gisuportahan.
- **Pagpadako sa beripikasyon**: karon usa ra ka Linux userspace protocol ang gi-verify sa Rattle. Giunsa pag-abot sa theorem bahin sa dagkong distributed system?
- **Hinay-hinay nga pagsagop**: unsaon pagpasayon sa hinay-hinay nga pagsagop sa Rattle ngadto sa kasamtangang Rust crate graph, ug gikan sa ubang ecosystem sama sa JavaScript, JVM ug .NET?
- **Tooling ug package management**: karon ang Rattle nagtuo sa layout nga sama sa monorepo nga gidumala sa Bazel ug walay package registry.

## Pag-ila

Ang Rattle gitukod sa mga dekada sa trabaho sa komunidad sa pinulongan sa pagprograma. Dako among utang sa:

- **Rust**: ang syntax, type system, MIR ug core library sa Rattle nagsunod sa Rust, ug ang among borrow checker nagsunod sa Polonius. Ang disenyo sa pinning gikan sa sinulat ni withoutboats, ilabina ang Pinned Places (withoutboats, 2024).
- **RustBelt ug mga kaliwat niini**: ang among program logic base sa Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) ug sa extension niini (Gäher et al., OOPSLA 2026), ug Nola (Matsushita et al., PLDI 2025).
- **Semantics**: ang among MIR semantics nagsalig sa MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) ug VIP (Lepigre et al., POPL 2022).
- **Termination ug deadlock-freedom**: among gisunod ang Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) ug Ghost Signals (Reinhard et al., CAV 2021).
- **Verified nga compilation**: ang among pruweba sa back end nagsunod sa mga papel sa CompCert (Leroy, CACM 2009) ug Concurrent CompCert (Cuellar et al., Princeton TR 2020), ug Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Compiler ug runtime**: among gisagop ang paagi sa Swift sa generics, daghang optimization sa LLVM, ang data-oriented nga disenyo sa Zig compiler ug ang disenyo sa Mimalloc allocator (Leijen et al., APLAS 2019).
- **Type logic**: ang AnTT nag-implementar sa Cartesian cubical type theory (Angiuli et al., MSCS 2021) nga may higher inductive types (Cavallo et al., POPL 2019). Base sa cooltt, redtt, Agda, ug sa cctt ug smalltt ni András Kovács, ug ang library niini nagsunod sa Lean ug Mathlib.
- **Pagmodelo sa processor ug memorya**: nag-implementar kami og standard nondeterministic operational semantics nga naghulagway sa x86 processor. Ang instruction semantics base sa manwal sa Intel ug AMD, ug sa synthesis gikan sa naobserbahan nga test data sama sa Stratified Synthesis (Heule et al., PLDI 2016). Gimodelo namo ang x86-TSO nga memorya (Sewell et al., CACM 2010).

Alang sa bug-os nga listahan, tan-awa ang [related work sa Rattle](../../rattle/RELATED_WORK.md), ang [reference sa AnTT](../../antt/docs/sources.md) ug [notice](../../NOTICE).

## Salamat

Salamat, [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) ug [Latchkey](https://latchkey.dev), sa pagsuporta sa Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Lisensya

Copyright 2026 Anthropic PBC

Gawas kung ang `NOTICE` o ang lisensya sa file o direktoryo magsulti og lain, ang code ubos sa [Apache License 2.0](../../LICENSE). Ang [`NOTICE`](../../NOTICE) naglista sa mga pahibalo sa trabaho sa ikatulong partido.
