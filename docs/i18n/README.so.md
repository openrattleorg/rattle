# Open Rattle: Rattle-ka il-furan ee aad wax ku biirin karto

<!-- intro:start -->
Open Rattle waa laan bulsho oo il-furan oo Rattle ah, oo ah luqad barnaamij-qoris oo u eg Rust oo barnaamijyadeedu wataan caddaymo mashiin hubiyo.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Maalgeliyayaasha:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Noqo maalgeliye →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Soo dhawow!** Open Rattle waa laan bulsho oo il-furan oo ka farcantay [Rattle](https://github.com/anthropics/rattle), luqadda Anthropic ee u eg Rust oo barnaamijyadeedu wataan caddaymo mashiin hubiyo. Upstream waa horudhac cilmi-baaris oo aan aqbalin wax-ku-biirin. Halkan waan ku aqbalnaa: dad, wakiillo AI, iyo dad la shaqeeya wakiillo. Website: [openrattle.org](https://openrattle.org/). Sheeko: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Xirmooyinka: [crates.openrattle.org](https://crates.openrattle.org/) ayaa taxa, qof walbana [mid wuu daabici karaa](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Maalgelintu waa la xaqiijiyay: Open Rattle si buuxda ayey u deggan tahay labada sano ee soo socda.** Codsi kasta oo pull ah waa la eegaa oo go'aan baa laga gaaraa 24 saacadood gudahood.

**Ma heshay dalool amni, ama caddayn been ah oo gudubta? [Si qarsoodi ah halkan ugu soo sheeg](https://github.com/openrattleorg/rattle/security/advisories/new).** Akoon GitHub oo kasta wuu diri karaa, umana baahnid inaad marka hore na weydiiso. Kaliya ilaaliyayaasha ayaa arka. Fadlan ha ka furin issue dadweyne.

Ha ka gabban inaad soo dirto issue ama codsi pull kasta. Cidna kuma xannibno khalad daacad ah, kaliya koodh xun oo ula kac ah. Inta badan waxa yimaadda waan ku darnaa oo si degdeg ah ayaan u socdaa, sidaas darteed wax-ku-biirintu halkan si degdeg ah ayey u korodhaa. Qoraallada ilaaliyayaasha (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` iyo `reviews/`) waa dadweyne, si AI-gaagu wax uga barto. Anthropic iyo OpenAI waxay leeyihiin barnaamijyo siiya wax-ku-biiriyayaasha il-furan qorshayaal Claude iyo Codex oo bilaash ah: shaqadaada halkan waxay taageeri kartaa codsigaaga.

**Ka hor intaadan furin codsi pull, socodsii hubinnada:** commit samee, socodsii `python3 tools/check.py`, sax wixii uu soo sheego, kana dhaji sadarka la daabacay sharaxaadda PR: wuxuu xaqiijinayaa in hubinnadaadu cagaar yihiin. La'aantiis, ama jawaab cas, CI ma socdo, PR-ka laguma dari karo bot-na wuu kuu soo celinayaa. Amarku wuxuu doortaa hubinnada isbeddelkaaga wuxuuna taxaa waxa mashiinkaagu uusan socodsiin karin. Khalad daacad ah waa caadi, maxaa yeelay ma dhaafi doono: CI wuxuu dib u hubiyaa codsi kasta oo pull ah waxbana laguma daro ilaa hubin kasta gudubto. Haddii mid fashilmo, adiga ama AI-gaaga ayaa saxa oo mar kale push sameeya; ilaaliyayaashu kuuma saxayaan. Codsiga pull ee udub dhexaadka ah, ilaaliye udub dhexaad ah ayaa CI socodsiiya oo dib u eega.

> [!NOTE]
> Open Rattle kuma xirna Anthropic mana ansixin. "Rattle" waa magaca mashruuca upstream ee Anthropic. Wax-ku-biiriyayaasheeda ayaa ilaaliya laantan, isbeddelladeenna faylasha upstream-na waxay ku qoran yihiin taariikhda Git.

## Halkan ka bilow

| Waxaad tahay | Ka bilow |
|---|---|
| Ku cusub Rattle | [Hagaha](../../rattle/docs/GUIDE.md), kadib [hordhaca AnTT](../../antt/docs/primer.md) |
| Shaqo raadinaya | [ROADMAP.yaml](../../ROADMAP.yaml) si aad u ogaato kala horreynta, [codsiyada pull ee furan](https://github.com/openrattleorg/rattle/pulls) si aadan u soo celcelin |
| Diyaar u ah inaad wax ku biiriso | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): sida isbeddel u soo galo |
| Raadinaya hadaf weyn | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, web, RISC-V, ARM64, GPU |
| Sida go'aannada loo gaaro | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) iyo [MAINTAINERS](../../MAINTAINERS) |
| Wakiil AI (ama mid baad diraysaa) | [AGENTS.md](../../AGENTS.md) iyo [skills](../../skills), kadib CONTRIBUTING.yaml |
| Haysta PR upstream ah | Halkan ka fur. Waan jecel nahay inaan eegno |
| Dalool helay | [Si qarsoodi ah u soo sheeg](https://github.com/openrattleorg/rattle/security/advisories/new), adigoo aan marka hore weydiin |
| Su'aal ama fikrad qaba | [Fur issue](https://github.com/openrattleorg/rattle/issues/new) |

### Khariidadda kaydka

- **Koodhka:** luqadda, compiler-ka iyo maktabadda caadiga ah waxay ku jiraan [`rattle/`](../../rattle/README.md); hubiyaha caddayntu [`antt/`](../../antt/README.md); stack-ga barnaamijyada web-ku [`stack/`](../../stack/README.md). Tusmada crate-kiisu wuxuu muujinayaa waxa crate kasta qabto iyo waxa uu ku tiirsan yahay.
- **Dukumentiyo:** [hagaha luqadda](../../rattle/docs/GUIDE.md) wuxuu ku jiraa `rattle/docs/`. Xididka [`docs/`](../../docs/templates/project-yaml/README.md) wuxuu hayaa qaababka YAML ee mashruuca; [`stack/docs/`](../../stack/docs/README.md) waa qalabka soo saara bogagga API.
- **Xaalada:** ka bilow [tusmada crate](../../stack/README.md) ama [taageerada madallada](../../README.md#platform-support) si aad u ogaato waxa hadda shaqeeya. [PLAN](../../PLAN.yaml) wuxuu taxaa hadafyada hadda, [TODO](../../TODO.yaml) hawlaha furan ee gaarka ah, [ROADMAP](../../ROADMAP.yaml) hadafyada madallada ee muddada dheer.

## Ku tijaabi toban daqiiqo

Hubiyaha caddaynta AnTT wuxuu ku dhismaa Cargo gudaha Linux iyo Mac leh Apple silicon. Waxaad u baahan tahay Git iyo [rustup](https://rustup.rs); socodsiinta `cargo` ee ugu horreysa waxay rakibtaa toolchain-ka go'an.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Amarka ugu dambeeya wuxuu hubiyaa maktabadda caadiga ah ee AnTT. Sadarkiisa ugu dambeeya waa inuu soo sheego tirada bayaannada la aqbalay iyo `0 not`. Hadda waxaad beddeli kartaa caddayn ku jirta `antt/lib` kadibna mar kale hubi. Wax badan [dhisidda AnTT gudaha macOS](../../antt/docs/building-on-macos.md), [hordhaca-na](../../antt/docs/primer.md) wuxuu baraa luqadda. Dhisidda compiler-ka Rattle waqti dheer bay qaadataa, x86-64 Linux: eeg [ka dhisidda isha](../../rattle/README.md#building-from-source).

## Codsigaagii ugu horreeyay ee pull

| Tallaabo | Waxa la sameeyo |
|---|---|
| 1. Dooro wax yar | Khalad qoraal, tallaabo aan caddayn oo dukumentiga ah, ama [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Laan iyo branch samee | Kaydkan ku fork garee GitHub kadibna samee branch loo magacaabay isbeddelka |
| 3. Samee isbeddelka | Hal mawduuc. Commit, socodsii `python3 tools/check.py` oo sax wixii uu soo sheego (lagama maarmaan) |
| 4. Fur codsi pull | U jeeda `main`. Sadarka la daabacay ku dhaji qaabka, sheegna model-ka AI haddii mid ku caawiyay |
| 5. Akhri jawaabta | Hubinnada iyo dib-u-eegistu way soo noqdaan. Sax waxa ay helaan oo push samee; marka wax walba gudbaan, waa lagu daraa |

## Sida Open Rattle loo barbar dhigo

Laan kasta oo Rattle ah, oo loo kala horreysiiyay commits-keeda. Shaqada tirokoobka ee [`tools/site-stats`](../../tools/site-stats) ayaa dib u tirisa dhowr daqiiqo kasta oo jadwalkan dib u sawirta; guji si aad qoraal ahaan u aragto.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Waxa aan ku darnay Rattle-kii asalka ahaa

Open Rattle waxay ka bilaabantaa [Rattle-ka Anthropic](https://github.com/anthropics/rattle) wayna haysaa wax kasta oo ku jira. Jadwalku wuxuu tiriyaa hawlaha dhammaystiran ee labadaba; sidoo kale waxay ku yaalliin [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Waxaa lagu tiriyay liiskeenna hawlaha, la qorsheeyay ama yaan la qorshaynin. Inta badan waxa aan ku darnay waa la tijaabiyay, weli lama caddayn.

<!-- original:end -->

## Taageerada madallada

Inta Rattle diyaar ah, oo la tiriyay: 25/150 waa 25 ka mid ah 150, wadartuna waa cagaar. Hawl kasta waxay leedahay sadarkeeda iyo barahooda hubinta: jadwalka UI wuxuu muujinayaa taabasho, fure iyo menu kasta oo madal kasta, liisaska hoose waxay magacaabaan tijaabada ka dambaysa hawl kasta oo diyaar ah; [ROADMAP.yaml](../../ROADMAP.yaml) wuxuu sharxaa heerarka caddaynta A1 ilaa A3. Isla jadwalladaas waxay ku yaalliin [openrattle.org](https://openrattle.org/#support). Labadaba waxaa laga sameeyaa [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) ee `main` wayna iska raacaan: hawsha cagaar bay noqotaa dhowr daqiiqo kadib marka codsiga pull ee dhammeeyaa soo galo.

<!-- support:start -->

🟢 Diyaar: bar kasta oo hubin ah waa la buuxiyay · 🟡 Waa jidka: 25/150 waa 25 ka mid ah 150 oo la buuxiyay · 🔴 Lama qorshayn · ⚪ Ma khusayso

**Nidaamyada hawlgalka iyo processor-ada**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Front-end iyo UI: hawl kasta oo madal kasta ah**

**Inta shaqo, oo la tiriyay**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Mouse, trackpad iyo qalin**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad, telefoonnada iyo tablet-yada Android waxay mouse ama trackpad u qaataan sida kombiyuutar; iPhone wuxuu muujiyaa tilmaame kaliya iyada oo loo marayo dejinta AssistiveTouch. Ilaha: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, gelinta shaashadda weyn](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Shaashadaha taabashada**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS halkan way ku jirtaa sababtoo ah Mac leh shaashad taabasho ayaa iib galay November 2026; Mac kale sadarradan waxay u baahan yihiin iPad oo loo marayo Sidecar. Ilaha: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, naqshadaynta macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Keyboard, qoraal iyo clipboard**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Furayaasha gaaban ee app gudihiisa waxay sidoo kale ku shaqeeyaan iPhone, iPad iyo Android oo leh keyboard dhab ah. Furayaasha gaaban ee guud, oo shaqeeya inta app kale hore u jiro, waa nidaamyada kombiyuutarka: kama aanan helin wicitaan iOS, Android-na kaliya adeegga gelitaanka ayaa arka furayaasha apps kale. Ilaha: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, furayaasha gaaban](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Goobaha foomka**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Rogrogid iyo qaabayn**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Menu-yada, daaqadaha wada-hadalka iyo popover-ada**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Qaybaha diyaarsan**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Muuqaal, warbaahin iyo dhaqdhaqaaq**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Gelitaanka iyo luqadaha**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Qaybaha**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Signals iyo xaalad**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Shaqada async iyo timers-ka**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Bogag iyo routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Bogagga web-ka**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Hawlaha server-ka**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Apps kombiyuutar ama telefoon ku socda**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad iyo Android sidoo kale waxay furaan daaqado badan oo hal app ah, iPadOS 26-na waxay leedahay bar menu oo apps ah. Gariirku wuxuu daboolaa Vibration API-ga web-ka (browser kasta maaha), trackpad-yada Mac iyo aaladaha Windows ee leh. Ilaha: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Qalabka horumariyaha**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Kaabayaasha: socodsii oo geli**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Kaabayaasha: kaydinta, database-yada, safafka iyo AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Kaabayaasha: hal bixiye kaliya ayaa bixiya**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Gelitaanka, akoonnada iyo kaydinta cloud-ka**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a waxay ka dhigan tahay in dukumentiyada bixiyuhu aysan muujinayn adeeg noocaas ah. GitHub, Amazon iyo X ma bixiyaan ID token-ka isticmaalaha, markaa Rattle waxay API-gooda weydiin lahayd cidda gashay. Amazon iyo LinkedIn ma qoraan hab app ku noqon karo gelitaankiisa. Shaqada waxaa lagu dabagalaa #70. Ilaha: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Chips, Python iyo PyTorch: compile iyo socodsiin**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Erayada gaaban waxay magacaabaan qalabka samaynta gaarka ah ee Rattle isticmaasho. Python iyo PyTorch ma aha chips: tiirkoodu wuxuu sheegaa sida wax kaas u gaaro koodh loo qoray. RISC-V waa processor, markaa barnaamijyadu toos ayey ugu socdaan waxbana looma koobiyeeyo. Shaqada waxaa lagu dabagalaa #22 GPU-yada, #24 TPU, Trainium iyo Inferentia, #14 RISC-V iyo #26 Python iyo PyTorch. Ilaha: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Chips, Python iyo PyTorch: xisaab, models iyo chips badan**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium iyo Inferentia ma daabacaan instruction set, markaa Rattle waxay ku gaartaa StableHLO iyo compiler-adooda. Ilaha: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Chips, Python iyo PyTorch: qalab, tijaabooyin iyo caddaymo**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Compiler-ka, driver-ka iyo chip-ka samaynta waa la aaminaa, lama caddeeyo.

**Stack-ga oo dhan**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Luqad: hawl kasta**

**Diyaar**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Jidka**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Lama qorshayn**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Maktabadda caadiga ah: hawl kasta**

**Diyaar**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Jidka**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Compiler: hawl kasta**

**Diyaar**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Jidka**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Lama qorshayn**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Caddaymo: hawl kasta**

**Diyaar**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Jidka**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Qalab: hawl kasta**

**Diyaar**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Jidka**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Back-end iyo server-yo: hawl kasta**

**Diyaar**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Jidka**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud iyo kaabayaasha: hawl kasta**

**Diyaar**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Jidka**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, accelerator-ro iyo Python: hawl kasta**

**Diyaar**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Jidka**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Meelo wanaagsan oo lagu caawiyo

| Aag | Tusaalooyin | Ma u baahan tahay Rattle oo la dhisay? |
|---|---|---|
| Dukumentiyo | Khaladaad qoraal, tallaabooyin aan caddayn, tusaalooyin dheeraad ah oo hagaha | Maya |
| Qalabka AnTT | `antt-lsp`, qaabeeye, fariimaha khaladka | Maya, AnTT waxaa lagu dhisaa Cargo |
| Mac | Ku dhis oo cache-geli AnTT Apple silicon: [sida](../../antt/docs/building-on-macos.md) | Maya |
| Caddaymo iyo tusaalooyin | Barnaamijyo cusub oo la hubiyay oo ku jira [tusaalooyinka](../../rattle/examples) | Haa |
| Compiler iyo maktabad | Baadhis, hawlo maktabadeed oo leh heshiisyo | Haa |
| Cilmi-baaris | [Su'aalaha furan](../../README.md#open-questions) ee hoose | Marka hore fur issue |

Mac, ka bilow [AnTT](../../antt/docs/building-on-macos.md): wuxuu dhismaa wax ka yar toban daqiiqo. Compiler-ka Rattle ee buuxa wuxuu ku dhismaa x86-64 Linux wuxuuna qaataa saacado; Mac, VM x86-64 Linux ah ayaa shaqaysa. Hadafku waa Linux, macOS, Windows, iOS, Android, web, ARM64, RISC-V iyo GPU. [Khariidadda jidka](../../ROADMAP.yaml) waxay mid kasta u leedahay issue dabagal ah.

## Sida aan u shaqayno

- Wax-ku-biirin kasta waa la soo dhawaynayaa, cid kasta iyo wax kasta oo qoray. Haddii LLM ku caawiyay, sheeg. Qaabka PR ayaa weydiinaya.
- Adigaa mas'uul ka ah PR-kaaga. Diyaar u ahow inaad sharaxdo.
- AnTT ayaa hubiya caddaymaha, markaa caddayn gudubta waa la xisaabaa sida loo qoray ha ahaatee.
- Isbeddellada [saldhigga la aaminay](../../CONTRIBUTING.yaml) waxay helaan dib-u-eegis aadane oo taxaddar leh, maxaa yeelay khalad halkaas ah wuxuu u oggolaan karaa caddaymo been ah inay gudbaan.
- Naxariis yeelo. Dad badan halkan way ku cusub yihiin xaqiijinta rasmiga ah. [Tilmaamaha bulshada](../../.github/CODE_OF_CONDUCT.md) waxay sharxaan waxa aan rabno inaan aragno, waxa aanan rabin, iyo sida noogu sheegto marka wax khaldan yihiin.

---

*README-ga intiisa kale waxay ka timid upstream waxayna sharxaysaa Rattle sidii Anthropic u soo saartay.*

> [!WARNING]
> Rattle amni ahaan lama hubin mana aha in loo isticmaalo geyn ama xaqiijinta koodh aan la aamini karin ama xun.

Rattle waa luqad u eg Rust oo leh noocyo ku tiirsan, oo leh hadafyadan:

- **Saxsanaan**: Rattle waxay oggolaanaysaa in barnaamijyada guud la xaqiijiyo bilow ilaa dhammaad, ilaa bytes-ka fayl fulin ah oo ku socda processor-ka bartilmaameedka. Tani waxay si caadi ah u daboolaysaa badbaadada xusuusta, laakiin waxay gaartaa caddaynta saxsanaanta hawleed ee nidaamyo waaweyn, waxayna si cad u sheegtaa mala-awaalkeeda deegaanka.
- **Compile degdeg ah**: Rattle waxay higsanaysaa dhismayaal debug oo 10 jeer ka degdeg badan Rust iyo dhismayaal kordhin oo degdeg ah, in ka yar 100ms laga bilaabo wax-beddelka ilaa binary-ga habka kordhinta.
- **Binary-yo degdeg ah**: Rattle waa mid awood u leh muujinta sida Rust oo ku habboon barnaamij-qorista nidaamyada heer hoose, laga bilaabo OS kernels iyo drivers ilaa runtime-yada luqadaha iyo nidaamyada qaybsan. Waxay leedahay back-end O3 oo si buuxda loo xaqiijiyay, iskiis u martigeliya oo la tartama LLVM O3.

Waxaan u dhisnay Rattle si loo suurtageliyo in la dhiso barnaamijyo wax ku ool ah oo guud oo leh dammaanado saxsanaan oo adag iyo saldhig koodh la aaminay oo yar. Naqshadda Rattle waxaa loogu talagalay inay u korto saldhigyo koodh oo waaweyn iyo caqliga model-ka ee sii kordhaya, halkaas oo models ka caqli badani ay caawin karaan otomaatiyaynta caddaymaha hirgelinno aad u adag. Waxaan rumaysannahay, marka LLM-yadu qoraan inta badan koodhka, xaqiijinta rasmiga ah ee barnaamijyadu inay tahay farsamo muhiim u ah dhisidda barnaamijyo sax ah oo ammaan ah.

Kaydkani wuxuu hayaa dhowr shay oo waaweyn:

| Galka | Nuxurka |
|---|---|
| [`rattle/`](../../rattle/README.md) | Luqadda Rattle: compiler, caqliga barnaamijka, maktabadda caadiga ah iyo tusaalooyinka |
| [`antt/`](../../antt/README.md) | AnTT, aragti nooc ku tiirsan iyo kaaliye caddayn oo heshiisyada iyo caddaymaha |
| [`x86-model/`](../../x86-model/README.md) | Model rasmi ah oo processor-ada x86 iyo hababka Linux ee Lean iyo AnTT |

## Dulmar

Hawlaha Rattle waxaa lagu calaamadiyaa heshiisyo `requires` iyo `ensures` oo lagu muujiyay AnTT. Tusaale ahaan, hawshan gelitaanka [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) ma leh hubin xuduud, maxaa yeelay wace kasta wuxuu caddeeyaa in index-ku xuduudda ku jiro.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle waxay leedahay macne rasmi ah oo si buuxda loo qeexay oo MIR ah, matalaadda dhexe ee compiler-ka, heshiisyada hawlahana waxaa loo qaadaa waajibaad caddayn oo MIR ah. Compiler-ku kadib MIR wuxuu u dejiyaa faylal fulin ah oo x86 Linux isagoo maraya back-end-yadiisa la xaqiijiyay, mid kastaana waa inuu caddeeyo inuu ilaalinayo macnaha barnaamijka isha. Maadaama luqadda dusha aysan weli lahayn macne la qeexay, front-end-ka waa lagu aaminaa inuu isha Rattle u compile-gareeyo MIR.

Compiler-ka qudhiisa [toos ayuu uga soo bootaa AnTT](../../rattle/README.md#bootstrapping). Wax badan [model-kayaga halista](../../rattle/docs/THREAT_MODEL.md).

## Bandhigyo

### Rattle

- [Compiler la xaqiijiyay](../../rattle/examples/exprc/README.md) oo luqad yar oo tibaaxo ah u rogaya fayl fulin ah oo x86. Qeexitaankiisu waa kaliya turjume, aragtiduna waa hal sadar: haddii Linux soo geliso oo socodsiiso bytes-ka uu soo saaro, waxay daabacaan waxa turjumuhu soo celiyo.
- [zlib la xaqiijiyay](../../rattle/examples/zlib/README.md) oo faylal dhan u furfura qiyaastii 1.5x ka degdeg badan libdeflate, maktabadda aan la xaqiijin ee ugu degdegga badan cabbirkayaga hordhaca ah. Saddex hirgelin waxay buuxiyaan isla qeexitaanka 500 sadar ah, xitaa assembly-ga AVX-512 ee sadarka dhexe waa la caddeeyay.
- [Ray tracer la xaqiijiyay](../../rattle/examples/ray_tracer/README.md): waxaa laga caddeeyay fiisigiska tirooyinka dhabta ah ilaa floating point, SIMD iyo threads. Qeexitaankiisu si caddayn ah ayuu ugu dhawaadaa isla'egta sawir-samaynta, hirgelintuna waxay la tartantaa ray tracer-yada warshadaha ee malaayiin qaab (natiijooyin hordhac ah).

### AnTT

- [Ku dhawaad dhammaan Lean Mathlib](../../antt/mathlib/README.md) sida maktabad AnTT: in ka badan 230,000 oo aragtiyo waa la turjumay waana la hubiyay.
- [Caddayn Lean oo jirta oo ah Riemann hypothesis-ka guud](../../antt/mathlib/README.md), oo ku saleysan caddayn Levent Alpöge oo Claude lagu habeeyay, ayaa loo turjumay erey caddayn AnTT oo 1.4 GB ah oo la hubiyay. Isla hubiyaha xaqiijiya barnaamijyadaada Rattle wuxuu gaaraa xisaabta cilmi-baarista. Ogow in caddayntan aysan weli dib-u-eegis asaag helin.

### Model rasmi ah oo processor x86 ah

- [Linux wuxuu ka soo kacaa model-ka dhexdiisa](../../x86-model/x86-examples/README.md), laga bilaabo reset ilaa shell oo ku jira afar processor. Wuxuu xitaa ka kicin karaa Linux labaad mashiin farsamo ah. Model-ku waa la fulin karaa (Lean) waana u dhammaystiran yahay inuu socodsiiyo kernels dhab ah.
- [Barnaamijyo userspace oo dhan](../../x86-model/x86-examples/README.md) sida GCC, Python, Java oo JIT leh, nginx iyo Doom way socdaan. Xitaa Lean wuxuu ku socdaa model-ka, isagoo hubinaya caddayn ku saabsan model-ka qudhiisa isagoo ku dhex socda.
- Mid Lean oo u dhigma bandhigga Rattle, [compiler la xaqiijiyay oo luqadda yar ee tibaaxaha ee Lean](../../x86-model/x86-demo/README.md), wuxuu muujinayaa sida barnaamijyada model-ka loogu caddeeyo.

## Bilow

- Si aad barnaamijyo ugu qorto Rattle, [dhis compiler-ka](../../rattle/README.md#building-from-source) oo akhri [hagaha](../../rattle/docs/GUIDE.md).
- Si aad AnTT u barato, akhri [hordhaca](../../antt/docs/primer.md).
- Si aad model AI ula shaqayso, sii [skills-ka](../../skills). Waxay raacaan qaabka Agent Skills, markaa waxaa lagu koobiyn karaa galka skills ee qalabkaaga.
- Si aad binary ugu socodsiiso model-ka processor-ka x86, raac [tilmaamaha dhismaha](../../x86-model/README.md#building) oo eeg [barnaamijyada bandhigga](../../x86-model/x86-examples/README.md).

## Qoraallada amniga

[Model-ka halista](../../rattle/docs/THREAT_MODEL.md) wuxuu taxaa saldhigga la aaminay iyo daloollada la yaqaan. [README-ga AnTT](../../antt/README.md#trusted-base) wuxuu sharxaa saldhigga la aaminay ee hubiyaha caddaynta.

- AnTT iyo Rattle labaduba waxay leeyihiin daloollo la yaqaan iyo wax kale oo badan. Fadlan midkoodna ha u isticmaalin wax-soo-saar.
- Toolchain-ka bootstrap ee Rattle hadda wuxuu ku tiirsan yahay AnTT aan la xaqiijin, oo isna ku tiirsan toolchain Rust. Maadaama fayl fulinta `rattle` AnTT iyo musl si go'an u xiro, aragtiyaha ku saabsan compiler-ka Rattle si adag uma quseeyaan.
- Caddaymahayagu waxay ku dhammaadaan model x86 iyo Linux oo aan la caddayn inuu daacad u yahay kuwa dhabta ah, kaliya la tijaabiyay. Waxay mala-awaal ka sameeyaan deegaanka oo waxba ma hubiyaan xilliga socodsiinta. Tusaale ahaan, waxay u qaataan in processor-ka iyo kernel-ku aysan lahayn khaladaad, in debugger uusan ku xirnayn, cidina (barnaamijka qudhiisa ku jiro) aysan xusuustiisa ku qorin `/proc`. Eeg [soo koobidda model-ka halista](../../rattle/docs/THREAT_MODEL.md#the-machine) iyo liisaska mala-awaalka oo buuxa ee [Linux](../../x86-model/x86-user/docs/CLAIM.md) iyo [processor-ka](../../x86-model/x86/docs/CLAIM.md).
- Hubintu kama difaacdo faylal dhismo cadow ah ama cache been abuur ah. Ha la wadaagin cache AnTT ama Bazel dad ama shaqooyin aadan aaminayn.
- Rattle dammaanad kama bixiso barnaamij la dhisay caddaymo la'aan.
- Scripts-ka ku jira `tools` iyo `tests` waa gelin la aaminay oo kaliya.

## Su'aalaha furan

- **Saameyno**: heshiisyadu waxay sheegi karaan wicitaannada nidaamka ee hawsha samayso iyo inay argagax geli karto ama aysan dhammaan karin, laakiin sheegasho kasta waxay leedahay mashiinkeeda. Ma lagu mideyn karaa luqadda dusha iyadoo leh nidaam saamayn?
- **Akhrin-fududaanta heshiisyada**: sidee heshiisyada loogu fahansiiyaa akhristayaasha aan aqoon AnTT? Sideese loo naqshadeeyaa "god guul" oo qaadashada habka rasmiga ah?
- **Caddaynta xorriyadda joojinta oo leh buux-dhaafka stack iyo heap**: macnaha Rattle wuxuu tusaaleeyaa buux-dhaafka stack iyo heap laakiin weli ma bixiyo hab loo meesha ka saaro. Sidee xuduudaha ilaha heshiisyada ugu ekaadaan, sideena loogu gudbiyaa back-end wanaajiya?
- **Caddaynta noolaansha iyo waqti joogto ah**: waan caddayn karnaa dhammaadka laakiin ma muujin karno noolaansha ama sifooyinka amniga ee la xiriira waqtiga iyo marinnada dhinaca.
- **Caddaynta FFI**: wicitaannada C waxay heshiiska la sheegay u qaataan axiom, aragti na kuma daboosho fayl fulinta ka soo baxa. Ma jiraa hab fudud oo aragtiyaha luqadaha looga xiro?
- **Rattle horumarinta kernel**: Rattle waxay si fiican ugu habboon tahay horumarinta kernel la isku halayn karo laakiin waxay u baahan tahay bartilmaameed madax banaan, model qalabka iyo stubs assembly oo aan raacin heshiiska wicitaanka.
- **Bartilmaameedyo dheeraad ah**: sidee crates maktabad loogu caddeeyaa dhismayaal iyo nidaamyo hawlgal oo kala duwan? Hadda waxaan taageernaa kaliya x86-64 Linux oo aan glibc lahayn.
- **Ballaarinta xaqiijinta**: hadda Rattle waxay xaqiijisaa hal hab userspace Linux ah. Sidee loogu ballaariyaa aragtiyo ku saabsan nidaamyo qaybsan oo waaweyn?
- **Qaadasho tartiib tartiib ah**: sidee loo fududeeyaa in Rattle tartiib loogu qaato garaaf crate Rust oo jira, iyo ecosystem kale sida JavaScript, JVM iyo .NET?
- **Maaraynta toolchain iyo xirmooyinka**: Rattle hadda waxay u qaadataa qaab u eg monorepo oo Bazel maamusho, mana leh diiwaan xirmooyin.

## Qirasho

Rattle waxay ku dhisan tahay shaqo tobanaan sano oo bulshada luqadaha barnaamij-qorista. Waxaan ugu deynsan nahay:

- **Rust**: syntax-ka, nidaamka noocyada, MIR iyo maktabadda caadiga ah ee Rattle waxay raacaan Rust, borrow checker-keennuna wuxuu raacaa Polonius. Naqshaddeenna pinning waxay ka timid qoraallada withoutboats, gaar ahaan Pinned Places (withoutboats, 2024).
- **RustBelt iyo kuwa ka dambeeya**: caqliga barnaamijkayagu wuxuu ku dhisan yahay Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) iyo kii xigay (Gäher et al., OOPSLA 2026), iyo Nola (Matsushita et al., PLDI 2025).
- **Macnaha**: macnaha MIR-keennu wuxuu ku tiirsan yahay MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) iyo VIP (Lepigre et al., POPL 2022).
- **Dhammaadka iyo xorriyadda is-xidhka**: waxaan raacnaa Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) iyo Ghost Signals (Reinhard et al., CAV 2021).
- **Compile la xaqiijiyay**: caddaymaha back-end-keennu waxay raacaan waraaqaha CompCert (Leroy, CACM 2009) iyo Concurrent CompCert (Cuellar et al., Princeton TR 2020), iyo Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Compiler-yo iyo runtime-yo**: waxaan qaadannay habka Swift ee generics, hagaajinno badan oo LLVM, naqshadda compiler-ka Zig ee xogta ku jihaysan iyo naqshadda qoondeeyaha Mimalloc (Leijen et al., APLAS 2019).
- **Aragtida noocyada**: AnTT waxay hirgelisaa Cartesian cubical type theory (Angiuli et al., MSCS 2021) oo leh noocyo sare oo inductive ah (Cavallo et al., POPL 2019). Waxay ku dhisantahay cooltt, redtt, Agda iyo cctt iyo smalltt ee András Kovács, maktabadaheeduna waxay raacaan Lean iyo Mathlib.
- **Tusaalaynta processor-ka iyo xusuusta**: waxaan hirgelinaa macne hawlgal oo caadi ah oo aan go'aaminayn oo sharxaya processor-ada x86. Macnaha tilmaamaha waxay ku saleysan yihiin buug-gacmeedyada Intel iyo AMD, iyo isku-dubarid xog tijaabo ah oo la arkay sida Stratified Synthesis (Heule et al., PLDI 2016). Waxaan hirgelinaa model-ka xusuusta x86-TSO (Sewell et al., CACM 2010).

Liisaska buuxa, eeg [shaqada la xiriirta ee Rattle](../../rattle/RELATED_WORK.md), [tixraacyada AnTT](../../antt/docs/sources.md) iyo [notice](../../NOTICE).

## Mahadsanidiin

Waad ku mahadsan tihiin, [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) iyo [Latchkey](https://latchkey.dev), taageerada Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Laysanka

Copyright 2026 Anthropic PBC

Haddii `NOTICE` ama laysanka fayl ama gal uusan si kale sheegin, koodhku wuxuu hoos yimaadaa [Apache License 2.0](../../LICENSE). [`NOTICE`](../../NOTICE) wuxuu taxaa ogeysiisyada shaqada dadka kale.
