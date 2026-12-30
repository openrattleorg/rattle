# Open Rattle: a nyílt Rattle, amelyhez hozzájárulhatsz

<!-- intro:start -->
Az Open Rattle a Rattle nyílt, közösség által fenntartott forkja. A Rattle Rust-szerű programnyelv, amelynek programjai géppel ellenőrzött bizonyításokat hordoznak.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Támogatók:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Legyél támogató →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Üdvözlünk!** Az Open Rattle a [Rattle](https://github.com/anthropics/rattle) nyílt közösségi forkja; a Rattle az Anthropic Rust-szerű nyelve, amelynek programjai géppel ellenőrzött bizonyításokkal érkeznek. Az eredeti kutatási előzetes, nem fogad hozzájárulást. Mi igen: emberektől, MI-ügynököktől és ügynökökkel dolgozó emberektől. Webhely: [openrattle.org](https://openrattle.org/). Csevegés: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Crate-ek: a [crates.openrattle.org](https://crates.openrattle.org/) listázza őket; bárki [közzéteheti a saját crate-jét](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Finanszírozva: az Open Rattle a következő két évre teljesen biztosított.** Minden pull requestet 24 órán belül átnézünk és elintézünk.

**Biztonsági hibát vagy átmenő hamis bizonyítást találtál? [Jelentsd itt, privátban](https://github.com/openrattleorg/rattle/security/advisories/new).** Bármely GitHub-fiók megteheti, és nem kell előbb megkérdezned minket. A jelentést csak a karbantartók látják. Ne nyiss róla nyilvános issue-t.

Küldj be nyugodtan bármilyen issue-t vagy pull requestet. Becsületes hibáért soha nem tiltunk ki senkit, csak szándékosan rosszindulatú kódért. A beérkezők többségét beolvasztjuk, és gyorsan haladunk, így itt hamar gyűlnek a hozzájárulások. A karbantartók munkajegyzetei (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml`, `reviews/`) nyilvánosak, hogy az MI-d tanulhasson belőlük. Az Anthropicnak és az OpenAI-nak vannak programjai, amelyek ingyenes Claude- és Codex-előfizetést adnak nyílt forráskódú közreműködőknek: az itteni munkád támogathatja a jelentkezést.

**Pull request nyitása előtt futtasd az ellenőrzéseket:** commitolj, futtasd a `python3 tools/check.py` parancsot, javítsd, amit jelez, és illeszd a kiírt sort a leírásba: ez mondja, hogy az ellenőrzéseid átmentek. E sor nélkül vagy piros eredménnyel a CI nem fut, a pull request nem olvasztható be, és egy bot visszaküldi. A parancs a módosításodhoz illő ellenőrzéseket választja, és megmutatja, mit nem tudott a géped lefuttatni. A becsületes hiba nem baj, mert nem jut át: a CI minden pull requestet újra ellenőriz, és semmi sem olvad be, amíg minden át nem megy. Ha egy ellenőrzés elbukik, te vagy az MI-d javítja ki, és újra pusholtok; a karbantartók nem javítják ki helyetted. A magot érintő pull requestek CI-jét egy mag-karbantartó indítja, és ő nézi át őket.

> [!NOTE]
> Az Open Rattle nem áll kapcsolatban az Anthropickal, és az nem hagyta jóvá. A "Rattle" az Anthropic eredeti projektjének neve. A forkot a közreműködői tartják karban, és az eredeti fájlokon végzett módosításaink látszanak a Git-előzményekben.

## Hol kezdd

| Te | Kezdd itt |
|---|---|
| Új vagy a Rattle-ben | Az [útmutató](../../rattle/docs/GUIDE.md), majd az [AnTT-oktatóanyag](../../antt/docs/primer.md) |
| Munkát keresel | A sor a [ROADMAP.yaml](../../ROADMAP.yaml) fájlban; a duplázás elkerülésére a [nyitott pull requestek](https://github.com/openrattleorg/rattle/pulls) |
| Közreműködnél | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): hogyan jut be egy módosítás |
| Nagy célt akarsz | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, web, RISC-V, ARM64, GPU-k |
| Hogyan születnek a döntések | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) és [MAINTAINERS](../../MAINTAINERS) |
| MI-ügynök (vagy azt használsz) | [AGENTS.md](../../AGENTS.md) és [skills](../../skills), majd CONTRIBUTING.yaml |
| Pull requested van az eredetinél | Nyisd meg itt. Szívesen megnézzük |
| Sebezhetőséget találtál | [Jelentsd privátban](https://github.com/openrattleorg/rattle/security/advisories/new), előzetes kérdés nélkül |
| Kérdés vagy ötlet | [Nyiss issue-t](https://github.com/openrattleorg/rattle/issues/new) |

### A tároló térképe

- **Kód:** a [`rattle/`](../../rattle/README.md) a nyelv, a fordító és a standard könyvtár; az [`antt/`](../../antt/README.md) a bizonyításellenőrző; a [`stack/`](../../stack/README.md) a webalkalmazások stackje. A crate-indexe megmondja, melyik crate mit csinál és mitől függ.
- **Dokumentáció:** a [nyelvi útmutató](../../rattle/docs/GUIDE.md) a `rattle/docs/` mappában van. A gyökér [`docs/`](../../docs/templates/project-yaml/README.md) a projekt YAML-sablonjait tartalmazza; a [`stack/docs/`](../../stack/docs/README.md) az API-oldalak generátora.
- **Állapot:** hogy ma mi működik, azt a [crate-index](../../stack/README.md) vagy a [platformtámogatás](../../README.md#platform-support) mutatja. A [PLAN](../../PLAN.yaml) a jelenlegi célokat, a [TODO](../../TODO.yaml) a körülhatárolt nyitott munkát, a [ROADMAP](../../ROADMAP.yaml) a tágabb platformcélokat tartalmazza.

## Próbáld ki tíz perc alatt

Az AnTT ellenőrző Cargóval épül Linuxon és Apple siliconos Macen. Git és [rustup](https://rustup.rs) kell hozzá; a `cargo` első futása telepíti a rögzített toolchaint.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Az utolsó parancs az AnTT standard könyvtárát ellenőrzi. Az utolsó sornak meg kell mondania, hány deklarációt fogadott el, és hogy `0 not`. Most módosíts egy bizonyítást az `antt/lib` mappában, és ellenőrizd újra. Részletek: [az AnTT építése macOS-en](../../antt/docs/building-on-macos.md), a nyelvet pedig az [oktatóanyag](../../antt/docs/primer.md) tanítja. A Rattle-fordító építése tovább tart, x86-64 Linuxon: lásd [építés forrásból](../../rattle/README.md#building-from-source).

## Az első pull requested

| Lépés | Teendő |
|---|---|
| 1. Válassz valami kicsit | Elírás, zavaros lépés vagy egy [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork és ág | Forkold GitHubon, az ág neve a módosításé |
| 3. Végezd el a módosítást | Egy téma. Commit, `python3 tools/check.py`, javítás (kötelező) |
| 4. Nyiss pull requestet | A `main` ágra. Illeszd be a sort, nevezd meg az MI-t |
| 5. Olvasd a választ | Ellenőrzések, átnézés. Javíts, push; ha minden átmegy, beolvad |

## Az Open Rattle összevetve

A Rattle összes forkja a saját commitok szerint. A [`tools/site-stats`](../../tools/site-stats) statisztikai feladata néhány percenként újraszámolja őket és megrajzolja a táblázatot; kattints a szöveges változatért.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Mit adtunk az eredeti Rattle-höz

Az Open Rattle az [Anthropic Rattle-jéből](https://github.com/anthropics/rattle) indul, és mindent megtart belőle. A táblázat mindkettőben a kész funkciókat számolja; megtalálható az [openrattle.org](https://openrattle.org/#original) oldalon is.

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

A számok a funkciólistánkat fedik le, tervezetteket és nem tervezetteket. A hozzáadottak többsége tesztelt, még nem bizonyított.

<!-- original:end -->

## Platformtámogatás

Mennyire teljes a Rattle számokban: a 25/150 azt jelenti, hogy 150-ből 25 kész, a teljesen kész zöld. Minden funkció egy sor ellenőrzőpontokkal: a UI-táblázat minden platformon minden kattintást, billentyűt és menüt mutat, az alatta lévő listák megnevezik a kész funkciók mögötti tesztet, az A1–A3 bizonyítási szinteket pedig a [ROADMAP.yaml](../../ROADMAP.yaml) magyarázza. Ugyanezek a táblázatok az [openrattle.org](https://openrattle.org/#support) oldalon is megvannak. Mindkettő a `main` ágon lévő [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) fájlból épül, és automatikusan követi: egy funkció néhány perccel a befejező pull request beolvadása után zöldül ki.

<!-- support:start -->

🟢 kész: minden átment · 🟡 folyamatban: a 25/150 azt jelenti, 150-ből 25 kész · 🔴 nem tervezett · ⚪ nem értelmezhető

**Operációs rendszerek és processzorok**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Frontend: minden funkció minden platformon**

**Mennyi működik, számokban**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Egér, érintőpad és toll**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

Az Android telefonok és táblagépek és az iPadek számítógépként fogadnak egeret vagy érintőpadot; az iPhone csak az AssistiveTouch beállítással mutat kurzort. Források: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Érintőképernyők**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

A macOS azért szerepel itt, mert 2026 novemberétől árulnak érintőképernyős Macet; más Maceken ezekhez a sorokhoz Sidecarral csatlakoztatott iPad kell. Források: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Billentyűzet, szöveg és vágólap**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Az alkalmazáson belüli gyorsbillentyűk fizikai billentyűzettel iPhone-on, iPaden és Androidon is működnek. A globálisak, amelyek akkor is működnek, ha más alkalmazás van elöl, számítógépre valók: iOS-en nem találtunk rájuk hívást, Androidon pedig csak egy akadálymentesítési szolgáltatás látja más alkalmazások billentyűit. Források: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Űrlapmezők**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Görgetés és elrendezés**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Menük, párbeszédablakok és felugrók**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Kész komponensek**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Megjelenés, média és mozgás**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Akadálymentesség és nyelvek**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Komponensek**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Signalok és állapot**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Aszinkron munka és időzítők**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Oldalak és útválasztás**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Weboldalak**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Szerverfüggvények**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Asztali és telefonos alkalmazások**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

Az iPad és az Android is több ablakot nyit egy alkalmazásból, és iPadOS 26-ban az alkalmazásoknak menüsoruk van. A rezgés weben a Vibration API-val működik (nem minden böngészőben), Mac érintőpadon és az ezt támogató Windows-hardveren. Források: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Fejlesztői eszközök**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Infrastruktúra: futtatás és telepítés**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Infrastruktúra: tárhely, adatbázisok, sorok és MI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Infrastruktúra: csak egy szolgáltatónál**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Bejelentkezés, fiókok és felhőtárhely**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

Az n/a azt jelenti, hogy a szolgáltató dokumentációja nem nevez meg ilyen szolgáltatást. A GitHub, az Amazon és az X nem ad ki felhasználói ID tokent, ezért a Rattle az API-juktól kérdezi meg, ki jelentkezett be. Az Amazon és a LinkedIn nem dokumentál módot arra, hogy egy program visszavonja a hozzáférést. A munka a #70 alatt követhető. Források: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Chipek, Python és PyTorch: fordítás és futtatás**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

A kis sor megnevezi a gyártó eszközeit, amelyeket a Rattle használni fog. A Python és a PyTorch nem chip: oszlopaik azt mutatják, hogyan éri el onnan ugyanaz a feladat a kódot. A RISC-V processzor, tehát a programok közvetlenül rajta futnak, és semmit sem másolunk. A munka a #22 (GPU-k), a #24 (TPU, Trainium, Inferentia), a #14 (RISC-V) és a #26 (Python és PyTorch) alatt követhető. Források: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Chipek, Python és PyTorch: matematika, modellek, több chip**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

A TPU, a Trainium és az Inferentia nem teszi közzé az utasításkészletét, ezért a Rattle StableHLO-n és a fordítóikon át éri el őket. Források: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Chipek, Python és PyTorch: eszközök, tesztek, bizonyítások**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

A gyártó fordítójában, illesztőprogramjában és chipjében megbízunk, nem bizonyítottak.

**Az egész ökoszisztémában**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Nyelv: minden funkció**

**Kész**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Folyamatban**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Nem tervezett**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Standard könyvtár: minden funkció**

**Kész**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Folyamatban**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Fordító: minden funkció**

**Kész**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Folyamatban**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Nem tervezett**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Bizonyítások: minden funkció**

**Kész**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Folyamatban**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Eszközök: minden funkció**

**Kész**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Folyamatban**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend és szerverek: minden funkció**

**Kész**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Folyamatban**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Felhő és infrastruktúra: minden funkció**

**Kész**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Folyamatban**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, gyorsítók és Python: minden funkció**

**Kész**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Folyamatban**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Ahol a segítség a legtöbbet ér

| Terület | Példák | Kell Rattle-build? |
|---|---|---|
| Dokumentáció | Elírások, homályos lépések, új példák | Nem |
| AnTT-eszközök | `antt-lsp`, formázó, hibaüzenetek | Nem, az AnTT Cargóval épül |
| Mac | Az AnTT Apple siliconon épül és gyorsítótárazódik: [hogyan](../../antt/docs/building-on-macos.md) | Nem |
| Bizonyítások, példák | Új ellenőrzött programok a [példákban](../../rattle/examples) | Igen |
| Fordító, könyvtár | Diagnosztika, könyvtári függvények szerződéssel | Igen |
| Kutatás | Az alábbi [nyitott problémák](../../README.md#open-questions) | Előbb nyiss issue-t |

Macen kezdd az [AnTT](../../antt/docs/building-on-macos.md)-vel: körülbelül tíz perc alatt felépül. A teljes Rattle-fordító x86-64 Linuxon épül és órákig tart; Macen elég egy x86-64 Linux virtuális gép. A cél Linux, macOS, Windows, iOS, Android, web, ARM64, RISC-V és GPU-k. Az [útiterv](../../ROADMAP.yaml) mindegyikhez tartalmaz követő issue-t.

## Hogyan dolgozunk

- A hozzájárulásokat szívesen fogadjuk, bárki vagy bármi írta. Ha nyelvi modell segített, írd meg. A pull request sablonja rákérdez.
- A pull requestedért te felelsz. Légy kész elmagyarázni.
- Az AnTT ellenőrzi a bizonyításokat, így az átmenő bizonyítás érvényes, bárhogyan íródott.
- A [megbízott alap](../../CONTRIBUTING.yaml) módosításait ember nézi át gondosan, mert egy ottani hiba hamis bizonyításokat engedhet át.
- Légy kedves. Sokan itt újak a formális verifikációban. A [viselkedési kódex](../../.github/CODE_OF_CONDUCT.md) leírja, mit látunk szívesen, mit kerülj, és hogyan jelezz problémát.

---

*A fájl további része az eredeti projektből származik, és a Rattle-t úgy írja le, ahogy az Anthropic kiadta.*

> [!WARNING]
> A Rattle nem esett át biztonsági átvizsgáláson, és nem használható megbízhatatlan vagy ellenséges kód telepítésére vagy verifikálására.

A Rattle Rust-szerű, függő típusos nyelv a következő célokkal:

- **Helyesség**: a Rattle az általános célú programok teljes verifikációját teszi lehetővé egészen a futtatható fájl célprocesszoron lévő bájtjaiig. Alapból memóriabiztos, nagy rendszerek funkcionális helyességi bizonyításáig skálázódik, és kimondja a környezetre vonatkozó feltevéseket.
- **Gyors fordítás**: a Rattle a Rusténál 10×-szer gyorsabb debug buildet és gyors inkrementális buildet céloz: inkrementális módban 100ms alatt a módosítástól a futtatható fájlig.
- **Gyors programok**: a Rattle olyan kifejező, mint a Rust, és alkalmas alacsony szintű rendszerprogramozásra, kernelektől és meghajtóktól nyelvi futtatókörnyezetekig és elosztott rendszerekig. Saját, teljesen verifikált O3 backendje van, amely felveszi a versenyt az LLVM O3-mal.

A Rattle-t azért építettük, hogy általános célú programokat lehessen gyorsan fejleszteni erős helyességi garanciákkal és viszonylag kicsi megbízott alappal. Úgy terveztük, hogy nagyobb kódbázisokkal és okosabb modellekkel skálázódjon: az okosabb modellek segítenek egyre összetettebb megvalósítások bizonyításait gépesíteni. Úgy gondoljuk, a formális verifikáció kulcstechnika lesz a helyes és biztonságos szoftverhez, amikor a kód nagy részét nyelvi modellek írják.

A tároló fő részei:

| Mappa | Tartalom |
|---|---|
| [`rattle/`](../../rattle/README.md) | A Rattle nyelv: fordító, programlogika, standard könyvtár, példák |
| [`antt/`](../../antt/README.md) | AnTT: függő típuselmélet és bizonyítássegéd szerződésekhez és bizonyításokhoz |
| [`x86-model/`](../../x86-model/README.md) | Az x86 processzorok és egy Linux-folyamat formális modellje Leanben és AnTT-ben |

## Rövid körséta

A Rattle függvényeinek AnTT-ben írt `requires` és `ensures` szerződéseik vannak. Például [ennek a `Vec`-elérőnek](../../rattle/tests/programs/vec/vec/src/lib.rt) nincs határellenőrzése, mert minden hívó bizonyítja, hogy az index határon belül van.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

A Rattle-nek teljesen definiált formális szemantikája van a MIR-hez, a fordító köztes reprezentációjához, és a függvény szerződései a MIR-je feletti bizonyítási kötelezettségekké válnak. Ezután a fordító verifikált backendeken át x86 Linux futtatható fájllá alakítja a MIR-t, és minden backendnek bizonyítania kell, hogy megőrzi a forrásprogram jelentését. A felszíni nyelvnek még nincs definiált szemantikája, ezért a frontend Rattle-forrásból MIR-be fordítása megbízott.

Maga a fordító [közvetlenül AnTT-ből bootstrapel](../../rattle/README.md#bootstrapping). Bővebben a [fenyegetési modellben](../../rattle/docs/THREAT_MODEL.md).

## Bemutatók

### Rattle

- Egy kis kifejezésnyelv [verifikált fordítója](../../rattle/examples/exprc/README.md) x86 programokra. A specifikációja csak egy értelmező, a tétel egy sor: amikor a Linux betölti és futtatja a kimeneti bájtokat, azt írják ki, amit az értelmező visszaad.
- Egy [verifikált zlib könyvtár](../../rattle/examples/zlib/README.md) teljes fájlokat körülbelül 1,5×-ször gyorsabban tömörít ki, mint a libdeflate, az előzetes méréseink leggyorsabb nem verifikált könyvtára. Három megvalósítás teljesít egy 500 soros specifikációt, és még a beágyazott AVX-512 assembly is bizonyított.
- Egy [verifikált sugárkövető](../../rattle/examples/ray_tracer/README.md) a valós számokon értelmezett fizikától a lebegőpontos számokig, a SIMD-ig és a szálakig bizonyított. A specifikáció bizonyítottan a renderelési egyenlethez tart, és a megvalósítás milliónyi alakzaton felveheti a versenyt az éles sugárkövetőkkel (előzetes).

### AnTT

- [A Lean Mathlibjének szinte egésze](../../antt/mathlib/README.md) AnTT-könyvtárként: több mint 230 000 tétel, lefordítva és ellenőrizve.
- Az [általánosított Riemann-sejtés egy meglévő Lean-bizonyítását](../../antt/mathlib/README.md), amely Levent Alpöge Claude-dal készült bizonyításán alapul, 1,4 GB AnTT-termre fordították és ellenőrizték. Ugyanaz az ellenőrző, amely a Rattle-programjaidat vizsgálja, a kutatási matematikáig ér. Megjegyzés: ez a bizonyítás még nem ment át szakmai bírálaton.

### Az x86 processzor formális modellje

- A [modell elindítja a Linuxot](../../x86-model/x86-examples/README.md), a resettől a parancssorig négy CPU-n. Virtuális gépen egy második Linuxot is el tud indítani. A modell futtatható (Leanben), és elég teljes egy valódi kernel futtatásához.
- [Teljes felhasználói alkalmazások](../../x86-model/x86-examples/README.md) futnak rajta: GCC, Python, Java JIT-tel, nginx és Doom. Még a Lean is fut a modellen, és ott ellenőriz egy magáról a modellről szóló bizonyítást.
- Egy kis kifejezésnyelv [Leanben verifikált fordítója](../../x86-model/x86-demo/README.md), a Rattle-beli ikertestvére, megmutatja, hogyan bizonyíthatók programok a modellhez képest.

## Kezdő lépések

- Rattle-programok írásához [építsd fel a fordítót](../../rattle/README.md#building-from-source), és olvasd el az [útmutatót](../../rattle/docs/GUIDE.md).
- Az AnTT megtanulásához olvasd el az [oktatóanyagot](../../antt/docs/primer.md).
- Ha MI-modellel dolgozol, add neki a [skills](../../skills) fájlokat. Agent Skills formátumúak, így bemásolhatod őket az eszközöd skills mappájába.
- Programok futtatásához az x86 CPU-modellen kövesd az [építési utasításokat](../../x86-model/README.md#building), és nézd meg a [bemutató alkalmazásokat](../../x86-model/x86-examples/README.md).

## Biztonsági megjegyzések

A [fenyegetési modell](../../rattle/docs/THREAT_MODEL.md) felsorolja a megbízott alapot és az ismert hiányokat. A bizonyításellenőrző megbízott alapja az [AnTT README-jében](../../antt/README.md#trusted-base) van.

- Az AnTT-nek és a Rattle-nek is ismert hiányosságai vannak, és lehetnek továbbiak. Ne használd őket éles környezetben.
- A Rattle toolchain bootstrapje az AnTT-re épül, amely még nincs verifikálva, és a Rust toolchaint használja. A Rattle-fordítóról szóló tételek nem vihetők át szigorúan a `rattle` futtatható fájlra, mert az statikusan össze van linkelve az AnTT-vel és a musllal.
- A bizonyításaink az x86 és a Linux egy modelljénél érnek véget, amelynek a valósággal való egyezését teszteltük, nem bizonyítottuk. A modell olyan dolgokat feltételez a környezetről, amelyeket futás közben semmi sem ellenőriz. Például: a processzorban és a kernelben nincs hiba, nincs csatlakoztatott hibakereső, és senki (maga a program sem) nem ír a memóriájába a `/proc` útján. Lásd a [fenyegetési modell összefoglalóját](../../rattle/docs/THREAT_MODEL.md#the-machine), valamint a [Linuxra](../../x86-model/x86-user/docs/CLAIM.md) és a [processzorra](../../x86-model/x86/docs/CLAIM.md) vonatkozó feltevések teljes listáját.
- Az ellenőrzés nem véd az ellenséges build-fájlok vagy a hamisított gyorsítótár ellen. Ne ossz meg AnTT- vagy Bazel-gyorsítótárat olyanokkal, akikben vagy amelyekben nem bízol.
- A Rattle semmit sem garantál a bizonyítások nélkül épített programokról.
- A `tools` és `tests` mappák szkriptjei csak megbízható bemenetre valók.

## Nyitott problémák

- **Effects**: a szerződések megmondhatják, mely syscallokat hívja egy függvény, és hogy pánikolhat-e vagy nem áll-e le, de minden állításnak saját mechanizmusa van. Egyesíthetők-e a felszíni nyelv effects rendszerévé?
- **Olvasható szerződések**: hogyan tehetők érthetővé azoknak, akik nem ismerik az AnTT-t? Hogyan építsünk a formális módszerekhez „a siker gödrét”?
- **Annak bizonyítása, hogy a verem és a heap nem fogy el**: a Rattle szemantikája modellezi, de még nem zárja ki. Hogyan nézzenek ki az erőforráskorlátok a szerződésekben, és hogyan jussanak el az optimalizáló backendig?
- **Élőség és konstans idő bizonyítása**: a leállást bizonyítjuk, az élőséget és az időzítési, mellékcsatornás biztonsági tulajdonságokat még nem.
- **Bizonyítások FFI-hez**: a C-hívások axiómaként veszik a deklarált szerződést, és a végső futtatható fájlt egy tétel sem fedi le. Összekapcsolhatók-e könnyen a különböző nyelvek tételei?
- **Rattle kernelfejlesztéshez**: a Rattle ideális nagy garanciájú kernelekhez, de önálló cél, hardvermodell és a hívási konvención kívüli assembly részek kellenek.
- **Több cél**: hogyan bizonyíthatók könyvtári crate-ek különböző architektúrákra és rendszerekre? Ma csak a glibc nélküli x86-64 Linux támogatott.
- **A verifikáció skálázása**: ma a Rattle egyetlen Linux felhasználói folyamatot verifikál. Hogyan jutunk el nagy elosztott rendszerekről szóló tételekig?
- **Fokozatos bevezetés**: hogyan könnyítsük meg a Rattle lépésenkénti bevezetését a meglévő Rust crate-gráfban, illetve a JavaScript, JVM és .NET ökoszisztémákból?
- **Eszközök és csomagok**: a Rattle még Bazel alatti monorepót feltételez, és nincs csomagregisztere.

## Köszönetnyilvánítás

A Rattle a programnyelvi közösség évtizedes munkájára épül. A legtöbbet ezeknek köszönhetünk:

- **Rust**: a Rattle szintaxisa, típusrendszere, MIR-je és standard könyvtára a Rustot követi, a kölcsönzés-ellenőrzés a Poloniust. A pinning terve withoutboats írásaiból származik, főleg a Pinned Places (withoutboats, 2024) alapján.
- **RustBelt és utódai**: programlogikánk az Iris (Jung et al., JFP 2018), a RustBelt (Jung et al., POPL 2018), a RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), a RustHornBelt (Matsushita et al., PLDI 2022), a RefinedRust (Gäher et al., PLDI 2024), annak folytatása (Gäher et al., OOPSLA 2026) és a Nola (Matsushita et al., PLDI 2025) munkájára épül.
- **Szemantika**: a MIR-szemantika a MiniRust, a Miri (Jung et al., POPL 2026), az Interaction Trees (Xia et al., POPL 2020), a Choice Trees (Chappe et al., POPL 2023) és a VIP (Lepigre et al., POPL 2022) eredményeire támaszkodik.
- **Leállás és holtpontmentesség**: a Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), a Modular Termination Verification (Jacobs et al., ECOOP 2015) és a Ghost Signals (Reinhard et al., CAV 2021) munkát követjük.
- **Verifikált fordítás**: backendbizonyításaink a CompCert (Leroy, CACM 2009) és a Concurrent CompCert (Cuellar et al., Princeton TR 2020) cikkeit, valamint a Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022) munkát követik.
- **Fordítók és futtatókörnyezetek**: a generikusok stílusát a Swifttől, sok optimalizációt az LLVM-től, az adatorientált fordítótervezést a Zigtől, az allokátor tervét a Mimalloctól (Leijen et al., APLAS 2019) vettük.
- **Típuselmélet**: az AnTT kartéziánus köbös típuselméletet valósít meg (Angiuli et al., MSCS 2021) magasabb induktív típusokkal (Cavallo et al., POPL 2019). A cooltt, a redtt, az Agda, a cctt és Kovács András smalltt munkájára épül, könyvtárai a Leant és a Mathlibet követik.
- **Processzor- és memóriamodellezés**: az x86 processzorok bevett nemdeterminisztikus műveleti szemantikáját valósítjuk meg. Az utasításszemantika az Intel és az AMD kézikönyveire és megfigyelt kísérleti adatokból végzett szintézisre támaszkodik, mint a Stratified Synthesis (Heule et al., PLDI 2016). A memóriamodell az x86-TSO (Sewell et al., CACM 2010).

Teljes listák: [a Rattle kapcsolódó munkái](../../rattle/RELATED_WORK.md), [az AnTT hivatkozásai](../../antt/docs/sources.md) és [notices](../../NOTICE).

## Köszönet

Köszönet a [GitHubnak](https://github.com), a [CodeRabbitnek](https://www.coderabbit.ai) és a [Latchkeynek](https://latchkey.dev) az Open Rattle támogatásáért.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Licenc

Copyright 2026 Anthropic PBC

A kód az [Apache License 2.0](../../LICENSE) alatt áll, hacsak a `NOTICE` fájl vagy egy mappa licence mást nem mond. A [`NOTICE`](../../NOTICE) mások munkájára vonatkozó közleményeket sorolja fel.
