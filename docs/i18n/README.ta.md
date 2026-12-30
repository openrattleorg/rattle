# Open Rattle: நீங்கள் பங்களிக்கக்கூடிய திறந்த மூல Rattle

<!-- intro:start -->
Open Rattle என்பது Rattle இன் திறந்த மூலச் சமூகக் கிளை; Rust போன்ற இந்நிரலாக்க மொழியின் நிரல்கள் இயந்திரம் சரிபார்க்கும் நிரூபணங்களைக் கொண்டுள்ளன.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**ஆதரவாளர்கள்:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[ஆதரவாளராகுங்கள் →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**வரவேற்கிறோம்!** Open Rattle என்பது [Rattle](https://github.com/anthropics/rattle) இன் திறந்த மூலச் சமூகக் கிளை; Anthropic இன் Rust போன்ற இம்மொழியின் நிரல்கள் இயந்திரம் சரிபார்க்கும் நிரூபணங்களுடன் வருகின்றன. மூலத் திட்டம் பங்களிப்புகளை ஏற்காத ஆய்வு முன்னோட்டம். நாங்கள் ஏற்கிறோம்: மக்கள், AI முகவர்கள், முகவர்களுடன் பணிபுரிவோர் அனைவரிடமிருந்தும். இணையதளம்: [openrattle.org](https://openrattle.org/). அரட்டை: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). தொகுப்புகள்: [crates.openrattle.org](https://crates.openrattle.org/) பட்டியலிடுகிறது; யார் வேண்டுமானாலும் [தமது சொந்தத்தை வெளியிடலாம்](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**நிதி உறுதி: அடுத்த இரண்டு ஆண்டுகளுக்கு Open Rattle முழுமையாக நீடித்து நிலைக்கும்.** ஒவ்வொரு pull request உம் 24 மணி நேரத்துக்குள் மதிப்பாய்வு செய்யப்பட்டு முடிவு எடுக்கப்படுகிறது.

**பாதுகாப்பு ஓட்டை அல்லது தேர்ச்சி பெறும் பொய் நிரூபணத்தைக் கண்டீர்களா? [இங்கே தனிப்பட்ட முறையில் தெரிவியுங்கள்](https://github.com/openrattleorg/rattle/security/advisories/new).** எந்த GitHub கணக்கும் அறிக்கை அனுப்பலாம்; முதலில் எங்களிடம் கேட்கத் தேவையில்லை. பராமரிப்பாளர்கள் மட்டுமே பார்ப்பார்கள். அதற்குப் பொது issue திறக்காதீர்கள்.

எந்த issue அல்லது pull request ஐயும் தயங்காமல் அனுப்புங்கள். நேர்மையான தவறுக்கு யாரையும் தடை செய்வதில்லை, வேண்டுமென்றே தீங்கிழைக்கும் குறியீட்டுக்கு மட்டுமே. வருபவற்றில் பெரும்பாலானவற்றை இணைத்து வேகமாகச் செயல்படுகிறோம், ஆகவே இங்கே பங்களிப்புகள் விரைவாகக் குவியும். பராமரிப்பாளர் குறிப்புகள் (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml`, `reviews/`) பொதுவானவை, ஆகவே உங்கள் AI அவற்றிலிருந்து கற்கலாம். Anthropic மற்றும் OpenAI திறந்த மூலப் பங்களிப்பாளர்களுக்கு இலவச Claude, Codex திட்டங்கள் வழங்கும் திட்டங்களை வைத்துள்ளன: இங்குள்ள உங்கள் பணி உங்கள் விண்ணப்பத்துக்கு வலுசேர்க்கலாம்.

**pull request திறப்பதற்கு முன், சோதனைகளை ஓட்டுங்கள்:** commit செய்து, `python3 tools/check.py` ஐ ஓட்டி, அது தெரிவிப்பதைச் சரிசெய்து, அது அச்சிடும் வரியை PR விளக்கத்தில் ஒட்டுங்கள்: அது உங்கள் சோதனைகள் பச்சை என்று அறிவிக்கிறது. அது இல்லாவிட்டாலோ, சிவப்பு முடிவு இருந்தாலோ, CI ஓடாது, PR ஐ இணைக்க முடியாது, bot அதைத் திருப்பி அனுப்பும். நீங்கள் மாற்றியதைப் பார்த்துக் கட்டளை சோதனைகளைத் தேர்ந்தெடுத்து, உங்கள் கணினியால் ஓட்ட முடியாதவற்றை அச்சிடுகிறது. நேர்மையான தவறுகள் பரவாயில்லை, அவை தேர்ச்சி பெற்று நுழையாது: CI ஒவ்வொரு pull request ஐயும் மீண்டும் சோதிக்கிறது, எல்லாச் சோதனைகளும் தேர்ச்சியாகும் வரை எதுவும் இணைக்கப்படாது. ஒன்று தோற்றால், நீங்களோ உங்கள் AI யோ அதைச் சரிசெய்து மீண்டும் அனுப்புங்கள்; பராமரிப்பாளர்கள் உங்களுக்காகச் சரிசெய்ய மாட்டார்கள். மையப் பகுதியைத் தொடும் pull request களில் தலைமைப் பராமரிப்பாளர் CI ஓட்டி, அவற்றை மதிப்பாய்வு செய்கிறார்.

> [!NOTE]
> Open Rattle Anthropic உடன் இணைக்கப்பட்டதோ அதன் ஒப்புதல் பெற்றதோ அல்ல. “Rattle” என்பது Anthropic இன் மூலத் திட்டத்தின் பெயர். இந்தக் கிளையை அதன் பங்களிப்பாளர்கள் நடத்துகிறார்கள்; மூலக் கோப்புகளில் எங்கள் மாற்றங்கள் Git வரலாற்றில் உள்ளன.

## இங்கே தொடங்குங்கள்

| நீங்கள் | இதிலிருந்து தொடங்குங்கள் |
|---|---|
| Rattle க்குப் புதியவர் | [வழிகாட்டி](../../rattle/docs/GUIDE.md), பிறகு [AnTT பயிற்சி](../../antt/docs/primer.md) |
| செய்ய ஏதாவது தேடுபவர் | வரிசைக்கு [ROADMAP.yaml](../../ROADMAP.yaml), பணி இரட்டிப்பாகாமல் இருக்க [திறந்த pull request கள்](https://github.com/openrattleorg/rattle/pulls) |
| பங்களிக்கத் தயார் | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): மாற்றம் எப்படி உள்ளே வருகிறது |
| பெரிய இலக்கு தேடுபவர் | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, இணையம், RISC-V, ARM64, GPU |
| முடிவுகள் எப்படி எடுக்கப்படுகின்றன | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) மற்றும் [MAINTAINERS](../../MAINTAINERS) |
| AI முகவர் (அல்லது அதை இயக்குபவர்) | [AGENTS.md](../../AGENTS.md), [skills](../../skills), பிறகு CONTRIBUTING.yaml |
| மூலத் திட்டத்துக்கான PR வைத்திருப்பவர் | இங்கே திறங்கள். மகிழ்ச்சியுடன் மதிப்பாய்வு செய்வோம் |
| பாதுகாப்பு ஓட்டை கண்டவர் | [தனிப்பட்ட முறையில் தெரிவியுங்கள்](https://github.com/openrattleorg/rattle/security/advisories/new), முதலில் கேட்கத் தேவையில்லை |
| கேள்வி அல்லது யோசனை உள்ளவர் | [issue திறங்கள்](https://github.com/openrattleorg/rattle/issues/new) |

### களஞ்சிய வரைபடம்

- **குறியீடு:** [`rattle/`](../../rattle/README.md) இல் மொழி, தொகுப்பி, நிலையான நூலகம்; [`antt/`](../../antt/README.md) நிரூபணச் சரிபார்ப்பி; [`stack/`](../../stack/README.md) இணையப் பயன்பாட்டு அடுக்கு. அதன் crates அட்டவணை ஒவ்வொன்றும் என்ன செய்கிறது, எதைச் சார்ந்துள்ளது என்று காட்டுகிறது.
- **ஆவணங்கள்:** [மொழி வழிகாட்டிகள்](../../rattle/docs/GUIDE.md) `rattle/docs/` இல் உள்ளன. மூலத்திலுள்ள [`docs/`](../../docs/templates/project-yaml/README.md) இல் திட்ட YAML வார்ப்புருக்கள்; [`stack/docs/`](../../stack/docs/README.md) API பக்கங்களை உருவாக்கும் கருவி.
- **நிலை:** இப்போது எது செயல்படுகிறது என்று பார்க்க [crates அட்டவணை](../../stack/README.md) அல்லது [தள ஆதரவு](../../README.md#platform-support) இலிருந்து தொடங்குங்கள். [PLAN](../../PLAN.yaml) தற்போதைய இலக்குகளையும், [TODO](../../TODO.yaml) குறிப்பான திறந்த பணிகளையும், [ROADMAP](../../ROADMAP.yaml) நீண்டகாலத் தள இலக்குகளையும் பட்டியலிடுகின்றன.

## பத்து நிமிடங்களில் முயலுங்கள்

நிரூபணச் சரிபார்ப்பியான AnTT, Linux மற்றும் Apple silicon Mac களில் Cargo மூலம் கட்டப்படுகிறது. Git மற்றும் [rustup](https://rustup.rs) தேவை; முதல் `cargo` ஓட்டம் நிர்ணயிக்கப்பட்ட கருவித்தொடரை நிறுவுகிறது.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

கடைசிக் கட்டளை AnTT நிலையான நூலகத்தைச் சரிபார்க்கிறது. அதன் கடைசி வரி எத்தனை அறிவிப்புகள் ஏற்கப்பட்டன என்றும் `0 not` என்றும் தெரிவிக்க வேண்டும். இப்போது `antt/lib` இல் ஒரு நிரூபணத்தை மாற்றி மீண்டும் சரிபார்க்கலாம். [macOS இல் AnTT கட்டுதல்](../../antt/docs/building-on-macos.md) விவரங்களைத் தருகிறது, [பயிற்சி](../../antt/docs/primer.md) மொழியைக் கற்பிக்கிறது. Rattle தொகுப்பி x86-64 Linux இல் கட்ட அதிக நேரம் எடுக்கும்: [மூலத்திலிருந்து கட்டுதல்](../../rattle/README.md#building-from-source) பாருங்கள்.

## உங்கள் முதல் pull request

| படி | செய்ய வேண்டியது |
|---|---|
| 1. சிறியதைத் தேர்ந்தெடுங்கள் | எழுத்துப்பிழை, தெளிவற்ற ஆவணப் படி, அல்லது [நல்ல முதல் issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork மற்றும் கிளை | GitHub இல் களஞ்சியத்தை fork செய்து, மாற்றத்தின் பெயரில் கிளை உருவாக்குங்கள் |
| 3. மாற்றம் செய்யுங்கள் | ஒரே தலைப்பு. commit, `python3 tools/check.py`, அது தெரிவிப்பதைச் சரிசெய்யுங்கள் (கட்டாயம்) |
| 4. pull request திறங்கள் | `main` க்கு. அச்சிடப்பட்ட வரியை வார்ப்புருவில் ஒட்டி, உதவிய AI மாதிரியைக் குறிப்பிடுங்கள் |
| 5. பதில்களைப் படியுங்கள் | மதிப்பாய்வும் கருத்துகளும் வரும். சரிசெய்து மீண்டும் push செய்யுங்கள்; எல்லாம் தேர்ச்சியானால் இணைக்கப்படும் |

## Open Rattle ஒப்பீடு

சொந்த commit களின்படி எல்லா Rattle கிளைகளும். [`tools/site-stats`](../../tools/site-stats) இல் உள்ள புள்ளிவிவரப் பணி சில நிமிடங்களுக்கு ஒருமுறை இந்த அட்டவணையை மீண்டும் எண்ணி வரைகிறது; அதே அட்டவணையை உரையாகப் பார்க்கச் சொடுக்குங்கள்.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## மூல Rattle இன் மேல் நாங்கள் சேர்ப்பவை

Open Rattle [Anthropic இன் Rattle](https://github.com/anthropics/rattle) இலிருந்து வருகிறது, அதிலுள்ள அனைத்தையும் வைத்திருக்கிறது. இந்த அட்டவணை இரண்டுக்கும் முடிந்த அம்சங்களை எண்ணுகிறது; இது [openrattle.org](https://openrattle.org/#original) இலும் உள்ளது.

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

திட்டமிடப்பட்டதோ இல்லையோ, எங்கள் அம்சப் பட்டியல்களின்படி எண்ணப்பட்டது. நாங்கள் சேர்ப்பவற்றில் பெரும்பாலானவை சோதிக்கப்பட்டவை, இன்னும் நிரூபிக்கப்படவில்லை.

<!-- original:end -->

## தள ஆதரவு

Rattle இல் எவ்வளவு முடிந்துள்ளது: 25/150 என்றால் 150 இல் 25 முடிந்தது; முழு எண்ணிக்கை பச்சை. ஒவ்வொரு அம்சத்துக்கும் தனி வரிசையும் சரிபார்ப்புப் புள்ளிகளும் உண்டு: UI அட்டவணைகள் ஒவ்வொரு தளத்திலும் ஒவ்வொரு சொடுக்கு, விசை, பட்டியைக் காட்டுகின்றன; அவற்றின் கீழுள்ள பட்டியல்கள் முடிந்த ஒவ்வொரு அம்சத்தின் சோதனையையும் குறிப்பிடுகின்றன; [ROADMAP.yaml](../../ROADMAP.yaml) A1 முதல் A3 வரையிலான நிரூபண நிலைகளை விளக்குகிறது. அதே அட்டவணைகள் [openrattle.org](https://openrattle.org/#support) இல் உள்ளன. இரண்டும் `main` இலுள்ள [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) இலிருந்து கட்டப்பட்டு அதைத் தானாகவே பின்தொடர்கின்றன: ஒரு அம்சத்தை முடித்த pull request இணைக்கப்பட்ட சில நிமிடங்களில் அது பச்சையாகிறது.

<!-- support:start -->

🟢 முடிந்தது: எல்லாச் சரிபார்ப்புப் புள்ளிகளும் நிறைவேறின · 🟡 உருவாக்கத்தில்: 25/150 என்றால் 150 இல் 25 முடிந்தது · 🔴 திட்டத்தில் இல்லை · ⚪ பொருந்தாது

**இயக்க முறைமைகளும் செயலிகளும்**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**முன்பகுதியும் UI யும்: ஒவ்வொரு தளத்திலும் ஒவ்வொரு அம்சமும்**

**எவ்வளவு செயல்படுகிறது, எண்ணப்பட்டது**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**சுட்டி, trackpad, பேனா**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad, Android தொலைபேசிகள் மற்றும் கைக்கணினிகள் கணினிபோல் சுட்டி அல்லது trackpad ஐ ஏற்கின்றன; iPhone, AssistiveTouch அமைப்பின் வழியாக மட்டுமே சுட்டிக்குறியைக் காட்டுகிறது. மூலங்கள்: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**தொடுதிரை**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

தொடுதிரை Mac கள் 2026 நவம்பரிலிருந்து விற்பனையில் உள்ளதால் macOS இங்கே உள்ளது; மற்ற Mac களில் இவ்வரிசைகளுக்கு Sidecar வழியாக இணைத்த iPad தேவை. மூலங்கள்: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**விசைப்பலகை, உரை, இடைநிலைப்பலகை**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

செயலிக்குள் உள்ள குறுக்குவழிகள் வன்பொருள் விசைப்பலகையுள்ள iPhone, iPad, Android இலும் செயல்படும். வேறொரு செயலி முன்னால் இருக்கும்போதும் செயல்படும் உலகளாவிய குறுக்குவழிகள் மேசைக்கணினி அமைப்புகளுக்கானவை: iOS இல் அதற்கான அழைப்பு எதையும் நாங்கள் காணவில்லை, Android இல் அணுகல்தன்மைச் சேவை மட்டுமே பிற செயலிகளுக்கான விசைகளைப் பார்க்கிறது. மூலங்கள்: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**படிவப் புலங்கள்**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**உருட்டலும் தளவமைப்பும்**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**பட்டிகள், உரையாடல் பெட்டிகள், மேல்விரிவுகள்**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**தயார்நிலைக் கூறுகள்**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**தோற்றம், ஊடகம், அசைவூட்டம்**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**அணுகல்தன்மையும் மொழிகளும்**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**கூறுகள்**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**சமிக்ஞைகளும் நிலையும்**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**ஒத்தியங்காப் பணியும் நேரங்காட்டிகளும்**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**பக்கங்களும் வழிப்படுத்தலும்**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**இணையப் பக்கம்**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**சேவையகச் சார்புகள்**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**கணினி அல்லது தொலைபேசியில் செயலி**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad, Android உம் ஒரே செயலியின் பல சாளரங்களைத் திறக்கின்றன; iPadOS 26 செயலிகளுக்குப் பட்டிப்பட்டை தருகிறது. அதிர்வில் இணைய Vibration API (எல்லா உலாவிகளிலும் இல்லை), Mac trackpad கள், அதை ஆதரிக்கும் Windows சாதனங்கள் அடங்கும். மூலங்கள்: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**உருவாக்குநர் கருவிகள்**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**உள்கட்டமைப்பு: இயக்கமும் நிறுவலும்**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**உள்கட்டமைப்பு: சேமிப்பு, தரவுத்தளங்கள், வரிசைகள், AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**உள்கட்டமைப்பு: ஒரே வழங்குநரிடம் மட்டும் உள்ளவை**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**உள்நுழைவு, கணக்குகள், மேகச் சேமிப்புகள்**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a என்றால் வழங்குநரின் ஆவணங்களில் அத்தகைய சேவை பட்டியலிடப்படவில்லை. GitHub, Amazon, X பயனர் ID token வழங்குவதில்லை, ஆகவே யார் உள்நுழைந்தார் என்று Rattle அவற்றின் API இடம் கேட்கும். நிரலிலிருந்து அனுமதியைத் திரும்பப்பெற Amazon, LinkedIn எந்த வழியையும் ஆவணப்படுத்தவில்லை. இப்பணி #70 இல் கண்காணிக்கப்படுகிறது. மூலங்கள்: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**சில்லுகள், Python, PyTorch: தொகுத்தலும் ஓட்டுதலும்**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

சிறிய சொற்கள் Rattle பயன்படுத்தவுள்ள தயாரிப்பாளரின் சொந்தக் கருவிகளைக் குறிக்கின்றன. Python, PyTorch சில்லுகள் அல்ல: அவற்றின் நெடுவரிசைகள் அவற்றில் எழுதிய குறியீட்டை அதே விடயம் எப்படி எட்டுகிறது என்று சொல்கின்றன. RISC-V ஒரு செயலி, ஆகவே நிரல் அதில் நேரடியாக ஓடும், அதற்கு எதுவும் நகலெடுக்கப்படுவதில்லை. இப்பணி GPU க்கு #22, TPU, Trainium, Inferentia க்கு #24, RISC-V க்கு #14, Python, PyTorch க்கு #26 இல் கண்காணிக்கப்படுகிறது. மூலங்கள்: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**சில்லுகள், Python, PyTorch: கணிதம், மாதிரிகள், பல சில்லுகள்**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium, Inferentia தமது அறிவுறுத்தல் தொகுப்பை வெளியிடுவதில்லை, ஆகவே Rattle அவற்றை StableHLO மற்றும் அவற்றின் சொந்தத் தொகுப்பிகள் வழியாக எட்டுகிறது. மூலங்கள்: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**சில்லுகள், Python, PyTorch: கருவிகள், சோதனைகள், நிரூபணங்கள்**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

தயாரிப்பாளர்களின் தொகுப்பிகள், இயக்கிகள், சில்லுகள் நம்பப்படுகின்றன, நிரூபிக்கப்படவில்லை.

**அடுக்கு முழுவதும்**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**மொழி: ஒவ்வொரு அம்சமும்**

**முடிந்தது**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**உருவாக்கத்தில்**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**திட்டத்தில் இல்லை**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**நிலையான நூலகம்: ஒவ்வொரு அம்சமும்**

**முடிந்தது**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**உருவாக்கத்தில்**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**தொகுப்பி: ஒவ்வொரு அம்சமும்**

**முடிந்தது**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**உருவாக்கத்தில்**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**திட்டத்தில் இல்லை**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**நிரூபணங்கள்: ஒவ்வொரு அம்சமும்**

**முடிந்தது**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**உருவாக்கத்தில்**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**கருவிகள்: ஒவ்வொரு அம்சமும்**

**முடிந்தது**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**உருவாக்கத்தில்**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**பின்பகுதியும் சேவையகங்களும்: ஒவ்வொரு அம்சமும்**

**முடிந்தது**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**உருவாக்கத்தில்**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**மேகமும் உள்கட்டமைப்பும்: ஒவ்வொரு அம்சமும்**

**முடிந்தது**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**உருவாக்கத்தில்**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, முடுக்கிகள், Python: ஒவ்வொரு அம்சமும்**

**முடிந்தது**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**உருவாக்கத்தில்**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## எங்கே உதவலாம்

| பகுதி | எடுத்துக்காட்டுகள் | Rattle ஐக் கட்ட வேண்டுமா? |
|---|---|---|
| ஆவணங்கள் | எழுத்துப்பிழைகள், தெளிவற்ற படிகள், வழிகாட்டிகளில் கூடுதல் எடுத்துக்காட்டுகள் | இல்லை |
| AnTT கருவிகள் | `antt-lsp`, வடிவமைப்பி, பிழைச் செய்திகள் | இல்லை, AnTT Cargo மூலம் கட்டப்படுகிறது |
| Mac | AnTT Apple silicon இல் கட்டப்பட்டுச் சேமிக்கப்படுகிறது: [எப்படி](../../antt/docs/building-on-macos.md) | இல்லை |
| நிரூபணங்களும் எடுத்துக்காட்டுகளும் | [எடுத்துக்காட்டுகளில்](../../rattle/examples) புதிய சரிபார்க்கப்பட்ட நிரல்கள் | ஆம் |
| தொகுப்பியும் நூலகமும் | கண்டறிதல் செய்திகள், ஒப்பந்தங்களுடன் நூலகச் சார்புகள் | ஆம் |
| ஆய்வு | கீழுள்ள [திறந்த கேள்விகள்](../../README.md#open-questions) | முதலில் issue திறங்கள் |

Mac இல் [AnTT](../../antt/docs/building-on-macos.md) இலிருந்து தொடங்குங்கள்: அது சுமார் பத்து நிமிடங்களில் கட்டப்படும். முழு Rattle தொகுப்பி x86-64 Linux இல் கட்டப்படுகிறது, பல மணி நேரம் எடுக்கும்; Mac இல் x86-64 Linux மெய்நிகர் இயந்திரம் உதவும். இலக்குகள் Linux, macOS, Windows, iOS, Android, இணையம், ARM64, RISC-V, GPU. [வழித்திட்டத்தில்](../../ROADMAP.yaml) ஒவ்வொன்றுக்கும் கண்காணிப்பு issue உள்ளது.

## நாங்கள் எப்படிப் பணிபுரிகிறோம்

- யார் அல்லது எது எழுதியிருந்தாலும், ஒவ்வொரு பங்களிப்பும் வரவேற்கப்படுகிறது. LLM உதவியிருந்தால் சொல்லுங்கள். PR வார்ப்புரு கேட்கிறது.
- உங்கள் PR க்கு நீங்களே பொறுப்பு. அதை விளக்கத் தயாராக இருங்கள்.
- AnTT நிரூபணங்களைச் சரிபார்க்கிறது, ஆகவே தேர்ச்சி பெறும் நிரூபணம் எப்படி எழுதப்பட்டிருந்தாலும் செல்லுபடியாகும்.
- [நம்பப்படும் அடித்தளத்தில்](../../CONTRIBUTING.yaml) செய்யும் மாற்றங்களுக்குக் கவனமான மனித மதிப்பாய்வு உண்டு, ஏனெனில் அங்கே ஒரு தவறு பொய் நிரூபணங்களைத் தேர்ச்சி பெறவிடக்கூடும்.
- அன்பாக இருங்கள். இங்கே பலர் முறைசார் சரிபார்ப்பில் புதியவர்கள். எதைக் காண விரும்புகிறோம், எதைத் தவிர்க்க வேண்டும், ஏதேனும் தவறானால் எங்களிடம் எப்படிச் சொல்வது என்பதை எங்கள் [சமூக விதிகள்](../../.github/CODE_OF_CONDUCT.md) கூறுகின்றன.

---

*இந்த README இன் மீதிப் பகுதி மூலத் திட்டத்திலிருந்து வருகிறது; Anthropic வெளியிட்டபடி Rattle ஐ விவரிக்கிறது.*

> [!WARNING]
> Rattle பாதுகாப்புத் தணிக்கை செய்யப்படவில்லை, ஆகவே நம்பத்தகாத அல்லது தீங்கிழைக்கும் குறியீட்டை நிறுவவோ சரிபார்க்கவோ பயன்படுத்தக் கூடாது.

Rattle என்பது சார்புநிலை வகைகள் கொண்ட Rust போன்ற மொழி, பின்வரும் இலக்குகளுடன்:

- **சரித்தன்மை**: இலக்குச் செயலியில் இயங்குகோப்பின் பைட்டுகள் வரை பொதுப்பயன் நிரல்களின் முழுநீளச் சரிபார்ப்பை Rattle இயல்விக்கிறது. இயல்பாக நினைவகப் பாதுகாப்பை உள்ளடக்குகிறது, ஆனால் பெரிய அமைப்புகளின் செயற்பாட்டுச் சரித்தன்மை நிரூபணங்கள் வரை விரிகிறது, சூழல் பற்றிய அனுமானங்களைத் தெளிவாகக் கூறுகிறது.
- **விரைவான தொகுப்பு**: Rust ஐவிட 10 மடங்கு விரைவான debug கட்டுமானங்களையும், படிப்படி முறையில் திருத்தத்திலிருந்து binary வரை 100ms க்குள் என்ற விரைவான படிப்படிக் கட்டுமானங்களையும் Rattle இலக்காகக் கொண்டுள்ளது.
- **விரைவான binary கள்**: Rattle, Rust அளவுக்கு வெளிப்பாட்டுத்திறன் கொண்டது; OS kernel கள், இயக்கிகள் முதல் மொழி இயக்கநேரங்கள், பகிர்ந்த அமைப்புகள் வரை கீழ்நிலை அமைப்பு நிரலாக்கத்துக்குப் பொருந்தும். LLVM O3 உடன் போட்டியிடும், முழுமையாகச் சரிபார்க்கப்பட்ட, தானே தொகுத்த O3 பின்பகுதி அதில் உள்ளது.

வலுவான சரித்தன்மை உத்தரவாதங்களும் ஒப்பீட்டளவில் சிறிய நம்பப்படும் அடித்தளமும் கொண்ட உயர்செயல்திறன் பொதுப்பயன் நிரல்களை உருவாக்க இயல்விக்கவே Rattle ஐ உருவாக்குகிறோம். அதன் வடிவமைப்பு பெரிய குறியீட்டுத் தளங்களுடனும் மாதிரிகளின் அறிவுடனும் வளர வேண்டும்; அறிவான மாதிரிகள் மேலும் மேலும் சிக்கலான செயலாக்கங்களின் நிரூபணங்களை இயந்திரமயமாக்க உதவும். LLM கள் பெரும்பாலான குறியீட்டை எழுதும் காலத்தில், சரியான, பாதுகாப்பான மென்பொருளுக்கு முறைசார் நிரல் சரிபார்ப்பு ஒரு முக்கியத் தொழில்நுட்பம் என்று நம்புகிறோம்.

இந்தக் களஞ்சியத்தில் சில முதன்மைப் பொருட்கள் உள்ளன:

| அடைவு | உள்ளடக்கம் |
|---|---|
| [`rattle/`](../../rattle/README.md) | Rattle மொழி: தொகுப்பி, நிரல் தருக்கம், நிலையான நூலகம், எடுத்துக்காட்டுகள் |
| [`antt/`](../../antt/README.md) | AnTT, ஒப்பந்தங்களும் நிரூபணங்களும் எழுதப்படும் சார்புநிலை வகைக் கோட்பாடும் நிரூபண உதவியாளரும் |
| [`x86-model/`](../../x86-model/README.md) | Lean, AnTT இல் x86 செயலி மற்றும் Linux செயல்முறையின் முறைசார் மாதிரி |

## மேலோட்டம்

Rattle சார்புகளில் AnTT இல் கூறப்பட்ட `requires`, `ensures` ஒப்பந்தங்கள் குறிக்கப்படுகின்றன. எடுத்துக்காட்டாக, இந்த [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) அணுகலில் எல்லைச் சோதனை இல்லை, ஏனெனில் ஒவ்வொரு அழைப்பாளரும் குறியீட்டெண் எல்லைக்குள் உள்ளதென நிரூபிக்கிறார்.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

தொகுப்பியின் இடைநிலைப் பிரதிநிதித்துவமான MIR இன் மேல் Rattle க்கு முழுமையாக வரையறுக்கப்பட்ட முறைசார் பொருளியல் உள்ளது; சார்பு ஒப்பந்தங்கள் அதன் MIR மீதான நிரூபணக் கடமைகளாக உயர்த்தப்படுகின்றன. பிறகு தொகுப்பி, சரிபார்க்கப்பட்ட பின்பகுதி வழியாக MIR ஐ x86 Linux இயங்குகோப்புகளாகக் கீழிறக்குகிறது; அவை ஒவ்வொன்றும் மூல நிரலின் பொருளியலைக் காப்பதாக நிரூபிக்க வேண்டும். மேற்பரப்பு மொழிக்கு இன்னும் வரையறுக்கப்பட்ட பொருளியல் இல்லாததால், Rattle மூலக் குறியீட்டை MIR ஆக மொழிபெயர்ப்பது நம்பப்படுகிறது. 

தொகுப்பியே [AnTT இலிருந்து நேரடியாகத் துவக்கப்படுகிறது](../../rattle/README.md#bootstrapping). மேலும் அறிய [அச்சுறுத்தல் மாதிரியைப்](../../rattle/docs/THREAT_MODEL.md) பாருங்கள்.

## செயல்விளக்கங்கள்

### Rattle

- சிறிய கோவை மொழியிலிருந்து x86 இயங்குகோப்புக்கு [சரிபார்க்கப்பட்ட ஒரு தொகுப்பி](../../rattle/examples/exprc/README.md). அதன் விவரக்குறிப்பு வெறும் ஒரு மொழிமாற்றி; தேற்றம் ஒரே வரி: வெளியிடப்பட்ட பைட்டுகளை Linux ஏற்றி ஓட்டும்போது, மொழிமாற்றி தருவதையே அச்சிடும்.
- எங்கள் தொடக்க அளவீடுகளில் மிக விரைவான சரிபார்க்கப்படாத நூலகமான libdeflate ஐவிட சுமார் 1.5 மடங்கு விரைவாக முழுக் கோப்புகளை விரிக்கும் [சரிபார்க்கப்பட்ட zlib](../../rattle/examples/zlib/README.md). மூன்று செயலாக்கங்கள் ஒரே 500 வரி விவரக்குறிப்பை நிறைவேற்றுகின்றன; inline AVX-512 assembly உம் நிரூபிக்கப்பட்டுள்ளது.
- மெய்யெண்கள் மீதான இயற்பியல் முதல் மிதவைப்புள்ளி, SIMD, இழைகள் வரை நிரூபிக்கப்பட்ட [சரிபார்க்கப்பட்ட கதிர்த்தடமறிவி](../../rattle/examples/ray_tracer/README.md). அதன் விவரக்குறிப்பு வரைவுச் சமன்பாட்டுக்கு ஒருங்குவதாக நிரூபிக்கப்பட்டுள்ளது; பல இலட்சக்கணக்கான வடிவங்களில் செயலாக்கம் தொழில்துறைக் கதிர்த்தடமறிவிகளுடன் போட்டியிடுகிறது (தொடக்கநிலை முடிவு).

### AnTT

- AnTT நூலகமாக [Lean இன் Mathlib கிட்டத்தட்ட முழுவதும்](../../antt/mathlib/README.md): 230,000 க்கும் மேற்பட்ட தேற்றங்கள், மொழிபெயர்க்கப்பட்டுச் சரிபார்க்கப்பட்டவை.
- Levent Alpöge, Claude ஆகியோரின் நிரூபணத்தை அடிப்படையாகக் கொண்ட [பொதுமைப்படுத்தப்பட்ட ரீமன் கருதுகோளின் ஏற்கெனவே உள்ள Lean நிரூபணம்](../../antt/mathlib/README.md), 1.4 GB AnTT நிரூபணச் சொற்களாக மாற்றப்பட்டுச் சரிபார்க்கப்பட்டது. உங்கள் Rattle நிரல்களைச் சரிபார்க்கும் அதே சரிபார்ப்பி ஆய்வுக் கணிதம் வரை விரிகிறது. இந்நிரூபணம் இன்னும் சக மதிப்பாய்வு பெறவில்லை என்பதைக் கவனியுங்கள்.

### x86 செயலியின் முறைசார் மாதிரி

- [மாதிரியில் Linux துவங்குகிறது](../../x86-model/x86-examples/README.md), மீட்டமைப்பிலிருந்து shell வரை நான்கு செயலிகளில். மெய்நிகர் இயந்திரத்தில் இரண்டாவது Linux ஐயும் துவக்க முடியும். மாதிரி (Lean இல்) இயக்கக்கூடியது, உண்மையான kernel க்குப் போதுமான அளவு முழுமையானது.
- GCC, Python, JIT உடன் Java, nginx, Doom போன்ற [முழுப் பயனர் பயன்பாடுகள் ஓடுகின்றன](../../x86-model/x86-examples/README.md). Lean கூட மாதிரியில் ஓடுகிறது; தானே அதில் ஓடும்போது மாதிரி பற்றிய நிரூபணங்களைச் சரிபார்க்கிறது.
- Rattle பதிப்புக்குத் துணையான [Lean இல் சிறிய கோவை மொழிக்கான சரிபார்க்கப்பட்ட தொகுப்பி](../../x86-model/x86-demo/README.md), மாதிரிக்கு எதிராக நிரல்களை எப்படி நிரூபிப்பது என்று காட்டுகிறது.

## தொடங்குதல்

- Rattle நிரல்கள் எழுத விரும்பினால், [தொகுப்பியைக் கட்டி](../../rattle/README.md#building-from-source) [வழிகாட்டியைப்](../../rattle/docs/GUIDE.md) படியுங்கள்.
- AnTT கற்க விரும்பினால், [பயிற்சியைப்](../../antt/docs/primer.md) படியுங்கள்.
- AI மாதிரியுடன் பணிபுரிய, அதற்கு [skills](../../skills) கொடுங்கள். அவை Agent Skills வடிவில் உள்ளன, ஆகவே உங்கள் கருவியின் skills அடைவில் நகலெடுக்கலாம்.
- x86 செயலி மாதிரியில் binary ஓட்ட, [கட்டுமான வழிகாட்டியைப்](../../x86-model/README.md#building) பின்பற்றி, [எடுத்துக்காட்டுப் பயன்பாடுகளைப்](../../x86-model/x86-examples/README.md) பாருங்கள்.

## பாதுகாப்புக் கருத்தில்கொள்ளல்கள்

[அச்சுறுத்தல் மாதிரி](../../rattle/docs/THREAT_MODEL.md) நம்பப்படும் அடித்தளத்தையும் அறியப்பட்ட ஓட்டைகளையும் பட்டியலிடுகிறது. [AnTT README](../../antt/README.md#trusted-base) சரிபார்ப்பியின் நம்பப்படும் அடித்தளத்தை விளக்குகிறது.

- AnTT, Rattle இல் அறியப்பட்ட ஓட்டைகள் உள்ளன, இன்னும் இருக்கலாம். இரண்டையும் உற்பத்தியில் பயன்படுத்தாதீர்கள்.
- Rattle துவக்கக் கருவித்தொடர் AnTT ஐச் சார்ந்தது; AnTT சரிபார்க்கப்படவில்லை, அதுவே Rust கருவித்தொடரைப் பயன்படுத்துகிறது. Rattle தொகுப்பி பற்றிய தேற்றங்கள் `rattle` இயங்குகோப்புக்குக் கண்டிப்பாகப் பொருந்தாது, ஏனெனில் அது AnTT, musl ஐ நிலையாக இணைக்கிறது.
- எங்கள் நிரூபணங்கள் x86 மற்றும் Linux இன் மாதிரியில் நிற்கின்றன; உண்மையானவற்றுடன் அதன் ஒத்திசைவு சோதிக்கப்பட்டது, நிரூபிக்கப்படவில்லை. மாதிரியில் சூழல் பற்றிய அனுமானங்கள் உள்ளன, ஓடும்போது எதுவும் அவற்றைச் சரிபார்ப்பதில்லை. எடுத்துக்காட்டாக, செயலியிலும் kernel இலும் பிழையில்லை, பிழைத்திருத்தி இணைக்கப்படவில்லை, யாரும் (நிரலும்கூட) `/proc` வழியாக அதன் நினைவகத்தில் எழுதுவதில்லை என்று அது அனுமானிக்கிறது. [அச்சுறுத்தல் மாதிரிச் சுருக்கத்தையும்](../../rattle/docs/THREAT_MODEL.md#the-machine), [Linux](../../x86-model/x86-user/docs/CLAIM.md), [செயலி](../../x86-model/x86/docs/CLAIM.md) க்கான முழு அனுமானப் பட்டியல்களையும் பாருங்கள்.
- சரிபார்ப்பு, விரோதமான கட்டுமானக் கோப்புகள் அல்லது போலியான தற்காலிகச் சேமிப்புகளிலிருந்து பாதுகாக்காது. நீங்கள் நம்பாதவர்களுடனோ பணிகளுடனோ AnTT அல்லது Bazel சேமிப்புகளைப் பகிராதீர்கள்.
- நிரூபணங்கள் இன்றிக் கட்டப்பட்ட நிரல்களுக்கு Rattle எந்த உத்தரவாதமும் தருவதில்லை.
- `tools`, `tests` அடைவுகளிலுள்ள script கள் நம்பகமான உள்ளீட்டுக்கு மட்டுமே.

## திறந்த கேள்விகள்

- **விளைவுகள்**: ஒரு சார்பு செய்யும் அமைப்பு அழைப்புகளையும் அது panic ஆகலாமா, முடியாமல் போகலாமா என்பதையும் ஒப்பந்தங்கள் கூற முடியும், ஆனால் ஒவ்வொரு கூற்றுக்கும் தனி நுட்பம் உள்ளது. மொழியில் ஒரு விளைவு அமைப்பு இவற்றை ஒன்றிணைக்க முடியுமா?
- **ஒப்பந்த வாசிப்புத்தன்மை**: AnTT தெரியாத மனிதர்களுக்கும் ஒப்பந்தங்கள் படிக்கக்கூடியவையாக எப்படி ஆக்குவது? முறைசார் முறைகளைக் கைக்கொள்வதற்கு “வெற்றிக் குழி” ஒன்றை எப்படி வடிவமைப்பது?
- **stack, heap வழிதல் செயலிழப்புகள் இல்லை என நிரூபித்தல்**: Rattle இன் பொருளியல் வழிதலை மாதிரியாக்குகிறது, ஆனால் இன்னும் அதை விலக்க முடியவில்லை. ஒப்பந்தங்களிலும் மேம்படுத்தும் பின்பகுதி வரையிலும் வளக் கட்டுப்பாடுகள் எப்படி இருக்க வேண்டும்?
- **உயிர்ப்புத்தன்மையும் நிலையான நேரமும் நிரூபித்தல்**: முடிவுறுதலை நிரூபிக்க முடியும், ஆனால் உயிர்ப்புத்தன்மையையோ நேரம், பக்கத்தடங்கள் பற்றிய பாதுகாப்புப் பண்புகளையோ முடியாது.
- **FFI ஐ நிரூபித்தல்**: C க்கான அழைப்புகள் axiom களாக அறிவிக்கப்பட்ட ஒப்பந்தங்களை எடுத்துக்கொள்கின்றன; விளையும் இயங்குகோப்பை எந்தத் தேற்றமும் உள்ளடக்குவதில்லை. மொழிகளுக்கிடையே தேற்றங்களை எளிதாக இணைக்க முடியுமா?
- **kernel உருவாக்கத்துக்கு Rattle**: உயர் உத்தரவாத kernel களுக்கு Rattle பொருந்தும், ஆனால் அதற்குத் தனித்தியங்கும் இலக்கு, வன்பொருள் மாதிரிகள், அழைப்பு மரபைப் பின்பற்றாத assembly துண்டுகள் தேவை.
- **மேலும் இலக்குகள்**: பல கட்டமைப்புகளுக்கும் இயக்க முறைமைகளுக்கும் நூலக crates ஐ எப்படி நிரூபிப்பது? தற்போது glibc இல்லாத x86-64 Linux ஐ மட்டுமே ஆதரிக்கிறோம்.
- **சரிபார்ப்பை விரிவாக்குதல்**: இன்று Rattle ஒரு Linux பயனர் செயல்முறையைச் சரிபார்க்கிறது. பெரிய பகிர்ந்த அமைப்புகள் பற்றிய தேற்றங்களுக்கு அதை எப்படி விரிவாக்குவது?
- **படிப்படியான ஏற்பு**: ஏற்கெனவே உள்ள Rust crates வரைபடங்களிலும், JavaScript, JVM, .NET போன்ற பிற சூழல்தொகுதிகளிலிருந்தும் Rattle ஐப் படிப்படியாகக் கொண்டுவருவதை எப்படி எளிதாக்குவது?
- **கருவித்தொடரும் தொகுப்பு மேலாண்மையும்**: இன்று Rattle, Bazel இயக்கும் monorepo போன்ற அமைப்பை அனுமானிக்கிறது; தொகுப்புப் பதிவகம் எதுவும் வழங்குவதில்லை.

## நன்றியறிதல்

நிரலாக்க மொழிச் சமூகத்தின் பல தசாப்தப் பணியின் மேல் Rattle கட்டப்பட்டுள்ளது. நாங்கள் மிகவும் கடமைப்பட்டவை:

- **Rust**: Rattle இன் தொடரியல், வகை அமைப்பு, MIR, நிலையான நூலகம் Rust ஐப் பின்பற்றுகின்றன; எங்கள் கடன்வாங்கல் சரிபார்ப்பி Polonius ஐப் பின்பற்றுகிறது. எங்கள் pinning வடிவமைப்பு withoutboats இன் கட்டுரைகளை, குறிப்பாக Pinned Places (withoutboats, 2024), அடிப்படையாகக் கொண்டது.
- **RustBelt மற்றும் அதன் வழித்தோன்றல்கள்**: எங்கள் நிரல் தருக்கம் Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) மற்றும் அதன் நீட்சி (Gäher et al., OOPSLA 2026), Nola (Matsushita et al., PLDI 2025) ஆகியவற்றின் மேல் கட்டப்பட்டது.
- **பொருளியல்**: MIR பொருளியல் MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023), VIP (Lepigre et al., POPL 2022) ஆகியவற்றிலிருந்து பெறுகிறது.
- **முடிவுறுதலும் முட்டுக்கட்டையின்மையும்**: Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015), Ghost Signals (Reinhard et al., CAV 2021) ஆகியவற்றைப் பின்பற்றுகிறோம்.
- **சரிபார்க்கப்பட்ட தொகுப்பு**: எங்கள் பின்பகுதி நிரூபணங்கள் CompCert (Leroy, CACM 2009), Concurrent CompCert (Cuellar et al., Princeton TR 2020) கட்டுரைகளையும், Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022) ஐயும் பின்பற்றுகின்றன.
- **தொகுப்பியும் இயக்கநேரமும்**: generics அணுகுமுறையை Swift இலிருந்தும், பல மேம்படுத்தல்களை LLVM இலிருந்தும், தரவுமைய தொகுப்பி வடிவமைப்பை Zig இலிருந்தும், நினைவக ஒதுக்கி வடிவமைப்பை Mimalloc (Leijen et al., APLAS 2019) இலிருந்தும் எடுத்தோம்.
- **வகைக் கோட்பாடு**: AnTT உயர் தூண்டல் வகைகளுடன் (Cavallo et al., POPL 2019) Cartesian cubical வகைக் கோட்பாட்டை (Angiuli et al., MSCS 2021) செயல்படுத்துகிறது. cooltt, redtt, Agda, András Kovács இன் cctt, smalltt ஆகியவற்றிலிருந்து பெறுகிறது; அதன் நூலகம் Lean, Mathlib ஐப் பின்பற்றுகிறது.
- **செயலி மற்றும் நினைவக மாதிரியாக்கம்**: x86 செயலிகளை விவரிக்கும் வழக்கமான நிர்ணயமற்ற செயற்பாட்டுப் பொருளியலைச் செயல்படுத்துகிறோம். அறிவுறுத்தல் பொருளியல் Intel, AMD கையேடுகளிலிருந்து பெறப்பட்டு, கவனிக்கப்பட்ட சோதனைத் தரவிலிருந்து தொகுக்கப்பட்டது, Stratified Synthesis (Heule et al., PLDI 2016) போல. x86-TSO நினைவக மாதிரியை (Sewell et al., CACM 2010) செயல்படுத்துகிறோம்.

முழுப் பட்டியல் [Rattle இன் தொடர்புடைய பணி](../../rattle/RELATED_WORK.md), [AnTT இன் மேற்கோள்கள்](../../antt/docs/sources.md), [அறிவிப்புகள்](../../NOTICE) ஆகியவற்றில் உள்ளது.

## நன்றி

Open Rattle ஐ ஆதரிப்பதற்கு [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai), [Latchkey](https://latchkey.dev) ஆகியோருக்கு நன்றி.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## உரிமம்

Copyright 2026 Anthropic PBC

`NOTICE` அல்லது ஒரு அடைவின் உரிமக் கோப்பு வேறுவிதமாகக் கூறாத இடங்களில், குறியீடு [Apache 2.0 உரிமத்தின்](../../LICENSE) கீழ் உரிமம் பெற்றது. [`NOTICE`](../../NOTICE) பிறரின் பணிக்கான அறிவிப்புகளைத் தருகிறது.
