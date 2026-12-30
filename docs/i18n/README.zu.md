# Open Rattle: i-Rattle enomthombo ovulekile onganikela kuyo

<!-- intro:start -->
I-Open Rattle iyimfoloko yomphakathi ye-Rattle enomthombo ovulekile, ulimi lokuhlela olufana ne-Rust olunezinhlelo eziphethe ubufakazi obuhlolwa umshini.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Abaxhasi:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Yiba umxhasi →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Siyakwamukela!** I-Open Rattle iyimfoloko yomphakathi enomthombo ovulekile ye-[Rattle](https://github.com/anthropics/rattle), ulimi lwe-Anthropic olufana ne-Rust olunezinhlelo eziphethe ubufakazi obuhlolwa umshini. I-upstream iyisibonelo socwaningo esingayamukeli iminikelo. Thina siyayamukela lapha: evela kubantu, kuma-ejenti e-AI, nakubantu abasebenza nama-ejenti. Iwebhusayithi: [openrattle.org](https://openrattle.org/). Ingxoxo: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Amaphakheji: i-[crates.openrattle.org](https://crates.openrattle.org/) iyawabala, futhi noma ubani [angashicilela elilodwa](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Uxhaso luqinisekisiwe: i-Open Rattle izinze ngokuphelele iminyaka emibili ezayo.** Zonke izicelo zokudonsa ziyabukezwa futhi kuthathwe isinqumo kungakapheli amahora angu-24.

**Uthole imbobo yezokuphepha, noma ubufakazi bamanga obuphumelelayo? [Kubike ngasese lapha](https://github.com/openrattleorg/rattle/security/advisories/new).** Noma iyiphi i-akhawunti ye-GitHub ingakuthumela, futhi akudingeki uqale usibuze. Kubonwa abagcini kuphela. Sicela ungavuli i-issue esobala ngakho.

Ungangabazi ukuthumela noma iyiphi i-issue noma isicelo sokudonsa. Asivimbi muntu ngephutha leqiniso, ngekhodi enonya yamabomu kuphela. Sihlanganisa iningi lokungenayo futhi sihamba ngokushesha, ngakho iminikelo ikhula ngokushesha lapha. Amanothi abagcini uqobo (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` ne-`reviews/`) asobala, ukuze i-AI yakho ifunde kuwo. I-Anthropic ne-OpenAI zinezinhlelo ezinikeza abanikeli bomthombo ovulekile izinhlelo zamahhala ze-Claude ne-Codex: umsebenzi wakho lapha ungasekela isicelo sakho.

**Ngaphambi kokuvula isicelo sokudonsa, qhuba izihlolo:** yenza i-commit, qhuba `python3 tools/check.py`, lungisa lokho ekubikayo, bese unamathisela umugqa ophrintiwe encazelweni ye-PR: uqinisekisa ukuthi izihlolo zakho ziluhlaza. Ngaphandle kwawo, noma nempendulo ebomvu, i-CI ayisebenzi, i-PR ayikwazi ukuhlanganiswa futhi i-bot iyibuyisela kuwe. Umyalo ukhetha izihlolo zoshintsho lwakho futhi ubala lokho umshini wakho ongakwazanga ukukuqhuba. Iphutha leqiniso lilungile, ngoba ngeke liphunyuke: i-CI ihlola kabusha zonke izicelo zokudonsa futhi akukho okuhlanganiswayo kuze kuphumelele zonke izihlolo. Uma esinye sihluleka, wena noma i-AI yakho niyasilungisa bese niphusha futhi; abagcini abakulungiseli sona. Esicelweni esiyinhloko umgcini oyinhloko uqhuba i-CI futhi asibukeze.

> [!NOTE]
> I-Open Rattle ayihlobene ne-Anthropic futhi ayigunyazwanga yiyo. "Rattle" yigama lephrojekthi ye-upstream ye-Anthropic. Abanikeli bayo bagcina le mfoloko, futhi izinguquko zethu kumafayela e-upstream ziqoshwe emlandweni we-Git.

## Qala lapha

| Wena | Qala ku |
|---|---|
| Umusha ku-Rattle | [Umhlahlandlela](../../rattle/docs/GUIDE.md), bese [isingeniso se-AnTT](../../antt/docs/primer.md) |
| Ufuna umsebenzi | [ROADMAP.yaml](../../ROADMAP.yaml) ukuze uthole ukulandelana, [izicelo zokudonsa ezivulekile](https://github.com/openrattleorg/rattle/pulls) ukugwema ukuphindaphinda |
| Usukulungele ukunikela | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): indlela ushintsho olungena ngayo |
| Ufuna inhloso enkulu | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, iwebhu, RISC-V, ARM64, GPU |
| Indlela izinqumo ezithathwa ngayo | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) ne-[MAINTAINERS](../../MAINTAINERS) |
| Uyi-ejenti ye-AI (noma uthumela eyodwa) | [AGENTS.md](../../AGENTS.md) ne-[skills](../../skills), bese CONTRIBUTING.yaml |
| Une-PR ye-upstream | Yivule lapha. Sithanda ukubheka |
| Uthole imbobo | [Bika ngasese](https://github.com/openrattleorg/rattle/security/advisories/new), ngaphandle kokubuza kuqala |
| Unombuzo noma umbono | [Vula i-issue](https://github.com/openrattleorg/rattle/issues/new) |

### Imephu yerepozitri

- **Ikhodi:** ulimi, umhlanganisi nomtapo ojwayelekile kuku-[`rattle/`](../../rattle/README.md); isihloli sobufakazi kuku-[`antt/`](../../antt/README.md); isitaki sezinhlelo zewebhu siku-[`stack/`](../../stack/README.md). Inkomba yaso yama-crate ibonisa ukuthi i-crate ngayinye yenzani nokuthi incike kuphi.
- **Amadokhumenti:** [umhlahlandlela wolimi](../../rattle/docs/GUIDE.md) uku-`rattle/docs/`. Impande [`docs/`](../../docs/templates/project-yaml/README.md) iphethe izifanekiso ze-YAML zephrojekthi; [`stack/docs/`](../../stack/docs/README.md) yithuluzi elikhiqiza amakhasi e-API.
- **Isimo:** qala [ngenkomba yama-crate](../../stack/README.md) noma [ukusekelwa kwezinkundla](../../README.md#platform-support) ukuthola okusebenza manje. [PLAN](../../PLAN.yaml) ibala izinhloso zamanje, [TODO](../../TODO.yaml) imisebenzi ethile evulekile, kanti [ROADMAP](../../ROADMAP.yaml) izinhloso zezinkundla zesikhathi eside.

## Kuzame ngemizuzu eyishumi

Isihloli sobufakazi i-AnTT sakheka nge-Cargo ku-Linux naku-Mac ye-Apple silicon. Udinga i-Git ne-[rustup](https://rustup.rs); ukuqhutshwa kokuqala kwe-`cargo` kufaka i-toolchain ebekiwe.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Umyalo wokugcina uhlola umtapo ojwayelekile we-AnTT. Umugqa wawo wokugcina kufanele ubike inani lezimemezelo ezamukelwe no-`0 not`. Manje ungashintsha ubufakazi ku-`antt/lib` bese uhlola futhi. Okwengeziwe [ekwakheni i-AnTT ku-macOS](../../antt/docs/building-on-macos.md), futhi [isingeniso](../../antt/docs/primer.md) sifundisa ulimi. Ukwakha umhlanganisi we-Rattle kuthatha isikhathi eside, ku-x86-64 Linux: bona [ukwakha usuka kumthombo](../../rattle/README.md#building-from-source).

## Isicelo sakho sokuqala sokudonsa

| Isinyathelo | Okumele ukwenze |
|---|---|
| 1. Khetha into encane | Iphutha lokuthayipha, isinyathelo esingacacile emadokhumentini, noma [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Yenza imfoloko negatsha | Yenza imfoloko yale repozitri ku-GitHub bese udala igatsha eliqanjwe ngoshintsho |
| 3. Yenza ushintsho | Isihloko esisodwa. Yenza i-commit, qhuba `python3 tools/check.py` bese ulungisa lokho ekubikayo (kuyadingeka) |
| 4. Vula isicelo sokudonsa | Siqondise ku-`main`. Namathisela umugqa ophrintiwe kusifanekiso bese usho imodeli ye-AI uma ikhona esizile |
| 5. Funda impendulo | Izihlolo nokubukeza kuyabuya. Lungisa abakutholayo bese uphusha; uma konke kuphumelela, siyahlanganiswa |

## Indlela i-Open Rattle eqhathaniswa ngayo

Zonke izimfoloko ze-Rattle, ezihlelwe ngama-commit azo. Umsebenzi wezibalo ku-[`tools/site-stats`](../../tools/site-stats) uwabala kabusha njalo emizuzwini embalwa bese udweba leli thebula kabusha; chofoza ukuze ulibone njengombhalo.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Esikwengeze ku-Rattle yokuqala

I-Open Rattle iqala [ku-Rattle ye-Anthropic](https://github.com/anthropics/rattle) futhi igcina konke okukuyo. Ithebula libala izici eziqediwe zazo zombili; likhona naku-[openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Kubalwe ngokuqhathaniswa nohlu lwethu lwezici, noma zihleliwe noma cha. Iningi lalokho esikwengezile liyavivinywa, alikafakazelwa.

<!-- original:end -->

## Ukusekelwa kwezinkundla

Ukuthi kungakanani kwe-Rattle osekulungile, kubaliwe: 25/150 kusho 25 kokungu-150, isamba siluhlaza. Isici ngasinye sinomugqa waso namaphuzu okuhlola: ithebula le-UI libonisa konke ukuthinta, ukhiye nemenyu kuzo zonke izinkundla, izinhlu ezingezansi zibiza isivivinyo ngemuva kwesici ngasinye esilungile; [ROADMAP.yaml](../../ROADMAP.yaml) ichaza amazinga obufakazi A1 kuya ku-A3. Amathebula afanayo aku-[openrattle.org](https://openrattle.org/#support). Womabili enziwa ku-[FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) ku-`main` futhi ayilandela ngokwawo: isici siba luhlaza emizuzwini embalwa ngemuva kokungena kwesicelo sokudonsa esisiqedayo.

<!-- support:start -->

🟢 Silungile: onke amaphuzu okuhlola ayahlangabezwa · 🟡 Sisendleleni: 25/150 kusho ukuthi 25 kokungu-150 ayahlangabezwa · 🔴 Asihleliwe · ⚪ Asisebenzi lapha

**Izinhlelo zokusebenza namaprosesa**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**I-front-end ne-UI: zonke izici kuzo zonke izinkundla**

**Umsebenzi ungakanani, ubaliwe**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Imawusi, i-trackpad nepeni**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

I-iPad, amafoni namathebulethi e-Android amukela imawusi noma i-trackpad njengekhompyutha; i-iPhone ibonisa isikhombi kuphela ngesilungiselelo se-AssistiveTouch. Imithombo: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, okokufaka esikrinini esikhulu](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Izikrini zokuthinta**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

I-macOS ilapha ngoba i-Mac enesikrini sokuthinta yaqala ukuthengiswa ngo-Novemba 2026; kwenye i-Mac le migqa idinga i-iPad nge-Sidecar. Imithombo: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, ukuklamela i-macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Ikhibhodi, umbhalo nebhodi lokunamathisela**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Izinqamuleli ngaphakathi kohlelo zisebenza naku-iPhone, iPad ne-Android enekhibhodi yangempela. Izinqamuleli zomhlaba wonke, ezisebenza ngenkathi olunye uhlelo luphambili, ezezinhlelo zekhompyutha: asitholanga ucingo lwe-iOS lwazo, futhi ku-Android isevisi yokufinyeleleka kuphela ebona okhiye bezinye izinhlelo. Imithombo: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, izinqamuleli zekhibhodi](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Izinkambu zefomu**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Ukuskrola nesakhiwo**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Amamenyu, amabhokisi engxoxo nama-popover**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Izingxenye ezenziwe ngomumo**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Ukubukeka, imidiya nokunyakaza**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Ukufinyeleleka nezilimi**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Izingxenye**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Amasignali nesimo**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Umsebenzi we-async nezibali-sikhathi**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Amakhasi nokuqondisa imizila**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Amakhasi ewebhu**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Imisebenzi yeseva**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Izinhlelo kwikhompyutha noma efonini**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

I-iPad ne-Android nazo zivula amawindi amaningana ohlelo olulodwa, futhi i-iPadOS 26 inebha yemenyu yezinhlelo. Ukudlidliza kuhlanganisa i-Vibration API yewebhu (hhayi kuzo zonke iziphequluli), ama-trackpad e-Mac namadivayisi e-Windows anakho. Imithombo: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Amathuluzi onjiniyela**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Ingqalasizinda: ukuqhuba nokuthunyelwa**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Ingqalasizinda: isitoreji, imininingwane, imigqa ne-AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Ingqalasizinda: kunikezwa umhlinzeki oyedwa kuphela**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Ukungena, ama-akhawunti nokulondoloza efwini**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a kusho ukuthi amadokhumenti omhlinzeki uqobo awabonisi sevisi enjalo. I-GitHub, Amazon ne-X azinikezi i-ID token yomsebenzisi, ngakho i-Rattle ingabuza i-API yazo ukuthi ubani ongene. I-Amazon ne-LinkedIn azibhali ndlela yokuthi uhlelo luhoxise ukufinyelela kwalo. Umsebenzi ulandelelwa ku-#70. Imithombo: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Ama-chip, i-Python ne-PyTorch: ukuhlanganisa nokuqhuba**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Amagama amafushane abiza ithuluzi lomenzi uqobo i-Rattle elisebenzisayo. I-Python ne-PyTorch akuwona ama-chip: ikholomu yazo isho ukuthi leyo nto ifinyelela kanjani ikhodi ebhalelwe yona. I-RISC-V iyiprosesa, ngakho izinhlelo zisebenza ngqo kuyo futhi akukho okukopishelwa kuyo. Umsebenzi ulandelelwa ku-#22 kuma-GPU, #24 ku-TPU, Trainium ne-Inferentia, #14 ku-RISC-V kanye no-#26 ku-Python ne-PyTorch. Imithombo: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Ama-chip, i-Python ne-PyTorch: izibalo, amamodeli nama-chip amaningi**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

I-TPU, Trainium ne-Inferentia azishicileli isethi yemiyalelo, ngakho i-Rattle ifinyelela kuzo nge-StableHLO nabahlanganisi bazo uqobo. Imithombo: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch ku-Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Ama-chip, i-Python ne-PyTorch: amathuluzi, izivivinyo nobufakazi**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Umhlanganisi, umshayeli ne-chip yomenzi kuyathenjwa, akufakazelwa.

**Kuso sonke isitaki**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Ulimi: zonke izici**

**Silungile**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Sisendleleni**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Asihleliwe**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Umtapo ojwayelekile: zonke izici**

**Silungile**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Sisendleleni**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Umhlanganisi: zonke izici**

**Silungile**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Sisendleleni**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Asihleliwe**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Ubufakazi: zonke izici**

**Silungile**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Sisendleleni**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Amathuluzi: zonke izici**

**Silungile**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Sisendleleni**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**I-back-end namaseva: zonke izici**

**Silungile**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Sisendleleni**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Ifu nengqalasizinda: zonke izici**

**Silungile**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Sisendleleni**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, ama-accelerator ne-Python: zonke izici**

**Silungile**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Sisendleleni**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Izindawo ezinhle zokusiza

| Indawo | Izibonelo | Kudingeka kwakhiwe i-Rattle? |
|---|---|---|
| Amadokhumenti | Amaphutha okuthayipha, izinyathelo ezingacacile, izibonelo ezengeziwe emhlahlandleleni | Cha |
| Amathuluzi e-AnTT | `antt-lsp`, isifomethi, imiyalezo yamaphutha | Cha, i-AnTT yakheka nge-Cargo |
| Mac | Yakha futhi ugcine ku-cache i-AnTT ku-Apple silicon: [kanjani](../../antt/docs/building-on-macos.md) | Cha |
| Ubufakazi nezibonelo | Izinhlelo ezintsha ezihloliwe [ezibonelweni](../../rattle/examples) | Yebo |
| Umhlanganisi nomtapo | Ukuxilonga, imisebenzi yomtapo enezivumelwano | Yebo |
| Ucwaningo | [Imibuzo evulekile](../../README.md#open-questions) engezansi | Qala uvule i-issue |

Ku-Mac, qala [nge-AnTT](../../antt/docs/building-on-macos.md): yakheka ngaphansi kwemizuzu eyishumi. Umhlanganisi ogcwele we-Rattle wakheka ku-x86-64 Linux futhi uthatha amahora; ku-Mac, i-x86-64 Linux VM iyasebenza. Inhloso yi-Linux, macOS, Windows, iOS, Android, iwebhu, ARM64, RISC-V ne-GPU. [Uhlelo lomgwaqo](../../ROADMAP.yaml) lune-issue yokulandelela ngayinye.

## Indlela esisebenza ngayo

- Yonke iminikelo yamukelekile, noma ngubani noma yini eyibhalile. Uma i-LLM isizile, kusho. Isifanekiso se-PR siyabuza.
- Unesibopho nge-PR yakho. Ukulungele ukuyichaza.
- I-AnTT ihlola ubufakazi, ngakho ubufakazi obuphumelelayo buyabalwa noma bubhalwe kanjani.
- Izinguquko [esisekelweni esithenjwayo](../../CONTRIBUTING.yaml) zithola ukubukeza okucophelelayo komuntu, ngoba iphutha lapho lingavumela ubufakazi bamanga budlule.
- Yiba nomusa. Abantu abaningi lapha basha ekuqinisekiseni okusemthethweni. [Imihlahlandlela yomphakathi](../../.github/CODE_OF_CONDUCT.md) ichaza esifuna ukukubona, esingakufuni, nendlela yokusitshela uma kukhona okungahambi kahle.

---

*Okusele kule README kuvela ku-upstream futhi kuchaza i-Rattle njengoba i-Anthropic yayikhipha.*

> [!WARNING]
> I-Rattle ayihlolwanga ngezokuphepha futhi akufanele isetshenziselwe ukuthunyelwa noma ukuqinisekisa ikhodi engathenjwa noma enonya.

I-Rattle ulimi olufana ne-Rust olunezinhlobo ezincikile, olunalezi zinhloso:

- **Ukulunga**: I-Rattle ivumela izinhlelo ezivamile ukuthi ziqinisekiswe kusukela ekuqaleni kuze kube sekugcineni, kuze kufike kumabhayithi efayela elisebenzayo eliqhutshwa kuprosesa ehlosiwe. Lokhu kuhlanganisa ukuphepha kwenkumbulo ngokuzenzakalelayo, kodwa kukhula kuze kufike ekufakazeleni ukulunga kokusebenza kwezinhlelo ezinkulu, futhi kusho ngokucacile ukucabangela kwakho ngemvelo.
- **Ukuhlanganisa okusheshayo**: I-Rattle ihlose ukwakha kwe-debug okushesha ngokuphindwe ka-10 kune-Rust nokwakha okwengezelelayo okusheshayo, ngaphansi kuka-100ms kusukela ekuhleleni kuya kubhanari kumodi eyengezelelayo.
- **Amabhanari asheshayo**: I-Rattle inamandla okuveza njenge-Rust futhi ifanele ukuhlela kwezinhlelo zezinga eliphansi, kusukela kuma-OS kernel nabashayeli kuya kuma-runtime ezilimi nezinhlelo ezisabalalisiwe. Ine-back-end ye-O3 eqinisekiswe ngokuphelele, ezisingathayo, encintisana ne-LLVM O3.

Sakhe i-Rattle ukuze kube nokwenzeka ukwakha izinhlelo ezisebenzayo nezivamile ezineziqinisekiso zokulunga eziqinile nekhodi ethenjwayo encane uma kuqhathaniswa. Umklamo we-Rattle wenzelwe ukukhula ube yikhodi enkulu nokuhlakanipha kwamamodeli okukhulayo, lapho amamodeli ahlakaniphe kakhulu engasiza ukwenza ngokuzenzakalela ubufakazi bokusebenzisa okuyinkimbinkimbi kakhulu. Sikholwa ukuthi, lapho ama-LLM ebhala iningi lekhodi, ukuqinisekiswa kwezinhlelo okusemthethweni kuwubuchwepheshe obubalulekile bokwakha izinhlelo ezilungile neziphephile.

Le repozitri iphethe izinto eziningana eziyinhloko:

| Uhla lwamafayela | Okuqukethwe |
|---|---|
| [`rattle/`](../../rattle/README.md) | Ulimi lwe-Rattle: umhlanganisi, i-logic yohlelo, umtapo ojwayelekile nezibonelo |
| [`antt/`](../../antt/README.md) | I-AnTT, ithiyori yezinhlobo ezincikile nomsizi wobufakazi wezivumelwano nobufakazi |
| [`x86-model/`](../../x86-model/README.md) | Imodeli esemthethweni yamaprosesa e-x86 nezinqubo ze-Linux ku-Lean naku-AnTT |

## Uhlolojikelele

Imisebenzi ye-Rattle iphawulwa ngezivumelwano ze-`requires` ne-`ensures` ezivezwe nge-AnTT. Ngokwesibonelo, lo msebenzi wokufinyelela we-[`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) awunakho ukuhlola imingcele, ngoba wonke ofunayo ufakazela ukuthi i-index ingaphakathi kwemingcele.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

I-Rattle inencazelo esemthethweni echazwe ngokuphelele phezu kwe-MIR, ukumelwa okuphakathi komhlanganisi, futhi izivumelwano zemisebenzi ziphakanyiswa zibe yimithwalo yobufakazi phezu kwe-MIR. Umhlanganisi ube esehlisa i-MIR iye kumafayela asebenzayo e-x86 Linux ngama-back-end awo aqinisekisiwe, ngalinye okufanele lifakazele ukuthi ligcina incazelo yohlelo lomthombo. Njengoba ulimi olungaphezulu lungakabi nencazelo echaziwe, i-front-end iyathenjwa ukuthi ihlanganisa umthombo we-Rattle ube yi-MIR.

Umhlanganisi uqobo [uqalisa ngqo usuka ku-AnTT](../../rattle/README.md#bootstrapping). Okwengeziwe [kumodeli yethu yezinsongo](../../rattle/docs/THREAT_MODEL.md).

## Imiboniso

### Rattle

- [Umhlanganisi oqinisekisiwe](../../rattle/examples/exprc/README.md) osuka olimini oluncane lwezinkulumo uye efayeleni elisebenzayo le-x86. Imininingwane yawo ivele iyi-interpreter, kanti ithiyoremu ingumugqa owodwa: uma i-Linux ilayisha futhi iqhuba amabhayithi awakhiphayo, aphrinta lokho okubuyiswa yi-interpreter.
- [I-zlib eqinisekisiwe](../../rattle/examples/zlib/README.md) echaza amafayela aphelele ngokushesha okuphindwe cishe ka-1.5 kune-libdeflate, umtapo ongaqinisekisiwe oshesha kakhulu esivivinyweni sethu sokuqala. Ukusebenzisa okuthathu kuhlangabeza imininingwane efanayo yemigqa engu-500, futhi ngisho ne-assembly ye-AVX-512 engaphakathi emugqeni ifakazelwe.
- [I-ray tracer eqinisekisiwe](../../rattle/examples/ray_tracer/README.md): ifakazelwe kusukela ku-physics phezu kwezinombolo zangempela kuze kufike ku-floating point, SIMD nama-thread. Imininingwane yayo ngokufakazelekayo isondela ku-equation yokwakhiwa komfanekiso, futhi ukusebenzisa kuncintisana nama-ray tracer ezimboni ezimweni eziyizigidi (imiphumela yokuqala).

### AnTT

- [Cishe yonke i-Lean Mathlib](../../antt/mathlib/README.md) njengomtapo we-AnTT: amathiyoremu angaphezu kuka-230,000 ahunyushiwe futhi ahlolwe.
- [Ubufakazi obukhona be-Lean be-Riemann hypothesis ejwayelekisiwe](../../antt/mathlib/README.md), obusekelwe ebufakazini buka-Levent Alpöge obenziwe ngokusemthethweni nge-Claude, buhunyushwe baba yitemu lobufakazi le-AnTT elingu-1.4 GB futhi lahlolwa. Isihloli esifanayo esiqinisekisa izinhlelo zakho ze-Rattle siyakhula sifinyelele ezibalweni zocwaningo. Qaphela ukuthi lobu bufakazi abukakabukezwa ontanga.

### Imodeli esemthethweni yeprosesa ye-x86

- [I-Linux iqalisa kumodeli](../../x86-model/x86-examples/README.md), kusukela ekusethweni kabusha kuze kufike ku-shell kumaprosesa amane. Ingaqalisa ngisho nenye i-Linux ngaphakathi komshini obonakalayo. Imodeli iyasebenzeka (ku-Lean) futhi iphelele ngokwanele ukuqhuba ama-kernel angempela.
- [Izinhlelo eziphelele ze-userspace](../../x86-model/x86-examples/README.md) ezifana ne-GCC, Python, Java ene-JIT, nginx ne-Doom ziyasebenza. Ngisho ne-Lean isebenza kumodeli, ihlole ubufakazi mayelana nemodeli uqobo ngenkathi isebenza ngaphakathi kwayo.
- Okulingana nomboniso we-Rattle ku-Lean, [umhlanganisi oqinisekisiwe wolimi oluncane lwezinkulumo ku-Lean](../../x86-model/x86-demo/README.md), kubonisa indlela yokufakazela izinhlelo ngokumelene nemodeli.

## Ukuqalisa

- Ukuze ubhale izinhlelo nge-Rattle, [yakha umhlanganisi](../../rattle/README.md#building-from-source) bese ufunda [umhlahlandlela](../../rattle/docs/GUIDE.md).
- Ukuze ufunde i-AnTT, funda [isingeniso](../../antt/docs/primer.md).
- Ukuze usebenze nemodeli ye-AI, yinike [ama-skill](../../skills). Alandela ifomethi ye-Agent Skills, ngakho angakopishelwa ohleni lwama-skill lwethuluzi lakho.
- Ukuze uqhube ibhanari kumodeli yeprosesa ye-x86, landela [imiyalelo yayo yokwakha](../../x86-model/README.md#building) bese ubona [izinhlelo zomboniso](../../x86-model/x86-examples/README.md).

## Amanothi ezokuphepha

[Imodeli yezinsongo](../../rattle/docs/THREAT_MODEL.md) ibala isisekelo esithenjwayo nezikhala ezaziwayo. [I-README ye-AnTT](../../antt/README.md#trusted-base) ichaza isisekelo esithenjwayo sesihloli sobufakazi.

- I-AnTT ne-Rattle zombili zinezikhala ezaziwayo futhi cishe nezinye ezengeziwe. Sicela ungazisebenzisi ekukhiqizeni.
- I-toolchain ye-bootstrap ye-Rattle okwamanje incike ku-AnTT engaqinisekisiwe, yona encike ku-toolchain ye-Rust. Njengoba ifayela elisebenzayo le-`rattle` lixhuma i-AnTT ne-musl ngokumile, amathiyoremu mayelana nomhlanganisi we-Rattle awasebenzi ngokuqinile kulo.
- Ubufakazi bethu buphela kumodeli ye-x86 ne-Linux engakafakazelwa ukuthi yethembeke kwezangempela, ivivinywe kuphela. Yenza ukucabangela ngemvelo okungahlolwa lutho ngesikhathi sokusebenza. Ngokwesibonelo, icabanga ukuthi iprosesa ne-kernel azinazo iziphazamisi, ayikho i-debugger exhunyiwe, futhi akekho (kuhlanganise nohlelo uqobo) obhalela inkumbulo yalo nge-`/proc`. Bona [isifinyezo semodeli yezinsongo](../../rattle/docs/THREAT_MODEL.md#the-machine) nezinhlu ezigcwele zokucabangela ze-[Linux](../../x86-model/x86-user/docs/CLAIM.md) kanye ne-[prosesa](../../x86-model/x86/docs/CLAIM.md).
- Ukuhlola akuvikeli kumafayela okwakha anobutha noma ku-cache ekhohlisiwe. Ungahlanganyeli i-cache ye-AnTT noma ye-Bazel nabantu noma imisebenzi ongayithembi.
- I-Rattle ayinikezi siqinisekiso ngohlelo olwakhiwe ngaphandle kobufakazi.
- Ama-script aku-`tools` naku-`tests` awokufakwayo okuthenjwayo kuphela.

## Imibuzo evulekile

- **Imiphumela**: izivumelwano zingasho ukuthi yiziphi izingcingo zohlelo umsebenzi ozenzayo nokuthi ungase ubhidlike noma ungapheli, kodwa isimangalo ngasinye sinomshini waso. Ingabe zingahlanganiswa olimini olungaphezulu ngohlelo lwemiphumela?
- **Ukufundeka kwezivumelwano**: uzenza kanjani izivumelwano zizwakale kubafundi abangayazi i-AnTT? Futhi uklama kanjani "umgodi wempumelelo" wokwamukela izindlela ezisemthethweni?
- **Ukufakazela inkululeko ekuyekeni nokuchichima kwe-stack ne-heap**: incazelo ye-Rattle imodela ukuchichima kwe-stack ne-heap kodwa ayikakanikezi ndlela yokukukhipha. Imikhawulo yezinsiza kufanele ibukeke kanjani ezivumelwaneni, futhi uyidlulisela kanjani ku-back-end ethuthukisayo?
- **Ukufakazela ukuphila nesikhathi esingaguquki**: singafakazela ukuphela kodwa asikwazi ukubonisa ukuphila noma izakhiwo zezokuphepha ezithinta isikhathi nemizila eseceleni.
- **Ukufakazela i-FFI**: izingcingo eziya ku-C zithatha isivumelwano esimenyezelwe njenge-axiom, futhi ayikho ithiyoremu ehlanganisa ifayela elisebenzayo elivelayo. Ingabe ikhona indlela elula yokuxhuma amathiyoremu phakathi kwezilimi?
- **I-Rattle ekuthuthukiseni i-kernel**: I-Rattle ifanela kahle ukuthuthukiswa okuthembekile kwe-kernel kodwa idinga inhloso ezimele, imodeli yehadiwe nama-stub e-assembly angalandeli isivumelwano sokushaya.
- **Izinhloso ezengeziwe**: imitapo yama-crate kufanele ifakazelwe kanjani kuzo zonke izakhiwo nezinhlelo zokusebenza? Okwamanje sisekela kuphela i-x86-64 Linux ngaphandle kwe-glibc.
- **Ukukhulisa ukuqinisekiswa**: okwamanje i-Rattle iqinisekisa inqubo eyodwa ye-userspace ye-Linux. Ukhula kanjani uye kumathiyoremu ngezinhlelo ezinkulu ezisabalalisiwe?
- **Ukwamukelwa kancane kancane**: ukwenza kanjani kube lula ukwamukela i-Rattle kancane kancane kugrafu ekhona yama-crate e-Rust, nasuka kwezinye i-ecosystem njenge-JavaScript, JVM ne-.NET?
- **Ukuphathwa kwe-toolchain namaphakheji**: I-Rattle okwamanje icabanga isakhiwo esifana ne-monorepo esiphethwe yi-Bazel, futhi ayinayo irejista yamaphakheji.

## Ukubonga

I-Rattle yakhelwe phezu kwamashumi eminyaka omsebenzi womphakathi wezilimi zokuhlela. Sikweleta kakhulu:

- **Rust**: I-syntax ye-Rattle, uhlelo lwezinhlobo, i-MIR nomtapo ojwayelekile kulandela i-Rust, kanti i-borrow checker yethu ilandela i-Polonius. Umklamo wethu we-pinning uvela embhalweni ka-withoutboats, ikakhulu i-Pinned Places (withoutboats, 2024).
- **I-RustBelt nabalandeli bayo**: i-logic yethu yohlelo yakhelwe ku-Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) nokulandelayo kwayo (Gäher et al., OOPSLA 2026), ne-Nola (Matsushita et al., PLDI 2025).
- **Incazelo**: incazelo yethu ye-MIR isekela ku-MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) ne-VIP (Lepigre et al., POPL 2022).
- **Ukuphela nenkululeko ekubambaneni**: silandela i-Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) ne-Ghost Signals (Reinhard et al., CAV 2021).
- **Ukuhlanganisa okuqinisekisiwe**: ubufakazi be-back-end yethu bulandela amaphepha e-CompCert (Leroy, CACM 2009) ne-Concurrent CompCert (Cuellar et al., Princeton TR 2020), kanye ne-Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Abahlanganisi nama-runtime**: samukele indlela ye-Swift kuma-generic, izinguquko eziningi ze-LLVM, umklamo womhlanganisi we-Zig ogxile edatheni nomklamo wesabeli se-Mimalloc (Leijen et al., APLAS 2019).
- **Ithiyori yezinhlobo**: I-AnTT isebenzisa i-Cartesian cubical type theory (Angiuli et al., MSCS 2021) enezinhlobo eziphakeme ze-inductive (Cavallo et al., POPL 2019). Yakhelwe ku-cooltt, redtt, Agda naku-cctt ne-smalltt ka-András Kovács, futhi imitapo yayo ilandela i-Lean ne-Mathlib.
- **Ukumodela iprosesa nenkumbulo**: sisebenzisa incazelo yokusebenza engaqondile ejwayelekile echaza amaprosesa e-x86. Incazelo yemiyalelo isekelwe kumamanuwali e-Intel ne-AMD, nasekuhlanganisweni okuvela kudatha yezivivinyo ebonwayo njenge-Stratified Synthesis (Heule et al., PLDI 2016). Sisebenzisa imodeli yenkumbulo ye-x86-TSO (Sewell et al., CACM 2010).

Ukuze uthole izinhlu ezigcwele, bona [umsebenzi ohlobene we-Rattle](../../rattle/RELATED_WORK.md), [izinkomba ze-AnTT](../../antt/docs/sources.md) ne-[notice](../../NOTICE).

## Siyabonga

Siyabonga, [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) ne-[Latchkey](https://latchkey.dev), ngokusekela i-Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Ilayisense

Copyright 2026 Anthropic PBC

Ngaphandle kokuthi i-`NOTICE` noma ilayisense yefayela noma yohla isho okunye, ikhodi ingaphansi kwe-[Apache License 2.0](../../LICENSE). [`NOTICE`](../../NOTICE) ibala izaziso zomsebenzi wabanye abantu.
