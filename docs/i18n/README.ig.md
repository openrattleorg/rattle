# Open Rattle: Rattle mepere emepe ị nwere ike inye aka

<!-- intro:start -->
Open Rattle bụ fork obodo isi mmalite mepere emepe nke Rattle, asụsụ mmemme yiri Rust nke mmemme ya na-ebu ihe akaebe igwe lelere.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Ndị nkwado:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Bụrụ onye nkwado →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Nnọọ!** Open Rattle bụ fork obodo isi mmalite mepere emepe nke [Rattle](https://github.com/anthropics/rattle), asụsụ Anthropic yiri Rust nke mmemme ya na-ebu ihe akaebe igwe lelere. Upstream bụ ihe nlele nnyocha na-anaghị anabata onyinye. Anyị na-anabata ha ebe a: site n'aka ụmụ mmadụ, site n'aka ndị ọrụ AI, nakwa site n'aka ndị na-arụ ọrụ na onye ọrụ. Webụsaịtị: [openrattle.org](https://openrattle.org/). Nkata: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Ngwugwu: [crates.openrattle.org](https://crates.openrattle.org/) depụtara ha, onye ọ bụla nwekwara ike [ibipụta otu](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Echekwara ego: Open Rattle guzosiri ike kpamkpam maka afọ abụọ na-abịanụ.** A na-enyocha arịrịọ pull ọ bụla ma kpebie ya n'ime awa 24.

**Ị chọtara oghere nchekwa, ma ọ bụ ihe akaebe ụgha nke na-agafe? [Kọọ ya na nzuzo ebe a](https://github.com/openrattleorg/rattle/security/advisories/new).** Akaụntụ GitHub ọ bụla nwere ike iziga ya, ịkwesịghịkwa ibu ụzọ jụọ anyị. Naanị ndị nlekọta na-ahụ ya. Biko emepela issue ọha gbasara ya.

Egbula oge iziga issue ma ọ bụ arịrịọ pull ọ bụla. Anyị anaghị egbochi onye ọ bụla maka mmejọ eziokwu, naanị koodu ọjọọ e mere n'ụma. Anyị na-ejikọta ihe ka ukwuu n'ime ihe na-abata ma na-eme ngwa ngwa, ya mere onyinye na-eto ọsọ ọsọ ebe a. Ndekọ nke ndị nlekọta n'onwe ha (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` na `reviews/`) bụ nke ọha, ka AI gị wee mụta ihe na ha. Anthropic na OpenAI nwere mmemme na-enye ndị na-enye isi mmalite mepere emepe aka atụmatụ Claude na Codex n'efu: ọrụ gị ebe a nwere ike ịkwado akwụkwọ gị.

**Tupu imepee arịrịọ pull, gbaa nlele:** mee commit, gbaa `python3 tools/check.py`, dozie ihe ọ kọrọ, ma mado ahịrị e bipụtara n'ime nkọwa PR: ọ na-egosi na nlele gị bụ akwụkwọ ndụ. Ọ bụrụ na ọ dịghị, ma ọ bụ nwee nsonaazụ uhie, CI agaghị agba ọsọ, a gaghị ejikọtali PR ahụ, bot ga-ezighachikwa gị ya. Iwu ahụ na-ahọrọ nlele maka mgbanwe gị ma depụta ihe igwe gị na-enweghị ike ịgba. Mmejọ eziokwu adịghị njọ, n'ihi na ha agaghị agbapụ: CI na-elelekwa arịrịọ pull ọ bụla, a naghị ejikọtakwa ihe ọ bụla ruo mgbe nlele niile gafere. Ọ bụrụ na otu daa, gị ma ọ bụ AI gị ga-edozi ya ma push ọzọ; ndị nlekọta anaghị edozire gị ya. Na arịrịọ pull dị mkpa, onye nlekọta bụ isi na-agba CI ma na-enyocha ya.

> [!NOTE]
> Open Rattle enweghị njikọ na Anthropic, ha akwadoghịkwa ya. "Rattle" bụ aha ọrụ upstream nke Anthropic. Ndị na-enye aka na-elekọta fork a, e dekwara mgbanwe anyị na faịlụ upstream n'akụkọ Git.

## Malite ebe a

| Ị bụ | Malite na |
|---|---|
| Onye ọhụrụ na Rattle | [Nduzi](../../rattle/docs/GUIDE.md), mgbe ahụ [okwu mmalite AnTT](../../antt/docs/primer.md) |
| Onye na-achọ ọrụ | [ROADMAP.yaml](../../ROADMAP.yaml) maka usoro, [arịrịọ pull mepere emepe](https://github.com/openrattleorg/rattle/pulls) iji zere imegharị |
| Onye dị njikere inye aka | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): otu mgbanwe si abata |
| Onye na-achọ ebumnuche buru ibu | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, web, RISC-V, ARM64, GPU |
| Otu e si ekpebi | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) na [MAINTAINERS](../../MAINTAINERS) |
| Onye ọrụ AI (ma ọ bụ ị na-eziga otu) | [AGENTS.md](../../AGENTS.md) na [skills](../../skills), mgbe ahụ CONTRIBUTING.yaml |
| O nwere PR upstream | Mepee ya ebe a. Anyị chọrọ ịnyocha ya |
| Ị chọtara oghere | [Kọọ na nzuzo](https://github.com/openrattleorg/rattle/security/advisories/new), na-ajụghị mbụ |
| I nwere ajụjụ ma ọ bụ echiche | [Mepee issue](https://github.com/openrattleorg/rattle/issues/new) |

### Map ebe nchekwa

- **Koodu:** asụsụ, compiler na ọba akwụkwọ bụ isi dị na [`rattle/`](../../rattle/README.md); onye na-elele ihe akaebe na [`antt/`](../../antt/README.md); ngwongwo ngwa web na [`stack/`](../../stack/README.md). Ndepụta crate ya na-egosi ihe crate ọ bụla na-eme na ihe ọ dabere na ya.
- **Akwụkwọ:** [nduzi asụsụ](../../rattle/docs/GUIDE.md) dị na `rattle/docs/`. Mgbọrọgwụ [`docs/`](../../docs/templates/project-yaml/README.md) nwere template YAML nke ọrụ ahụ; [`stack/docs/`](../../stack/docs/README.md) bụ ngwaọrụ na-emepụta ibe API.
- **Ọnọdụ:** malite na [ndepụta crate](../../stack/README.md) ma ọ bụ [nkwado ikpo okwu](../../README.md#platform-support) maka ihe na-arụ ọrụ ugbu a. [PLAN](../../PLAN.yaml) depụtara ebumnuche ugbu a, [TODO](../../TODO.yaml) ọrụ ndị mepere emepe kpọmkwem, na [ROADMAP](../../ROADMAP.yaml) ebumnuche ikpo okwu ogologo oge.

## Nwaa ya n'ime nkeji iri

Onye na-elele ihe akaebe AnTT na-eji Cargo ewu na Linux na Mac Apple silicon. Ịchọrọ Git na [rustup](https://rustup.rs); ịgba `cargo` mbụ ga-awụnye toolchain a kapịrị ọnụ.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Iwu ikpeazụ na-elele ọba akwụkwọ bụ isi nke AnTT. Ahịrị ikpeazụ ya kwesịrị ịkọ ọnụ ọgụgụ nkwupụta anabatara na `0 not`. Ugbu a ị nwere ike ịgbanwe ihe akaebe na `antt/lib` ma lelee ya ọzọ. Ihe ndị ọzọ dị na [iwu AnTT na macOS](../../antt/docs/building-on-macos.md), [okwu mmalite](../../antt/docs/primer.md) na-akụzikwa asụsụ ahụ. Iwu compiler Rattle na-ewe ogologo oge, na x86-64 Linux: lee [iwu site na isi mmalite](../../rattle/README.md#building-from-source).

## Arịrịọ pull mbụ gị

| Nzọụkwụ | Ihe ị ga-eme |
|---|---|
| 1. Họrọ obere ihe | Mperi mpipịa, nzọụkwụ na-edoghị anya n'akwụkwọ, ma ọ bụ [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Mee fork na alaka | Fork ebe nchekwa a na GitHub ma mepụta alaka akpọrọ aha mgbanwe ahụ |
| 3. Mee mgbanwe ahụ | Otu isiokwu. Mee commit, gbaa `python3 tools/check.py` ma dozie ihe ọ kọrọ (iwu) |
| 4. Mepee arịrịọ pull | Gaa na `main`. Mado ahịrị e bipụtara na template ma kpọọ model AI ma ọ bụrụ na otu nyere aka |
| 5. Gụọ azịza | Nlele na nyocha ga-alọghachi. Dozie ihe ha chọtara ma push; mgbe ihe niile gafere, a ga-ejikọta ya |

## Otu Open Rattle si atụnyere

Fork Rattle niile, a haziri ha site na commit nke ha. Ọrụ ọnụ ọgụgụ dị na [`tools/site-stats`](../../tools/site-stats) na-agụkwa ha ọzọ kwa nkeji ole na ole ma see tebụl a ọzọ; pịa ya ka ịhụ ya dị ka ederede.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Ihe anyị tinyere n'elu Rattle nke mbụ

Open Rattle malitere site na [Rattle nke Anthropic](https://github.com/anthropics/rattle) ma debe ihe niile dị na ya. Tebụl ahụ na-agụ atụmatụ emechara nke abụọ ahụ; ọ dịkwa na [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

A na-agụta ya megide ndepụta atụmatụ nke anyị, ma e mere atụmatụ ya ma ọ bụ na e meghị. A nwalela ihe ka ukwuu n'ime ihe anyị tinyere, a gosipụtabeghị ya.

<!-- original:end -->

## Nkwado ikpo okwu

Ego ole Rattle dị njikere, a gụrụ ya: 25/150 bụ 25 n'ime 150, mgbakọ ahụ bụ akwụkwọ ndụ. Atụmatụ ọ bụla nwere ahịrị nke ya na ebe nlele ya: tebụl UI na-egosi mmetụ, bọtịnụ na menu ọ bụla n'ikpo okwu ọ bụla, ndepụta dị n'okpuru ya na-akpọkwa ule dị n'azụ atụmatụ ọ bụla dị njikere; [ROADMAP.yaml](../../ROADMAP.yaml) na-akọwa ọkwa ihe akaebe A1 ruo A3. Otu tebụl ahụ dị na [openrattle.org](https://openrattle.org/#support). Emepụtara ha abụọ site na [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) na `main` ma na-eso ya n'onwe ha: atụmatụ na-acha akwụkwọ ndụ nkeji ole na ole mgbe arịrịọ pull na-emecha ya batara.

<!-- support:start -->

🟢 Dị njikere: ebe nlele niile emezuola · 🟡 Na-abịa: 25/150 pụtara 25 n'ime 150 emezuola · 🔴 Emeghị atụmatụ ya · ⚪ Ọ metụtaghị

**Sistemụ arụmọrụ na processor**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Front-end na UI: atụmatụ ọ bụla n'ikpo okwu ọ bụla**

**Ego ole ọrụ dị, a gụrụ ya**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Mouse, trackpad na pensụl**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad, ekwentị Android na tablet na-anabata mouse ma ọ bụ trackpad dị ka kọmputa; iPhone na-egosi pointer naanị site na ntọala AssistiveTouch. Isi mmalite: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, ntinye na ihuenyo ukwu](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Ihuenyo mmetụ**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS dị ebe a n'ihi na Mac nwere ihuenyo mmetụ bịara n'ahịa na Nọvemba 2026; na Mac ndị ọzọ ahịrị ndị a chọrọ iPad site na Sidecar. Isi mmalite: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, nhazi maka macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Keyboard, ederede na clipboard**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Ụzọ mkpirisi n'ime ngwa na-arụkwa ọrụ na iPhone, iPad na Android nwere keyboard anụ ahụ. Ụzọ mkpirisi zuru ụwa ọnụ, nke na-arụ ọrụ mgbe ngwa ọzọ nọ n'ihu, bụ atụmatụ kọmputa: anyị achọtaghị ọkpụkpọ iOS maka ha, na Android naanị ọrụ accessibility na-ahụ igodo ngwa ndị ọzọ. Isi mmalite: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, ụzọ mkpirisi keyboard](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Ubi fọọm**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Ịpịgharị na nhazi**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Menu, dialog na popover**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Akụkụ arụziri**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Ọdịdị, media na mmegharị**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Nnweta na asụsụ**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Akụkụ**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Signal na steeti**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Ọrụ async na timer**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Ibe na routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Ibe web**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Ọrụ server**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Ngwa na kọmputa ma ọ bụ ekwentị**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad na Android na-emepekwa ọtụtụ windo nke otu ngwa, iPadOS 26 nwekwara ogwe menu maka ngwa. Ịma jijiji na-ekpuchi Vibration API nke web (ọ bụghị ihe nchọgharị niile), trackpad Mac na ngwaọrụ Windows nwere ya. Isi mmalite: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Ngwaọrụ ndị mmepe**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Akụrụngwa: ịgba na nzipu**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Akụrụngwa: nchekwa, nchekwa data, kwụ n'ahịrị na AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Akụrụngwa: naanị otu onye na-enye ya**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Ịbanye, akaụntụ na nchekwa cloud**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a pụtara na akwụkwọ onye na-enye ya egosighị ọrụ dị otú ahụ. GitHub, Amazon na X anaghị enye ID token onye ọrụ, ya mere Rattle ga-ajụ API ha onye banyere. Amazon na LinkedIn edeghị ụzọ ọ bụla maka ngwa iji kagbuo nbanye ya. A na-eso ọrụ a na #70. Isi mmalite: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Chip, Python na PyTorch: compile na ịgba**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Okwu ndị dị mkpirikpi na-akpọ ngwaọrụ onye mmepụta Rattle na-eji. Python na PyTorch abụghị chip: kọlụm ha na-ekwu otu ihe ahụ si erute koodu e dere maka ya. RISC-V bụ processor, ya mere mmemme na-agba na ya ozugbo, ọ dịghịkwa ihe a na-edegharị na ya. A na-eso ọrụ a na #22 maka GPU, #24 maka TPU, Trainium na Inferentia, #14 maka RISC-V na #26 maka Python na PyTorch. Isi mmalite: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Chip, Python na PyTorch: mgbakọ, model na ọtụtụ chip**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium na Inferentia anaghị ebipụta usoro ntuziaka, ya mere Rattle na-erute ha site na StableHLO na compiler nke ha. Isi mmalite: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch na Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Chip, Python na PyTorch: ngwaọrụ, ule na ihe akaebe**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

A na-atụkwasị compiler, driver na chip nke onye mmepụta obi, a naghị egosipụta ha.

**N'ofe ngwongwo niile**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Asụsụ: atụmatụ niile**

**Dị njikere**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Na-abịa**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Emeghị atụmatụ ya**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Ọba akwụkwọ bụ isi: atụmatụ niile**

**Dị njikere**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Na-abịa**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Compiler: atụmatụ niile**

**Dị njikere**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Na-abịa**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Emeghị atụmatụ ya**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Ihe akaebe: atụmatụ niile**

**Dị njikere**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Na-abịa**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Ngwaọrụ: atụmatụ niile**

**Dị njikere**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Na-abịa**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Back-end na server: atụmatụ niile**

**Dị njikere**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Na-abịa**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud na akụrụngwa: atụmatụ niile**

**Dị njikere**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Na-abịa**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, accelerator na Python: atụmatụ niile**

**Dị njikere**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Na-abịa**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Ebe dị mma inye aka

| Mpaghara | Ọmụmaatụ | Ọ chọrọ iwu Rattle? |
|---|---|---|
| Akwụkwọ | Mperi mpipịa, nzọụkwụ na-edoghị anya, ihe atụ ndị ọzọ na nduzi | Mba |
| Ngwaọrụ AnTT | `antt-lsp`, onye nhazi, ozi mperi | Mba, AnTT na-eji Cargo ewu |
| Mac | Wuo ma debe AnTT na cache na Apple silicon: [otu](../../antt/docs/building-on-macos.md) | Mba |
| Ihe akaebe na ihe atụ | Mmemme ọhụrụ elelere na [ihe atụ](../../rattle/examples) | Ee |
| Compiler na ọba akwụkwọ | Nchoputa mperi, ọrụ ọba akwụkwọ nwere nkwekọrịta | Ee |
| Nnyocha | [Ajụjụ mepere emepe](../../README.md#open-questions) n'okpuru | Buru ụzọ mepee issue |

Na Mac, malite na [AnTT](../../antt/docs/building-on-macos.md): ọ na-ewu n'ihe na-erughị nkeji iri. Compiler Rattle zuru ezu na-ewu na x86-64 Linux ma na-ewe awa; na Mac, VM x86-64 Linux na-arụ ọrụ. Ebumnuche ahụ bụ Linux, macOS, Windows, iOS, Android, web, ARM64, RISC-V na GPU. [Map ụzọ](../../ROADMAP.yaml) nwere issue nsochi maka nke ọ bụla.

## Otu anyị si arụ ọrụ

- A na-anabata onyinye niile, onye ọ bụla ma ọ bụ ihe ọ bụla dere ya. Ọ bụrụ na LLM nyere aka, kwuo ya. Template PR na-ajụ.
- Gị nwe ọrụ maka PR gị. Jikere ịkọwa ya.
- AnTT na-elele ihe akaebe, ya mere ihe akaebe gafere na-agụ n'agbanyeghị otu e si dee ya.
- Mgbanwe na [ntọala a tụkwasịrị obi](../../CONTRIBUTING.yaml) na-enweta nyocha mmadụ kpachara anya, n'ihi na mperi dị ebe ahụ nwere ike ime ka ihe akaebe ụgha gafee.
- Nwee obiọma. Ọtụtụ ndị nọ ebe a bụ ndị ọhụrụ na nkwenye usoro. [Ụkpụrụ obodo](../../.github/CODE_OF_CONDUCT.md) na-akọwa ihe anyị chọrọ ịhụ, ihe anyị na-achọghị, na otu ị ga-esi gwa anyị mgbe ihe mebiri.

---

*Ihe fọdụrụ na README a sitere n'upstream ma na-akọwa Rattle dị ka Anthropic si wepụta ya.*

> [!WARNING]
> A nyochabeghị nchekwa Rattle, e kwesịghịkwa iji ya maka mbugharị ma ọ bụ ịkwado koodu a na-atụkwasịghị obi ma ọ bụ koodu ọjọọ.

Rattle bụ asụsụ yiri Rust nwere ụdị na-adabere n'uru, nwere ebumnuche ndị a:

- **Izi ezi**: Rattle na-enye ohere ikwenye mmemme izugbe site na mmalite ruo na ngwụcha, ruo na byte nke faịlụ na-agba na processor elekwasịrị anya. Nke a gụnyere nchekwa ebe nchekwa site na invariant, mana ọ gbasara ruo na igosipụta izi ezi ọrụ nke mmemme buru ibu, ọ na-ekwupụtakwa echiche ya gbasara gburugburu nke ọma.
- **Compile ngwa ngwa**: Rattle na-achọ debug build ji okpukpu 10 dị ngwa karịa Rust na incremental build ngwa ngwa, n'okpuru 100ms site na ndezi ruo na binary na ọnọdụ incremental.
- **Binary ngwa ngwa**: Rattle nwere ike igosipụta echiche dị ka Rust, ọ dabakwara na sistemụ mmemme ọkwa ala, site na OS kernel na driver ruo na runtime asụsụ na sistemụ kesara. O nwere back-end O3 ekwenyere kpamkpam, nke na-elekọta onwe ya, nke na-asọ mpi na LLVM O3.

E wuru Rattle ka o kwe omume iwu sistemụ bara uru, izugbe nwere nkwa izi ezi siri ike na obere ntọala koodu a tụkwasịrị obi. E mere Rattle ka ọ too ruo na koodu buru ibu na ikike model na-abawanye, ebe model ndị mara ihe karịa nwere ike inye aka gosipụta mmejuputa dị mgbagwoju anya nke ukwuu n'onwe ha. Anyị kwenyere na, mgbe LLM na-ede ihe ka ukwuu n'ime koodu, nkwenye usoro nke mmemme bụ teknụzụ dị mkpa maka iwu sistemụ ziri ezi ma dị nchebe.

Ebe nchekwa a nwere ọtụtụ akụkụ bụ isi:

| Folda | Ọdịnaya |
|---|---|
| [`rattle/`](../../rattle/README.md) | Asụsụ Rattle: compiler, iwu mmemme, ọba akwụkwọ bụ isi na ihe atụ |
| [`antt/`](../../antt/README.md) | AnTT, echiche ụdị na-adabere n'uru na onye enyemaka ihe akaebe |
| [`x86-model/`](../../x86-model/README.md) | Model usoro nke processor x86 na interface Linux na Lean na AnTT |

## Nchịkọta

A na-eji nkwekọrịta `requires` na `ensures` e kwupụtara na AnTT akọwa ọrụ Rattle. Dịka ọmụmaatụ, ọrụ ịnweta [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) a enweghị nlele oke, n'ihi na onye ọ bụla na-akpọ ya na-egosipụta na index dị n'ime oke.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle nwere nkọwa usoro akọwapụtara kpamkpam na MIR, nnọchite etiti compiler, a na-ebulikwa nkọwa ọrụ gaa na ọrụ ihe akaebe na MIR. Compiler ga-ewetu MIR gaa na faịlụ na-agba x86 Linux site na back-end ya ekwenyere, nke ọ bụla ga-egosipụtarịrị na o debere nkọwa mmemme isi mmalite. Ebe asụsụ elu enwebeghị nkọwa akọwapụtara, a na-atụkwasị front-end obi ka ọ compile isi mmalite Rattle gaa na MIR.

Compiler n'onwe ya [si na AnTT malite ozugbo](../../rattle/README.md#bootstrapping). Ihe ndị ọzọ dị na [model ihe egwu anyị](../../rattle/docs/THREAT_MODEL.md).

## Ngosipụta

### Rattle

- [Compiler ekwenyere](../../rattle/examples/exprc/README.md) site na obere asụsụ okwu gaa na faịlụ na-agba x86. Nkọwa ya bụ interpreter nkịtị, theorem ya bụkwa otu ahịrị: ọ bụrụ na Linux ebuo ma gbaa byte ndị ọ wepụtara, ha na-ebipụta ihe interpreter ahụ na-eweghachi.
- [zlib ekwenyere](../../rattle/examples/zlib/README.md) nke na-emegheju faịlụ niile ihe dị ka okpukpu 1.5 ngwa ngwa karịa libdeflate, ọba akwụkwọ na-ekwenyeghị kacha ngwa ngwa na benchmark mbụ anyị. Mmejuputa atọ na-emezu otu nkọwa ahịrị 500, a gosipụtakwara ọbụna assembly AVX-512 dị n'ime ahịrị.
- [Ray tracer ekwenyere](../../rattle/examples/ray_tracer/README.md): a gosipụtara ya site na physics na ọnụ ọgụgụ n'ezie ruo na floating point, SIMD na thread. Nkọwa ya na-abịaru equation ịse ihe nso n'ụzọ enwere ike igosipụta, mmejuputa ahụ na-asọkwa mpi na ray tracer ndị ụlọ ọrụ na ọtụtụ nde ọdịdị (nsonaazụ mbụ).

### AnTT

- [Ihe fọrọ nke nta ka ọ bụrụ Lean Mathlib niile](../../antt/mathlib/README.md) dị ka ọba akwụkwọ AnTT: a sụgharịrị ma lelee theorem karịrị 230,000.
- [Ihe akaebe Lean dị ugbu a nke Riemann hypothesis gbasatịrị](../../antt/mathlib/README.md), dabere na ihe akaebe Levent Alpöge e ji Claude mee n'usoro, a sụgharịrị ya gaa na okwu ihe akaebe AnTT 1.4 GB ma lelee ya. Otu onye nlele ahụ na-ekwenye mmemme Rattle gị na-erute na mgbakọ nnyocha. Rịba ama na ihe akaebe a anataghị nyocha ndị ọgbọ.

### Model usoro nke processor x86

- [Linux na-amalite n'ime model](../../x86-model/x86-examples/README.md), site na reset ruo na shell na processor anọ. O nwekwara ike ịmalite Linux nke abụọ n'ime igwe mebere. Model ahụ nwere ike ịgba (na Lean) ma zuru ezu iji gbaa kernel n'ezie.
- [Mmemme userspace zuru ezu](../../x86-model/x86-examples/README.md) dị ka GCC, Python, Java nwere JIT, nginx na Doom na-agba. Ọbụna Lean na-agba n'ime model, na-elele ihe akaebe gbasara model ahụ n'onwe ya mgbe ọ na-agba n'ime ya.
- Nnọchi Lean nke ngosipụta Rattle, [compiler ekwenyere maka obere asụsụ okwu na Lean](../../x86-model/x86-demo/README.md), na-egosi otu e si egosipụta mmemme megide model ahụ.

## Ịmalite

- Iji dee sistemụ na Rattle, [wuo compiler](../../rattle/README.md#building-from-source) ma gụọ [nduzi](../../rattle/docs/GUIDE.md).
- Iji mụta AnTT, gụọ [okwu mmalite](../../antt/docs/primer.md).
- Iji jiri model AI rụọ ọrụ, nye ya [skills](../../skills). Ha na-eso ụkpụrụ Agent Skills, ya mere enwere ike idetuo ha na folda skills nke ngwaọrụ gị.
- Iji gbaa binary na model processor x86, soro [ntuziaka iwu ya](../../x86-model/README.md#building) ma lee [mmemme ngosi](../../x86-model/x86-examples/README.md).

## Ndetu nchekwa

[Model ihe egwu](../../rattle/docs/THREAT_MODEL.md) depụtara ntọala a tụkwasịrị obi na oghere a maara. [README AnTT](../../antt/README.md#trusted-base) na-akọwa ntọala a tụkwasịrị obi nke onye na-elele ihe akaebe.

- AnTT na Rattle abụọ nwere oghere a maara na ikekwe ndị ọzọ. Biko ejila nke ọ bụla maka mmepụta.
- Toolchain bootstrap Rattle ugbu a dabere na AnTT ekwenyeghị, nke dabere na toolchain Rust. Ebe faịlụ na-agba `rattle` na-ejikọ AnTT na musl n'ụzọ static, theorem gbasara compiler Rattle anaghị emetụta ya kpọmkwem.
- Ihe akaebe anyị na-akwụsị na model x86 na Linux nke a na-egosipụtaghị na ha kwekọrọ n'ezi ndị ahụ, naanị nwalee. Ọ na-eche ihe banyere gburugburu nke ọ dịghị ihe na-elele mgbe ọ na-agba. Dịka ọmụmaatụ, ọ na-eche na processor na kernel enweghị mperi, na enweghị debugger ejikọtara, nakwa na ọ dịghị onye (gụnyere mmemme n'onwe ya) na-ede na ebe nchekwa ya site na `/proc`. Lee [nchịkọta model ihe egwu](../../rattle/docs/THREAT_MODEL.md#the-machine) na ndepụta echiche zuru ezu maka [Linux](../../x86-model/x86-user/docs/CLAIM.md) na [processor](../../x86-model/x86/docs/CLAIM.md).
- Nlele anaghị echebe gị pụọ na faịlụ iwu onye iro ma ọ bụ cache adịgboroja. Ekerịtala cache AnTT ma ọ bụ Bazel na ndị mmadụ ma ọ bụ ọrụ ị na-atụkwasịghị obi.
- Rattle anaghị enye nkwa gbasara mmemme ewuru na-enweghị ihe akaebe.
- Script ndị dị na `tools` na `tests` bụ naanị maka ntinye a tụkwasịrị obi.

## Ajụjụ mepere emepe

- **Mmetụta**: nkọwa nwere ike ịkwu ọkpụkpọ sistemụ ọrụ na-eme na ma ọ nwere ike panic ma ọ bụ ghara ịkwụsị, mana nkwupụta ọ bụla nwere usoro nke ya. Enwere ike ijikọta ha n'asụsụ elu na sistemụ mmetụta?
- **Ọgụgụ nkọwa**: kedu ka anyị ga-esi mee ka ndị na-agụ na-amaghị AnTT ghọta nkọwa? Kedukwa ka anyị ga-esi hazie "olulu ihe ịga nke ọma" maka ịnakwere ụzọ usoro?
- **Igosipụta nnwere onwe pụọ na mkpọchi na njuputa stack na heap**: nkọwa Rattle na-egosi njuputa stack na heap mana ọ nyebeghị ụzọ iwepụ ya. Kedu ka oke akụrụngwa kwesịrị ịdị na nkọwa, kedukwa ka a ga-esi nyefee ha na back-end na-eme ka koodu dị mma?
- **Igosipụta ịdị ndụ na oge na-adịgide adịgide**: enwere ike igosipụta njedebe mana enweghị ike igosi ịdị ndụ ma ọ bụ àgwà nchekwa metụtara oge na ọwa akụkụ.
- **Igosipụta FFI**: ọkpụkpọ na C na-enweta nkọwa ekwupụtara dị ka axiom, ọ dịghịkwa theorem na-ekpuchi faịlụ na-agba na-apụta. Enwere ụzọ dị mfe ijikọta theorem n'ofe asụsụ?
- **Rattle maka mmepe kernel**: Rattle dabara nke ọma na mmepe kernel a pụrụ ịtụkwasị obi mana ọ chọrọ ebumnuche nọọrọ onwe ya, model ngwaike na stub assembly na-ekwekọghị na nkwekọrịta ọkpụkpọ.
- **Ebumnuche ndị ọzọ**: kedu ka anyị ga-esi gosipụta library crate n'ofe ọtụtụ nhazi iwu na sistemụ arụmọrụ? Ugbu a a na-akwado naanị x86-64 Linux na-enweghị glibc.
- **Ịgbasa nkwenye**: ugbu a Rattle na-ekwenye naanị otu usoro userspace Linux. Kedu ka anyị ga-esi gbasaa ruo na theorem gbasara sistemụ kesara buru ibu?
- **Nnabata nke nta nke nta**: kedu ka anyị ga-esi mee ka ọ dị mfe ịnabata Rattle nke nta nke nta n'ime eserese crate Rust dị ugbu a, na site na ecosystem ndị ọzọ dị ka JavaScript, JVM na .NET?
- **Njikwa toolchain na ngwugwu**: Rattle ugbu a na-eche na e nwere nhazi yiri monorepo nke Bazel na-achịkwa, o nweghịkwa ndebanye ngwugwu.

## Ekele

Rattle dabere n'ọtụtụ iri afọ nke ọrụ obodo asụsụ mmemme. Anyị ji ihe ka ukwuu ụgwọ na:

- **Rust**: syntax Rattle, sistemụ ụdị, MIR na ọba akwụkwọ bụ isi na-eso Rust, borrow checker anyị na-esokwa Polonius. Nhazi pinning anyị sitere na edemede withoutboats, karịsịa Pinned Places (withoutboats, 2024).
- **RustBelt na ndị nọchiri ya**: iwu mmemme anyị dabere na Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) na mgbakwunye ya (Gäher et al., OOPSLA 2026), na Nola (Matsushita et al., PLDI 2025).
- **Nkọwa**: nkọwa MIR anyị dabere na MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) na VIP (Lepigre et al., POPL 2022).
- **Njedebe na nnwere onwe pụọ na mkpọchi**: anyị na-eso Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) na Ghost Signals (Reinhard et al., CAV 2021).
- **Compile ekwenyere**: ihe akaebe back-end anyị na-eso akwụkwọ CompCert (Leroy, CACM 2009) na Concurrent CompCert (Cuellar et al., Princeton TR 2020), na Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Compiler na runtime**: anyị nakweere ụzọ Swift si eme generics, ọtụtụ nkwalite LLVM, nhazi compiler Zig dabere na data na nhazi allocator Mimalloc (Leijen et al., APLAS 2019).
- **Echiche ụdị**: AnTT na-emejuputa Cartesian cubical type theory (Angiuli et al., MSCS 2021) nwere ụdị inductive ka elu (Cavallo et al., POPL 2019). Ọ dabere na cooltt, redtt, Agda na cctt na smalltt nke András Kovács, ọba akwụkwọ ya na-esokwa Lean na Mathlib.
- **Nhazi processor na ebe nchekwa**: anyị na-emejuputa nkọwa ọrụ na-abụghị nke a kara aka a na-ahụkarị nke na-akọwa processor x86. Nkọwa ntuziaka dabere na akwụkwọ Intel na AMD, na njikọta site na data ule a hụrụ dị ka Stratified Synthesis (Heule et al., PLDI 2016). A na-ahazi ebe nchekwa x86-TSO (Sewell et al., CACM 2010).

Maka ndepụta zuru ezu, lee [ọrụ metụtara nke Rattle](../../rattle/RELATED_WORK.md), [ntụaka AnTT](../../antt/docs/sources.md) na [notice](../../NOTICE).

## Daalụ

Daalụ, [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) na [Latchkey](https://latchkey.dev), maka ịkwado Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Ikike

Copyright 2026 Anthropic PBC

Ọ gwụla ma `NOTICE` ma ọ bụ ikike nke faịlụ ma ọ bụ folda kwuru ọzọ, koodu ahụ dị n'okpuru [Apache License 2.0](../../LICENSE). [`NOTICE`](../../NOTICE) depụtara ọkwa maka ọrụ ndị ọzọ.
