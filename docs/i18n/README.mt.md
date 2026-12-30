# Open Rattle: Rattle b'sors miftuħ li tista' tikkontribwixxi għalih

<!-- intro:start -->
Open Rattle huwa l-fork tal-komunità b'sors miftuħ ta' Rattle, il-lingwa tal-ipprogrammar bħal Rust li l-programmi tagħha jġorru provi ċċekkjati mill-magna.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Sponsors:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Sir sponsor →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Merħba!** Open Rattle huwa l-fork tal-komunità b'sors miftuħ ta' [Rattle](https://github.com/anthropics/rattle), il-lingwa bħal Rust ta' Anthropic li l-programmi tagħha jġorru provi ċċekkjati mill-magna. Il-proġett oriġinali huwa previżjoni ta' riċerka li ma taċċettax kontribuzzjonijiet. Aħna naċċettawhom hawn: minn bnedmin, minn aġenti tal-AI, u minn nies li jaħdmu mal-aġenti. Sit: [openrattle.org](https://openrattle.org/). Chat: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Pakketti: elenkati fuq [crates.openrattle.org](https://crates.openrattle.org/), u kulħadd jista' [jippubblika wieħed](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Finanzjament żgurat: Open Rattle huwa kompletament sostenibbli għas-sentejn li ġejjin.** Kull pull request tiġi riveduta u deċiża fi żmien 24 siegħa.

**Sibt toqba ta' sigurtà, jew prova falza li tgħaddi? [Irrapportaha privatament hawn](https://github.com/openrattleorg/rattle/security/advisories/new).** Kwalunkwe kont ta' GitHub jista' jibgħat waħda, u m'għandekx bżonn tistaqsina l-ewwel. Il-maintainers biss jistgħu jarawha. Jekk jogħġbok tiftaħx kwistjoni pubblika għaliha.

Ibgħat kwalunkwe problema jew pull request bla biża'. Qatt ma nibblokkaw lil ħadd għal żball onest, iżda biss għal kodiċi malizzjuż intenzjonat. Aħna ngħaqqdu l-biċċa l-kbira ta' dak li jidħol u nimxu malajr, għalhekk il-kontribuzzjonijiet hawn jinġabru malajr. Ir-rekords tal-maintainers stess (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` u `reviews/`) huma pubbliċi, sabiex l-AI tiegħek tkun tista' titgħallem minnhom. Anthropic u OpenAI jħaddmu programmi li jagħtu lill-kontributuri b'sors miftuħ pjanijiet ta' Claude u Codex bla ħlas: ix-xogħol tiegħek hawn jista' jappoġġa l-applikazzjoni tiegħek.

**Ħaddem il-kontrolli qabel tiftaħ pull request:** agħmel commit, ħaddem `python3 tools/check.py`, sewwi dak li jirrapporta, u ppejstja l-linja li jistampa fid-deskrizzjoni tal-PR: tipprova li l-kontrolli tiegħek huma ħodor. Mingħajrha, jew b'riżultat qadim, l-ebda CI ma taħdem, il-PR ma tistax tingħaqad u bot jibgħatha lura lilek. Il-kmand jagħżel il-kontrolli għall-bidla tiegħek u jelenka dak li l-magna tiegħek ma setgħetx tħaddem. L-iżbalji onesti mhumiex problema għax ma jistgħux jgħaddu: is-CI terġa' tiċċekkja kull pull request, u xejn ma jingħaqad sakemm il-kontrolli kollha jgħaddu. Jekk wieħed jonqos, int jew l-AI tiegħek issewwuh u terġgħu tagħmlu push; il-maintainers ma jsewwuhx għalik. Pull requests kbar il-maintainers ewlenin iħarsu lejhom bis-CI.

> [!NOTE]
> Open Rattle mhux affiljat ma' Anthropic u mhux approvat minnha. "Rattle" huwa l-isem tal-proġett oriġinali ta' Anthropic. Dan il-fork iżomm il-kontributuri tiegħu, u l-bidliet tagħna fil-fajls oriġinali huma rreġistrati fl-istorja ta' Git.

## Ibda hawn

| Int | Minn fejn |
|---|---|
| Ġdid għal Rattle | [Il-gwida](../../rattle/docs/GUIDE.md), imbagħad [it-tutorial ta' AnTT](../../antt/docs/primer.md) |
| Tfittex xogħol | [ROADMAP.yaml](../../ROADMAP.yaml) għall-ordni, [pull requests miftuħa](https://github.com/openrattleorg/rattle/pulls) biex ma tagħmilx xogħol doppju |
| Lest tikkontribwixxi | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): kif jidħlu l-bidliet |
| Tfittex miri kbar | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, web, RISC-V, ARM64, GPUs |
| Kif jittieħdu d-deċiżjonijiet | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) u [MAINTAINERS](../../MAINTAINERS) |
| Aġent tal-AI (jew tibgħat wieħed) | [AGENTS.md](../../AGENTS.md) u [skills](../../skills), imbagħad CONTRIBUTING.yaml |
| Għandek PR fil-proġett oriġinali | Iftaħha hawn. Irridu narawha |
| Sibt toqba | [Irrapportaha privatament](https://github.com/openrattleorg/rattle/security/advisories/new), tistaqsix l-ewwel |
| Għandek mistoqsija jew idea | [Iftaħ kwistjoni](https://github.com/openrattleorg/rattle/issues/new) |

### Mappa tar-repository

- **Kodiċi:** il-lingwa, il-kompilatur u l-libreriji ewlenin f'[`rattle/`](../../rattle/README.md); iċ-ċekker tal-provi f'[`antt/`](../../antt/README.md); l-istack tal-applikazzjonijiet tal-web f'[`stack/`](../../stack/README.md). L-indiċi tal-crates tiegħu juri x'jagħmel kull crate u fuq xiex jiddependi.
- **Dokumentazzjoni:** il-[gwida tal-lingwa](../../rattle/docs/GUIDE.md) qiegħda f'`rattle/docs/`. Il-[`docs/`](../../docs/templates/project-yaml/README.md) tal-għerq fih il-formoli YAML tal-proġett; [`stack/docs/`](../../stack/docs/README.md) huwa l-għodda li tibni l-paġni tal-API.
- **Status:** biex tara x'jaħdem issa, ibda mill-[indiċi tal-crates](../../stack/README.md) jew mill-[appoġġ tal-pjattaformi](../../README.md#platform-support). [PLAN](../../PLAN.yaml) huma l-miri attwali, [TODO](../../TODO.yaml) ix-xogħol miftuħ konkret, u [ROADMAP](../../ROADMAP.yaml) jelenka l-miri tal-pjattaformi fit-tul.

## Ipprovah f'għaxar minuti

Iċ-ċekker tal-provi AnTT jinbena b'Cargo fuq Linux u fuq Mac b'Apple silicon. Teħtieġ Git u [rustup](https://rustup.rs); l-ewwel `cargo` jinstalla t-toolchain iffissata.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

L-aħħar kmand jiċċekkja l-librerija ewlenija ta' AnTT. L-aħħar linja tiegħu għandha tirrapporta l-għadd ta' dikjarazzjonijiet aċċettati u `0 not`. Issa ibdel prova f'`antt/lib` u erġa' ċċekkja. Aktar f'[bini ta' AnTT fuq macOS](../../antt/docs/building-on-macos.md), u [it-tutorial](../../antt/docs/primer.md) jgħallem il-lingwa. Il-bini tal-kompilatur ta' Rattle jieħu aktar, fuq x86-64 Linux: ara [bini mis-sors](../../rattle/README.md#building-from-source).

## L-ewwel pull request tiegħek

| Pass | X'għandek tagħmel |
|---|---|
| 1. Agħżel xi ħaġa żgħira | Żball ta' tipografija, pass ħażin fid-dokumenti, jew [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork u branch | Agħmel fork ta' dan ir-repository fuq GitHub u oħloq branch bl-isem tal-bidla |
| 3. Agħmel il-bidla | Suġġett wieħed. Commit, ħaddem `python3 tools/check.py` u sewwi (obbligatorju) |
| 4. Iftaħ pull request | Lejn `main`. Ippejstja l-linja stampata u semmi l-mudell jekk għenet AI |
| 5. Aqra t-tweġiba | Kontrolli u reviżjoni jaħdmu. Sewwi u agħmel push; jingħaqad meta kollox jgħaddi |

## Kif jitqabbel Open Rattle

Il-forks kollha ta' Rattle, ordnati skont il-commits tagħhom stess. Ix-xogħol tal-istatistika f'[`tools/site-stats`](../../tools/site-stats) jerġa' jgħodd u jpinġi din it-tabella kull ftit minuti; ikklikkja biex taraha bħala test.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## X'inżidu mar-Rattle oriġinali

Open Rattle beda mir-[Rattle ta' Anthropic](https://github.com/anthropics/rattle) u jżomm kull ma kien fih. It-tabella tgħodd il-funzjonijiet lesti tat-tnejn; hija wkoll fuq [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Magħduda kontra l-lista tagħna stess ta' funzjonijiet, ippjanati jew le. Il-biċċa l-kbira tal-integrazzjonijiet tagħna huma ttestjati, għadhom mhux ippruvati.

<!-- original:end -->

## Appoġġ tal-pjattaformi

Kemm minn Rattle huwa lest, magħdud: 25/150 tfisser 25 minn 150, aħdar għal kollox. Kull funzjoni għandha l-linja tagħha u punti ta' kontroll: it-tabelli tal-UI juru kull ġest, buttuna u menu fuq kull pjattaforma, u l-lista taħthom issemmi t-test ta' kull funzjoni lesta; [ROADMAP.yaml](../../ROADMAP.yaml) jispjega l-livelli tal-prova A1 sa A3. L-istess tabelli qegħdin fuq [openrattle.org](https://openrattle.org/#support). It-tnejn huma magħmula mill-[FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) ta' `main` u jsegwu waħedhom: pull request li tlesti funzjoni ssirha ħadra ftit minuti wara li tidħol.

<!-- support:start -->

🟢 lest: il-punti kollha sodisfatti · 🟡 ġej: 25/150 tfisser 25 minn 150 sodisfatti · 🔴 mhux ippjanat · ⚪ ma japplikax

**Sistemi operattivi u proċessuri**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Frontend u UI: kull funzjoni fuq kull pjattaforma**

**Kemm xogħol, magħdud**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Maws, trackpad u stylus**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

L-iPads u t-telefowns u tablets Android jieħdu maws jew trackpad bħal kompjuter; iPhone juri pointer biss bis-setting AssistiveTouch. Sorsi: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input fuq skrins kbar](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Touchscreen**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS qiegħed hawn għax Mac b'touchscreen ħareġ għall-bejgħ f'Novembru 2026; fuq Macs oħra dawn il-linji jeħtieġu iPad permezz ta' Sidecar. Sorsi: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Tastiera, test u clipboard**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Shortcuts fi ħdan app jaħdmu wkoll fuq iPhone, iPad u Android b'tastiera fiżika. Shortcuts globali, li jaħdmu meta app oħra tkun quddiem, huma karatteristika tad-desktop: ma sibna l-ebda sejħa iOS għalihom, u fuq Android servizz ta' aċċessibbiltà biss jara l-buttuni ta' apps oħra. Sorsi: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, shortcuts tat-tastiera](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Oqsma tal-formoli**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Scrolling u layout**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Menus, dialogs u popups**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Komponenti lesti**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Dehra, midja u moviment**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Aċċessibbiltà u lingwi**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Komponenti**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Sinjali u stat**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Xogħol asinkroniku u timers**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Paġni u routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Sit tal-web**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Servizz tas-server**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**App tad-desktop jew tat-telefown**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

L-iPads u Android jiftħu wkoll diversi twieqi ta' app waħda, u iPadOS 26 għandu menu bar għall-apps. Il-vibrazzjoni tkopri l-Vibration API tal-web (mhux kull browser), it-trackpad tal-Mac u apparat Windows li għandu. Sorsi: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Għodod għall-iżviluppaturi**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Infrastruttura: tħaddim u deploy**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Infrastruttura: ħażna, databases, kjuwijiet u AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Infrastruttura: fornitur wieħed biss joffrih**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Sign-in, kontijiet u ħażna fil-cloud**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a tfisser li l-ebda servizz bħal dan ma jidher fid-dokumentazzjoni tal-fornitur stess. GitHub, Amazon u X ma joħorġux tokens tal-identità, sabiex Rattle jistaqsi l-API tagħhom min daħal. Amazon u LinkedIn ma jiddokumentaw l-ebda mod biex app tirrevoka s-sign-in tagħha. Ix-xogħol huwa segwit f'#70. Sorsi: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Ċipep, Python u PyTorch: ikkompila u ħaddem**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Il-punti qosra jsemmu l-għodod tal-bejjiegħ li Rattle għandu juża. Python u PyTorch mhumiex ċipep: il-kolonni tagħhom jgħidu kif xi ħaġa tasal għal kodiċi miktub għalihom. RISC-V huwa proċessur, sabiex programm jaħdem hemm direttament u xejn ma jiġi kkupjat. Ix-xogħol huwa segwit f'#22 għall-GPUs, #24 għal TPU, Trainium u Inferentia, #14 għal RISC-V u #26 għal Python u PyTorch. Sorsi: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Ċipep, Python u PyTorch: kalkolu, moduli u ħafna ċipep**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium u Inferentia ma jippubblikawx instruction set, sabiex Rattle jilħaqhom permezz ta' StableHLO u l-kompilaturi tagħhom stess. Sorsi: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch fuq Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Ċipep, Python u PyTorch: għodod, testijiet u prova**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Il-kompilaturi, id-drivers u ċ-ċipep tal-bejjiegħ huma fdati, mhux ippruvati.

**Fl-istack kollu**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Lingwa: kull funzjoni**

**Lest**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Ġej**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Mhux ippjanat**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Librerija ewlenija: kull funzjoni**

**Lest**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Ġej**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Kompilatur: kull funzjoni**

**Lest**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Ġej**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Mhux ippjanat**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Provi: kull funzjoni**

**Lest**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Ġej**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Għodod: kull funzjoni**

**Lest**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Ġej**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend u server: kull funzjoni**

**Lest**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Ġej**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud u infrastruttura: kull funzjoni**

**Lest**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Ġej**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPUs, aċċeleraturi u Python: kull funzjoni**

**Lest**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Ġej**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Postijiet tajbin biex tgħin

| Qasam | Eżempji | Trid bini ta' Rattle? |
|---|---|---|
| Dokumentazzjoni | Żbalji tipografiċi, passi ħżiena, aktar eżempji | le |
| Għodod ta' AnTT | `antt-lsp`, formatter, messaġġi ta' żball | le, AnTT jinbena b'Cargo |
| Mac | Ibni u żomm fil-cache AnTT fuq Apple silicon: [kif](../../antt/docs/building-on-macos.md) | le |
| Provi u eżempji | Programmi ċċekkjati ġodda f'[eżempji](../../rattle/examples) | iva |
| Kompilatur u libreriji | Dijanjostika, funzjonijiet tal-librerija b'kuntratti | iva |
| Riċerka | Il-[mistoqsijiet miftuħa](../../README.md#open-questions) hawn taħt | l-ewwel iftaħ kwistjoni |

Fuq Mac ibda b'[AnTT](../../antt/docs/building-on-macos.md): jinbena f'anqas minn għaxar minuti. Il-kompilatur sħiħ ta' Rattle jinbena fuq x86-64 Linux u jieħu sigħat; fuq Mac jaħdem x86-64 Linux f'magna virtwali. Il-miri huma Linux, macOS, Windows, iOS, Android, il-web, ARM64, RISC-V u GPUs. Kull waħda għandha kwistjoni ta' segwitu fil-[pjan direzzjonali](../../ROADMAP.yaml).

## Kif naħdmu

- Il-kontributuri kollha huma milqugħa, hu min hu jew x'inhu li jikteb. Għid jekk għen LLM. Il-formola tal-PR tistaqsi.
- Int responsabbli għall-PR tiegħek. Kun lest tispjegaha.
- AnTT jiċċekkja l-provi, għalhekk prova li tgħaddi hija korretta, kif inkitbet inkitbet.
- Il-bidliet fil-[bażi fdata](../../CONTRIBUTING.yaml) jingħataw reviżjoni umana bir-reqqa, għax żball hemmhekk jista' jħalli prova falza tgħaddi.
- Kun ġentili. Ħafna nies hawn huma ġodda għall-verifika formali. L-[istandards tal-komunità](../../.github/CODE_OF_CONDUCT.md) jgħidu x'irridu naraw, x'le, u kif tirrapporta meta xi ħaġa tmur ħażin.

---

*Il-bqija ta' dan il-README ġej mill-proġett oriġinali u jiddeskrivi Rattle kif ippubblikatu Anthropic.*

> [!WARNING]
> Rattle ma ġiex awditjat għas-sigurtà u m'għandux jintuża għal deployment jew biex jiġi analizzat kodiċi mhux fdat jew malizzjuż.

Rattle huwa lingwa bħal Rust b'tipi dipendenti, bil-miri li ġejjin:

- **Korrettezza**: Rattle jippermetti l-verifika ta' programmi ġenerali minn tarf sa tarf, sal-bytes tal-eżekutibbli għall-proċessur fil-mira. Dan jinkludi s-sigurtà tal-memorja permezz ta' invarianti, iżda jestendi għal provi ta' korrettezza funzjonali ta' programmi kbar, u jiddikjara b'mod espliċitu s-suppożizzjonijiet dwar l-ambjent.
- **Kompilazzjoni mgħaġġla**: Rattle jimmira li jkollu builds debug 10 darbiet aktar mgħaġġla minn Rust u builds inkrementali mgħaġġla, b'inqas minn 100ms mill-editjar sal-binarju fil-mod inkrementali.
- **Binarji mgħaġġla**: Rattle jista' jesprimi loġika bħal Rust u huwa adattat għall-ipprogrammar tas-sistemi ta' livell baxx, minn kernels u drivers tas-sistemi operattivi sa runtimes tal-lingwi u sistemi distribwiti. Għandu l-back end O3 tiegħu, verifikat għalkollox, li jikkompeti mal-O3 ta' LLVM.

Rattle inbena biex jinbnew sistemi ġenerali prattiċi b'garanziji qawwija ta' korrettezza u bażi żgħira ta' kodiċi fdat. Rattle huwa ddisinjat biex jikber għal bażijiet ta' kodiċi kbar u għall-kapaċitajiet dejjem jikbru tal-mudelli, fejn mudelli intelliġenti jistgħu jgħinu jippruvaw awtomatikament implimentazzjonijiet kumplessi. Nemmnu li, meta l-LLMs jiktbu l-biċċa l-kbira tal-kodiċi, il-verifika formali tal-programmi hija teknoloġija ewlenija biex jinbnew sistemi korretti u siguri.

Dan ir-repository għandu diversi komponenti ewlenin:

| Folder | Kontenut |
|---|---|
| [`rattle/`](../../rattle/README.md) | Il-lingwa Rattle: kompilatur, loġika tal-programmi, librerija, eżempji |
| [`antt/`](../../antt/README.md) | AnTT, loġika b'tipi dipendenti u assistent tal-ispeċifikazzjoni u tal-provi |
| [`x86-model/`](../../x86-model/README.md) | Mudelli formali tal-proċessur x86 u l-interfaċċja Linux f'Lean u AnTT |

## Ħarsa ġenerali

Il-funzjonijiet ta' Rattle huma annotati b'kuntratti `requires` u `ensures` iddikjarati f'AnTT. Pereżempju, din il-funzjoni ta' aċċess ta' [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) ma tagħmel l-ebda kontroll tal-limiti, għax kull min isejħilha jipprova li l-indiċi huwa fil-limiti.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Il-MIR ta' Rattle, ir-rappreżentazzjoni intermedja tal-kompilatur, għandha semantika formali definita għalkollox, u l-ispeċifikazzjonijiet funzjonali jiġu mtellgħa għal obbligi ta' prova fuq il-MIR. Il-kompilatur imbagħad iniżżel il-MIR b'back end verifikat għal binarju Linux x86, li jrid jiġi ppruvat li jippreserva s-semantika ta' kull programm sors. Peress li l-lingwa tal-wiċċ għad m'għandhiex semantika definita, il-front end huwa fdat li jikkompila s-sors ta' Rattle għal MIR.

Il-kompilatur innifsu huwa [bootstrapped direttament minn AnTT](../../rattle/README.md#bootstrapping). Aktar fil-[mudell tat-theddid](../../rattle/docs/THREAT_MODEL.md) tagħna.

## Dimostrazzjonijiet

### Rattle

- [Kompilatur verifikat](../../rattle/examples/exprc/README.md) minn lingwa żgħira ta' espressjonijiet għal eżekutibbli x86. L-ispeċifikazzjoni tiegħu hija interpretu sempliċi, u t-teorema tiegħu hija linja waħda: jekk Linux jgħabbi u jħaddem il-bytes maħruġa, jistampaw dak li jirritorna l-interpretu.
- [zlib verifikat](../../rattle/examples/zlib/README.md) li jiddekompressa fajls sħaħ madwar 1.5 darbiet aktar malajr minn libdeflate, l-aktar librerija mhux verifikata mgħaġġla fil-benchmarks bikrin tagħna. Tliet implimentazzjonijiet jissodisfaw l-istess speċifikazzjoni ta' 500 linja, u anke l-assembly AVX-512 inline hija ppruvata.
- [Ray tracer verifikat](../../rattle/examples/ray_tracer/README.md): ippruvat mill-fiżika fuq numri reali 'l isfel sal-iżbalji tal-floating point, SIMD u threads. L-ispeċifikazzjoni tiegħu tikkonverġi fil-probabbiltà lejn l-ekwazzjoni tar-rendering, u l-implimentazzjoni tiegħu tikkompeti ma' ray tracers industrijali fuq xeni b'miljun għamla (riżultati bikrin).

### AnTT

- [Kważi l-Mathlib kollu ta' Lean](../../antt/mathlib/README.md) bħala librerija AnTT: aktar minn 230,000 teorema tradotti u ċċekkjati.
- [Prova Lean eżistenti tal-Ipoteżi ta' Riemann estiża](../../antt/mathlib/README.md), ibbażata fuq il-prova ta' Levent Alpöge, formalizzata ma' Claude, tradotta f'1.4 GB ta' termini tal-prova AnTT u ċċekkjata. L-istess ċekker li jiċċekkja l-programmi Rattle tiegħek jikber sal-matematika tar-riċerka. Innota li din il-prova għad ma għaddietx mir-reviżjoni bejn il-pari.

### Mudell formali tal-proċessur x86

- [Linux jibbutja ġewwa l-mudell](../../x86-model/x86-examples/README.md), fuq erba' proċessuri, mir-reset sa shell. Jista' wkoll jibbutja t-tieni Linux f'magna virtwali. Il-mudell huwa eżekutibbli (f'Lean) u komplet biżżejjed biex iħaddem kernel veru.
- [Programmi sħaħ tal-userspace](../../x86-model/x86-examples/README.md) bħal GCC, Python, Java b'JIT, nginx u Doom jaħdmu. Anke Lean jaħdem ġewwa l-mudell u jiċċekkja provi dwar il-mudell innifsu.
- Il-kontroparti f'Lean tad-dimostrazzjoni ta' Rattle, [kompilatur verifikat ta' lingwa żgħira ta' espressjonijiet f'Lean](../../x86-model/x86-demo/README.md), juri kif jiġu ppruvati programmi kontra l-mudell.

## Ibda

- Biex tikteb sistemi f'Rattle, [ibni l-kompilatur](../../rattle/README.md#building-from-source) u aqra [il-gwida](../../rattle/docs/GUIDE.md).
- Biex titgħallem AnTT, aqra [it-tutorial](../../antt/docs/primer.md).
- Biex taħdem ma' mudell tal-AI, agħtih il-[skills](../../skills). Isegwu l-istandard Agent Skills, sabiex tista' tikkopjahom fil-folder tal-skills tal-għodda tiegħek.
- Biex tħaddem binarji fil-mudell tal-proċessur x86, segwi l-[istruzzjonijiet tal-build](../../x86-model/README.md#building) u ara l-[programmi demo](../../x86-model/x86-examples/README.md).

## Noti dwar is-sigurtà

Il-[mudell tat-theddid](../../rattle/docs/THREAT_MODEL.md) jelenka l-bażi fdata u n-nuqqasijiet magħrufa. Il-[README ta' AnTT](../../antt/README.md#trusted-base) jiddeskrivi l-bażi fdata taċ-ċekker tal-provi.

- Kemm AnTT kif ukoll Rattle għandhom nuqqasijiet magħrufa u x'aktarx oħrajn. Jekk jogħġbok tużahomx fil-produzzjoni.
- It-toolchain attwali tal-bootstrap ta' Rattle tiddependi minn AnTT mhux verifikat, li jiddependi mit-toolchain ta' Rust. Peress li l-eżekutibbli `rattle` jorbtu statikament AnTT u musl, it-teorema tal-kompilatur ta' Rattle ma tapplikax sew għalihom.
- Il-provi tagħna jintemmu f'mudelli ta' x86 u Linux li mhumiex ippruvati, biss ittestjati li huma fidili għar-realtà. Jagħmlu suppożizzjonijiet dwar l-ambjent li xejn ma jiċċekkjahom waqt it-tħaddim. Pereżempju, jassumu li l-proċessur u l-kernel huma ħielsa minn bugs, li m'hemm l-ebda debugger imqabbad, u li xejn (inkluż il-programm innifsu) ma jikteb fil-memorja tiegħu permezz ta' `/proc`. Ara s-[sommarju tal-mudell tat-theddid](../../rattle/docs/THREAT_MODEL.md#the-machine) u s-suppożizzjonijiet sħaħ għal [Linux](../../x86-model/x86-user/docs/CLAIM.md) u [l-proċessur](../../x86-model/x86/docs/CLAIM.md).
- Il-verifika ma tipproteġikx minn fajl tal-build ostili jew cache avvelenata. Taqsamx cache ta' AnTT jew Bazel ma' nies jew xogħlijiet li ma tafdax.
- Rattle ma jagħti l-ebda garanzija dwar programmi mibnija mingħajr provi.
- L-iskripts f'`tools` u `tests` huma għal input fdat biss.

## Mistoqsijiet miftuħa

- **Effetti**: speċifikazzjoni tista' tgħid liema sejħiet tas-sistema tagħmel funzjoni, u jekk tistax tagħmel panic jew ma tintemmx, iżda kull affermazzjoni għandha l-mekkaniżmu tagħha. Sistema ta' effetti fil-lingwa tal-wiċċ tista' tgħaqqadhom?
- **Leġibbiltà tal-ispeċifikazzjonijiet**: kif nagħmlu l-ispeċifikazzjonijiet jinftiehmu minn qarrejja li ma jafux AnTT? U kif niddisinjaw "fond tas-suċċess" għall-adozzjoni tat-tattiċi?
- **Prova tal-ħelsien mid-deadlock b'allokazzjoni ta' stack u heap**: is-semantika ta' Rattle timmudella li jispiċċaw l-stack u l-heap, iżda għad ma tagħtix mod biex dan jiġi eskluż. Kif għandhom jidhru l-limiti tar-riżorsi fl-ispeċifikazzjonijiet, u kif għandhom jgħaddu minn back end li jottimizza?
- **Provi ta' liveness u ħin kostanti**: it-terminazzjoni tista' tiġi ppruvata, iżda l-proprjetajiet ta' liveness jew sigurtà li jmissu l-ħin u s-side channels ma jistgħux jiġu indikati.
- **Provi FFI**: is-sejħiet lejn C jieħdu speċifikazzjonijiet iddikjarati bħala assjomi, u l-ebda teorema ma tkopri l-binarju li joħroġ. Hemm mod ħafif biex jingħaqdu teoremi bejn il-lingwi?
- **Rattle għall-ipprogrammar tal-kernel**: Rattle jaqbel għall-ipprogrammar affidabbli tal-kernel, iżda jeħtieġ mira freestanding, mudell tal-hardware, u biċċiet ta' assembly li ma jsegwux il-konvenzjonijiet tas-sejħa.
- **Aktar miri**: kif nippruvaw crates tal-libreriji fuq ħafna konfigurazzjonijiet tal-build u sistemi operattivi? Illum x86-64 Linux mingħajr glibc biss huwa appoġġat.
- **Il-verifika f'skala akbar**: illum Rattle jivverifika proċess wieħed tal-userspace ta' Linux. Kif naslu sa teoremi ta' sistemi distribwiti kbar?
- **Adozzjoni inkrementali**: kif nagħmluha faċli li Rattle jiġi adottat bil-mod fi graff eżistenti ta' crates ta' Rust, u minn ekosistemi oħra bħal JavaScript, JVM u .NET?
- **Għodod u ġestjoni tal-pakketti**: Rattle bħalissa jassumi layout bħal monorepo mmaniġġjat minn Bazel u m'għandux reġistru tal-pakketti.

## Rikonoxximenti

Rattle jibni fuq għexieren ta' snin ta' xogħol mill-komunità tal-lingwi tal-ipprogrammar. L-aktar li aħna midjunin:

- **Rust**: is-sintassi, is-sistema tat-tipi, il-MIR u l-librerija ewlenija ta' Rattle jsegwu lil Rust, u l-borrow checker tagħna jsegwi lil Polonius. Id-disinn tagħna tal-pinning ġej mill-kitbiet ta' withoutboats, speċjalment Pinned Places (withoutboats, 2024).
- **RustBelt u s-suċċessuri tiegħu**: il-loġika tal-programmi tagħna tibni fuq Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) u l-estensjoni tiegħu (Gäher et al., OOPSLA 2026), u Nola (Matsushita et al., PLDI 2025).
- **Semantika**: is-semantika MIR tagħna tistrieħ fuq MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) u VIP (Lepigre et al., POPL 2022).
- **Terminazzjoni u ħelsien mid-deadlock**: insegwu Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) u Ghost Signals (Reinhard et al., CAV 2021).
- **Kompilazzjoni verifikata**: il-prova tal-back end tagħna ssegwi l-karti ta' CompCert (Leroy, CACM 2009) u Concurrent CompCert (Cuellar et al., Princeton TR 2020), u Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Kompilatur u runtime**: adottajna l-approċċ ta' Swift għall-generics, ħafna ottimizzazzjonijiet ta' LLVM, id-disinn orjentat lejn id-dejta tal-kompilatur ta' Zig u d-disinn tal-allokatur Mimalloc (Leijen et al., APLAS 2019).
- **Teorija tat-tipi**: AnTT jimplimenta Cartesian cubical type theory (Angiuli et al., MSCS 2021) b'tipi induttivi ogħla (Cavallo et al., POPL 2019). Jibni fuq cooltt, redtt, Agda, u cctt u smalltt ta' András Kovács, u l-librerija tiegħu ssegwi Lean u Mathlib.
- **Mudelli tal-proċessur u l-memorja**: nimplimentaw is-semantika operazzjonali mhux deterministika standard li tiddeskrivi proċessuri x86. Is-semantika tal-istruzzjonijiet hija bbażata fuq taħlita tal-manwali ta' Intel u AMD, u dejta tat-testijiet osservata bħal fi Stratified Synthesis (Heule et al., PLDI 2016). Nimmudellaw il-memorja x86-TSO (Sewell et al., CACM 2010).

Għal listi sħaħ ara x-[xogħol relatat ta' Rattle](../../rattle/RELATED_WORK.md), ir-[referenzi ta' AnTT](../../antt/docs/sources.md) u n-[notice](../../NOTICE).

## Grazzi

Grazzi talli tappoġġaw lil Open Rattle, [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) u [Latchkey](https://latchkey.dev).

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Liċenzja

Copyright 2026 Anthropic PBC

Sakemm `NOTICE` jew il-liċenzja ta' fajl jew folder ma tgħidx mod ieħor, il-kodiċi huwa taħt il-[Liċenzja Apache 2.0](../../LICENSE). [`NOTICE`](../../NOTICE) jelenka l-avviżi għal xogħol ta' partijiet terzi.
