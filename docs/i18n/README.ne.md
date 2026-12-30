# Open Rattle: योगदान गर्न मिल्ने खुला स्रोत Rattle

<!-- intro:start -->
Open Rattle, Rattle को खुला स्रोत सामुदायिक फोर्क हो। Rattle Rust जस्तो प्रोग्रामिङ भाषा हो जसका प्रोग्राममा मेसिनले जाँचेका प्रमाण हुन्छन्।
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**प्रायोजकहरू:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[प्रायोजक बन्नुहोस् →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**स्वागत छ!** Open Rattle, [Rattle](https://github.com/anthropics/rattle) को खुला स्रोत सामुदायिक फोर्क हो, Anthropic को Rust जस्तो भाषा जसका प्रोग्राम मेसिनले जाँचेका प्रमाणसहित आउँछन्। मूल भण्डार अनुसन्धान पूर्वावलोकन हो जसले योगदान लिँदैन। यहाँ हामी लिन्छौँ: मानिसबाट, AI एजेन्टबाट, र एजेन्टसँग काम गर्ने मानिसबाट। वेबसाइट: [openrattle.org](https://openrattle.org/)। च्याट: [Discord](https://discord.gg/gbQxNXMdR2)। Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/)। प्याकेज: [crates.openrattle.org](https://crates.openrattle.org/) ले सूची देखाउँछ; जोसुकैले [एउटा प्रकाशित गर्न सक्छ](../../stack/cargo-rattle/GUIDE.md#publish-a-package)।

**कोष सुनिश्चित: Open Rattle अर्को दुई वर्षका लागि पूर्ण रूपमा दिगो छ।** हरेक पुल रिक्वेस्ट जाँचिन्छ र २४ घण्टाभित्र निर्णय पाउँछ।

**सुरक्षा कमजोरी, वा पास हुने गलत प्रमाण भेट्टाउनुभयो? [यहाँ निजी रूपमा रिपोर्ट गर्नुहोस्](https://github.com/openrattleorg/rattle/security/advisories/new)।** जुनसुकै GitHub खाताले पठाउन सक्छ, र हामीलाई पहिले सोध्नु पर्दैन। मेन्टेनरले मात्र देख्छन्। कृपया यसका लागि सार्वजनिक इस्यु नखोल्नुहोस्।

जुनसुकै इस्यु वा पुल रिक्वेस्ट निर्धक्क पठाउनुहोस्। हामी इमानदार गल्तीका लागि कसैलाई प्रतिबन्ध लगाउँदैनौँ, जानीजानी दुर्भावनापूर्ण कोडका लागि मात्र। आएका अधिकांश मर्ज गर्छौँ र छिटो अघि बढ्छौँ, त्यसैले यहाँ योगदान छिटो जम्मा हुन्छ। मेन्टेनरका आफ्नै टिप्पणी (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` र `reviews/`) सार्वजनिक छन्, ताकि तपाईंको AI ले तिनबाट सिक्न सकोस्। Anthropic र OpenAI ले खुला स्रोत योगदानकर्तालाई निःशुल्क Claude र Codex प्लान दिने कार्यक्रम चलाउँछन्: यहाँको तपाईंको कामले आवेदनलाई बल दिन सक्छ।

**पुल रिक्वेस्ट खोल्नुअघि जाँच चलाउनुहोस्:** कमिट गर्नुहोस्, `python3 tools/check.py` चलाउनुहोस्, देखाएका कुरा ठीक गर्नुहोस्, र त्यसले छापेको लाइन PR विवरणमा राख्नुहोस्: यसले तपाईंका जाँच हरिया छन् भनी घोषणा गर्छ। त्यसविना, वा रातो नतिजासँग, CI सुरु हुँदैन, PR मर्ज हुन सक्दैन, र बटले तपाईंलाई फिर्ता पठाउँछ। कमान्डले तपाईंले बदलेको अनुसार जाँच छान्छ र मेसिनले चलाउन नसकेका कुरा सूचीबद्ध गर्छ। इमानदार गल्ती ठीक छ, किनकि त्यो भित्र पस्न सक्दैन: CI ले हरेक पुल रिक्वेस्ट फेरि जाँच्छ, र हरेक जाँच पास नभएसम्म केही मर्ज हुँदैन। कुनै फेल भयो भने तपाईं वा तपाईंको AI ले ठीक गरेर फेरि पुश गर्छ; मेन्टेनरले तपाईंका लागि ठीक गर्दैनन्। कोर छुने पुल रिक्वेस्टमा कोर मेन्टेनरले CI सुरु गर्छ र समीक्षा गर्छ।

> [!NOTE]
> Open Rattle, Anthropic सँग आबद्ध छैन र Anthropic ले यसको समर्थन गर्दैन। "Rattle" Anthropic को मूल परियोजनाको नाम हो। यो फोर्क यसका योगदानकर्ताले चलाउँछन्, र मूल फाइलमा हाम्रा परिवर्तन Git इतिहासमा छन्।

## यहाँबाट सुरु गर्नुहोस्

| तपाईं हुनुहुन्छ | यसबाट सुरु गर्नुहोस् |
|---|---|
| Rattle मा नयाँ | [गाइड](../../rattle/docs/GUIDE.md), त्यसपछि [AnTT प्राइमर](../../antt/docs/primer.md) |
| गर्ने काम खोज्दै | क्रमका लागि [ROADMAP.yaml](../../ROADMAP.yaml) र दोहोरो काम नगर्न [खुला पुल रिक्वेस्ट](https://github.com/openrattleorg/rattle/pulls) हेर्नुहोस् |
| योगदान गर्न तयार | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): परिवर्तन कसरी भित्रिन्छ |
| ठूलो लक्ष्य खोज्दै | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, वेब, RISC-V, ARM64, GPUs |
| निर्णय कसरी हुन्छ | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) र [MAINTAINERS](../../MAINTAINERS) |
| AI एजेन्ट (वा चलाउने) | [AGENTS.md](../../AGENTS.md) र [skills](../../skills), त्यसपछि CONTRIBUTING.yaml |
| मूल भण्डारमा PR भएको | यहाँ खोल्नुहोस्। हामी समीक्षा गर्न पाउँदा खुसी हुनेछौँ |
| सुरक्षा कमजोरी भेट्टाउने | [निजी रूपमा रिपोर्ट गर्नुहोस्](https://github.com/openrattleorg/rattle/security/advisories/new), पहिले सोध्नु पर्दैन |
| प्रश्न वा विचार भएको | [इस्यु खोल्नुहोस्](https://github.com/openrattleorg/rattle/issues/new) |

### भण्डार नक्सा

- **कोड:** [`rattle/`](../../rattle/README.md) मा भाषा, कम्पाइलर र मानक लाइब्रेरी छन्; [`antt/`](../../antt/README.md) प्रुफ चेकर हो; [`stack/`](../../stack/README.md) वेब एप्लिकेसन स्ट्याक हो। यसको crate अनुक्रमणिकाले हरेक crate के गर्छ र केमा निर्भर छ देखाउँछ।
- **कागजात:** [भाषा गाइड](../../rattle/docs/GUIDE.md) `rattle/docs/` मा छ। मूल [`docs/`](../../docs/templates/project-yaml/README.md) मा परियोजनाका YAML टेम्प्लेट छन्; [`stack/docs/`](../../stack/docs/README.md) API पृष्ठ बनाउने औजार हो।
- **अवस्था:** अहिले के चल्छ भन्नका लागि [crate अनुक्रमणिका](../../stack/README.md) वा [प्लेटफर्म समर्थन](../../README.md#platform-support) बाट सुरु गर्नुहोस्। [PLAN](../../PLAN.yaml) ले हालका लक्ष्य, [TODO](../../TODO.yaml) ले निश्चित खुला काम, र [ROADMAP](../../ROADMAP.yaml) ले दीर्घकालीन प्लेटफर्म लक्ष्य देखाउँछ।

## दस मिनेटमा आजमाउनुहोस्

प्रुफ चेकर AnTT, Linux र Apple silicon Mac मा Cargo ले बन्छ। तपाईंलाई Git र [rustup](https://rustup.rs) चाहिन्छ; पहिलो `cargo` रनले तोकिएको टुलचेन इन्स्टल गर्छ।

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

अन्तिम कमान्डले AnTT को मानक लाइब्रेरी जाँच्छ। यसको अन्तिम लाइनले कति घोषणा स्वीकृत भए र `0 not` भन्नुपर्छ। अब तपाईं `antt/lib` को कुनै प्रमाण बदलेर फेरि जाँच्न सक्नुहुन्छ। विवरण [macOS मा AnTT बनाउने](../../antt/docs/building-on-macos.md) मा छ, र [प्राइमर](../../antt/docs/primer.md) ले भाषा सिकाउँछ। Rattle कम्पाइलर x86-64 Linux मा लामो बिल्ड हो: [स्रोतबाट बनाउने](../../rattle/README.md#building-from-source) हेर्नुहोस्।

## तपाईंको पहिलो पुल रिक्वेस्ट

| चरण | के गर्ने |
|---|---|
| 1. एउटा सानो कुरा छान्नुहोस् | टाइपो, कागजातको अस्पष्ट चरण, वा [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. फोर्क र ब्रान्च | GitHub मा यो भण्डार फोर्क गरेर परिवर्तनको नामको ब्रान्च बनाउनुहोस् |
| 3. परिवर्तन गर्नुहोस् | एउटा विषय। कमिट गरी `python3 tools/check.py` चलाएर देखाएका कुरा ठीक गर्नुहोस् (अनिवार्य) |
| 4. पुल रिक्वेस्ट खोल्नुहोस् | `main` मा। कमान्डले छापेको लाइन टेम्प्लेटमा राख्नुहोस्, र कुनै AI मोडेलले सहायता गरेको भए भन्नुहोस् |
| 5. जवाफ पढ्नुहोस् | जाँच र समीक्षा फर्किन्छ। भेटिएका कुरा ठीक गरी फेरि पुश गर्नुहोस्; सबै जाँच पास भएपछि मर्ज हुन्छ |

## Open Rattle को तुलना

Rattle का हरेक फोर्क, आफ्नै कमिटअनुसार क्रमबद्ध। [`tools/site-stats`](../../tools/site-stats) को stats कामले हरेक केही मिनेटमा फेरि गनेर यो तालिका बनाउँछ; पाठ रूपमा हेर्न क्लिक गर्नुहोस्।

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## मूल Rattle मा हामीले थपेका कुरा

Open Rattle [Anthropic को Rattle](https://github.com/anthropics/rattle) बाट सुरु हुन्छ र त्यसका सबै कुरा राख्छ। यो तालिकाले दुवैका पूरा सुविधा गन्छ; तालिका [openrattle.org](https://openrattle.org/#original) मा पनि छ।

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

योजना भए वा नभए पनि हाम्रै सुविधा सूचीमा गनिएको। हामीले थपेका धेरैजसो परीक्षण भएका छन्, अझै प्रमाणित भएका छैनन्।

<!-- original:end -->

## प्लेटफर्म समर्थन

Rattle को कति भाग पूरा भयो, गनिएको: 25/150 को अर्थ 150 मध्ये 25 पूरा, र पूरा गणना हरियो हुन्छ। हरेक सुविधाको आफ्नै पङ्क्ति र जाँचबिन्दु छन्: UI तालिकाले हरेक प्लेटफर्ममा हरेक क्लिक, कुञ्जी र मेनु देखाउँछ, र तलका सूचीले हरेक पूरा सुविधा पछाडिको परीक्षण बताउँछन्; [ROADMAP.yaml](../../ROADMAP.yaml) ले प्रमाण स्तर A1 देखि A3 बुझाउँछ। यिनै तालिका [openrattle.org](https://openrattle.org/#support) मा छन्। दुवै `main` को [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) बाट बन्छन् र आफैँ पछ्याउँछन्: कुनै सुविधा पूरा गर्ने पुल रिक्वेस्ट आएको केही मिनेटमै हरियो हुन्छ।

<!-- support:start -->

🟢 पूरा: हरेक जाँचबिन्दु सकियो · 🟡 विकासमा: 25/150 को अर्थ 150 मध्ये 25 पूरा · 🔴 योजनामा छैन · ⚪ लागू हुँदैन

**अपरेटिङ सिस्टम र प्रोसेसर**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**फ्रन्ट एन्ड र UI: हरेक प्लेटफर्ममा हरेक सुविधा**

**कति चल्छ, गनिएको**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**माउस, ट्र्याकप्याड र कलम**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad र Android फोन तथा ट्याब्लेटले कम्प्युटरजस्तै माउस वा ट्र्याकप्याड लिन्छन्; iPhone ले AssistiveTouch सेटिङबाट मात्र पोइन्टर देखाउँछ। स्रोत: [Apple, पोइन्टर अन्तर्क्रिया](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone पोइन्टर](https://support.apple.com/en-us/111775), [Android, ठूला स्क्रिनमा इनपुट](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens)।

**टच स्क्रिन**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

नोभेम्बर २०२६ मा टच डिस्प्ले भएका Mac बिक्रीमा आएकाले macOS यहाँ छ; अरू Mac मा यी पङ्क्तिका लागि Sidecar मा जोडिएको iPad चाहिन्छ। स्रोत: [Apple, इशाराहरू](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, macOS का लागि डिजाइन](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos)।

**किबोर्ड, पाठ र क्लिपबोर्ड**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

एपभित्रका सर्टकट हार्डवेयर किबोर्डसहित iPhone, iPad र Android मा पनि चल्छन्। अर्को एप अगाडि हुँदा पनि चल्ने ग्लोबल सर्टकट डेस्कटप प्रणालीका लागि हुन्: हामीले iOS मा त्यसको कुनै कल भेटेनौँ, र Android मा accessibility सेवाले मात्र अन्य एपका कुञ्जी देख्छ। स्रोत: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, किबोर्ड सर्टकट](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html)।

**फारम फिल्ड**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**स्क्रोलिङ र लेआउट**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**मेनु, संवाद र पप-अप**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**तयार कम्पोनेन्ट**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**रूप, मिडिया र एनिमेसन**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**पहुँचयोग्यता र भाषाहरू**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**कम्पोनेन्ट**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**सिग्नल र स्टेट**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Async काम र टाइमर**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**पृष्ठ र राउटिङ**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**वेब पृष्ठ**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**सर्भर फङ्सन**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**कम्प्युटर वा फोनका एप**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad र Android ले पनि एउटै एपका धेरै विन्डो खोल्छन्, र iPadOS 26 मा एपका लागि मेनु बार छ। भाइब्रेसनमा वेबको Vibration API (हरेक ब्राउजरमा छैन), Mac ट्र्याकप्याड र त्यो सुविधा भएका Windows उपकरण पर्छन्। स्रोत: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, बहु-विन्डो](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics)।

**विकासकर्ता औजार**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**पूर्वाधार: चलाउने र तैनाथ गर्ने**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**पूर्वाधार: भण्डारण, डाटाबेस, लाइन र AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**पूर्वाधार: एउटै प्रदायकसँग मात्र**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**साइन इन, खाता र क्लाउड सेभ**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a को अर्थ प्रदायकको आफ्नै कागजातमा त्यस्तो सेवा देखिँदैन। GitHub, Amazon र X ले प्रयोगकर्ताका लागि ID टोकन दिँदैनन्, त्यसैले Rattle ले तिनको API लाई कसले साइन इन गर्‍यो भनी सोध्नेछ। Amazon र LinkedIn ले प्रोग्रामबाट पहुँच रद्द गर्ने कुनै तरिका कागजातमा दिँदैनन्। काम #70 मा ट्र्याक हुन्छ। स्रोत: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive एप फोल्डर](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox भण्डारण](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud)।

**चिप, Python र PyTorch: कम्पाइल र रन**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

साना शब्दले Rattle ले प्रयोग गर्ने निर्माताको आफ्नै औजारको नाम बताउँछन्। Python र PyTorch चिप होइनन्: तिनका स्तम्भले त्यही कुरा तिनमा लेखिएको कोडसम्म कसरी पुग्छ भन्छन्। RISC-V प्रोसेसर हो, त्यसैले प्रोग्राम त्यसमा सिधै चल्छन् र केही कपी हुँदैन। काम GPU का लागि #22, TPU, Trainium र Inferentia का लागि #24, RISC-V का लागि #14 र Python तथा PyTorch का लागि #26 मा ट्र्याक हुन्छ। स्रोत: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html)।

**चिप, Python र PyTorch: गणित, मोडेल र धेरै चिप**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium र Inferentia ले आफ्ना निर्देशन सेट प्रकाशित गर्दैनन्, त्यसैले Rattle तिनसम्म StableHLO र तिनकै कम्पाइलर मार्फत पुग्छ। स्रोत: [AMD ROCm रिलिज टिप्पणी](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [Cloud TPU मा PyTorch](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu)।

**चिप, Python र PyTorch: औजार, परीक्षण र प्रमाण**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

निर्माताको कम्पाइलर, ड्राइभर र चिप भरोसायोग्य मानिन्छन्, प्रमाणित होइनन्।

**पूरै स्ट्याकभरि**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**भाषा: हरेक सुविधा**

**पूरा**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**विकासमा**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**योजनामा छैन**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**मानक लाइब्रेरी: हरेक सुविधा**

**पूरा**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**विकासमा**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**कम्पाइलर: हरेक सुविधा**

**पूरा**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**विकासमा**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**योजनामा छैन**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**प्रमाण: हरेक सुविधा**

**पूरा**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**विकासमा**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**औजार: हरेक सुविधा**

**पूरा**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**विकासमा**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**ब्याक एन्ड र सर्भर: हरेक सुविधा**

**पूरा**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**विकासमा**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**क्लाउड र पूर्वाधार: हरेक सुविधा**

**पूरा**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**विकासमा**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, एक्सेलेरेटर र Python: हरेक सुविधा**

**पूरा**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**विकासमा**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## सहयोग गर्ने राम्रा ठाउँ

| क्षेत्र | उदाहरण | Rattle बिल्ड चाहिन्छ? |
|---|---|---|
| कागजात | टाइपो, अस्पष्ट चरण, गाइडमा थप उदाहरण | चाहिँदैन |
| AnTT औजार | `antt-lsp`, फर्म्याटर, त्रुटि सन्देश | चाहिँदैन, AnTT Cargo ले बन्छ |
| Mac | AnTT Apple silicon मा बन्छ र क्यास हुन्छ: [कसरी](../../antt/docs/building-on-macos.md) | चाहिँदैन |
| प्रमाण र उदाहरण | [उदाहरण](../../rattle/examples) मा नयाँ प्रमाणित प्रोग्राम | चाहिन्छ |
| कम्पाइलर र लाइब्रेरी | निदान सन्देश, अनुबन्धसहितका लाइब्रेरी फङ्सन | चाहिन्छ |
| अनुसन्धान | तलका [खुला प्रश्न](../../README.md#open-questions) | पहिले इस्यु खोल्नुहोस् |

Mac मा [AnTT](../../antt/docs/building-on-macos.md) बाट सुरु गर्नुहोस्: करिब दस मिनेटमा बन्छ। पूरा Rattle कम्पाइलर x86-64 Linux मा बन्छ र घण्टौँ लाग्छ; Mac मा x86-64 Linux VM चल्छ। लक्ष्य Linux, macOS, Windows, iOS, Android, वेब, ARM64, RISC-V र GPU हो। [रोडम्याप](../../ROADMAP.yaml) मा प्रत्येकको ट्र्याकिङ इस्यु छ।

## हामी कसरी काम गर्छौँ

- हरेक योगदान स्वागतयोग्य छ, जसले वा जेले लेखे पनि। LLM ले सहायता गरेको भए भन्नुहोस्। PR टेम्प्लेटले सोध्छ।
- आफ्नो PR को जिम्मेवार तपाईं हुनुहुन्छ। यसलाई बुझाउन तयार रहनुहोस्।
- प्रमाण AnTT ले जाँच्छ, त्यसैले पास हुने प्रमाण मान्य हुन्छ, जसरी लेखिए पनि।
- [भरोसायोग्य आधार](../../CONTRIBUTING.yaml) का परिवर्तनको मानिसले ध्यानपूर्वक समीक्षा गर्छ, किनकि त्यहाँको एउटा बगले गलत प्रमाण पास गराउन सक्छ।
- दयालु बन्नुहोस्। यहाँ धेरै मानिस formal verification मा नयाँ छन्। हाम्रा [सामुदायिक नियम](../../.github/CODE_OF_CONDUCT.md) ले के देख्न मन पर्छ, के छोड्ने र केही गलत हुँदा कसरी भन्ने बताउँछन्।

---

*यस README को बाँकी भाग मूल भण्डारबाट हो र Anthropic ले जारी गरेको Rattle को वर्णन गर्छ।*

> [!WARNING]
> Rattle को सुरक्षा अडिट भएको छैन, त्यसैले यसलाई तैनाथी वा अविश्वसनीय वा दुर्भावनापूर्ण कोडको प्रमाणीकरणका लागि प्रयोग गर्नु हुँदैन।

Rattle निम्न लक्ष्य भएको Rust जस्तो, dependently-typed भाषा हो:

- **शुद्धता**: Rattle ले सामान्य प्रयोजनका प्रोग्रामको सुरुदेखि अन्त्यसम्म प्रमाणीकरण सम्भव बनाउँछ, लक्ष्य प्रोसेसरमा चल्ने executable का बाइटसम्मै। यसमा पूर्वनिर्धारित रूपमा मेमोरी सुरक्षा छ तर ठूला प्रणालीको कार्यात्मक शुद्धता प्रमाणसम्म विस्तार हुन्छ, र वातावरणबारेका आफ्ना अनुमान स्पष्ट बताउँछ।
- **छिटो कम्पाइलेसन**: Rattle को लक्ष्य Rust भन्दा 10x छिटो डिबग बिल्ड र छिटो इन्क्रिमेन्टल बिल्ड हो, इन्क्रिमेन्टल मोडमा सम्पादनदेखि बाइनरीसम्म 100ms भन्दा कम।
- **छिटा बाइनरी**: Rattle Rust जत्तिकै अभिव्यक्तिशील छ र OS कर्नेल र ड्राइभरदेखि भाषा रनटाइम र वितरित प्रणालीसम्म तल्लो-स्तर सिस्टम प्रोग्रामिङका लागि उपयुक्त छ। यसमा पूर्ण प्रमाणित, self-hosted O3 ब्याक एन्ड छ जो LLVM O3 सँग प्रतिस्पर्धा गर्छ।

हामीले Rattle बलियो शुद्धता ग्यारेन्टी र तुलनात्मक रूपमा सानो भरोसायोग्य कोडबेस भएका उच्च कार्यसम्पादन, सामान्य प्रयोजनका प्रोग्राम बनाउन सकियोस् भनी बनायौँ। Rattle को डिजाइन ठूला कोडबेस र बढ्दो मोडेल बुद्धिसँग विस्तार हुन बनाइएको हो, जहाँ अझ बुद्धिमान् मोडेलले जटिल कार्यान्वयनका प्रमाण यान्त्रिक बनाउन सहयोग गर्न सक्छन्। LLM ले धेरैजसो कोड लेख्दा प्रोग्रामको formal verification सही र सुरक्षित सफ्टवेयर विकासका लागि महत्त्वपूर्ण प्रविधि हो भन्ने हाम्रो विश्वास छ।

यस भण्डारमा केही प्रमुख सामग्री छन्:

| फोल्डर | सामग्री |
|---|---|
| [`rattle/`](../../rattle/README.md) | Rattle भाषा: कम्पाइलर, प्रोग्राम तर्क, मानक लाइब्रेरी र उदाहरण |
| [`antt/`](../../antt/README.md) | AnTT, अनुबन्ध र प्रमाण लेखिने dependent type theory र प्रुफ सहायक |
| [`x86-model/`](../../x86-model/README.md) | Lean र AnTT दुवैमा x86 प्रोसेसर र Linux प्रक्रियाको formal मोडेल |

## सिंहावलोकन

Rattle फङ्सनमा `requires` र `ensures` अनुबन्ध लेखिन्छन्, जो AnTT मा व्यक्त हुन्छन्। उदाहरणका लागि, [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) को यो accessor मा bounds check छैन, किनकि हरेक बोलाउनेले index सीमाभित्र छ भनी प्रमाणित गर्छ।

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

कम्पाइलरको मध्यवर्ती रूप MIR मा Rattle को पूर्ण रूपले परिभाषित formal semantics छ, र फङ्सनका अनुबन्ध MIR माथिका प्रमाण दायित्वमा उठाइन्छन्। त्यसपछि कम्पाइलरले प्रमाणित ब्याक एन्डबाट MIR लाई x86 Linux executable मा बदल्छ, र हरेक ब्याक एन्डले मूल प्रोग्रामको semantics जोगाउँछ भनी प्रमाणित गर्नुपर्छ। सतही भाषाको अहिले परिभाषित semantics नभएकाले Rattle स्रोतदेखि MIR सम्मको फ्रन्ट एन्ड कम्पाइलेसन भरोसा गरिन्छ।

कम्पाइलर स्वयं [सिधै AnTT बाट bootstrap](../../rattle/README.md#bootstrapping) हुन्छ। थप विवरणका लागि [threat model](../../rattle/docs/THREAT_MODEL.md) हेर्नुहोस्।

## प्रदर्शन

### Rattle

- सानो expression भाषाबाट x86 executable सम्मको [प्रमाणित कम्पाइलर](../../rattle/examples/exprc/README.md)। यसको specification एउटा interpreter मात्र हो, र theorem एक लाइनको: Linux ले यसले निकालेका बाइट लोड गरेर चलाउँदा interpreter ले फर्काउने कुरा नै छाप्छन्।
- [प्रमाणित zlib](../../rattle/examples/zlib/README.md) जसले पूरा फाइललाई libdeflate भन्दा करिब 1.5x छिटो decompress गर्छ, जो हाम्रो प्रारम्भिक benchmark मा सबैभन्दा छिटो अप्रमाणित लाइब्रेरी हो। तीन कार्यान्वयनले उही ५०० लाइनको specification पूरा गर्छन्, र inline AVX-512 assembly समेत प्रमाणित छ।
- [प्रमाणित ray tracer](../../rattle/examples/ray_tracer/README.md), वास्तविक सङ्ख्यामाथिको भौतिकीदेखि floating point, SIMD र threads सम्म प्रमाणित। यसको specification rendering equation मा converge हुने प्रमाणित छ, र कार्यान्वयनले लाखौँ आकारमा उद्योगका ray tracer सँग प्रतिस्पर्धा गर्छ (प्रारम्भिक)।

### AnTT

- [Lean को झन्डै पूरा Mathlib](../../antt/mathlib/README.md), AnTT लाइब्रेरीका रूपमा: २,३०,००० भन्दा बढी theorems, अनुवाद गरी जाँचिएका।
- [Generalized Riemann Hypothesis को विद्यमान Lean प्रमाण](../../antt/mathlib/README.md), Claude सँगको Levent Alpöge को प्रमाणमा आधारित, 1.4 GB AnTT प्रमाण पदमा अनुवाद गरी जाँचिएको। तपाईंका Rattle प्रोग्राम प्रमाणित गर्ने उही चेकर अनुसन्धान गणितसम्म विस्तार हुन्छ। यो प्रमाणको अझै peer review भएको छैन।

### formal x86 प्रोसेसर मोडेल

- [Linux मोडेलमा boot हुन्छ](../../x86-model/x86-examples/README.md), reset देखि चार प्रोसेसरको shell सम्म। यसले virtual machine भित्र दोस्रो Linux पनि boot गर्न सक्छ। मोडेल executable छ (Lean मा) र वास्तविक कर्नेल चलाउन पर्याप्त पूर्ण छ।
- GCC, Python, JIT सहित Java, nginx र Doom जस्ता [पूरा user-space एप्लिकेसन](../../x86-model/x86-examples/README.md) चल्छन्। Lean समेत मोडेलमा चल्छ, जहाँ यसले मोडेलमा चल्दै मोडेलबारेको प्रमाण जाँच्छ।
- Rattle वालाको प्रतिरूप, [Lean मा सानो expression भाषाको प्रमाणित कम्पाइलर](../../x86-model/x86-demo/README.md) ले मोडेलविरुद्ध प्रोग्राम कसरी प्रमाणित गर्ने देखाउँछ।

## सुरुवात

- Rattle प्रोग्राम लेख्न [कम्पाइलर बनाउनुहोस्](../../rattle/README.md#building-from-source) र [गाइड](../../rattle/docs/GUIDE.md) पढ्नुहोस्।
- AnTT सिक्न [प्राइमर](../../antt/docs/primer.md) पढ्नुहोस्।
- AI मोडेलसँग काम गर्न उसलाई [skills](../../skills) दिनुहोस्। ती Agent Skills ढाँचामा छन्, त्यसैले तपाईं आफ्नो औजारको skills फोल्डरमा कपी गर्न सक्नुहुन्छ।
- x86 प्रोसेसर मोडेलमा बाइनरी चलाउन यसका [बिल्ड निर्देशन](../../x86-model/README.md#building) पछ्याउनुहोस् र [प्रदर्शन एप्लिकेसन](../../x86-model/x86-examples/README.md) हेर्नुहोस्।

## सुरक्षा विचार

[threat model](../../rattle/docs/THREAT_MODEL.md) ले भरोसायोग्य आधार गनाउँछ र थाहा भएका कमजोरी सूचीबद्ध गर्छ। [AnTT को README](../../antt/README.md#trusted-base) ले प्रुफ चेकरको भरोसायोग्य आधार बताउँछ।

- AnTT र Rattle दुवैमा थाहा भएका कमजोरी छन्, र थप हुन सक्छन्। कृपया कुनै पनि उत्पादनमा प्रयोग नगर्नुहोस्।
- Rattle टुलचेनको bootstrapping AnTT मा निर्भर छ, जो हाल अप्रमाणित छ, र त्यसले Rust टुलचेन प्रयोग गर्छ। Rattle कम्पाइलरका theorem `rattle` executable मा कडाइका साथ लागू हुँदैनन् किनकि यसले AnTT र musl लाई statically link गर्छ।
- हाम्रा प्रमाण x86 र Linux को मोडेलमा टुङ्गिन्छन्, जसको वास्तविकसँगको मेल परीक्षण गरिएको हो, प्रमाणित होइन। यसले वातावरणबारे अनुमान गर्छ, जसलाई रनटाइममा कसैले जाँच्दैन। उदाहरणका लागि प्रोसेसर र कर्नेलमा बग छैन, debugger जोडिएको छैन, र कसैले (प्रोग्राम आफैँसमेत) `/proc` मार्फत यसको मेमोरीमा लेख्दैन भन्ने मान्छ। [threat model सारांश](../../rattle/docs/THREAT_MODEL.md#the-machine) र [Linux](../../x86-model/x86-user/docs/CLAIM.md) तथा [प्रोसेसर](../../x86-model/x86/docs/CLAIM.md) का पूरा अनुमान सूची हेर्नुहोस्।
- कुनै जाँचले शत्रुतापूर्ण बिल्ड फाइल वा नक्कली क्यासबाट बचाउँदैन। भरोसा नभएका मानिस वा job सँग AnTT वा Bazel को क्यास साझा नगर्नुहोस्।
- प्रमाणविना बनेको प्रोग्रामका लागि Rattle ले कुनै ग्यारेन्टी दिँदैन।
- `tools` र `tests` फोल्डरका स्क्रिप्ट भरोसायोग्य इनपुटका लागि मात्र हुन्।

## खुला प्रश्नहरू

- **Effects**: अनुबन्धले फङ्सनले कुन system call गर्छ र panic वा समाप्त नहुन सक्छ कि भन्न सक्छ, तर हरेक कथनको आफ्नै संयन्त्र छ। के हामी सतही भाषामा effect system ले एकीकृत गर्न सक्छौँ?
- **अनुबन्धको पठनीयता**: AnTT नचिनेका मानव पाठकका लागि अनुबन्ध कसरी बुझिने बनाउने? र formal methods अपनाउन "सफलताको खाडल" कसरी डिजाइन गर्ने?
- **stack र heap overflow सहित abort-freedom प्रमाणित गर्ने**: Rattle को semantics ले stack र heap overflow मोडेल गर्छ तर अहिले तिनलाई रोक्ने संयन्त्र दिँदैन। अनुबन्धमा स्रोत सीमा कस्तो हुनुपर्छ र optimizing backend सम्म कसरी पुग्छ?
- **liveness र constant time प्रमाणित गर्ने**: हामी termination प्रमाणित गर्न सक्छौँ तर liveness वा timing र side channel सम्बन्धी सुरक्षा गुण देखाउन सक्दैनौँ।
- **FFI प्रमाणित गर्ने**: C का कलले घोषित अनुबन्धलाई axiom का रूपमा लिन्छन्, र कुनै theorem ले बनेको executable समेट्दैन। के भाषाहरूबीच theorem सजिलै जोड्ने उपाय छ?
- **कर्नेल विकासका लागि Rattle**: Rattle उच्च आश्वासन कर्नेल विकासका लागि आदर्श छ तर freestanding target, हार्डवेयर मोडेल, र calling convention नमान्ने assembly stubs चाहिन्छ।
- **थप target**: धेरै आर्किटेक्चर र अपरेटिङ सिस्टममा लाइब्रेरी crate कसरी प्रमाणित गर्ने? हामी हाल glibc विनाको x86-64 Linux मात्र समर्थन गर्छौँ।
- **प्रमाणीकरण विस्तार**: Rattle हाल एउटा userspace Linux प्रक्रिया प्रमाणित गर्छ। ठूला वितरित प्रणालीका theorem सम्म कसरी विस्तार गर्ने?
- **क्रमिक अपनाउने**: विद्यमान Rust crate graph भित्र र JavaScript, JVM, .NET जस्ता अन्य भाषा इकोसिस्टमबाट Rattle क्रमशः अपनाउन कसरी सजिलो बनाउने?
- **टुलचेन र प्याकेज व्यवस्थापन**: Rattle ले हाल Bazel ले चल्ने monorepo जस्तो संरचना मान्छ र कुनै package registry दिँदैन।

## आभार

Rattle प्रोग्रामिङ भाषा समुदायको दशकौँको काममा बनेको छ। हामी सबैभन्दा बढी यिनका ऋणी छौँ:

- **Rust**: Rattle को वाक्यरचना, टाइप प्रणाली, MIR र मानक लाइब्रेरी सबै Rust पछ्याउँछन्, र हाम्रो borrow checker ले Polonius पछ्याउँछ। pinning को हाम्रो डिजाइन withoutboats का लेख, विशेष गरी Pinned Places (withoutboats, 2024) बाट आएको हो।
- **RustBelt र त्यसका उत्तराधिकारी**: हाम्रो प्रोग्राम तर्क Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) र त्यसको अनुवर्ती (Gäher et al., OOPSLA 2026), तथा Nola (Matsushita et al., PLDI 2025) मा आधारित छ।
- **Semantics**: MIR को semantics MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) र VIP (Lepigre et al., POPL 2022) बाट लिइएको छ।
- **Termination र deadlock freedom**: हामी Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) र Ghost Signals (Reinhard et al., CAV 2021) पछ्याउँछौँ।
- **प्रमाणित कम्पाइलेसन**: हाम्रो ब्याक एन्डका प्रमाण CompCert (Leroy, CACM 2009) र Concurrent CompCert (Cuellar et al., Princeton TR 2020) का पेपर, तथा Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022) पछ्याउँछन्।
- **कम्पाइलर र रनटाइम**: हामी generics को तरिका Swift बाट, धेरै optimization LLVM बाट, कम्पाइलरको data-oriented डिजाइन Zig बाट, र allocator डिजाइन Mimalloc (Leijen et al., APLAS 2019) बाट लिन्छौँ।
- **Type theory**: AnTT ले higher inductive types (Cavallo et al., POPL 2019) सहित Cartesian cubical type theory (Angiuli et al., MSCS 2021) कार्यान्वयन गर्छ। यो cooltt, redtt, Agda र András Kovács को cctt तथा smalltt बाट लिन्छ, र यसका लाइब्रेरी Lean र Mathlib पछ्याउँछन्।
- **प्रोसेसर र मेमोरी मोडेलिङ**: हामी x86 प्रोसेसर वर्णन गर्ने मानक non-deterministic operational semantics कार्यान्वयन गर्छौँ। निर्देशन semantics Intel र AMD म्यानुअल र अवलोकन गरिएका प्रयोगात्मक डाटाको synthesis मा आधारित छ, Stratified Synthesis (Heule et al., PLDI 2016) जस्तै। हामी x86-TSO मेमोरी मोडेल (Sewell et al., CACM 2010) कार्यान्वयन गर्छौँ।

पूरा सूचीका लागि [Rattle को सम्बन्धित काम](../../rattle/RELATED_WORK.md), [AnTT का स्रोत](../../antt/docs/sources.md) र [notices](../../NOTICE) हेर्नुहोस्।

## धन्यवाद

Open Rattle लाई समर्थन गरेकोमा [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) र [Latchkey](https://latchkey.dev) लाई धन्यवाद।

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## लाइसेन्स

Copyright 2026 Anthropic PBC

कुनै फोल्डरको `NOTICE` वा लाइसेन्स फाइलले अन्यथा भनेको बाहेक कोड [Apache License 2.0](../../LICENSE) अन्तर्गत छ। [`NOTICE`](../../NOTICE) मा अरूको कामका notices सूचीबद्ध छन्।
