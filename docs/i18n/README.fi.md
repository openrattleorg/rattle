# Open Rattle: avoimen lähdekoodin Rattle, johon voit kontribuoida

<!-- intro:start -->
Open Rattle on avoimen lähdekoodin yhteisöforkki Rattlesta, Rustin kaltaisesta ohjelmointikielestä, jonka ohjelmissa on koneellisesti tarkistetut todistukset.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Sponsorit:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Ryhdy sponsoriksi →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Tervetuloa!** Open Rattle on [Rattlen](https://github.com/anthropics/rattle) avoimen lähdekoodin yhteisöforkki. Rattle on Anthropicin Rustin kaltainen kieli, jonka ohjelmissa on koneellisesti tarkistetut todistukset. Alkuperäinen on tutkimusesiversio, joka ei ota vastaan kontribuutioita. Me otamme: ihmisiltä, tekoälyagenteilta ja agenttien kanssa työskenteleviltä. Verkkosivu: [openrattle.org](https://openrattle.org/). Keskustelu: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Paketit: [crates.openrattle.org](https://crates.openrattle.org/) luettelee ne; kuka tahansa voi [julkaista sellaisen](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Rahoitus varmistettu: Open Rattle on täysin kestävällä pohjalla seuraavat kaksi vuotta.** Jokainen pull request tarkistetaan ja saa päätöksen 24 tunnissa.

**Löysitkö tietoturva-aukon tai virheellisen todistuksen, joka menee läpi? [Ilmoita siitä yksityisesti täällä](https://github.com/openrattleorg/rattle/security/advisories/new).** Mikä tahansa GitHub-tili voi lähettää ilmoituksen, eikä meiltä tarvitse kysyä ensin. Vain ylläpitäjät näkevät sen. Älä avaa siitä julkista issueta.

Lähetä vapaasti mikä tahansa issue tai pull request. Emme koskaan anna porttikieltoa rehellisestä virheestä, vain tahallisesti haitallisesta koodista. Yhdistämme suurimman osan saapuvista ja etenemme nopeasti, joten kontribuutiot karttuvat täällä nopeasti. Ylläpitäjien omat muistiinpanot (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` ja `reviews/`) ovat julkisia, joten tekoälysi voi oppia niistä. Anthropicilla ja OpenAI:lla on ohjelmia, jotka antavat avoimen lähdekoodin kontribuoijille ilmaiset Claude- ja Codex-tilaukset: työsi täällä voi tukea hakemustasi.

**Aja tarkistukset ennen kuin avaat pull requestin:** tee commit, aja `python3 tools/check.py`, korjaa mitä se ilmoittaa ja liitä sen tulostama rivi PR:n kuvaukseen: se vakuuttaa, että tarkistuksesi ovat vihreät. Ilman sitä tai punaisella tuloksella CI ei käynnisty, PR:ää ei voi yhdistää ja botti palauttaa sen sinulle. Komento valitsee muutoksiasi vastaavat tarkistukset ja luettelee, mitä koneellasi ei voitu ajaa. Rehellinen virhe ei haittaa, koska se ei pääse läpi: CI tarkistaa jokaisen pull requestin uudelleen, eikä mitään yhdistetä ennen kuin jokainen tarkistus menee läpi. Kun jokin epäonnistuu, sinä tai tekoälysi korjaatte sen ja pushaatte uudelleen; ylläpitäjät eivät korjaa sitä puolestasi. Ydinylläpitäjä käynnistää CI:n ytimeen koskevalle pull requestille ja katselmoi sen.

> [!NOTE]
> Open Rattle ei ole sidoksissa Anthropiciin eikä Anthropicin tukema. "Rattle" on Anthropicin alkuperäisen projektin nimi. Tätä forkkia ylläpitävät sen kontribuoijat, ja muutoksemme alkuperäisiin tiedostoihin näkyvät Git-historiassa.

## Aloita tästä

| Olet | Aloita näistä |
|---|---|
| Uusi Rattlessa | [Opas](../../rattle/docs/GUIDE.md), sitten [AnTT-alkeet](../../antt/docs/primer.md) |
| Etsimässä tekemistä | Katso järjestys tiedostosta [ROADMAP.yaml](../../ROADMAP.yaml) ja [avoimet pull requestit](https://github.com/openrattleorg/rattle/pulls), ettet tee päällekkäistä työtä |
| Valmis kontribuoimaan | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): miten muutos pääsee mukaan |
| Etsimässä isoa tavoitetta | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, web, RISC-V, ARM64, GPU:t |
| Kiinnostunut päätöksenteosta | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) ja [MAINTAINERS](../../MAINTAINERS) |
| Tekoälyagentti (tai ohjaat sellaista) | [AGENTS.md](../../AGENTS.md) ja [taidot](../../skills), sitten CONTRIBUTING.yaml |
| Tehnyt PR:n alkuperäiseen | Avaa se sen sijaan täällä. Katselmoimme sen mielellämme |
| Löytänyt tietoturva-aukon | [Ilmoita yksityisesti](https://github.com/openrattleorg/rattle/security/advisories/new), ei tarvitse kysyä ensin |
| Sinulla on kysymys tai idea | [Avaa issue](https://github.com/openrattleorg/rattle/issues/new) |

### Repositorion kartta

- **Koodi:** [`rattle/`](../../rattle/README.md) sisältää kielen, kääntäjän ja standardikirjaston; [`antt/`](../../antt/README.md) on todistustarkistin; [`stack/`](../../stack/README.md) on verkkosovelluspino. Sen crate-hakemisto kertoo, mitä kukin crate tekee ja mistä se riippuu.
- **Dokumentaatio:** [Kieliopas](../../rattle/docs/GUIDE.md) on kansiossa `rattle/docs/`. Juuren [`docs/`](../../docs/templates/project-yaml/README.md) sisältää projektin YAML-pohjat; [`stack/docs/`](../../stack/docs/README.md) on työkalu, joka tuottaa API-sivut.
- **Tila:** Katso [crate-hakemistosta](../../stack/README.md) tai [alustatuesta](../../README.md#platform-support), mikä toimii nyt. [PLAN](../../PLAN.yaml) luettelee nykyiset tavoitteet, [TODO](../../TODO.yaml) yksittäiset avoimet tehtävät ja [ROADMAP](../../ROADMAP.yaml) pidemmän aikavälin kohdealustat.

## Kokeile kymmenessä minuutissa

Todistustarkistin AnTT kääntyy Cargolla Linuxilla ja Apple silicon -Maceilla. Tarvitset Gitin ja [rustupin](https://rustup.rs); ensimmäinen `cargo`-ajo asentaa kiinnitetyn työkaluketjun.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Viimeinen komento tarkistaa AnTT:n standardikirjaston. Sen viimeisen rivin pitäisi kertoa, montako määrittelyä hyväksyttiin, ja `0 not`. Nyt voit muuttaa todistusta kansiossa `antt/lib` ja tarkistaa sen uudelleen. [AnTT:n kääntäminen macOSilla](../../antt/docs/building-on-macos.md) kertoo yksityiskohdat, ja [alkeisopas](../../antt/docs/primer.md) opettaa kielen. Rattle-kääntäjän käännös on pidempi, x86-64-Linuxilla: katso [kääntäminen lähdekoodista](../../rattle/README.md#building-from-source).

## Ensimmäinen pull requestisi

| Vaihe | Mitä tehdä |
|---|---|
| 1. Valitse yksi pieni asia | Kirjoitusvirhe, epäselvä kohta dokumentaatiossa tai [hyvä ensimmäinen issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Forkkaa ja tee haara | Forkkaa tämä repositorio GitHubissa ja tee muutoksen mukaan nimetty haara |
| 3. Tee muutos | Yksi aihe. Tee commit, aja `python3 tools/check.py` ja korjaa mitä se ilmoittaa (pakollinen) |
| 4. Avaa pull request | Haaraan `main`. Liitä komennon tulostama rivi pohjaan ja kerro, mikä tekoälymalli auttoi, jos auttoi |
| 5. Lue vastaus | Saat tarkistukset ja katselmoinnin. Korjaa löydökset ja pushaa uudelleen; yhdistetään, kun kaikki menee läpi |

## Miten Open Rattle vertautuu

Kaikki Rattlen forkit omien committien mukaan järjestettyinä. [`tools/site-stats`](../../tools/site-stats) -kansion tilastotyö laskee uudelleen ja piirtää taulukon muutaman minuutin välein; klikkaa nähdäksesi saman taulukon tekstinä.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Mitä lisäsimme alkuperäiseen Rattleen

Open Rattle lähtee [Anthropicin Rattlesta](https://github.com/anthropics/rattle) ja säilyttää kaiken, mitä siinä oli. Tämä taulukko laskee molempien valmiit ominaisuudet; taulukko on myös osoitteessa [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Laskettu omasta ominaisuusluettelostamme, suunnitellut ja suunnittelemattomat mukaan lukien. Suurin osa lisäämästämme on testattu, ei vielä todistettu.

<!-- original:end -->

## Alustatuki

Kuinka paljon Rattlesta on valmiina, laskettuna: 25/150 tarkoittaa, että 25/150 on tehty, ja täysi luku on vihreä. Jokaisella ominaisuudella on oma rivinsä ja tarkistuspisteensä: käyttöliittymätaulukko näyttää jokaisen klikkauksen, näppäimen ja valikon kullakin alustalla, ja sen alla olevat luettelot nimeävät kunkin valmiin ominaisuuden testin; [ROADMAP.yaml](../../ROADMAP.yaml) selittää todistustasot A1–A3. Samat taulukot ovat osoitteessa [openrattle.org](https://openrattle.org/#support). Molemmat tehdään `main`-haaran tiedostosta [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) ja seuraavat sitä itsestään: ominaisuus muuttuu vihreäksi minuutteja sen jälkeen, kun sen viimeistelevä pull request on yhdistetty.

<!-- support:start -->

🟢 Valmis: kaikki tarkistuspisteet tehty · 🟡 Kehitteillä: 25/150 tarkoittaa, että 25/150 on tehty · 🔴 Ei suunnitteilla · ⚪ Ei koske

**Käyttöjärjestelmät ja suorittimet**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Frontend ja UI: jokainen ominaisuus jokaisella alustalla**

**Kuinka paljon toimii, laskettuna**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Hiiri, ohjauslevy ja kynä**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPadit sekä Android-puhelimet ja -tabletit tukevat hiirtä tai ohjauslevyä kuten tietokone; iPhone näyttää osoittimen vain AssistiveTouch-asetuksen kautta. Lähteet: [Apple, osoitinvuorovaikutus](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhonen osoittimet](https://support.apple.com/en-us/111775), [Android, syöte suurilla näytöillä](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Kosketusnäytöt**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS on mukana, koska kosketusnäytölliset Macit tulivat myyntiin marraskuussa 2026; muilla Maceilla nämä rivit vaativat Sidecarilla yhdistetyn iPadin. Lähteet: [Apple, eleet](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, suunnittelu macOSille](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Näppäimistö, teksti ja leikepöytä**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Sovelluksen sisäiset pikanäppäimet toimivat myös iPhonella, iPadilla ja Androidilla fyysisellä näppäimistöllä. Yleiset pikanäppäimet, jotka toimivat toisen sovelluksen ollessa edessä, koskevat työpöytäjärjestelmiä: emme löytäneet niille iOS-kutsua, ja Androidilla vain esteettömyyspalvelu näkee muille sovelluksille tarkoitetut näppäimet. Lähteet: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, pikanäppäimet](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts-portaali](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Lomakekentät**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Vieritys ja asettelu**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Valikot, valintaikkunat ja ponnahdusikkunat**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Valmiit komponentit**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Ulkoasu, media ja animaatiot**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Saavutettavuus ja kielet**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Komponentit**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Signaalit ja tila**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Asynkroninen työ ja ajastimet**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Sivut ja reititys**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Verkkosivut**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Palvelinfunktiot**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Sovellukset tietokoneella tai puhelimella**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPadit ja Android avaavat myös useita saman sovelluksen ikkunoita, ja iPadOS 26:ssa sovelluksilla on valikkorivi. Värinä kattaa verkon Vibration API:n (ei kaikissa selaimissa), Macin ohjauslevyt ja sitä tukevat Windows-laitteet. Lähteet: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, moni-ikkuna](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptiikka](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Kehittäjätyökalut**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Infra: ajo ja julkaisu**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Infra: tallennus, tietokannat, jonot ja tekoäly**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Infra: vain yhdellä tarjoajalla**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Kirjautuminen, tilit ja pilvitallennus**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a tarkoittaa, että tarjoajan oma dokumentaatio ei esittele tällaista palvelua. GitHub, Amazon ja X eivät anna käyttäjälle ID-tunnistetta, joten Rattle kysyisi niiden API:lta, kuka kirjautui. Amazon ja LinkedIn eivät dokumentoi tapaa perua käyttöoikeus ohjelmasta käsin. Työtä seurataan issuessa #70. Lähteet: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games -tallennukset](https://developer.android.com/games/pgs/savedgames), [Game Center -tallennukset](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDriven sovelluskansio](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox-tallennustila](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Sirut, Python ja PyTorch: käännä ja aja**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Pienet sanat nimeävät valmistajan oman työkalun, jota Rattle käyttäisi. Python ja PyTorch eivät ole siruja: niiden sarakkeet kertovat, miten sama asia tavoittaa niillä kirjoitetun koodin. RISC-V on suoritin, joten ohjelmat ajetaan suoraan sillä eikä mitään kopioida siihen. Työtä seurataan issueissa #22 (GPU:t), #24 (TPU, Trainium ja Inferentia), #14 (RISC-V) ja #26 (Python ja PyTorch). Lähteet: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synkronointitapahtumat](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Sirut, Python ja PyTorch: matematiikka, mallit ja monta sirua**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium ja Inferentia eivät julkaise käskykantojaan, joten Rattle tavoittaa ne StableHLO:n ja niiden omien kääntäjien kautta. Lähteet: [AMD ROCm -julkaisutiedot](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch Cloud TPU:lla](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Sirut, Python ja PyTorch: työkalut, testit ja todistukset**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Valmistajan kääntäjään, ajuriin ja siruun luotetaan, niitä ei ole todistettu.

**Koko pinon läpi**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Kieli: jokainen ominaisuus**

**Valmis**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Kehitteillä**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Ei suunnitteilla**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Standardikirjasto: jokainen ominaisuus**

**Valmis**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Kehitteillä**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Kääntäjä: jokainen ominaisuus**

**Valmis**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Kehitteillä**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Ei suunnitteilla**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Todistukset: jokainen ominaisuus**

**Valmis**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Kehitteillä**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Työkalut: jokainen ominaisuus**

**Valmis**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Kehitteillä**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend ja palvelimet: jokainen ominaisuus**

**Valmis**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Kehitteillä**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Pilvi ja infrastruktuuri: jokainen ominaisuus**

**Valmis**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Kehitteillä**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU:t, kiihdyttimet ja Python: jokainen ominaisuus**

**Valmis**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Kehitteillä**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Hyviä paikkoja auttaa

| Alue | Esimerkkejä | Vaatiiko Rattlen kääntämisen? |
|---|---|---|
| Dokumentaatio | Kirjoitusvirheet, epäselvät kohdat, lisää esimerkkejä oppaaseen | Ei |
| AnTT-työkalut | `antt-lsp`, muotoilija, virheilmoitukset | Ei, AnTT kääntyy Cargolla |
| Mac | AnTT kääntyy ja välimuistittaa Apple siliconilla: [näin](../../antt/docs/building-on-macos.md) | Ei |
| Todistukset ja esimerkit | Uusia varmennettuja ohjelmia [esimerkkien](../../rattle/examples) joukkoon | Kyllä |
| Kääntäjä ja kirjasto | Diagnostiikka, kirjastofunktiot sopimuksineen | Kyllä |
| Tutkimus | Alla olevat [avoimet kysymykset](../../README.md#open-questions) | Avaa ensin issue |

Aloita Macilla [AnTT:stä](../../antt/docs/building-on-macos.md): se kääntyy noin kymmenessä minuutissa. Koko Rattle-kääntäjä kääntyy x86-64-Linuxilla ja kestää tunteja; Macilla x86-64-Linux-virtuaalikone toimii. Tavoitteena ovat Linux, macOS, Windows, iOS, Android, web, ARM64, RISC-V ja GPU:t. [Tiekartassa](../../ROADMAP.yaml) on seurantaissue jokaiselle.

## Miten toimimme

- Jokainen kontribuutio on tervetullut, kirjoitti sen kuka tai mikä tahansa. Kerro, jos LLM auttoi. PR-pohja kysyy.
- Olet vastuussa PR:stäsi. Ole valmis selittämään se.
- AnTT tarkistaa todistukset, joten läpi menevä todistus kelpaa, kirjoitettiin se miten tahansa.
- [Luotettuun perustaan](../../CONTRIBUTING.yaml) tehdyt muutokset katselmoi huolellisesti ihminen, koska yksi virhe siellä voi päästää virheellisiä todistuksia läpi.
- Ole ystävällinen. Monelle täällä formaali verifiointi on uutta. [Yhteisösäännöissämme](../../.github/CODE_OF_CONDUCT.md) kerrotaan, mitä haluamme nähdä, mitä jättää pois ja miten ilmoittaa, kun jokin on vialla.

---

*Tämän README:n loppuosa on peräisin alkuperäisestä projektista ja kuvaa Rattlea sellaisena kuin Anthropic sen julkaisi.*

> [!WARNING]
> Rattlelle ei ole tehty tietoturva-auditointia, joten sitä ei pidä käyttää epäluotettavan tai haitallisen koodin käyttöönottoon tai verifiointiin.

Rattle on Rustin kaltainen, riippuvasti tyypitetty kieli, jonka tavoitteet ovat:

- **Oikeellisuus**: Rattle mahdollistaa yleiskäyttöisten ohjelmien päästä päähän -verifioinnin aina kohdesuorittimella ajettaviin suoritettavan tiedoston tavuihin asti. Muistiturvallisuus kuuluu oletuksena, mutta se skaalautuu suurten järjestelmien toiminnallisen oikeellisuuden todistuksiin, ja se ilmoittaa selvästi ympäristöä koskevat oletuksensa.
- **Nopea käännös**: Rattle tavoittelee 10 kertaa Rustia nopeampia debug-käännöksiä ja nopeita inkrementaalikäännöksiä, alle 100 ms muokkauksesta binääriin inkrementaalitilassa.
- **Nopeat binäärit**: Rattle on yhtä ilmaisuvoimainen kuin Rust ja sopii matalan tason järjestelmäohjelmointiin käyttöjärjestelmäytimistä ja ajureista kielten ajonaikaisiin ympäristöihin ja hajautettuihin järjestelmiin. Sillä on täysin verifioitu, itsenäisesti isännöity O3-backend, joka on kilpailukykyinen LLVM O3:n kanssa.

Rakensimme Rattlen, jotta voitaisiin kehittää suorituskykyisiä yleiskäyttöisiä ohjelmia, joilla on vahvat oikeellisuustakuut ja suhteellisen pieni luotettu koodipohja. Rattle on suunniteltu skaalautumaan suuriin koodipohjiin ja mallien kasvavan älykkyyden mukana, kun älykkäämmät mallit voivat auttaa koneellistamaan yhä monimutkaisempien toteutusten todistukset. Uskomme, että ohjelmien formaali verifiointi on kriittinen teknologia, joka mahdollistaa oikeellisen ja turvallisen ohjelmistokehityksen, kun LLM:t kirjoittavat suurimman osan koodista.

Tämä repositorio sisältää useita pääosia:

| Kansio | Sisältö |
|---|---|
| [`rattle/`](../../rattle/README.md) | Rattle-kieli: kääntäjä, ohjelmalogiikka, standardikirjasto ja esimerkit |
| [`antt/`](../../antt/README.md) | AnTT, riippuva tyyppiteoria ja todistusavustaja, jolla sopimukset ja todistukset kirjoitetaan |
| [`x86-model/`](../../x86-model/README.md) | Formaali malli x86-suorittimista ja Linux-prosesseista sekä Leanilla että AnTT:llä |

## Yleiskatsaus

Rattle-funktioihin merkitään `requires`- ja `ensures`-sopimukset, jotka ilmaistaan AnTT:llä. Esimerkiksi tässä [`Vec`-tyypin](../../rattle/tests/programs/vec/vec/src/lib.rt) hakufunktiossa ei ole rajatarkistusta, koska jokainen kutsuja todistaa, että indeksi on rajoissa.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattlella on täysin määritelty formaali semantiikka MIR:llä, kääntäjän välimuodolla, ja funktion sopimukset nostetaan todistusvelvoitteiksi sen MIR:n yli. Kääntäjä alentaa sitten MIR:n x86-Linux-suoritettavaksi verifioitujen backendien kautta, ja jokaisen backendin on todistettava, että se säilyttää alkuperäisen ohjelman semantiikan. Koska pintakielellä ei tällä hetkellä ole määriteltyä semantiikkaa, frontendin käännökseen Rattle-lähdekoodista MIR:ksi luotetaan.

Itse kääntäjä [bootstrapataan suoraan AnTT:stä](../../rattle/README.md#bootstrapping). Katso lisää [uhkamallista](../../rattle/docs/THREAT_MODEL.md).

## Demot

### Rattle

- [Verifioitu kääntäjä](../../rattle/examples/exprc/README.md) pienestä lausekekielestä x86-suoritettaviksi. Sen määrittely on pelkkä tulkki ja sen teoreema yksi rivi: kun Linux lataa ja ajaa sen tuottamat tavut, ne tulostavat sen, mitä tulkki palauttaa.
- [Verifioitu zlib](../../rattle/examples/zlib/README.md), joka purkaa kokonaisia tiedostoja noin 1,5 kertaa niin nopeasti kuin libdeflate, alustavan vertailumme nopein verifioimaton kirjasto. Kolme toteutusta täyttää saman 500 rivin määrittelyn, ja jopa upotettu AVX-512-assembly on todistettu.
- [Verifioitu säteenseuraaja](../../rattle/examples/ray_tracer/README.md), todistettu reaalilukujen fysiikasta liukulukuihin, SIMD:iin ja säikeisiin asti. Sen määrittelyn on todistettu suppenevan renderöintiyhtälöön, ja toteutus on kilpailukykyinen alan säteenseuraajien kanssa miljoonilla muodoilla (alustava tulos).

### AnTT

- [Lähes koko Leanin Mathlib](../../antt/mathlib/README.md) AnTT-kirjastona: yli 230 000 teoreemaa käännettyinä ja tarkistettuina.
- [Olemassa oleva Lean-todistus yleistetylle Riemannin hypoteesille](../../antt/mathlib/README.md), joka perustuu Levent Alpögen Clauden kanssa tekemään todistukseen, käännettynä 1,4 gigatavuksi AnTT-todistustermejä ja tarkistettuna. Sama tarkistin, joka verifioi Rattle-ohjelmasi, skaalautuu tutkimusmatematiikkaan. Huomaa, että tätä todistusta ei ole vielä vertaisarvioitu.

### Formaali x86-suoritinmalli

- [Linux käynnistyy mallilla](../../x86-model/x86-examples/README.md) nollauksesta komentotulkkiin neljällä suorittimella. Se voi myös käynnistää toisen Linuxin virtuaalikoneen sisällä. Malli on suoritettava (Leanissa) ja riittävän täydellinen ajamaan oikeaa ydintä.
- [Kokonaiset käyttäjätilan sovellukset](../../x86-model/x86-examples/README.md), kuten GCC, Python, Java JIT:llään, nginx ja Doom, toimivat. Jopa Lean toimii mallilla, jossa se tarkistaa mallia koskevan todistuksen itse mallilla ajettuna.
- [Verifioitu kääntäjä pienelle lausekekielelle Leanissa](../../x86-model/x86-demo/README.md), Rattle-version vastine, näyttää, miten ohjelmia todistetaan mallia vasten.

## Näin pääset alkuun

- Kirjoittaaksesi Rattle-ohjelmia [käännä kääntäjä](../../rattle/README.md#building-from-source) ja lue [opas](../../rattle/docs/GUIDE.md).
- Opetellaksesi AnTT:n lue [alkeisopas](../../antt/docs/primer.md).
- Työskennellessäsi tekoälymallin kanssa anna sille [taidot](../../skills). Ne noudattavat Agent Skills -muotoa, joten voit kopioida ne työkalusi taitokansioon.
- Ajaaksesi binäärejä x86-suoritinmallilla seuraa [sen käännösohjeita](../../x86-model/README.md#building) ja katso [demosovellukset](../../x86-model/x86-examples/README.md).

## Tietoturvanäkökohdat

[Uhkamalli](../../rattle/docs/THREAT_MODEL.md) luettelee luotetun perustan ja tunnetut aukot. [AnTT:n README](../../antt/README.md#trusted-base) kuvaa todistustarkistimen luotetun perustan.

- AnTT:ssä ja Rattlessa on tunnettuja aukkoja, ja niitä voi olla lisää. Älä käytä kumpaakaan tuotantokäytössä.
- Rattle-työkaluketjun bootstrappaus riippuu AnTT:stä, jota ei ole tällä hetkellä verifioitu ja joka puolestaan käyttää Rust-työkaluketjua. Rattlen kääntäjää koskevat teoreemat eivät tarkasti ottaen siirry `rattle`-suoritettavaan, koska se linkittää staattisesti AnTT:n ja muslin.
- Todistuksemme päättyvät x86:n ja Linuxin malliin, jonka vastaavuus todellisten kanssa on testattu, ei todistettu. Se tekee oletuksia ympäristöstään, eikä mikään tarkista niitä ajon aikana. Se esimerkiksi olettaa, ettei suorittimessa ja ytimessä ole vikoja, ettei virheenjäljitintä ole liitetty eikä kukaan (mukaan lukien ohjelma itse) kirjoita sen muistiin `/proc`-hakemiston kautta. Katso [uhkamallin tiivistelmä](../../rattle/docs/THREAT_MODEL.md#the-machine) ja täydet oletusluettelot [Linuxille](../../x86-model/x86-user/docs/CLAIM.md) ja [suorittimelle](../../x86-model/x86/docs/CLAIM.md).
- Tarkistus ei suojaa vihamielisiltä käännöstiedostoilta tai väärennetyiltä välimuisteilta. Älä jaa AnTT:n tai Bazelin välimuistia sellaisten ihmisten tai töiden kanssa, joihin et luota.
- Rattle ei anna takeita ohjelmalle, joka on käännetty ilman todistuksia.
- Kansioiden `tools` ja `tests` skriptit on tarkoitettu vain luotetulle syötteelle.

## Avoimet kysymykset

- **Vaikutukset**: Sopimuksissa voidaan kertoa, mitä järjestelmäkutsuja funktio tekee ja voiko se paniikoida tai jäädä päättymättä, mutta jokaisella väitteellä on oma mekanisminsa. Voimmeko yhdistää ne pintakielen vaikutusjärjestelmään?
- **Sopimusten luettavuus**: Miten teemme sopimuksista luettavia ihmisille, jotka eivät tunne AnTT:tä? Ja miten suunnittelemme formaalien menetelmien käyttöönoton niin, että onnistuminen on luontevin lopputulos?
- **Keskeytymättömyyden todistaminen pinon ja keon ylivuodoissa**: Rattlen semantiikka mallintaa pinon ja keon ylivuodot, mutta ei vielä tarjoa mekanismia niiden poissulkemiseen. Miltä resurssirajojen pitäisi näyttää sopimuksissa ja miten ne välitetään optimoivalle backendille?
- **Elävyyden ja vakioaikaisuuden todistaminen**: Voimme todistaa päättymisen, mutta emme näytä elävyyttä tai ajoitukseen ja sivukanaviin liittyviä turvallisuusominaisuuksia.
- **FFI:n todistaminen**: Kutsut C:hen ottavat ilmoitetun sopimuksensa aksioomana, eikä mikään teoreema kata tuloksena olevaa suoritettavaa. Voisiko teoreemoja helposti yhdistää kielten yli?
- **Rattle ydinkehitykseen**: Rattle sopii ihanteellisesti korkean varmuuden ydinkehitykseen, mutta tarvitsee freestanding-kohteen, laitteistomallin ja assembly-tyngät, jotka eivät noudata kutsukäytäntöä.
- **Lisää kohteita**: Miten kirjastocratet todistetaan useille kohdearkkitehtuureille ja käyttöjärjestelmille? Tällä hetkellä tuemme vain x86-64-Linuxia ilman glibciä.
- **Verifioinnin skaalaaminen**: Rattle verifioi tällä hetkellä yhden käyttäjätilan Linux-prosessin. Miten se skaalautuu suurten hajautettujen järjestelmien teoreemoihin?
- **Vaiheittainen käyttöönotto**: Miten teemme Rattlen vaiheittaisesta käyttöönotosta helppoa olemassa olevassa Rust-crateverkossa sekä muista kieliekosysteemeistä, kuten JavaScriptistä, JVM:stä ja .NETistä?
- **Työkaluketju ja pakettienhallinta**: Rattle olettaa tällä hetkellä Bazelin ohjaaman monorepon kaltaisen rakenteen eikä tarjoa pakettirekisteriä.

## Kiitokset

Rattle rakentuu ohjelmointikieliyhteisön vuosikymmenten työlle. Eniten olemme velkaa seuraaville:

- **Rust**: Rattlen syntaksi, tyyppijärjestelmä, MIR ja standardikirjasto noudattavat kaikki Rustin mallia, ja lainaustarkistimemme seuraa Poloniusta. Pinningin suunnittelumme on peräisin withoutboatsin artikkeleista, erityisesti Pinned Places (withoutboats, 2024).
- **RustBelt ja sen seuraajat**: Ohjelmalogiikkamme perustuu töihin Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) ja sen jatkotyö (Gäher et al., OOPSLA 2026) sekä Nola (Matsushita et al., PLDI 2025).
- **Semantiikka**: MIR:n semantiikka ammentaa töistä MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) ja VIP (Lepigre et al., POPL 2022).
- **Päättyminen ja lukkiutumattomuus**: Seuraamme töitä Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) ja Ghost Signals (Reinhard et al., CAV 2021).
- **Verifioitu kääntäminen**: Backendimme todistukset seuraavat CompCert-artikkeleita (Leroy, CACM 2009) ja Concurrent CompCertiä (Cuellar et al., Princeton TR 2020) sekä työtä Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Kääntäjät ja ajonaikaiset ympäristöt**: Otamme lähestymistapamme geneerisyyteen Swiftistä, monia optimointeja LLVM:stä, kääntäjämme datakeskeisen suunnittelun Zigistä ja allokaattorimme suunnittelun Mimallocista (Leijen et al., APLAS 2019).
- **Tyyppiteoria**: AnTT toteuttaa karteesisen kuutiollisen tyyppiteorian (Angiuli et al., MSCS 2021) korkeammilla induktiivisilla tyypeillä (Cavallo et al., POPL 2019). Se ammentaa cooltt:stä, redtt:stä, Agdasta sekä András Kovácsin cctt:stä ja smalltt:stä, ja sen kirjastot seuraavat Leania ja Mathlibia.
- **Suorittimen ja muistin mallinnus**: Toteutamme tavanomaisen epädeterministisen operationaalisen semantiikan, joka kuvaa x86-suorittimia. Käskyjen semantiikka perustuu Intelin ja AMD:n käsikirjoihin sekä havaitun koedatan synteesiin, kuten työssä Stratified Synthesis (Heule et al., PLDI 2016). Toteutamme x86-TSO-muistimallin (Sewell et al., CACM 2010).

Täydet luettelot: [Rattlen aiheeseen liittyvät työt](../../rattle/RELATED_WORK.md), [AnTT:n lähteet](../../antt/docs/sources.md) ja [ilmoitukset](../../NOTICE).

## Kiitos

Kiitos [GitHubille](https://github.com), [CodeRabbitille](https://www.coderabbit.ai) ja [Latchkeylle](https://latchkey.dev) Open Rattlen tukemisesta.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Lisenssi

Copyright 2026 Anthropic PBC

Koodi on [Apache License 2.0](../../LICENSE) -lisenssin alainen, paitsi missä kansion `NOTICE`- tai lisenssitiedosto sanoo muuta. [`NOTICE`](../../NOTICE) luettelee muiden töitä koskevat ilmoitukset.
