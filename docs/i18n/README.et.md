# Open Rattle: avatud lähtekoodiga Rattle, millesse saate panustada

<!-- intro:start -->
Open Rattle on kogukonna avatud lähtekoodiga haru Rattle'ist, Rustile sarnasest programmeerimiskeelest, mille programmid kannavad masinkontrollitud tõestusi.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Toetajad:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Hakka toetajaks →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Tere tulemast!** Open Rattle on kogukonna avatud lähtekoodiga [Rattle](https://github.com/anthropics/rattle) haru; see on Anthropicu Rustile sarnane keel, mille programmid tulevad masinkontrollitud tõestustega. Algne projekt on uurimuslik eelvaade, mis ei võta panuseid vastu. Meie võtame: inimestelt, AI-agentidelt ja agentidega töötavatelt inimestelt. Veebileht: [openrattle.org](https://openrattle.org/). Vestlus: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Paketid: [crates.openrattle.org](https://crates.openrattle.org/) loetleb need; igaüks võib [avaldada oma](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Rahastus tagatud: Open Rattle on täielikult kestlik järgmised kaks aastat.** Iga pull request vaadatakse üle ja saab otsuse 24 tunni jooksul.

**Leidsite turvaaugu või vale tõestuse, mis läbi läheb? [Teatage sellest siin privaatselt](https://github.com/openrattleorg/rattle/security/advisories/new).** Teate võib saata iga GitHubi konto ja te ei pea meilt esmalt küsima. Seda näevad ainult hooldajad. Ärge avage selle kohta avalikku ülesannet.

Saatke julgelt ükskõik milline probleemiteade või pull request. Ausa vea eest ei keela me kunagi kedagi, ainult tahtlikult pahatahtliku koodi eest. Liidame enamiku saabuvast ja liigume kiiresti, nii et panused kogunevad siin kiiresti. Hooldajate märkmed (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` ja `reviews/`) on avalikud, nii et teie AI saab neist õppida. Anthropicul ja OpenAI-l on programmid, mis annavad avatud lähtekoodi panustajatele tasuta Claude'i ja Codexi paketid: teie siinne töö võib teie taotlust toetada.

**Enne pull request'i avamist käivitage kontrollid:** tehke commit, käivitage `python3 tools/check.py`, parandage, mida see teatab, ja kleepige prinditud rida PR-i kirjeldusse: see kinnitab, et teie kontrollid on rohelised. Ilma selleta või punase tulemusega CI ei käivitu, PR-i ei saa liita ja bot saadab selle tagasi. Käsk valib kontrollid selle järgi, mida muutsite, ja prindib, mida teie arvuti ei suutnud käivitada. Aus viga on lubatud, sest see ei pääse läbi: CI kontrollib iga pull request'i uuesti ja midagi ei liideta enne, kui kõik kontrollid läbitakse. Kui mõni ebaõnnestub, parandate teie või teie AI selle ja saadate uuesti; hooldajad seda teie eest ei paranda. Juhthooldaja käivitab CI tuuma puudutaval pull request'il ja vaatab selle üle.

> [!NOTE]
> Open Rattle ei ole Anthropicuga seotud ega tema poolt heaks kiidetud. „Rattle” on Anthropicu algse projekti nimi. Seda haru juhivad selle panustajad ja meie muudatused algsetes failides on Giti ajaloos.

## Alustage siit

| Olete | Alustage sellest |
|---|---|
| Uus Rattle'is | [Juhend](../../rattle/docs/GUIDE.md), seejärel [AnTT sissejuhatus](../../antt/docs/primer.md) |
| Otsite tegevust | Vaadake järjekorra jaoks [ROADMAP.yaml](../../ROADMAP.yaml) ja [avatud pull request'e](https://github.com/openrattleorg/rattle/pulls), et mitte tööd dubleerida |
| Valmis panustama | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): kuidas muudatus sisse jõuab |
| Otsite suurt eesmärki | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, veeb, RISC-V, ARM64, GPU |
| Kuidas otsustatakse | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) ja [MAINTAINERS](../../MAINTAINERS) |
| AI-agent (või juhite seda) | [AGENTS.md](../../AGENTS.md) ja [skills](../../skills), seejärel CONTRIBUTING.yaml |
| Teil on PR algsele projektile | Avage see siin. Vaatame selle hea meelega üle |
| Leidsite turvaaugu | [Teatage privaatselt](https://github.com/openrattleorg/rattle/security/advisories/new), esmalt küsida pole vaja |
| Teil on küsimus või idee | [Avage ülesanne](https://github.com/openrattleorg/rattle/issues/new) |

### Repositooriumi kaart

- **Kood:** [`rattle/`](../../rattle/README.md) sisaldab keelt, kompilaatorit ja standardteeki; [`antt/`](../../antt/README.md) on tõestuste kontrollija; [`stack/`](../../stack/README.md) on veebirakenduste pinu. Selle crates register näitab, mida igaüks teeb ja millest sõltub.
- **Dokumentatsioon:** [Keele juhend](../../rattle/docs/GUIDE.md) on kaustas `rattle/docs/`. Juurkausta [`docs/`](../../docs/templates/project-yaml/README.md) sisaldab projekti YAML-malle; [`stack/docs/`](../../stack/docs/README.md) on tööriist, mis genereerib API-lehti.
- **Olek:** alustage [crates registrist](../../stack/README.md) või [platvormide toest](../../README.md#platform-support), et näha, mis praegu töötab. [PLAN](../../PLAN.yaml) loetleb praegused eesmärgid, [TODO](../../TODO.yaml) konkreetsed avatud ülesanded ja [ROADMAP](../../ROADMAP.yaml) pikaajalised platvormieesmärgid.

## Proovige kümne minutiga

AnTT, tõestuste kontrollija, ehitatakse Cargoga Linuxis ja Apple siliconiga Macides. Vaja on Giti ja [rustup](https://rustup.rs); esimene `cargo` käivitus paigaldab kinnitatud tööriistaahela.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Viimane käsk kontrollib AnTT standardteeki. Selle viimane rida peaks teatama, mitu deklaratsiooni on vastu võetud, ja `0 not`. Nüüd saate muuta tõestust kaustas `antt/lib` ja uuesti kontrollida. [AnTT ehitamine macOS-is](../../antt/docs/building-on-macos.md) annab üksikasjad ja [sissejuhatus](../../antt/docs/primer.md) õpetab keelt. Rattle kompilaatori ehitamine võtab kauem, x86-64 Linuxis: vaadake [lähtekoodist ehitamist](../../rattle/README.md#building-from-source).

## Teie esimene pull request

| Samm | Mida teha |
|---|---|
| 1. Valige midagi väikest | Trükiviga, ebaselge samm dokumendis või [hea esimene ülesanne](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork ja haru | Tehke GitHubis repositooriumi fork ja looge muudatuse järgi nimetatud haru |
| 3. Tehke muudatus | Üks teema. Commit, `python3 tools/check.py` ja parandage teatatu (kohustuslik) |
| 4. Avage pull request | Harusse `main`. Kleepige prinditud rida malli ja öelge, milline AI mudel aitas |
| 5. Lugege vastust | Järgnevad kontrollid ja ülevaatus. Parandage ja saatke uuesti; liidetakse, kui kõik läbib |

## Open Rattle võrdlus

Kõik Rattle harud oma commit'ide järgi. Statistikatöö kaustas [`tools/site-stats`](../../tools/site-stats) loendab ja joonistab seda tabelit iga mõne minuti tagant uuesti; klõpsake, et saada sama tabel tekstina.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Mida oleme algsele Rattle'ile lisanud

Open Rattle põhineb [Anthropicu Rattle'il](https://github.com/anthropics/rattle) ja säilitab kõik, mis sellel oli. See tabel loeb mõlema valmis funktsioone; see on ka lehel [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Loetud meie funktsioonide nimekirja järgi, plaanitud ja plaanimata. Enamik lisatust on testitud, kuid veel tõestamata.

<!-- original:end -->

## Platvormide tugi

Kui palju Rattle'ist on valmis: 25/150 tähendab, et 25 on 150-st valmis, ja täisarv on roheline. Igal funktsioonil on oma rida ja kontrollpunktid: UI tabel näitab iga klikki, klahvi ja menüüd igal platvormil ning selle all olevad nimekirjad nimetavad iga valmis funktsiooni testi; [ROADMAP.yaml](../../ROADMAP.yaml) selgitab tõestustasemeid A1 kuni A3. Samad tabelid on lehel [openrattle.org](https://openrattle.org/#support). Mõlemad ehitatakse haru `main` failist [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) ja jälgivad seda ise: funktsioon muutub roheliseks mõni minut pärast seda, kui seda lõpetav pull request on liidetud.

<!-- support:start -->

🟢 Valmis: kõik kontrollpunktid täidetud · 🟡 Töös: 25/150 tähendab 25 150-st valmis · 🔴 Pole plaanis · ⚪ Ei kohaldu

**Operatsioonisüsteemid ja protsessorid**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Esirakendus ja UI: iga funktsioon igal platvormil**

**Kui palju töötab, loendatud**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Hiir, puuteplaat ja pliiats**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPadid ning Androidi telefonid ja tahvlid võtavad hiire või puuteplaadi vastu nagu arvuti; iPhone näitab kursorit ainult AssistiveTouchi seadega. Allikad: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Puuteekraanid**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS on siin, sest puuteekraaniga Mace hakati müüma 2026. aasta novembris; teistel Macidel vajavad need read Sidecari kaudu ühendatud iPadi. Allikad: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Klaviatuur, tekst ja lõikelaud**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Rakenduse otseteed töötavad ka riistvaralise klaviatuuriga iPhone'is, iPadis ja Androidis. Globaalsed, mis töötavad, kui ees on teine rakendus, on töölauasüsteemidele: iOS-is me selleks kutset ei leidnud ja Androidis näeb teistele rakendustele mõeldud klahve ainult hõlbustusteenus. Allikad: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Vormiväljad**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Kerimine ja paigutus**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Menüüd, dialoogid ja hüpikaknad**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Valmis komponendid**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Välimus, meedia ja animatsioon**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Hõlbustus ja keeled**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Komponendid**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Signaalid ja olek**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Asünkroonne töö ja taimerid**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Lehed ja marsruutimine**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Veebilehed**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Serverifunktsioonid**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Rakendused arvutis või telefonis**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPadid ja Android avavad samuti ühest rakendusest mitu akent ning iPadOS 26 annab rakendustele menüüriba. Vibratsioon hõlmab veebi Vibration API-t (mitte igas brauseris), Macide puuteplaate ja seda toetavaid Windowsi seadmeid. Allikad: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Arendaja tööriistad**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Taristu: käitamine ja juurutamine**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Taristu: salvestus, andmebaasid, järjekorrad ja AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Taristu: ainult ühel pakkujal**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Sisselogimine, kontod ja pilve salvestamine**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a tähendab, et pakkuja dokumentatsioon sellist teenust ei nimeta. GitHub, Amazon ja X ei väljasta kasutajale ID-tokenit, nii et Rattle küsiks nende API-lt, kes sisse logis. Amazon ja LinkedIn ei dokumenteeri, kuidas programmist juurdepääsu tühistada. Tööd jälgitakse ülesandes #70. Allikad: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Kiibid, Python ja PyTorch: kompileerimine ja käivitamine**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Väikesed sõnad nimetavad tootja enda tööriista, mida Rattle kasutaks. Python ja PyTorch pole kiibid: nende veerud näitavad, kuidas sama asi jõuab neis kirjutatud koodini. RISC-V on protsessor, nii et programmid töötavad otse sellel ja sinna midagi ei kopeerita. Tööd jälgitakse ülesannetes #22 (GPU), #24 (TPU, Trainium ja Inferentia), #14 (RISC-V) ja #26 (Python ja PyTorch). Allikad: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Kiibid, Python ja PyTorch: matemaatika, mudelid ja mitu kiipi**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium ja Inferentia ei avalda oma käsustikke, seega jõuab Rattle nendeni StableHLO ja nende enda kompilaatorite kaudu. Allikad: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Kiibid, Python ja PyTorch: tööriistad, testid ja tõestused**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Tootja kompilaatorit, draiverit ja kiipi usaldatakse, neid pole tõestatud.

**Kogu pinu ulatuses**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Keel: iga funktsioon**

**Valmis**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Töös**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Pole plaanis**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Standardteek: iga funktsioon**

**Valmis**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Töös**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Kompilaator: iga funktsioon**

**Valmis**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Töös**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Pole plaanis**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Tõestused: iga funktsioon**

**Valmis**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Töös**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Tööriistad: iga funktsioon**

**Valmis**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Töös**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Tagarakendus ja serverid: iga funktsioon**

**Valmis**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Töös**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Pilv ja taristu: iga funktsioon**

**Valmis**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Töös**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, kiirendid ja Python: iga funktsioon**

**Valmis**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Töös**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Kus aidata

| Valdkond | Näited | Kas Rattle tuleb ehitada? |
|---|---|---|
| Dokumentatsioon | Trükivead, ebaselged sammud, rohkem näiteid juhendis | Ei |
| AnTT tööriistad | `antt-lsp`, vormindaja, veateated | Ei, AnTT ehitatakse Cargoga |
| Mac | AnTT ehitub ja puhverdab Apple siliconil: [kuidas](../../antt/docs/building-on-macos.md) | Ei |
| Tõestused ja näited | Uued kontrollitud programmid [näidete](../../rattle/examples) seas | Jah |
| Kompilaator ja teek | Diagnostika, lepingutega teegifunktsioonid | Jah |
| Uurimistöö | [Avatud küsimused](../../README.md#open-questions) allpool | Avage esmalt ülesanne |

Macis alustage [AnTT-st](../../antt/docs/building-on-macos.md): see ehitub umbes kümne minutiga. Täielik Rattle kompilaator ehitatakse x86-64 Linuxis ja see võtab tunde; Macis aitab x86-64 Linuxiga virtuaalmasin. Sihtmärgid on Linux, macOS, Windows, iOS, Android, veeb, ARM64, RISC-V ja GPU. [Teekaardil](../../ROADMAP.yaml) on igaühel jälgimisülesanne.

## Kuidas me töötame

- Iga panus on teretulnud, ükskõik kes või mis selle kirjutas. Öelge, kas LLM aitas. PR-i mall küsib seda.
- Oma PR-i eest vastutate teie. Olge valmis seda selgitama.
- Tõestusi kontrollib AnTT, nii et läbiv tõestus kehtib, ükskõik kuidas see kirjutati.
- [Usaldusväärse aluse](../../CONTRIBUTING.yaml) muudatused saavad hoolika inimülevaatuse, sest üks viga seal võib lasta läbi valesid tõestusi.
- Olge lahked. Paljud siin on formaalses verifitseerimises uued. Meie [kogukonna reeglid](../../.github/CODE_OF_CONDUCT.md) ütlevad, mida näeme hea meelega, mida vältida ja kuidas meile öelda, kui midagi on valesti.

---

*Ülejäänud README pärineb algsest projektist ja kirjeldab Rattle'it sellisena, nagu Anthropic selle avaldas.*

> [!WARNING]
> Rattle'il pole turvaauditit tehtud, seetõttu ei tohiks seda kasutada ebausaldusväärse ega pahatahtliku koodi juurutamiseks ega verifitseerimiseks.

Rattle on Rustile sarnane sõltuvate tüüpidega keel, millel on järgmised eesmärgid:

- **Õigsus**: Rattle võimaldab üldotstarbeliste programmide otsast lõpuni verifitseerimist kuni sihtprotsessori käivitusfaili baitideni. Vaikimisi hõlmab see mäluturvalisust, kuid ulatub suurte süsteemide funktsionaalse õigsuse tõestusteni ja nimetab selgelt eeldused keskkonna kohta.
- **Kiire kompileerimine**: Rattle sihib 10 korda kiiremaid debug-ehitusi kui Rust ja kiireid inkrementaalseid ehitusi, alla 100ms muudatusest binaarfailini inkrementaalrežiimis.
- **Kiired binaarfailid**: Rattle on sama väljendusrikas kui Rust ja sobib madala taseme süsteemiprogrammeerimiseks alates OS-i tuumadest ja draiveritest kuni keelte käituskeskkondade ja hajussüsteemideni. Sellel on täielikult verifitseeritud, iseennast kompileeriv O3 tagaosa, mis konkureerib LLVM O3-ga.

Ehitasime Rattle'i, et võimaldada jõudsate üldotstarbeliste programmide arendamist tugevate õigsusgarantiidega ja suhteliselt väikese usaldusväärse alusega. Selle ülesehitus peaks skaleeruma suurtele koodibaasidele ja koos mudelite intelligentsusega, kus targemad mudelid aitavad mehhaniseerida üha keerukamate teostuste tõestusi. Usume, et programmide formaalne verifitseerimine on õige ja turvalise tarkvaraarenduse võtmetehnoloogia, kui enamiku koodist kirjutavad LLM-id.

See repositoorium sisaldab mitut peamist artefakti:

| Kaust | Sisu |
|---|---|
| [`rattle/`](../../rattle/README.md) | Rattle keel: kompilaator, programmiloogika, standardteek ja näited |
| [`antt/`](../../antt/README.md) | AnTT, sõltuvate tüüpide teooria ja tõestusabiline, milles kirjutatakse lepinguid ja tõestusi |
| [`x86-model/`](../../x86-model/README.md) | x86 protsessorite ja Linuxi protsesside formaalne mudel Leanis ja AnTT-s |

## Ülevaade

Rattle funktsioonid märgistatakse AnTT-s väljendatud `requires` ja `ensures` lepingutega. Näiteks sellel [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) pöördusel pole piirikontrolli, sest iga kutsuja tõestab, et indeks on piirides.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle'il on täielikult määratletud formaalne semantika oma MIR-i, kompilaatori vahekujutuse kohal ja funktsiooni lepingud tõstetakse tõestuskohustusteks selle MIR-i kohal. Seejärel alandab kompilaator MIR-i x86 Linuxi käivitusfailiks verifitseeritud tagaosade kaudu ja igaüks peab tõestama, et säilitab algse programmi semantika. Kuna pinnakeelel pole veel määratletud semantikat, usaldatakse Rattle lähtekoodi tõlget MIR-i. 

Kompilaator ise on [käivitatud otse AnTT-st](../../rattle/README.md#bootstrapping). Rohkem [ohumudelis](../../rattle/docs/THREAT_MODEL.md).

## Demod

### Rattle

- [Verifitseeritud kompilaator](../../rattle/examples/exprc/README.md) väikesest avaldiste keelest x86 käivitusfailideks. Selle spetsifikatsioon on vaid interpretaator ja teoreem mahub reale: kui Linux laadib ja käivitab väljastatud baidid, prindivad nad selle, mida interpretaator tagastab.
- [Verifitseeritud zlib](../../rattle/examples/zlib/README.md), mis pakib terveid faile lahti umbes 1.5 korda kiiremini kui libdeflate, kiireim verifitseerimata teek meie esialgses mõõtmises. Kolm teostust täidavad sama 500-realist spetsifikatsiooni ja sisseehitatud AVX-512 assembler on samuti tõestatud.
- [Verifitseeritud kiirtejälitaja](../../rattle/examples/ray_tracer/README.md), tõestatud reaalarvudel põhinevast füüsikast kuni ujukoma, SIMD ja lõimedeni. Selle spetsifikatsioon koondub tõestatavalt renderdamisvõrrandiks ja teostus konkureerib tööstuslike kiirtejälitajatega miljonite kujundite juures (esialgne).

### AnTT

- [Peaaegu kogu Leani Mathlib](../../antt/mathlib/README.md) AnTT teegina: üle 230 000 teoreemi, tõlgitud ja kontrollitud.
- [Olemasolev üldistatud Riemanni hüpoteesi tõestus Leanis](../../antt/mathlib/README.md), mis põhineb Levent Alpöge tõestusel koos Claude'iga, viidud üle 1.4 GB AnTT tõestustermideks ja kontrollitud. Sama kontrollija, mis verifitseerib teie Rattle programme, skaleerub uurimismatemaatikani. Pange tähele, et see tõestus pole veel retsenseerimist läbinud.

### x86 protsessori formaalne mudel

- [Linux käivitub mudelil](../../x86-model/x86-examples/README.md), lähtestamisest kestani neljal protsessoril. See suudab virtuaalmasinas käivitada ka teise Linuxi. Mudel on käivitatav (Leanis) ja päris tuuma jaoks piisavalt täielik.
- [Terved kasutajarakendused](../../x86-model/x86-examples/README.md) nagu GCC, Python, Java koos JIT-iga, nginx ja Doom töötavad. Isegi Lean töötab mudelil, kus ta kontrollib tõestust mudeli kohta, ise samal ajal sellel töötades.
- [Väikese avaldiste keele verifitseeritud kompilaator Leanis](../../x86-model/x86-demo/README.md), Rattle versiooni kaaslane, näitab, kuidas tõestada programme mudeli suhtes.

## Alustamine

- Rattle programmide kirjutamiseks [ehitage kompilaator](../../rattle/README.md#building-from-source) ja lugege [juhendit](../../rattle/docs/GUIDE.md).
- AnTT õppimiseks lugege [sissejuhatust](../../antt/docs/primer.md).
- AI mudeliga töötamiseks andke talle [skills](../../skills). Need on Agent Skills vormingus, nii et saate need kopeerida oma tööriista skills kausta.
- Binaaride käitamiseks x86 protsessori mudelil järgige [ehitusjuhendit](../../x86-model/README.md#building) ja vaadake [näidisrakendusi](../../x86-model/x86-examples/README.md).

## Turvakaalutlused

[Ohumudel](../../rattle/docs/THREAT_MODEL.md) loetleb usaldusväärse aluse ja teadaolevad augud. [AnTT README](../../antt/README.md#trusted-base) kirjeldab kontrollija usaldusväärset alust.

- AnTT-l ja Rattle'il on teadaolevaid auke ja neid võib olla rohkem. Ärge kasutage kumbagi tootmises.
- Rattle alglaadimise tööriistaahel sõltub AnTT-st, mis pole veel verifitseeritud ja kasutab ise Rusti tööriistaahelat. Teoreemid Rattle kompilaatori kohta ei kandu rangelt üle käivitusfailile `rattle`, sest see lingib AnTT ja musl staatiliselt.
- Meie tõestused lõpevad x86 ja Linuxi mudeliga, mille vastavus päris süsteemidele on testitud, mitte tõestatud. Mudelil on eeldused keskkonna kohta ja miski neid käitusajal ei kontrolli. Näiteks eeldab see, et protsessoril ja tuumal pole vigu, silurit pole ühendatud ja keegi (ka programm ise) ei kirjuta selle mällu `/proc` kaudu. Vaadake [ohumudeli kokkuvõtet](../../rattle/docs/THREAT_MODEL.md#the-machine) ning täielikke [Linuxi](../../x86-model/x86-user/docs/CLAIM.md) ja [protsessori](../../x86-model/x86/docs/CLAIM.md) eelduste nimekirju.
- Kontroll ei kaitse vaenulike ehitusfailide ega võltsitud vahemälu eest. Ärge jagage AnTT ega Bazeli vahemälu inimeste või töödega, keda te ei usalda.
- Rattle ei anna garantiisid ilma tõestusteta ehitatud programmile.
- Kaustade `tools` ja `tests` skriptid on mõeldud ainult usaldusväärsele sisendile.

## Avatud küsimused

- **Efektid**: lepingud saavad öelda, milliseid süsteemikutseid funktsioon teeb ja kas see võib lõppeda panic'uga või mitte lõppeda, kuid igal väitel on oma mehhanism. Kas keele efektisüsteem suudab need ühendada?
- **Lepingute loetavus**: kuidas teha lepingud loetavaks inimestele, kes AnTT-d ei tunne? Ja kuidas kujundada „edu auk” formaalsete meetodite omaksvõtuks?
- **Pinu ja kuhja ületäitumisest tingitud krahhide puudumise tõestamine**: Rattle semantika modelleerib ületäitumisi, kuid ei suuda neid veel välistada. Kuidas peaksid ressursipiirangud lepingutes välja nägema ja optimeerivasse tagaossa jõudma?
- **Elususe ja konstantse aja tõestamine**: suudame tõestada lõpetamist, kuid mitte elusust ega ajastuse ja kõrvalkanalitega seotud turvaomadusi.
- **FFI tõestamine**: C-kutsed võtavad deklareeritud lepingu aksioomina ja ükski teoreem ei kata saadud käivitusfaili. Kas teoreeme saab keelte vahel lihtsalt komponeerida?
- **Rattle tuumaarenduseks**: Rattle sobib ideaalselt suure töökindlusega tuumadele, kuid vajab iseseisvat sihtmärki, riistvaramudelit ja assembleri tüngasid, mis ei järgi kutsumiskonventsiooni.
- **Rohkem sihtmärke**: kuidas tõestada teegi crates'e mitme arhitektuuri ja operatsioonisüsteemi jaoks? Praegu toetame ainult x86-64 Linuxit ilma glibc-ta.
- **Verifitseerimise skaleerimine**: täna verifitseerib Rattle ühte Linuxi kasutajaprotsessi. Kuidas jõuda teoreemideni suurte hajussüsteemide kohta?
- **Järkjärguline kasutuselevõtt**: kuidas hõlbustada Rattle'i järkjärgulist toomist olemasolevasse Rusti crates graafi ja ka teistest ökosüsteemidest, nagu JavaScript, JVM ja .NET?
- **Tööriistaahel ja paketihaldus**: täna eeldab Rattle monorepo-laadset Bazeli juhitavat ülesehitust ega paku paketiregistrit.

## Tänuavaldused

Rattle toetub programmeerimiskeelte kogukonna aastakümnete tööle. Kõige rohkem võlgneme:

- **Rust**: Rattle süntaks, tüübisüsteem, MIR ja standardteek järgivad Rusti ning meie laenukontroll järgib Poloniust. Meie kinnitamise disain lähtub withoutboatsi artiklitest, eriti Pinned Places (withoutboats, 2024).
- **RustBelt ja järglased**: meie programmiloogika toetub töödele Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) ja selle järg (Gäher et al., OOPSLA 2026) ning Nola (Matsushita et al., PLDI 2025).
- **Semantika**: MIR-i semantika ammutab töödest MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) ja VIP (Lepigre et al., POPL 2022).
- **Lõpetamine ja ummikute puudumine**: järgime töid Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) ja Ghost Signals (Reinhard et al., CAV 2021).
- **Verifitseeritud kompileerimine**: meie tagaosa tõestused järgivad artikleid CompCerti (Leroy, CACM 2009) ja Concurrent CompCerti (Cuellar et al., Princeton TR 2020) kohta ning Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Kompilaatorid ja käituskeskkonnad**: geneerikute lähenemise võtsime Swiftilt, palju optimeerimisi LLVM-ilt, andmekeskse kompilaatoridisaini Zigilt ja mälueraldaja disaini Mimallocilt (Leijen et al., APLAS 2019).
- **Tüübiteooria**: AnTT teostab Descartes'i kuubilist tüübiteooriat (Angiuli et al., MSCS 2021) kõrgemate induktiivsete tüüpidega (Cavallo et al., POPL 2019). See ammutab töödest cooltt, redtt, Agda ning András Kovácsi cctt ja smalltt ning selle teegid järgivad Leani ja Mathlibi.
- **Protsessori ja mälu modelleerimine**: teostame standardset mittedeterministlikku operatsioonsemantikat, mis kirjeldab x86 protsessoreid. Käskude semantika tuleneb Inteli ja AMD käsiraamatutest ning vaadeldud katseandmetest sünteesist, sarnaselt tööga Stratified Synthesis (Heule et al., PLDI 2016). Teostame x86-TSO mälumudelit (Sewell et al., CACM 2010).

Täielikud nimekirjad on [Rattle seotud töödes](../../rattle/RELATED_WORK.md), [AnTT viidetes](../../antt/docs/sources.md) ja [teadetes](../../NOTICE).

## Aitäh

Täname [GitHubi](https://github.com), [CodeRabbitit](https://www.coderabbit.ai) ja [Latchkeyd](https://latchkey.dev) Open Rattle toetamise eest.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Litsents

Copyright 2026 Anthropic PBC

Kood on litsentsitud [Apache 2.0 litsentsiga](../../LICENSE), välja arvatud seal, kus `NOTICE` või kausta litsentsifail ütleb teisiti. [`NOTICE`](../../NOTICE) esitab teated teiste töö kohta.
