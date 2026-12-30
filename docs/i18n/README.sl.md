# Open Rattle: odprtokodni Rattle, h kateremu lahko prispevate

<!-- intro:start -->
Open Rattle je skupnostni odprtokodni fork Rattle, Rustu podobnega programskega jezika, katerega programi nosijo strojno preverjene dokaze.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Sponzorji:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Postanite sponzor →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Dobrodošli!** Open Rattle je skupnostni odprtokodni fork jezika [Rattle](https://github.com/anthropics/rattle), Rustu podobnega jezika družbe Anthropic, katerega programi imajo strojno preverjene dokaze. Izvorni projekt je raziskovalni predogled, ki ne sprejema prispevkov. Mi jih sprejemamo: od ljudi, od agentov UI in od ljudi, ki delajo z agenti. Splet: [openrattle.org](https://openrattle.org/). Klepet: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Paketi: [crates.openrattle.org](https://crates.openrattle.org/) jih navaja; vsakdo lahko [objavi svojega](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Financiranje zagotovljeno: Open Rattle je popolnoma vzdržen za naslednji dve leti.** Vsak pull request je pregledan in dobi odločitev v 24 urah.

**Ste našli varnostno luknjo ali napačen dokaz, ki uspe? [Prijavite ga tukaj zasebno](https://github.com/openrattleorg/rattle/security/advisories/new).** Poročilo lahko pošlje vsak račun GitHub in ni vam treba najprej vprašati nas. Vidijo ga le vzdrževalci. Zanj ne odpirajte javne zadeve.

Kar pošljite kateri koli issue ali pull request. Za pošteno napako nikoli nikogar ne prepovemo, le za namerno zlonamerno kodo. Združimo večino prispelega in delamo hitro, zato se prispevki tu hitro nabirajo. Zapiski vzdrževalcev (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` in `reviews/`) so javni, zato se lahko vaša UI iz njih uči. Anthropic in OpenAI imata programe, ki odprtokodnim prispevkarjem dajejo brezplačne pakete Claude in Codex: vaše delo tukaj lahko podpre vašo prijavo.

**Preden odprete pull request, zaženite preverjanja:** naredite commit, zaženite `python3 tools/check.py`, popravite, kar javi, in izpisano vrstico prilepite v opis PR: izjavlja, da so vaša preverjanja zelena. Brez nje ali z rdečim rezultatom se CI ne zažene, PR-ja ni mogoče združiti in bot vam ga vrne. Ukaz izbere preverjanja glede na to, kaj ste spremenili, in izpiše, česa vaš računalnik ni mogel zagnati. Poštena napaka je v redu, saj ne bo prišla skozi: CI znova preveri vsak pull request in nič se ne združi, dokler ne uspejo vsa preverjanja. Ko kakšno spodleti, ga vi ali vaša UI popravite in pošljete znova; vzdrževalci ga ne popravijo namesto vas. Glavni vzdrževalec zažene CI na pull requestu, ki se dotakne jedra, in ga pregleda.

> [!NOTE]
> Open Rattle ni povezan z družbo Anthropic in ga ta ne podpira. »Rattle« je ime izvornega projekta družbe Anthropic. Ta fork vodijo njegovi prispevkarji, naše spremembe izvirnih datotek pa so v zgodovini Git.

## Začnite tukaj

| Ste | Začnite z |
|---|---|
| Novi v Rattle | [Vodnik](../../rattle/docs/GUIDE.md), nato [uvod v AnTT](../../antt/docs/primer.md) |
| Iščete delo | Poglejte [ROADMAP.yaml](../../ROADMAP.yaml) za vrstni red in [odprte pull requeste](https://github.com/openrattleorg/rattle/pulls), da ne boste delali dvojnega dela |
| Pripravljeni prispevati | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): kako sprememba pride noter |
| Iščete velik cilj | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, splet, RISC-V, ARM64, GPU |
| Kako se sprejemajo odločitve | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) in [MAINTAINERS](../../MAINTAINERS) |
| Agent UI (ali ga vodite) | [AGENTS.md](../../AGENTS.md) in [skills](../../skills), nato CONTRIBUTING.yaml |
| Imate PR za izvorni projekt | Odprite ga tukaj. Z veseljem ga pregledamo |
| Ste našli varnostno luknjo | [Prijavite jo zasebno](https://github.com/openrattleorg/rattle/security/advisories/new), ni treba najprej vprašati |
| Imate vprašanje ali idejo | [Odprite zadevo](https://github.com/openrattleorg/rattle/issues/new) |

### Zemljevid repozitorija

- **Koda:** [`rattle/`](../../rattle/README.md) vsebuje jezik, prevajalnik in standardno knjižnico; [`antt/`](../../antt/README.md) je preverjevalnik dokazov; [`stack/`](../../stack/README.md) je sklad za spletne aplikacije. Njegovo kazalo crates pokaže, kaj kateri počne in od česa je odvisen.
- **Dokumentacija:** [Vodnik po jeziku](../../rattle/docs/GUIDE.md) je v `rattle/docs/`. Korenski [`docs/`](../../docs/templates/project-yaml/README.md) vsebuje predloge YAML projekta; [`stack/docs/`](../../stack/docs/README.md) je orodje, ki ustvarja strani API.
- **Stanje:** Začnite s [kazalom crates](../../stack/README.md) ali [podporo platform](../../README.md#platform-support) za to, kaj deluje zdaj. [PLAN](../../PLAN.yaml) navaja trenutne cilje, [TODO](../../TODO.yaml) konkretne odprte naloge, [ROADMAP](../../ROADMAP.yaml) pa dolgoročne platformne cilje.

## Preizkusite v desetih minutah

AnTT, preverjevalnik dokazov, se gradi s Cargo na Linuxu in na Macih z Apple siliconom. Potrebujete Git in [rustup](https://rustup.rs); prvi zagon `cargo` namesti pripeto orodno verigo.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Zadnji ukaz preveri standardno knjižnico AnTT. Njegova zadnja vrstica mora povedati, koliko deklaracij je sprejetih, in `0 not`. Zdaj lahko spremenite dokaz v `antt/lib` in ga znova preverite. [Gradnja AnTT na macOS](../../antt/docs/building-on-macos.md) ima podrobnosti, [uvod](../../antt/docs/primer.md) pa uči jezik. Prevajalnik Rattle se gradi dlje, na x86-64 Linuxu: glejte [gradnjo iz izvorne kode](../../rattle/README.md#building-from-source).

## Vaš prvi pull request

| Korak | Kaj storiti |
|---|---|
| 1. Izberite nekaj majhnega | Tipkarska napaka, nejasen korak v dokumentu ali [dobra prva zadeva](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork in veja | Naredite fork repozitorija na GitHubu in ustvarite vejo, poimenovano po spremembi |
| 3. Naredite spremembo | Ena tema. Commit, `python3 tools/check.py` in popravite, kar javi (obvezno) |
| 4. Odprite pull request | V `main`. Prilepite izpisano vrstico v predlogo in povejte, kateri model UI je pomagal |
| 5. Preberite odgovor | Sledijo preverjanja in pregled. Popravite in pošljite znova; združi se, ko vse uspe |

## Primerjava Open Rattle

Vsi forki Rattle po lastnih commitih. Statistično opravilo v [`tools/site-stats`](../../tools/site-stats) vsakih nekaj minut znova prešteje in nariše to tabelo; kliknite za isto tabelo v besedilu.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Kaj smo dodali izvornemu Rattle

Open Rattle izhaja iz [Rattle družbe Anthropic](https://github.com/anthropics/rattle) in ohranja vse, kar je ta imel. Tabela šteje dokončane funkcije obeh; je tudi na [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Šteto po našem seznamu funkcij, načrtovanih ali ne. Večina tega, kar smo dodali, je testirana, ne pa še dokazana.

<!-- original:end -->

## Podpora platform

Koliko Rattle je dokončanega: 25/150 pomeni, da je dokončanih 25 od 150, polno štetje pa je zeleno. Vsaka funkcija ima svojo vrstico in kontrolne točke: tabela UI prikaže vsak klik, tipko in meni na vsaki platformi, seznami pod njo pa navedejo test za vsako dokončano funkcijo; [ROADMAP.yaml](../../ROADMAP.yaml) razloži ravni dokazov od A1 do A3. Iste tabele so na [openrattle.org](https://openrattle.org/#support). Obe sta zgrajeni iz [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) na veji `main` in ji sami sledita: funkcija pozeleni nekaj minut po združitvi pull requesta, ki jo dokonča.

<!-- support:start -->

🟢 Končano: vse kontrolne točke izpolnjene · 🟡 V delu: 25/150 pomeni 25 od 150 končanih · 🔴 Ni načrtovano · ⚪ Se ne uporablja

**Operacijski sistemi in procesorji**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Frontend in UI: vsaka funkcija na vsaki platformi**

**Koliko deluje, prešteto**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Miška, sledilna ploščica in pisalo**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPadi ter telefoni in tablice Android sprejmejo miško ali sledilno ploščico kot računalnik; iPhone pokaže kazalec le prek nastavitve AssistiveTouch. Viri: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Zasloni na dotik**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS je tu, ker so se Maci z zaslonom na dotik začeli prodajati novembra 2026; na drugih Macih te vrstice zahtevajo iPad, povezan prek Sidecar. Viri: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Tipkovnica, besedilo in odložišče**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Bližnjice v aplikaciji delujejo tudi na iPhonu, iPadu in Androidu s strojno tipkovnico. Globalne, ki delujejo, ko je spredaj druga aplikacija, so za namizne sisteme: za iOS nismo našli klica zanje, na Androidu pa tipke, namenjene drugim aplikacijam, vidi le storitev za dostopnost. Viri: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Polja obrazcev**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Drsenje in postavitev**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Meniji, pogovorna in pojavna okna**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Pripravljene komponente**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Videz, predstavnost in animacija**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Dostopnost in jeziki**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Komponente**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Signali in stanje**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Asinhrono delo in časovniki**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Strani in usmerjanje**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Spletne strani**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Strežniške funkcije**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Aplikacije na računalniku ali telefonu**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPadi in Android prav tako odpirajo več oken ene aplikacije, iPadOS 26 pa aplikacijam daje menijsko vrstico. Vibriranje vključuje spletni Vibration API (ne v vsakem brskalniku), sledilne ploščice Mac in naprave Windows, ki ga imajo. Viri: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Orodja za razvijalce**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Infrastruktura: poganjanje in uvajanje**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Infrastruktura: shramba, podatkovne baze, čakalne vrste in UI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Infrastruktura: ima jo le en ponudnik**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Prijava, računi in shranjevanje v oblak**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a pomeni, da dokumentacija ponudnika take storitve ne navaja. GitHub, Amazon in X ne izdajajo ID žetona za uporabnika, zato bi Rattle njihov API vprašal, kdo se je prijavil. Amazon in LinkedIn ne dokumentirata načina za preklic dostopa iz programa. Delo se spremlja v #70. Viri: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Čipi, Python in PyTorch: prevajanje in zagon**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Drobne besede imenujejo proizvajalčevo orodje, ki bi ga Rattle uporabil. Python in PyTorch nista čipa: njuna stolpca povesta, kako ista stvar doseže kodo, napisano v njiju. RISC-V je procesor, zato programi tečejo neposredno na njem in se vanj nič ne kopira. Delo se spremlja v #22 za GPU, #24 za TPU, Trainium in Inferentia, #14 za RISC-V ter #26 za Python in PyTorch. Viri: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Čipi, Python in PyTorch: matematika, modeli in veliko čipov**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium in Inferentia ne objavljajo svojih naborov ukazov, zato jih Rattle doseže prek StableHLO in njihovih prevajalnikov. Viri: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Čipi, Python in PyTorch: orodja, testi in dokazi**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Proizvajalčevemu prevajalniku, gonilniku in čipu se zaupa, niso dokazani.

**Po celotnem skladu**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Jezik: vsaka funkcija**

**Končano**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**V delu**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Ni načrtovano**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Standardna knjižnica: vsaka funkcija**

**Končano**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**V delu**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Prevajalnik: vsaka funkcija**

**Končano**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**V delu**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Ni načrtovano**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Dokazi: vsaka funkcija**

**Končano**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**V delu**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Orodja: vsaka funkcija**

**Končano**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**V delu**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend in strežniki: vsaka funkcija**

**Končano**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**V delu**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Oblak in infrastruktura: vsaka funkcija**

**Končano**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**V delu**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, pospeševalniki in Python: vsaka funkcija**

**Končano**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**V delu**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Kje pomagati

| Področje | Primeri | Je treba zgraditi Rattle? |
|---|---|---|
| Dokumentacija | Tipkarske napake, nejasni koraki, več primerov v vodniku | Ne |
| Orodja AnTT | `antt-lsp`, oblikovalnik, sporočila o napakah | Ne, AnTT se gradi s Cargo |
| Mac | AnTT se gradi in predpomni na Apple siliconu: [kako](../../antt/docs/building-on-macos.md) | Ne |
| Dokazi in primeri | Novi preverjeni programi med [primeri](../../rattle/examples) | Da |
| Prevajalnik in knjižnica | Diagnostika, funkcije knjižnice s pogodbami | Da |
| Raziskave | [Odprta vprašanja](../../README.md#open-questions) spodaj | Najprej odprite zadevo |

Na Macu začnite z [AnTT](../../antt/docs/building-on-macos.md): zgradi se v približno desetih minutah. Celotni prevajalnik Rattle se gradi na x86-64 Linuxu in traja ure; na Macu pomaga navidezni računalnik z x86-64 Linuxom. Cilji so Linux, macOS, Windows, iOS, Android, splet, ARM64, RISC-V in GPU. [Načrt razvoja](../../ROADMAP.yaml) ima za vsakega zadevo za sledenje.

## Kako delamo

- Vsak prispevek je dobrodošel, ne glede na to, kdo ali kaj ga je napisal. Povejte, ali je pomagal LLM. Predloga PR vpraša.
- Za svoj PR ste odgovorni vi. Bodite ga pripravljeni razložiti.
- Dokaze preverja AnTT, zato dokaz, ki uspe, drži, ne glede na to, kako je bil napisan.
- Spremembe v [zaupanja vredni osnovi](../../CONTRIBUTING.yaml) dobijo skrben človeški pregled, saj lahko ena napaka tam spusti skozi napačne dokaze.
- Bodite prijazni. Mnogi so tu novi v formalni verifikaciji. Naša [pravila skupnosti](../../.github/CODE_OF_CONDUCT.md) povedo, kaj radi vidimo, kaj izpustiti in kako nam sporočiti, ko kaj ni v redu.

---

*Preostanek tega README je iz izvornega projekta in opisuje Rattle, kot ga je izdal Anthropic.*

> [!WARNING]
> Rattle ni bil varnostno revidiran, zato ga ne smete uporabljati za uvajanje ali preverjanje nezaupanja vredne ali zlonamerne kode.

Rattle je Rustu podoben jezik z odvisnimi tipi z naslednjimi cilji:

- **Pravilnost**: Rattle omogoča verifikacijo splošnonamenskih programov od začetka do konca, do bajtov izvedljive datoteke na ciljnem procesorju. Privzeto vključuje varnost pomnilnika, a seže do dokazov funkcionalne pravilnosti velikih sistemov in jasno navaja predpostavke o okolju.
- **Hitro prevajanje**: Rattle cilja na 10-krat hitrejše debug gradnje kot Rust in hitre inkrementalne gradnje, pod 100ms od urejanja do binarne datoteke v inkrementalnem načinu.
- **Hitre binarne datoteke**: Rattle je tako izrazen kot Rust in primeren za nizkonivojsko sistemsko programiranje, od jeder OS in gonilnikov do izvajalnih okolij jezikov in porazdeljenih sistemov. Ima popolnoma verificiran, sam s seboj preveden O3 backend, ki je konkurenčen LLVM O3.

Rattle smo zgradili, da omogoči razvoj zmogljivih splošnonamenskih programov z močnimi jamstvi pravilnosti in razmeroma majhno zaupanja vredno osnovo. Njegova zasnova naj bi se skalirala na velike kodne baze in z naraščajočo inteligenco modelov, kjer pametnejši modeli pomagajo mehanizirati dokaze vse bolj zapletenih implementacij. Verjamemo, da je formalna verifikacija programov ključna tehnologija za pravilen in varen razvoj programske opreme, ko večino kode pišejo LLM.

Ta repozitorij vsebuje več glavnih artefaktov:

| Mapa | Vsebina |
|---|---|
| [`rattle/`](../../rattle/README.md) | Jezik Rattle: prevajalnik, programska logika, standardna knjižnica in primeri |
| [`antt/`](../../antt/README.md) | AnTT, teorija odvisnih tipov in dokazovalni pomočnik, v katerem se pišejo pogodbe in dokazi |
| [`x86-model/`](../../x86-model/README.md) | Formalni model procesorjev x86 in procesov Linux v Lean in AnTT |

## Pregled

Funkcije Rattle so označene s pogodbami `requires` in `ensures`, izraženimi v AnTT. Ta dostop do [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) na primer nima preverjanja mej, ker vsak klicatelj dokaže, da je indeks v mejah.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle ima popolnoma določeno formalno semantiko nad svojim MIR, vmesno predstavitvijo prevajalnika, pogodbe funkcije pa se dvignejo v dokazne obveznosti nad njenim MIR. Prevajalnik nato MIR spusti v izvedljivo datoteko x86 Linux prek verificiranih backendov, vsak pa mora dokazati, da ohranja semantiko izvirnega programa. Ker površinski jezik še nima določene semantike, se prevodu izvorne kode Rattle v MIR zaupa. 

Sam prevajalnik je [zagnan neposredno iz AnTT](../../rattle/README.md#bootstrapping). Več v [modelu groženj](../../rattle/docs/THREAT_MODEL.md).

## Predstavitve

### Rattle

- [Verificiran prevajalnik](../../rattle/examples/exprc/README.md) iz majhnega jezika izrazov v izvedljive datoteke x86. Njegova specifikacija je le interpreter, izrek pa ima eno vrstico: ko Linux naloži in zažene izdane bajte, izpišejo, kar vrne interpreter.
- [Verificiran zlib](../../rattle/examples/zlib/README.md), ki razširja cele datoteke približno 1.5-krat hitreje kot libdeflate, najhitrejša neverificirana knjižnica v naši predhodni meritvi. Tri implementacije izpolnjujejo isto 500-vrstično specifikacijo, dokazan pa je tudi vgrajeni zbirnik AVX-512.
- [Verificiran sledilnik žarkov](../../rattle/examples/ray_tracer/README.md), dokazan od fizike nad realnimi števili do plavajoče vejice, SIMD in niti. Njegova specifikacija dokazljivo konvergira k enačbi upodabljanja, implementacija pa se kosa z industrijskimi sledilniki žarkov na milijonih oblik (predhodno).

### AnTT

- [Skoraj ves Mathlib iz Lean](../../antt/mathlib/README.md) kot knjižnica AnTT: več kot 230 000 izrekov, prevedenih in preverjenih.
- [Obstoječi dokaz posplošene Riemannove hipoteze v Lean](../../antt/mathlib/README.md), ki temelji na dokazu Leventa Alpögeja s Claude, prenesen v 1.4 GB dokaznih členov AnTT in preverjen. Isti preverjevalnik, ki verificira vaše programe Rattle, se skalira na raziskovalno matematiko. Pozor, ta dokaz še ni šel skozi strokovno recenzijo.

### Formalni model procesorja x86

- [Linux se zažene na modelu](../../x86-model/x86-examples/README.md), od ponastavitve do lupine na štirih procesorjih. Zmore zagnati tudi drugi Linux v navideznem računalniku. Model je izvedljiv (v Lean) in dovolj popoln za pravo jedro.
- [Celotne uporabniške aplikacije](../../x86-model/x86-examples/README.md), kot so GCC, Python, Java z JIT, nginx in Doom, tečejo. Tudi Lean teče na modelu, kjer preveri dokaz o modelu, medtem ko sam teče na njem.
- [Verificiran prevajalnik majhnega jezika izrazov v Lean](../../x86-model/x86-demo/README.md), dvojnik tistega v Rattle, pokaže, kako dokazovati programe glede na model.

## Začetek

- Če želite pisati programe Rattle, [zgradite prevajalnik](../../rattle/README.md#building-from-source) in preberite [vodnik](../../rattle/docs/GUIDE.md).
- Če se želite učiti AnTT, preberite [uvod](../../antt/docs/primer.md).
- Za delo z modelom UI mu dajte [skills](../../skills). So v obliki Agent Skills, zato jih lahko skopirate v mapo skills svojega orodja.
- Za zagon binarnih datotek na modelu procesorja x86 sledite [vodniku za gradnjo](../../x86-model/README.md#building) in poglejte [primere aplikacij](../../x86-model/x86-examples/README.md).

## Varnostni premisleki

[Model groženj](../../rattle/docs/THREAT_MODEL.md) navaja zaupanja vredno osnovo in znane luknje. [README AnTT](../../antt/README.md#trusted-base) opisuje zaupanja vredno osnovo preverjevalnika.

- AnTT in Rattle imata znane luknje in morda jih je več. Nobenega ne uporabljajte v produkciji.
- Zagonska veriga orodij Rattle je odvisna od AnTT, ki še ni verificiran in sam uporablja verigo orodij Rusta. Izreki o prevajalniku Rattle se ne prenesejo strogo na izvedljivo datoteko `rattle`, ker ta statično povezuje AnTT in musl.
- Naši dokazi se ustavijo pri modelu x86 in Linuxa, katerega ujemanje z resničnima je testirano, ne dokazano. Model ima predpostavke o okolju in med izvajanjem jih nič ne preverja. Predpostavlja na primer, da procesor in jedro nimata napak, da razhroščevalnik ni priključen in da nihče (niti program sam) ne piše v njegov pomnilnik prek `/proc`. Glejte [povzetek modela groženj](../../rattle/docs/THREAT_MODEL.md#the-machine) in celotna seznama predpostavk za [Linux](../../x86-model/x86-user/docs/CLAIM.md) in [procesor](../../x86-model/x86/docs/CLAIM.md).
- Preverjanje ne ščiti pred sovražnimi datotekami za gradnjo ali ponarejenim predpomnilnikom. Ne delite predpomnilnikov AnTT ali Bazel z ljudmi ali opravili, ki jim ne zaupate.
- Rattle ne daje jamstva za program, zgrajen brez dokazov.
- Skripte v mapah `tools` in `tests` so namenjene le zaupanja vrednim vhodom.

## Odprta vprašanja

- **Učinki**: Pogodbe lahko povedo, katere sistemske klice funkcija opravi in ali se lahko konča s panic ali se sploh ne konča, a vsaka trditev ima svoj mehanizem. Ali jih lahko poenoti sistem učinkov v jeziku?
- **Berljivost pogodb**: Kako narediti pogodbe berljive za ljudi, ki ne poznajo AnTT? In kako zasnovati »jamo uspeha« za sprejemanje formalnih metod?
- **Dokazovanje odsotnosti zrušitev zaradi prekoračitve sklada in kopice**: Semantika Rattle prekoračitve modelira, a jih še ne more izključiti. Kako naj bodo omejitve virov videti v pogodbah in pridejo v optimizirajoči backend?
- **Dokazovanje živosti in konstantnega časa**: Zaključek znamo dokazati, ne pa živosti ali varnostnih lastnosti glede časa in stranskih kanalov.
- **Dokazovanje FFI**: Klici v C vzamejo svojo deklarirano pogodbo kot aksiom in noben izrek ne pokriva nastale izvedljive datoteke. Ali lahko izreke zlahka sestavljamo med jeziki?
- **Rattle za razvoj jeder**: Rattle je idealen za jedra z visoko zanesljivostjo, potrebuje pa samostojen cilj, model strojne opreme in zbirniške štrclje, ki ne sledijo klicni konvenciji.
- **Več ciljev**: Kako dokazati knjižnične crates za več arhitektur in operacijskih sistemov? Zdaj podpiramo le x86-64 Linux brez glibc.
- **Skaliranje verifikacije**: Danes Rattle verificira en uporabniški proces Linux. Kako skalirati na izreke o velikih porazdeljenih sistemih?
- **Postopno uvajanje**: Kako olajšati postopno vpeljavo Rattle v obstoječi graf crates v Rustu in tudi iz drugih ekosistemov, kot so JavaScript, JVM in .NET?
- **Orodna veriga in upravljanje paketov**: Rattle danes predpostavlja postavitev, podobno monorepu, ki jo poganja Bazel, in nima registra paketov.

## Zahvale

Rattle temelji na desetletjih dela skupnosti programskih jezikov. Največ dolgujemo:

- **Rust**: sintaksa, sistem tipov, MIR in standardna knjižnica Rattle sledijo Rustu, naše preverjanje izposoj pa Poloniusu. Naša zasnova pripenjanja črpa iz člankov avtorja withoutboats, zlasti Pinned Places (withoutboats, 2024).
- **RustBelt in nasledniki**: naša programska logika gradi na Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) in njegovem nadaljevanju (Gäher et al., OOPSLA 2026) ter Nola (Matsushita et al., PLDI 2025).
- **Semantika**: semantika MIR črpa iz MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) in VIP (Lepigre et al., POPL 2022).
- **Zaključek in odsotnost mrtve zanke**: sledimo Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) in Ghost Signals (Reinhard et al., CAV 2021).
- **Verificirano prevajanje**: dokazi našega backenda sledijo člankom o CompCert (Leroy, CACM 2009) in Concurrent CompCert (Cuellar et al., Princeton TR 2020) ter Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Prevajalniki in izvajalna okolja**: pristop do generikov smo prevzeli od Swifta, številne optimizacije od LLVM, podatkovno usmerjeno zasnovo prevajalnika od Ziga in zasnovo alokatorja od Mimalloc (Leijen et al., APLAS 2019).
- **Teorija tipov**: AnTT implementira kartezično kubično teorijo tipov (Angiuli et al., MSCS 2021) z višjimi induktivnimi tipi (Cavallo et al., POPL 2019). Črpa iz cooltt, redtt, Agda ter cctt in smalltt Andrása Kovácsa, njegove knjižnice pa sledijo Lean in Mathlib.
- **Modeliranje procesorja in pomnilnika**: implementiramo standardno nedeterministično operacijsko semantiko, ki opisuje procesorje x86. Semantika ukazov izhaja iz priročnikov Intel in AMD ter iz sinteze iz opazovanih eksperimentalnih podatkov, podobno kot Stratified Synthesis (Heule et al., PLDI 2016). Implementiramo pomnilniški model x86-TSO (Sewell et al., CACM 2010).

Celotni seznami so v [sorodnih delih Rattle](../../rattle/RELATED_WORK.md), [virih AnTT](../../antt/docs/sources.md) in [obvestilih](../../NOTICE).

## Hvala

Hvala družbam [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) in [Latchkey](https://latchkey.dev) za podporo Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Licenca

Copyright 2026 Anthropic PBC

Koda je pod [licenco Apache 2.0](../../LICENSE), razen kjer `NOTICE` ali licenčna datoteka mape določa drugače. [`NOTICE`](../../NOTICE) navaja obvestila o delu drugih.
