# Open Rattle: మీరు సహకరించగల ఓపెన్ సోర్స్ Rattle

<!-- intro:start -->
Open Rattle అనేది Rattle యొక్క ఓపెన్ సోర్స్ కమ్యూనిటీ ఫోర్క్; Rust లాంటి ఈ ప్రోగ్రామింగ్ భాష ప్రోగ్రామ్‌లు యంత్రం తనిఖీ చేసే రుజువులను కలిగి ఉంటాయి.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**స్పాన్సర్లు:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[స్పాన్సర్ అవ్వండి →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**స్వాగతం!** Open Rattle అనేది [Rattle](https://github.com/anthropics/rattle) యొక్క ఓపెన్ సోర్స్ కమ్యూనిటీ ఫోర్క్; Anthropic యొక్క Rust లాంటి ఈ భాష ప్రోగ్రామ్‌లు యంత్రం తనిఖీ చేసే రుజువులతో వస్తాయి. అసలు ప్రాజెక్ట్ సహకారం స్వీకరించని పరిశోధన ప్రివ్యూ. మేం స్వీకరిస్తాం: మనుషులు, AI ఏజెంట్లు, ఏజెంట్లతో పనిచేసేవారి నుంచి. వెబ్‌సైట్: [openrattle.org](https://openrattle.org/). చాట్: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). ప్యాకేజీలు: [crates.openrattle.org](https://crates.openrattle.org/) జాబితా చేస్తుంది; ఎవరైనా [తమది ప్రచురించవచ్చు](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**నిధులు సురక్షితం: వచ్చే రెండేళ్లు Open Rattle పూర్తిగా నిలకడగా ఉంటుంది.** ప్రతి pull request 24 గంటల్లో సమీక్షించి నిర్ణయిస్తాం.

**భద్రతా లోపం లేదా ఉత్తీర్ణమయ్యే తప్పుడు రుజువు కనిపించిందా? [ఇక్కడ ప్రైవేట్‌గా తెలియజేయండి](https://github.com/openrattleorg/rattle/security/advisories/new).** ఏ GitHub ఖాతా అయినా నివేదిక పంపవచ్చు; ముందుగా మమ్మల్ని అడగనక్కర్లేదు. మెయింటెయినర్లు మాత్రమే చూస్తారు. దాని కోసం బహిరంగ issue తెరవకండి.

ఏ issue లేదా pull request అయినా సంకోచం లేకుండా పంపండి. నిజాయితీ తప్పుకు ఎవరినీ నిషేధించం, ఉద్దేశపూర్వక దురుద్దేశ కోడ్‌కు మాత్రమే. వచ్చే వాటిలో చాలావరకు విలీనం చేసి వేగంగా కదులుతాం, కాబట్టి ఇక్కడ సహకారాలు త్వరగా పోగవుతాయి. మెయింటెయినర్ నోట్స్ (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml`, `reviews/`) బహిరంగం, కాబట్టి మీ AI వాటి నుంచి నేర్చుకోవచ్చు. Anthropic, OpenAI ఓపెన్ సోర్స్ సహకారులకు ఉచిత Claude, Codex ప్లాన్‌లు ఇచ్చే ప్రోగ్రామ్‌లు నడుపుతున్నాయి: ఇక్కడి మీ పని మీ దరఖాస్తుకు తోడ్పడవచ్చు.

**pull request తెరిచే ముందు, తనిఖీలు నడపండి:** commit చేసి, `python3 tools/check.py` నడిపి, అది చూపినవి సరిచేసి, అది ముద్రించే లైన్‌ను PR వివరణలో అతికించండి: అది మీ తనిఖీలు ఆకుపచ్చ అని ప్రకటిస్తుంది. అది లేకపోయినా, ఎరుపు ఫలితం ఉన్నా, CI నడవదు, PR విలీనం కాదు, bot దాన్ని తిరిగి పంపుతుంది. మీరు మార్చిన దాన్ని బట్టి కమాండ్ తనిఖీలు ఎంచుకుని, మీ కంప్యూటర్ నడపలేని వాటిని ముద్రిస్తుంది. నిజాయితీ తప్పులు ఫర్వాలేదు, అవి దాటి వెళ్లవు: CI ప్రతి pull request ను మళ్లీ తనిఖీ చేస్తుంది, ప్రతి తనిఖీ ఉత్తీర్ణమయ్యే వరకు ఏదీ విలీనం కాదు. ఒకటి విఫలమైతే, మీరు లేదా మీ AI దాన్ని సరిచేసి మళ్లీ పంపండి; మెయింటెయినర్లు మీ కోసం సరిచేయరు. కోర్‌ను తాకే pull request లపై లీడ్ మెయింటెయినర్ CI నడిపి, సమీక్షిస్తారు.

> [!NOTE]
> Open Rattle కు Anthropic తో అనుబంధం లేదు, దాని ఆమోదం పొందినది కాదు. “Rattle” అనేది Anthropic అసలు ప్రాజెక్ట్ పేరు. ఈ ఫోర్క్‌ను దాని సహకారులు నడుపుతున్నారు; అసలు ఫైళ్లకు మా మార్పులు Git చరిత్రలో ఉన్నాయి.

## ఇక్కడ మొదలుపెట్టండి

| మీరు | ఇక్కడి నుంచి మొదలుపెట్టండి |
|---|---|
| Rattle కు కొత్త | [గైడ్](../../rattle/docs/GUIDE.md), తర్వాత [AnTT ట్యుటోరియల్](../../antt/docs/primer.md) |
| చేయడానికి ఏదైనా వెతుకుతున్నారు | క్రమానికి [ROADMAP.yaml](../../ROADMAP.yaml), పని రెండుసార్లు కాకుండా [తెరిచి ఉన్న pull request లు](https://github.com/openrattleorg/rattle/pulls) |
| సహకరించడానికి సిద్ధం | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): మార్పు ఎలా చేరుతుంది |
| పెద్ద లక్ష్యం వెతుకుతున్నారు | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, వెబ్, RISC-V, ARM64, GPU |
| నిర్ణయాలు ఎలా తీసుకుంటాం | [GOVERNANCE.yaml](../../GOVERNANCE.yaml), [MAINTAINERS](../../MAINTAINERS) |
| AI ఏజెంట్ (లేదా దాన్ని నడిపేవారు) | [AGENTS.md](../../AGENTS.md), [skills](../../skills), తర్వాత CONTRIBUTING.yaml |
| అసలు ప్రాజెక్ట్‌కు PR ఉన్నవారు | ఇక్కడ తెరవండి. సంతోషంగా సమీక్షిస్తాం |
| భద్రతా లోపం కనుగొన్నారు | [ప్రైవేట్‌గా తెలియజేయండి](https://github.com/openrattleorg/rattle/security/advisories/new), ముందుగా అడగనక్కర్లేదు |
| ప్రశ్న లేదా ఆలోచన ఉంది | [issue తెరవండి](https://github.com/openrattleorg/rattle/issues/new) |

### రిపోజిటరీ మ్యాప్

- **కోడ్:** [`rattle/`](../../rattle/README.md) లో భాష, కంపైలర్, స్టాండర్డ్ లైబ్రరీ; [`antt/`](../../antt/README.md) ప్రూఫ్ చెకర్; [`stack/`](../../stack/README.md) వెబ్ అప్లికేషన్ స్టాక్. దాని crates సూచిక ఒక్కొక్కటి ఏమి చేస్తుందో, దేనిపై ఆధారపడుతుందో చూపుతుంది.
- **డాక్యుమెంటేషన్:** [భాష గైడ్‌లు](../../rattle/docs/GUIDE.md) `rattle/docs/` లో ఉన్నాయి. రూట్‌లోని [`docs/`](../../docs/templates/project-yaml/README.md) లో ప్రాజెక్ట్ YAML టెంప్లేట్‌లు; [`stack/docs/`](../../stack/docs/README.md) API పేజీలు తయారుచేసే సాధనం.
- **స్థితి:** ఇప్పుడు ఏది పనిచేస్తుందో చూడటానికి [crates సూచిక](../../stack/README.md) లేదా [ప్లాట్‌ఫారం మద్దతు](../../README.md#platform-support) తో మొదలుపెట్టండి. [PLAN](../../PLAN.yaml) ప్రస్తుత లక్ష్యాలను, [TODO](../../TODO.yaml) నిర్దిష్ట ఓపెన్ పనులను, [ROADMAP](../../ROADMAP.yaml) దీర్ఘకాల ప్లాట్‌ఫారం లక్ష్యాలను జాబితా చేస్తాయి.

## పది నిమిషాల్లో ప్రయత్నించండి

ప్రూఫ్ చెకర్ AnTT, Linux, Apple silicon Mac లపై Cargo తో బిల్డ్ అవుతుంది. Git, [rustup](https://rustup.rs) కావాలి; మొదటి `cargo` రన్ నిర్దేశిత టూల్‌చెయిన్‌ను ఇన్‌స్టాల్ చేస్తుంది.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

చివరి కమాండ్ AnTT స్టాండర్డ్ లైబ్రరీని తనిఖీ చేస్తుంది. దాని చివరి లైన్ ఎన్ని డిక్లరేషన్లు ఆమోదించబడ్డాయో, `0 not` అని చూపాలి. ఇప్పుడు `antt/lib` లో ఒక రుజువు మార్చి మళ్లీ తనిఖీ చేయవచ్చు. [macOS పై AnTT బిల్డ్ చేయడం](../../antt/docs/building-on-macos.md) లో వివరాలు, [ట్యుటోరియల్](../../antt/docs/primer.md) భాష నేర్పుతుంది. Rattle కంపైలర్ x86-64 Linux పై బిల్డ్ కావడానికి ఎక్కువ సమయం పడుతుంది: [సోర్స్ నుంచి బిల్డ్](../../rattle/README.md#building-from-source) చూడండి.

## మీ మొదటి pull request

| దశ | చేయాల్సింది |
|---|---|
| 1. చిన్నది ఎంచుకోండి | అక్షరదోషం, అస్పష్టమైన డాక్ దశ, లేదా [మంచి మొదటి issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork, బ్రాంచ్ | GitHub లో రిపోజిటరీ fork చేసి, మార్పు పేరుతో బ్రాంచ్ సృష్టించండి |
| 3. మార్పు చేయండి | ఒకే అంశం. commit, `python3 tools/check.py`, అది చూపినవి సరిచేయండి (తప్పనిసరి) |
| 4. pull request తెరవండి | `main` కు. ముద్రించిన లైన్ టెంప్లేట్‌లో అతికించి, సహాయపడిన AI మోడల్ పేరు రాయండి |
| 5. సమాధానాలు చదవండి | సమీక్ష, వ్యాఖ్యలు వస్తాయి. సరిచేసి మళ్లీ push చేయండి; అన్నీ ఉత్తీర్ణమైతే విలీనం |

## Open Rattle పోలిక

సొంత commit ల ప్రకారం అన్ని Rattle ఫోర్క్‌లు. [`tools/site-stats`](../../tools/site-stats) లోని గణాంక పని కొన్ని నిమిషాలకొకసారి ఈ పట్టికను మళ్లీ లెక్కించి గీస్తుంది; అదే పట్టికను పాఠ్యంలో చూడటానికి క్లిక్ చేయండి.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## అసలు Rattle పై మేం జోడించేవి

Open Rattle [Anthropic యొక్క Rattle](https://github.com/anthropics/rattle) నుంచి వస్తుంది, దానిలో ఉన్నదంతా ఉంచుతుంది. ఈ పట్టిక రెండింటిలో పూర్తయిన ఫీచర్లను లెక్కిస్తుంది; ఇది [openrattle.org](https://openrattle.org/#original) లో కూడా ఉంది.

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

ప్రణాళికలో ఉన్నా లేకపోయినా, మా ఫీచర్ జాబితాల ప్రకారం లెక్కించాం. మేం జోడించే వాటిలో చాలావరకు పరీక్షించినవి, ఇంకా రుజువు కానివి.

<!-- original:end -->

## ప్లాట్‌ఫారం మద్దతు

Rattle లో ఎంత పూర్తయింది: 25/150 అంటే 150 లో 25 పూర్తి; పూర్తి లెక్క ఆకుపచ్చ. ప్రతి ఫీచర్‌కు సొంత వరుస, తనిఖీ కేంద్రాలు ఉంటాయి: UI పట్టికలు ప్రతి ప్లాట్‌ఫారంలో ప్రతి క్లిక్, కీ, మెనూ చూపుతాయి; వాటి కింది జాబితాలు పూర్తయిన ప్రతి ఫీచర్ టెస్ట్‌ను పేర్కొంటాయి; [ROADMAP.yaml](../../ROADMAP.yaml) A1 నుంచి A3 రుజువు స్థాయిలను వివరిస్తుంది. అవే పట్టికలు [openrattle.org](https://openrattle.org/#support) లో ఉన్నాయి. రెండూ `main` లోని [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) నుంచి నిర్మించబడి దాన్ని వాటంతట అవే అనుసరిస్తాయి: ఒక ఫీచర్‌ను పూర్తిచేసిన pull request విలీనమైన కొన్ని నిమిషాల్లో అది ఆకుపచ్చగా మారుతుంది.

<!-- support:start -->

🟢 పూర్తి: అన్ని తనిఖీ కేంద్రాలు నెరవేరాయి · 🟡 తయారవుతోంది: 25/150 అంటే 150 లో 25 పూర్తి · 🔴 ప్రణాళికలో లేదు · ⚪ వర్తించదు

**ఆపరేటింగ్ సిస్టమ్‌లు, ప్రాసెసర్లు**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**ఫ్రంటెండ్, UI: ప్రతి ప్లాట్‌ఫారంలో ప్రతి ఫీచర్**

**ఎంత పనిచేస్తుంది, లెక్కించాం**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**మౌస్, ట్రాక్‌ప్యాడ్, పెన్**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad, Android ఫోన్లు, టాబ్లెట్లు కంప్యూటర్‌లాగే మౌస్ లేదా ట్రాక్‌ప్యాడ్‌ను స్వీకరిస్తాయి; iPhone AssistiveTouch సెట్టింగ్ ద్వారా మాత్రమే పాయింటర్ చూపుతుంది. మూలాలు: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**టచ్‌స్క్రీన్**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

టచ్‌స్క్రీన్ Mac లు 2026 నవంబర్ నుంచి అమ్మకంలో ఉన్నందున macOS ఇక్కడ ఉంది; ఇతర Mac లలో ఈ వరుసలకు Sidecar ద్వారా కలిపిన iPad కావాలి. మూలాలు: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**కీబోర్డ్, పాఠ్యం, క్లిప్‌బోర్డ్**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

యాప్ లోపలి షార్ట్‌కట్‌లు హార్డ్‌వేర్ కీబోర్డ్ ఉన్న iPhone, iPad, Android లలో కూడా పనిచేస్తాయి. మరో యాప్ ముందున్నప్పుడూ పనిచేసే గ్లోబల్ షార్ట్‌కట్‌లు డెస్క్‌టాప్ సిస్టమ్‌లకు: iOS లో దానికి కాల్ ఏదీ మాకు కనిపించలేదు, Android లో యాక్సెసిబిలిటీ సేవ మాత్రమే ఇతర యాప్‌ల కీలను చూస్తుంది. మూలాలు: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**ఫారమ్ ఫీల్డ్‌లు**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**స్క్రోలింగ్, లేఅవుట్**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**మెనూలు, డైలాగ్‌లు, పాప్‌అప్‌లు**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**సిద్ధంగా ఉన్న కాంపోనెంట్లు**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**రూపం, మీడియా, యానిమేషన్**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**యాక్సెసిబిలిటీ, భాషలు**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**కాంపోనెంట్లు**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**సిగ్నళ్లు, స్టేట్**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**అసింక్ పని, టైమర్లు**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**పేజీలు, రూటింగ్**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**వెబ్ పేజీ**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**సర్వర్ ఫంక్షన్లు**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**కంప్యూటర్ లేదా ఫోన్‌లో యాప్**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad, Android కూడా ఒక యాప్ యొక్క అనేక విండోలు తెరుస్తాయి; iPadOS 26 యాప్‌లకు మెనూ బార్ ఇస్తుంది. వైబ్రేషన్‌లో వెబ్ Vibration API (అన్ని బ్రౌజర్లలో లేదు), Mac ట్రాక్‌ప్యాడ్‌లు, మద్దతిచ్చే Windows పరికరాలు ఉన్నాయి. మూలాలు: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**డెవలపర్ సాధనాలు**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**మౌలిక సదుపాయాలు: నడపడం, అమలు**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**మౌలిక సదుపాయాలు: నిల్వ, డేటాబేస్‌లు, క్యూలు, AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**మౌలిక సదుపాయాలు: ఒకే ప్రొవైడర్ వద్ద ఉన్నవి**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**సైన్-ఇన్, ఖాతాలు, క్లౌడ్ సేవ్‌లు**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a అంటే ప్రొవైడర్ డాక్యుమెంటేషన్‌లో అలాంటి సేవ లేదు. GitHub, Amazon, X యూజర్ ID token ఇవ్వవు, కాబట్టి ఎవరు సైన్ ఇన్ అయ్యారో Rattle వాటి API ని అడుగుతుంది. ప్రోగ్రామ్ నుంచి అనుమతి ఉపసంహరించే మార్గాన్ని Amazon, LinkedIn డాక్యుమెంట్ చేయలేదు. ఈ పని #70 లో ట్రాక్ అవుతోంది. మూలాలు: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**చిప్‌లు, Python, PyTorch: కంపైల్, రన్**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

చిన్న పదాలు Rattle వాడనున్న తయారీదారు సొంత సాధనాల పేర్లు. Python, PyTorch చిప్‌లు కావు: వాటిలో రాసిన కోడ్‌కు అదే విషయం ఎలా చేరుతుందో వాటి నిలువు వరుసలు చెబుతాయి. RISC-V ఒక ప్రాసెసర్, కాబట్టి ప్రోగ్రామ్ దానిపై నేరుగా నడుస్తుంది, దానికి ఏమీ కాపీ కాదు. ఈ పని GPU కు #22, TPU, Trainium, Inferentia కు #24, RISC-V కు #14, Python, PyTorch కు #26 లో ట్రాక్ అవుతోంది. మూలాలు: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**చిప్‌లు, Python, PyTorch: గణితం, మోడళ్లు, అనేక చిప్‌లు**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium, Inferentia తమ ఇన్‌స్ట్రక్షన్ సెట్‌ను ప్రచురించవు, కాబట్టి Rattle వాటిని StableHLO, వాటి సొంత కంపైలర్ల ద్వారా చేరుతుంది. మూలాలు: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**చిప్‌లు, Python, PyTorch: సాధనాలు, టెస్టులు, రుజువులు**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

తయారీదారుల కంపైలర్లు, డ్రైవర్లు, చిప్‌లను నమ్ముతాం, రుజువు చేయలేదు.

**మొత్తం స్టాక్ అంతటా**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**భాష: ప్రతి ఫీచర్**

**పూర్తి**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**తయారవుతోంది**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**ప్రణాళికలో లేదు**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**స్టాండర్డ్ లైబ్రరీ: ప్రతి ఫీచర్**

**పూర్తి**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**తయారవుతోంది**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**కంపైలర్: ప్రతి ఫీచర్**

**పూర్తి**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**తయారవుతోంది**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**ప్రణాళికలో లేదు**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**రుజువులు: ప్రతి ఫీచర్**

**పూర్తి**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**తయారవుతోంది**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**సాధనాలు: ప్రతి ఫీచర్**

**పూర్తి**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**తయారవుతోంది**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**బ్యాకెండ్, సర్వర్లు: ప్రతి ఫీచర్**

**పూర్తి**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**తయారవుతోంది**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**క్లౌడ్, మౌలిక సదుపాయాలు: ప్రతి ఫీచర్**

**పూర్తి**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**తయారవుతోంది**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, యాక్సిలరేటర్లు, Python: ప్రతి ఫీచర్**

**పూర్తి**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**తయారవుతోంది**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## ఎక్కడ సహాయపడవచ్చు

| రంగం | ఉదాహరణలు | Rattle బిల్డ్ చేయాలా? |
|---|---|---|
| డాక్యుమెంటేషన్ | అక్షరదోషాలు, అస్పష్ట దశలు, గైడ్‌లలో మరిన్ని ఉదాహరణలు | లేదు |
| AnTT సాధనాలు | `antt-lsp`, ఫార్మాటర్, ఎర్రర్ సందేశాలు | లేదు, AnTT Cargo తో బిల్డ్ అవుతుంది |
| Mac | AnTT Apple silicon పై బిల్డ్ అయి క్యాష్ అవుతుంది: [ఎలా](../../antt/docs/building-on-macos.md) | లేదు |
| రుజువులు, ఉదాహరణలు | [ఉదాహరణల్లో](../../rattle/examples) కొత్త ధృవీకరించిన ప్రోగ్రామ్‌లు | అవును |
| కంపైలర్, లైబ్రరీ | డయాగ్నోస్టిక్స్, ఒప్పందాలు గల లైబ్రరీ ఫంక్షన్లు | అవును |
| పరిశోధన | కింది [ఓపెన్ ప్రశ్నలు](../../README.md#open-questions) | ముందుగా issue తెరవండి |

Mac పై [AnTT](../../antt/docs/building-on-macos.md) తో మొదలుపెట్టండి: సుమారు పది నిమిషాల్లో బిల్డ్ అవుతుంది. పూర్తి Rattle కంపైలర్ x86-64 Linux పై బిల్డ్ అవుతుంది, గంటలు పడుతుంది; Mac పై x86-64 Linux వర్చువల్ మెషీన్ సహాయపడుతుంది. లక్ష్యాలు Linux, macOS, Windows, iOS, Android, వెబ్, ARM64, RISC-V, GPU. [రోడ్‌మ్యాప్‌లో](../../ROADMAP.yaml) ఒక్కొక్కదానికి ట్రాకింగ్ issue ఉంది.

## మేం ఎలా పనిచేస్తాం

- ఎవరు లేదా ఏది రాసినా, ప్రతి సహకారానికి స్వాగతం. LLM సహాయపడితే చెప్పండి. PR టెంప్లేట్ అడుగుతుంది.
- మీ PR కు మీదే బాధ్యత. దాన్ని వివరించడానికి సిద్ధంగా ఉండండి.
- AnTT రుజువులను తనిఖీ చేస్తుంది, కాబట్టి ఉత్తీర్ణమయ్యే రుజువు ఎలా రాసినా చెల్లుతుంది.
- [నమ్మకపు పునాదికి](../../CONTRIBUTING.yaml) చేసే మార్పులకు జాగ్రత్తగా మానవ సమీక్ష ఉంటుంది, ఎందుకంటే అక్కడ ఒక తప్పు తప్పుడు రుజువులను ఉత్తీర్ణం చేయగలదు.
- దయగా ఉండండి. ఇక్కడ చాలామంది ఫార్మల్ వెరిఫికేషన్‌కు కొత్త. మేం ఏమి చూడాలనుకుంటున్నామో, ఏది నివారించాలో, ఏదైనా తప్పు జరిగితే ఎలా చెప్పాలో మా [కమ్యూనిటీ నియమాలు](../../.github/CODE_OF_CONDUCT.md) చెబుతాయి.

---

*ఈ README లోని మిగతా భాగం అసలు ప్రాజెక్ట్ నుంచి వస్తుంది; Anthropic విడుదల చేసినట్లుగా Rattle ను వివరిస్తుంది.*

> [!WARNING]
> Rattle కు భద్రతా ఆడిట్ జరగలేదు, కాబట్టి నమ్మలేని లేదా దురుద్దేశ కోడ్‌ను అమలు చేయడానికి లేదా ధృవీకరించడానికి వాడకూడదు.

Rattle అనేది డిపెండెంట్ టైప్స్ గల Rust లాంటి భాష, ఈ లక్ష్యాలతో:

- **సరైనతనం**: లక్ష్య ప్రాసెసర్‌పై ఎగ్జిక్యూటబుల్ బైట్ల వరకు సాధారణ ప్రయోజన ప్రోగ్రామ్‌ల ఎండ్-టు-ఎండ్ ధృవీకరణను Rattle సాధ్యం చేస్తుంది. డిఫాల్ట్‌గా మెమరీ భద్రతను కవర్ చేస్తుంది, కానీ పెద్ద సిస్టమ్‌ల ఫంక్షనల్ సరైనతన రుజువుల వరకు విస్తరిస్తుంది, పరిసరాల గురించిన ఊహలను స్పష్టంగా చెబుతుంది.
- **వేగవంతమైన కంపైలేషన్**: Rust కంటే 10 రెట్లు వేగవంతమైన debug బిల్డ్‌లు, ఇంక్రిమెంటల్ మోడ్‌లో ఎడిట్ నుంచి binary వరకు 100ms లోపు వేగవంతమైన ఇంక్రిమెంటల్ బిల్డ్‌లు Rattle లక్ష్యం.
- **వేగవంతమైన binary లు**: Rattle, Rust అంత వ్యక్తీకరణ శక్తి గలది; OS kernel లు, డ్రైవర్ల నుంచి భాషా రన్‌టైమ్‌లు, డిస్ట్రిబ్యూటెడ్ సిస్టమ్‌ల వరకు లో-లెవల్ సిస్టమ్స్ ప్రోగ్రామింగ్‌కు సరిపోతుంది. LLVM O3 తో పోటీపడే, పూర్తిగా ధృవీకరించిన, స్వయంగా కంపైల్ చేసుకున్న O3 బ్యాకెండ్ దానికి ఉంది.

బలమైన సరైనతన హామీలు, సాపేక్షంగా చిన్న నమ్మకపు పునాది గల అధిక పనితీరు సాధారణ ప్రయోజన ప్రోగ్రామ్‌ల అభివృద్ధిని సాధ్యం చేయడానికి Rattle నిర్మిస్తున్నాం. దాని డిజైన్ పెద్ద కోడ్‌బేస్‌లతో, మోడళ్ల తెలివితో పెరగాలి; తెలివైన మోడళ్లు మరింత సంక్లిష్టమైన అమలుల రుజువులను యాంత్రీకరించడంలో సహాయపడతాయి. LLM లు ఎక్కువ కోడ్ రాసే కాలంలో సరైన, సురక్షిత సాఫ్ట్‌వేర్‌కు ఫార్మల్ ప్రోగ్రామ్ వెరిఫికేషన్ కీలక సాంకేతికత అని నమ్ముతున్నాం.

ఈ రిపోజిటరీలో కొన్ని ప్రధాన భాగాలు ఉన్నాయి:

| డైరెక్టరీ | విషయాలు |
|---|---|
| [`rattle/`](../../rattle/README.md) | Rattle భాష: కంపైలర్, ప్రోగ్రామ్ లాజిక్, స్టాండర్డ్ లైబ్రరీ, ఉదాహరణలు |
| [`antt/`](../../antt/README.md) | AnTT, ఒప్పందాలు, రుజువులు రాసే డిపెండెంట్ టైప్ థియరీ, ప్రూఫ్ అసిస్టెంట్ |
| [`x86-model/`](../../x86-model/README.md) | Lean, AnTT లలో x86 ప్రాసెసర్, Linux ప్రాసెస్ యొక్క ఫార్మల్ మోడల్ |

## అవలోకనం

Rattle ఫంక్షన్లకు AnTT లో చెప్పిన `requires`, `ensures` ఒప్పందాలు జోడించబడతాయి. ఉదాహరణకు, ఈ [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) యాక్సెస్‌లో బౌండ్స్ చెక్ లేదు, ఎందుకంటే ప్రతి కాలర్ ఇండెక్స్ హద్దుల్లో ఉందని రుజువు చేస్తాడు.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

కంపైలర్ ఇంటర్మీడియట్ రూపమైన MIR పై Rattle కు పూర్తిగా నిర్వచించిన ఫార్మల్ సెమాంటిక్స్ ఉంది; ఫంక్షన్ ఒప్పందాలు దాని MIR పై రుజువు బాధ్యతలుగా మారతాయి. తర్వాత కంపైలర్ ధృవీకరించిన బ్యాకెండ్ ద్వారా MIR ను x86 Linux ఎగ్జిక్యూటబుల్స్‌గా మారుస్తుంది; ప్రతిదీ మూల ప్రోగ్రామ్ సెమాంటిక్స్‌ను కాపాడుతుందని రుజువు చేయాలి. పై భాషకు ఇంకా నిర్వచించిన సెమాంటిక్స్ లేనందున, Rattle సోర్స్ కోడ్ నుంచి MIR కు అనువాదాన్ని నమ్ముతాం. 

కంపైలర్‌నే [AnTT నుంచి నేరుగా బూట్‌స్ట్రాప్ చేస్తాం](../../rattle/README.md#bootstrapping). మరిన్ని వివరాలు [థ్రెట్ మోడల్‌లో](../../rattle/docs/THREAT_MODEL.md).

## డెమోలు

### Rattle

- చిన్న ఎక్స్‌ప్రెషన్ భాష నుంచి x86 ఎగ్జిక్యూటబుల్‌కు [ధృవీకరించిన కంపైలర్](../../rattle/examples/exprc/README.md). దాని స్పెసిఫికేషన్ కేవలం ఒక ఇంటర్‌ప్రెటర్, థియరమ్ ఒక్క లైన్: విడుదలైన బైట్లను Linux లోడ్ చేసి నడిపినప్పుడు, ఇంటర్‌ప్రెటర్ ఇచ్చేదే ముద్రిస్తుంది.
- మా తొలి కొలతల్లో అత్యంత వేగవంతమైన ధృవీకరించని లైబ్రరీ libdeflate కంటే సుమారు 1.5 రెట్లు వేగంగా పూర్తి ఫైళ్లను విప్పే [ధృవీకరించిన zlib](../../rattle/examples/zlib/README.md). మూడు అమలులు ఒకే 500 లైన్ల స్పెక్‌ను తీరుస్తాయి; inline AVX-512 assembly కూడా రుజువైంది.
- వాస్తవ సంఖ్యలపై భౌతిక శాస్త్రం నుంచి ఫ్లోటింగ్ పాయింట్, SIMD, థ్రెడ్‌ల వరకు రుజువైన [ధృవీకరించిన రే ట్రేసర్](../../rattle/examples/ray_tracer/README.md). దాని స్పెక్ రెండరింగ్ సమీకరణానికి కన్వర్జ్ అవుతుందని రుజువైంది; లక్షలాది ఆకారాలపై అమలు పారిశ్రామిక రే ట్రేసర్లతో పోటీపడుతుంది (ప్రాథమిక ఫలితం).

### AnTT

- AnTT లైబ్రరీగా [Lean యొక్క Mathlib దాదాపు మొత్తం](../../antt/mathlib/README.md): 230,000 పైగా థియరమ్‌లు, అనువదించి తనిఖీ చేసినవి.
- Levent Alpöge, Claude ల రుజువు ఆధారంగా [సాధారణీకరించిన రీమాన్ పరికల్పనకు ఉన్న Lean రుజువు](../../antt/mathlib/README.md), 1.4 GB AnTT ప్రూఫ్ టర్మ్‌లుగా మార్చి తనిఖీ చేశాం. మీ Rattle ప్రోగ్రామ్‌లను ధృవీకరించే అదే చెకర్ పరిశోధన గణితం వరకు విస్తరిస్తుంది. ఈ రుజువుకు ఇంకా పీర్ రివ్యూ జరగలేదని గమనించండి.

### x86 ప్రాసెసర్ ఫార్మల్ మోడల్

- [మోడల్‌పై Linux బూట్ అవుతుంది](../../x86-model/x86-examples/README.md), రీసెట్ నుంచి shell వరకు నాలుగు ప్రాసెసర్లపై. వర్చువల్ మెషీన్‌లో రెండో Linux ను కూడా బూట్ చేయగలదు. మోడల్ (Lean లో) నడపదగినది, నిజమైన kernel కు సరిపడా సంపూర్ణమైనది.
- GCC, Python, JIT తో Java, nginx, Doom వంటి [పూర్తి యూజర్ అప్లికేషన్లు నడుస్తాయి](../../x86-model/x86-examples/README.md). Lean కూడా మోడల్‌పై నడుస్తుంది; తాను దానిపై నడుస్తూనే మోడల్ గురించిన రుజువులను తనిఖీ చేస్తుంది.
- Rattle వెర్షన్‌కు తోడుగా [Lean లో చిన్న ఎక్స్‌ప్రెషన్ భాషకు ధృవీకరించిన కంపైలర్](../../x86-model/x86-demo/README.md), మోడల్‌పై ప్రోగ్రామ్‌లను ఎలా రుజువు చేయాలో చూపుతుంది.

## ప్రారంభించడం

- Rattle ప్రోగ్రామ్‌లు రాయాలంటే, [కంపైలర్ బిల్డ్ చేసి](../../rattle/README.md#building-from-source) [గైడ్](../../rattle/docs/GUIDE.md) చదవండి.
- AnTT నేర్చుకోవాలంటే, [ట్యుటోరియల్](../../antt/docs/primer.md) చదవండి.
- AI మోడల్‌తో పనిచేయడానికి, దానికి [skills](../../skills) ఇవ్వండి. అవి Agent Skills ఫార్మాట్‌లో ఉన్నాయి, కాబట్టి మీ సాధనం skills ఫోల్డర్‌లో కాపీ చేయవచ్చు.
- x86 ప్రాసెసర్ మోడల్‌పై binary నడపడానికి, [బిల్డ్ గైడ్](../../x86-model/README.md#building) అనుసరించి, [ఉదాహరణ అప్లికేషన్లు](../../x86-model/x86-examples/README.md) చూడండి.

## భద్రతా పరిగణనలు

[థ్రెట్ మోడల్](../../rattle/docs/THREAT_MODEL.md) నమ్మకపు పునాదిని, తెలిసిన లోపాలను జాబితా చేస్తుంది. [AnTT README](../../antt/README.md#trusted-base) చెకర్ నమ్మకపు పునాదిని వివరిస్తుంది.

- AnTT, Rattle లలో తెలిసిన లోపాలు ఉన్నాయి, ఇంకా ఉండవచ్చు. రెండింటినీ ప్రొడక్షన్‌లో వాడకండి.
- Rattle బూట్‌స్ట్రాప్ టూల్‌చెయిన్ AnTT పై ఆధారపడుతుంది; AnTT ధృవీకరించబడలేదు, అదే Rust టూల్‌చెయిన్ వాడుతుంది. Rattle కంపైలర్ గురించిన థియరమ్‌లు `rattle` ఎగ్జిక్యూటబుల్‌కు కచ్చితంగా వర్తించవు, ఎందుకంటే అది AnTT, musl లను స్టాటిక్‌గా లింక్ చేస్తుంది.
- మా రుజువులు x86, Linux మోడల్ వద్ద ఆగుతాయి; నిజమైన వాటితో దాని సరిపోలిక పరీక్షించబడింది, రుజువు కాలేదు. మోడల్‌లో పరిసరాల గురించిన ఊహలు ఉన్నాయి, నడిచేటప్పుడు ఏదీ వాటిని తనిఖీ చేయదు. ఉదాహరణకు, ప్రాసెసర్, kernel లలో బగ్‌లు లేవని, డీబగ్గర్ కలపలేదని, ఎవరూ (ప్రోగ్రామ్ కూడా) `/proc` ద్వారా దాని మెమరీలో రాయరని ఊహిస్తుంది. [థ్రెట్ మోడల్ సారాంశం](../../rattle/docs/THREAT_MODEL.md#the-machine), [Linux](../../x86-model/x86-user/docs/CLAIM.md), [ప్రాసెసర్](../../x86-model/x86/docs/CLAIM.md) ల పూర్తి ఊహల జాబితాలు చూడండి.
- తనిఖీ, శత్రుపూరిత బిల్డ్ ఫైళ్లు లేదా నకిలీ క్యాష్‌ల నుంచి రక్షించదు. మీరు నమ్మని వ్యక్తులు లేదా పనులతో AnTT లేదా Bazel క్యాష్‌లు పంచుకోకండి.
- రుజువులు లేకుండా నిర్మించిన ప్రోగ్రామ్‌లకు Rattle ఏ హామీ ఇవ్వదు.
- `tools`, `tests` ఫోల్డర్లలోని స్క్రిప్ట్‌లు నమ్మకమైన ఇన్‌పుట్‌కు మాత్రమే.

## ఓపెన్ ప్రశ్నలు

- **ఎఫెక్ట్‌లు**: ఫంక్షన్ చేసే సిస్టమ్ కాల్స్, అది panic కావచ్చా, ముగియకపోవచ్చా అనేది ఒప్పందాలు చెప్పగలవు, కానీ ప్రతి వాదనకు దాని సొంత యంత్రాంగం ఉంది. భాషలో ఒక ఎఫెక్ట్ సిస్టమ్ వాటిని ఏకం చేయగలదా?
- **ఒప్పందాల చదవదగినతనం**: AnTT తెలియని మనుషులకు ఒప్పందాలు చదవదగినవిగా ఎలా చేయాలి? ఫార్మల్ పద్ధతుల స్వీకరణకు “విజయ గుంట”ను ఎలా రూపొందించాలి?
- **stack, heap ఓవర్‌ఫ్లో క్రాష్‌లు లేవని రుజువు**: Rattle సెమాంటిక్స్ ఓవర్‌ఫ్లోను మోడల్ చేస్తుంది, కానీ ఇంకా తోసిపుచ్చలేదు. ఒప్పందాల్లో, ఆప్టిమైజింగ్ బ్యాకెండ్ వరకు వనరుల పరిమితులు ఎలా ఉండాలి?
- **లైవ్‌నెస్, స్థిర సమయం రుజువు**: ముగింపును రుజువు చేయగలం, కానీ లైవ్‌నెస్ లేదా టైమింగ్, సైడ్ ఛానళ్ల భద్రతా లక్షణాలను కాదు.
- **FFI రుజువు**: C కి కాల్స్ axiom లుగా ప్రకటించిన ఒప్పందాలను తీసుకుంటాయి; ఫలిత ఎగ్జిక్యూటబుల్‌ను ఏ థియరమ్ కవర్ చేయదు. భాషల మధ్య థియరమ్‌లను సులభంగా కలపవచ్చా?
- **kernel అభివృద్ధికి Rattle**: అధిక హామీ kernel లకు Rattle సరిపోతుంది, కానీ దానికి ఫ్రీస్టాండింగ్ లక్ష్యం, హార్డ్‌వేర్ మోడళ్లు, కాలింగ్ కన్వెన్షన్ పాటించని assembly స్టబ్‌లు కావాలి.
- **మరిన్ని లక్ష్యాలు**: అనేక ఆర్కిటెక్చర్లు, ఆపరేటింగ్ సిస్టమ్‌లకు లైబ్రరీ crates ను ఎలా రుజువు చేయాలి? ప్రస్తుతం glibc లేని x86-64 Linux కు మాత్రమే మద్దతు.
- **ధృవీకరణ విస్తరణ**: నేడు Rattle ఒక Linux యూజర్ ప్రాసెస్‌ను ధృవీకరిస్తుంది. పెద్ద డిస్ట్రిబ్యూటెడ్ సిస్టమ్‌ల గురించిన థియరమ్‌లకు ఎలా విస్తరించాలి?
- **క్రమంగా స్వీకరణ**: ఇప్పటికే ఉన్న Rust crates గ్రాఫ్‌లలోకి, JavaScript, JVM, .NET వంటి ఇతర ఎకోసిస్టమ్‌ల నుంచి Rattle ను క్రమంగా తేవడం ఎలా సులభం చేయాలి?
- **టూల్‌చెయిన్, ప్యాకేజీ నిర్వహణ**: నేడు Rattle, Bazel నడిపే monorepo లాంటి అమరికను ఊహిస్తుంది, ప్యాకేజీ రిజిస్ట్రీ ఇవ్వదు.

## కృతజ్ఞతలు

ప్రోగ్రామింగ్ భాషల కమ్యూనిటీ దశాబ్దాల పనిపై Rattle నిర్మించబడింది. మేం ఎక్కువగా రుణపడి ఉన్నవి:

- **Rust**: Rattle సింటాక్స్, టైప్ సిస్టమ్, MIR, స్టాండర్డ్ లైబ్రరీ Rust ను అనుసరిస్తాయి; మా బారో చెకర్ Polonius ను అనుసరిస్తుంది. మా pinning డిజైన్ withoutboats వ్యాసాలపై, ముఖ్యంగా Pinned Places (withoutboats, 2024) పై ఆధారపడింది.
- **RustBelt, దాని వారసులు**: మా ప్రోగ్రామ్ లాజిక్ Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024), దాని విస్తరణ (Gäher et al., OOPSLA 2026), Nola (Matsushita et al., PLDI 2025) లపై నిర్మించబడింది.
- **సెమాంటిక్స్**: MIR సెమాంటిక్స్ MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023), VIP (Lepigre et al., POPL 2022) నుంచి తీసుకుంటుంది.
- **ముగింపు, డెడ్‌లాక్ రాహిత్యం**: Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015), Ghost Signals (Reinhard et al., CAV 2021) లను అనుసరిస్తాం.
- **ధృవీకరించిన కంపైలేషన్**: మా బ్యాకెండ్ రుజువులు CompCert (Leroy, CACM 2009), Concurrent CompCert (Cuellar et al., Princeton TR 2020) పత్రాలను, Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022) ను అనుసరిస్తాయి.
- **కంపైలర్, రన్‌టైమ్**: generics విధానాన్ని Swift నుంచి, అనేక ఆప్టిమైజేషన్‌లను LLVM నుంచి, డేటా ఆధారిత కంపైలర్ డిజైన్‌ను Zig నుంచి, అలొకేటర్ డిజైన్‌ను Mimalloc (Leijen et al., APLAS 2019) నుంచి తీసుకున్నాం.
- **టైప్ థియరీ**: AnTT హయ్యర్ ఇండక్టివ్ టైప్స్ (Cavallo et al., POPL 2019) తో Cartesian cubical టైప్ థియరీని (Angiuli et al., MSCS 2021) అమలు చేస్తుంది. cooltt, redtt, Agda, András Kovács గారి cctt, smalltt నుంచి తీసుకుంటుంది; దాని లైబ్రరీ Lean, Mathlib లను అనుసరిస్తుంది.
- **ప్రాసెసర్, మెమరీ మోడలింగ్**: x86 ప్రాసెసర్లను వర్ణించే ప్రామాణిక నాన్‌డిటర్మినిస్టిక్ ఆపరేషనల్ సెమాంటిక్స్ అమలు చేస్తాం. ఇన్‌స్ట్రక్షన్ సెమాంటిక్స్ Intel, AMD మాన్యువల్‌ల నుంచి, గమనించిన ప్రయోగ డేటా సంశ్లేషణ నుంచి, Stratified Synthesis (Heule et al., PLDI 2016) లాగా. x86-TSO మెమరీ మోడల్ (Sewell et al., CACM 2010) అమలు చేస్తాం.

పూర్తి జాబితా [Rattle సంబంధిత పని](../../rattle/RELATED_WORK.md), [AnTT సూచనలు](../../antt/docs/sources.md), [నోటీసులు](../../NOTICE) లలో ఉంది.

## ధన్యవాదాలు

Open Rattle కు మద్దతిస్తున్న [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai), [Latchkey](https://latchkey.dev) లకు ధన్యవాదాలు.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## లైసెన్స్

Copyright 2026 Anthropic PBC

`NOTICE` లేదా ఒక డైరెక్టరీ లైసెన్స్ ఫైల్ వేరేలా చెప్పని చోట, కోడ్ [Apache 2.0 లైసెన్స్](../../LICENSE) కింద ఉంది. [`NOTICE`](../../NOTICE) ఇతరుల పనికి నోటీసులు ఇస్తుంది.
