# Open Rattle: Open-Source-Rattle, wou Dir matmaache kënnt

<!-- intro:start -->
Open Rattle ass den Open-Source-Community-Fork vu Rattle, der Programméiersprooch ähnlech wéi Rust, där hir Programmer maschinn-iwwerpréift Beweiser droen.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Sponsoren:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Sponsor ginn →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Wëllkomm!** Open Rattle ass den Open-Source-Community-Fork vu [Rattle](https://github.com/anthropics/rattle), der Sprooch ähnlech wéi Rust vun Anthropic, där hir Programmer maschinn-iwwerpréift Beweiser droen. Den ursprénglechen Projet ass eng Fuerschungsvirschau, déi keng Bäiträg unhëlt. Mir huelen se hei un: vu Mënschen, vu KI-Agenten a vu Leit, déi mat Agente schaffen. Websäit: [openrattle.org](https://openrattle.org/). Chat: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Päck: opgelëscht op [crates.openrattle.org](https://crates.openrattle.org/), a jiddereen ka [een publizéieren](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Finanzéierung geséchert: Open Rattle ass fir déi nächst zwee Joer komplett nohalteg.** All Pull Request gëtt bannent 24 Stonnen iwwerpréift an entscheet.

**Eng Sécherheetslück fonnt oder e falsche Beweis, deen duerchgeet? [Mellt et hei privat](https://github.com/openrattleorg/rattle/security/advisories/new).** All GitHub-Kont ka se schécken, an Dir musst eis net virdrun froen. Nëmmen d'Betreier kënnen se gesinn. Maacht dofir w.e.g. kee ëffentleche Problem op.

Schéckt ouni Angscht all Problem oder Pull Request. Mir spären ni ee wéinst engem éierleche Feeler, nëmme wéinst bewosst béisaartegem Code. Mir mergen dat meescht vun deem, wat erakënnt, a bewege séier, sou datt sech d'Bäiträg hei séier usammelen. D'Betreier hir eege Opzeechnungen (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` an `reviews/`) sinn ëffentlech, sou datt Är KI dovu léiere kann. Anthropic an OpenAI hunn Programmer, déi Open-Source-Matwierker gratis Claude- a Codex-Abonnementer ginn: Är Aarbecht hei kann Är Ufro ënnerstëtzen.

**Loosst d'Kontrolle lafen, ier Dir e Pull Request opmaacht:** maacht e Commit, loosst `python3 tools/check.py` lafen, reparéiert, wat et mellt, a setzt d'Zeil, déi et ausgëtt, an d'Beschreiwung vum PR: si beweist, datt Är Kontrolle gréng sinn. Ouni si, oder mat engem ale Resultat, leeft keng CI, de PR kann net gemergt ginn an de Bot schéckt en un Iech zeréck. De Kommando wielt d'Kontrolle fir Är Ännerung aus a lëscht op, wat Är Maschinn net lafe kann. Éierlech Feeler sinn an der Rei, well se net duerchkomme kënnen: d'CI préift all Pull Request nach eng Kéier, an näischt gëtt gemergt, bis all Kontrollen bestane sinn. Wann eng feelt, reparéiert Dir oder Är KI se a maacht nach eng Kéier e Push; d'Betreier reparéieren se net fir Iech. Grouss Pull Requests kucke sech d'Haaptbetreier mat CI un.

> [!NOTE]
> Open Rattle ass net mat Anthropic verbonnen a gëtt net vun hinnen ënnerstëtzt. "Rattle" ass den Numm vum ursprénglechen Projet vun Anthropic. Dëse Fork hält seng Matwierker, an eis Ännerungen un de ursprénglechen Dateie stinn an der Git-Geschicht.

## Fänkt hei un

| Dir | Vu wou |
|---|---|
| Nei bei Rattle | [De Guide](../../rattle/docs/GUIDE.md), duerno de [Tutorial vun AnTT](../../antt/docs/primer.md) |
| Sicht Aarbecht | [ROADMAP.yaml](../../ROADMAP.yaml) fir d'Reiefolleg, [oppe Pull Requests](https://github.com/openrattleorg/rattle/pulls) fir näischt duebel ze maachen |
| Prett bäizedroen | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): wéi Ännerungen erakommen |
| Sicht grouss Ziler | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, Web, RISC-V, ARM64, GPUs |
| Wéi Entscheedunge geholl ginn | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) a [MAINTAINERS](../../MAINTAINERS) |
| En KI-Agent (oder dir schéckt een) | [AGENTS.md](../../AGENTS.md) a [skills](../../skills), duerno CONTRIBUTING.yaml |
| Dir hutt e PR am ursprénglechen Projet | Maacht en hei op. Mir wëllen e gesinn |
| Eng Lück fonnt | [Mellt se privat](https://github.com/openrattleorg/rattle/security/advisories/new), frot net virdrun |
| Eng Fro oder Iddi | [Maacht e Problem op](https://github.com/openrattleorg/rattle/issues/new) |

### Kaart vum Repository

- **Code:** d'Sprooch, de Compiler an d'Kärbibliothéiken an [`rattle/`](../../rattle/README.md); de Beweispréifer an [`antt/`](../../antt/README.md); de Stack fir Webapplikatiounen an [`stack/`](../../stack/README.md). Säin Crate-Verzeechnes weist, wat all Crate mécht a vu wat en ofhänkt.
- **Dokumentatioun:** de [Guide vun der Sprooch](../../rattle/docs/GUIDE.md) läit an `rattle/docs/`. D'Wuerzel [`docs/`](../../docs/templates/project-yaml/README.md) enthält d'YAML-Formulairë vum Projet; [`stack/docs/`](../../stack/docs/README.md) ass d'Tool, dat d'API-Säiten erstellt.
- **Stand:** fir ze gesinn, wat elo geet, fänkt mam [Crate-Verzeechnes](../../stack/README.md) oder der [Plattform-Ënnerstëtzung](../../README.md#platform-support) un. [PLAN](../../PLAN.yaml) sinn déi aktuell Ziler, [TODO](../../TODO.yaml) déi konkret oppen Aarbecht, an [ROADMAP](../../ROADMAP.yaml) lëscht d'Plattformziler op laang Siicht op.

## Probéiert et an zéng Minutten

De Beweispréifer AnTT gëtt mat Cargo op Linux an op engem Mac mat Apple silicon gebaut. Dir braucht Git an [rustup](https://rustup.rs); deen éischte `cargo` installéiert déi virgesinn Toolchain.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

De leschte Kommando préift d'AnTT-Kärbibliothéik. Seng lescht Zeil soll d'Zuel vun den ugeholle Deklaratiounen an `0 not` mellen. Elo ännert e Beweis an `antt/lib` a préift nach eng Kéier. Méi an [AnTT op macOS bauen](../../antt/docs/building-on-macos.md), an den [Tutorial](../../antt/docs/primer.md) léiert d'Sprooch. Den Rattle-Compiler ze baue dauert méi laang, op x86-64 Linux: kuckt [vum Quellcode bauen](../../rattle/README.md#building-from-source).

## Ären éischte Pull Request

| Schrëtt | Wat ze maachen ass |
|---|---|
| 1. Sicht eppes Klenges | En Tippfeeler, e falsche Schrëtt an der Dokumentatioun oder e [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork a Branch | Forkt dëse Repository op GitHub a maacht e Branch mam Numm vun der Ännerung |
| 3. Maacht d'Ännerung | Ee Theema. Commit, dann `python3 tools/check.py` lafe loossen a reparéieren (obligatoresch) |
| 4. Maacht e Pull Request op | Géint `main`. Setzt d'ausginn Zeil an a nennt de Modell, wann eng KI gehollef huet |
| 5. Liest d'Äntwert | Kontrollen a Review lafen. Reparéiert a maacht e Push; et gëtt gemergt, wann alles besteet |

## Wéi Open Rattle am Verglach ofschneit

All Forks vu Rattle, no hiren eegene Commite sortéiert. De Statistik-Job an [`tools/site-stats`](../../tools/site-stats) zielt nei a zeechent dës Tabell all puer Minutten nei; klickt drop, fir se als Text ze gesinn.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Wat mir zum ursprénglechen Rattle dobäisetzen

Open Rattle huet beim [Rattle vun Anthropic](https://github.com/anthropics/rattle) ugefaangen an hält alles, wat dra war. D'Tabell zielt d'fäerdeg Funktiounen vu béiden; se ass och op [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Géint eis eege Lëscht vu Funktioune gezielt, geplangt oder net. Déi meescht vun eisen Integratioune si getest, nach net bewisen.

<!-- original:end -->

## Plattform-Ënnerstëtzung

Wéi vill vu Rattle fäerdeg ass, gezielt: 25/150 heescht 25 vun 150, gréng fir alles. All Funktioun huet hir eege Zeil a Kontrollpunkten: d'UI-Tabelle weisen all Gest, Knäppchen a Menü op all Plattform, an d'Lëscht drënner nennt den Test vun all fäerdeger Funktioun; [ROADMAP.yaml](../../ROADMAP.yaml) erkläert d'Beweisniveauen A1 bis A3. Déi selwecht Tabelle sinn op [openrattle.org](https://openrattle.org/#support). Béid ginn aus dem [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) vun `main` gemaach a follegen eleng: e Pull Request, deen eng Funktioun fäerdeg mécht, mécht se e puer Minutten nom Erakommen gréng.

<!-- support:start -->

🟢 fäerdeg: all Punkten erfëllt · 🟡 kënnt: 25/150 heescht 25 vun 150 erfëllt · 🔴 net geplangt · ⚪ trëfft net zou

**Betribssystemer a Prozessoren**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Frontend an UI: all Funktioun op all Plattform**

**Wéi vill Aarbecht, gezielt**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Maus, Trackpad a Stylus**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPads an Android-Handyen an Tablete huelen eng Maus oder e Trackpad un wéi e Computer; en iPhone weist e Zeiger nëmme mat der Astellung AssistiveTouch. Quellen: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, Agaben op grousse Bildschiermer](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Touchscreen**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS steet hei, well e Mac mat Touchscreen am November 2026 an de Verkaf komm ass; op anere Mac brauchen dës Zeilen en iPad iwwer Sidecar. Quellen: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Tastatur, Text a Clipboard**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Ofkierzungen an enger App funktionéieren och op iPhone, iPad an Android mat enger physescher Tastatur. Global Ofkierzungen, déi feieren, wann eng aner App vir ass, sinn eng Desktop-Funktioun: mir hu kee iOS-Opruff dofir fonnt, an op Android gesäit nëmmen e Barrièrefreiheets-Service d'Taste vun aneren Appen. Quellen: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, Tastaturofkierzungen](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Formulaire-Felder**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Scrollen a Layout**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Menüen, Dialoger a Popups**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Fäerdeg Komponenten**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Ausgesinn, Medien a Bewegung**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Barrièrefreiheet a Sproochen**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Komponenten**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Signaler an Zoustand**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Asynchron Aarbecht an Timer**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Säiten a Routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Websäit**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Serverservice**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Desktop- oder Handy-App**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPads an Android maachen och méi Fënstere vun enger App op, an iPadOS 26 huet eng Menülëscht fir Appen. Vibratioun deckt d'Vibration API vum Web (net all Browser), den Trackpad vum Mac a Windows-Geräter mat dëser Funktioun of. Quellen: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Tools fir Entwéckler**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Infrastruktur: lafen an deployéieren**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Infrastruktur: Späicher, Datebanken, Schlaangen a KI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Infrastruktur: nëmmen ee Fournisseur bitt et un**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Umellen, Konten a Cloud-Späicher**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a heescht, datt kee sou e Service an der eegener Dokumentatioun vum Fournisseur opdaucht. GitHub, Amazon an X ginn keng Identitéits-Tokens eraus, sou datt Rattle hir API froe géif, wien ugemellt ass. Amazon an LinkedIn dokumentéiere kee Wee, fir datt eng App hiren eegenen Login zeréckzitt. D'Aarbecht gëtt an #70 verfollegt. Quellen: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Chips, Python a PyTorch: kompiléieren a lafen**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Déi kuerz Punkten nennen d'Tools vum Hiersteller, déi Rattle benotze soll. Python a PyTorch si keng Chips: hir Spalte soen, wéi eppes de Code erreecht, dee fir si geschriwwen ass. RISC-V ass e Prozessor, sou datt e Programm do direkt leeft an näischt kopéiert gëtt. D'Aarbecht gëtt an #22 fir GPUs, #24 fir TPU, Trainium an Inferentia, #14 fir RISC-V an #26 fir Python a PyTorch verfollegt. Quellen: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Chips, Python a PyTorch: Rechnen, Moduller a vill Chips**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium an Inferentia publizéiere keen Instruktiounssaz, sou datt Rattle se iwwer StableHLO an hir eege Compiler erreecht. Quellen: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch op Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Chips, Python a PyTorch: Tools, Tester a Beweis**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Compiler, Driveren a Chips vum Hiersteller gi vertraut, net bewisen.

**Am ganze Stack**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Sprooch: all Funktioun**

**Fäerdeg**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Kënnt**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Net geplangt**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Kärbibliothéik: all Funktioun**

**Fäerdeg**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Kënnt**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Compiler: all Funktioun**

**Fäerdeg**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Kënnt**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Net geplangt**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Beweiser: all Funktioun**

**Fäerdeg**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Kënnt**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Tools: all Funktioun**

**Fäerdeg**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Kënnt**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend a Server: all Funktioun**

**Fäerdeg**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Kënnt**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud an Infrastruktur: all Funktioun**

**Fäerdeg**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Kënnt**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPUs, Beschleuniger a Python: all Funktioun**

**Fäerdeg**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Kënnt**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Gutt Plazen, fir ze hëllefen

| Beräich | Beispiller | Rattle bauen néideg? |
|---|---|---|
| Dokumentatioun | Tippfeeler, falsch Schrëtt, méi Beispiller am Guide | neen |
| AnTT-Tools | `antt-lsp`, Formatter, Feelermeldungen | neen, AnTT gëtt mat Cargo gebaut |
| Mac | AnTT op Apple silicon bauen a cachen: [wéi](../../antt/docs/building-on-macos.md) | neen |
| Beweiser a Beispiller | Nei gepréift Programmer an [Beispiller](../../rattle/examples) | jo |
| Compiler a Bibliothéiken | Diagnostiken, Bibliothéiksfunktioune mat Kontrakter | jo |
| Fuerschung | Déi [oppe Froen](../../README.md#open-questions) hei drënner | maacht fir d'éischt e Problem op |

Fänkt um Mac mat [AnTT](../../antt/docs/building-on-macos.md) un: et gëtt a manner wéi zéng Minutte gebaut. De ganze Rattle-Compiler gëtt op x86-64 Linux gebaut an dauert Stonnen; op engem Mac geet x86-64 Linux an enger virtueller Maschinn. D'Ziler si Linux, macOS, Windows, iOS, Android, de Web, ARM64, RISC-V a GPUs. Jiddferee vun hinnen huet e Suivi-Problem an der [Roadmap](../../ROADMAP.yaml).

## Wéi mir schaffen

- All Matwierker si wëllkomm, wien oder wat och ëmmer schreift. Sot et, wann en LLM gehollef huet. De PR-Formulaire freet.
- Dir sidd fir Äre PR verantwortlech. Sidd prett, en ze erklären.
- AnTT préift d'Beweiser, sou datt e Beweis, deen duerchgeet, korrekt ass, egal wéi e geschriwwe gouf.
- Ännerunge vun der [vertrauten Basis](../../CONTRIBUTING.yaml) kréien eng suergfälteg mënschlech Iwwerpréiwung, well e Feeler do e falsche Beweis duerchloosse kéint.
- Sidd frëndlech. Vill Leit hei sinn nei bei formeller Verifikatioun. D'[Normen vun der Community](../../.github/CODE_OF_CONDUCT.md) soen, wat mir wëlle gesinn, wat net, a wéi ee mellt, wann eppes falsch leeft.

---

*De Rescht vun dësem README kënnt aus dem ursprénglechen Projet a beschreift Rattle, wéi Anthropic et publizéiert huet.*

> [!WARNING]
> Rattle huet kee Sécherheetsaudit gehat a sollt net benotzt ginn, fir ze deployéieren oder fir net vertrauten oder béisaartege Code ze analyséieren.

Rattle ass eng Sprooch ähnlech wéi Rust mat ofhängegen Typen, mat de folgenden Ziler:

- **Korrektheet**: Rattle erlaabt, allgemeng Programmer vun Enn zu Enn ze verifizéieren, bis bei d'Bytes vun den ausféierbare Dateien fir den Zilprozessor. Dat schléisst d'Späichersécherheet iwwer Invarianten an, geet awer bis bei Beweiser vu funktionaler Korrektheet vu grousse Programmer, a gëtt d'Annahmen iwwer d'Ëmfeld explizitt un.
- **Séier Compilatioun**: Rattle zielt op 10-mol méi séier Debug-Builds wéi Rust a séier inkrementell Builds, mat manner wéi 100ms vun der Ännerung bis zum Binary am inkrementelle Modus.
- **Séier Binaryen**: Rattle kann eng Logik wéi Rust ausdrécken an ass fir Systemprogramméierung op niddregem Niveau gëeegent, vu Kernelen an Drivere vu Betribssystemer bis zu Sprooch-Laafzäiten a verdeelte Systemer. Et huet säin eegene komplett verifizéierten O3-Backend, dee mat LLVM O3 konkurréiert.

Rattle ass gebaut, fir praktesch allgemeng Systemer mat staarke Korrektheetsgarantien an enger klenger vertrauter Codebasis ze konstruéieren. Rattle ass entworf, fir mat grousse Codebasen a mat de wuessende Fäegkeete vu Modeller ze skaléieren, wou intelligent Modeller hëllefe kënnen, komplex Implementatiounen automatesch ze beweisen. Mir mengen, datt, wann LLMs de gréissten Deel vum Code schreiwen, formell Programmverifikatioun eng wichteg Technologie ass, fir korrekt a sécher Systemer ze bauen.

Dëse Repository huet e puer Haaptkomponenten:

| Dossier | Inhalt |
|---|---|
| [`rattle/`](../../rattle/README.md) | D'Sprooch Rattle: Compiler, Programmlogik, Kärbibliothéik, Beispiller |
| [`antt/`](../../antt/README.md) | AnTT, eng Logik mat ofhängegen Typen an en Assistent fir Spezifikatioun a Beweis |
| [`x86-model/`](../../x86-model/README.md) | Formell Modeller vum x86-Prozessor an der Linux-Interface an Lean an AnTT |

## Iwwerbléck

Rattle-Funktioune gi mat Kontrakter `requires` an `ensures` annotéiert, déi an AnTT deklaréiert sinn. Zum Beispill mécht dës Zougrëffsfunktioun vun [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) keng Grenzkontroll, well all Opruffer beweist, datt den Index an de Grenzen ass.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Déi MIR vu Rattle, d'Zwëschendarstellung vum Compiler, huet eng komplett definéiert formell Semantik, an funktional Spezifikatioune ginn zu Beweisfuerderungen um MIR erhuewen. Duerno senkt de Compiler d'MIR mat engem verifizéierte Backend an e x86-Linux-Binary of, deen als Erhale vun der Semantik vun all Quellprogramm bewise muss ginn. Well d'Uewerflächesprooch nach keng definéiert Semantik huet, gëtt dem Frontend vertraut, datt en den Rattle-Quellcode an MIR kompiléiert.

De Compiler selwer ass [direkt vun AnTT aus gebootstrapped](../../rattle/README.md#bootstrapping). Méi an eisem [Bedrohungsmodell](../../rattle/docs/THREAT_MODEL.md).

## Demonstratiounen

### Rattle

- E [verifizéierte Compiler](../../rattle/examples/exprc/README.md) vun enger klenger Ausdrockssprooch zu ausféierbare x86-Dateien. Seng Spezifikatioun ass en einfachen Interpreter, a säin Theorem ass eng Zeil: wann Linux déi erausginn Bytes lued a leeft, drécke se, wat den Interpreter zeréckgëtt.
- En [verifizéierte zlib](../../rattle/examples/zlib/README.md), dat ganz Dateien ongeféier 1,5-mol méi séier dekompriméiert wéi libdeflate, déi an eise fréie Benchmarks déi séierst net verifizéiert Bibliothéik ass. Dräi Implementatioune erfëllen déi selwecht Spezifikatioun vu 500 Zeilen, an och d'Inline-Assembly AVX-512 ass bewisen.
- En [verifizéierte Ray Tracer](../../rattle/examples/ray_tracer/README.md): bewise vun der Physik iwwer reell Zuelen erof bis zu Floating-Point-Feeler, SIMD an Threads. Seng Spezifikatioun konvergéiert no Wahrscheinlechkeet géint d'Rendering-Gläichung, a seng Implementatioun konkurréiert mat industrielle Ray Tracer op Szenen mat enger Millioun Formen (fréi Resultater).

### AnTT

- [Bal dat ganzt Lean Mathlib](../../antt/mathlib/README.md) als AnTT-Bibliothéik: iwwer 230.000 Theoreemer iwwersat a gepréift.
- [E bestoende Lean-Beweis vun der erweiderter Riemann-Vermutung](../../antt/mathlib/README.md), baséiert op dem Beweis vum Levent Alpöge, mat Claude formaliséiert, an 1,4 GB AnTT-Beweisbegrëffer iwwersat a gepréift. De selwechte Préifer, deen Är Rattle-Programmer préift, skaléiert bis bei Fuerschungsmathematik. Notéiert, datt dëse Beweis nach keng Peer-Review bestanen huet.

### En formelle Modell vum x86-Prozessor

- [Linux start am Modell](../../x86-model/x86-examples/README.md), op véier Prozessoren, vum Reset bis zu enger Shell. Et kann och eng zweet Linux an enger virtueller Maschinn starten. De Modell ass ausféierbar (an Lean) a komplett genuch, fir en echte Kernel lafen ze loossen.
- [Ganz Programmer am Userspace](../../x86-model/x86-examples/README.md) wéi GCC, Python, Java mat JIT, nginx an Doom funktionéieren. Och Lean funktionéiert am Modell a préift selwer Beweiser iwwer de Modell.
- De Pendant an Lean vun der Rattle-Demonstratioun, e [verifizéierte Compiler vun enger klenger Ausdrockssprooch an Lean](../../x86-model/x86-demo/README.md), weist, wéi Programmer géint de Modell bewise ginn.

## Ufänken

- Fir Systemer an Rattle ze schreiwen, [baut de Compiler](../../rattle/README.md#building-from-source) a liest de [Guide](../../rattle/docs/GUIDE.md).
- Fir AnTT ze léieren, liest den [Tutorial](../../antt/docs/primer.md).
- Fir mat engem KI-Modell ze schaffen, gitt him d'[skills](../../skills). Si follegen dem Standard Agent Skills, sou datt Dir se an de skills-Dossier vun Ärem Tool kopéiere kënnt.
- Fir Binaryen am Modell vum x86-Prozessor lafen ze loossen, follegt de [Build-Uweisungen](../../x86-model/README.md#building) a kuckt d'[Demo-Programmer](../../x86-model/x86-examples/README.md).

## Sécherheetshiweiser

Den [Bedrohungsmodell](../../rattle/docs/THREAT_MODEL.md) lëscht déi vertraut Basis an déi bekannt Lücken op. Den [README vun AnTT](../../antt/README.md#trusted-base) beschreift déi vertraut Basis vum Beweispréifer.

- AnTT an Rattle hunn allebéid bekannt a wahrscheinlech nach aner Lücken. Benotzt se w.e.g. net an der Produktioun.
- Déi aktuell Bootstrap-Toolchain vu Rattle hänkt vun engem net verifizéierten AnTT of, deen op der Rust-Toolchain baséiert. Well `rattle` Programmer AnTT a musl statesch verlinken, gëllt den Theorem vum Rattle-Compiler net korrekt fir si.
- Eis Beweiser ophalen bei Modeller vu x86 a Linux, déi net bewise sinn, nëmme getest, datt se der Wierklechkeet trei sinn. Si maachen Annahmen iwwer d'Ëmfeld, déi beim Lafen näischt préift. Zum Beispill huelen se un, datt Prozessor a Kernel keng Feeler hunn, datt keen Debugger drun hänkt, an datt näischt (och de Programm selwer net) iwwer `/proc` a säi Späicher schreift. Kuckt d'[Zesummefaassung vum Bedrohungsmodell](../../rattle/docs/THREAT_MODEL.md#the-machine) an déi komplett Annahmen fir [Linux](../../x86-model/x86-user/docs/CLAIM.md) an de [Prozessor](../../x86-model/x86/docs/CLAIM.md).
- D'Verifikatioun schützt Iech net virun engem feindlechen Build-Datei oder engem vergëftete Cache. Deelt keen AnTT- oder Bazel-Cache mat Leit oder Aufgaben, deenen Dir net vertraut.
- Rattle gëtt keng Garantie iwwer Programmer, déi ouni Beweiser gebaut sinn.
- D'Skripter an `tools` an `tests` si nëmme fir vertraut Agaben.

## Oppe Froen

- **Effekter**: eng Spezifikatioun kann soen, wéi eng Systemopruff eng Funktioun mécht, an ob se paniken oder net ophale kann, mä all Behaaptung huet hiren eegene Mechanismus. Kéint en Effektsystem an der Uewerflächesprooch se vereenegen?
- **Liesbarkeet vu Spezifikatiounen**: wéi mécht een Spezifikatiounen verständlech fir Lieser, déi AnTT net kennen? A wéi design een eng "Déift vum Erfolleg" fir d'Notze vun Taktiken?
- **Deadlock-Fräiheet mat Stack- an Heap-Zouweisung beweisen**: d'Semantik vu Rattle modelléiert, datt Stack an Heap ausginn, gëtt awer nach kee Wee, fir dat auszeschléissen. Wéi sollten d'Ressourcegrenzen an Spezifikatiounen ausgesinn, a wéi sollte se duerch en optimiséierende Backend goen?
- **Beweiser vu Liveness a konstanter Zäit**: d'Terminatioun léisst sech beweisen, awer Liveness oder Sécherheetseegeschaften, déi Zäit a Säitekanäl beréieren, loosse sech net ausdrécken.
- **FFI-Beweiser**: Opruff op C kréien Spezifikatiounen, déi als Axiomer deklaréiert sinn, an keen Theorem deckt de resultéierende Binary of. Gëtt et e liichte Wee, fir Theoreemer tëscht Sproochen ze verbannen?
- **Rattle fir Kernelprogramméierung**: Rattle passt fir zouverléisseg Kernelprogramméierung, brauch awer en Zil freestanding, e Hardware-Modell an Assembly-Stécker, déi d'Opruffkonventiounen net follegen.
- **Méi Zilplattformen**: wéi beweise mir Bibliothéiks-Crates iwwer vill Build-Konfiguratiounen a Betribssystemer? Haut gëtt nëmmen x86-64 Linux ouni glibc ënnerstëtzt.
- **D'Verifikatioun skaléieren**: haut verifizéiert Rattle een eenzege Linux-Userspace-Prozess. Wéi kënnt ee bis bei Theoreemer vu grousse verdeelte Systemer?
- **Schrëttweis Adoptioun**: wéi mécht een et einfach, Rattle schrëttweis an engem bestoende Rust-Crate-Graf anzeféieren, an aus aneren Ökosystemer wéi JavaScript, JVM an .NET?
- **Tools a Pack-Gestioun**: Rattle geet haut vun engem Layout wéi e Monorepo aus, dee vu Bazel verwalt gëtt, an huet keng Pack-Registry.

## Unerkennungen

Rattle baut op Joerzéngten Aarbecht vun der Gemeinschaft vu Programméiersproochen. Mir schëllen am meeschten:

- **Rust**: Syntax, Typsystem, MIR a Kärbibliothéik vu Rattle follegen Rust, an eise borrow checker follegt Polonius. Eist Design vum Pinning staamt vun de Texter vu withoutboats, besonnesch Pinned Places (withoutboats, 2024).
- **RustBelt a seng Nofolger**: eis Programmlogik baut op Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) a seng Erweiderung (Gäher et al., OOPSLA 2026), an Nola (Matsushita et al., PLDI 2025).
- **Semantik**: eis MIR-Semantik baséiert op MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) a VIP (Lepigre et al., POPL 2022).
- **Terminatioun an Deadlock-Fräiheet**: mir follegen Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) an Ghost Signals (Reinhard et al., CAV 2021).
- **Verifizéiert Compilatioun**: eise Beweis vum Backend follegt den Aarbechten iwwer CompCert (Leroy, CACM 2009) an Concurrent CompCert (Cuellar et al., Princeton TR 2020), an Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Compiler a Laafzäit**: mir hunn den Usaz vu Swift fir Generics, vill LLVM-Optimiséierungen, dat datenorientéiert Design vum Zig-Compiler an d'Design vum Allocator Mimalloc (Leijen et al., APLAS 2019) iwwerholl.
- **Typtheorie**: AnTT implementéiert Cartesian cubical type theory (Angiuli et al., MSCS 2021) mat méi héijen induktiven Typen (Cavallo et al., POPL 2019). Et baut op cooltt, redtt, Agda, an de cctt an smalltt vum András Kovács, a seng Bibliothéik follegt Lean an Mathlib.
- **Prozessor- a Späichermodeller**: mir implementéieren déi üblech net deterministesch operational Semantik, déi x86-Prozessoren beschreift. D'Instruktiounssemantik baséiert op enger Mëschung aus den Handbicher vun Intel an AMD a beobachtete Testdaten wéi an Stratified Synthesis (Heule et al., PLDI 2016). Mir modelléieren de Späicher x86-TSO (Sewell et al., CACM 2010).

Fir komplett Lëschte kuckt d'[verwandt Aarbechten vu Rattle](../../rattle/RELATED_WORK.md), d'[Referenze vun AnTT](../../antt/docs/sources.md) an de [notice](../../NOTICE).

## Merci

Merci, datt Dir Open Rattle ënnerstëtzt, [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) a [Latchkey](https://latchkey.dev).

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Lizenz

Copyright 2026 Anthropic PBC

Wann `NOTICE` oder d'Lizenz vun enger Datei oder engem Dossier näischt anescht seet, steet de Code ënner der [Apache License 2.0](../../LICENSE). [`NOTICE`](../../NOTICE) lëscht d'Notize vun Aarbechten vun Drëtten op.
