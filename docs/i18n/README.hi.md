# Open Rattle: ओपन सोर्स Rattle जिसमें आप योगदान दे सकते हैं

<!-- intro:start -->
Open Rattle, Rattle का ओपन सोर्स सामुदायिक फ़ोर्क है। Rattle, Rust जैसी प्रोग्रामिंग भाषा है जिसके प्रोग्रामों के साथ मशीन से जाँचे गए प्रमाण होते हैं।
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**प्रायोजक:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[प्रायोजक बनें →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**स्वागत है!** Open Rattle, Anthropic की Rust जैसी भाषा [Rattle](https://github.com/anthropics/rattle) का ओपन सोर्स सामुदायिक फ़ोर्क है, जिसके प्रोग्राम मशीन से जाँचे गए प्रमाणों के साथ आते हैं। मूल प्रोजेक्ट एक शोध पूर्वावलोकन है जो योगदान नहीं लेता। यहाँ हम लेते हैं: लोगों से, AI एजेंटों से, और एजेंटों के साथ काम करने वाले लोगों से। वेबसाइट: [openrattle.org](https://openrattle.org/)। बातचीत: [Discord](https://discord.gg/gbQxNXMdR2)। Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/)। पैकेज: [crates.openrattle.org](https://crates.openrattle.org/) पर सूची है; कोई भी [एक प्रकाशित कर सकता है](../../stack/cargo-rattle/GUIDE.md#publish-a-package)।

**फ़ंडिंग पक्की: Open Rattle अगले दो साल पूरी तरह टिकाऊ है।** हर पुल रिक्वेस्ट जाँची जाती है और 24 घंटे में उस पर फ़ैसला होता है।

**कोई सुरक्षा खामी, या पास हो जाने वाला झूठा प्रमाण मिला? [यहाँ निजी तौर पर रिपोर्ट करें](https://github.com/openrattleorg/rattle/security/advisories/new)।** कोई भी GitHub खाता भेज सकता है, पहले पूछने की ज़रूरत नहीं। इसे सिर्फ़ मेंटेनर देखते हैं। कृपया इसके लिए सार्वजनिक इश्यू न खोलें।

बेझिझक कोई भी इश्यू या पुल रिक्वेस्ट भेजें। हम ईमानदार गलती पर कभी किसी को बैन नहीं करते, सिर्फ़ जानबूझकर दुर्भावनापूर्ण कोड पर। आने वाला ज़्यादातर काम हम मर्ज करते हैं और तेज़ चलते हैं, इसलिए यहाँ योगदान जल्दी जुड़ते हैं। मेंटेनरों के अपने नोट्स (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` और `reviews/`) सार्वजनिक हैं, ताकि आपका AI उनसे सीख सके। Anthropic और OpenAI ऐसे कार्यक्रम चलाते हैं जो ओपन सोर्स योगदानकर्ताओं को मुफ़्त Claude और Codex प्लान देते हैं: यहाँ का काम आपके आवेदन को मज़बूत कर सकता है।

**पुल रिक्वेस्ट खोलने से पहले जाँच चलाएँ:** कमिट करें, `python3 tools/check.py` चलाएँ, जो बताए उसे ठीक करें, और वह जो लाइन छापे उसे PR विवरण में डालें: वह घोषित करती है कि आपकी जाँचें हरी हैं। उसके बिना, या लाल जवाब पर, CI शुरू नहीं होता, PR मर्ज नहीं हो सकती, और एक बॉट उसे आपको लौटा देता है। कमांड आपके बदलाव के हिसाब से जाँचें चुनती है और बताती है कि आपकी मशीन क्या नहीं चला सकी। ईमानदार गलती ठीक है, क्योंकि वह अंदर नहीं जा सकती: CI हर पुल रिक्वेस्ट को दोबारा जाँचता है, और हर जाँच पास होने तक कुछ मर्ज नहीं होता। कोई विफल हो तो आप या आपका AI ठीक करके फिर पुश करें; मेंटेनर आपके लिए ठीक नहीं करते। कोर को छूने वाली पुल रिक्वेस्ट पर कोर मेंटेनर CI शुरू करता है और समीक्षा करता है।

> [!NOTE]
> Open Rattle, Anthropic से संबद्ध या उसके द्वारा समर्थित नहीं है। "Rattle" Anthropic के मूल प्रोजेक्ट का नाम है। यह फ़ोर्क इसके योगदानकर्ता चलाते हैं, और मूल फ़ाइलों में हमारे बदलाव Git इतिहास में हैं।

## यहाँ से शुरू करें

| आप कौन हैं | कहाँ से शुरू करें |
|---|---|
| Rattle में नए | [गाइड](../../rattle/docs/GUIDE.md), फिर [AnTT प्राइमर](../../antt/docs/primer.md) |
| कुछ करने को ढूँढ रहे | क्रम के लिए [ROADMAP.yaml](../../ROADMAP.yaml) और दोहराव से बचने के लिए [खुली पुल रिक्वेस्ट](https://github.com/openrattleorg/rattle/pulls) देखें |
| योगदान को तैयार | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): बदलाव अंदर कैसे आता है |
| बड़े लक्ष्य की तलाश | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, वेब, RISC-V, ARM64, GPU |
| फ़ैसले कैसे होते हैं | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) और [MAINTAINERS](../../MAINTAINERS) |
| AI एजेंट (या उसे चलाने वाले) | [AGENTS.md](../../AGENTS.md) और [skills](../../skills), फिर CONTRIBUTING.yaml |
| मूल प्रोजेक्ट पर PR वाले | उसे यहाँ खोलें। हम खुशी से समीक्षा करेंगे |
| सुरक्षा खामी पाने वाले | [निजी तौर पर रिपोर्ट करें](https://github.com/openrattleorg/rattle/security/advisories/new), पहले पूछने की ज़रूरत नहीं |
| सवाल या विचार वाले | [इश्यू खोलें](https://github.com/openrattleorg/rattle/issues/new) |

### रिपॉज़िटरी का नक्शा

- **कोड:** [`rattle/`](../../rattle/README.md) में भाषा, कंपाइलर और मानक लाइब्रेरी है; [`antt/`](../../antt/README.md) प्रूफ़ चेकर है; [`stack/`](../../stack/README.md) वेब एप्लिकेशन स्टैक है। इसकी crate सूची बताती है कि हर crate क्या करता है और किस पर निर्भर है।
- **दस्तावेज़:** [भाषा गाइड](../../rattle/docs/GUIDE.md) `rattle/docs/` में है। मूल [`docs/`](../../docs/templates/project-yaml/README.md) में प्रोजेक्ट के YAML टेम्पलेट हैं; [`stack/docs/`](../../stack/docs/README.md) API पेज बनाने वाला टूल है।
- **स्थिति:** अभी क्या चलता है, इसके लिए [crate सूची](../../stack/README.md) या [प्लेटफ़ॉर्म समर्थन](../../README.md#platform-support) से शुरू करें। [PLAN](../../PLAN.yaml) में मौजूदा लक्ष्य, [TODO](../../TODO.yaml) में खुले काम, और [ROADMAP](../../ROADMAP.yaml) में लंबी अवधि के प्लेटफ़ॉर्म लक्ष्य हैं।

## दस मिनट में आज़माएँ

प्रूफ़ चेकर AnTT, Linux और Apple silicon Mac पर Cargo से बनता है। आपको Git और [rustup](https://rustup.rs) चाहिए; पहला `cargo` रन तय की हुई toolchain इंस्टॉल करता है।

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

आखिरी कमांड AnTT की मानक लाइब्रेरी जाँचती है। उसकी आखिरी पंक्ति बताए कि कितनी घोषणाएँ स्वीकार हुईं, और `0 not`। अब आप `antt/lib` का कोई प्रमाण बदलकर फिर जाँच सकते हैं। [macOS पर AnTT बनाना](../../antt/docs/building-on-macos.md) में विवरण है, और [प्राइमर](../../antt/docs/primer.md) भाषा सिखाता है। Rattle कंपाइलर का बिल्ड लंबा है, x86-64 Linux पर: देखें [सोर्स से बनाना](../../rattle/README.md#building-from-source)।

## आपकी पहली पुल रिक्वेस्ट

| चरण | क्या करें |
|---|---|
| 1. कोई एक छोटी चीज़ चुनें | टाइपो, दस्तावेज़ का कोई अस्पष्ट कदम, या [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. फ़ोर्क और ब्रांच | GitHub पर इस रिपॉज़िटरी को फ़ोर्क करें और बदलाव के नाम की ब्रांच बनाएँ |
| 3. बदलाव करें | एक विषय। कमिट करें, `python3 tools/check.py` चलाएँ और जो बताए ठीक करें (ज़रूरी) |
| 4. पुल रिक्वेस्ट खोलें | `main` में। कमांड की छापी पंक्ति टेम्पलेट में डालें, और बताएँ किस AI मॉडल ने मदद की, अगर की |
| 5. जवाब पढ़ें | जाँच और समीक्षा लौटती है। जो मिले उसे ठीक कर फिर पुश करें; सब पास होने पर मर्ज होता है |

## Open Rattle की तुलना

Rattle के सभी फ़ोर्क, उनके अपने कमिट के क्रम में। [`tools/site-stats`](../../tools/site-stats) का आँकड़ा-कार्य हर कुछ मिनट में दोबारा गिनकर यह तालिका बनाता है; पाठ रूप के लिए क्लिक करें।

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## मूल Rattle में हमने क्या जोड़ा

Open Rattle [Anthropic के Rattle](https://github.com/anthropics/rattle) से शुरू होता है और उसकी हर चीज़ बनाए रखता है। यह तालिका दोनों की पूरी सुविधाएँ गिनती है; यह [openrattle.org](https://openrattle.org/#original) पर भी है।

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

हमारी अपनी सुविधा सूची पर गिना गया, योजना में हो या नहीं। हमने जो जोड़ा उसका ज़्यादातर हिस्सा टेस्ट किया गया है, अभी प्रमाणित नहीं।

<!-- original:end -->

## प्लेटफ़ॉर्म समर्थन

Rattle का कितना हिस्सा बन चुका है, गिनकर: 25/150 का मतलब 150 में से 25 पूरे, और पूरी गिनती हरी होती है। हर सुविधा की अपनी पंक्ति और चेकपॉइंट हैं: UI तालिका हर प्लेटफ़ॉर्म पर हर क्लिक, कुंजी और मेनू दिखाती है, और नीचे की सूचियाँ हर पूरी सुविधा के पीछे का टेस्ट बताती हैं; [ROADMAP.yaml](../../ROADMAP.yaml) प्रमाण स्तर A1 से A3 समझाता है। यही तालिकाएँ [openrattle.org](https://openrattle.org/#support) पर हैं। दोनों `main` की [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) से बनती हैं और अपने-आप साथ चलती हैं: कोई सुविधा उसे पूरा करने वाली पुल रिक्वेस्ट के आने के कुछ मिनट बाद हरी हो जाती है।

<!-- support:start -->

🟢 पूरा: हर चेकपॉइंट हो गया · 🟡 काम जारी: 25/150 यानी 150 में से 25 पूरे · 🔴 योजना में नहीं · ⚪ लागू नहीं

**ऑपरेटिंग सिस्टम और प्रोसेसर**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**फ्रंट एंड और UI: हर प्लेटफ़ॉर्म पर हर सुविधा**

**कितना काम करता है, गिनकर**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**माउस, ट्रैकपैड और पेन**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad और Android फ़ोन व टैबलेट कंप्यूटर की तरह माउस या ट्रैकपैड लेते हैं; iPhone सिर्फ़ AssistiveTouch सेटिंग से पॉइंटर दिखाता है। स्रोत: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens)।

**टच स्क्रीन**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS यहाँ इसलिए है कि टच डिस्प्ले वाले Mac नवंबर 2026 में बिकने लगे; दूसरे Mac पर इन पंक्तियों के लिए Sidecar से जुड़ा iPad चाहिए। स्रोत: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos)।

**कीबोर्ड, टेक्स्ट और क्लिपबोर्ड**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

ऐप के अंदर के शॉर्टकट हार्डवेयर कीबोर्ड वाले iPhone, iPad और Android पर भी चलते हैं। ग्लोबल शॉर्टकट, जो दूसरा ऐप सामने होने पर भी चलें, डेस्कटॉप सिस्टम के लिए हैं: iOS में इनकी कोई कॉल नहीं मिली, और Android पर सिर्फ़ accessibility service दूसरे ऐप की कुंजियाँ देखती है। स्रोत: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html)।

**फ़ॉर्म फ़ील्ड**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**स्क्रॉलिंग और लेआउट**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**मेनू, डायलॉग और पॉप-अप**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**तैयार कंपोनेंट**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**रूप, मीडिया और एनिमेशन**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**एक्सेसिबिलिटी और भाषाएँ**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**कंपोनेंट**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**सिग्नल और स्टेट**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Async काम और टाइमर**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**पेज और रूटिंग**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**वेब पेज**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**सर्वर फ़ंक्शन**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**कंप्यूटर या फ़ोन पर ऐप**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad और Android भी एक ऐप की कई विंडो खोलते हैं, और iPadOS 26 में ऐप के लिए मेनू बार है। कंपन में वेब का Vibration API (हर ब्राउज़र में नहीं), Mac ट्रैकपैड और इसे रखने वाले Windows डिवाइस शामिल हैं। स्रोत: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics)।

**डेवलपर टूल**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**इन्फ्रा: चलाना और तैनात करना**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**इन्फ्रा: स्टोरेज, डेटाबेस, क्यू और AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**इन्फ्रा: सिर्फ़ एक प्रदाता के पास**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**साइन इन, खाते और क्लाउड सेव**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a का मतलब प्रदाता के अपने दस्तावेज़ में ऐसी सेवा नहीं दिखती। GitHub, Amazon और X उपयोगकर्ता का ID token नहीं देते, इसलिए Rattle उनके API से पूछेगी कि किसने साइन इन किया। Amazon और LinkedIn प्रोग्राम से पहुँच रद्द करने का तरीका दर्ज नहीं करते। काम #70 में ट्रैक होता है। स्रोत: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud)।

**चिप, Python और PyTorch: कंपाइल और रन**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

छोटे शब्द निर्माता के अपने उस टूल का नाम हैं जिसे Rattle इस्तेमाल करेगी। Python और PyTorch चिप नहीं हैं: उनके कॉलम बताते हैं कि वही चीज़ उनमें लिखे कोड तक कैसे पहुँचती है। RISC-V एक प्रोसेसर है, इसलिए प्रोग्राम उस पर सीधे चलते हैं और कुछ कॉपी नहीं होता। काम GPU के लिए #22, TPU, Trainium और Inferentia के लिए #24, RISC-V के लिए #14 और Python व PyTorch के लिए #26 में ट्रैक होता है। स्रोत: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html)।

**चिप, Python और PyTorch: गणित, मॉडल और कई चिप**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium और Inferentia अपने निर्देश सेट प्रकाशित नहीं करते, इसलिए Rattle StableHLO और उनके कंपाइलरों से उन तक पहुँचती है। स्रोत: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu)।

**चिप, Python और PyTorch: टूल, टेस्ट और प्रमाण**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

निर्माता के कंपाइलर, ड्राइवर और चिप पर भरोसा किया जाता है, वे प्रमाणित नहीं हैं।

**पूरे स्टैक में**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**भाषा: हर सुविधा**

**पूरा**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**काम जारी**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**योजना में नहीं**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**मानक लाइब्रेरी: हर सुविधा**

**पूरा**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**काम जारी**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**कंपाइलर: हर सुविधा**

**पूरा**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**काम जारी**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**योजना में नहीं**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**प्रमाण: हर सुविधा**

**पूरा**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**काम जारी**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**टूल: हर सुविधा**

**पूरा**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**काम जारी**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**बैकएंड और सर्वर: हर सुविधा**

**पूरा**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**काम जारी**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**क्लाउड और इन्फ्रास्ट्रक्चर: हर सुविधा**

**पूरा**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**काम जारी**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, एक्सेलेरेटर और Python: हर सुविधा**

**पूरा**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**काम जारी**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## मदद के अच्छे क्षेत्र

| क्षेत्र | उदाहरण | Rattle बिल्ड चाहिए? |
|---|---|---|
| दस्तावेज़ | टाइपो, अस्पष्ट कदम, गाइड में और उदाहरण | नहीं |
| AnTT टूल | `antt-lsp`, फ़ॉर्मेटर, त्रुटि संदेश | नहीं, AnTT Cargo से बनता है |
| Mac | AnTT Apple silicon पर बनता और कैश करता है: [कैसे](../../antt/docs/building-on-macos.md) | नहीं |
| प्रमाण और उदाहरण | [उदाहरणों](../../rattle/examples) में नए सत्यापित प्रोग्राम | हाँ |
| कंपाइलर और लाइब्रेरी | डायग्नोस्टिक्स, अनुबंध वाले लाइब्रेरी फ़ंक्शन | हाँ |
| शोध | नीचे के [खुले सवाल](../../README.md#open-questions) | पहले इश्यू खोलें |

Mac पर [AnTT](../../antt/docs/building-on-macos.md) से शुरू करें: यह लगभग दस मिनट में बनता है। पूरा Rattle कंपाइलर x86-64 Linux पर बनता है और घंटे लेता है; Mac पर x86-64 Linux VM काम करती है। लक्ष्य Linux, macOS, Windows, iOS, Android, वेब, ARM64, RISC-V और GPU है। [रोडमैप](../../ROADMAP.yaml) में हर एक का ट्रैकिंग इश्यू है।

## हम कैसे काम करते हैं

- हर योगदान का स्वागत है, चाहे किसी ने या किसी चीज़ ने लिखा हो। बताएँ अगर LLM ने मदद की। PR टेम्पलेट पूछता है।
- अपनी PR की ज़िम्मेदारी आपकी है। उसे समझाने को तैयार रहें।
- प्रमाण AnTT जाँचता है, इसलिए पास होने वाला प्रमाण मान्य है, चाहे जैसे लिखा गया हो।
- [भरोसेमंद आधार](../../CONTRIBUTING.yaml) के बदलावों की इंसान सावधानी से समीक्षा करता है, क्योंकि वहाँ का एक बग झूठे प्रमाण पास करा सकता है।
- दयालु रहें। यहाँ बहुत लोग औपचारिक सत्यापन में नए हैं। हमारे [सामुदायिक नियम](../../.github/CODE_OF_CONDUCT.md) बताते हैं कि हमें क्या देखना पसंद है, क्या छोड़ें और गड़बड़ी होने पर हमें कैसे बताएँ।

---

*इस README का बाकी हिस्सा मूल प्रोजेक्ट से है और Rattle को वैसा बताता है जैसा Anthropic ने जारी किया।*

> [!WARNING]
> Rattle का सुरक्षा ऑडिट नहीं हुआ है, इसलिए इसे अविश्वसनीय या दुर्भावनापूर्ण कोड की तैनाती या सत्यापन में इस्तेमाल न करें।

Rattle, Rust जैसी डिपेंडेंट टाइप वाली भाषा है, जिसके लक्ष्य ये हैं:

- **शुद्धता**: Rattle सामान्य प्रोग्रामों का शुरू से अंत तक सत्यापन संभव करती है, लक्ष्य प्रोसेसर पर चलते निष्पादन-योग्य के बाइट्स तक। इसमें मेमोरी सुरक्षा स्वाभाविक रूप से है, यह बड़े सिस्टम के कार्यात्मक शुद्धता प्रमाणों तक जाती है, और अपने परिवेश की मान्यताएँ साफ़ बताती है।
- **तेज़ कंपाइल**: Rattle का लक्ष्य Rust से 10 गुना तेज़ डीबग बिल्ड और तेज़ इन्क्रीमेंटल बिल्ड है, इन्क्रीमेंटल मोड में बदलाव से बाइनरी तक 100ms से कम।
- **तेज़ बाइनरी**: Rattle, Rust जितनी अभिव्यक्तिशील है और OS कर्नेल व ड्राइवर से लेकर भाषा रनटाइम और वितरित सिस्टम तक निम्न-स्तरीय प्रोग्रामिंग के योग्य है। इसका पूरी तरह सत्यापित, स्वयं-होस्टेड O3 बैकएंड LLVM O3 की टक्कर का है।

हमने Rattle इसलिए बनाई कि मज़बूत शुद्धता गारंटी और अपेक्षाकृत छोटे भरोसेमंद कोडबेस वाले उच्च-प्रदर्शन सामान्य प्रोग्राम बन सकें। इसका डिज़ाइन बड़े कोडबेस और बढ़ती मॉडल बुद्धिमत्ता के साथ बढ़ने के लिए है, जहाँ बेहतर मॉडल लगातार जटिल होते कार्यान्वयनों के प्रमाण यंत्रवत बनाने में मदद करें। हम मानते हैं कि जब ज़्यादातर कोड LLM लिखें, तब सही और सुरक्षित सॉफ़्टवेयर के लिए औपचारिक सत्यापन अहम तकनीक है।

इस रिपॉज़िटरी में कई प्रमुख हिस्से हैं:

| फ़ोल्डर | सामग्री |
|---|---|
| [`rattle/`](../../rattle/README.md) | Rattle भाषा: कंपाइलर, प्रोग्राम लॉजिक, मानक लाइब्रेरी और उदाहरण |
| [`antt/`](../../antt/README.md) | AnTT, डिपेंडेंट टाइप थ्योरी और प्रूफ़ असिस्टेंट जिसमें अनुबंध और प्रमाण लिखे जाते हैं |
| [`x86-model/`](../../x86-model/README.md) | x86 प्रोसेसर और Linux प्रोसेस का औपचारिक मॉडल, Lean और AnTT दोनों में |

## परिचय

Rattle फ़ंक्शन पर `requires` और `ensures` अनुबंध लिखे जाते हैं, जो AnTT में होते हैं। जैसे, [एक `Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) के इस accessor में सीमा जाँच नहीं है, क्योंकि हर बुलाने वाला साबित करता है कि इंडेक्स सीमा में है।

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle के MIR (कंपाइलर का मध्यवर्ती रूप) का पूरी तरह परिभाषित औपचारिक अर्थ है, और फ़ंक्शन के अनुबंध उसके MIR पर प्रमाण दायित्व बन जाते हैं। फिर कंपाइलर सत्यापित बैकएंड से MIR को x86 Linux निष्पादन-योग्य में बदलता है, और हर बैकएंड को साबित करना होता है कि वह मूल प्रोग्राम का अर्थ बनाए रखता है। सतही भाषा का अर्थ अभी परिभाषित नहीं है, इसलिए Rattle सोर्स से MIR तक फ्रंट एंड के कंपाइल पर भरोसा किया जाता है।

कंपाइलर खुद [सीधे AnTT से bootstrap होता है](../../rattle/README.md#bootstrapping)। विवरण के लिए [खतरा मॉडल](../../rattle/docs/THREAT_MODEL.md) देखें।

## डेमो

### Rattle

- [एक सत्यापित कंपाइलर](../../rattle/examples/exprc/README.md), छोटी expression भाषा से x86 निष्पादन-योग्य तक। इसका विनिर्देश बस एक interpreter है, और प्रमेय एक पंक्ति का: जब Linux इसके निकाले बाइट्स लोड करके चलाता है, वे वही छापते हैं जो interpreter लौटाता है।
- [एक सत्यापित zlib](../../rattle/examples/zlib/README.md) जो पूरी फ़ाइलें libdeflate से लगभग 1.5 गुना तेज़ खोलता है, जो हमारे प्रारंभिक बेंचमार्क में सबसे तेज़ असत्यापित लाइब्रेरी है। तीन कार्यान्वयन एक ही 500 पंक्ति का विनिर्देश पूरा करते हैं, और inline AVX-512 assembly भी प्रमाणित है।
- [एक सत्यापित ray tracer](../../rattle/examples/ray_tracer/README.md), वास्तविक संख्याओं पर भौतिकी से लेकर floating point, SIMD और threads तक प्रमाणित। इसका विनिर्देश rendering equation पर अभिसरित होना सिद्ध है, और लाखों आकृतियों पर यह उद्योग के ray tracers की टक्कर का है (प्रारंभिक)।

### AnTT

- [Lean की लगभग पूरी Mathlib](../../antt/mathlib/README.md), AnTT लाइब्रेरी के रूप में: 230,000 से ज़्यादा प्रमेय, अनूदित और जाँचे हुए।
- [Generalized Riemann Hypothesis का एक मौजूदा Lean प्रमाण](../../antt/mathlib/README.md), जो Claude के साथ Levent Alpöge के प्रमाण पर आधारित है, 1.4 GB AnTT प्रमाण पदों में अनूदित और जाँचा गया। आपके Rattle प्रोग्राम जाँचने वाला वही चेकर शोध गणित तक पहुँचता है। ध्यान दें कि इस प्रमाण की सहकर्मी समीक्षा अभी नहीं हुई।

### औपचारिक x86 प्रोसेसर मॉडल

- [मॉडल पर Linux बूट होता है](../../x86-model/x86-examples/README.md), reset से चार प्रोसेसर पर shell तक। यह वर्चुअल मशीन के अंदर दूसरा Linux भी बूट कर सकता है। मॉडल चलाया जा सकता है (Lean में) और असली कर्नेल चलाने लायक पूरा है।
- [पूरे user-space एप्लिकेशन](../../x86-model/x86-examples/README.md) जैसे GCC, Python, JIT वाला Java, nginx और Doom चलते हैं। Lean भी मॉडल पर चलता है, जहाँ वह मॉडल पर चलते हुए मॉडल के बारे में प्रमाण जाँचता है।
- [Lean में एक छोटी expression भाषा का सत्यापित कंपाइलर](../../x86-model/x86-demo/README.md), Rattle वाले का जोड़ीदार, दिखाता है कि मॉडल पर प्रोग्राम कैसे प्रमाणित करें।

## शुरुआत करें

- Rattle प्रोग्राम लिखने के लिए [कंपाइलर बनाएँ](../../rattle/README.md#building-from-source) और [गाइड](../../rattle/docs/GUIDE.md) पढ़ें।
- AnTT सीखने के लिए [प्राइमर](../../antt/docs/primer.md) पढ़ें।
- AI मॉडल के साथ काम के लिए उसे [skills](../../skills) दें। वे Agent Skills प्रारूप में हैं, इसलिए आप उन्हें अपने टूल के skills फ़ोल्डर में कॉपी कर सकते हैं।
- x86 प्रोसेसर मॉडल पर बाइनरी चलाने के लिए [बिल्ड निर्देश](../../x86-model/README.md#building) मानें और [डेमो एप्लिकेशन](../../x86-model/x86-examples/README.md) देखें।

## सुरक्षा संबंधी बातें

[खतरा मॉडल](../../rattle/docs/THREAT_MODEL.md) भरोसेमंद आधार गिनाता है और ज्ञात खामियाँ बताता है। [AnTT का README](../../antt/README.md#trusted-base) प्रूफ़ चेकर के भरोसेमंद आधार का वर्णन करता है।

- AnTT और Rattle दोनों में ज्ञात खामियाँ हैं, और भी हो सकती हैं। कृपया किसी को भी प्रोडक्शन में इस्तेमाल न करें।
- Rattle toolchain का bootstrap AnTT पर निर्भर है, जो अभी सत्यापित नहीं है और खुद Rust toolchain इस्तेमाल करता है। Rattle के कंपाइलर के प्रमेय `rattle` निष्पादन-योग्य पर पूरी तरह लागू नहीं होते, क्योंकि वह AnTT और musl को स्थिर रूप से जोड़ता है।
- हमारे प्रमाण x86 और Linux के एक मॉडल पर खत्म होते हैं, जिसका असली से मेल जाँचा गया है, प्रमाणित नहीं। वह अपने परिवेश के बारे में मान्यताएँ रखता है, और चलते समय उन्हें कुछ नहीं जाँचता। जैसे, वह मानता है कि प्रोसेसर और कर्नेल में बग नहीं, कोई debugger नहीं जुड़ा, और कोई (खुद प्रोग्राम भी) `/proc` से उसकी मेमोरी में नहीं लिखता। देखें [खतरा मॉडल का सार](../../rattle/docs/THREAT_MODEL.md#the-machine) और [Linux](../../x86-model/x86-user/docs/CLAIM.md) व [प्रोसेसर](../../x86-model/x86/docs/CLAIM.md) की मान्यताओं की पूरी सूची।
- जाँच दुश्मन बिल्ड फ़ाइलों या जाली कैश से बचाव नहीं करती। AnTT या Bazel का कैश उन लोगों या कामों से साझा न करें जिन पर आपको भरोसा नहीं।
- बिना प्रमाण के बने प्रोग्राम के लिए Rattle कोई गारंटी नहीं देती।
- `tools` और `tests` फ़ोल्डर की स्क्रिप्ट सिर्फ़ भरोसेमंद इनपुट के लिए हैं।

## खुले सवाल

- **Effects**: अनुबंध बता सकते हैं कि फ़ंक्शन कौन-सी system call करता है और क्या वह panic कर सकता या समाप्त होने में विफल हो सकता है, पर हर कथन का अपना तंत्र है। क्या सतही भाषा में इन्हें एक effect system से जोड़ा जा सकता है?
- **अनुबंधों की पठनीयता**: AnTT न जानने वाले पाठकों के लिए अनुबंध पठनीय कैसे बनें? और औपचारिक तरीके अपनाने के लिए "सफलता का गड्ढा" कैसे बनाएँ?
- **stack और heap overflow के साथ abort-मुक्ति साबित करना**: Rattle का अर्थ-विज्ञान इन overflow को मॉडल करता है पर उन्हें नकारने का तरीका अभी नहीं है। अनुबंधों में संसाधन सीमाएँ कैसी दिखें और optimizing बैकएंड तक कैसे पहुँचें?
- **liveness और constant time साबित करना**: हम समाप्ति साबित कर सकते हैं पर liveness या timing और side channel से जुड़े सुरक्षा गुण नहीं।
- **FFI साबित करना**: C की call अपने घोषित अनुबंध को axiom मानती है, और बनी निष्पादन-योग्य पर कोई प्रमेय लागू नहीं होता। क्या भाषाओं के पार प्रमेय जोड़ने का आसान तरीका है?
- **कर्नेल विकास के लिए Rattle**: उच्च भरोसे वाले कर्नेल के लिए Rattle आदर्श है, पर इसे freestanding लक्ष्य, हार्डवेयर का मॉडल और calling convention से अलग assembly stubs चाहिए।
- **और लक्ष्य**: कई आर्किटेक्चर और ऑपरेटिंग सिस्टम पर लाइब्रेरी crate कैसे प्रमाणित हों? अभी हम सिर्फ़ बिना glibc वाला x86-64 Linux समर्थित करते हैं।
- **सत्यापन का विस्तार**: Rattle अभी एक userspace Linux प्रोसेस सत्यापित करती है। बड़े वितरित सिस्टम के प्रमेयों तक कैसे पहुँचें?
- **क्रमिक अपनाना**: मौजूदा Rust crate ग्राफ़ में और JavaScript, JVM, .NET जैसे इकोसिस्टम से Rattle को धीरे-धीरे अपनाना आसान कैसे बने?
- **Toolchain और पैकेज प्रबंधन**: Rattle अभी Bazel से चलने वाला monorepo जैसा ढाँचा मानती है और कोई पैकेज registry नहीं देती।

## आभार

Rattle प्रोग्रामिंग भाषा समुदाय के दशकों के काम पर बनी है। हम सबसे ज़्यादा इनके ऋणी हैं:

- **Rust**: Rattle का सिंटैक्स, टाइप सिस्टम, MIR और मानक लाइब्रेरी Rust का अनुसरण करते हैं, और हमारा borrow checker Polonius का। pinning का हमारा डिज़ाइन withoutboats के लेखों से है, ख़ासकर Pinned Places (withoutboats, 2024)।
- **RustBelt और उसके उत्तराधिकारी**: हमारा प्रोग्राम लॉजिक Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) और उसके अगले काम (Gäher et al., OOPSLA 2026), और Nola (Matsushita et al., PLDI 2025) पर आधारित है।
- **अर्थ-विज्ञान**: MIR का अर्थ-विज्ञान MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) और VIP (Lepigre et al., POPL 2022) से प्रेरित है।
- **समाप्ति और deadlock से मुक्ति**: हम Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) और Ghost Signals (Reinhard et al., CAV 2021) का अनुसरण करते हैं।
- **सत्यापित कंपाइलेशन**: हमारे बैकएंड के प्रमाण CompCert (Leroy, CACM 2009) और Concurrent CompCert (Cuellar et al., Princeton TR 2020) के लेखों, और Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022) का अनुसरण करते हैं।
- **कंपाइलर और रनटाइम**: generics का तरीका हमने Swift से, कई optimizations LLVM से, कंपाइलर का data-oriented डिज़ाइन Zig से और allocator का डिज़ाइन Mimalloc (Leijen et al., APLAS 2019) से लिया।
- **टाइप थ्योरी**: AnTT, higher inductive types (Cavallo et al., POPL 2019) वाली Cartesian cubical type theory (Angiuli et al., MSCS 2021) लागू करता है। यह cooltt, redtt, Agda और András Kovács के cctt व smalltt से प्रेरित है, और इसकी लाइब्रेरी Lean और Mathlib का अनुसरण करती हैं।
- **प्रोसेसर और मेमोरी मॉडलिंग**: हम x86 प्रोसेसर का वर्णन करने वाला मानक nondeterministic operational semantics लागू करते हैं। निर्देशों का अर्थ Intel और AMD मैनुअल और प्रयोगों से देखे डेटा के संश्लेषण पर आधारित है, Stratified Synthesis (Heule et al., PLDI 2016) जैसा। हम x86-TSO मेमोरी मॉडल (Sewell et al., CACM 2010) लागू करते हैं।

पूरी सूची के लिए [Rattle का संबंधित काम](../../rattle/RELATED_WORK.md), [AnTT के स्रोत](../../antt/docs/sources.md) और [notices](../../NOTICE) देखें।

## धन्यवाद

Open Rattle का साथ देने के लिए [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) और [Latchkey](https://latchkey.dev) का धन्यवाद।

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## लाइसेंस

Copyright 2026 Anthropic PBC

कोड [Apache License 2.0](../../LICENSE) के तहत है, सिवाय जहाँ किसी फ़ोल्डर की `NOTICE` या लाइसेंस फ़ाइल कुछ और कहे। [`NOTICE`](../../NOTICE) दूसरों के काम के notices सूचीबद्ध करता है।
