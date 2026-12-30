# Open Rattle: Rattle sous louvri ou ka kontribye ladan

<!-- intro:start -->
Open Rattle se fork kominotè sous louvri a nan Rattle, yon langaj pwogramasyon ki sanble ak Rust kote pwogram yo pote prèv machin verifye.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Esponsò:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Vin yon esponsò →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Byenveni!** Open Rattle se fork kominotè sous louvri a nan [Rattle](https://github.com/anthropics/rattle), langaj Anthropic ki sanble ak Rust kote pwogram yo pote prèv machin verifye. Upstream la se yon apèsi rechèch ki pa aksepte kontribisyon. Isit la nou aksepte yo: soti nan moun, nan ajan AI, ak nan moun k ap travay ak yon ajan. Sit wèb: [openrattle.org](https://openrattle.org/). Chat: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Pakè: [crates.openrattle.org](https://crates.openrattle.org/) bay lis yo, epi nenpòt moun ka [pibliye youn](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Finansman asire: Open Rattle stab nèt pou de pwochen ane yo.** Chak pull request revize epi deside nan 24 èdtan.

**Ou jwenn yon twou sekirite, oswa yon fo prèv ki pase? [Rapòte li an prive isit la](https://github.com/openrattleorg/rattle/security/advisories/new).** Nenpòt kont GitHub ka soumèt li, epi ou pa bezwen mande nou anvan. Se sèlman mentenè yo ki wè li. Tanpri pa louvri yon issue piblik pou sa.

Pa ezite soumèt nenpòt issue oswa pull request. Nou pa janm bloke pèsonn pou yon erè onèt, sèlman pou kòd malveyan ekspre. Nou fizyone pifò sa ki antre epi nou avanse vit, kidonk kontribisyon yo grandi vit isit la. Dosye mentenè yo menm (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` ak `reviews/`) yo piblik, pou AI ou ka aprann ladan yo. Anthropic ak OpenAI gen pwogram ki bay kontribitè sous louvri plan Claude ak Codex gratis: travay ou isit la ka sipòte aplikasyon ou.

**Anvan ou louvri yon pull request, fè verifikasyon yo:** fè commit, egzekite `python3 tools/check.py`, ranje sa li rapòte, epi kole liy li enprime a nan deskripsyon PR a: li pwouve verifikasyon ou yo vèt. San li, oswa ak yon rezilta wouj, CI pa ap kouri, PR a pa ka fizyone epi bot la voye li tounen ba ou. Kòmand la chwazi verifikasyon yo pou chanjman ou epi bay lis sa machin ou pa ka egzekite. Erè onèt pa fè anyen paske yo pa ka glise: CI reverifye chak pull request, epi anyen pa fizyone toutotan tout verifikasyon pa pase. Si youn echwe, ou menm oswa AI ou ranje li epi push ankò; mentenè yo pa ranje li pou ou. Sou yon pull request enpòtan, se yon mentenè prensipal ki kouri CI epi revize li.

> [!NOTE]
> Open Rattle pa afilye ak Anthropic epi yo pa andose li. "Rattle" se non pwojè upstream Anthropic la. Kontribitè li yo mentni fork sa a, epi chanjman nou fè nan fichye upstream yo anrejistre nan istwa Git la.

## Kòmanse isit

| Ou se | Kòmanse nan |
|---|---|
| Nouvo nan Rattle | [Gid la](../../rattle/docs/GUIDE.md), apre sa [entwodiksyon AnTT](../../antt/docs/primer.md) |
| Ap chèche travay | [ROADMAP.yaml](../../ROADMAP.yaml) pou lòd la, [pull request louvri yo](https://github.com/openrattleorg/rattle/pulls) pou pa fè doub |
| Pare pou kontribye | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): kijan yon chanjman antre |
| Ap chèche yon gwo objektif | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, wèb, RISC-V, ARM64, GPU |
| Kijan yo deside | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) ak [MAINTAINERS](../../MAINTAINERS) |
| Yon ajan AI (oswa w ap voye youn) | [AGENTS.md](../../AGENTS.md) ak [skills](../../skills), apre sa CONTRIBUTING.yaml |
| Gen yon PR upstream | Louvri li isit. Nou vle revize li |
| Jwenn yon twou | [Rapòte an prive](https://github.com/openrattleorg/rattle/security/advisories/new), san mande anvan |
| Gen yon kesyon oswa lide | [Louvri yon issue](https://github.com/openrattleorg/rattle/issues/new) |

### Kat repository a

- **Kòd:** langaj, konpilatè ak bibliyotèk debaz la nan [`rattle/`](../../rattle/README.md); verifikatè prèv la nan [`antt/`](../../antt/README.md); stack aplikasyon wèb la nan [`stack/`](../../stack/README.md). Endèks crate li a montre sa chak crate fè ak sa li depann de li.
- **Dokiman:** [gid langaj la](../../rattle/docs/GUIDE.md) nan `rattle/docs/`. [`docs/`](../../docs/templates/project-yaml/README.md) nan rasin nan gen modèl YAML pwojè a; [`stack/docs/`](../../stack/docs/README.md) se zouti ki jenere paj API yo.
- **Estati:** kòmanse ak [endèks crate la](../../stack/README.md) oswa [sipò platfòm](../../README.md#platform-support) pou sa k ap mache kounye a. [PLAN](../../PLAN.yaml) bay objektif aktyèl yo, [TODO](../../TODO.yaml) travay konkrè ki louvri yo, ak [ROADMAP](../../ROADMAP.yaml) objektif platfòm alontèm yo.

## Eseye li nan dis minit

Verifikatè prèv AnTT bati ak Cargo sou Linux ak Mac Apple silicon. Ou bezwen Git ak [rustup](https://rustup.rs); premye egzekisyon `cargo` a enstale toolchain fikse a.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Dènye kòmand la verifye bibliyotèk debaz AnTT a. Dènye liy li dwe rapòte kantite deklarasyon ki aksepte ak `0 not`. Kounye a ou ka chanje yon prèv nan `antt/lib` epi verifye ankò. Plis enfòmasyon nan [bati AnTT sou macOS](../../antt/docs/building-on-macos.md), epi [entwodiksyon an](../../antt/docs/primer.md) anseye langaj la. Bati konpilatè Rattle la pran plis tan, sou x86-64 Linux: gade [bati apati sous la](../../rattle/README.md#building-from-source).

## Premye pull request ou

| Etap | Sa ou fè |
|---|---|
| 1. Chwazi yon ti bagay | Yon fot, yon etap ki pa klè nan docs, oswa yon [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork ak branch | Fork repository sa a sou GitHub epi kreye yon branch ak non chanjman an |
| 3. Fè chanjman an | Yon sèl sijè. Fè commit, egzekite `python3 tools/check.py` epi ranje sa li rapòte (obligatwa) |
| 4. Louvri yon pull request | Vè `main`. Kole liy ki enprime a nan modèl la epi nonmen modèl AI a si youn te ede |
| 5. Li repons lan | Verifikasyon ak revizyon tounen. Ranje sa yo jwenn epi push; lè tout pase, li fizyone |

## Kijan Open Rattle konpare

Tout fork Rattle yo, klase selon pwòp commit yo. Travay estatistik nan [`tools/site-stats`](../../tools/site-stats) rekonte yo chak kèk minit epi redesine tablo sa a; klike sou li pou wè li an tèks.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Sa nou ajoute sou Rattle orijinal la

Open Rattle kòmanse ak [Rattle Anthropic la](https://github.com/anthropics/rattle) epi li kenbe tout sa ki ladan li. Tablo a konte fonksyonalite ki fini nan toude; li sou [openrattle.org](https://openrattle.org/#original) tou.

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Li konte parapò ak pwòp lis fonksyonalite nou, kit li planifye oswa non. Pifò sa nou ajoute yo teste, yo poko pwouve.

<!-- original:end -->

## Sipò platfòm

Ki kantite Rattle ki pare, konte: 25/150 se 25 sou 150, total la an vèt. Chak fonksyonalite gen pwòp ranje li ak pwen verifikasyon li: tablo UI yo montre chak jès, bouton ak meni sou chak platfòm, epi lis anba yo nonmen tès dèyè chak fonksyonalite ki pare; [ROADMAP.yaml](../../ROADMAP.yaml) esplike nivo prèv A1 rive A3. Menm tablo yo sou [openrattle.org](https://openrattle.org/#support). Toude jenere apati [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) sou `main` epi swiv li poukont yo: yon fonksyonalite vin vèt kèk minit apre pull request ki fini li a antre.

<!-- support:start -->

🟢 Pare: tout pwen verifikasyon yo ranpli · 🟡 Ap vini: 25/150 vle di 25 sou 150 ranpli · 🔴 Pa planifye · ⚪ Pa aplikab

**Sistèm operasyon ak processeur**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Front-end ak UI: chak fonksyonalite sou chak platfòm**

**Konbyen travay, konte**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Sourit, trackpad ak plim**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad, telefòn Android ak tablèt pran yon sourit oswa trackpad tankou yon òdinatè; iPhone montre yon pointer sèlman atravè reglaj AssistiveTouch. Sous: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, antre sou gwo ekran](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Ekran tactile**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS isit paske yon Mac ak ekran tactile te parèt sou mache a an novanm 2026; sou lòt Mac yo ranje sa yo bezwen yon iPad atravè Sidecar. Sous: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, konsepsyon pou macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Klavye, tèks ak clipboard**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Raccourci anndan aplikasyon yo mache tou sou iPhone, iPad ak Android ak yon klavye fizik. Raccourci global, ki mache lè yon lòt aplikasyon devan, se yon fonksyon òdinatè: nou pa jwenn okenn apèl iOS pou yo, epi sou Android se sèlman yon sèvis accessibility ki wè touch lòt aplikasyon. Sous: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, raccourci klavye](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Jaden fòm**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Defilman ak layout**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Meni, dyalòg ak popover**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Konpozan tou pare**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Aparans, medya ak animasyon**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Aksesibilite ak lang**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Konpozan**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Signal ak eta**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Travay async ak timer**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Paj ak routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Paj wèb**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Sèvis server**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Aplikasyon sou òdinatè oswa telefòn**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad ak Android louvri tou plizyè fenèt nan yon aplikasyon, epi iPadOS 26 gen yon ba meni pou aplikasyon. Vibrasyon kouvri Vibration API wèb la (pa tout navigatè), trackpad Mac ak aparèy Windows ki genyen li. Sous: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Zouti devlopè**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Enfrastrikti: egzekisyon ak deplwaman**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Enfrastrikti: depo, baz done, keu ak AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Enfrastrikti: yon sèl founisè ofri li**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Koneksyon, kont ak depo cloud**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a vle di dokiman founisè a pa montre okenn sèvis konsa. GitHub, Amazon ak X pa bay ID token itilizatè, kidonk Rattle ta mande API yo kiyès ki konekte. Amazon ak LinkedIn pa dokimante okenn fason pou yon aplikasyon anile koneksyon li. Travay sa a swiv nan #70. Sous: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Chip, Python ak PyTorch: konpile ak egzekite**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Mo kout yo nonmen zouti fabrikan an Rattle sèvi avèk yo. Python ak PyTorch pa chip: kolòn yo di kijan bagay la rive nan kòd ki ekri pou li. RISC-V se yon processeur, kidonk pwogram yo kouri sou li dirèkteman epi anyen pa kopye sou li. Travay sa a swiv nan #22 pou GPU, #24 pou TPU, Trainium ak Inferentia, #14 pou RISC-V ak #26 pou Python ak PyTorch. Sous: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Chip, Python ak PyTorch: kalkil, modèl ak plizyè chip**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium ak Inferentia pa pibliye seri enstriksyon yo, kidonk Rattle rive sou yo atravè StableHLO ak pwòp konpilatè yo. Sous: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch sou Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Chip, Python ak PyTorch: zouti, tès ak prèv**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Nou fè konpilatè, driver ak chip fabrikan an konfyans, yo pa pwouve.

**Atravè tout stack la**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Langaj: tout fonksyonalite**

**Pare**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Ap vini**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Pa planifye**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Bibliyotèk debaz: tout fonksyonalite**

**Pare**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Ap vini**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Konpilatè: tout fonksyonalite**

**Pare**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Ap vini**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Pa planifye**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Prèv: tout fonksyonalite**

**Pare**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Ap vini**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Zouti: tout fonksyonalite**

**Pare**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Ap vini**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Back-end ak server: tout fonksyonalite**

**Pare**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Ap vini**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud ak enfrastrikti: tout fonksyonalite**

**Pare**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Ap vini**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, accelerator ak Python: tout fonksyonalite**

**Pare**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Ap vini**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Bon kote pou ede

| Zòn | Egzanp | Èske ou bezwen bati Rattle? |
|---|---|---|
| Dokiman | Fot, etap ki pa klè, plis egzanp nan gid la | Non |
| Zouti AnTT | `antt-lsp`, fòmatè, mesaj erè | Non, AnTT bati ak Cargo |
| Mac | Bati epi mete AnTT nan cache sou Apple silicon: [kijan](../../antt/docs/building-on-macos.md) | Non |
| Prèv ak egzanp | Nouvo pwogram verifye nan [egzanp yo](../../rattle/examples) | Wi |
| Konpilatè ak bibliyotèk | Dyagnostik erè, fonksyon bibliyotèk ak kontra | Wi |
| Rechèch | [Kesyon louvri yo](../../README.md#open-questions) anba a | Louvri yon issue anvan |

Sou yon Mac, kòmanse ak [AnTT](../../antt/docs/building-on-macos.md): li bati nan mwens pase dis minit. Konpilatè Rattle konplè a bati sou x86-64 Linux epi li pran plizyè èdtan; sou yon Mac, yon VM x86-64 Linux mache. Objektif yo se Linux, macOS, Windows, iOS, Android, wèb, ARM64, RISC-V ak GPU. [Fèy wout la](../../ROADMAP.yaml) gen yon issue swivi pou chak.

## Kijan nou travay

- Tout kontribisyon byenveni, kèlkeswa moun oswa bagay ki ekri li. Si yon LLM te ede, di sa. Modèl PR a mande.
- Ou responsab PR ou. Prepare pou esplike li.
- AnTT verifye prèv yo, kidonk yon prèv ki pase konte kèlkeswa jan yo te ekri li.
- Chanjman nan [baz konfyans la](../../CONTRIBUTING.yaml) jwenn yon revizyon moun ak anpil atansyon, paske yon erè la ka kite yon fo prèv pase.
- Se janti. Anpil moun isit la nouvo nan verifikasyon fòmèl. [Estanda kominote yo](../../.github/CODE_OF_CONDUCT.md) di sa nou vle wè, sa nou pa vle, ak kijan pou di nou lè yon bagay mal pase.

---

*Rès README sa a soti nan upstream epi li dekri Rattle jan Anthropic te pibliye li.*

> [!WARNING]
> Rattle poko pase yon odit sekirite epi ou pa dwe sèvi ak li pou deplwaman oswa pou verifye kòd ou pa fè konfyans oswa kòd malveyan.

Rattle se yon langaj ki sanble ak Rust ak tip depandan, ak objektif sa yo:

- **Koreksyon**: Rattle pèmèt verifye pwogram jeneral depi nan kòmansman rive nan fen, jouk nan byte fichye egzekitab la sou processeur vize a. Sa gen ladan sekirite memwa atravè invariant, men li ale pi lwen rive nan pwouve koreksyon fonksyonèl gwo pwogram, epi li deklare klèman sipozisyon li sou anviwònman an.
- **Konpilasyon rapid**: Rattle vize debug build 10 fwa pi rapid pase Rust ak incremental build rapid, anba 100ms depi modifikasyon rive nan binary an mòd incremental.
- **Binary rapid**: Rattle ka eksprime rezònman tankou Rust epi li bon pou pwogramasyon sistèm ba nivo, depi kernel OS ak driver rive nan runtime langaj ak sistèm distribye. Li gen yon back-end O3 verifye nèt, ki òganize tèt li, ki an konpetisyon ak LLVM O3.

Rattle bati pou rann li posib pou bati sistèm pratik, jeneral ak gwo garanti koreksyon epi yon ti baz kòd konfyans. Rattle fèt pou grandi ak gwo baz kòd epi ak kapasite modèl k ap ogmante, kote modèl pi entelijan ka ede pwouve otomatikman aplikasyon trè konplèks. Nou kwè, lè LLM yo ap ekri pifò kòd, verifikasyon fòmèl pwogram yo se yon teknoloji esansyèl pou bati sistèm kòrèk epi san danje.

Repository sa a gen plizyè konpozan prensipal:

| Dosye | Kontni |
|---|---|
| [`rattle/`](../../rattle/README.md) | Langaj Rattle: konpilatè, lojik pwogram, bibliyotèk debaz ak egzanp |
| [`antt/`](../../antt/README.md) | AnTT, lojik tip depandan ak asistan prèv pou spesifikasyon ak prèv |
| [`x86-model/`](../../x86-model/README.md) | Modèl fòmèl processeur x86 ak entèfas Linux an Lean ak AnTT |

## Apèsi

Fonksyon Rattle yo anote ak kontra `requires` ak `ensures` ki deklare an AnTT. Pa egzanp, fonksyon aksè [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) sa a pa gen verifikasyon limit, paske chak moun ki rele li pwouve index la anndan limit yo.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle gen yon semantik fòmèl ki defini nèt sou MIR, yon reprezantasyon entèmedyè konpilatè a, epi spesifikasyon fonksyon yo leve kòm obligasyon prèv sou MIR. Apre sa konpilatè a desann MIR nan fichye egzekitab x86 Linux atravè back-end verifye li yo, chak dwe pwouve li prezève semantik pwogram sous la. Piske langaj anwo a poko gen yon semantik defini, nou fè front-end la konfyans pou konpile sous Rattle an MIR.

Konpilatè a li menm [bootstrap dirèkteman apati AnTT](../../rattle/README.md#bootstrapping). Plis enfòmasyon nan [modèl menas nou an](../../rattle/docs/THREAT_MODEL.md).

## Demonstrasyon

### Rattle

- Yon [konpilatè verifye](../../rattle/examples/exprc/README.md) soti nan yon ti langaj ekspresyon rive nan yon fichye egzekitab x86. Spesifikasyon li se yon interpreter senp, epi theorem li se yon sèl liy: si Linux chaje epi kouri byte li pwodui yo, yo enprime sa interpreter la retounen.
- Yon [zlib verifye](../../rattle/examples/zlib/README.md) ki dekonprese fichye konplè apeprè 1.5 fwa pi vit pase libdeflate, bibliyotèk ki pa verifye ki pi rapid nan premye benchmark nou an. Twa aplikasyon satisfè menm spesifikasyon 500 liy lan, epi menm assembly AVX-512 anndan liy lan pwouve.
- Yon [ray tracer verifye](../../rattle/examples/ray_tracer/README.md): pwouve depi nan fizik sou nonm reyèl rive nan floating point, SIMD ak thread. Spesifikasyon li pwoche ekwasyon rendering lan nan yon fason yo ka pwouve, epi aplikasyon an an konpetisyon ak ray tracer endistriyèl sou plizyè milyon fòm (premye rezilta).

### AnTT

- [Prèske tout Lean Mathlib](../../antt/mathlib/README.md) kòm yon bibliyotèk AnTT: plis pase 230,000 theorem tradui epi verifye.
- Yon [prèv Lean ki deja egziste pou yon Riemann hypothesis elaji](../../antt/mathlib/README.md), ki baze sou prèv Levent Alpöge fèt ak Claude epi fòmalize, tradui an yon tèm prèv AnTT 1.4 GB epi verifye. Menm verifikatè ki verifye pwogram Rattle ou yo rive jouk nan matematik rechèch. Remake prèv sa a poko pase revizyon kòlèg.

### Modèl fòmèl processeur x86

- [Linux demare anndan modèl la](../../x86-model/x86-examples/README.md), depi reset rive nan shell sou kat processeur. Li ka menm demare yon dezyèm Linux anndan yon machin vityèl. Modèl la ka egzekite (an Lean) epi li ase konplè pou kouri yon vrè kernel.
- [Pwogram userspace konplè](../../x86-model/x86-examples/README.md) tankou GCC, Python, Java ak JIT, nginx ak Doom mache. Menm Lean mache anndan modèl la, li verifye prèv sou modèl la li menm pandan l ap kouri ladan li.
- Yon analòg Lean demonstrasyon Rattle, yon [konpilatè verifye pou yon ti langaj ekspresyon an Lean](../../x86-model/x86-demo/README.md), montre kijan yo pwouve pwogram kont modèl la.

## Pou kòmanse

- Pou ekri sistèm an Rattle, [bati konpilatè a](../../rattle/README.md#building-from-source) epi li [gid la](../../rattle/docs/GUIDE.md).
- Pou aprann AnTT, li [entwodiksyon an](../../antt/docs/primer.md).
- Pou travay ak yon modèl AI, ba li [skills yo](../../skills). Yo swiv estanda Agent Skills, kidonk ou ka kopye yo nan dosye skills zouti ou.
- Pou kouri binary sou modèl processeur x86 la, swiv [enstriksyon konstriksyon li](../../x86-model/README.md#building) epi gade [pwogram demonstrasyon yo](../../x86-model/x86-examples/README.md).

## Nòt sekirite

[Modèl menas la](../../rattle/docs/THREAT_MODEL.md) bay lis baz konfyans lan ak twou yo konnen. [README AnTT](../../antt/README.md#trusted-base) dekri baz konfyans verifikatè prèv la.

- AnTT ak Rattle toude gen twou yo konnen e petèt plis. Tanpri pa sèvi ak okenn nan yo an pwodiksyon.
- Toolchain bootstrap Rattle aktyèl la depann de yon AnTT ki pa verifye, ki depann de toolchain Rust la. Piske fichye egzekitab `rattle` a lye AnTT ak musl an fason statik, theorem sou konpilatè Rattle yo pa aplike sou li egzakteman.
- Prèv nou yo fini nan yon modèl x86 ak Linux ki pa pwouve fidèl ak sa ki reyèl yo, yo sèlman teste. Li fè sipozisyon sou anviwònman an anyen pa verifye pandan egzekisyon. Pa egzanp, li sipoze processeur a ak kernel la pa gen bug, pa gen debugger ki konekte, epi pèsonn (menm pwogram nan li menm) pa ekri nan memwa li atravè `/proc`. Gade [apèsi modèl menas la](../../rattle/docs/THREAT_MODEL.md#the-machine) ak lis sipozisyon konplè pou [Linux](../../x86-model/x86-user/docs/CLAIM.md) ak [processeur a](../../x86-model/x86/docs/CLAIM.md).
- Verifikasyon pa pwoteje ou kont yon fichye konstriksyon ostil oswa yon cache fo. Pa pataje yon cache AnTT oswa Bazel ak moun oswa travay ou pa fè konfyans.
- Rattle pa bay okenn garanti sou yon pwogram ki bati san prèv.
- Script yo nan `tools` ak `tests` se sèlman pou antre ou fè konfyans.

## Kesyon louvri

- **Effet**: yon spesifikasyon ka di ki apèl sistèm yon fonksyon fè ak si li ka panic oswa pa fini, men chak reklamasyon gen pwòp mekanis li. Èske nou ka inifye yo nan langaj anwo a ak yon sistèm effet?
- **Lizibilite spesifikasyon**: kijan nou ka fè spesifikasyon yo konprann pou moun ki pa konn AnTT? Epi kijan nou konsevwa yon "twou siksè" pou aksepte taktik?
- **Pwouve pa gen deadlock ak debòdman stack ak heap**: semantik Rattle modèle debòdman stack ak heap men li poko bay yon fason pou elimine li. Kijan limit resous yo ta dwe parèt nan spesifikasyon, epi kijan yo pase yo bay back-end optimizan an?
- **Pwouve liveness ak tan konstan**: nou ka pwouve tèminasyon men nou pa ka montre liveness oswa pwopriyete sekirite sou tan ak kanal segondè.
- **Pwouve FFI**: apèl nan C jwenn yon spesifikasyon yo deklare kòm axiom, epi okenn theorem pa kouvri fichye egzekitab ki soti a. Èske gen yon fason lejè pou konekte theorem atravè langaj?
- **Rattle pou devlopman kernel**: Rattle byen adapte pou devlopman kernel fyab men li bezwen yon sib endepandan, modèl materyèl ak stub assembly ki pa swiv konvansyon apèl.
- **Plis sib**: kijan nou pwouve library crate atravè plizyè konfigirasyon konstriksyon ak sistèm operasyon? Kounye a se sèlman x86-64 Linux san glibc ki sipòte.
- **Elaji verifikasyon**: kounye a Rattle verifye yon sèl pwotokòl userspace Linux. Kijan nou elaji rive nan theorem sou gwo sistèm distribye?
- **Adopsyon pwogresif**: kijan nou fè li fasil pou adopte Rattle piti piti nan yon graf crate Rust ki egziste, ak soti nan lòt ecosystem tankou JavaScript, JVM ak .NET?
- **Jesyon toolchain ak pakè**: Rattle kounye a sipoze yon konfigirasyon tankou monorepo Bazel jere epi li pa gen rejis pakè.

## Rekonesans

Rattle chita sou plizyè deseni travay kominote langaj pwogramasyon. Nou dwe pifò a:

- **Rust**: sentaks, sistèm tip, MIR ak bibliyotèk debaz Rattle swiv Rust, epi borrow checker nou an swiv Polonius. Konsepsyon pinning nou an soti nan ekri withoutboats, sitou Pinned Places (withoutboats, 2024).
- **RustBelt ak siksesè li yo**: lojik pwogram nou an baze sou Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) ak ekstansyon li (Gäher et al., OOPSLA 2026), ak Nola (Matsushita et al., PLDI 2025).
- **Semantik**: semantik MIR nou an apiye sou MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) ak VIP (Lepigre et al., POPL 2022).
- **Tèminasyon ak pa gen deadlock**: nou swiv Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) ak Ghost Signals (Reinhard et al., CAV 2021).
- **Konpilasyon verifye**: prèv back-end nou yo swiv atik CompCert (Leroy, CACM 2009) ak Concurrent CompCert (Cuellar et al., Princeton TR 2020), ak Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Konpilatè ak runtime**: nou adopte fason Swift fè generics, anpil optimizasyon LLVM, konsepsyon konpilatè Zig ki baze sou done ak konsepsyon allocator Mimalloc (Leijen et al., APLAS 2019).
- **Lojik tip**: AnTT aplike Cartesian cubical type theory (Angiuli et al., MSCS 2021) ak tip inductive siperyè (Cavallo et al., POPL 2019). Li baze sou cooltt, redtt, Agda ak cctt ak smalltt András Kovács, epi bibliyotèk li yo swiv Lean ak Mathlib.
- **Modèl processeur ak memwa**: nou aplike yon semantik operasyonèl ki pa detèminis estanda ki dekri processeur x86. Semantik enstriksyon yo baze sou manyèl Intel ak AMD, ak sentèz apati done tès ki obsève tankou Stratified Synthesis (Heule et al., PLDI 2016). Nou modèle memwa x86-TSO (Sewell et al., CACM 2010).

Pou lis konplè a, gade [travay Rattle ki gen rapò](../../rattle/RELATED_WORK.md), [referans AnTT](../../antt/docs/sources.md) ak [notice](../../NOTICE).

## Mèsi

Mèsi, [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) ak [Latchkey](https://latchkey.dev), dèske nou sipòte Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Lisans

Copyright 2026 Anthropic PBC

Sòf si `NOTICE` oswa lisans yon fichye oswa dosye di yon lòt bagay, kòd la anba [Apache License 2.0](../../LICENSE). [`NOTICE`](../../NOTICE) bay avi pou travay twazyèm pati.
