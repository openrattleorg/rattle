# Open Rattle: die oopbron-Rattle waartoe jy kan bydra

<!-- intro:start -->
Open Rattle is 'n oopbron-gemeenskapsvurk van Rattle, 'n Rust-agtige programmeertaal wie se programme masjiengekontroleerde bewyse dra.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Borge:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Word ’n borg →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Welkom!** Open Rattle is 'n oopbron-gemeenskapsvurk van [Rattle](https://github.com/anthropics/rattle), Anthropic se Rust-agtige taal wie se programme masjiengekontroleerde bewyse dra. Upstream is 'n navorsingsvoorskou wat nie bydraes aanvaar nie. Ons aanvaar hulle hier: van mense, van KI-agente en van mense wat met agente werk. Webwerf: [openrattle.org](https://openrattle.org/). Klets: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Pakkette: [crates.openrattle.org](https://crates.openrattle.org/) lys hulle, en enigiemand kan [een publiseer](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Befondsing is verseker: Open Rattle is ten volle stabiel vir die volgende twee jaar.** Elke pull request word binne 24 uur bekyk en besluit.

**'n Sekuriteitsgat gevind, of 'n valse bewys wat slaag? [Meld dit privaat hier](https://github.com/openrattleorg/rattle/security/advisories/new).** Enige GitHub-rekening kan dit stuur, en jy hoef ons nie eers te vra nie. Net die onderhouers sien dit. Moet asseblief nie 'n openbare issue daaroor oopmaak nie.

Moenie huiwer om enige issue of pull request te stuur nie. Ons blokkeer niemand vir 'n eerlike fout nie, net vir opsetlike kwaadwillige kode. Ons voeg die meeste van wat inkom saam en beweeg vinnig, so bydraes groei hier vinnig. Die onderhouers se eie notas (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` en `reviews/`) is openbaar, sodat jou KI daaruit kan leer. Anthropic en OpenAI het programme wat oopbronbydraers gratis Claude- en Codex-planne gee: jou werk hier kan jou aansoek ondersteun.

**Voor jy 'n pull request oopmaak, voer die kontroles uit:** commit, voer `python3 tools/check.py` uit, maak reg wat dit rapporteer en plak die gedrukte reël in die PR-beskrywing: dit bevestig dat jou kontroles groen is. Daarsonder, of met 'n rooi antwoord, loop CI nie, die PR kan nie saamgevoeg word nie en 'n bot stuur dit na jou terug. Die opdrag kies die kontroles vir jou verandering en lys wat jou masjien nie kon uitvoer nie. 'n Eerlike fout is goed, want dit sal nie deurglip nie: CI herkontroleer elke pull request en niks word saamgevoeg totdat elke kontrole slaag nie. As een misluk, maak jy of jou KI dit reg en push weer; die onderhouers maak dit nie vir jou reg nie. Op 'n kern-pull request voer 'n kern-onderhouer CI uit en gaan dit na.

> [!NOTE]
> Open Rattle is nie met Anthropic geaffilieer of daardeur onderskryf nie. "Rattle" is die naam van Anthropic se upstream-projek. Sy bydraers onderhou hierdie vurk, en ons veranderings aan upstream-lêers is in die Git-geskiedenis aangeteken.

## Begin hier

| Jy is | Begin by |
|---|---|
| Nuut by Rattle | [Die gids](../../rattle/docs/GUIDE.md), dan die [AnTT-inleiding](../../antt/docs/primer.md) |
| Op soek na werk | [ROADMAP.yaml](../../ROADMAP.yaml) vir die volgorde, [oop pull requests](https://github.com/openrattleorg/rattle/pulls) om duplisering te vermy |
| Gereed om by te dra | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): hoe 'n verandering inkom |
| Op soek na 'n groot doel | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, web, RISC-V, ARM64, GPU |
| Hoe besluite geneem word | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) en [MAINTAINERS](../../MAINTAINERS) |
| 'n KI-agent (of jy stuur een) | [AGENTS.md](../../AGENTS.md) en [skills](../../skills), dan CONTRIBUTING.yaml |
| Met 'n upstream-PR | Maak dit hier oop. Ons kyk graag |
| 'n Gat gevind | [Meld privaat](https://github.com/openrattleorg/rattle/security/advisories/new), sonder om eers te vra |
| Met 'n vraag of idee | [Maak 'n issue oop](https://github.com/openrattleorg/rattle/issues/new) |

### Bewaarplekkaart

- **Kode:** die taal, samesteller en standaardbiblioteek is in [`rattle/`](../../rattle/README.md); die bewyskontroleerder in [`antt/`](../../antt/README.md); die webtoepassingstapel in [`stack/`](../../stack/README.md). Sy crate-indeks wys wat elke crate doen en waarvan dit afhang.
- **Dokumente:** die [taalgids](../../rattle/docs/GUIDE.md) is in `rattle/docs/`. Die wortel-[`docs/`](../../docs/templates/project-yaml/README.md) bevat die projek se YAML-sjablone; [`stack/docs/`](../../stack/docs/README.md) is die nutsding wat die API-bladsye genereer.
- **Status:** begin by die [crate-indeks](../../stack/README.md) of [platformondersteuning](../../README.md#platform-support) vir wat nou werk. [PLAN](../../PLAN.yaml) lys die huidige doelwitte, [TODO](../../TODO.yaml) spesifieke oop take, en [ROADMAP](../../ROADMAP.yaml) die langtermyn-platformdoelwitte.

## Probeer dit in tien minute

Die AnTT-bewyskontroleerder bou met Cargo op Linux en op Apple silicon Macs. Jy het Git en [rustup](https://rustup.rs) nodig; die eerste `cargo`-uitvoering installeer die vasgepende gereedskapketting.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Die laaste opdrag kontroleer die AnTT-standaardbiblioteek. Sy laaste reël moet die aantal aanvaarde verklarings en `0 not` rapporteer. Nou kan jy 'n bewys in `antt/lib` verander en dit weer kontroleer. Meer in [AnTT op macOS bou](../../antt/docs/building-on-macos.md), en die [inleiding](../../antt/docs/primer.md) leer die taal. Om die Rattle-samesteller te bou neem langer, op x86-64 Linux: sien [bou vanaf bron](../../rattle/README.md#building-from-source).

## Jou eerste pull request

| Stap | Wat om te doen |
|---|---|
| 1. Kies iets klein | 'n Tikfout, 'n onduidelike stap in die dokumente, of 'n [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Vurk en vertak | Vurk hierdie bewaarplek op GitHub en skep 'n tak wat na die verandering vernoem is |
| 3. Maak die verandering | Een onderwerp. Commit, voer `python3 tools/check.py` uit en maak reg wat dit rapporteer (verpligtend) |
| 4. Maak 'n pull request oop | Teen `main`. Plak die gedrukte reël in die sjabloon en noem die KI-model as een gehelp het |
| 5. Lees die antwoord | Kontroles en nasiening kom terug. Maak reg wat hulle vind en push; wanneer alles slaag, word dit saamgevoeg |

## Hoe Open Rattle vergelyk

Elke vurk van Rattle, gerangskik volgens sy eie commits. 'n Stats-taak in [`tools/site-stats`](../../tools/site-stats) tel hulle elke paar minute oor en teken hierdie tabel opnuut; klik om dit as teks te sien.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Wat ons by die oorspronklike Rattle gevoeg het

Open Rattle begin by [Anthropic se Rattle](https://github.com/anthropics/rattle) en behou alles daarin. Die tabel tel die voltooide funksies van albei; dit is ook op [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Getel teen ons eie funksielys, beplan of nie. Die meeste van wat ons bygevoeg het, is getoets, nog nie bewys nie.

<!-- original:end -->

## Platformondersteuning

Hoeveel van Rattle gereed is, getel: 25/150 beteken 25 van 150, 'n totaal is groen. Elke funksie het sy eie reël en kontrolepunte: die UI-tabel wys elke gebaar, sleutel en kieslys op elke platform, die lyste hieronder noem die toets agter elke gereed funksie; [ROADMAP.yaml](../../ROADMAP.yaml) verduidelik die bewysvlakke A1 tot A3. Dieselfde tabelle op [openrattle.org](https://openrattle.org/#support). Albei word uit [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) op `main` gemaak en volg dit vanself: 'n funksie word groen 'n paar minute nadat die pull request wat dit voltooi, inkom.

<!-- support:start -->

🟢 Gereed: elke kontrolepunt voldoen · 🟡 Onderweg: 25/150 beteken 25 van 150 voldoen · 🔴 Nie beplan nie · ⚪ Nie van toepassing nie

**Bedryfstelsels en verwerkers**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Front-end en UI: elke funksie op elke platform**

**Hoeveel werk, getel**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Muis, trackpad en pen**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad, Android-fone en -tablette neem 'n muis of trackpad soos 'n rekenaar; iPhone wys net 'n wyser deur die AssistiveTouch-instelling. Bronne: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, invoer op groot skerm](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Raakskerms**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS is hier omdat 'n Mac met 'n raakskerm in November 2026 te koop aangebied is; op 'n ander Mac het hierdie reëls 'n iPad via Sidecar nodig. Bronne: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, ontwerp vir macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Sleutelbord, teks en knipbord**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Kortpaaie binne 'n toepassing werk op iPhone, iPad en Android met 'n hardewaresleutelbord ook. Globale kortpaaie, wat werk terwyl 'n ander toepassing voor is, is vir rekenaarstelsels: ons het geen iOS-oproep daarvoor gevind nie, en op Android sien net 'n toeganklikheidsdiens ander toepassings se sleutels. Bronne: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, sleutelbordkortpaaie](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Vormvelde**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Rollees en uitleg**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Kieslyste, dialoë en opspringers**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Gereedgemaakte komponente**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Voorkoms, media en animasie**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Toeganklikheid en tale**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Komponente**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Seine en toestand**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Asinchrone werk en tydtellers**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Bladsye en roetering**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Webbladsye**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Bedienerfunksies**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Toepassings op 'n rekenaar of foon**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad en Android maak ook verskeie vensters van een toepassing oop, en iPadOS 26 het 'n kieslysbalk vir toepassings. Vibrasie dek die web se Vibration API (nie in elke blaaier nie), Mac-trackpads en Windows-toestelle wat dit het. Bronne: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Ontwikkelaarsnutsgoed**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Infrastruktuur: laat loop en ontplooi**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Infrastruktuur: berging, databasisse, toue en KI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Infrastruktuur: deur een verskaffer alleen**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Aanmelding, rekeninge en wolkstoor**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a beteken die verskaffer se eie dokumentasie wys nie so 'n diens nie. GitHub, Amazon en X gee geen ID token van die gebruiker nie, so Rattle sou hul API vra wie aangemeld het. Amazon en LinkedIn dokumenteer geen manier vir 'n toepassing om sy toegang te herroep nie. Die werk word in #70 gevolg. Bronne: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Skyfies, Python en PyTorch: saamstel en uitvoer**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Die kort woorde noem die maker se eie nutsding wat Rattle gebruik. Python en PyTorch is nie skyfies nie: hul kolom sê hoe daardie ding kode bereik wat daarop geskryf is. RISC-V is 'n verwerker, so programme loop direk daarop en niks word daarheen gekopieer nie. Die werk word in #22 vir GPU's gevolg, #24 vir TPU, Trainium en Inferentia, #14 vir RISC-V en #26 vir Python en PyTorch. Bronne: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Skyfies, Python en PyTorch: wiskunde, modelle en baie skyfies**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium en Inferentia publiseer geen instruksiestel nie, so Rattle bereik hulle deur StableHLO en hul eie samestellers. Bronne: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch op Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Skyfies, Python en PyTorch: nutsgoed, toetse en bewyse**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Die maker se samesteller, drywer en skyfie word vertrou, nie bewys nie.

**Oor die hele stapel**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Taal: elke funksie**

**Gereed**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Onderweg**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Nie beplan nie**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Standaardbiblioteek: elke funksie**

**Gereed**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Onderweg**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Samesteller: elke funksie**

**Gereed**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Onderweg**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Nie beplan nie**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Bewyse: elke funksie**

**Gereed**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Onderweg**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Nutsgoed: elke funksie**

**Gereed**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Onderweg**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Back-end en bedieners: elke funksie**

**Gereed**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Onderweg**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Wolk en infrastruktuur: elke funksie**

**Gereed**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Onderweg**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, versnellers en Python: elke funksie**

**Gereed**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Onderweg**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Goeie plekke om te help

| Area | Voorbeelde | Moet Rattle gebou word? |
|---|---|---|
| Dokumente | Tikfoute, onduidelike stappe, meer voorbeelde in die gids | Nee |
| AnTT-nutsgoed | `antt-lsp`, 'n formateerder, foutboodskappe | Nee, AnTT bou met Cargo |
| Mac | Bou en kas AnTT op Apple silicon: [hoe](../../antt/docs/building-on-macos.md) | Nee |
| Bewyse en voorbeelde | Nuwe gekontroleerde programme in [voorbeelde](../../rattle/examples) | Ja |
| Samesteller en biblioteek | Diagnostiek, biblioteekfunksies met kontrakte | Ja |
| Navorsing | Die [oop vrae](../../README.md#open-questions) hieronder | Maak eers 'n issue oop |

Op 'n Mac, begin met [AnTT](../../antt/docs/building-on-macos.md): dit bou in minder as tien minute. Die volle Rattle-samesteller bou op x86-64 Linux en neem ure; op 'n Mac werk 'n x86-64 Linux VM. Die doel is Linux, macOS, Windows, iOS, Android, die web, ARM64, RISC-V en GPU. Die [padkaart](../../ROADMAP.yaml) het 'n opvolg-issue vir elk.

## Hoe ons werk

- Alle bydraes is welkom, wie of wat ook al dit geskryf het. As 'n LLM gehelp het, sê dit. Die PR-sjabloon vra.
- Jy is verantwoordelik vir jou PR. Wees gereed om dit te verduidelik.
- AnTT kontroleer die bewyse, so 'n bewys wat slaag tel, ongeag hoe dit geskryf is.
- Veranderings aan die [vertroude basis](../../CONTRIBUTING.yaml) kry noukeurige menslike nasiening, want 'n fout daar kan valse bewyse laat deurkom.
- Wees vriendelik. Baie mense hier is nuut met formele verifikasie. Die [gemeenskapsriglyne](../../.github/CODE_OF_CONDUCT.md) verduidelik wat ons wil sien, wat nie, en hoe om ons te laat weet wanneer iets fout is.

---

*Die res van hierdie README is van upstream en beskryf Rattle soos Anthropic dit vrygestel het.*

> [!WARNING]
> Rattle is nie sekuriteitsgeoudit nie en moet nie gebruik word vir ontplooiing of om onvertroude of kwaadwillige kode te verifieer nie.

Rattle is 'n Rust-agtige taal met afhanklike tipes, met hierdie doelwitte:

- **Korrektheid**: Rattle laat toe dat algemene programme van begin tot einde geverifieer word, tot by die grepe van die uitvoerbare lêer wat op die teikenverwerker loop. Dit dek geheueveiligheid by verstek, maar skaal tot die bewys van funksionele korrektheid van groot stelsels en stel sy aannames oor die omgewing duidelik.
- **Vinnige samestelling**: Rattle mik na 10x vinniger ontfoutbouwerk as Rust en vinnige inkrementele bouwerk, onder 100ms van wysiging tot binêr in inkrementele modus.
- **Vinnige binêre lêers**: Rattle is so uitdrukkingsvol soos Rust en geskik vir laevlak-stelselprogrammering, van OS-kerne en drywers tot taallooptye en verspreide stelsels. Dit het 'n volledig geverifieerde, selfgehuisveste O3-back-end wat met LLVM O3 meeding.

Ons het Rattle gebou om dit moontlik te maak om praktiese, algemene programme te bou met sterk korrektheidswaarborge en 'n relatief klein vertroude kodebasis. Rattle se ontwerp is bedoel om te skaal tot groot kodebasisse en toenemende modelintelligensie, waar slimmer modelle kan help om bewyse vir al hoe meer komplekse implementasies te outomatiseer. Ons glo dat, wanneer LLM's die meeste kode skryf, formele verifikasie van programme 'n belangrike tegnologie is om korrekte en veilige programme te bou.

Hierdie bewaarplek bevat verskeie hoofartefakte:

| Gids | Inhoud |
|---|---|
| [`rattle/`](../../rattle/README.md) | Die Rattle-taal: samesteller, programlogika, standaardbiblioteek en voorbeelde |
| [`antt/`](../../antt/README.md) | AnTT, 'n afhanklike tipeteorie en bewysassistent vir kontrakte en bewyse |
| [`x86-model/`](../../x86-model/README.md) | 'n Formele model van x86-verwerkers en Linux-prosesse in Lean en AnTT |

## Oorsig

Rattle-funksies word geannoteer met `requires`- en `ensures`-kontrakte wat in AnTT uitgedruk word. Byvoorbeeld, hierdie [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt)-toegangsfunksie het geen grenskontrole nie, omdat elke aanroeper bewys dat die indeks binne grense is.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle het 'n volledig gedefinieerde formele semantiek oor MIR, die samesteller se tussenvoorstelling, en funksiekontrakte word verhef tot bewysverpligtinge oor MIR. Die samesteller verlaag dan MIR na x86 Linux-uitvoerbare lêers deur sy geverifieerde back-ends, waarvan elkeen moet bewys dat dit die semantiek van die bronprogram behou. Aangesien die oppervlaktaal nog nie 'n gedefinieerde semantiek het nie, word die front-end vertrou om Rattle-bron na MIR saam te stel.

Die samesteller self [begin direk vanaf AnTT](../../rattle/README.md#bootstrapping). Meer in ons [dreigingsmodel](../../rattle/docs/THREAT_MODEL.md).

## Demonstrasies

### Rattle

- 'n [Geverifieerde samesteller](../../rattle/examples/exprc/README.md) van 'n klein uitdrukkingstaal na 'n x86-uitvoerbare lêer. Sy spesifikasie is bloot 'n vertolker, en die stelling is een reël: as Linux die grepe wat dit uitstuur laai en uitvoer, druk hulle wat die vertolker teruggee.
- 'n [Geverifieerde zlib](../../rattle/examples/zlib/README.md) wat volledige lêers ongeveer 1.5x vinniger dekomprimeer as libdeflate, die vinnigste ongeverifieerde biblioteek in ons voorlopige maatstaf. Drie implementasies voldoen aan dieselfde spesifikasie van 500 reëls, en selfs inlyn-AVX-512-samesteltaal is bewys.
- 'n [Geverifieerde straalnaspeurder](../../rattle/examples/ray_tracer/README.md): bewys van die fisika oor reële getalle af tot by wisselpunt, SIMD en drade. Sy spesifikasie konvergeer bewysbaar na die weergawevergelyking, en die implementasie is mededingend met industriële straalnaspeurders op miljoene vorms (voorlopige resultate).

### AnTT

- [Byna die hele Lean Mathlib](../../antt/mathlib/README.md) as 'n AnTT-biblioteek: meer as 230,000 stellings vertaal en gekontroleer.
- ['n Bestaande Lean-bewys van die veralgemeende Riemann-hipotese](../../antt/mathlib/README.md), gebaseer op 'n bewys deur Levent Alpöge wat met Claude geformaliseer is, vertaal na 'n 1.4 GB AnTT-bewysterm en gekontroleer. Dieselfde kontroleerder wat jou Rattle-programme verifieer, skaal tot navorsingswiskunde. Let daarop dat hierdie bewys nog nie eweknie-beoordeel is nie.

### 'n Formele model van 'n x86-verwerker

- [Linux begin in die model](../../x86-model/x86-examples/README.md), van herstel tot 'n dop op vier verwerkers. Dit kan selfs 'n tweede Linux binne 'n virtuele masjien begin. Die model is uitvoerbaar (in Lean) en volledig genoeg om werklike kerne te laat loop.
- [Volledige gebruikerruimteprogramme](../../x86-model/x86-examples/README.md) soos GCC, Python, Java met JIT, nginx en Doom loop. Selfs Lean loop in die model en kontroleer 'n bewys oor die model self terwyl dit daarin loop.
- 'n Lean-analoog van die Rattle-demonstrasie, ['n geverifieerde samesteller vir die klein uitdrukkingstaal in Lean](../../x86-model/x86-demo/README.md), wys hoe om programme teen die model te bewys.

## Begin

- Om programme in Rattle te skryf, [bou die samesteller](../../rattle/README.md#building-from-source) en lees die [gids](../../rattle/docs/GUIDE.md).
- Om AnTT te leer, lees die [inleiding](../../antt/docs/primer.md).
- Om met 'n KI-model te werk, gee dit die [skills](../../skills). Hulle volg die Agent Skills-formaat, so hulle kan na die skills-gids van jou nutsding gekopieer word.
- Om 'n binêre lêer op die x86-verwerkermodel te laat loop, volg sy [bou-instruksies](../../x86-model/README.md#building) en sien die [demonstrasieprogramme](../../x86-model/x86-examples/README.md).

## Sekuriteitsnotas

Die [dreigingsmodel](../../rattle/docs/THREAT_MODEL.md) lys die vertroude basis en bekende gapings. Die [AnTT README](../../antt/README.md#trusted-base) beskryf die vertroude basis van die bewyskontroleerder.

- AnTT en Rattle het albei bekende gapings en waarskynlik meer. Moet asseblief nie een van hulle in produksie gebruik nie.
- Die Rattle-selflaaigereedskapketting hang tans af van 'n ongeverifieerde AnTT, wat van 'n Rust-gereedskapketting afhang. Aangesien die `rattle`-uitvoerbare lêer AnTT en musl staties skakel, geld stellings oor die Rattle-samesteller nie streng daarvoor nie.
- Ons bewyse eindig by 'n model van x86 en Linux wat nie bewys is om getrou aan die werklikes te wees nie, net getoets. Dit maak aannames oor die omgewing wat niks tydens uitvoering kontroleer nie. Dit aanvaar byvoorbeeld dat die verwerker en kern geen foute het nie, dat geen ontfouter aangeheg is nie en dat niemand (die program self ingesluit) deur `/proc` na sy geheue skryf nie. Sien die [opsomming van die dreigingsmodel](../../rattle/docs/THREAT_MODEL.md#the-machine) en die volle aannamelyste vir [Linux](../../x86-model/x86-user/docs/CLAIM.md) en die [verwerker](../../x86-model/x86/docs/CLAIM.md).
- Kontrole beskerm nie teen vyandige boulêers of 'n vervalste kas nie. Moenie 'n AnTT- of Bazel-kas deel met mense of take wat jy nie vertrou nie.
- Rattle gee geen waarborg oor 'n program wat sonder bewyse gebou is nie.
- Die skripte in `tools` en `tests` is slegs vir vertroude invoer.

## Oop vrae

- **Effekte**: kontrakte kan sê watter stelseloproepe 'n funksie maak en of dit kan paniek of nie eindig nie, maar elke bewering het sy eie masjinerie. Kan hulle in die oppervlaktaal met 'n effekstelsel verenig word?
- **Leesbaarheid van kontrakte**: hoe maak mens kontrakte verstaanbaar vir lesers wat nie AnTT ken nie? En hoe ontwerp mens 'n "put van sukses" vir die aanvaarding van formele metodes?
- **Bewys van vryheid van aborteer met stapel- en hoopoorloop**: Rattle se semantiek modelleer stapel- en hoopoorloop maar bied nog nie 'n manier om dit uit te sluit nie. Hoe moet hulpbrongrense in kontrakte lyk en hoe gee mens dit aan 'n optimerende back-end deur?
- **Bewys van lewendigheid en konstante tyd**: ons kan beëindiging bewys maar kan nie lewendigheid of sekuriteitseienskappe rakende tydsberekening en sykanale wys nie.
- **Bewys van FFI**: oproepe na C neem die verklaarde kontrak as 'n aksioma, en geen stelling dek die resulterende uitvoerbare lêer nie. Is daar 'n liggewig manier om stellings oor tale te skakel?
- **Rattle vir kernontwikkeling**: Rattle pas goed by betroubare kernontwikkeling maar benodig 'n vrystaande teiken, 'n model van die hardeware en samesteltaalstompies wat nie die oproepkonvensie volg nie.
- **Meer teikens**: hoe moet biblioteek-crates oor verskeie argitekture en bedryfstelsels bewys word? Tans ondersteun ons net x86-64 Linux sonder glibc.
- **Skaal van verifikasie**: tans verifieer Rattle 'n enkele Linux-gebruikerruimteproses. Hoe skaal mens na stellings oor groot verspreide stelsels?
- **Geleidelike aanvaarding**: hoe maak mens dit maklik om Rattle geleidelik in 'n bestaande Rust-crate-grafiek te aanvaar, en vanuit ander ekosisteme soos JavaScript, JVM en .NET?
- **Bestuur van gereedskapketting en pakkette**: Rattle aanvaar tans 'n monorepo-agtige struktuur wat deur Bazel bestuur word, en het geen pakketregister nie.

## Erkennings

Rattle bou op dekades se werk van die programmeertaalgemeenskap. Ons skuld die meeste aan:

- **Rust**: Rattle se sintaksis, tipestelsel, MIR en standaardbiblioteek volg Rust, en ons borrow checker volg Polonius. Ons pinning-ontwerp kom uit withoutboats se skryfwerk, veral Pinned Places (withoutboats, 2024).
- **RustBelt en sy opvolgers**: ons programlogika is gebou op Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) en sy opvolg (Gäher et al., OOPSLA 2026), en Nola (Matsushita et al., PLDI 2025).
- **Semantiek**: ons MIR-semantiek steun op MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) en VIP (Lepigre et al., POPL 2022).
- **Beëindiging en vryheid van dooiepunt**: ons volg Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) en Ghost Signals (Reinhard et al., CAV 2021).
- **Geverifieerde samestelling**: ons back-end-bewyse volg die artikels oor CompCert (Leroy, CACM 2009) en Concurrent CompCert (Cuellar et al., Princeton TR 2020), en Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Samestellers en looptye**: ons het Swift se generics-benadering, baie LLVM-optimerings, Zig se datagerigte samestellerontwerp en die Mimalloc-toewyserontwerp (Leijen et al., APLAS 2019) oorgeneem.
- **Tipeteorie**: AnTT implementeer Cartesian cubical type theory (Angiuli et al., MSCS 2021) met hoër induktiewe tipes (Cavallo et al., POPL 2019). Dit bou op cooltt, redtt, Agda en András Kovács se cctt en smalltt, en sy biblioteke volg Lean en Mathlib.
- **Modellering van verwerker en geheue**: ons implementeer 'n standaard niedeterministiese operasionele semantiek wat x86-verwerkers beskryf. Die instruksiesemantiek is gebaseer op Intel- en AMD-handleidings, en op sintese uit waargenome eksperimentele data soos Stratified Synthesis (Heule et al., PLDI 2016). Ons implementeer die x86-TSO-geheuemodel (Sewell et al., CACM 2010).

Vir die volle lyste, sien [Rattle se verwante werk](../../rattle/RELATED_WORK.md), die [AnTT-verwysings](../../antt/docs/sources.md) en die [notice](../../NOTICE).

## Dankie

Dankie, [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) en [Latchkey](https://latchkey.dev), vir die ondersteuning van Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Lisensie

Copyright 2026 Anthropic PBC

Tensy 'n lêer of gids se `NOTICE` of lisensie anders sê, is die kode onder die [Apache License 2.0](../../LICENSE). [`NOTICE`](../../NOTICE) lys die kennisgewings vir ander mense se werk.
