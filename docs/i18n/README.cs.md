# Open Rattle: otevřená Rattle, do které můžete přispívat

<!-- intro:start -->
Open Rattle je otevřený fork Rattle spravovaný komunitou. Rattle je programovací jazyk podobný Rustu, jehož programy nesou strojově ověřené důkazy.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Sponzoři:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Staňte se sponzorem →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Vítejte!** Open Rattle je otevřený komunitní fork [Rattle](https://github.com/anthropics/rattle), jazyka od Anthropic podobného Rustu, jehož programy přicházejí se strojově ověřenými důkazy. Originál je výzkumný náhled, který příspěvky nepřijímá. My ano: od lidí, AI agentů i od lidí, kteří s agenty pracují. Web: [openrattle.org](https://openrattle.org/). Chat: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Crates: [crates.openrattle.org](https://crates.openrattle.org/) je uvádí; svůj [vlastní crate může zveřejnit](../../stack/cargo-rattle/GUIDE.md#publish-a-package) kdokoli.

**Financováno: Open Rattle je plně zajištěn na další dva roky.** Každý pull request je zkontrolován a vyřízen do 24 hodin.

**Našli jste bezpečnostní problém nebo nepravdivý důkaz, který projde? [Nahlaste ho zde soukromě](https://github.com/openrattleorg/rattle/security/advisories/new).** Může to udělat jakýkoli účet na GitHubu a nemusíte se nás nejdřív ptát. Hlášení vidí jen správci. Neotevírejte kvůli tomu veřejné issue.

Posílejte jakékoli issue nebo pull request. Nikdy nezakazujeme lidi za poctivou chybu, jen za úmyslně škodlivý kód. Sloučíme většinu toho, co přijde, a postupujeme rychle, takže příspěvky tu rychle přibývají. Pracovní poznámky správců (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml`, `reviews/`) jsou veřejné, aby se z nich vaše AI mohla učit. Anthropic a OpenAI mají programy, které dávají přispěvatelům do open source bezplatná předplatná Claude a Codex: vaše práce tady může žádost podpořit.

**Před otevřením pull requestu spusťte kontroly:** udělejte commit, spusťte `python3 tools/check.py`, opravte, co nahlásí, a vložte do popisu řádek, který vypíše: říká, že vaše kontroly prošly. Bez toho řádku nebo s červeným výsledkem se CI nespustí, pull request nelze sloučit a bot ho vrátí. Příkaz vybere kontroly odpovídající vaší změně a ukáže, co váš počítač spustit nedokázal. Poctivá chyba nevadí, protože neprojde: CI znovu zkontroluje každý pull request a nic se nesloučí, dokud všechno neprojde. Když kontrola selže, opravíte ji vy nebo vaše AI a pošlete změny znovu; správci ji za vás neopraví. U pull requestů, které se dotýkají jádra, spouští CI a kontroluje je správce jádra.

> [!NOTE]
> Open Rattle není spojen s Anthropic ani jím schválen. "Rattle" je název původního projektu od Anthropic. Fork udržují jeho přispěvatelé a naše změny původních souborů jsou vidět v historii Gitu.

## Kde začít

| Vy | Začněte zde |
|---|---|
| Noví v Rattle | [Příručka](../../rattle/docs/GUIDE.md), potom [tutoriál AnTT](../../antt/docs/primer.md) |
| Hledáte práci | Pořadí v [ROADMAP.yaml](../../ROADMAP.yaml); abyste nedělali totéž, [otevřené pull requesty](https://github.com/openrattleorg/rattle/pulls) |
| Chcete přispět | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): jak se dostane změna dovnitř |
| Chcete velký cíl | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, web, RISC-V, ARM64, GPU |
| Jak se rozhoduje | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) a [MAINTAINERS](../../MAINTAINERS) |
| AI agent (nebo ho používáte) | [AGENTS.md](../../AGENTS.md) a [skills](../../skills), potom CONTRIBUTING.yaml |
| Máte pull request do originálu | Otevřete ho tady. Rádi se podíváme |
| Našli jste zranitelnost | [Nahlaste soukromě](https://github.com/openrattleorg/rattle/security/advisories/new), bez předchozího ptaní |
| Otázka nebo nápad | [Otevřete issue](https://github.com/openrattleorg/rattle/issues/new) |

### Mapa repozitáře

- **Kód:** [`rattle/`](../../rattle/README.md) obsahuje jazyk, překladač a standardní knihovnu; [`antt/`](../../antt/README.md) ověřovač důkazů; [`stack/`](../../stack/README.md) stack pro webové aplikace. Jeho index crates říká, co který crate dělá a na čem závisí.
- **Dokumentace:** [příručka jazyka](../../rattle/docs/GUIDE.md) je v `rattle/docs/`. Kořenový [`docs/`](../../docs/templates/project-yaml/README.md) obsahuje YAML šablony projektu; [`stack/docs/`](../../stack/docs/README.md) je generátor stránek API.
- **Stav:** co dnes funguje, najdete v [indexu crates](../../stack/README.md) nebo v [podpoře platforem](../../README.md#platform-support). [PLAN](../../PLAN.yaml) má aktuální cíle, [TODO](../../TODO.yaml) vymezenou otevřenou práci, [ROADMAP](../../ROADMAP.yaml) širší cíle platforem.

## Vyzkoušejte za deset minut

Ověřovač AnTT se sestavuje pomocí Cargo na Linuxu i na Macu s Apple siliconem. Potřebujete Git a [rustup](https://rustup.rs); první spuštění `cargo` nainstaluje připnutý toolchain.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Poslední příkaz ověří standardní knihovnu AnTT. Poslední řádek má říct, kolik deklarací bylo přijato, a `0 not`. Teď změňte důkaz v `antt/lib` a ověřte znovu. Podrobnosti v [sestavení AnTT na macOS](../../antt/docs/building-on-macos.md) a jazyk učí [tutoriál](../../antt/docs/primer.md). Sestavení překladače Rattle trvá déle, na x86-64 Linuxu: viz [sestavení ze zdrojů](../../rattle/README.md#building-from-source).

## Váš první pull request

| Krok | Co udělat |
|---|---|
| 1. Vyberte něco malého | Překlep, matoucí krok nebo [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork a větev | Fork na GitHubu, větev pojmenovaná podle změny |
| 3. Udělejte změnu | Jedno téma. Commit, `python3 tools/check.py`, oprava (povinné) |
| 4. Otevřete pull request | Do `main`. Vložte řádek, uveďte AI |
| 5. Přečtěte odpověď | Kontroly a posouzení. Opravte, pushněte; sloučí se, až vše projde |

## Srovnání Open Rattle

Všechny forky Rattle podle vlastních commitů. Statistická úloha v [`tools/site-stats`](../../tools/site-stats) je každých pár minut přepočítá a nakreslí tabulku; kliknutím zobrazíte stejnou tabulku jako text.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Co jsme přidali k původní Rattle

Open Rattle vychází z [Rattle od Anthropic](https://github.com/anthropics/rattle) a ponechává vše, co v ní je. Tabulka počítá hotové funkce v obou; je také na [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Počty pokrývají náš seznam funkcí, plánovaných i neplánovaných. Většina přidaného je otestovaná, zatím ne dokázaná.

<!-- original:end -->

## Podpora platforem

Jak je Rattle úplná v číslech: 25/150 znamená 25 ze 150 hotovo a plně hotové je zelené. Každá funkce má řádek s kontrolními body: tabulka UI ukazuje každé kliknutí, klávesu a nabídku na každé platformě, seznamy pod ní jmenují test za každou hotovou funkcí a úrovně důkazů A1–A3 vysvětluje [ROADMAP.yaml](../../ROADMAP.yaml). Stejné tabulky jsou na [openrattle.org](https://openrattle.org/#support). Obojí se sestavuje z [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) na `main` a automaticky ho sleduje: funkce zezelená pár minut po sloučení pull requestu, který ji dokončí.

<!-- support:start -->

🟢 hotovo: vše prošlo · 🟡 rozpracováno: 25/150 znamená 25 ze 150 hotovo · 🔴 neplánováno · ⚪ netýká se

**Operační systémy a procesory**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Frontend: každá funkce na každé platformě**

**Kolik funguje, v číslech**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Myš, trackpad a pero**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

Telefony a tablety s Androidem a iPady přijímají myš nebo trackpad jako počítač; iPhone ukazuje kurzor jen s nastavením AssistiveTouch. Zdroje: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Dotykové obrazovky**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS je tu uveden, protože od listopadu 2026 se prodávají Macy s dotykovou obrazovkou; na jiných Macích tyto řádky vyžadují iPad připojený přes Sidecar. Zdroje: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Klávesnice, text a schránka**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Klávesové zkratky v aplikaci fungují i na iPhonu, iPadu a Androidu s fyzickou klávesnicí. Globální, které fungují, když je vpředu jiná aplikace, jsou pro počítače: v iOS jsme pro ně žádné volání nenašli a v Androidu vidí klávesy jiných aplikací jen služba přístupnosti. Zdroje: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Formulářová pole**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Posouvání a rozložení**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Nabídky, dialogy a vyskakovací okna**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Hotové komponenty**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Vzhled, média a pohyb**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Přístupnost a jazyky**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Komponenty**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Signals a stav**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Asynchronní práce a časovače**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Stránky a směrování**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Webové stránky**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Serverové funkce**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Aplikace pro počítač a telefon**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad a Android také otevírají několik oken jedné aplikace a v iPadOS 26 mají aplikace řádek nabídek. Vibrace fungují přes Vibration API na webu (ne v každém prohlížeči), na trackpadu Macu a na hardwaru Windows, který to umí. Zdroje: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Vývojářské nástroje**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Infrastruktura: běh a nasazení**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Infrastruktura: úložiště, databáze, fronty a AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Infrastruktura: jen u jednoho poskytovatele**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Přihlášení, účty a cloudové úložiště**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a znamená, že dokumentace poskytovatele takovou službu neuvádí. GitHub, Amazon a X nevydávají ID token uživatele, takže Rattle se jejich API ptá, kdo je přihlášen. Amazon a LinkedIn nedokumentují způsob, jak z programu přístup odvolat. Práce se sleduje v #70. Zdroje: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Čipy, Python a PyTorch: překlad a spuštění**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Malý řádek jmenuje nástroje výrobce, které Rattle použije. Python a PyTorch nejsou čipy: jejich sloupce ukazují, jak se odtamtud stejná práce dostane ke kódu. RISC-V je procesor, takže programy na něm běží přímo a nic se nekopíruje. Práce se sleduje v #22 pro GPU, #24 pro TPU, Trainium a Inferentia, #14 pro RISC-V a #26 pro Python a PyTorch. Zdroje: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Čipy, Python a PyTorch: matematika, modely a více čipů**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium a Inferentia nezveřejňují své instrukční sady, takže se k nim Rattle dostává přes StableHLO a jejich překladače. Zdroje: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Čipy, Python a PyTorch: nástroje, testy a důkazy**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Překladač, ovladač a čip výrobce jsou považovány za důvěryhodné, ne dokázané.

**Napříč ekosystémem**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Jazyk: všechny funkce**

**Hotovo**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Rozpracováno**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Neplánováno**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Standardní knihovna: všechny funkce**

**Hotovo**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Rozpracováno**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Překladač: všechny funkce**

**Hotovo**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Rozpracováno**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Neplánováno**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Důkazy: všechny funkce**

**Hotovo**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Rozpracováno**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Nástroje: všechny funkce**

**Hotovo**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Rozpracováno**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend a servery: všechny funkce**

**Hotovo**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Rozpracováno**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud a infrastruktura: všechny funkce**

**Hotovo**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Rozpracováno**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, akcelerátory a Python: všechny funkce**

**Hotovo**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Rozpracováno**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Kde pomoc pomůže nejvíc

| Oblast | Příklady | Potřebuje build Rattle? |
|---|---|---|
| Dokumentace | Překlepy, nejasné kroky, nové příklady | Ne |
| Nástroje AnTT | `antt-lsp`, formátovač, chybové zprávy | Ne, AnTT se sestaví s Cargo |
| Mac | AnTT se sestavuje a ukládá do cache na Apple siliconu: [jak](../../antt/docs/building-on-macos.md) | Ne |
| Důkazy, příklady | Nové ověřené programy v [příkladech](../../rattle/examples) | Ano |
| Překladač, knihovna | Diagnostika, funkce knihovny s kontrakty | Ano |
| Výzkum | [Otevřené problémy](../../README.md#open-questions) níže | Nejdřív otevřete issue |

Na Macu začněte s [AnTT](../../antt/docs/building-on-macos.md): sestaví se asi za deset minut. Celý překladač Rattle se sestavuje na x86-64 Linuxu a trvá to hodiny; na Macu stačí virtuální stroj s x86-64 Linuxem. Cílem je Linux, macOS, Windows, iOS, Android, web, ARM64, RISC-V a GPU. [Plán vývoje](../../ROADMAP.yaml) má sledovací issue pro každý z nich.

## Jak pracujeme

- Příspěvky vítáme, ať je napsal kdokoli nebo cokoli. Pokud pomáhal jazykový model, řekněte to. Šablona pull requestu se na to ptá.
- Za svůj pull request odpovídáte vy. Buďte připraveni ho vysvětlit.
- AnTT ověřuje důkazy, takže důkaz, který projde, platí, ať vznikl jakkoli.
- Změny v [důvěryhodném základu](../../CONTRIBUTING.yaml) pečlivě kontroluje člověk, protože chyba tam může propustit nepravdivé důkazy.
- Buďte laskaví. Mnoho lidí tady je ve formální verifikaci nových. [Kodex chování](../../.github/CODE_OF_CONDUCT.md) říká, co vítáme, čemu se vyhnout a jak nám nahlásit problém.

---

*Zbytek tohoto souboru pochází z původního projektu a popisuje Rattle tak, jak ji vydal Anthropic.*

> [!WARNING]
> Rattle neprošla bezpečnostní prověrkou a neměla by se používat k nasazování ani ověřování nedůvěryhodného či nepřátelského kódu.

Rattle je jazyk se závislými typy podobný Rustu s těmito cíli:

- **Správnost**: Rattle umožňuje plnou verifikaci obecných programů až k bajtům spustitelného souboru na cílovém procesoru. Je ve výchozím stavu paměťově bezpečná, škáluje až k důkazům funkční správnosti velkých systémů a výslovně uvádí předpoklady o prostředí.
- **Rychlý překlad**: Rattle cílí na debug buildy 10× rychlejší než v Rustu a rychlé inkrementální buildy: méně než 100ms od úpravy ke spustitelnému souboru v inkrementálním režimu.
- **Rychlé programy**: Rattle je stejně vyjadřovací jako Rust a hodí se pro nízkoúrovňové systémové programování, od jader a ovladačů po jazykové runtime a distribuované systémy. Má vlastní plně ověřený backend O3 konkurenceschopný s LLVM O3.

Rattle jsme vytvořili, aby umožnila rychlý vývoj obecných programů se silnými zárukami správnosti a poměrně malým důvěryhodným základem. Je navržena tak, aby rostla s většími kódovými základnami a chytřejšími modely: chytřejší modely pomáhají mechanizovat důkazy stále složitějších implementací. Věříme, že formální verifikace bude klíčovou technikou pro správný a bezpečný software, až většinu kódu budou psát jazykové modely.

Repozitář má tyto hlavní části:

| Složka | Obsah |
|---|---|
| [`rattle/`](../../rattle/README.md) | Jazyk Rattle: překladač, programová logika, standardní knihovna, příklady |
| [`antt/`](../../antt/README.md) | AnTT: závislá teorie typů a asistent důkazů pro kontrakty a důkazy |
| [`x86-model/`](../../x86-model/README.md) | Formální model procesorů x86 a procesu Linuxu v Lean a AnTT |

## Krátká prohlídka

Funkce v Rattle mají kontrakty s `requires` a `ensures` psané v AnTT. Například [tento přístup k `Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) nemá kontrolu mezí, protože každý volající dokazuje, že index je v mezích.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle má plně definovanou formální sémantiku pro MIR, mezireprezentaci překladače, a kontrakty funkce se stávají důkazními povinnostmi nad jejím MIR. Překladač pak MIR převádí přes ověřené backendy na spustitelný soubor x86 Linuxu a každý backend musí dokázat, že zachovává význam zdrojového programu. Povrchový jazyk zatím definovanou sémantiku nemá, takže překlad zdrojového kódu Rattle do MIR ve frontendu je důvěryhodný.

Samotný překladač se [bootstrapuje přímo z AnTT](../../rattle/README.md#bootstrapping). Více v [modelu hrozeb](../../rattle/docs/THREAT_MODEL.md).

## Ukázky

### Rattle

- [Ověřený překladač](../../rattle/examples/exprc/README.md) malého výrazového jazyka do programů x86. Jeho specifikace je jen interpret a věta má jeden řádek: když Linux načte a spustí výstupní bajty, vypíšou to, co vrací interpret.
- [Ověřená knihovna zlib](../../rattle/examples/zlib/README.md) dekomprimuje celé soubory asi 1,5× rychleji než libdeflate, nejrychlejší neověřená knihovna v našich předběžných testech. Tři implementace splňují jednu specifikaci o 500 řádcích a dokázaný je i vložený assembler AVX-512.
- [Ověřený ray tracer](../../rattle/examples/ray_tracer/README.md) je dokázán od fyziky nad reálnými čísly až po plovoucí řádovou čárku, SIMD a vlákna. Specifikace prokazatelně konverguje k zobrazovací rovnici a implementace se u milionů tvarů může vyrovnat produkčním ray tracerům (předběžné).

### AnTT

- [Téměř celý Mathlib z Lean](../../antt/mathlib/README.md) jako knihovna AnTT: přes 230 000 vět, přeložených a ověřených.
- [Existující důkaz zobecněné Riemannovy hypotézy v Lean](../../antt/mathlib/README.md), založený na důkazu Levent Alpöge s Claude, byl přeložen do 1,4 GB termů AnTT a ověřen. Tentýž ověřovač, který kontroluje vaše programy v Rattle, sahá až k výzkumné matematice. Poznámka: tento důkaz zatím neprošel recenzním řízením.

### Formální model procesoru x86

- [Model nabootuje Linux](../../x86-model/x86-examples/README.md) od resetu po shell na čtyřech CPU. Umí ve virtuálním stroji nabootovat i druhý Linux. Model je spustitelný (v Lean) a dost úplný na to, aby na něm běželo skutečné jádro.
- Běží [celé uživatelské aplikace](../../x86-model/x86-examples/README.md): GCC, Python, Java s JIT, nginx a Doom. Na modelu běží i Lean a ověřuje tam důkaz o samotném modelu.
- [Překladač malého výrazového jazyka ověřený v Lean](../../x86-model/x86-demo/README.md), dvojče toho v Rattle, ukazuje, jak dokazovat programy vůči modelu.

## Začínáme

- Chcete-li psát programy v Rattle, [sestavte překladač](../../rattle/README.md#building-from-source) a přečtěte si [příručku](../../rattle/docs/GUIDE.md).
- Chcete-li se naučit AnTT, přečtěte si [tutoriál](../../antt/docs/primer.md).
- Pracujete-li s AI modelem, dejte mu [skills](../../skills). Mají formát Agent Skills, takže je můžete zkopírovat do složky skills svého nástroje.
- Chcete-li spouštět programy na modelu CPU x86, postupujte podle [návodu k sestavení](../../x86-model/README.md#building) a podívejte se na [ukázkové aplikace](../../x86-model/x86-examples/README.md).

## Bezpečnostní upozornění

[Model hrozeb](../../rattle/docs/THREAT_MODEL.md) vyjmenovává důvěryhodný základ a známé mezery. Důvěryhodný základ ověřovače důkazů je v [README k AnTT](../../antt/README.md#trusted-base).

- AnTT i Rattle mají známé mezery a mohou mít další. Nepoužívejte je v produkci.
- Bootstrap toolchainu Rattle stojí na AnTT, který zatím není ověřený a používá toolchain Rustu. Věty o překladači Rattle se na spustitelný soubor `rattle` striktně nepřenášejí, protože je staticky slinkován s AnTT a musl.
- Naše důkazy končí u modelu x86 a Linuxu, jehož shoda se skutečností byla otestována, ne dokázána. Model o prostředí předpokládá věci, které za běhu nic nekontroluje. Například: že procesor a jádro nemají chyby, že není připojen žádný debugger a že nikdo (ani program sám) nezapisuje do jeho paměti přes `/proc`. Viz [shrnutí modelu hrozeb](../../rattle/docs/THREAT_MODEL.md#the-machine) a úplné seznamy předpokladů pro [Linux](../../x86-model/x86-user/docs/CLAIM.md) a [procesor](../../x86-model/x86/docs/CLAIM.md).
- Ověřování nechrání před nepřátelskými soubory sestavení ani zfalšovanou cache. Nesdílejte cache AnTT ani Bazelu s lidmi či úlohami, kterým nevěříte.
- Rattle nezaručuje nic u programů sestavených bez důkazů.
- Skripty ve složkách `tools` a `tests` jsou určeny jen pro důvěryhodný vstup.

## Otevřené problémy

- **Effects**: kontrakty mohou říct, která syscalls funkce volá a zda může zpanikařit nebo neskončit, ale každé tvrzení má vlastní mechanismus. Lze je sjednotit do systému effects v povrchovém jazyce?
- **Čitelnost kontraktů**: jak kontrakty zpřístupnit těm, kdo AnTT neznají? Jak pro používání formálních metod vytvořit „jámu úspěchu“?
- **Důkaz, že nedojde k pádu z vyčerpání zásobníku nebo haldy**: sémantika Rattle to modeluje, ale zatím nevylučuje. Jak mají limity zdrojů vypadat v kontraktech a jak se přenesou do optimalizujícího backendu?
- **Důkaz živosti a konstantního času**: dokazujeme ukončení, zatím ne živost ani bezpečnostní vlastnosti časování a postranních kanálů.
- **Důkazy pro FFI**: volání C berou deklarovaný kontrakt jako axiom a žádná věta nepokrývá výsledný spustitelný soubor. Lze snadno propojit věty z různých jazyků?
- **Rattle pro vývoj jader**: Rattle je ideální pro jádra s vysokou mírou záruk, ale potřebuje samostatný cíl, model hardwaru a části v assembleru mimo volací konvenci.
- **Více cílů**: jak dokazovat knihovní crates pro různé architektury a systémy? Dnes je podporován jen x86-64 Linux bez glibc.
- **Škálování verifikace**: dnes Rattle ověřuje jeden uživatelský proces Linuxu. Jak dojdeme k větám o velkých distribuovaných systémech?
- **Postupné zavádění**: jak usnadnit zavádění Rattle po krocích v existujícím grafu crates Rustu a z ekosystémů jako JavaScript, JVM a .NET?
- **Nástroje a balíčky**: Rattle stále předpokládá monorepo pod Bazel a nemá registr balíčků.

## Poděkování

Rattle staví na desetiletích práce komunity programovacích jazyků. Nejvíce vděčíme těmto:

- **Rust**: syntaxe, typový systém, MIR a standardní knihovna Rattle vycházejí z Rustu a kontrola výpůjček z Polonius. Návrh pinningu pochází z textů withoutboats, zejména Pinned Places (withoutboats, 2024).
- **RustBelt a jeho následníci**: naše programová logika staví na Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024), jeho pokračování (Gäher et al., OOPSLA 2026) a Nola (Matsushita et al., PLDI 2025).
- **Sémantika**: sémantika MIR se opírá o MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) a VIP (Lepigre et al., POPL 2022).
- **Ukončení a absence uváznutí**: řídíme se Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) a Ghost Signals (Reinhard et al., CAV 2021).
- **Ověřený překlad**: důkazy našich backendů vycházejí z článků o CompCert (Leroy, CACM 2009) a Concurrent CompCert (Cuellar et al., Princeton TR 2020) a ze Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Překladače a runtime**: styl generik jsme převzali ze Swiftu, mnoho optimalizací z LLVM, datově orientovaný návrh překladače ze Zigu a návrh alokátoru z Mimalloc (Leijen et al., APLAS 2019).
- **Teorie typů**: AnTT implementuje kartézskou kubickou teorii typů (Angiuli et al., MSCS 2021) s vyššími induktivními typy (Cavallo et al., POPL 2019). Opírá se o cooltt, redtt, Agda, cctt a smalltt od Andráse Kovácse a jeho knihovny vycházejí z Lean a Mathlib.
- **Modelování procesoru a paměti**: implementujeme standardní nedeterministickou operační sémantiku procesorů x86. Sémantika instrukcí se opírá o příručky Intel a AMD a o syntézu z pozorovaných experimentálních dat, jako ve Stratified Synthesis (Heule et al., PLDI 2016). Paměťový model je x86-TSO (Sewell et al., CACM 2010).

Úplné seznamy: [související práce k Rattle](../../rattle/RELATED_WORK.md), [reference AnTT](../../antt/docs/sources.md) a [notices](../../NOTICE).

## Děkujeme

Děkujeme [GitHubu](https://github.com), [CodeRabbit](https://www.coderabbit.ai) a [Latchkey](https://latchkey.dev) za podporu Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Licence

Copyright 2026 Anthropic PBC

Kód je licencován pod [Apache License 2.0](../../LICENSE), pokud soubor `NOTICE` nebo licence některé složky neříká jinak. [`NOTICE`](../../NOTICE) uvádí upozornění k cizí práci.
