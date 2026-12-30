# Open Rattle: Rattle otvorenog koda kojem možete doprinijeti

<!-- intro:start -->
Open Rattle je zajednički fork otvorenog koda jezika Rattle, programskog jezika sličnog Rustu čiji programi nose strojno provjerene dokaze.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Sponzori:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Postanite sponzor →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Dobro došli!** Open Rattle je zajednički fork otvorenog koda jezika [Rattle](https://github.com/anthropics/rattle), jezika sličnog Rustu tvrtke Anthropic čiji programi dolaze sa strojno provjerenim dokazima. Izvorni projekt je istraživačka pretpregledna verzija koja ne prima doprinose. Ovdje primamo: od ljudi, od UI agenata i od ljudi koji rade s agentima. Web-mjesto: [openrattle.org](https://openrattle.org/). Razgovor: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Paketi: [crates.openrattle.org](https://crates.openrattle.org/) ih popisuje; svatko može [objaviti svoj](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Financiranje osigurano: Open Rattle potpuno je održiv iduće dvije godine.** Svaki pull request se provjerava i dobiva odluku unutar 24 sata.

**Našli ste sigurnosnu rupu ili lažni dokaz koji prolazi? [Prijavite privatno ovdje](https://github.com/openrattleorg/rattle/security/advisories/new).** Svaki GitHub račun može poslati prijavu i ne morate nas prvo pitati. Vide je samo održavatelji. Nemojte za to otvarati javnu prijavu.

Slobodno pošaljite bilo koju prijavu ili pull request. Nikoga ne zabranjujemo zbog poštene pogreške, samo zbog namjerno zlonamjernog koda. Spajamo većinu pristiglog i krećemo se brzo, pa se doprinosi ovdje brzo zbrajaju. Bilješke održavatelja (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` i `reviews/`) javne su, pa vaša UI može učiti iz njih. Anthropic i OpenAI imaju programe koji suradnicima otvorenog koda daju besplatne planove za Claude i Codex: vaš rad ovdje može potkrijepiti vašu prijavu.

**Pokrenite provjere prije otvaranja pull requesta:** napravite commit, pokrenite `python3 tools/check.py`, popravite što javi i stavite ispisani redak u opis PR-a: on izjavljuje da su vam provjere zelene. Bez njega, ili s crvenim rezultatom, CI ne kreće, PR se ne može spojiti i bot vam ga vraća. Naredba bira provjere prema onome što ste mijenjali i navodi što vaše računalo nije moglo pokrenuti. Poštena pogreška je u redu jer ne može proći: CI ponovno provjerava svaki pull request i ništa se ne spaja dok sve provjere ne prođu. Kad neka padne, vi ili vaša UI popravite je i ponovno pošaljete; održavatelji je ne popravljaju umjesto vas. Glavni održavatelj pokreće CI za pull request koji dira jezgru i pregledava ga.

> [!NOTE]
> Open Rattle nije povezan s tvrtkom Anthropic niti ga ona podržava. „Rattle“ je naziv izvornog projekta tvrtke Anthropic. Ovaj fork vode njegovi suradnici, a naše izmjene izvornih datoteka nalaze se u Git povijesti.

## Počnite ovdje

| Vi ste | Počnite s |
|---|---|
| Novi u Rattleu | [Vodič](../../rattle/docs/GUIDE.md), zatim [uvod u AnTT](../../antt/docs/primer.md) |
| Tražite posao | Pogledajte [ROADMAP.yaml](../../ROADMAP.yaml) za redoslijed i [otvorene pull requestove](https://github.com/openrattleorg/rattle/pulls) da ne duplicirate rad |
| Spremni doprinijeti | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): kako promjena ulazi |
| Tražite veliki cilj | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, web, RISC-V, ARM64, GPU |
| Kako se donose odluke | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) i [MAINTAINERS](../../MAINTAINERS) |
| UI agent (ili ga vodite) | [AGENTS.md](../../AGENTS.md) i [skills](../../skills), zatim CONTRIBUTING.yaml |
| Imate PR prema izvornom projektu | Otvorite ga ovdje. Rado ćemo ga pregledati |
| Našli ste sigurnosnu rupu | [Prijavite privatno](https://github.com/openrattleorg/rattle/security/advisories/new), bez prethodnog pitanja |
| Imate pitanje ili ideju | [Otvorite prijavu](https://github.com/openrattleorg/rattle/issues/new) |

### Karta repozitorija

- **Kod:** [`rattle/`](../../rattle/README.md) sadrži jezik, prevoditelj i standardnu biblioteku; [`antt/`](../../antt/README.md) je provjeravač dokaza; [`stack/`](../../stack/README.md) je stog za web aplikacije. Njegov indeks crateova pokazuje što svaki radi i o čemu ovisi.
- **Dokumentacija:** [Vodič za jezik](../../rattle/docs/GUIDE.md) nalazi se u `rattle/docs/`. Korijenski [`docs/`](../../docs/templates/project-yaml/README.md) sadrži YAML predloške projekta; [`stack/docs/`](../../stack/docs/README.md) je alat koji generira API stranice.
- **Stanje:** Počnite s [indeksom crateova](../../stack/README.md) ili [podrškom za platforme](../../README.md#platform-support) za ono što sada radi. [PLAN](../../PLAN.yaml) navodi trenutačne ciljeve, [TODO](../../TODO.yaml) konkretne otvorene zadatke, a [ROADMAP](../../ROADMAP.yaml) dugoročne platformske ciljeve.

## Isprobajte za deset minuta

AnTT, provjeravač dokaza, gradi se Cargom na Linuxu i na Macovima s Apple siliconom. Trebate Git i [rustup](https://rustup.rs); prvo pokretanje `cargo` instalira prikvačeni toolchain.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Posljednja naredba provjerava standardnu biblioteku AnTT-a. Njezin posljednji redak treba reći koliko je deklaracija prihvaćeno i `0 not`. Sada možete izmijeniti dokaz u `antt/lib` i ponovno ga provjeriti. [Izgradnja AnTT-a na macOS-u](../../antt/docs/building-on-macos.md) ima pojedinosti, a [uvod](../../antt/docs/primer.md) uči jezik. Rattle prevoditelj gradi se dulje, na x86-64 Linuxu: pogledajte [izgradnju iz izvornog koda](../../rattle/README.md#building-from-source).

## Vaš prvi pull request

| Korak | Što učiniti |
|---|---|
| 1. Odaberite nešto malo | Tipfeler, nejasan korak u dokumentu ili [dobar prvi zadatak](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork i grana | Napravite fork repozitorija na GitHubu i granu nazvanu po promjeni |
| 3. Napravite promjenu | Jedna tema. Commit, `python3 tools/check.py` i popravite što javi (obavezno) |
| 4. Otvorite pull request | U `main`. Stavite ispisani redak u predložak i recite koji je UI model pomogao, ako jest |
| 5. Pročitajte odgovor | Stižu provjere i pregled. Popravite i ponovno pošaljite; spaja se kad sve prođe |

## Kako se Open Rattle uspoređuje

Svi forkovi jezika Rattle, po vlastitim commitovima. Posao za statistiku u [`tools/site-stats`](../../tools/site-stats) broji ponovno i precrtava tablicu svakih nekoliko minuta; kliknite je za istu tablicu kao tekst.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Što smo dodali izvornom jeziku Rattle

Open Rattle polazi od [Anthropicova Rattlea](https://github.com/anthropics/rattle) i zadržava sve što je imao. Ova tablica broji dovršene mogućnosti obaju; tablica je i na [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Izbrojeno prema našem popisu mogućnosti, planiranih ili ne. Većina onoga što smo dodali testirana je, još ne i dokazana.

<!-- original:end -->

## Podrška za platforme

Koliko je Rattlea gotovo: 25/150 znači da je gotovo 25 od 150, a puni broj je zelen. Svaka mogućnost ima svoj redak i kontrolne točke: tablica sučelja prikazuje svaki klik, tipku i izbornik na svakoj platformi, a popisi ispod nje imenuju test iza svake dovršene mogućnosti; [ROADMAP.yaml](../../ROADMAP.yaml) objašnjava razine dokaza od A1 do A3. Iste tablice su na [openrattle.org](https://openrattle.org/#support). Obje se izrađuju iz [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) na `main` i same ga prate: mogućnost pozeleni nekoliko minuta nakon prihvaćanja pull requesta koji je dovršava.

<!-- support:start -->

🟢 Gotovo: svaka kontrolna točka je ispunjena · 🟡 U razvoju: 25/150 znači da je gotovo 25 od 150 · 🔴 Nije planirano · ⚪ Nije primjenjivo

**Operacijski sustavi i procesori**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Klijentska strana i sučelje: svaka mogućnost na svakoj platformi**

**Koliko radi, izbrojeno**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Miš, dodirna ploča i olovka**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPadovi i Android telefoni i tableti primaju miša ili dodirnu ploču kao računalo; iPhone prikazuje pokazivač samo putem postavke AssistiveTouch. Izvori: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Zasloni osjetljivi na dodir**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS je ovdje jer su Macovi sa zaslonom na dodir došli u prodaju u studenom 2026.; na drugim Macovima ti redci trebaju iPad spojen putem Sidecara. Izvori: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Tipkovnica, tekst i međuspremnik**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Prečaci unutar aplikacije rade i na iPhoneu, iPadu i Androidu s fizičkom tipkovnicom. Globalni, koji rade dok je druga aplikacija ispred, za stolne su sustave: nismo pronašli iOS poziv za njih, a na Androidu samo usluga pristupačnosti vidi tipke namijenjene drugim aplikacijama. Izvori: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Polja obrasca**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Pomicanje i raspored**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Izbornici, dijalozi i skočni prozori**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Gotove komponente**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Izgled, mediji i animacija**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Pristupačnost i jezici**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Komponente**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Signali i stanje**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Asinkroni posao i mjerači vremena**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Stranice i usmjeravanje**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Web stranice**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Poslužiteljske funkcije**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Aplikacije na računalu ili telefonu**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPadovi i Android također otvaraju više prozora jedne aplikacije, a iPadOS 26 ima traku izbornika za aplikacije. Vibracija obuhvaća web Vibration API (ne u svakom pregledniku), Mac dodirne ploče i Windows uređaje koji je imaju. Izvori: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Alati za programere**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Infrastruktura: pokretanje i postavljanje**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Infrastruktura: pohrana, baze, redovi i UI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Infrastruktura: samo je jedan pružatelj ima**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Prijava, računi i spremanje u oblak**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a znači da dokumentacija pružatelja ne prikazuje takvu uslugu. GitHub, Amazon i X ne daju ID token za korisnika, pa bi Rattle pitao njihov API tko se prijavio. Amazon i LinkedIn ne dokumentiraju način da program opozove pristup. Posao se prati u #70. Izvori: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Čipovi, Python i PyTorch: prevođenje i pokretanje**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Sitne riječi imenuju proizvođačev alat koji bi Rattle koristio. Python i PyTorch nisu čipovi: njihovi stupci govore kako ista stvar stiže do koda pisanog u njima. RISC-V je procesor, pa programi rade izravno na njemu i ništa se ne kopira na njega. Posao se prati u #22 za GPU, #24 za TPU, Trainium i Inferentia, #14 za RISC-V i #26 za Python i PyTorch. Izvori: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Čipovi, Python i PyTorch: matematika, modeli i mnogo čipova**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium i Inferentia ne objavljuju svoje skupove instrukcija, pa Rattle do njih dolazi preko StableHLO-a i njihovih prevoditelja. Izvori: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Čipovi, Python i PyTorch: alati, testovi i dokazi**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Proizvođačevu prevoditelju, upravljačkom programu i čipu vjeruje se, nisu dokazani.

**Kroz cijeli stog**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Jezik: svaka mogućnost**

**Gotovo**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**U razvoju**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Nije planirano**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Standardna biblioteka: svaka mogućnost**

**Gotovo**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**U razvoju**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Prevoditelj: svaka mogućnost**

**Gotovo**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**U razvoju**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Nije planirano**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Dokazi: svaka mogućnost**

**Gotovo**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**U razvoju**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Alati: svaka mogućnost**

**Gotovo**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**U razvoju**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend i poslužitelji: svaka mogućnost**

**Gotovo**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**U razvoju**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Oblak i infrastruktura: svaka mogućnost**

**Gotovo**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**U razvoju**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, akceleratori i Python: svaka mogućnost**

**Gotovo**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**U razvoju**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Dobra mjesta za pomoć

| Područje | Primjeri | Treba li izgradnja Rattlea? |
|---|---|---|
| Dokumentacija | Tipfeleri, nejasni koraci, više primjera u vodiču | Ne |
| Alati za AnTT | `antt-lsp`, formater, poruke o pogreškama | Ne, AnTT se gradi Cargom |
| Mac | AnTT se gradi i predmemorira na Apple siliconu: [kako](../../antt/docs/building-on-macos.md) | Ne |
| Dokazi i primjeri | Novi verificirani programi među [primjerima](../../rattle/examples) | Da |
| Prevoditelj i biblioteka | Dijagnostika, bibliotečne funkcije s ugovorima | Da |
| Istraživanje | [Otvorena pitanja](../../README.md#open-questions) niže | Najprije otvorite prijavu |

Na Macu počnite s [AnTT-om](../../antt/docs/building-on-macos.md): gradi se za desetak minuta. Puni Rattle prevoditelj gradi se na x86-64 Linuxu i traje satima; na Macu pomaže x86-64 Linux virtualni stroj. Cilj su Linux, macOS, Windows, iOS, Android, web, ARM64, RISC-V i GPU. [Plan razvoja](../../ROADMAP.yaml) ima zadatak za praćenje za svaki.

## Kako radimo

- Svaki je doprinos dobrodošao, tko god ili što god ga napisalo. Recite je li pomogao LLM. Predložak PR-a pita.
- Vi odgovarate za svoj PR. Budite spremni objasniti ga.
- Dokaze provjerava AnTT, pa se dokaz koji prođe računa, kako god bio napisan.
- Promjene [pouzdane osnove](../../CONTRIBUTING.yaml) dobivaju pažljiv ljudski pregled, jer jedan bug ondje može propustiti lažne dokaze.
- Budite ljubazni. Mnogi su ovdje novi u formalnoj verifikaciji. Naša [pravila zajednice](../../.github/CODE_OF_CONDUCT.md) kažu što volimo vidjeti, što izostaviti i kako nam javiti kad nešto nije u redu.

---

*Ostatak ovog README-a iz izvornog je projekta i opisuje Rattle kako ga je Anthropic objavio.*

> [!WARNING]
> Rattle nije prošao sigurnosnu reviziju, pa se ne smije koristiti za postavljanje ili verifikaciju nepouzdanog ili zlonamjernog koda.

Rattle je jezik sličan Rustu sa zavisnim tipovima i sljedećim ciljevima:

- **Ispravnost**: Rattle omogućuje verifikaciju s kraja na kraj programa opće namjene, sve do bajtova izvršne datoteke na ciljnom procesoru. Prema zadanim postavkama uključuje sigurnost memorije, ali se širi do dokaza funkcionalne ispravnosti velikih sustava i jasno navodi pretpostavke o okruženju.
- **Brzo prevođenje**: Rattle cilja 10 puta brže debug izgradnje od Rusta i brze inkrementalne izgradnje, ispod 100ms od izmjene do binarne datoteke u inkrementalnom načinu.
- **Brze binarne datoteke**: Rattle je izražajan kao Rust i pogodan za sistemsko programiranje niske razine, od jezgri OS-a i upravljačkih programa do jezičnih okruženja i raspodijeljenih sustava. Ima potpuno verificiran, samostalno preveden O3 backend koji se natječe s LLVM O3.

Izradili smo Rattle kako bismo omogućili razvoj programa opće namjene visokih performansi s čvrstim jamstvima ispravnosti i razmjerno malom pouzdanom bazom koda. Dizajn Rattlea treba se skalirati na velike baze koda i s rastom inteligencije modela, gdje pametniji modeli pomažu mehanizirati dokaze sve složenijih implementacija. Vjerujemo da je formalna verifikacija programa ključna tehnologija za ispravan i siguran razvoj softvera kada većinu koda pišu LLM-ovi.

Ovaj repozitorij sadrži nekoliko glavnih artefakata:

| Mapa | Sadržaj |
|---|---|
| [`rattle/`](../../rattle/README.md) | Jezik Rattle: prevoditelj, programska logika, standardna biblioteka i primjeri |
| [`antt/`](../../antt/README.md) | AnTT, teorija zavisnih tipova i pomoćnik za dokaze u kojem se pišu ugovori i dokazi |
| [`x86-model/`](../../x86-model/README.md) | Formalni model x86 procesora i Linux procesa, u Leanu i AnTT-u |

## Pregled

Rattle funkcije označavaju se ugovorima `requires` i `ensures`, izraženima u AnTT-u. Primjerice, ovaj pristup [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt)-u nema provjeru granica, jer svaki pozivatelj dokazuje da je indeks unutar granica.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle ima potpuno definiranu formalnu semantiku nad svojim MIR-om, međuprikazom prevoditelja, a ugovori funkcije podižu se u obveze dokaza nad njezinim MIR-om. Prevoditelj zatim spušta MIR u x86 Linux izvršnu datoteku preko verificiranih backendova, a svaki mora dokazati da čuva semantiku izvornog programa. Budući da površinski jezik još nema definiranu semantiku, prevođenju Rattle izvornog koda u MIR vjeruje se. 

Sam prevoditelj [bootstrapiran je izravno iz AnTT-a](../../rattle/README.md#bootstrapping). Pogledajte [model prijetnji](../../rattle/docs/THREAT_MODEL.md) za više.

## Demonstracije

### Rattle

- [Verificirani prevoditelj](../../rattle/examples/exprc/README.md) iz malog jezika izraza u x86 izvršne datoteke. Specifikacija mu je samo interpreter, a teorem jedan redak: kada Linux učita i pokrene bajtove koje emitira, ispisuju ono što interpreter vraća.
- [Verificirani zlib](../../rattle/examples/zlib/README.md) koji raspakirava cijele datoteke oko 1.5 puta brže od libdeflate, najbrže neverificirane biblioteke u našem preliminarnom mjerenju. Tri implementacije zadovoljavaju istu specifikaciju od 500 redaka, a dokazan je čak i ugrađeni AVX-512 asembler.
- [Verificirani ray tracer](../../rattle/examples/ray_tracer/README.md), dokazan od fizike nad realnim brojevima do pomičnog zareza, SIMD-a i dretvi. Dokazano je da mu specifikacija konvergira jednadžbi renderiranja, a implementacija se natječe s industrijskim ray tracerima na milijunima oblika (preliminarno).

### AnTT

- [Gotovo cijeli Leanov Mathlib](../../antt/mathlib/README.md), kao AnTT biblioteka: više od 230 000 teorema, prevedenih i provjerenih.
- [Postojeći Lean dokaz poopćene Riemannove hipoteze](../../antt/mathlib/README.md), temeljen na dokazu Levena Alpögea s Claudeom, preveden u 1.4 GB AnTT dokaznih termova i provjeren. Isti provjeravač koji verificira vaše Rattle programe skalira se na istraživačku matematiku. Imajte na umu da ovaj dokaz još nije recenziran.

### Formalni model x86 procesora

- [Linux se pokreće na modelu](../../x86-model/x86-examples/README.md), od reseta do ljuske na četiri procesora. Može pokrenuti i drugi Linux unutar virtualnog stroja. Model je izvršiv (u Leanu) i dovoljno potpun za pravu jezgru.
- [Cjelovite korisničke aplikacije](../../x86-model/x86-examples/README.md) poput GCC-a, Pythona, Jave s JIT-om, nginxa i Dooma rade. Čak i Lean radi na modelu, gdje provjerava dokaz o modelu dok sam radi na njemu.
- [Verificirani prevoditelj za mali jezik izraza u Leanu](../../x86-model/x86-demo/README.md), pandan onome u Rattleu, pokazuje kako dokazivati programe prema modelu.

## Prvi koraci

- Za pisanje Rattle programa [izgradite prevoditelj](../../rattle/README.md#building-from-source) i pročitajte [vodič](../../rattle/docs/GUIDE.md).
- Za učenje AnTT-a pročitajte [uvod](../../antt/docs/primer.md).
- Za rad s UI modelom dajte mu [skills](../../skills). Slijede format Agent Skills, pa ih možete kopirati u mapu skills svog alata.
- Za pokretanje binarnih datoteka na modelu x86 procesora slijedite [upute za izgradnju](../../x86-model/README.md#building) i pogledajte [demo aplikacije](../../x86-model/x86-examples/README.md).

## Sigurnosna razmatranja

[Model prijetnji](../../rattle/docs/THREAT_MODEL.md) navodi pouzdanu osnovu i poznate rupe. [README AnTT-a](../../antt/README.md#trusted-base) opisuje pouzdanu osnovu provjeravača.

- AnTT i Rattle imaju poznate rupe, a može ih biti još. Nemojte nijedan koristiti u produkciji.
- Bootstrap Rattle toolchaina ovisi o AnTT-u, koji trenutačno nije verificiran, a on koristi Rust toolchain. Teoremi o Rattle prevoditelju ne prenose se strogo na izvršnu datoteku `rattle` jer ona statički povezuje AnTT i musl.
- Naši dokazi završavaju na modelu x86 i Linuxa čije je podudaranje sa stvarnima testirano, a ne dokazano. On ima pretpostavke o okruženju i ništa ih ne provjerava tijekom izvođenja. Primjerice, pretpostavlja da procesor i jezgra nemaju bugova, da debugger nije priključen i da nitko (ni sam program) ne piše u njegovu memoriju kroz `/proc`. Pogledajte [sažetak modela prijetnji](../../rattle/docs/THREAT_MODEL.md#the-machine) i potpune popise pretpostavki za [Linux](../../x86-model/x86-user/docs/CLAIM.md) i [procesor](../../x86-model/x86/docs/CLAIM.md).
- Provjera ne brani od neprijateljskih build datoteka ili krivotvorenih predmemorija. Nemojte dijeliti predmemoriju AnTT-a ili Bazela s ljudima ili poslovima kojima ne vjerujete.
- Rattle ne daje jamstva za program izgrađen bez dokaza.
- Skripte u mapama `tools` i `tests` samo su za pouzdan ulaz.

## Otvorena pitanja

- **Efekti**: Ugovori mogu reći koje sistemske pozive funkcija obavlja i može li izazvati panic ili ne završiti, ali svaka tvrdnja ima vlastiti mehanizam. Možemo li ih objediniti sustavom efekata u jeziku?
- **Čitljivost ugovora**: Kako ugovore učiniti čitljivima ljudima koji ne poznaju AnTT? I kako oblikovati „jamu uspjeha“ za usvajanje formalnih metoda?
- **Dokazivanje bez prekida pri preljevu stoga i heapa**: Semantika Rattlea modelira preljeve, ali još nema način isključiti ih. Kako ograničenja resursa trebaju izgledati u ugovorima i doći do optimizirajućeg backenda?
- **Dokazivanje živosti i konstantnog vremena**: Možemo dokazati završetak, ali ne i živost ni sigurnosna svojstva vezana uz vrijeme i bočne kanale.
- **Dokazivanje FFI-ja**: Pozivi prema C-u uzimaju deklarirani ugovor kao aksiom i nijedan teorem ne pokriva dobivenu izvršnu datoteku. Mogu li se teoremi lako slagati među jezicima?
- **Rattle za razvoj jezgre**: Rattle je idealan za jezgre visoke pouzdanosti, ali treba freestanding cilj, model hardvera i asemblerske stubove koji ne poštuju konvenciju pozivanja.
- **Više ciljeva**: Kako dokazivati bibliotečne crateove za više arhitektura i operacijskih sustava? Zasad podržavamo samo x86-64 Linux bez glibc-a.
- **Skaliranje verifikacije**: Rattle zasad verificira jedan korisnički Linux proces. Kako doći do teorema za velike raspodijeljene sustave?
- **Postupno usvajanje**: Kako olakšati postupno uvođenje Rattlea u postojeći graf Rust crateova i iz drugih ekosustava, poput JavaScripta, JVM-a i .NET-a?
- **Toolchain i upravljanje paketima**: Rattle zasad pretpostavlja postavu nalik monorepu koju vodi Bazel i nema registar paketa.

## Zahvale

Rattle se oslanja na desetljeća rada zajednice programskih jezika. Najviše dugujemo:

- **Rust**: sintaksa, sustav tipova, MIR i standardna biblioteka Rattlea slijede Rust, a naša provjera posudbi slijedi Polonius. Naš dizajn pinninga dolazi iz članaka autora withoutboats, osobito Pinned Places (withoutboats, 2024).
- **RustBelt i nasljednici**: naša programska logika gradi na Irisu (Jung et al., JFP 2018), RustBeltu (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBeltu (Matsushita et al., PLDI 2022), RefinedRustu (Gäher et al., PLDI 2024) i nastavku (Gäher et al., OOPSLA 2026) te Noli (Matsushita et al., PLDI 2025).
- **Semantika**: semantika MIR-a oslanja se na MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) i VIP (Lepigre et al., POPL 2022).
- **Završavanje i odsutnost zastoja**: slijedimo Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) i Ghost Signals (Reinhard et al., CAV 2021).
- **Verificirano prevođenje**: dokazi našeg backenda slijede radove o CompCertu (Leroy, CACM 2009) i Concurrent CompCertu (Cuellar et al., Princeton TR 2020), kao i Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Prevoditelji i okruženja**: pristup generičkim tipovima preuzimamo od Swifta, mnoge optimizacije od LLVM-a, data-oriented dizajn prevoditelja od Ziga, a dizajn alokatora od Mimalloca (Leijen et al., APLAS 2019).
- **Teorija tipova**: AnTT implementira kartezijevsku kubičnu teoriju tipova (Angiuli et al., MSCS 2021) s višim induktivnim tipovima (Cavallo et al., POPL 2019). Oslanja se na cooltt, redtt, Agdu te cctt i smalltt Andrása Kovácsa, a biblioteke slijede Lean i Mathlib.
- **Modeliranje procesora i memorije**: implementiramo standardnu nedeterminističku operacijsku semantiku koja opisuje x86 procesore. Semantika instrukcija temelji se na priručnicima Intela i AMD-a te na sintezi iz opaženih eksperimentalnih podataka, slično Stratified Synthesis (Heule et al., PLDI 2016). Implementiramo memorijski model x86-TSO (Sewell et al., CACM 2010).

Pogledajte [srodne radove Rattlea](../../rattle/RELATED_WORK.md), [izvore AnTT-a](../../antt/docs/sources.md) i [napomene](../../NOTICE) za potpune popise.

## Zahvala

Hvala [GitHubu](https://github.com), [CodeRabbitu](https://www.coderabbit.ai) i [Latchkeyu](https://latchkey.dev) na podršci projektu Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Licenca

Copyright 2026 Anthropic PBC

Kod je pod [licencom Apache 2.0](../../LICENSE), osim gdje `NOTICE` ili licencna datoteka mape kaže drukčije. [`NOTICE`](../../NOTICE) navodi napomene za tuđi rad.
