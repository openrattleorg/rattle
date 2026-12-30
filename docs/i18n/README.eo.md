# Open Rattle: la malfermitkoda Rattle, al kiu vi povas kontribui

<!-- intro:start -->
Open Rattle estas la malfermitkoda komunuma forko de Rattle, Rust-simila programlingvo, kies programoj portas maŝine kontrolitajn pruvojn.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Subtenantoj:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Fariĝu subtenanto →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Bonvenon!** Open Rattle estas la malfermitkoda komunuma forko de [Rattle](https://github.com/anthropics/rattle), la Rust-simila lingvo de Anthropic, kies programoj portas maŝine kontrolitajn pruvojn. La fontprojekto estas esplora antaŭrigardo, kiu ne akceptas kontribuojn. Ni ĉi tie akceptas ilin: de homoj, de AI-agentoj kaj de homoj, kiuj laboras kun agento. Retejo: [openrattle.org](https://openrattle.org/). Babilejo: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Pakaĵoj: [crates.openrattle.org](https://crates.openrattle.org/) listigas ilin, kaj ĉiu povas [publikigi unu](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Financado certigita: Open Rattle estas tute stabila por la venontaj du jaroj.** Ĉiu tirpeto estas reviziita kaj decidita ene de 24 horoj.

**Ĉu vi trovis sekurecan truon, aŭ falsan pruvon, kiu sukcesas? [Raportu ĝin private ĉi tie](https://github.com/openrattleorg/rattle/security/advisories/new).** Ĉiu GitHub-konto povas sendi ĝin, kaj vi ne bezonas unue demandi nin. Nur la prizorgantoj vidas ĝin. Bonvolu ne malfermi publikan problemraporton pri ĝi.

Ne hezitu sendi ajnan problemraporton aŭ tirpeton. Ni neniam blokas iun pro honesta eraro, nur pro intenca malica kodo. Ni kunfandas la plej multon de tio, kio alvenas, kaj agas rapide, do kontribuoj rapide kreskas ĉi tie. La propraj registroj de la prizorgantoj (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` kaj `reviews/`) estas publikaj, por ke via AI povu lerni el ili. Anthropic kaj OpenAI havas programojn, kiuj donas al kontribuantoj de malfermita kodo senpagajn planojn de Claude kaj Codex: via laboro ĉi tie povas subteni vian kandidatiĝon.

**Antaŭ ol malfermi tirpeton, rulu la kontrolojn:** faru commit, rulu `python3 tools/check.py`, korektu tion, kion ĝi raportas, kaj algluu la presitan linion en la priskribon de la PR: ĝi pruvas, ke viaj kontroloj estas verdaj. Sen ĝi, aŭ kun ruĝa rezulto, CI ne ruliĝos, la PR ne povos esti kunfandita kaj roboto resendos ĝin al vi. La komando elektas la kontrolojn por via ŝanĝo kaj listigas, kion via maŝino ne povas ruli. Honestaj eraroj estas en ordo, ĉar ili ne povas traglitiĝi: CI rekontrolas ĉiun tirpeton, kaj nenio estas kunfandita, antaŭ ol ĉiuj kontroloj sukcesas. Se unu malsukcesas, vi aŭ via AI korektas ĝin kaj denove puŝas; prizorgantoj ne korektas ĝin por vi. Ĉe grava tirpeto, kerna prizorganto rulas CI kaj revizias ĝin.

> [!NOTE]
> Open Rattle ne estas ligita kun Anthropic nek aprobita de ĝi. "Rattle" estas la nomo de la fontprojekto de Anthropic. Ĉi tiun forkon prizorgas ĝiaj kontribuantoj, kaj niaj ŝanĝoj al fontaj dosieroj estas registritaj en la Git-historio.

## Komencu ĉi tie

| Vi estas | Komencu ĉe |
|---|---|
| Nova al Rattle | [La gvidilo](../../rattle/docs/GUIDE.md), poste [la enkonduko al AnTT](../../antt/docs/primer.md) |
| Serĉanta laboron | [ROADMAP.yaml](../../ROADMAP.yaml) por la ordo, [malfermaj tirpetoj](https://github.com/openrattleorg/rattle/pulls) por ne duobligi |
| Preta kontribui | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): kiel ŝanĝo eniras |
| Serĉanta grandan celon | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, reto, RISC-V, ARM64, GPU |
| Kiel oni decidas | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) kaj [MAINTAINERS](../../MAINTAINERS) |
| AI-agento (aŭ vi sendas unu) | [AGENTS.md](../../AGENTS.md) kaj [skills](../../skills), poste CONTRIBUTING.yaml |
| Vi havas PR ĉe la fontprojekto | Malfermu ĝin ĉi tie. Ni volas revizii ĝin |
| Vi trovis truon | [Raportu private](https://github.com/openrattleorg/rattle/security/advisories/new), sen antaŭa demando |
| Vi havas demandon aŭ ideon | [Malfermu problemraporton](https://github.com/openrattleorg/rattle/issues/new) |

### Mapo de la deponejo

- **Kodo:** la lingvo, kompililo kaj kerna biblioteko estas en [`rattle/`](../../rattle/README.md); la pruvkontrolilo en [`antt/`](../../antt/README.md); la stako por retaj aplikoj en [`stack/`](../../stack/README.md). Ĝia crate-indekso montras, kion faras ĉiu crate kaj de kio ĝi dependas.
- **Dokumentaro:** la [gvidilo de la lingvo](../../rattle/docs/GUIDE.md) estas en `rattle/docs/`. La radika [`docs/`](../../docs/templates/project-yaml/README.md) havas la YAML-ŝablonojn de la projekto; [`stack/docs/`](../../stack/docs/README.md) estas la ilo, kiu generas API-paĝojn.
- **Stato:** komencu per la [crate-indekso](../../stack/README.md) aŭ la [platforma subteno](../../README.md#platform-support) por tio, kio funkcias nun. [PLAN](../../PLAN.yaml) listigas la nunajn celojn, [TODO](../../TODO.yaml) la konkretajn malfermajn taskojn, kaj [ROADMAP](../../ROADMAP.yaml) la longdaŭrajn platformajn celojn.

## Provu ĝin en dek minutoj

La pruvkontrolilo AnTT konstruiĝas per Cargo en Linux kaj sur Apple-siliciaj Mac. Vi bezonas Git kaj [rustup](https://rustup.rs); la unua rulo de `cargo` instalas la fiksitan ilaron.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

La lasta komando kontrolas la kernan bibliotekon de AnTT. Ĝia lasta linio devas raporti la nombron de akceptitaj deklaroj kaj `0 not`. Nun vi povas ŝanĝi pruvon en `antt/lib` kaj rekontroli. Pli en [konstrui AnTT en macOS](../../antt/docs/building-on-macos.md), kaj la [enkonduko](../../antt/docs/primer.md) instruas la lingvon. Konstrui la kompililon de Rattle daŭras pli longe, sur x86-64 Linux: vidu [konstrui el la fontkodo](../../rattle/README.md#building-from-source).

## Via unua tirpeto

| Paŝo | Kion vi faras |
|---|---|
| 1. Elektu ion malgrandan | Tajperaro, neklara paŝo en la dokumentoj, aŭ [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Forku kaj branĉu | Forku ĉi tiun deponejon en GitHub kaj kreu branĉon nomitan laŭ la ŝanĝo |
| 3. Faru la ŝanĝon | Unu temo. Faru commit, rulu `python3 tools/check.py` kaj korektu, kion ĝi raportas (deviga) |
| 4. Malfermu tirpeton | Al `main`. Algluu la presitan linion en la ŝablonon kaj nomu la AI-modelon, se iu helpis |
| 5. Legu la respondon | Venas kontroloj kaj revizio. Korektu la trovojn kaj puŝu; kiam ĉio sukcesas, ĝi estas kunfandita |

## Kiel Open Rattle kompariĝas

Ĉiuj forkoj de Rattle, ordigitaj laŭ siaj propraj commit-oj. Statistika tasko en [`tools/site-stats`](../../tools/site-stats) rekalkulas ilin ĉiujn kelkajn minutojn kaj redesegnas ĉi tiun tabelon; alklaku ĝin por vidi ĝin kiel tekston.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Kion ni aldonas al la originala Rattle

Open Rattle komenciĝis de [la Rattle de Anthropic](https://github.com/anthropics/rattle) kaj konservas ĉion, kio estas en ĝi. La tabelo kalkulas la pretajn funkciojn de ambaŭ; ĝi estas ankaŭ ĉe [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Ĝi estas kalkulata kompare kun nia propra funkciolisto, ĉu planite aŭ ne. La plej multo de nia aldono estas testita, ankoraŭ ne pruvita.

<!-- original:end -->

## Subteno de platformoj

Kiom de Rattle estas preta, kalkulite: 25/150 estas 25 el 150, la sumo estas verda. Ĉiu funkcio havas propran vicon kaj siajn kontrolpunktojn: la UI-tabeloj montras ĉiun geston, butonon kaj menuon sur ĉiu platformo, kaj la listoj sub ili nomas la teston malantaŭ ĉiu preta funkcio; [ROADMAP.yaml](../../ROADMAP.yaml) klarigas la pruvnivelojn A1 ĝis A3. La samaj tabeloj estas ĉe [openrattle.org](https://openrattle.org/#support). Ambaŭ estas generitaj el [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) en `main` kaj sekvas ĝin mem: funkcio verdiĝas kelkajn minutojn post la enigo de la tirpeto, kiu finas ĝin.

<!-- support:start -->

🟢 Preta: ĉiuj kontrolpunktoj plenumitaj · 🟡 Venonta: 25/150 signifas 25 el 150 plenumitaj · 🔴 Ne planita · ⚪ Ne aplikebla

**Operaciumoj kaj procesoroj**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Front-end kaj UI: ĉiu funkcio sur ĉiu platformo**

**Kiom da laboro, kalkulite**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Muso, tuŝplato kaj skribilo**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad, Android-telefonoj kaj tabulkomputiloj akceptas muson aŭ tuŝplaton kiel komputilo; iPhone montras montrilon nur per la agordo AssistiveTouch. Fontoj: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, enigo sur grandaj ekranoj](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Tuŝekrano**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS estas ĉi tie, ĉar Mac kun tuŝekrano ekvendiĝis en novembro 2026; sur aliaj Mac ĉi tiuj vicoj bezonas iPad per Sidecar. Fontoj: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, dezajnado por macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Klavaro, teksto kaj tondujo**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

La ŝparvojoj en aplikaĵo funkcias ankaŭ sur iPhone, iPad kaj Android kun fizika klavaro. Mallokaj ŝparvojoj, kiuj funkcias, kiam alia aplikaĵo estas antaŭe, estas komputila funkcio: ni ne trovis iOS-vokon por ili, kaj en Android nur alireblecservo vidas la klavojn de aliaj aplikaĵoj. Fontoj: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, klavaraj ŝparvojoj](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Formularaj kampoj**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Rulumado kaj aranĝo**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Menuoj, dialogoj kaj ŝprucfenestroj**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Pretaj komponantoj**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Aspekto, aŭdvidaĵoj kaj moviĝo**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Alirebleco kaj lingvoj**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Komponantoj**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Signaloj kaj stato**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Nesinkrona laboro kaj tempigiloj**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Paĝoj kaj vojigado**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Retpaĝoj**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Servilaj servoj**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Aplikaĵoj sur komputilo aŭ telefono**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

Ankaŭ iPad kaj Android malfermas plurajn fenestrojn de unu aplikaĵo, kaj iPadOS 26 havas menuobreton por aplikaĵoj. Vibrado kovras la Vibration API de la reto (ne ĉiun retumilon), la tuŝplaton de Mac kaj Windows-aparatojn, kiuj havas ĝin. Fontoj: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Iloj por programistoj**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Infrastrukturo: rulado kaj disponigo**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Infrastrukturo: konservado, datumbazoj, vicoj kaj AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Infrastrukturo: proponata de unu sola provizanto**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Ensalutado, kontoj kaj nuba konservado**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a signifas, ke la propraj dokumentoj de la provizanto montras neniun tian servon. GitHub, Amazon kaj X ne donas ID-ĵetonon de uzanto, do Rattle demandus al ilia API, kiu ensalutis. Amazon kaj LinkedIn dokumentas neniun manieron, per kiu aplikaĵo povus nuligi sian ensaluton. La laboro estas spurata en #70. Fontoj: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Ĉipoj, Python kaj PyTorch: kompili kaj ruli**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

La mallongaj vortoj nomas la ilon de la produktanto, kiun Rattle uzas. Python kaj PyTorch ne estas ĉipoj: iliaj kolumnoj diras, kiel la afero atingas la kodon skribitan por ĝi. RISC-V estas procesoro, do programoj ruliĝas sur ĝi rekte kaj nenio estas kopiata al ĝi. La laboro estas spurata en #22 por GPU-oj, #24 por TPU, Trainium kaj Inferentia, #14 por RISC-V kaj #26 por Python kaj PyTorch. Fontoj: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Ĉipoj, Python kaj PyTorch: kalkulado, modeloj kaj pluraj ĉipoj**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium kaj Inferentia ne publikigas instrukciaron, do Rattle atingas ilin per StableHLO kaj iliaj propraj kompililoj. Fontoj: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch sur Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Ĉipoj, Python kaj PyTorch: iloj, testoj kaj pruvoj**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

La kompililo, pelilo kaj ĉipo de la produktanto estas fidataj, ne pruvitaj.

**Tra la tuta stako**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Lingvo: ĉiuj funkcioj**

**Preta**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Venonta**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Ne planita**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Kerna biblioteko: ĉiuj funkcioj**

**Preta**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Venonta**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Kompililo: ĉiuj funkcioj**

**Preta**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Venonta**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Ne planita**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Pruvoj: ĉiuj funkcioj**

**Preta**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Venonta**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Iloj: ĉiuj funkcioj**

**Preta**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Venonta**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Back-end kaj servilo: ĉiuj funkcioj**

**Preta**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Venonta**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Nubo kaj infrastrukturo: ĉiuj funkcioj**

**Preta**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Venonta**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, akceliloj kaj Python: ĉiuj funkcioj**

**Preta**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Venonta**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Bonaj lokoj por helpi

| Areo | Ekzemploj | Ĉu necesas konstrui Rattle? |
|---|---|---|
| Dokumentaro | Tajperaroj, neklaraj paŝoj, pliaj ekzemploj en la gvidilo | Ne |
| Iloj de AnTT | `antt-lsp`, formatilo, erarmesaĝoj | Ne, AnTT konstruiĝas per Cargo |
| Mac | Konstruu kaj kaŝmemoru AnTT sur Apple silicon: [kiel](../../antt/docs/building-on-macos.md) | Ne |
| Pruvoj kaj ekzemploj | Novaj kontrolitaj programoj en la [ekzemploj](../../rattle/examples) | Jes |
| Kompililo kaj biblioteko | Erardiagnozoj, bibliotekaj funkcioj kun kontraktoj | Jes |
| Esplorado | La [malfermaj demandoj](../../README.md#open-questions) sube | Unue malfermu problemraporton |

Sur Mac, komencu per [AnTT](../../antt/docs/building-on-macos.md): ĝi konstruiĝas en malpli ol dek minutoj. La plena kompililo de Rattle konstruiĝas sur x86-64 Linux kaj bezonas horojn; sur Mac, x86-64 Linux en virtuala maŝino funkcias. La celoj estas Linux, macOS, Windows, iOS, Android, la reto, ARM64, RISC-V kaj GPU-oj. La [vojmapo](../../ROADMAP.yaml) havas spurproblemon por ĉiu.

## Kiel ni laboras

- Ĉiuj kontribuoj estas bonvenaj, kiu ajn aŭ kio ajn skribis ilin. Se LLM helpis, diru tion. La PR-ŝablono demandas.
- Vi respondecas pri via PR. Estu preta klarigi ĝin.
- AnTT kontrolas la pruvojn, do pruvo, kiu sukcesas, validas, kiel ajn ĝi estis skribita.
- Ŝanĝoj al la [fidata bazo](../../CONTRIBUTING.yaml) ricevas zorgan homan revizion, ĉar eraro tie povas tralasi falsan pruvon.
- Estu afablaj. Multaj ĉi tie estas novaj al formala kontrolado. La [komunumaj normoj](../../.github/CODE_OF_CONDUCT.md) diras, kion ni volas vidi, kion ni ne volas, kaj kiel informi nin, kiam io misiras.

---

*La cetero de ĉi tiu README venas de la fontprojekto kaj priskribas Rattle, kiel Anthropic publikigis ĝin.*

> [!WARNING]
> Rattle ne estis sekureca-revizie kontrolita kaj ne estu uzata por disponigo aŭ por kontroli nefidindan aŭ malican kodon.

Rattle estas Rust-simila lingvo kun dependaj tipoj, kun la jenaj celoj:

- **Korekteco**: Rattle permesas kontroli ĝeneralajn programojn de komenco ĝis fino, ĝis la bajtoj de rulebla dosiero sur la celprocesoro. Tio inkluzivas memorsekurecon per invariantoj, sed etendiĝas ĝis pruvado de funkcia korekteco de grandaj programoj, kaj klare deklaras siajn supozojn pri la medio.
- **Rapida kompilado**: Rattle celas 10-oble pli rapidajn debug-konstruojn ol Rust kaj rapidajn pliigajn konstruojn, sub 100ms de redakto ĝis duuma dosiero en pliiga reĝimo.
- **Rapidaj duumaj programoj**: Rattle povas esprimi rezonadon kiel Rust kaj taŭgas por malaltnivela sistema programado, de operaciumaj kernoj kaj peliloj ĝis lingvaj rultempoj kaj distribuitaj sistemoj. Ĝi havas plene kontrolitan, mem-gastigantan O3 back-end, kiu konkurencas kun LLVM O3.

Rattle estas farita, por ke eblu konstrui praktikajn, ĝeneralcelajn sistemojn kun fortaj garantioj de korekteco kaj malgranda fidata kodbazo. Rattle estas dezajnita por grandiĝi al grandaj kodbazoj kaj al kreskantaj kapabloj de modeloj, kie pli inteligentaj modeloj povas helpi aŭtomate pruvi tre komplikajn realigojn. Ni kredas, ke kiam LLM-oj skribas la plej multon de la kodo, formala kontrolado de programoj estas esenca teknologio por konstrui ĝustajn kaj sekurajn sistemojn.

Ĉi tiu deponejo enhavas plurajn ĉefajn komponantojn:

| Dosierujo | Enhavo |
|---|---|
| [`rattle/`](../../rattle/README.md) | La lingvo Rattle: kompililo, programlogiko, kerna biblioteko kaj ekzemploj |
| [`antt/`](../../antt/README.md) | AnTT, la dependtipa logiko kaj pruvasistanto por specifoj kaj pruvoj |
| [`x86-model/`](../../x86-model/README.md) | Formala modelo de la x86-procesoro kaj de la Linux-interfaco en Lean kaj AnTT |

## Superrigardo

Funkcioj de Rattle estas komentitaj per kontraktoj `requires` kaj `ensures`, deklaritaj en AnTT. Ekzemple, ĉi tiu alirfunkcio de [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) ne kontrolas limojn, ĉar ĉiu vokanto pruvas, ke la indekso estas ene de la limoj.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle havas plene difinitan formalan semantikon sur MIR, intera prezento de la kompililo, kaj funkciaj specifoj estas levitaj al pruvdevoj sur MIR. La kompililo poste malaltigas MIR al ruleblaj dosieroj por x86 Linux per siaj kontrolitaj back-end-oj, el kiuj ĉiu devas pruvi, ke ĝi konservas la semantikon de la fontprogramo. Ĉar la surfaca lingvo ankoraŭ ne havas difinitan semantikon, oni fidas, ke la front-end kompilas la Rattle-fonton al MIR.

La kompililo mem estas [praŝargita rekte el AnTT](../../rattle/README.md#bootstrapping). Pli en nia [minacmodelo](../../rattle/docs/THREAT_MODEL.md).

## Demonstraĵoj

### Rattle

- [Kontrolita kompililo](../../rattle/examples/exprc/README.md) de eta esprimlingvo al rulebla x86-dosiero. Ĝia specifo estas simpla interpretilo, kaj ĝia teoremo estas unu linio: se Linux ŝargas kaj rulas la bajtojn, kiujn ĝi eligas, ili presas tion, kion redonas la interpretilo.
- [Kontrolita zlib](../../rattle/examples/zlib/README.md), kiu malkunpremas plenajn dosierojn proksimume 1.5-oble pli rapide ol libdeflate, la plej rapida nekontrolita biblioteko en niaj komencaj komparmezuroj. Tri realigoj plenumas la saman specifon de 500 linioj, kaj eĉ la enlinia AVX-512-asemblo estas pruvita.
- [Kontrolita radiospurilo](../../rattle/examples/ray_tracer/README.md): pruvita de la fiziko super reelaj nombroj ĝis glitkomo, SIMD kaj fadenoj. Ĝia specifo pruveble alproksimiĝas al la bildiga ekvacio, kaj la realigo konkurencas kun industriaj radiospuriloj sur milionoj da formoj (komencaj rezultoj).

### AnTT

- [Preskaŭ la tuta Lean Mathlib](../../antt/mathlib/README.md) kiel AnTT-biblioteko: pli ol 230,000 teoremoj tradukitaj kaj kontrolitaj.
- [Ekzistanta Lean-pruvo de la vastigita Riemann-hipotezo](../../antt/mathlib/README.md), bazita sur la pruvo de Levent Alpöge, formaligita kun Claude, estas tradukita al AnTT-pruvtermo de 1.4 GB kaj kontrolita. La sama kontrolilo, kiu kontrolas viajn Rattle-programojn, skaliĝas ĝis esplora matematiko. Notu, ke ĉi tiu pruvo ankoraŭ ne trapasis fakulan revizion.

### Formala modelo de la x86-procesoro

- [Linux startas ene de la modelo](../../x86-model/x86-examples/README.md), de restarigo ĝis ŝelo sur kvar procesoroj. Ĝi eĉ povas starti duan Linux ene de virtuala maŝino. La modelo estas rulebla (en Lean) kaj sufiĉe kompleta por ruli realan kernon.
- [Kompletaj programoj de uzantspaco](../../x86-model/x86-examples/README.md) kiel GCC, Python, Java kun JIT, nginx kaj Doom funkcias. Eĉ Lean funkcias ene de la modelo kaj kontrolas pruvojn pri la modelo mem, rulante en ĝi.
- Lean-analogo de la Rattle-demonstraĵo, [kontrolita kompililo por eta esprimlingvo en Lean](../../x86-model/x86-demo/README.md), montras, kiel programoj estas pruvataj kontraŭ la modelo.

## Unuaj paŝoj

- Por skribi sistemojn en Rattle, [konstruu la kompililon](../../rattle/README.md#building-from-source) kaj legu la [gvidilon](../../rattle/docs/GUIDE.md).
- Por lerni AnTT, legu la [enkondukon](../../antt/docs/primer.md).
- Por labori kun AI-modelo, donu al ĝi la [skills](../../skills). Ili sekvas la normon Agent Skills, do ili povas esti kopiitaj en la dosierujon de skills de via ilo.
- Por ruli duuman dosieron sur la modelo de x86-procesoro, sekvu ĝiajn [instrukciojn por konstruado](../../x86-model/README.md#building) kaj vidu la [demonstrajn programojn](../../x86-model/x86-examples/README.md).

## Sekurecaj notoj

La [minacmodelo](../../rattle/docs/THREAT_MODEL.md) listigas la fidatan bazon kaj konatajn mankojn. La [README de AnTT](../../antt/README.md#trusted-base) priskribas la fidatan bazon de la pruvkontrolilo.

- AnTT kaj Rattle ambaŭ havas konatajn mankojn kaj verŝajne pliajn. Bonvolu uzi neniun en produktado.
- La nuna praŝarga ilaro de Rattle dependas de nekontrolita AnTT, kiu dependas de la ilaro de Rust. Ĉar la rulebla dosiero `rattle` statike ligas AnTT kaj musl, la teoremoj pri la kompililo de Rattle ne precize validas por ĝi.
- Niaj pruvoj finiĝas ĉe modelo de x86 kaj Linux, pri kiu ne estas pruvite, sed nur testite, ke ĝi fidelas al la realaj. Ĝi faras supozojn pri la medio, kiujn nenio kontrolas dum rulado. Ekzemple, ĝi supozas, ke la procesoro kaj kerno estas sencimaj, neniu sencimigilo estas alfiksita, kaj neniu (inkluzive de la programo mem) skribas en ĝian memoron per `/proc`. Vidu la [superrigardon de la minacmodelo](../../rattle/docs/THREAT_MODEL.md#the-machine) kaj la plenajn listojn de supozoj por [Linux](../../x86-model/x86-user/docs/CLAIM.md) kaj la [procesoro](../../x86-model/x86/docs/CLAIM.md).
- Kontrolado ne protektas vin kontraŭ malamika konstrudosiero aŭ falsita kaŝmemoro. Ne dividu kaŝmemoron de AnTT aŭ Bazel kun homoj aŭ taskoj, al kiuj vi ne fidas.
- Rattle donas neniun garantion pri programo konstruita sen pruvoj.
- La skriptoj en `tools` kaj `tests` estas nur por fidataj enigoj.

## Malfermaj demandoj

- **Efikoj**: specifoj povas diri, kiujn sistemvokojn funkcio faras, kaj ĉu ĝi povas paniki aŭ ne finiĝi, sed ĉiu aserto havas propran mekanismon. Ĉu eblas unuigi ilin en la surfaca lingvo per efiksistemo?
- **Legeblo de specifoj**: kiel fari specifojn kompreneblaj al legantoj, kiuj ne konas AnTT? Kaj kiel desegni "sukcesfoson" por akceptado de taktikoj?
- **Pruvi liberecon de blokiĝo kun stako- kaj amasplenigo**: la semantiko de Rattle modelas troon de stako kaj amaso, sed ankoraŭ ne donas manieron ekskludi ĝin. Kiel rimedlimoj aperu en specifoj, kaj kiel transdoni ilin al optimuma back-end?
- **Pruvi vivecon kaj konstantan tempon**: finiĝon eblas pruvi, sed ne eblas montri vivecon aŭ sekurecajn ecojn, kiuj koncernas tempon kaj flankajn kanalojn.
- **Pruvi FFI**: vokoj al C ricevas specifon deklaritan kiel aksiomo, kaj neniu teoremo kovras la rezultan ruleblan dosieron. Ĉu ekzistas malpeza maniero konekti teoremojn trans lingvoj?
- **Rattle por kernoprogramado**: Rattle bone taŭgas por fidinda kernoprogramado, sed bezonas memstaran celon, aparataran modelon kaj asemblajn ŝtipojn, kiuj ne sekvas vokkonvenciojn.
- **Pliaj celoj**: kiel ni pruvu bibliotekajn crate-ojn tra pluraj konstruagordoj kaj operaciumoj? Nuntempe nur x86-64 Linux sen glibc estas subtenata.
- **Skaligi kontroladon**: nuntempe Rattle kontrolas ununuran uzantspacan protokolon de Linux. Kiel ni skaligu al teoremoj pri grandaj distribuitaj sistemoj?
- **Iom-post-ioma adopto**: kiel faciligi la iom-post-ioman adopton de Rattle en ekzistantan grafon de Rust-crate-oj, kaj el aliaj ekosistemoj kiel JavaScript, JVM kaj .NET?
- **Ilaro kaj pakaĵadministrado**: Rattle nuntempe supozas aranĝon similan al monodeponejo administrata de Bazel kaj ne havas pakaĵregistrejon.

## Dankesprimoj

Rattle baziĝas sur jardekoj da laboro de la komunumo de programlingvoj. Plej multe ni ŝuldas al:

- **Rust**: la sintakso, tipsistemo, MIR kaj kerna biblioteko de Rattle sekvas Rust, kaj nia borrow checker sekvas Polonius. Nia dezajno de pinglado devenas de la verkoj de withoutboats, precipe Pinned Places (withoutboats, 2024).
- **RustBelt kaj ĝiaj posteuloj**: nia programlogiko baziĝas sur Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) kaj ĝia etendaĵo (Gäher et al., OOPSLA 2026), kaj Nola (Matsushita et al., PLDI 2025).
- **Semantiko**: nia semantiko de MIR apogiĝas sur MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) kaj VIP (Lepigre et al., POPL 2022).
- **Finiĝo kaj libereco de blokiĝo**: ni sekvas Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) kaj Ghost Signals (Reinhard et al., CAV 2021).
- **Kontrolita kompilado**: niaj back-end-pruvoj sekvas la artikolojn pri CompCert (Leroy, CACM 2009) kaj Concurrent CompCert (Cuellar et al., Princeton TR 2020), kaj Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Kompililo kaj rultempo**: ni adoptis la aliron de Swift al ĝeneralaj tipoj, multajn optimumigojn de LLVM, la daten-orientitan dezajnon de la kompililo de Zig kaj la dezajnon de la asignilo Mimalloc (Leijen et al., APLAS 2019).
- **Tiplogiko**: AnTT realigas kartezian kuban tipteorion (Angiuli et al., MSCS 2021) kun pli altaj induktaj tipoj (Cavallo et al., POPL 2019). Ĝi baziĝas sur cooltt, redtt, Agda kaj la cctt kaj smalltt de András Kovács, kaj ĝiaj bibliotekoj sekvas Lean kaj Mathlib.
- **Modelado de procesoro kaj memoro**: ni realigas norman nedeterminisman operacian semantikon, kiu priskribas x86-procesoron. La semantiko de instrukcioj baziĝas sur la manlibroj de Intel kaj AMD, kaj sur sintezo el observitaj testdatumoj kiel Stratified Synthesis (Heule et al., PLDI 2016). Ni modelas la memoron x86-TSO (Sewell et al., CACM 2010).

Por la plena listo, vidu la [rilatajn laborojn de Rattle](../../rattle/RELATED_WORK.md), la [referencojn de AnTT](../../antt/docs/sources.md) kaj [notice](../../NOTICE).

## Dankon

Dankon, [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) kaj [Latchkey](https://latchkey.dev), pro la subteno al Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Permesilo

Copyright 2026 Anthropic PBC

Krom se `NOTICE` aŭ la permesilo de dosiero aŭ dosierujo diras alie, la kodo estas sub [Apache License 2.0](../../LICENSE). [`NOTICE`](../../NOTICE) listigas sciigojn pri laboro de triaj partioj.
