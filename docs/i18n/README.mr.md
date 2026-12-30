# Open Rattle: ज्यात तुम्ही योगदान देऊ शकता असे ओपन सोर्स Rattle

<!-- intro:start -->
Open Rattle हा Rattle चा ओपन सोर्स कम्युनिटी फोर्क आहे; Rust सारख्या या प्रोग्रामिंग भाषेतील प्रोग्राम यंत्राने तपासलेले पुरावे सोबत बाळगतात.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**प्रायोजक:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[प्रायोजक व्हा →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**स्वागत!** Open Rattle हा [Rattle](https://github.com/anthropics/rattle) चा ओपन सोर्स कम्युनिटी फोर्क आहे; Anthropic च्या या Rust सारख्या भाषेतील प्रोग्राम यंत्राने तपासलेल्या पुराव्यांसह येतात. मूळ प्रकल्प योगदान न स्वीकारणारे संशोधन पूर्वावलोकन आहे. आम्ही स्वीकारतो: माणसे, AI एजंट आणि एजंटसोबत काम करणारे. वेबसाइट: [openrattle.org](https://openrattle.org/). गप्पा: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). पॅकेजेस: [crates.openrattle.org](https://crates.openrattle.org/) त्यांची यादी देते; कोणीही [आपले प्रकाशित करू शकते](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**निधी सुरक्षित: पुढील दोन वर्षे Open Rattle पूर्णपणे शाश्वत आहे.** प्रत्येक pull request 24 तासांत तपासून निकाल दिला जातो.

**सुरक्षेतील दोष किंवा उत्तीर्ण होणारा खोटा पुरावा सापडला? [इथे खाजगीरित्या कळवा](https://github.com/openrattleorg/rattle/security/advisories/new).** कोणतेही GitHub खाते अहवाल पाठवू शकते; आधी आम्हाला विचारण्याची गरज नाही. फक्त मेंटेनरनाच दिसते. त्यासाठी सार्वजनिक issue उघडू नका.

कोणतीही issue किंवा pull request निःसंकोच पाठवा. प्रामाणिक चुकीसाठी कोणावरही बंदी नाही, फक्त जाणूनबुजून दुर्भावनापूर्ण कोडसाठी. येणाऱ्यांपैकी बहुतेक विलीन करून आम्ही वेगाने पुढे जातो, त्यामुळे इथे योगदान पटकन साचते. मेंटेनर नोंदी (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml`, `reviews/`) सार्वजनिक आहेत, त्यामुळे तुमचे AI त्यातून शिकू शकते. Anthropic आणि OpenAI ओपन सोर्स योगदानकर्त्यांना मोफत Claude व Codex प्लॅन देणारे कार्यक्रम चालवतात: इथले तुमचे काम तुमच्या अर्जाला आधार देऊ शकते.

**pull request उघडण्यापूर्वी तपासण्या चालवा:** commit करा, `python3 tools/check.py` चालवा, त्याने दाखवलेले दुरुस्त करा आणि तो छापतो ती ओळ PR च्या वर्णनात पेस्ट करा: ती तुमच्या तपासण्या हिरव्या असल्याचे जाहीर करते. तिच्याशिवाय, किंवा लाल निकाल असताना, CI चालत नाही, PR विलीन होत नाही आणि bot ती परत पाठवतो. तुम्ही बदललेल्या भागानुसार कमांड तपासण्या निवडते आणि तुमचा संगणक जे चालवू शकत नाही ते छापते. प्रामाणिक चुका चालतात आणि त्या पुढे सरकू शकत नाहीत: CI प्रत्येक pull request पुन्हा तपासते आणि प्रत्येक तपासणी उत्तीर्ण होईपर्यंत काहीही विलीन होत नाही. एखादी अपयशी झाली तर तुम्ही किंवा तुमचे AI ती दुरुस्त करून पुन्हा पाठवा; मेंटेनर तुमच्यासाठी दुरुस्त करत नाहीत. गाभ्याला हात लावणाऱ्या pull request वर मुख्य मेंटेनर CI चालवून तपासतात.

> [!NOTE]
> Open Rattle चा Anthropic शी संबंध नाही आणि त्यांची मान्यता नाही. “Rattle” हे Anthropic च्या मूळ प्रकल्पाचे नाव आहे. हा फोर्क त्याचे योगदानकर्ते सांभाळतात; मूळ फाइल्समधील आमचे बदल Git इतिहासात नोंदलेले आहेत.

## इथून सुरू करा

| तुम्ही | इथून सुरू करा |
|---|---|
| Rattle मध्ये नवीन | [मार्गदर्शिका](../../rattle/docs/GUIDE.md), मग [AnTT ट्युटोरियल](../../antt/docs/primer.md) |
| काहीतरी काम शोधताय | क्रमासाठी [ROADMAP.yaml](../../ROADMAP.yaml), दुबार काम टाळण्यासाठी [उघड्या pull request](https://github.com/openrattleorg/rattle/pulls) |
| योगदानासाठी तयार | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): बदल कसा पोहोचतो |
| मोठे लक्ष्य शोधताय | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, वेब, RISC-V, ARM64, GPU |
| निर्णय कसे घेतले जातात | [GOVERNANCE.yaml](../../GOVERNANCE.yaml), [MAINTAINERS](../../MAINTAINERS) |
| AI एजंट (किंवा तो चालवणारे) | [AGENTS.md](../../AGENTS.md), [skills](../../skills), मग CONTRIBUTING.yaml |
| मूळ प्रकल्पावर PR असलेले | ती इथे उघडा. आम्ही आनंदाने तपासू |
| सुरक्षेतील दोष सापडला | [खाजगीरित्या कळवा](https://github.com/openrattleorg/rattle/security/advisories/new), आधी विचारायची गरज नाही |
| प्रश्न किंवा कल्पना आहे | [issue उघडा](https://github.com/openrattleorg/rattle/issues/new) |

### रिपॉझिटरीचा नकाशा

- **कोड:** [`rattle/`](../../rattle/README.md) मध्ये भाषा, कंपायलर आणि स्टँडर्ड लायब्ररी; [`antt/`](../../antt/README.md) प्रूफ चेकर; [`stack/`](../../stack/README.md) वेब ॲप्लिकेशन स्टॅक. त्याची crates अनुक्रमणिका प्रत्येक काय करते आणि कशावर अवलंबून आहे ते दाखवते.
- **दस्तऐवज:** [भाषा मार्गदर्शिका](../../rattle/docs/GUIDE.md) `rattle/docs/` मध्ये आहेत. मुळातील [`docs/`](../../docs/templates/project-yaml/README.md) मध्ये प्रकल्पाचे YAML टेम्पलेट आहेत; [`stack/docs/`](../../stack/docs/README.md) हे API पाने बनवणारे साधन.
- **स्थिती:** सध्या काय चालते ते पाहण्यासाठी [crates अनुक्रमणिका](../../stack/README.md) किंवा [प्लॅटफॉर्म समर्थन](../../README.md#platform-support) पासून सुरू करा. [PLAN](../../PLAN.yaml) सध्याची ध्येये, [TODO](../../TODO.yaml) ठोस उघडी कामे आणि [ROADMAP](../../ROADMAP.yaml) दीर्घकालीन प्लॅटफॉर्म लक्ष्ये देतो.

## दहा मिनिटांत वापरून पाहा

प्रूफ चेकर AnTT, Linux आणि Apple silicon Mac वर Cargo ने बिल्ड होतो. Git आणि [rustup](https://rustup.rs) लागतात; पहिला `cargo` रन ठरवलेली टूलचेन इन्स्टॉल करतो.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

शेवटची कमांड AnTT स्टँडर्ड लायब्ररी तपासते. तिच्या शेवटच्या ओळीत किती डिक्लरेशन स्वीकारली आणि `0 not` असे दिसावे. आता `antt/lib` मधील एखादा पुरावा बदलून पुन्हा तपासू शकता. [macOS वर AnTT बिल्ड करणे](../../antt/docs/building-on-macos.md) मध्ये तपशील आहेत आणि [ट्युटोरियल](../../antt/docs/primer.md) भाषा शिकवते. Rattle कंपायलरला x86-64 Linux वर बिल्ड व्हायला जास्त वेळ लागतो: [सोर्समधून बिल्ड](../../rattle/README.md#building-from-source) पाहा.

## तुमची पहिली pull request

| पायरी | काय करावे |
|---|---|
| 1. लहान काम निवडा | टायपो, अस्पष्ट दस्तऐवज पायरी किंवा [चांगली पहिली issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork आणि शाखा | GitHub वर रिपॉझिटरी fork करा, बदलाच्या नावाने शाखा करा |
| 3. बदल करा | एकच विषय. commit करा, `python3 tools/check.py`, दाखवलेले दुरुस्त करा (अनिवार्य) |
| 4. pull request उघडा | `main` वर. छापलेली ओळ टेम्पलेटमध्ये पेस्ट करा, मदत करणाऱ्या AI मॉडेलचे नाव लिहा |
| 5. उत्तरे वाचा | परीक्षण व टिप्पण्या येतात. दुरुस्त करून पुन्हा push करा; सर्व उत्तीर्ण झाल्यावर विलीन होते |

## Open Rattle ची तुलना

स्वतःच्या commit नुसार सर्व Rattle फोर्क. [`tools/site-stats`](../../tools/site-stats) मधील आकडेवारीचे काम दर काही मिनिटांनी ही सारणी पुन्हा मोजून काढते; तीच सारणी मजकुरात पाहण्यासाठी क्लिक करा.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## मूळ Rattle च्या वर आम्ही काय जोडतो

Open Rattle [Anthropic च्या Rattle](https://github.com/anthropics/rattle) मधून येते आणि त्यात जे आहे ते सर्व ठेवते. ही सारणी दोघांतील पूर्ण वैशिष्ट्ये मोजते; ती [openrattle.org](https://openrattle.org/#original) वरही आहे.

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

नियोजित असो वा नसो, आमच्या वैशिष्ट्य यादीनुसार मोजले. आम्ही जोडतो त्यातील बहुतेक चाचणी केलेले आहे, अजून सिद्ध नाही.

<!-- original:end -->

## प्लॅटफॉर्म समर्थन

Rattle मधील किती काम झाले: 25/150 म्हणजे 150 पैकी 25 पूर्ण; पूर्ण मोजणी हिरवी. प्रत्येक वैशिष्ट्याला स्वतंत्र ओळ आणि तपासणी टप्पे: UI सारण्या प्रत्येक प्लॅटफॉर्मवरील प्रत्येक क्लिक, की आणि मेनू दाखवतात; त्याखालील याद्या प्रत्येक पूर्ण वैशिष्ट्याची चाचणी सांगतात; [ROADMAP.yaml](../../ROADMAP.yaml) A1 ते A3 पुरावा स्तर समजावतो. याच सारण्या [openrattle.org](https://openrattle.org/#support) वर आहेत. दोन्ही `main` मधील [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) पासून बनतात आणि आपोआप बदलतात: एखादे वैशिष्ट्य पूर्ण करणारी pull request विलीन झाल्यावर काही मिनिटांत ते हिरवे होते.

<!-- support:start -->

🟢 पूर्ण: सर्व तपासणी टप्पे झाले · 🟡 काम सुरू: 25/150 म्हणजे 150 पैकी 25 पूर्ण · 🔴 नियोजित नाही · ⚪ लागू नाही

**ऑपरेटिंग सिस्टम आणि प्रोसेसर**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**फ्रंटएंड आणि UI: प्रत्येक प्लॅटफॉर्मवरील प्रत्येक वैशिष्ट्य**

**किती चालते, मोजलेले**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**माउस, ट्रॅकपॅड आणि पेन**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad आणि Android फोन व टॅबलेट संगणकाप्रमाणे माउस किंवा ट्रॅकपॅड घेतात; iPhone फक्त AssistiveTouch सेटिंगद्वारे पॉइंटर दाखवतो. स्रोत: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**टचस्क्रीन**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

टचस्क्रीन Mac नोव्हेंबर 2026 पासून विकले जात असल्याने macOS इथे आहे; इतर Mac वर या ओळींसाठी Sidecar ने जोडलेला iPad लागतो. स्रोत: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**कीबोर्ड, मजकूर आणि क्लिपबोर्ड**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

ॲपमधील शॉर्टकट हार्डवेअर कीबोर्ड असलेल्या iPhone, iPad आणि Android वरही चालतात. दुसरे ॲप समोर असताना चालणारे ग्लोबल शॉर्टकट डेस्कटॉप प्रणालींसाठी आहेत: iOS वर त्यासाठी कोणताही कॉल आम्हाला आढळला नाही आणि Android वर फक्त ॲक्सेसिबिलिटी सेवा इतर ॲपच्या की पाहते. स्रोत: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**फॉर्म फील्ड**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**स्क्रोलिंग आणि लेआउट**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**मेनू, डायलॉग आणि पॉपअप**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**तयार घटक**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**स्वरूप, मीडिया आणि ॲनिमेशन**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**सुलभता आणि भाषा**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**घटक**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**सिग्नल आणि स्टेट**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**असिंक काम आणि टायमर**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**पाने आणि राउटिंग**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**वेब पान**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**सर्व्हर फंक्शन**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**संगणक किंवा फोनवरील ॲप**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad आणि Android वरही एका ॲपच्या अनेक विंडो उघडतात आणि iPadOS 26 ॲपना मेनू बार देते. कंपनामध्ये वेब Vibration API (सर्व ब्राउझरमध्ये नाही), Mac ट्रॅकपॅड आणि समर्थित Windows साधने येतात. स्रोत: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**विकासक साधने**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**पायाभूत सुविधा: चालवणे आणि तैनात करणे**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**पायाभूत सुविधा: स्टोरेज, डेटाबेस, रांगा आणि AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**पायाभूत सुविधा: एकाच प्रदात्याकडे असलेल्या गोष्टी**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**साइन-इन, खाती आणि क्लाउड सेव्ह**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a म्हणजे प्रदात्याच्या दस्तऐवजात अशी सेवा नाही. GitHub, Amazon आणि X युजर ID token देत नाहीत, त्यामुळे कोणी साइन इन केले ते Rattle त्यांच्या API ला विचारते. प्रोग्राममधून परवानगी रद्द करण्याचा मार्ग Amazon आणि LinkedIn ने दस्तऐवजीकृत केलेला नाही. हे काम #70 मध्ये ट्रॅक होते. स्रोत: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**चिप, Python आणि PyTorch: कंपायल आणि रन**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

लहान शब्द म्हणजे Rattle वापरणार असलेली उत्पादकाची स्वतःची साधने. Python आणि PyTorch चिप नाहीत: त्यांत लिहिलेल्या कोडपर्यंत तीच गोष्ट कशी पोहोचते ते त्यांचे स्तंभ सांगतात. RISC-V हा प्रोसेसर आहे, त्यामुळे प्रोग्राम त्यावर थेट चालतो आणि काही कॉपी होत नाही. हे काम GPU साठी #22, TPU, Trainium आणि Inferentia साठी #24, RISC-V साठी #14 आणि Python व PyTorch साठी #26 मध्ये ट्रॅक होते. स्रोत: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**चिप, Python आणि PyTorch: गणित, मॉडेल आणि अनेक चिप**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium आणि Inferentia आपला इन्स्ट्रक्शन सेट प्रसिद्ध करत नाहीत, त्यामुळे Rattle त्यांच्यापर्यंत StableHLO आणि त्यांच्या कंपायलरद्वारे पोहोचते. स्रोत: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**चिप, Python आणि PyTorch: साधने, चाचण्या आणि पुरावे**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

उत्पादकांचे कंपायलर, ड्रायव्हर आणि चिप यांवर विश्वास ठेवला आहे, ते सिद्ध केलेले नाहीत.

**संपूर्ण स्टॅकभर**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**भाषा: प्रत्येक वैशिष्ट्य**

**पूर्ण**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**काम सुरू**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**नियोजित नाही**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**स्टँडर्ड लायब्ररी: प्रत्येक वैशिष्ट्य**

**पूर्ण**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**काम सुरू**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**कंपायलर: प्रत्येक वैशिष्ट्य**

**पूर्ण**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**काम सुरू**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**नियोजित नाही**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**पुरावे: प्रत्येक वैशिष्ट्य**

**पूर्ण**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**काम सुरू**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**साधने: प्रत्येक वैशिष्ट्य**

**पूर्ण**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**काम सुरू**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**बॅकएंड आणि सर्व्हर: प्रत्येक वैशिष्ट्य**

**पूर्ण**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**काम सुरू**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**क्लाउड आणि पायाभूत सुविधा: प्रत्येक वैशिष्ट्य**

**पूर्ण**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**काम सुरू**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, ॲक्सेलरेटर आणि Python: प्रत्येक वैशिष्ट्य**

**पूर्ण**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**काम सुरू**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## कुठे मदत करता येईल

| क्षेत्र | उदाहरणे | Rattle बिल्ड लागतो का? |
|---|---|---|
| दस्तऐवज | टायपो, अस्पष्ट पायऱ्या, मार्गदर्शिकांत आणखी उदाहरणे | नाही |
| AnTT साधने | `antt-lsp`, फॉरमॅटर, त्रुटी संदेश | नाही, AnTT Cargo ने बिल्ड होते |
| Mac | AnTT Apple silicon वर बिल्ड व कॅश होते: [कसे](../../antt/docs/building-on-macos.md) | नाही |
| पुरावे आणि उदाहरणे | [उदाहरणांत](../../rattle/examples) नवीन पडताळलेले प्रोग्राम | हो |
| कंपायलर आणि लायब्ररी | डायग्नोस्टिक्स, करार असलेली लायब्ररी फंक्शन | हो |
| संशोधन | खालील [खुले प्रश्न](../../README.md#open-questions) | आधी issue उघडा |

Mac वर [AnTT](../../antt/docs/building-on-macos.md) पासून सुरू करा: ते सुमारे दहा मिनिटांत बिल्ड होते. संपूर्ण Rattle कंपायलर x86-64 Linux वर बिल्ड होतो आणि तास लागतात; Mac वर x86-64 Linux व्हर्च्युअल मशीन उपयोगी पडते. लक्ष्ये: Linux, macOS, Windows, iOS, Android, वेब, ARM64, RISC-V आणि GPU. [रोडमॅपमध्ये](../../ROADMAP.yaml) प्रत्येकासाठी ट्रॅकिंग issue आहे.

## आम्ही कसे काम करतो

- कोणी किंवा कशानेही लिहिले तरी प्रत्येक योगदानाचे स्वागत. LLM ने मदत केली तर सांगा. PR टेम्पलेट विचारतो.
- तुमच्या PR ची जबाबदारी तुमची. ती समजावून सांगण्यास तयार राहा.
- AnTT पुरावे तपासते, त्यामुळे उत्तीर्ण होणारा पुरावा कसाही लिहिला तरी वैध असतो.
- [विश्वासाच्या पायाला](../../CONTRIBUTING.yaml) होणारे बदल माणसाकडून काळजीपूर्वक तपासले जातात, कारण तिथली चूक खोटे पुरावे उत्तीर्ण होऊ देऊ शकते.
- सौम्य राहा. इथले बरेचजण औपचारिक पडताळणीत नवीन आहेत. आम्हाला काय पाहायचे, काय टाळायचे आणि काही बिघडले तर कसे कळवायचे ते आमचे [कम्युनिटी नियम](../../.github/CODE_OF_CONDUCT.md) सांगतात.

---

*या README चा उर्वरित भाग मूळ प्रकल्पातून आला आहे आणि Anthropic ने प्रकाशित केल्याप्रमाणे Rattle चे वर्णन करतो.*

> [!WARNING]
> Rattle चे सुरक्षा ऑडिट झालेले नाही, त्यामुळे अविश्वासू किंवा दुर्भावनापूर्ण कोड चालवण्यासाठी किंवा पडताळण्यासाठी वापरू नये.

Rattle ही डिपेंडंट टाइप्स असलेली Rust सारखी भाषा आहे, पुढील ध्येयांसह:

- **अचूकता**: लक्ष्य प्रोसेसरवरील एक्झिक्युटेबल बाइट्सपर्यंत सर्वसाधारण प्रोग्रामची संपूर्ण पडताळणी Rattle शक्य करते. ती मुळातच मेमरी सुरक्षा देते, पण मोठ्या प्रणालींच्या कार्यात्मक अचूकतेच्या पुराव्यांपर्यंत विस्तारते आणि परिसराबद्दलची गृहीतके स्पष्ट करते.
- **वेगवान कंपायलेशन**: Rattle चे ध्येय Rust पेक्षा 10 पट वेगवान debug बिल्ड आणि इन्क्रिमेंटल मोडमध्ये संपादनापासून binary पर्यंत 100ms पेक्षा कमी वेळाचे वेगवान इन्क्रिमेंटल बिल्ड आहे.
- **वेगवान binary**: Rattle, Rust इतकीच अभिव्यक्तिक्षम आहे आणि OS kernel व ड्रायव्हरपासून भाषा रनटाइम व वितरित प्रणालींपर्यंत लो-लेव्हल सिस्टम्स प्रोग्रामिंगला योग्य आहे. तिचा LLVM O3 शी स्पर्धा करणारा, पूर्णपणे पडताळलेला, स्वतः कंपायल झालेला O3 बॅकएंड आहे.

भक्कम अचूकता हमी आणि तुलनेने लहान विश्वासाचा पाया असलेले उच्च कामगिरीचे प्रोग्राम बनवता यावेत म्हणून आम्ही Rattle घडवत आहोत. तिचे डिझाइन मोठ्या कोडबेस आणि मॉडेलच्या बुद्धिमत्तेसोबत विस्तारायला हवे; अधिक हुशार मॉडेल अधिक गुंतागुंतीच्या अंमलबजावण्यांचे पुरावे स्वयंचलित करण्यास मदत करतील. LLM बराच कोड लिहिण्याच्या काळात अचूक, सुरक्षित सॉफ्टवेअरसाठी औपचारिक प्रोग्राम पडताळणी हे कळीचे तंत्रज्ञान आहे असे आम्ही मानतो.

या रिपॉझिटरीत काही मुख्य भाग आहेत:

| डिरेक्टरी | आशय |
|---|---|
| [`rattle/`](../../rattle/README.md) | Rattle भाषा: कंपायलर, प्रोग्राम लॉजिक, स्टँडर्ड लायब्ररी आणि उदाहरणे |
| [`antt/`](../../antt/README.md) | AnTT, करार व पुरावे लिहिण्याची डिपेंडंट टाइप थिअरी आणि प्रूफ असिस्टंट |
| [`x86-model/`](../../x86-model/README.md) | Lean आणि AnTT मधील x86 प्रोसेसर व Linux प्रोसेसचे औपचारिक मॉडेल |

## आढावा

Rattle फंक्शनसोबत AnTT मध्ये सांगितलेले `requires` आणि `ensures` करार जोडलेले असतात. उदाहरणार्थ, या [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) वाचनात बाउंड्स चेक नाही, कारण प्रत्येक कॉलर इंडेक्स मर्यादेत असल्याचे सिद्ध करतो.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

कंपायलरच्या मधल्या रूपावर म्हणजे MIR वर Rattle चे पूर्णपणे परिभाषित औपचारिक सिमँटिक्स आहे आणि फंक्शन करार त्याच्या MIR वरील पुराव्याच्या जबाबदाऱ्या बनतात. मग कंपायलर पडताळलेल्या बॅकएंडद्वारे MIR चे x86 Linux एक्झिक्युटेबलमध्ये रूपांतर करतो, ज्यातील प्रत्येकाने मूळ प्रोग्रामचे सिमँटिक्स जपल्याचे सिद्ध करावे लागते. पृष्ठभागावरील भाषेचे परिभाषित सिमँटिक्स अजून नसल्याने Rattle सोर्स कोडपासून MIR पर्यंतच्या भाषांतरावर विश्वास ठेवला आहे. 

कंपायलर स्वतः [थेट AnTT पासून बूटस्ट्रॅप होतो](../../rattle/README.md#bootstrapping). अधिक तपशील [थ्रेट मॉडेलमध्ये](../../rattle/docs/THREAT_MODEL.md).

## डेमो

### Rattle

- लहान एक्स्प्रेशन भाषेपासून x86 एक्झिक्युटेबलपर्यंतचा [पडताळलेला कंपायलर](../../rattle/examples/exprc/README.md). त्याचा स्पेक फक्त एक इंटरप्रिटर आहे आणि प्रमेय एका ओळीचा: बाहेर पडलेले बाइट्स Linux ने लोड करून चालवले की इंटरप्रिटर जे देईल तेच छापतात.
- आमच्या सुरुवातीच्या मोजमापांत सर्वात वेगवान न-पडताळलेल्या libdeflate लायब्ररीपेक्षा सुमारे 1.5 पट वेगाने संपूर्ण फाइल उघडणारी [पडताळलेली zlib](../../rattle/examples/zlib/README.md). तीन अंमलबजावण्या तोच 500 ओळींचा स्पेक पूर्ण करतात आणि inline AVX-512 assembly ही सिद्ध आहे.
- वास्तव संख्यांवरील भौतिकशास्त्रापासून फ्लोटिंग पॉइंट, SIMD आणि थ्रेडपर्यंत सिद्ध केलेला [पडताळलेला रे ट्रेसर](../../rattle/examples/ray_tracer/README.md). त्याचा स्पेक रेंडरिंग समीकरणाकडे अभिसरण करतो हे सिद्ध आहे आणि लाखो आकारांवर अंमलबजावणी औद्योगिक रे ट्रेसरशी स्पर्धा करते (प्राथमिक निकाल).

### AnTT

- AnTT लायब्ररी म्हणून [Lean ची जवळजवळ संपूर्ण Mathlib](../../antt/mathlib/README.md): 230,000 हून अधिक प्रमेये, भाषांतरित आणि तपासलेली.
- Levent Alpöge आणि Claude यांच्या पुराव्यावर आधारित [सामान्यीकृत रीमान गृहीतकाचा Lean पुरावा](../../antt/mathlib/README.md), 1.4 GB AnTT प्रूफ टर्ममध्ये बदलून तपासला. तुमचे Rattle प्रोग्राम पडताळणारा तोच चेकर संशोधन गणितापर्यंत विस्तारतो. या पुराव्याचे अजून समकक्ष परीक्षण झालेले नाही.

### x86 प्रोसेसरचे औपचारिक मॉडेल

- [मॉडेलवर Linux बूट होते](../../x86-model/x86-examples/README.md), रीसेटपासून shell पर्यंत चार प्रोसेसरवर. ते व्हर्च्युअल मशीनमध्ये दुसरे Linux ही बूट करू शकते. मॉडेल (Lean मध्ये) चालवता येणारे आणि खऱ्या kernel साठी पुरेसे पूर्ण आहे.
- GCC, Python, JIT सह Java, nginx आणि Doom यांसारखी [संपूर्ण युजर ॲप्लिकेशन चालतात](../../x86-model/x86-examples/README.md). Lean सुद्धा मॉडेलवर चालते आणि त्यावर चालत असतानाच मॉडेलविषयीचे पुरावे तपासते.
- Rattle आवृत्तीसोबत [Lean मधील लहान एक्स्प्रेशन भाषेसाठीचा पडताळलेला कंपायलर](../../x86-model/x86-demo/README.md) मॉडेलवर प्रोग्राम कसे सिद्ध करायचे ते दाखवतो.

## सुरुवात करणे

- Rattle प्रोग्राम लिहिण्यासाठी [कंपायलर बिल्ड करा](../../rattle/README.md#building-from-source) आणि [मार्गदर्शिका](../../rattle/docs/GUIDE.md) वाचा.
- AnTT शिकण्यासाठी [ट्युटोरियल](../../antt/docs/primer.md) वाचा.
- AI मॉडेलसोबत काम करण्यासाठी त्याला [skills](../../skills) द्या. त्या Agent Skills स्वरूपात आहेत, त्यामुळे तुमच्या साधनाच्या skills फोल्डरमध्ये कॉपी करता येतात.
- x86 प्रोसेसर मॉडेलवर binary चालवण्यासाठी [बिल्ड मार्गदर्शक](../../x86-model/README.md#building) पाळा आणि [उदाहरण ॲप्लिकेशन](../../x86-model/x86-examples/README.md) पाहा.

## सुरक्षा विचार

[थ्रेट मॉडेल](../../rattle/docs/THREAT_MODEL.md) विश्वासाचा पाया आणि ज्ञात उणिवा नोंदवते. [AnTT README](../../antt/README.md#trusted-base) चेकरचा विश्वासाचा पाया सांगते.

- AnTT आणि Rattle मध्ये ज्ञात दोष आहेत आणि आणखीही असू शकतात. दोन्ही प्रॉडक्शनमध्ये वापरू नका.
- Rattle बूटस्ट्रॅप टूलचेन AnTT वर अवलंबून आहे; AnTT पडताळलेले नाही आणि तीच Rust टूलचेन वापरते. Rattle कंपायलरविषयीची प्रमेये `rattle` एक्झिक्युटेबलला तंतोतंत लागू होत नाहीत, कारण ते AnTT आणि musl स्टॅटिक लिंक करते.
- आमचे पुरावे x86 आणि Linux च्या मॉडेलपाशी थांबतात; खऱ्या प्रणालींशी त्याची जुळणी चाचणीने पाहिली आहे, सिद्ध केलेली नाही. मॉडेल परिसराबद्दल गृहीतके धरते आणि चालताना ती काहीही तपासत नाही. उदाहरणार्थ, प्रोसेसर व kernel मध्ये बग नाहीत, डीबगर जोडलेला नाही आणि कोणीही (स्वतः प्रोग्रामही) `/proc` द्वारे त्याच्या मेमरीत लिहीत नाही असे ते मानते. [थ्रेट मॉडेलचा सारांश](../../rattle/docs/THREAT_MODEL.md#the-machine) आणि [Linux](../../x86-model/x86-user/docs/CLAIM.md) व [प्रोसेसर](../../x86-model/x86/docs/CLAIM.md) साठीच्या पूर्ण गृहीतक याद्या पाहा.
- तपासणी वैरभावी बिल्ड फाइल किंवा विषारी कॅशपासून संरक्षण देत नाही. ज्यांच्यावर विश्वास नाही त्या लोकांसोबत किंवा कामांसोबत AnTT किंवा Bazel कॅश शेअर करू नका.
- पुराव्यांशिवाय बनलेल्या प्रोग्रामबद्दल Rattle कोणतीही हमी देत नाही.
- `tools` आणि `tests` फोल्डरमधील स्क्रिप्ट फक्त विश्वासार्ह इनपुटसाठी आहेत.

## खुले प्रश्न

- **इफेक्ट**: फंक्शन कोणते सिस्टम कॉल करते, panic होऊ शकते का किंवा न संपणे शक्य आहे का हे करार सांगू शकतात, पण प्रत्येक दाव्याची स्वतंत्र यंत्रणा आहे. भाषेतील इफेक्ट सिस्टम त्यांना एकत्र आणू शकेल का?
- **करारांची वाचनीयता**: AnTT न येणाऱ्यांसाठी करार वाचनीय कसे करावेत? औपचारिक पद्धती स्वीकारल्या जाण्यासाठी “यशाचा खड्डा” कसा घडवावा?
- **stack आणि heap ओव्हरफ्लो क्रॅश नसल्याचा पुरावा**: Rattle सिमँटिक्स ओव्हरफ्लो मॉडेल करते पण अजून नाकारत नाही. करारांत आणि ऑप्टिमाइझिंग बॅकएंडपर्यंत संसाधन मर्यादा कशा असाव्यात?
- **लाइव्हनेस आणि स्थिर वेळ सिद्ध करणे**: समाप्ती सिद्ध करता येते, पण लाइव्हनेस किंवा टायमिंग आणि साइड चॅनेलचे सुरक्षा गुणधर्म नाही.
- **FFI पुरावा**: C कडील कॉल axiom म्हणून जाहीर केलेले करार घेतात आणि तयार एक्झिक्युटेबलला कोणतेही प्रमेय लागू होत नाही. भाषांमधील प्रमेये सहज जोडता येतील का?
- **kernel विकासासाठी Rattle**: उच्च हमीच्या kernel साठी Rattle योग्य आहे, पण त्याला फ्रीस्टँडिंग लक्ष्य, हार्डवेअर मॉडेल आणि कॉलिंग कन्व्हेन्शन न पाळणारे assembly स्टब लागतील.
- **आणखी लक्ष्ये**: अनेक आर्किटेक्चर आणि ऑपरेटिंग सिस्टमसाठी लायब्ररी crates कसे सिद्ध करावेत? सध्या फक्त glibc शिवायचे x86-64 Linux समर्थित आहे.
- **पडताळणीचा विस्तार**: आज Rattle एक Linux युजर प्रोसेस पडताळते. मोठ्या वितरित प्रणालींबद्दलच्या प्रमेयांपर्यंत कसे विस्तारावे?
- **हळूहळू स्वीकार**: सध्याच्या Rust crate ग्राफमध्ये आणि JavaScript, JVM, .NET सारख्या इतर इकोसिस्टममधून Rattle टप्प्याटप्प्याने आणणे सोपे कसे करावे?
- **टूलचेन आणि पॅकेज व्यवस्थापन**: आज Rattle, Bazel चालवत असलेल्या monorepo सारखी रचना गृहीत धरते आणि पॅकेज रजिस्ट्री देत नाही.

## ऋणनिर्देश

प्रोग्रामिंग भाषा समुदायाच्या अनेक दशकांच्या कामावर Rattle उभी आहे. आम्ही विशेष ऋणी आहोत:

- **Rust**: Rattle ची वाक्यरचना, टाइप सिस्टम, MIR आणि स्टँडर्ड लायब्ररी Rust ला अनुसरतात आणि आमचा बॉरो चेकर Polonius ला. आमचे pinning डिझाइन withoutboats च्या लेखांवर, विशेषतः Pinned Places (withoutboats, 2024) वर आधारित आहे.
- **RustBelt आणि त्याचे वारस**: आमचे प्रोग्राम लॉजिक Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) व त्याचा विस्तार (Gäher et al., OOPSLA 2026) आणि Nola (Matsushita et al., PLDI 2025) वर उभे आहे.
- **सिमँटिक्स**: MIR सिमँटिक्स MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) आणि VIP (Lepigre et al., POPL 2022) कडून घेते.
- **समाप्ती आणि डेडलॉक-मुक्तता**: आम्ही Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) आणि Ghost Signals (Reinhard et al., CAV 2021) अनुसरतो.
- **पडताळलेले कंपायलेशन**: आमचे बॅकएंड पुरावे CompCert (Leroy, CACM 2009) आणि Concurrent CompCert (Cuellar et al., Princeton TR 2020) हे निबंध आणि Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022) अनुसरतात.
- **कंपायलर आणि रनटाइम**: generics ची पद्धत Swift कडून, अनेक ऑप्टिमायझेशन LLVM कडून, डेटा-केंद्रित कंपायलर रचना Zig कडून आणि अलोकेटर रचना Mimalloc (Leijen et al., APLAS 2019) कडून घेतली आहे.
- **टाइप थिअरी**: AnTT हायर इंडक्टिव्ह टाइप्स (Cavallo et al., POPL 2019) सह Cartesian cubical टाइप थिअरी (Angiuli et al., MSCS 2021) अंमलात आणते. ते cooltt, redtt, Agda आणि András Kovács यांच्या cctt व smalltt कडून घेते; त्याची लायब्ररी Lean आणि Mathlib ला अनुसरते.
- **प्रोसेसर आणि मेमरी मॉडेलिंग**: x86 प्रोसेसरचे वर्णन करणारे प्रमाणित नॉन-डिटर्मिनिस्टिक ऑपरेशनल सिमँटिक्स आम्ही अंमलात आणतो. इन्स्ट्रक्शन सिमँटिक्स Intel व AMD मॅन्युअल आणि निरीक्षित प्रयोग डेटाच्या संश्लेषणातून येते, Stratified Synthesis (Heule et al., PLDI 2016) प्रमाणे. आम्ही x86-TSO मेमरी मॉडेल (Sewell et al., CACM 2010) अंमलात आणतो.

पूर्ण याद्या [Rattle संबंधित काम](../../rattle/RELATED_WORK.md), [AnTT संदर्भ](../../antt/docs/sources.md) आणि [सूचना](../../NOTICE) मध्ये आहेत.

## आभार

Open Rattle ला पाठिंबा दिल्याबद्दल [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) आणि [Latchkey](https://latchkey.dev) यांचे आभार.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## परवाना

Copyright 2026 Anthropic PBC

`NOTICE` किंवा डिरेक्टरीची परवाना फाइल वेगळे सांगत नाही तिथे कोड [Apache 2.0 परवान्याखाली](../../LICENSE) आहे. [`NOTICE`](../../NOTICE) इतरांच्या कामाच्या सूचना देते.
