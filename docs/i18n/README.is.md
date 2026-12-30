# Open Rattle: opna Rattle sem þú getur lagt til

<!-- intro:start -->
Open Rattle er opinn samfélags-fork af Rattle, forritunarmáli sem líkist Rust og forritin í því hafa vélyfirfarnar sannanir.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Styrktaraðilar:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Gerast styrktaraðili →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Velkomin!** Open Rattle er opinn samfélags-fork af [Rattle](https://github.com/anthropics/rattle), máli Anthropic sem líkist Rust og forritin í því hafa vélyfirfarnar sannanir. Upstream er rannsóknarforsmekkur sem tekur ekki við framlögum. Hér gerum við það: frá fólki, gervigreindarfulltrúum og fólki sem vinnur með fulltrúum. Vefsíða: [openrattle.org](https://openrattle.org/). Spjall: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Pakkar: [crates.openrattle.org](https://crates.openrattle.org/) telur þá upp og hver sem er getur [gefið út](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Fjármögnun er tryggð: Open Rattle er fullkomlega stöðugt næstu tvö árin.** Hvert pull request er skoðað og afgreitt innan 24 klukkustunda.

**Fannstu öryggisgalla eða falska sönnun sem stenst? [Tilkynntu það í trúnaði hér](https://github.com/openrattleorg/rattle/security/advisories/new).** Hvaða GitHub-reikningur sem er getur sent það og þú þarft ekki að spyrja okkur fyrst. Aðeins maintainers sjá það. Vinsamlegast opnaðu ekki opinbert issue um það.

Sendu hiklaust hvaða issue eða pull request sem er. Við útilokum engan fyrir heiðarleg mistök, aðeins fyrir skaðlegan kóða af ásetningi. Við merge-um flest sem berst og förum hratt, svo framlög hér vaxa fljótt. Eigin minnisblöð maintainers (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` og `reviews/`) eru opinber, svo gervigreindin þín getur lært af þeim. Anthropic og OpenAI eru með verkefni sem veita þeim sem leggja til opins hugbúnaðar ókeypis Claude- og Codex-áskriftir: vinnan þín hér getur stutt umsóknina.

**Áður en þú opnar pull request skaltu keyra prófanirnar:** gerðu commit, keyrðu `python3 tools/check.py`, lagaðu það sem það tilkynnir og límdu prentuðu línuna í PR-lýsinguna: hún vottar að prófanirnar þínar séu grænar. Án hennar, eða með rauðu svari, keyrir CI ekki, ekki er hægt að merge-a PR og botti skilar því til þín. Skipunin velur prófanir fyrir breytinguna þína og telur upp það sem vélin þín gat ekki keyrt. Heiðarleg mistök eru í lagi því þau sleppa ekki í gegn: CI yfirfer hvert pull request aftur og ekkert er merge-að fyrr en allar prófanir standast. Ef ein fellur lagar þú eða gervigreindin það og gerir push aftur; maintainers laga það ekki fyrir þig. Á pull request sem snertir core keyrir core maintainer CI og fer yfir það.

> [!NOTE]
> Open Rattle tengist ekki Anthropic og er ekki studt af því. „Rattle“ er nafn upstream-verkefnis Anthropic. Þessum fork er viðhaldið af contributors hans og breytingar okkar á upstream-skrám eru í Git-sögunni.

## Byrjaðu hér

| Þú ert | Byrjaðu á |
|---|---|
| Ný(r) í Rattle | [Handbókin](../../rattle/docs/GUIDE.md), svo [AnTT primer](../../antt/docs/primer.md) |
| Að leita að verki | [ROADMAP.yaml](../../ROADMAP.yaml) fyrir röðina, [opin pull requests](https://github.com/openrattleorg/rattle/pulls) til að tvítaka ekki |
| Tilbúin(n) að leggja til | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): hvernig breyting kemst inn |
| Að leita að stóru markmiði | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, vefur, RISC-V, ARM64, GPU |
| Hvernig ákvarðanir eru teknar | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) og [MAINTAINERS](../../MAINTAINERS) |
| Gervigreindarfulltrúi (eða sá sem stýrir honum) | [AGENTS.md](../../AGENTS.md) og [skills](../../skills), svo CONTRIBUTING.yaml |
| Með PR í upstream | Opnaðu það hér. Við skoðum það með ánægju |
| Fundið galla | [Tilkynntu í trúnaði](https://github.com/openrattleorg/rattle/security/advisories/new), án þess að spyrja fyrst |
| Með spurningu eða hugmynd | [Opnaðu issue](https://github.com/openrattleorg/rattle/issues/new) |

### Kort af geymslunni

- **Kóði:** [`rattle/`](../../rattle/README.md) geymir málið, þýðandann og standard library; [`antt/`](../../antt/README.md) proof checker; [`stack/`](../../stack/README.md) vefforrita-staflann. Crate-skrá hans sýnir hvað hver crate gerir og er háður.
- **Skjöl:** [handbók málsins](../../rattle/docs/GUIDE.md) er í `rattle/docs/`. Rótar-[`docs/`](../../docs/templates/project-yaml/README.md) geymir YAML-sniðmát verkefnisins; [`stack/docs/`](../../stack/docs/README.md) er tólið sem býr til API-síður.
- **Staða:** byrjaðu á [crate-skránni](../../stack/README.md) eða [kerfastuðningnum](../../README.md#platform-support) til að sjá hvað virkar núna. [PLAN](../../PLAN.yaml) telur upp núverandi markmið, [TODO](../../TODO.yaml) tiltekin opin verk og [ROADMAP](../../ROADMAP.yaml) langtímamarkmið kerfa.

## Prófaðu á tíu mínútum

Sönnunaryfirfarinn AnTT byggist með Cargo á Linux og Mac með Apple silicon. Þú þarft Git og [rustup](https://rustup.rs); fyrsta `cargo` keyrslan setur upp fastsett toolchain.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Síðasta skipunin yfirfer standard library AnTT. Síðasta línan á að segja hve margar yfirlýsingar voru samþykktar og `0 not`. Nú geturðu breytt sönnun í `antt/lib` og yfirfarið aftur. Meira er í [AnTT-byggingu á macOS](../../antt/docs/building-on-macos.md), og [primer](../../antt/docs/primer.md) kennir málið. Að byggja Rattle-þýðandann tekur lengri tíma, á x86-64 Linux: sjá [byggingu úr grunnkóða](../../rattle/README.md#building-from-source).

## Fyrsta pull request þitt

| Skref | Hvað á að gera |
|---|---|
| 1. Veldu eitthvað lítið | Innsláttarvillu, óskýrt skref í skjölum eða [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork og branch | Gerðu fork af þessari geymslu á GitHub og opnaðu branch með nafni breytingarinnar |
| 3. Gerðu breytinguna | Eitt efni. Gerðu commit, keyrðu `python3 tools/check.py` og lagaðu það sem það tilkynnir (skylda) |
| 4. Opnaðu pull request | Á `main`. Límdu prentuðu línuna í sniðmátið og nefndu AI-líkan ef það hjálpaði |
| 5. Lestu svarið | Prófanir og rýni koma til baka. Lagaðu það sem finnst og gerðu push; þegar allt stenst er merge-að |

## Hvernig Open Rattle stendur í samanburði

Allir forkar Rattle, raðaðir eftir eigin commits. Stats job í [`tools/site-stats`](../../tools/site-stats) endurtelur þá á nokkurra mínútna fresti og teiknar töfluna aftur; smelltu til að sjá hana sem texta.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Það sem við bættum við upprunalega Rattle

Open Rattle byrjar á [Rattle frá Anthropic](https://github.com/anthropics/rattle) og heldur öllu sem í því er. Taflan telur fullbúna eiginleika beggja; hún er líka á [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Talið eftir okkar eigin eiginleikaskrá, hvort sem þeir eru áætlaðir eða ekki. Flest sem við bættum við er prófað, ekki enn sannað.

<!-- original:end -->

## Stuðningur við kerfi

Hve mikið af Rattle er tilbúið, talið: 25/150 merkir 25 af 150, heil tala er græn. Hver eiginleiki hefur sína línu og viðmið: UI-taflan sýnir hverja strok, lykil og valmynd á hverju kerfi, listarnir undir henni nefna prófið á bak við hvern tilbúinn eiginleika; [ROADMAP.yaml](../../ROADMAP.yaml) útskýrir sönnunarstigin A1 til A3. Sömu töflur á [openrattle.org](https://openrattle.org/#support). Báðar verða til úr [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) á `main` og fylgja henni sjálfar: eiginleiki verður grænn nokkrum mínútum eftir að pull request sem lýkur honum kemur inn.

<!-- support:start -->

🟢 Tilbúið: öll viðmið uppfyllt · 🟡 Í vinnslu: 25/150 merkir 25 af 150 uppfyllt · 🔴 Ekki áætlað · ⚪ Á ekki við

**Stýrikerfi og örgjörvar**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Front end og UI: allir eiginleikar á öllum kerfum**

**Hve mikið virkar, talið**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Mús, snertiflötur og penni**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad, Android-símar og -spjaldtölvur taka við mús eða snertifleti eins og tölva; iPhone sýnir bendil aðeins með AssistiveTouch-stillingunni. Heimildir: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, inntak á stórum skjá](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Snertiskjáir**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS er hér því Mac með snertiskjá fóru í sölu í nóvember 2026; á öðrum Mac þurfa þessar línur iPad gegnum Sidecar. Heimildir: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, hönnun fyrir macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Lyklaborð, texti og klippiborð**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Flýtilyklar í forriti virka líka á iPhone, iPad og Android með vélbúnaðarlyklaborði. Altækir flýtilyklar, sem virka þegar annað forrit er fremst, eru fyrir borðkerfin: við fundum ekkert iOS-kall fyrir þá og á Android sér aðeins accessibility service lyklana fyrir önnur forrit. Heimildir: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, flýtilyklar](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Reitir eyðublaða**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Skrun og uppsetning**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Valmyndir, gluggar og pop-up**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Tilbúnir íhlutir**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Útlit, miðlar og hreyfimyndir**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Aðgengi og tungumál**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Íhlutir**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Merki og staða**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Ósamstillt vinna og tímamælar**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Síður og routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Vefsíður**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Aðgerðir á þjóni**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Forrit í tölvu eða síma**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad og Android opna líka marga glugga sama forrits og iPadOS 26 er með valmyndastiku fyrir forrit. Titringur nær yfir Vibration API vefsins (ekki í öllum vöfrum), Mac-snertifleti og Windows-tæki sem hafa hann. Heimildir: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Forritaratól**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Innviðir: keyrsla og deploy**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Innviðir: geymsla, gagnagrunnar, biðraðir og gervigreind**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Innviðir: aðeins hjá einum veitanda**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Innskráning, reikningar og vistun í skýi**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a merkir að skjölun veitandans sjálfs sýnir enga slíka þjónustu. GitHub, Amazon og X gefa notandanum ekki ID token, svo Rattle myndi spyrja API þeirra hver skráði sig inn. Amazon og LinkedIn skjala enga leið fyrir forrit til að afturkalla aðgang. Verkið er rakið í #70. Heimildir: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Örflögur, Python og PyTorch: þýðing og keyrsla**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Stuttu orðin nefna eigið tól framleiðandans sem Rattle notar. Python og PyTorch eru ekki örflögur: dálkar þeirra segja hvernig viðkomandi nær til kóða skrifaðs fyrir þau. RISC-V er örgjörvi, svo forrit keyra beint á honum og ekkert er afritað yfir á hann. Verkið er rakið í #22 fyrir GPU, #24 fyrir TPU, Trainium og Inferentia, #14 fyrir RISC-V og #26 fyrir Python og PyTorch. Heimildir: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Örflögur, Python og PyTorch: stærðfræði, líkön og margar örflögur**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium og Inferentia birta ekkert skipanamengi, svo Rattle nær þeim með StableHLO og eigin þýðendum þeirra. Heimildir: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch á Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Örflögur, Python og PyTorch: tól, próf og sannanir**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Þýðanda, rekli og örflögu framleiðandans er treyst, þau eru ekki sönnuð.

**Þvert yfir allan staflann**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Málið: allir eiginleikar**

**Tilbúið**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Í vinnslu**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Ekki áætlað**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Standard library: allir eiginleikar**

**Tilbúið**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Í vinnslu**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Þýðandi: allir eiginleikar**

**Tilbúið**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Í vinnslu**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Ekki áætlað**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Sannanir: allir eiginleikar**

**Tilbúið**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Í vinnslu**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Tól: allir eiginleikar**

**Tilbúið**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Í vinnslu**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend og þjónar: allir eiginleikar**

**Tilbúið**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Í vinnslu**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud og innviðir: allir eiginleikar**

**Tilbúið**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Í vinnslu**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, hraðlar og Python: allir eiginleikar**

**Tilbúið**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Í vinnslu**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Góðir staðir til að hjálpa

| Svið | Dæmi | Þarf Rattle-byggingu? |
|---|---|---|
| Skjöl | Innsláttarvillur, óskýr skref, fleiri dæmi í handbókinni | Nei |
| AnTT-tól | `antt-lsp`, formattari, villuboð | Nei, AnTT byggist með Cargo |
| Mac | AnTT byggist og er skyndiminnað á Apple silicon: [hvernig](../../antt/docs/building-on-macos.md) | Nei |
| Sannanir og dæmi | Ný yfirfarin forrit í [dæmunum](../../rattle/examples) | Já |
| Þýðandi og safn | Greiningar, safnföll með samningum | Já |
| Rannsóknir | [Opnu spurningarnar](../../README.md#open-questions) hér fyrir neðan | Opnaðu issue fyrst |

Á Mac skaltu byrja á [AnTT](../../antt/docs/building-on-macos.md): það byggist á innan við tíu mínútum. Fullur Rattle-þýðandinn byggist á x86-64 Linux og tekur klukkustundir; á Mac dugar x86-64 Linux VM. Markmiðið er Linux, macOS, Windows, iOS, Android, vefur, ARM64, RISC-V og GPU. [Vegvísirinn](../../ROADMAP.yaml) er með tracking issue fyrir hvert.

## Hvernig við vinnum

- Öll framlög eru velkomin, hver eða hvað sem skrifaði þau. Ef LLM hjálpaði, segðu það. PR-sniðmátið spyr.
- Þú berð ábyrgð á PR þínu. Vertu tilbúin(n) að útskýra það.
- AnTT yfirfer sannanirnar, svo sönnun sem stenst gildir, hvernig sem hún var skrifuð.
- Breytingar á [trausta grunninum](../../CONTRIBUTING.yaml) fá vandlega mannlega rýni, því villa þar gæti hleypt fölskum sönnunum í gegn.
- Verum vingjarnleg. Margir hér eru nýir í formlegri sannprófun. [Samfélagsreglurnar](../../.github/CODE_OF_CONDUCT.md) útskýra hvað við viljum sjá, hvað ekki og hvernig þú lætur okkur vita þegar eitthvað er að.

---

*Restin af þessu README er frá upstream og lýsir Rattle eins og Anthropic gaf það út.*

> [!WARNING]
> Rattle hefur ekki farið í öryggisúttekt og ætti hvorki að nota í deploy né til að sannprófa ótraustan eða skaðlegan kóða.

Rattle er mál sem líkist Rust með háðum tögum og eftirfarandi markmiðum:

- **Réttleiki**: Rattle gefur kost á að sannprófa forrit til almennra nota frá enda til enda, niður í bæti keyrsluskrárinnar sem keyra á markörgjörvanum. Sjálfgefið nær það yfir minnisöryggi, en skalast upp í að sanna virknilegan réttleika stórra kerfa og nefnir berum orðum forsendur sínar um umhverfið.
- **Hröð þýðing**: Rattle stefnir á 10x hraðari debug-byggingar en Rust og hraðar stigvaxandi byggingar, undir 100ms frá breytingu til binary í stigvaxandi ham.
- **Hröð binary**: Rattle er jafn tjáningarrík og Rust og hentar lágstigs kerfisforritun, allt frá stýrikerfiskjörnum og reklum til runtime-kerfa mála og dreifðra kerfa. Hún er með að fullu sannprófaðan self-hosted O3 back end sem keppir við LLVM O3.

Við smíðuðum Rattle til að hægt væri að byggja afkastamikil forrit til almennra nota með sterka réttleikatryggingu og tiltölulega lítinn traustan kóðagrunn. Hönnun Rattle er ætluð til að skalast með stórum kóðagrunnum og vaxandi greind líkana, þar sem snjallari líkön geta hjálpað við að vélvæða sannanir fyrir sífellt flóknari útfærslur. Við trúum að þegar LLM skrifa mestan kóðann sé formleg sannprófun forrita mikilvæg tækni til að byggja rétt og örugg forrit.

Nokkrir megingripir eru í þessari geymslu:

| Mappa | Innihald |
|---|---|
| [`rattle/`](../../rattle/README.md) | Rattle-málið: þýðandi, forritarökfræði, standard library og dæmi |
| [`antt/`](../../antt/README.md) | AnTT, háð tagakenning og proof assistant fyrir samninga og sannanir |
| [`x86-model/`](../../x86-model/README.md) | Formlegt líkan af x86-örgjörvum og Linux-ferlum í Lean og AnTT |

## Yfirlit

Föll í Rattle eru merkt með samningum `requires` og `ensures` sem tjáðir eru í AnTT. Til dæmis er enga markaprófun í þessum [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) accessor, því hver kallandi sannar að vísirinn sé innan marka.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle hefur fullskilgreinda formlega merkingarfræði yfir MIR, milliframsetningu þýðandans, og samningar falla verða að sönnunarskyldum yfir MIR. Þýðandinn lækkar svo MIR niður í x86 Linux keyrsluskrár gegnum sannprófaða back end sína, sem hver þarf að sanna að merkingarfræði upprunaforritsins varðveitist. Þar sem surface-málið hefur enn enga skilgreinda merkingarfræði er frontend-inu treyst til að þýða Rattle-grunnkóða í MIR.

Þýðandinn sjálfur [bootstrap-ast beint úr AnTT](../../rattle/README.md#bootstrapping). Meira í [ógnarlíkaninu](../../rattle/docs/THREAT_MODEL.md) okkar.

## Sýnidæmi

### Rattle

- [Sannprófaður þýðandi](../../rattle/examples/exprc/README.md) úr litlu segðamáli yfir í x86 keyrsluskrá. Forskrift hans er bara túlkur og setningin er ein lína: ef Linux hleður og keyrir bætin sem hann skilar, prenta þau það sem túlkurinn skilar.
- [Sannprófað zlib](../../rattle/examples/zlib/README.md) sem afþjappar heilar skrár um 1.5x hraðar en libdeflate, hraðasta ósannprófaða safnið í frumprófinu okkar. Þrjár útfærslur uppfylla sömu 500 lína forskriftina og jafnvel inline AVX-512 assembly er sannað.
- [Sannprófaður ray tracer](../../rattle/examples/ray_tracer/README.md): sannaður frá eðlisfræði yfir rauntölur niður í floating point, SIMD og þræði. Sannað er að forskriftin stefni á myndgerðarjöfnuna og útfærslan keppir við iðnaðar-ray tracers á milljónum forma (bráðabirgða).

### AnTT

- [Nánast allt Mathlib úr Lean](../../antt/mathlib/README.md) sem AnTT-safn: yfir 230,000 setningar þýddar og yfirfarnar.
- [Fyrirliggjandi Lean-sönnun á alhæfðu Riemann-tilgátunni](../../antt/mathlib/README.md), byggð á sönnun Levent Alpöge sem var gerð með Claude, þýdd í 1.4 GB AnTT proof term og yfirfarin. Sami checker og sannprófar Rattle-forritin þín skalast upp í rannsóknarstærðfræði. Athugaðu að sönnunin hefur ekki enn verið ritrýnd.

### Formlegt líkan af x86-örgjörva

- [Linux ræsist í líkaninu](../../x86-model/x86-examples/README.md), frá reset að shell á fjórum örgjörvum. Það getur jafnvel ræst annað Linux inni í sýndarvél. Líkanið er keyranlegt (í Lean) og nógu heilt til að keyra raunverulegan kjarna.
- [Heil user-space forrit](../../x86-model/x86-examples/README.md) eins og GCC, Python, Java með JIT, nginx og Doom keyra. Jafnvel Lean keyrir í líkaninu og yfirfer sönnun um líkanið sjálft meðan það keyrir inni í því.
- Hliðstæða Rattle-útgáfunnar, [sannprófaður þýðandi fyrir litla segðamálið í Lean](../../x86-model/x86-demo/README.md), sýnir hvernig forrit eru sönnuð gegn líkaninu.

## Fyrstu skrefin

- Til að skrifa forrit í Rattle, [byggðu þýðandann](../../rattle/README.md#building-from-source) og lestu [handbókina](../../rattle/docs/GUIDE.md).
- Til að læra AnTT, lestu [primer](../../antt/docs/primer.md).
- Til að vinna með gervigreindarlíkani, gefðu því [skills](../../skills). Þau fylgja Agent Skills sniðinu, svo hægt er að afrita þau í skills-möppu tólsins þíns.
- Til að keyra binary á x86-örgjörvalíkaninu skaltu fylgja [byggingarleiðbeiningum þess](../../x86-model/README.md#building) og skoða [sýniforritin](../../x86-model/x86-examples/README.md).

## Öryggisathugasemdir

[Ógnarlíkanið](../../rattle/docs/THREAT_MODEL.md) telur upp trausta grunninn og þekktar gloppur. [README AnTT](../../antt/README.md#trusted-base) lýsir trausta grunni proof checker.

- AnTT og Rattle hafa bæði þekktar gloppur og líklega fleiri. Vinsamlegast notaðu hvorugt í production.
- Bootstrap-toolchain Rattle er nú háð ósannprófuðu AnTT, sem er háð Rust-toolchain. Þar sem `rattle` keyrsluskráin tengir AnTT og musl statískt gilda setningar um Rattle-þýðandann ekki strangt tiltekið um hana.
- Sannanir okkar enda á líkani af x86 og Linux sem ekki er sannað að sé trútt hinum raunverulegu, aðeins prófað. Það gefur sér forsendur um umhverfið sem ekkert yfirfer í keyrslu. Til dæmis gerir það ráð fyrir að örgjörvinn og kjarninn hafi engar villur, að enginn debugger sé tengdur og að enginn (forritið sjálft meðtalið) skrifi í minni þess gegnum `/proc`. Sjá [samantekt ógnarlíkansins](../../rattle/docs/THREAT_MODEL.md#the-machine) og heila lista forsendna fyrir [Linux](../../x86-model/x86-user/docs/CLAIM.md) og [örgjörvann](../../x86-model/x86/docs/CLAIM.md).
- Yfirferðin ver ekki gegn fjandsamlegum build-skrám eða fölsuðu skyndiminni. Ekki deila AnTT- eða Bazel-skyndiminni með fólki eða jobs sem þú treystir ekki.
- Rattle veitir enga tryggingu fyrir forrit byggt án sannana.
- Skriftur í `tools` og `tests` eru aðeins fyrir traust inntak.

## Opnar spurningar

- **Hrif**: samningar geta sagt hvaða kerfisköll fall gerir og hvort það geti gert panic eða lokið ekki, en hver fullyrðing hefur sinn eigin búnað. Er hægt að sameina þær í surface-málinu með effect-kerfi?
- **Læsileiki samninga**: hvernig gerum við samninga skiljanlega þeim sem þekkja ekki AnTT? Og hvernig á að hanna „árangursgryfju“ fyrir upptöku formlegra aðferða?
- **Sönnun á abort-freedom með stack og heap overflow**: merkingarfræði Rattle líkir eftir stack og heap overflow en gefur enn engan búnað til að útiloka þau. Hvernig eiga auðlindaskorður að líta út í samningum og berast til bestandi back end?
- **Sönnun á liveness og constant time**: við getum sannað endanleika en getum ekki sýnt liveness eða öryggiseiginleika tengda tímasetningu og side channel.
- **Sönnun á FFI**: köll í C taka yfirlýstan samning sem frumsendu og engin setning nær yfir keyrsluskrána sem verður til. Er til létt leið til að tengja setningar milli mála?
- **Rattle fyrir kjarnaþróun**: Rattle hentar vel til traustrar kjarnaþróunar en þarf freestanding markmið, vélbúnaðarlíkan og assembly stubs sem fylgja ekki calling convention.
- **Fleiri markmið**: hvernig á að sanna safn-crates á mörgum arkitektúrum og stýrikerfum? Núna styðjum við aðeins x86-64 Linux án glibc.
- **Skölun sannprófunar**: Rattle sannprófar nú eitt userspace Linux-ferli. Hvernig skalast það upp í setningar um stór dreifð kerfi?
- **Stigvaxandi innleiðing**: hvernig má auðvelda stigvaxandi innleiðingu Rattle í fyrirliggjandi Rust crate-neti, og líka úr öðrum vistkerfum eins og JavaScript, JVM og .NET?
- **Umsjón toolchain og pakka**: Rattle gerir nú ráð fyrir monorepo-líkri uppbyggingu stjórnaðri af Bazel og er ekki með pakkaskrá.

## Þakkir

Rattle byggir á áratuga vinnu forritunarmálasamfélagsins. Mest eigum við að þakka:

- **Rust**: málfræði, tagakerfi, MIR og standard library Rattle fylgja Rust og borrow checker okkar fylgir Polonius. Pinning-hönnunin kemur úr skrifum withoutboats, einkum Pinned Places (withoutboats, 2024).
- **RustBelt og arftakar**: forritarökfræði okkar byggir á Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) og framhaldi þess (Gäher et al., OOPSLA 2026), og Nola (Matsushita et al., PLDI 2025).
- **Merkingarfræði**: MIR-merkingarfræði okkar byggir á MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) og VIP (Lepigre et al., POPL 2022).
- **Endanleiki og deadlock-leysi**: við fylgjum Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) og Ghost Signals (Reinhard et al., CAV 2021).
- **Sannprófuð þýðing**: back end-sannanir okkar fylgja greinum um CompCert (Leroy, CACM 2009) og Concurrent CompCert (Cuellar et al., Princeton TR 2020), og Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Þýðendur og runtime**: við tókum generics-nálgun Swift, margar bestanir LLVM, data-oriented þýðandahönnun Zig og allocator-hönnun Mimalloc (Leijen et al., APLAS 2019).
- **Tagakenning**: AnTT útfærir Cartesian cubical type theory (Angiuli et al., MSCS 2021) með higher inductive types (Cavallo et al., POPL 2019). Það byggir á cooltt, redtt, Agda og cctt og smalltt eftir András Kovács, og söfnin fylgja Lean og Mathlib.
- **Líkanagerð örgjörva og minnis**: við útfærum staðlaða óákvarðaða aðgerðamerkingarfræði sem lýsir x86-örgjörvum. Merkingarfræði skipana byggir á handbókum Intel og AMD og á samsetningu úr mældum tilraunagögnum í anda Stratified Synthesis (Heule et al., PLDI 2016). Við útfærum x86-TSO minnislíkanið (Sewell et al., CACM 2010).

Heila lista má sjá í [tengdum verkum Rattle](../../rattle/RELATED_WORK.md), [heimildum AnTT](../../antt/docs/sources.md) og [notice](../../NOTICE).

## Takk

Takk [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) og [Latchkey](https://latchkey.dev) fyrir að styðja Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Leyfi

Copyright 2026 Anthropic PBC

Nema `NOTICE` skrá eða leyfi í möppu segi annað er kóðinn undir [Apache License 2.0](../../LICENSE). [`NOTICE`](../../NOTICE) telur upp tilkynningar um verk annarra.
