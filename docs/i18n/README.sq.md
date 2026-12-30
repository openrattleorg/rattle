# Open Rattle: Rattle me kod të hapur ku mund të kontribuoni

<!-- intro:start -->
Open Rattle është një fork nga komuniteti me kod të hapur i Rattle, një gjuhë programimi e ngjashme me Rust, programet e së cilës kanë prova të kontrolluara nga makina.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Sponsorët:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Bëhuni sponsor →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Mirë se vini!** Open Rattle është një fork nga komuniteti me kod të hapur i [Rattle](https://github.com/anthropics/rattle), gjuhës së Anthropic të ngjashme me Rust, programet e së cilës kanë prova të kontrolluara nga makina. Upstream është një parashikim kërkimor që nuk pranon kontribute. Këtu pranojmë: nga njerëz, nga agjentë AI dhe nga njerëz që punojnë me agjentë. Faqja: [openrattle.org](https://openrattle.org/). Bisedë: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Paketa: [crates.openrattle.org](https://crates.openrattle.org/) i liston, dhe kushdo mund të [publikojë](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Financimi është siguruar: Open Rattle është plotësisht i qëndrueshëm për dy vitet e ardhshme.** Çdo pull request shikohet dhe vendoset brenda 24 orësh.

**Gjetët një të metë sigurie ose një provë të rreme që kalon? [Njoftoni privatisht këtu](https://github.com/openrattleorg/rattle/security/advisories/new).** Çdo llogari GitHub mund ta dërgojë dhe nuk keni nevojë të na pyesni më parë. Vetëm maintainer-ët mund ta shohin. Ju lutemi mos hapni një issue publike për të.

Mos ngurroni të dërgoni çdo issue ose pull request. Nuk bllokojmë askënd për gabim të ndershëm, vetëm për kod dashakeq me dashje. Bëjmë merge shumicës së asaj që vjen dhe lëvizim shpejt, kështu që kontributet këtu rriten shpejt. Shënimet e vetë maintainer-ëve (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` dhe `reviews/`) janë publike, kështu që AI juaj mund të mësojë prej tyre. Anthropic dhe OpenAI kanë programe që u japin kontribuesve të kodit të hapur plane falas Claude dhe Codex: puna juaj këtu mund të mbështesë aplikimin tuaj.

**Para se të hapni një pull request, ekzekutoni kontrollet:** bëni commit, ekzekutoni `python3 tools/check.py`, rregulloni atë që raporton dhe ngjitni rreshtin e shtypur në përshkrimin e PR: ai dëshmon se kontrollet tuaja janë të gjelbra. Pa të, ose me përgjigje të kuqe, CI nuk do të ekzekutohet, PR nuk mund të bëhet merge dhe një bot jua kthen. Komanda zgjedh kontrollet për ndryshimin tuaj dhe liston atë që makina juaj nuk mundi të ekzekutonte. Një gabim i ndershëm është në rregull, sepse nuk do të rrëshqasë: CI rikontrollon çdo pull request dhe asgjë nuk bëhet merge derisa të kalojë çdo kontroll. Nëse njëri dështon, ju ose AI juaj e rregulloni dhe bëni sërish push; maintainer-ët nuk e rregullojnë për ju. Për një pull request që prek core, një core maintainer ekzekuton CI dhe e shqyrton.

> [!NOTE]
> Open Rattle nuk është i lidhur me Anthropic dhe nuk është miratuar prej saj. "Rattle" është emri i projektit upstream të Anthropic. Ky fork mbahet nga contributor-ët e tij, dhe ndryshimet tona në skedarët upstream janë në historinë Git.

## Filloni këtu

| Ju jeni | Nisni te |
|---|---|
| I ri në Rattle | [Udhëzuesi](../../rattle/docs/GUIDE.md), pastaj [AnTT primer](../../antt/docs/primer.md) |
| Në kërkim pune | [ROADMAP.yaml](../../ROADMAP.yaml) për radhën, [pull request të hapura](https://github.com/openrattleorg/rattle/pulls) për të mos përsëritur |
| Gati të kontribuoni | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): si hyn një ndryshim |
| Në kërkim të një synimi të madh | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, web, RISC-V, ARM64, GPU |
| Si merren vendimet | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) dhe [MAINTAINERS](../../MAINTAINERS) |
| Agjent AI (ose dikush që e drejton) | [AGENTS.md](../../AGENTS.md) dhe [skills](../../skills), pastaj CONTRIBUTING.yaml |
| Me një PR në upstream | Hapeni këtu. Me kënaqësi e shohim |
| Keni gjetur një të metë | [Njoftoni privatisht](https://github.com/openrattleorg/rattle/security/advisories/new), pa pasur nevojë të pyesni më parë |
| Me pyetje ose ide | [Hapni një issue](https://github.com/openrattleorg/rattle/issues/new) |

### Harta e repozitorit

- **Kodi:** [`rattle/`](../../rattle/README.md) mban gjuhën, kompiluesin dhe standard library; [`antt/`](../../antt/README.md) proof checker-in; [`stack/`](../../stack/README.md) stack-un e aplikacioneve web. Indeksi i crate-ve tregon çfarë bën çdo crate dhe nga çfarë varet.
- **Dokumentet:** [udhëzuesi i gjuhës](../../rattle/docs/GUIDE.md) është në `rattle/docs/`. [`docs/`](../../docs/templates/project-yaml/README.md) në rrënjë mban shabllonet YAML të projektit; [`stack/docs/`](../../stack/docs/README.md) është mjeti që gjeneron faqet API.
- **Gjendja:** nisni te [indeksi i crate-ve](../../stack/README.md) ose [mbështetja e platformave](../../README.md#platform-support) për të ditur çfarë funksionon tani. [PLAN](../../PLAN.yaml) liston synimet aktuale, [TODO](../../TODO.yaml) detyrat konkrete të hapura dhe [ROADMAP](../../ROADMAP.yaml) synimet afatgjata të platformave.

## Provojeni në dhjetë minuta

Kontrolluesi i provave AnTT ndërtohet me Cargo në Linux dhe në Mac me Apple silicon. Duhen Git dhe [rustup](https://rustup.rs); ekzekutimi i parë i `cargo` instalon toolchain-in e fiksuar.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Komanda e fundit kontrollon standard library të AnTT. Rreshti i saj i fundit duhet të raportojë sa deklarata u pranuan dhe `0 not`. Tani mund të ndryshoni një provë në `antt/lib` dhe ta kontrolloni sërish. Më shumë te [build i AnTT në macOS](../../antt/docs/building-on-macos.md), dhe [primer](../../antt/docs/primer.md) mëson gjuhën. Ndërtimi i kompiluesit Rattle zgjat më shumë, në x86-64 Linux: shihni [build nga burimi](../../rattle/README.md#building-from-source).

## Pull request-i juaj i parë

| Hapi | Çfarë të bëni |
|---|---|
| 1. Zgjidhni diçka të vogël | Gabim shtypi, hap i paqartë në dokumente ose një [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork dhe branch | Bëni fork këtij repozitori në GitHub dhe hapni një branch me emrin e ndryshimit |
| 3. Bëni ndryshimin | Një temë. Bëni commit, ekzekutoni `python3 tools/check.py` dhe rregulloni çfarë raporton (e detyrueshme) |
| 4. Hapni pull request | Drejt `main`. Ngjitni rreshtin e shtypur në shabllon dhe tregoni modelin AI nëse ndihmoi |
| 5. Lexoni përgjigjen | Kontrollet dhe shqyrtimi kthehen. Rregulloni gjetjet dhe bëni push; kur kalon gjithçka, bëhet merge |

## Si krahasohet Open Rattle

Të gjitha fork-et e Rattle, të renditura sipas commit-eve të veta. Një stats job në [`tools/site-stats`](../../tools/site-stats) i rinumëron çdo pak minuta dhe e rivizaton këtë tabelë; klikoni për ta parë si tekst.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Çfarë i shtuam Rattle origjinal

Open Rattle nis nga [Rattle i Anthropic](https://github.com/anthropics/rattle) dhe ruan gjithçka që ka. Tabela numëron veçoritë e gatshme të të dyve; është edhe te [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Numëruar sipas listës sonë të veçorive, të planifikuara ose jo. Shumica e asaj që shtuam është testuar, ende e paprovuar.

<!-- original:end -->

## Mbështetja e platformave

Sa nga Rattle është gati, i numëruar: 25/150 do të thotë 25 nga 150, një numër i plotë është i gjelbër. Çdo veçori ka rreshtin dhe pikat e kontrollit: tabela UI tregon çdo gjest, tast dhe meny në çdo platformë, listat poshtë saj emërtojnë testin pas çdo veçorie të gatshme; [ROADMAP.yaml](../../ROADMAP.yaml) shpjegon nivelet e provës A1 deri A3. Të njëjtat tabela te [openrattle.org](https://openrattle.org/#support). Të dyja krijohen nga [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) në `main` dhe e ndjekin vetë: një veçori bëhet e gjelbër pak minuta pasi hyn pull request-i që e përfundon.

<!-- support:start -->

🟢 Gati: të gjitha pikat e kontrollit u plotësuan · 🟡 Në punë: 25/150 do të thotë 25 nga 150 të plotësuara · 🔴 Jo e planifikuar · ⚪ Nuk zbatohet

**Sistemet operative dhe procesorët**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Front end dhe UI: çdo veçori në çdo platformë**

**Sa funksionon, i numëruar**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Mausi, trackpad-i dhe stilolapsi**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad, telefonat dhe tabletët Android pranojnë maus ose trackpad si një kompjuter; iPhone shfaq tregues vetëm përmes cilësimit AssistiveTouch. Burimet: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, hyrja në ekrane të mëdha](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Ekranet me prekje**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS është këtu sepse Mac-ët me ekran me prekje dolën në shitje në nëntor 2026; në Mac-ët e tjerë këta rreshta kërkojnë një iPad përmes Sidecar. Burimet: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, dizajnimi për macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Tastiera, teksti dhe clipboard**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Shkurtoret brenda aplikacionit funksionojnë edhe në iPhone, iPad dhe Android me tastierë fizike. Shkurtoret globale, që funksionojnë kur një aplikacion tjetër është përpara, janë për sistemet desktop: nuk gjetëm thirrje iOS për to, dhe në Android vetëm një accessibility service sheh tastet për aplikacionet e tjera. Burimet: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, shkurtoret e tastierës](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Fushat e formularëve**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Lëvizja dhe paraqitja**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Menytë, dialogët dhe pop-up**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Komponentë të gatshëm**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Pamja, media dhe animacioni**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Aksesueshmëria dhe gjuhët**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Komponentët**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Sinjalet dhe gjendja**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Puna asinkrone dhe timer-at**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Faqet dhe routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Faqet web**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Funksionet e serverit**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Aplikacionet në kompjuter ose telefon**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad dhe Android hapin gjithashtu disa dritare të një aplikacioni, dhe iPadOS 26 ka një shirit menyje për aplikacionet. Dridhja mbulon Vibration API të web-it (jo në çdo shfletues), trackpad-et e Mac dhe pajisjet Windows që e kanë. Burimet: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Mjetet e zhvilluesit**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Infrastruktura: ekzekutimi dhe deploy**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Infrastruktura: ruajtja, bazat e të dhënave, radhët dhe AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Infrastruktura: e ofron vetëm një ofrues**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Hyrja, llogaritë dhe ruajtja në cloud**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a do të thotë se dokumentacioni i vetë ofruesit nuk tregon një shërbim të tillë. GitHub, Amazon dhe X nuk i lëshojnë përdoruesit ID token, ndaj Rattle do të pyeste API-n e tyre kush hyri. Amazon dhe LinkedIn nuk dokumentojnë si një aplikacion ta anulojë aksesin. Puna ndiqet në #70. Burimet: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Çipat, Python dhe PyTorch: kompilimi dhe ekzekutimi**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Fjalët e shkurtra emërtojnë mjetin e vetë prodhuesit që përdor Rattle. Python dhe PyTorch nuk janë çipa: kolonat e tyre thonë si arrin ajo gjë te kodi i shkruar në to. RISC-V është procesor, kështu që programet funksionojnë drejtpërdrejt në të dhe asgjë nuk kopjohet aty. Puna ndiqet në #22 për GPU, #24 për TPU, Trainium dhe Inferentia, #14 për RISC-V dhe #26 për Python dhe PyTorch. Burimet: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Çipat, Python dhe PyTorch: matematika, modelet dhe shumë çipa**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium dhe Inferentia nuk publikojnë set instruksionesh, ndaj Rattle i arrin përmes StableHLO dhe kompiluesve të tyre. Burimet: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch në Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Çipat, Python dhe PyTorch: mjetet, testet dhe provat**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Kompiluesit, driver-it dhe çipit të prodhuesit u besohet, nuk janë provuar.

**Në të gjithë stack-un**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Gjuha: çdo veçori**

**Gati**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Në punë**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Jo e planifikuar**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Standard library: çdo veçori**

**Gati**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Në punë**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Kompiluesi: çdo veçori**

**Gati**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Në punë**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Jo e planifikuar**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Provat: çdo veçori**

**Gati**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Në punë**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Mjetet: çdo veçori**

**Gati**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Në punë**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend dhe serverë: çdo veçori**

**Gati**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Në punë**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud dhe infrastruktura: çdo veçori**

**Gati**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Në punë**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, përshpejtuesit dhe Python: çdo veçori**

**Gati**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Në punë**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Vende të mira për të ndihmuar

| Fusha | Shembuj | Duhet build i Rattle? |
|---|---|---|
| Dokumentet | Gabime shtypi, hapa të paqartë, më shumë shembuj në udhëzues | Jo |
| Mjetet AnTT | `antt-lsp`, një formatues, mesazhet e gabimeve | Jo, AnTT ndërtohet me Cargo |
| Mac | AnTT ndërtohet dhe ruhet në cache në Apple silicon: [si](../../antt/docs/building-on-macos.md) | Jo |
| Prova dhe shembuj | Programe të reja të kontrolluara te [shembujt](../../rattle/examples) | Po |
| Kompiluesi dhe libraria | Diagnostika, funksione librarie me kontrata | Po |
| Kërkimi | [Pyetjet e hapura](../../README.md#open-questions) më poshtë | Hapni një issue më parë |

Në Mac, filloni me [AnTT](../../antt/docs/building-on-macos.md): ndërtohet për më pak se dhjetë minuta. Kompiluesi i plotë Rattle ndërtohet në x86-64 Linux dhe zgjat orë; në Mac shkon një VM x86-64 Linux. Synimi është Linux, macOS, Windows, iOS, Android, web, ARM64, RISC-V dhe GPU. [Udhërrëfyesi](../../ROADMAP.yaml) ka një tracking issue për secilën.

## Si punojmë

- Çdo kontribut është i mirëpritur, kushdo ose çfarëdo që e shkroi. Nëse ndihmoi një LLM, thoni. Shablloni i PR pyet.
- Ju përgjigjeni për PR-në tuaj. Jini gati ta shpjegoni.
- Provat kontrollohen nga AnTT, kështu që një provë që kalon vlen, sido që të jetë shkruar.
- Ndryshimet në [bazën e besuar](../../CONTRIBUTING.yaml) marrin shqyrtim të kujdesshëm njerëzor, sepse një bug aty mund të lejojë prova të rreme.
- Jini të sjellshëm. Shumë këtu janë të rinj në verifikimin formal. [Udhëzimet e komunitetit](../../.github/CODE_OF_CONDUCT.md) thonë çfarë duam të shohim, çfarë jo dhe si të na tregoni kur diçka nuk shkon.

---

*Pjesa tjetër e këtij README është nga upstream dhe përshkruan Rattle siç e nxori Anthropic.*

> [!WARNING]
> Rattle nuk është audituar për siguri dhe nuk duhet përdorur për deploy, as për të verifikuar kod të pabesueshëm ose dashakeq.

Rattle është një gjuhë e ngjashme me Rust me tipe të varura, me këto synime:

- **Saktësia**: Rattle ofron mundësinë e verifikimit të programeve me qëllim të përgjithshëm nga fillimi në fund, deri te bajtët e executable që ekzekutohen në procesorin objektiv. Si parazgjedhje mbulon sigurinë e memories, por shtrihet deri te provimi i saktësisë funksionale të sistemeve të mëdha dhe i tregon hapur supozimet për mjedisin.
- **Kompilim i shpejtë**: Rattle synon build debug 10x më të shpejtë se Rust dhe build inkrementalë të shpejtë, më pak se 100ms nga redaktimi te binary në mënyrë inkrementale.
- **Binary të shpejtë**: Rattle është aq shprehëse sa Rust dhe e përshtatshme për programim sistemesh në nivel të ulët, nga bërthamat e OS dhe driver-at te runtime-t e gjuhëve dhe sistemet e shpërndara. Ka një backend O3 self-hosted plotësisht të verifikuar që konkurron me LLVM O3.

E ndërtuam Rattle që të mundësojë programe performante me qëllim të përgjithshëm me garanci të fortë saktësie dhe bazë kodi të besuar relativisht të vogël. Dizajni i Rattle është për të shkallëzuar me baza kodi të mëdha dhe me inteligjencë në rritje të modeleve, ku modele më të zgjuara mund të ndihmojnë të mekanizohen prova për implementime gjithnjë e më të ndërlikuara. Besojmë se kur LLM shkruajnë shumicën e kodit, verifikimi formal i programeve është teknologji e rëndësishme për të ndërtuar programe të sakta dhe të sigurta.

Në këtë repozitor ka disa artefakte kryesore:

| Dosja | Përmbajtja |
|---|---|
| [`rattle/`](../../rattle/README.md) | Gjuha Rattle: kompiluesi, logjika e programit, standard library dhe shembuj |
| [`antt/`](../../antt/README.md) | AnTT, një teori tipesh të varura dhe proof assistant për kontrata dhe prova |
| [`x86-model/`](../../x86-model/README.md) | Model formal i procesorëve x86 dhe proceseve Linux në Lean dhe AnTT |

## Përmbledhje

Funksionet në Rattle shënohen me kontrata `requires` dhe `ensures` të shprehura në AnTT. Për shembull, ky accessor i [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) nuk ka kontroll kufijsh, sepse çdo thirrës provon se indeksi është brenda kufijve.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle ka një semantikë formale plotësisht të përcaktuar mbi MIR, paraqitjen e ndërmjetme të kompiluesit, dhe kontratat e funksioneve ngrihen në detyrime prove mbi MIR. Pastaj kompiluesi e ul MIR në executable x86 Linux përmes backend-eve të veta të verifikuara, secili prej të cilëve duhet të provojë se semantika e programit burim ruhet. Meqë gjuha surface ende nuk ka semantikë të përcaktuar, frontend-it i besohet për kompilimin e burimit Rattle në MIR.

Vetë kompiluesi bën [bootstrap drejtpërdrejt nga AnTT](../../rattle/README.md#bootstrapping). Më shumë te [modeli ynë i kërcënimeve](../../rattle/docs/THREAT_MODEL.md).

## Demonstrime

### Rattle

- Një [kompilues i verifikuar](../../rattle/examples/exprc/README.md) nga një gjuhë e vogël shprehjesh te executable x86. Specifikimi i tij është thjesht një interpretues, dhe teorema është një rresht: nëse Linux ngarkon dhe ekzekuton bajtët që ai nxjerr, ata shtypin atë që kthen interpretuesi.
- Një [zlib i verifikuar](../../rattle/examples/zlib/README.md) që dekompreson skedarë të plotë rreth 1.5x më shpejt se libdeflate, libraria më e shpejtë e paverifikuar në benchmark-un tonë paraprak. Tre implementime plotësojnë të njëjtin specifikim 500 rreshtash, dhe madje inline AVX-512 assembly është provuar.
- Një [ray tracer i verifikuar](../../rattle/examples/ray_tracer/README.md): i provuar nga fizika mbi numra realë deri te floating point, SIMD dhe threads. Është provuar se specifikimi i tij konvergjon te ekuacioni i rendering, dhe implementimi konkurron me ray tracer industrialë në miliona forma (paraprakisht).

### AnTT

- [Pothuajse i gjithë Mathlib i Lean](../../antt/mathlib/README.md) si librari AnTT: mbi 230,000 teorema të përkthyera dhe të kontrolluara.
- [Një provë ekzistuese Lean e hipotezës së përgjithësuar të Riemann-it](../../antt/mathlib/README.md), bazuar në një provë të Levent Alpöge krijuar me Claude, e përkthyer në një proof term AnTT 1.4 GB dhe e kontrolluar. I njëjti checker që verifikon programet tuaja Rattle shkallëzohet deri te matematika kërkimore. Vini re se kjo provë ende nuk është shqyrtuar nga ekspertë.

### Model formal i procesorit x86

- [Linux niset në model](../../x86-model/x86-examples/README.md), nga reset te shell në katër procesorë. Madje mund të nisë një Linux të dytë brenda një makine virtuale. Modeli është i ekzekutueshëm (në Lean) dhe mjaft i plotë për të ekzekutuar një bërthamë të vërtetë.
- [Programe të plota user-space](../../x86-model/x86-examples/README.md) si GCC, Python, Java me JIT, nginx dhe Doom funksionojnë. Madje Lean funksionon në model dhe kontrollon një provë për vetë modelin ndërsa ekzekutohet brenda tij.
- Një analog i versionit Rattle, një [kompilues i verifikuar i gjuhës së vogël të shprehjeve në Lean](../../x86-model/x86-demo/README.md), tregon si provohen programet kundrejt modelit.

## Fillimi

- Për të shkruar programe në Rattle, [ndërtoni kompiluesin](../../rattle/README.md#building-from-source) dhe lexoni [udhëzuesin](../../rattle/docs/GUIDE.md).
- Për të mësuar AnTT, lexoni [primer](../../antt/docs/primer.md).
- Për të punuar me një model AI, jepini [skills](../../skills). Ato ndjekin formatin Agent Skills, ndaj mund të kopjohen në dosjen skills të mjetit tuaj.
- Për të ekzekutuar binary në modelin e procesorit x86, ndiqni [udhëzimet e tij të build](../../x86-model/README.md#building) dhe shihni [programet demo](../../x86-model/x86-examples/README.md).

## Shënime sigurie

[Modeli i kërcënimeve](../../rattle/docs/THREAT_MODEL.md) liston bazën e besuar dhe boshllëqet e njohura. [README i AnTT](../../antt/README.md#trusted-base) përshkruan bazën e besuar të proof checker-it.

- AnTT dhe Rattle kanë që të dy boshllëqe të njohura dhe ndoshta më shumë. Ju lutemi mos përdorni asnjërin në production.
- Toolchain-i bootstrap i Rattle aktualisht varet nga AnTT i paverifikuar, që varet nga toolchain-i i Rust. Meqë executable `rattle` lidh statikisht AnTT dhe musl, teoremat për kompiluesin Rattle nuk vlejnë rreptësisht për të.
- Provat tona përfundojnë te një model i x86 dhe Linux, besnikëria e të cilit ndaj atyre të vërtetave nuk është provuar, vetëm testuar. Ai bën supozime për mjedisin që asgjë nuk i kontrollon gjatë ekzekutimit. Për shembull, supozon se procesori dhe bërthama nuk kanë bug, se nuk është lidhur debugger dhe se askush (përfshirë vetë programin) nuk shkruan në memorien e tij përmes `/proc`. Shihni [përmbledhjen e modelit të kërcënimeve](../../rattle/docs/THREAT_MODEL.md#the-machine) dhe listat e plota të supozimeve për [Linux](../../x86-model/x86-user/docs/CLAIM.md) dhe [procesorin](../../x86-model/x86/docs/CLAIM.md).
- Kontrolli nuk mbron nga skedarë build armiqësorë ose cache e falsifikuar. Mos ndani cache të AnTT ose Bazel me njerëz ose job që nuk u besoni.
- Rattle nuk jep asnjë garanci për një program të ndërtuar pa prova.
- Skriptet në `tools` dhe `tests` janë vetëm për input të besuar.

## Pyetje të hapura

- **Efektet**: kontratat mund të thonë cilat thirrje sistemi bën një funksion dhe nëse mund të bëjë panic ose të mos përfundojë, por çdo pretendim ka mekanizmin e vet. A mund të bashkohen në gjuhën surface me një sistem effect?
- **Lexueshmëria e kontratave**: si të bëhen kontratat të kuptueshme për lexues që nuk e njohin AnTT? Dhe si të dizajnohet një "gropë suksesi" për përvetësimin e metodave formale?
- **Provimi i abort-freedom me stack dhe heap overflow**: semantika e Rattle modelon stack dhe heap overflow, por ende nuk jep mekanizëm për t'i përjashtuar. Si duhet të duken kufizimet e burimeve në kontrata dhe të kalojnë te backend-i optimizues?
- **Provimi i liveness dhe constant time**: mund të provojmë përfundimin, por nuk mund të tregojmë liveness ose veti sigurie që lidhen me timing dhe side channel.
- **Provimi i FFI**: thirrjet në C e marrin kontratën e deklaruar si aksiomë, dhe asnjë teoremë nuk mbulon executable që rezulton. A ka një mënyrë të lehtë për të lidhur teorema mes gjuhëve?
- **Rattle për zhvillim bërthame**: Rattle përshtatet mirë për zhvillim të besueshëm të bërthamës, por kërkon objektiv freestanding, model të harduerit dhe assembly stub që nuk përputhen me calling convention.
- **Më shumë objektiva**: si duhet të provohen crate-t e librarisë në disa arkitektura dhe OS? Aktualisht mbështesim vetëm x86-64 Linux pa glibc.
- **Shkallëzimi i verifikimit**: Rattle aktualisht verifikon një proces të vetëm userspace Linux. Si të shkallëzohet te teorema për sisteme të mëdha të shpërndara?
- **Përvetësimi gradual**: si të lehtësohet përvetësimi gradual i Rattle në një graf ekzistues crate-sh Rust, si dhe nga ekosisteme të tjera si JavaScript, JVM dhe .NET?
- **Menaxhimi i toolchain dhe paketave**: Rattle aktualisht supozon një strukturë si monorepo të menaxhuar me Bazel dhe nuk ka registry paketash.

## Mirënjohje

Rattle mbështetet në dekada pune të komunitetit të gjuhëve të programimit. Më shumë u detyrohemi:

- **Rust**: sintaksa, sistemi i tipeve, MIR dhe standard library e Rattle ndjekin Rust, dhe borrow checker-i ynë ndjek Polonius. Dizajni ynë i pinning vjen nga shkrimet e withoutboats, veçanërisht Pinned Places (withoutboats, 2024).
- **RustBelt dhe pasuesit**: logjika jonë e programit ndërtohet mbi Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) dhe vazhdimin e tij (Gäher et al., OOPSLA 2026), si dhe Nola (Matsushita et al., PLDI 2025).
- **Semantika**: semantika jonë MIR mbështetet te MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) dhe VIP (Lepigre et al., POPL 2022).
- **Përfundimi dhe liria nga deadlock**: ndjekim Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) dhe Ghost Signals (Reinhard et al., CAV 2021).
- **Kompilimi i verifikuar**: provat tona të backend-it ndjekin punimet për CompCert (Leroy, CACM 2009) dhe Concurrent CompCert (Cuellar et al., Princeton TR 2020), si dhe Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Kompiluesit dhe runtime**: morëm qasjen e Swift për generics, shumë optimizime të LLVM, dizajnin data-oriented të kompiluesit të Zig dhe dizajnin e allocator-it të Mimalloc (Leijen et al., APLAS 2019).
- **Teoria e tipeve**: AnTT implementon Cartesian cubical type theory (Angiuli et al., MSCS 2021) me higher inductive types (Cavallo et al., POPL 2019). Mbështetet te cooltt, redtt, Agda dhe cctt e smalltt të András Kovács, dhe libraritë e tij ndjekin Lean dhe Mathlib.
- **Modelimi i procesorit dhe memories**: implementojmë një semantikë operacionale standarde jodeterministe që përshkruan procesorët x86. Semantika e instruksioneve bazohet në manualet e Intel dhe AMD, si dhe në sintezë nga të dhëna eksperimentale të vëzhguara në stilin e Stratified Synthesis (Heule et al., PLDI 2016). Implementojmë modelin e memories x86-TSO (Sewell et al., CACM 2010).

Për listat e plota shihni [punët e lidhura të Rattle](../../rattle/RELATED_WORK.md), [referencat e AnTT](../../antt/docs/sources.md) dhe [notice](../../NOTICE).

## Faleminderit

Faleminderit [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) dhe [Latchkey](https://latchkey.dev) për mbështetjen e Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Licenca

Copyright 2026 Anthropic PBC

Përveç kur një skedar `NOTICE` ose licencë në një dosje thotë ndryshe, kodi është nën [Apache License 2.0](../../LICENSE). [`NOTICE`](../../NOTICE) liston njoftimet për punën e të tjerëve.
