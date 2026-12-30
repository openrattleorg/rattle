# Open Rattle: an Rattle ar fhoinse oscailte ar féidir leat cuidiú leis

<!-- intro:start -->
Is fork pobail ar fhoinse oscailte é Open Rattle de Rattle, teanga ríomhchlárúcháin cosúil le Rust a bhfuil cruthúnais mheaisínsheiceáilte ina cuid clár.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Urraitheoirí:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Bí i d'urraitheoir →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Fáilte!** Is fork pobail ar fhoinse oscailte é Open Rattle de [Rattle](https://github.com/anthropics/rattle), teanga Anthropic atá cosúil le Rust a bhfuil cruthúnais mheaisínsheiceáilte ina cuid clár. Réamhamharc taighde is ea upstream nach nglacann le ranníocaíochtaí. Glacaimidne anseo leo: ó dhaoine, ó ghníomhairí AI agus ó dhaoine a oibríonn le gníomhairí. Suíomh gréasáin: [openrattle.org](https://openrattle.org/). Comhrá: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Pacáistí: liostaíonn [crates.openrattle.org](https://crates.openrattle.org/) iad, agus is féidir le duine ar bith ceann a [fhoilsiú](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Tá maoiniú socraithe: tá Open Rattle go hiomlán cobhsaí don dá bhliain atá romhainn.** Breathnaítear ar gach pull request agus socraítear é laistigh de 24 uair an chloig.

**An bhfuair tú locht slándála, nó cruthúnas bréagach a éiríonn leis? [Tuairiscigh go príobháideach anseo é](https://github.com/openrattleorg/rattle/security/advisories/new).** Is féidir le haon chuntas GitHub é a sheoladh, agus ní gá fiafraí dínn ar dtús. Ní fheiceann ach na maintainers é. Ná hoscail issue poiblí ina thaobh, le do thoil.

Ná bíodh drogall ort issue nó pull request ar bith a sheoladh. Ní chuirimid bac ar dhuine ar bith as botún macánta, ach amháin as cód mailíseach d'aon turas. Déanaimid merge ar fhormhór a dtagann isteach agus bogaimid go tapa, mar sin fásann ranníocaíochtaí anseo go gasta. Tá nótaí na maintainers féin (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` agus `reviews/`) poiblí, ionas gur féidir le do AI foghlaim uathu. Tá cláir ag Anthropic agus OpenAI a thugann pleananna Claude agus Codex saor in aisce do ranníocóirí foinse oscailte: is féidir le do chuid oibre anseo tacú le d'iarratas.

**Sula n-osclaíonn tú pull request, rith na seiceálacha:** déan commit, rith `python3 tools/check.py`, deisigh a dtuairiscíonn sé agus greamaigh an líne phriontáilte sa chur síos PR: deimhníonn sí go bhfuil do sheiceálacha glas. Gan í, nó le freagra dearg, ní rithfidh CI, ní féidir merge a dhéanamh ar an PR agus cuireann bot ar ais chugat é. Roghnaíonn an t-ordú na seiceálacha do d'athrú agus liostaíonn sé an méid nach bhféadfadh do mheaisín a rith. Tá botún macánta ceart go leor, mar ní shleamhnóidh sé tríd: athsheiceálann CI gach pull request agus ní dhéantar merge ar aon rud go dtí go n-éiríonn le gach seiceáil. Má theipeann ar cheann, deisíonn tú féin nó do AI é agus déanann push arís; ní dheisíonn na maintainers duit é. Ar pull request a bhaineann le core, ritheann core maintainer CI agus déanann athbhreithniú air.

> [!NOTE]
> Níl baint ag Open Rattle le Anthropic ná níl sé formhuinithe aici. Is é "Rattle" ainm thionscadal upstream Anthropic. Is iad a chontributors a chothabhálann an fork seo, agus tá ár n-athruithe ar chomhaid upstream sa stair Git.

## Tosaigh anseo

| Is tusa | Tosaigh ag |
|---|---|
| Nua in Rattle | [An treoirleabhar](../../rattle/docs/GUIDE.md), ansin an [AnTT primer](../../antt/docs/primer.md) |
| Ag lorg oibre | [ROADMAP.yaml](../../ROADMAP.yaml) don ord, [pull requests oscailte](https://github.com/openrattleorg/rattle/pulls) chun gan dúbailt |
| Réidh le cuidiú | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): conas a théann athrú isteach |
| Ag lorg sprioc mhór | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, gréasán, RISC-V, ARM64, GPU |
| Conas a dhéantar cinntí | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) agus [MAINTAINERS](../../MAINTAINERS) |
| Gníomhaire AI (nó duine á stiúradh) | [AGENTS.md](../../AGENTS.md) agus [skills](../../skills), ansin CONTRIBUTING.yaml |
| Le PR in upstream | Oscail anseo é. Is geal linn breathnú air |
| Tar éis locht a aimsiú | [Tuairiscigh go príobháideach](https://github.com/openrattleorg/rattle/security/advisories/new), gan fiafraí ar dtús |
| Le ceist nó smaoineamh | [Oscail issue](https://github.com/openrattleorg/rattle/issues/new) |

### Léarscáil na stórlainne

- **Cód:** tá an teanga, an tiomsaitheoir agus an standard library in [`rattle/`](../../rattle/README.md); an proof checker in [`antt/`](../../antt/README.md); stack na n-aipeanna gréasáin in [`stack/`](../../stack/README.md). Taispeánann a innéacs crate cad a dhéanann gach crate agus cad air a bhraitheann sé.
- **Doiciméid:** tá an [treoirleabhar teanga](../../rattle/docs/GUIDE.md) in `rattle/docs/`. Coinníonn an fhréamh [`docs/`](../../docs/templates/project-yaml/README.md) teimpléid YAML an tionscadail; is é [`stack/docs/`](../../stack/docs/README.md) an uirlis a ghineann leathanaigh an API.
- **Stádas:** tosaigh leis an [innéacs crate](../../stack/README.md) nó an [tacaíocht ardáin](../../README.md#platform-support) chun a fháil amach cad atá ag obair anois. Liostaíonn [PLAN](../../PLAN.yaml) na spriocanna reatha, [TODO](../../TODO.yaml) na tascanna oscailte sonracha, agus [ROADMAP](../../ROADMAP.yaml) na spriocanna ardáin fadtéarmacha.

## Bain triail as i ndeich nóiméad

Tógtar seiceálaí cruthúnas AnTT le Cargo ar Linux agus ar Mac le Apple silicon. Tá Git agus [rustup](https://rustup.rs) ag teastáil; suiteálann an chéad rith `cargo` an toolchain pionnáilte.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Seiceálann an t-ordú deireanach standard library AnTT. Ba cheart go dtuairisceodh a líne dheireanach cé mhéad dearbhú a glacadh agus `0 not`. Anois is féidir leat cruthúnas in `antt/lib` a athrú agus seiceáil arís. Tá tuilleadh in [tógáil AnTT ar macOS](../../antt/docs/building-on-macos.md), agus múineann an [primer](../../antt/docs/primer.md) an teanga. Tógann sé níos faide an tiomsaitheoir Rattle a thógáil, ar x86-64 Linux: féach [tógáil ón bhfoinse](../../rattle/README.md#building-from-source).

## Do chéad pull request

| Céim | Cad atá le déanamh |
|---|---|
| 1. Roghnaigh rud beag | Botún cló, céim doiléir sna doiciméid, nó [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork agus branch | Déan fork den stórlann seo ar GitHub agus oscail branch ainmnithe as an athrú |
| 3. Déan an t-athrú | Ábhar amháin. Déan commit, rith `python3 tools/check.py` agus deisigh a dtuairiscíonn sé (riachtanach) |
| 4. Oscail pull request | In aghaidh `main`. Greamaigh an líne phriontáilte sa teimpléad agus ainmnigh an tsamhail AI má chabhraigh sí |
| 5. Léigh an freagra | Tagann seiceálacha agus athbhreithniú ar ais. Deisigh a bhfaightear agus déan push; nuair a éiríonn le gach rud, déantar merge |

## Conas a chuireann Open Rattle i gcomparáid

Gach fork de Rattle, rangaithe de réir a gcommits féin. Athchomhaireann stats job in [`tools/site-stats`](../../tools/site-stats) iad gach cúpla nóiméad agus athtarraingíonn an tábla seo; cliceáil chun é a fheiceáil mar théacs.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Cad a chuireamar leis an Rattle bunaidh

Tosaíonn Open Rattle ó [Rattle de chuid Anthropic](https://github.com/anthropics/rattle) agus coinníonn sé gach a bhfuil ann. Comhaireann an tábla gnéithe críochnaithe an dá cheann; tá sé ar [openrattle.org](https://openrattle.org/#original) freisin.

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Comhairthe de réir ár liosta gnéithe féin, pleanáilte nó ná bíodh. Tá formhór a chuireamar leis tástáilte, gan a bheith cruthaithe fós.

<!-- original:end -->

## Tacaíocht ardáin

Cé mhéad de Rattle atá réidh, comhairthe: ciallaíonn 25/150 25 as 150, tá uimhir iomlán glas. Tá a líne agus a phointí seiceála féin ag gach gné: taispeánann an tábla UI gach gotha, eochair agus roghchlár ar gach ardán, ainmníonn na liostaí faoi an tástáil taobh thiar de gach gné réidh; míníonn [ROADMAP.yaml](../../ROADMAP.yaml) na leibhéil chruthúnais A1 go A3. Na táblaí céanna ar [openrattle.org](https://openrattle.org/#support). Déantar an dá cheann ó [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) ar `main` agus leanann siad é leo féin: éiríonn gné glas cúpla nóiméad tar éis don pull request a chríochnaíonn í dul isteach.

<!-- support:start -->

🟢 Réidh: comhlíonadh gach pointe seiceála · 🟡 Ar siúl: ciallaíonn 25/150 go bhfuil 25 as 150 comhlíonta · 🔴 Gan phleanáil · ⚪ Ní bhaineann

**Córais oibriúcháin agus próiseálaithe**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Front end agus UI: gach gné ar gach ardán**

**Cé mhéad a oibríonn, comhairthe**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Luch, trackpad agus peann**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

Glacann iPad, fóin agus táibléid Android le luch nó trackpad mar a bheadh ríomhaire; ní thaispeánann iPhone pointeoir ach trí shocrú AssistiveTouch. Foinsí: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, ionchur ar scáileán mór](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Scáileáin tadhaill**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

Tá macOS anseo toisc gur cuireadh Mac le scáileán tadhaill ar díol i mí na Samhna 2026; ar Mac eile bíonn iPad trí Sidecar de dhíth do na línte seo. Foinsí: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, dearadh do macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Méarchlár, téacs agus gearrthaisce**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Oibríonn aicearraí in aip ar iPhone, iPad agus Android le méarchlár crua freisin. Do chórais deisce atá na haicearraí domhanda, a oibríonn nuair atá aip eile chun tosaigh: ní bhfuaireamar glao iOS dóibh, agus ar Android ní fheiceann ach accessibility service eochracha d'aipeanna eile. Foinsí: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, aicearraí méarchláir](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Réimsí foirme**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Scrollú agus leagan amach**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Roghchláir, dialóga agus pop-up**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Comhpháirteanna réidh**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Cuma, meáin agus beochan**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Inrochtaineacht agus teangacha**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Comhpháirteanna**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Comharthaí agus staid**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Obair aisioncronach agus lasca ama**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Leathanaigh agus routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Leathanaigh ghréasáin**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Feidhmeanna freastalaí**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Aipeanna ar ríomhaire nó ar fhón**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

Osclaíonn iPad agus Android roinnt fuinneog d'aip amháin freisin, agus tá barra roghchláir d'aipeanna ag iPadOS 26. Clúdaíonn creathadh Vibration API an ghréasáin (ní i ngach brabhsálaí), trackpads Mac agus gléasanna Windows a bhfuil sé acu. Foinsí: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Uirlisí forbróra**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Bonneagar: rith agus deploy**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Bonneagar: stóráil, bunachair shonraí, scuainí agus AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Bonneagar: ag soláthraí amháin amháin**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Síniú isteach, cuntais agus sábháil sa néal**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

Ciallaíonn n/a nach dtaispeánann doiciméadúchán an tsoláthraí féin a leithéid de sheirbhís. Ní thugann GitHub, Amazon ná X ID token don úsáideoir, mar sin d'fhiafródh Rattle dá API cé a shínigh isteach. Ní dhoiciméadaíonn Amazon ná LinkedIn bealach le haip rochtain a chúlghairm. Rianaítear an obair in #70. Foinsí: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Sliseanna, Python agus PyTorch: tiomsú agus rith**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Ainmníonn na focail ghearra uirlis an déantóra féin a úsáideann Rattle. Ní sliseanna iad Python ná PyTorch: insíonn a gcolúin conas a shroicheann an rud sin cód scríofa orthu. Próiseálaí is ea RISC-V, mar sin ritheann cláir air go díreach agus ní chóipeáiltear aon rud chuige. Rianaítear an obair in #22 do GPUanna, #24 do TPU, Trainium agus Inferentia, #14 do RISC-V agus #26 do Python agus PyTorch. Foinsí: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Sliseanna, Python agus PyTorch: matamaitic, samhlacha agus mórán sliseanna**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

Ní fhoilsíonn TPU, Trainium ná Inferentia tacar treoracha, mar sin sroicheann Rattle iad trí StableHLO agus a dtiomsaitheoirí féin. Foinsí: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch ar Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Sliseanna, Python agus PyTorch: uirlisí, tástálacha agus cruthúnais**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Cuirtear muinín i dtiomsaitheoir, tiománaí agus slis an déantóra, níl siad cruthaithe.

**Trasna an stack ar fad**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Teanga: gach gné**

**Réidh**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Ar siúl**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Gan phleanáil**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Standard library: gach gné**

**Réidh**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Ar siúl**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Tiomsaitheoir: gach gné**

**Réidh**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Ar siúl**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Gan phleanáil**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Cruthúnais: gach gné**

**Réidh**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Ar siúl**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Uirlisí: gach gné**

**Réidh**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Ar siúl**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend agus freastalaithe: gach gné**

**Réidh**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Ar siúl**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud agus bonneagar: gach gné**

**Réidh**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Ar siúl**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, luasairí agus Python: gach gné**

**Réidh**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Ar siúl**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Áiteanna maithe le cabhrú

| Réimse | Samplaí | An dteastaíonn tógáil Rattle? |
|---|---|---|
| Doiciméid | Botúin chló, céimeanna doiléire, tuilleadh samplaí sa treoirleabhar | Ní theastaíonn |
| Uirlisí AnTT | `antt-lsp`, formáiditheoir, teachtaireachtaí earráide | Ní theastaíonn, tógtar AnTT le Cargo |
| Mac | Tógtar AnTT agus cuirtear i dtaisce é ar Apple silicon: [conas](../../antt/docs/building-on-macos.md) | Ní theastaíonn |
| Cruthúnais agus samplaí | Cláir nua sheiceáilte sna [samplaí](../../rattle/examples) | Teastaíonn |
| Tiomsaitheoir agus leabharlann | Diagnóisic, feidhmeanna leabharlainne le conarthaí | Teastaíonn |
| Taighde | Na [ceisteanna oscailte](../../README.md#open-questions) thíos | Oscail issue ar dtús |

Ar Mac, tosaigh le [AnTT](../../antt/docs/building-on-macos.md): tógtar é in níos lú ná deich nóiméad. Tógtar an tiomsaitheoir iomlán Rattle ar x86-64 Linux agus tógann sé uaireanta an chloig; ar Mac déanfaidh VM x86-64 Linux cúis. Is é an sprioc Linux, macOS, Windows, iOS, Android, an gréasán, ARM64, RISC-V agus GPU. Tá tracking issue ag an [treochlár](../../ROADMAP.yaml) do gach ceann.

## Conas a oibrímid

- Fáilte roimh gach ranníocaíocht, cibé duine nó rud a scríobh í. Má chabhraigh LLM, abair é. Fiafraíonn an teimpléad PR.
- Is tusa atá freagrach as do PR. Bí réidh lena mhíniú.
- Seiceálann AnTT na cruthúnais, mar sin áirítear cruthúnas a éiríonn leis, is cuma conas a scríobhadh é.
- Faigheann athruithe ar an [mbonn iontaofa](../../CONTRIBUTING.yaml) athbhreithniú cúramach daonna, mar d'fhéadfadh fabht ansin cruthúnais bhréagacha a ligean tríd.
- Bígí cineálta. Is nua san fhíorú foirmiúil iad go leor anseo. Míníonn [treoirlínte an phobail](../../.github/CODE_OF_CONDUCT.md) cad ba mhaith linn a fheiceáil, cad nár mhaith agus conas a insint dúinn nuair atá rud éigin cearr.

---

*Is ó upstream an chuid eile den README seo agus cuireann sé síos ar Rattle mar a d'eisigh Anthropic é.*

> [!WARNING]
> Ní dhearnadh iniúchadh slándála ar Rattle agus níor cheart é a úsáid le haghaidh deploy ná chun cód neamhiontaofa nó mailíseach a fhíorú.

Teanga cosúil le Rust le cineálacha spleácha is ea Rattle, leis na spriocanna seo:

- **Cruinneas**: tugann Rattle an deis cláir ilchuspóireacha a fhíorú ó cheann ceann, síos go bearta an executable a ritheann ar an bpróiseálaí sprice. Clúdaíonn sí sábháilteacht chuimhne de réir réamhshocraithe, ach scálaíonn sí go cruthú chruinneas feidhmiúil córas mór agus luann sí go soiléir a toimhdí faoin timpeallacht.
- **Tiomsú tapa**: tá sé mar sprioc ag Rattle tógálacha debug 10x níos tapúla ná Rust agus tógálacha incriminteacha tapa, faoi bhun 100ms ó eagarthóireacht go binary sa mhód incriminteach.
- **Binary tapa**: tá Rattle chomh léiritheach le Rust agus oiriúnach do ríomhchlárú córais ísealleibhéil, ó eithne OS agus tiománaithe go runtime teangacha agus córais dáilte. Tá back end O3 self-hosted lán-fhíoraithe aici atá san iomaíocht le LLVM O3.

Thógamar Rattle chun go bhféadfaí cláir ilchuspóireacha feidhmiúla a thógáil le ráthaíocht láidir cruinnis agus bonn cóid iontaofa réasúnta beag. Tá dearadh Rattle ceaptha chun scálú le bonnanna móra cóid agus le hintleacht mhéadaitheach samhlacha, áit ar féidir le samhlacha níos cliste cabhrú le cruthúnais a mheicniú do chur i bhfeidhm atá ag éirí níos casta. Creidimid, nuair a scríobhann LLManna formhór an chóid, gur teicneolaíocht thábhachtach é fíorú foirmiúil clár chun cláir chearta shlána a thógáil.

Tá roinnt príomhdhéantán sa stórlann seo:

| Fillteán | Ábhar |
|---|---|
| [`rattle/`](../../rattle/README.md) | An teanga Rattle: tiomsaitheoir, loighic chlár, standard library agus samplaí |
| [`antt/`](../../antt/README.md) | AnTT, teoiric chineálacha spleácha agus proof assistant do chonarthaí agus cruthúnais |
| [`x86-model/`](../../x86-model/README.md) | Samhail fhoirmiúil de phróiseálaithe x86 agus próisis Linux in Lean agus AnTT |

## Forléargas

Marcáiltear feidhmeanna Rattle le conarthaí `requires` agus `ensures` a chuirtear in iúl in AnTT. Mar shampla, níl aon seiceáil teorann ag an accessor [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) seo, mar cruthaíonn gach glaoiteoir go bhfuil an t-innéacs laistigh de na teorainneacha.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Tá séimeantaic fhoirmiúil lánshainithe ag Rattle thar MIR, léiriú idirmheánach an tiomsaitheora, agus ardaítear conarthaí feidhme ina n-oibleagáidí cruthúnais thar MIR. Ansin íslíonn an tiomsaitheoir MIR go executables x86 Linux trína back ends fíoraithe, a gcaithfidh gach ceann a chruthú go gcaomhnaítear séimeantaic an chláir foinse. Ós rud é nach bhfuil séimeantaic shainithe ag an teanga surface fós, cuirtear muinín sa frontend chun foinse Rattle a thiomsú go MIR.

Déanann an tiomsaitheoir féin [bootstrap go díreach ó AnTT](../../rattle/README.md#bootstrapping). Tuilleadh inár [samhail bhagartha](../../rattle/docs/THREAT_MODEL.md).

## Taispeántais

### Rattle

- [Tiomsaitheoir fíoraithe](../../rattle/examples/exprc/README.md) ó theanga bheag sloinn go executable x86. Níl ina shonraíocht ach léirmhínitheoir, agus is líne amháin an teoirim: má lódálann agus má ritheann Linux na bearta a sceitheann sé, priontálann siad an méid a thugann an léirmhínitheoir ar ais.
- [zlib fíoraithe](../../rattle/examples/zlib/README.md) a dhíchomhbhrúnn comhaid iomlána thart ar 1.5x níos tapúla ná libdeflate, an leabharlann neamhfhíoraithe is tapúla inár réamh-benchmark. Comhlíonann trí fheidhmiú an tsonraíocht chéanna 500 líne, agus tá fiú inline AVX-512 assembly cruthaithe.
- [Ray tracer fíoraithe](../../rattle/examples/ray_tracer/README.md): cruthaithe ón bhfisic thar réaduimhreacha síos go floating point, SIMD agus snáitheanna. Cruthaítear go gcoinbhéirsíonn a shonraíocht ar chothromóid an rindreála, agus tá an feidhmiú san iomaíocht le ray tracers tionscail ar mhilliúin cruthanna (réamhthorthaí).

### AnTT

- [Beagnach Mathlib iomlán Lean](../../antt/mathlib/README.md) mar leabharlann AnTT: os cionn 230,000 teoirim aistrithe agus seiceáilte.
- [Cruthúnas Lean atá ann cheana ar hipitéis ghinearálaithe Riemann](../../antt/mathlib/README.md), bunaithe ar chruthúnas le Levent Alpöge a cruthaíodh le Claude, aistrithe ina proof term AnTT 1.4 GB agus seiceáilte. Scálaíonn an checker céanna a fhíoraíonn do chláir Rattle go matamaitic thaighde. Tabhair faoi deara nach ndearnadh piarmheasúnú ar an gcruthúnas seo fós.

### Samhail fhoirmiúil de phróiseálaí x86

- [Tosaíonn Linux sa tsamhail](../../x86-model/x86-examples/README.md), ó reset go shell ar cheithre phróiseálaí. Is féidir leis fiú an dara Linux a thosú laistigh de mheaisín fíorúil. Tá an tsamhail inrite (in Lean) agus iomlán go leor chun fíor-eithne a rith.
- Ritheann [cláir user-space iomlána](../../x86-model/x86-examples/README.md) amhail GCC, Python, Java le JIT, nginx agus Doom. Ritheann fiú Lean sa tsamhail agus seiceálann sé cruthúnas faoin tsamhail féin agus é ag rith laistigh di.
- Taispeánann analóg den leagan Rattle, [tiomsaitheoir fíoraithe don teanga bheag sloinn in Lean](../../x86-model/x86-demo/README.md), conas cláir a chruthú in aghaidh na samhla.

## Tosú

- Chun cláir a scríobh in Rattle, [tóg an tiomsaitheoir](../../rattle/README.md#building-from-source) agus léigh an [treoirleabhar](../../rattle/docs/GUIDE.md).
- Chun AnTT a fhoghlaim, léigh an [primer](../../antt/docs/primer.md).
- Chun oibriú le samhail AI, tabhair na [skills](../../skills) di. Leanann siad formáid Agent Skills, mar sin is féidir iad a chóipeáil isteach i bhfillteán skills d'uirlise.
- Chun binary a rith ar shamhail an phróiseálaí x86, lean a [treoracha tógála](../../x86-model/README.md#building) agus féach ar na [cláir thaispeántais](../../x86-model/x86-examples/README.md).

## Nótaí slándála

Liostaíonn an [tsamhail bhagartha](../../rattle/docs/THREAT_MODEL.md) an bonn iontaofa agus na bearnaí aitheanta. Cuireann [README AnTT](../../antt/README.md#trusted-base) síos ar bhonn iontaofa an proof checker.

- Tá bearnaí aitheanta ag AnTT agus Rattle araon agus is dócha tuilleadh. Ná húsáid ceachtar acu in production, le do thoil.
- Braitheann toolchain bootstrap Rattle faoi láthair ar AnTT neamhfhíoraithe, a bhraitheann ar toolchain Rust. Ós rud é go nascann an executable `rattle` AnTT agus musl go statach, ní bhaineann teoirimí faoi thiomsaitheoir Rattle leis go docht.
- Críochnaíonn ár gcruthúnais ag samhail de x86 agus Linux nach bhfuil cruthaithe a bheith dílis do na cinn fhíora, ach tástáilte amháin. Déanann sí toimhdí faoin timpeallacht nach seiceálann aon rud iad ag an am rite. Mar shampla, glacann sí leis nach bhfuil fabht sa phróiseálaí ná san eithne, nach bhfuil debugger ceangailte agus nach scríobhann aon duine (an clár féin san áireamh) ina chuimhne trí `/proc`. Féach [achoimre na samhla bagartha](../../rattle/docs/THREAT_MODEL.md#the-machine) agus liostaí iomlána na dtoimhdí do [Linux](../../x86-model/x86-user/docs/CLAIM.md) agus don [phróiseálaí](../../x86-model/x86/docs/CLAIM.md).
- Ní chosnaíonn an tseiceáil ar chomhaid build naimhdeacha ná ar thaisce bhréagach. Ná roinn taisce AnTT ná Bazel le daoine ná jobs nach bhfuil muinín agat astu.
- Ní thugann Rattle aon ráthaíocht do chlár a tógadh gan chruthúnais.
- Is d'ionchur iontaofa amháin na scripteanna in `tools` agus `tests`.

## Ceisteanna oscailte

- **Éifeachtaí**: is féidir le conarthaí a rá cé na glaonna córais a dhéanann feidhm agus an féidir léi panic a dhéanamh nó gan críochnú, ach tá a meicníocht féin ag gach éileamh. An féidir iad a aontú sa teanga surface le córas effect?
- **Inléiteacht conarthaí**: conas conarthaí a dhéanamh intuigthe do léitheoirí nach bhfuil eolach ar AnTT? Agus conas "poll an ratha" a dhearadh chun modhanna foirmiúla a ghlacadh?
- **Abort-freedom a chruthú le stack agus heap overflow**: samhlaíonn séimeantaic Rattle stack agus heap overflow ach ní thugann sí meicníocht fós chun iad a chur as an áireamh. Cén chuma ba cheart a bheith ar shrianta acmhainní i gconarthaí agus conas iad a chur ar aghaidh chuig back end optamaithe?
- **Liveness agus constant time a chruthú**: is féidir linn críochnú a chruthú ach ní féidir linn liveness ná airíonna slándála a bhaineann le timing agus side channel a thaispeáint.
- **FFI a chruthú**: glacann glaonna isteach in C leis an gconradh dearbhaithe mar aicsím, agus ní chlúdaíonn aon teoirim an executable a thagann as. An bhfuil bealach éadrom ann chun teoirimí a nascadh trasna teangacha?
- **Rattle d'fhorbairt eithne**: oireann Rattle go maith d'fhorbairt iontaofa eithne ach teastaíonn sprioc freestanding, samhail de na crua-earraí agus assembly stubs nach leanann an calling convention.
- **Tuilleadh spriocanna**: conas ba cheart crates leabharlainne a chruthú thar ailtireachtaí agus OS éagsúla? Faoi láthair ní thacaímid ach le x86-64 Linux gan glibc.
- **An fíorú a scálú**: fíoraíonn Rattle próiseas userspace Linux amháin faoi láthair. Conas scálú go teoirimí faoi chórais mhóra dháilte?
- **Glacadh céimneach**: conas glacadh céimneach Rattle a éascú i ngraf crates Rust atá ann, agus ó éiceachórais eile amhail JavaScript, JVM agus .NET?
- **Bainistiú toolchain agus pacáistí**: glacann Rattle leis faoi láthair go bhfuil struchtúr cosúil le monorepo ann á bhainistiú ag Bazel, agus níl registry pacáistí aige.

## Admhálacha

Tá Rattle bunaithe ar na scórtha bliain d'obair ón bpobal teangacha ríomhchlárúcháin. Is mó atáimid faoi chomaoin ag:

- **Rust**: leanann comhréir, córas cineálacha, MIR agus standard library Rattle Rust, agus leanann ár borrow checker Polonius. Tagann ár ndearadh pinning ó scríbhinní withoutboats, go háirithe Pinned Places (withoutboats, 2024).
- **RustBelt agus a chomharbaí**: tá ár loighic chlár tógtha ar Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) agus a leanúint (Gäher et al., OOPSLA 2026), agus Nola (Matsushita et al., PLDI 2025).
- **Séimeantaic**: tá ár séimeantaic MIR bunaithe ar MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) agus VIP (Lepigre et al., POPL 2022).
- **Críochnú agus saoirse ó deadlock**: leanaimid Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) agus Ghost Signals (Reinhard et al., CAV 2021).
- **Tiomsú fíoraithe**: leanann ár gcruthúnais back end na páipéir ar CompCert (Leroy, CACM 2009) agus Concurrent CompCert (Cuellar et al., Princeton TR 2020), agus Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Tiomsaitheoirí agus runtime**: ghlacamar cur chuige generics Swift, go leor optamuithe LLVM, dearadh tiomsaitheora data-oriented Zig agus dearadh allocator Mimalloc (Leijen et al., APLAS 2019).
- **Teoiric chineálacha**: cuireann AnTT Cartesian cubical type theory (Angiuli et al., MSCS 2021) le higher inductive types (Cavallo et al., POPL 2019) i bhfeidhm. Tá sé bunaithe ar cooltt, redtt, Agda agus cctt agus smalltt András Kovács, agus leanann a leabharlanna Lean agus Mathlib.
- **Samhaltú próiseálaí agus cuimhne**: cuirimid i bhfeidhm séimeantaic oibríochtúil neamhchinntitheach chaighdeánach a chuireann síos ar phróiseálaithe x86. Tá séimeantaic na dtreoracha bunaithe ar lámhleabhair Intel agus AMD, agus ar shintéis ó shonraí turgnamhacha breathnaithe ar nós Stratified Synthesis (Heule et al., PLDI 2016). Cuirimid samhail chuimhne x86-TSO (Sewell et al., CACM 2010) i bhfeidhm.

Le haghaidh na liostaí iomlána féach [saothar gaolmhar Rattle](../../rattle/RELATED_WORK.md), [tagairtí AnTT](../../antt/docs/sources.md) agus an [notice](../../NOTICE).

## Go raibh maith agaibh

Go raibh maith agaibh, [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) agus [Latchkey](https://latchkey.dev), as tacú le Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Ceadúnas

Copyright 2026 Anthropic PBC

Mura ndeir comhad `NOTICE` nó ceadúnas i bhfillteán a mhalairt, tá an cód faoi [Apache License 2.0](../../LICENSE). Liostaíonn [`NOTICE`](../../NOTICE) na fógraí maidir le hobair daoine eile.
