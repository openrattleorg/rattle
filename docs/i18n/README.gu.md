# Open Rattle: જેમાં તમે યોગદાન આપી શકો તેવું ઓપન સોર્સ Rattle

<!-- intro:start -->
Open Rattle એ Rattle નો ઓપન સોર્સ કોમ્યુનિટી ફોર્ક છે; Rust જેવી આ પ્રોગ્રામિંગ ભાષાના પ્રોગ્રામ મશીને તપાસેલા પુરાવા સાથે રાખે છે.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**પ્રાયોજકો:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[પ્રાયોજક બનો →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**સ્વાગત છે!** Open Rattle એ [Rattle](https://github.com/anthropics/rattle) નો ઓપન સોર્સ કોમ્યુનિટી ફોર્ક છે; Anthropic ની આ Rust જેવી ભાષાના પ્રોગ્રામ મશીને તપાસેલા પુરાવા સાથે આવે છે. મૂળ પ્રોજેક્ટ યોગદાન ન લેતું સંશોધન પૂર્વાવલોકન છે. અમે લઈએ છીએ: માણસો, AI એજન્ટ અને એજન્ટ સાથે કામ કરનારાઓ પાસેથી. વેબસાઇટ: [openrattle.org](https://openrattle.org/). ચેટ: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). પેકેજ: [crates.openrattle.org](https://crates.openrattle.org/) તેમની યાદી આપે છે; કોઈ પણ [પોતાનું પ્રકાશિત કરી શકે](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**ભંડોળ સુરક્ષિત: આવતાં બે વર્ષ Open Rattle સંપૂર્ણ ટકાઉ છે.** દરેક pull request ની 24 કલાકમાં સમીક્ષા અને નિર્ણય થાય છે.

**સુરક્ષા ખામી કે પાસ થતો ખોટો પુરાવો મળ્યો? [અહીં ખાનગી રીતે જણાવો](https://github.com/openrattleorg/rattle/security/advisories/new).** કોઈ પણ GitHub ખાતું અહેવાલ મોકલી શકે; પહેલાં અમને પૂછવાની જરૂર નથી. માત્ર મેન્ટેનર જ જુએ છે. તેના માટે સાર્વજનિક issue ન ખોલો.

કોઈ પણ issue કે pull request નિઃસંકોચ મોકલો. પ્રામાણિક ભૂલ માટે કોઈને પ્રતિબંધ નથી, માત્ર જાણીજોઈને દૂષિત કોડ માટે. આવતીમાંથી મોટા ભાગની મર્જ કરીને અમે ઝડપથી આગળ વધીએ છીએ, તેથી અહીં યોગદાન ઝડપથી એકઠું થાય છે. મેન્ટેનર નોંધો (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml`, `reviews/`) સાર્વજનિક છે, તેથી તમારું AI તેમાંથી શીખી શકે. Anthropic અને OpenAI ઓપન સોર્સ યોગદાનકર્તાઓને મફત Claude અને Codex પ્લાન આપતા કાર્યક્રમો ચલાવે છે: અહીંનું તમારું કામ તમારી અરજીને ટેકો આપી શકે.

**pull request ખોલતાં પહેલાં તપાસ ચલાવો:** commit કરો, `python3 tools/check.py` ચલાવો, તે જે બતાવે તે સુધારો અને તે છાપે તે લીટી PR ના વર્ણનમાં પેસ્ટ કરો: તે તમારી તપાસ લીલી હોવાનું જાહેર કરે છે. તેના વિના, કે લાલ પરિણામ સાથે, CI ચાલતું નથી, PR મર્જ થતી નથી અને bot તેને પાછી મોકલે છે. તમે બદલેલા ભાગ પ્રમાણે કમાન્ડ તપાસ પસંદ કરે છે અને તમારું કમ્પ્યુટર જે ચલાવી ન શકે તે છાપે છે. પ્રામાણિક ભૂલો ચાલે અને તે આગળ સરકી શકતી નથી: CI દરેક pull request ફરી તપાસે છે અને દરેક તપાસ પાસ ન થાય ત્યાં સુધી કંઈ મર્જ થતું નથી. એક નિષ્ફળ જાય તો તમે કે તમારું AI તેને સુધારીને ફરી મોકલો; મેન્ટેનર તમારા માટે સુધારતા નથી. કોરને અડતી pull request પર લીડ મેન્ટેનર CI ચલાવીને સમીક્ષા કરે છે.

> [!NOTE]
> Open Rattle Anthropic સાથે સંકળાયેલું નથી કે તેની માન્યતા ધરાવતું નથી. “Rattle” Anthropic ના મૂળ પ્રોજેક્ટનું નામ છે. આ ફોર્ક તેના યોગદાનકર્તાઓ ચલાવે છે; મૂળ ફાઇલોમાં અમારા ફેરફાર Git ઇતિહાસમાં નોંધાયેલા છે.

## અહીંથી શરૂ કરો

| તમે | અહીંથી શરૂ કરો |
|---|---|
| Rattle માં નવા | [માર્ગદર્શિકા](../../rattle/docs/GUIDE.md), પછી [AnTT ટ્યુટોરિયલ](../../antt/docs/primer.md) |
| કંઈ કામ શોધો છો | ક્રમ માટે [ROADMAP.yaml](../../ROADMAP.yaml), કામ બેવડાય નહીં તે માટે [ખુલ્લી pull request](https://github.com/openrattleorg/rattle/pulls) |
| યોગદાન માટે તૈયાર | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): ફેરફાર કેવી રીતે પહોંચે |
| મોટું લક્ષ્ય શોધો છો | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, વેબ, RISC-V, ARM64, GPU |
| નિર્ણયો કેવી રીતે લેવાય | [GOVERNANCE.yaml](../../GOVERNANCE.yaml), [MAINTAINERS](../../MAINTAINERS) |
| AI એજન્ટ (કે તેને ચલાવનાર) | [AGENTS.md](../../AGENTS.md), [skills](../../skills), પછી CONTRIBUTING.yaml |
| મૂળ પ્રોજેક્ટ પર PR ધરાવનાર | તે અહીં ખોલો. અમે ખુશીથી સમીક્ષા કરીશું |
| સુરક્ષા ખામી મળી | [ખાનગી રીતે જણાવો](https://github.com/openrattleorg/rattle/security/advisories/new), પહેલાં પૂછવાની જરૂર નથી |
| પ્રશ્ન કે વિચાર છે | [issue ખોલો](https://github.com/openrattleorg/rattle/issues/new) |

### રિપોઝિટરીનો નકશો

- **કોડ:** [`rattle/`](../../rattle/README.md) માં ભાષા, કમ્પાઇલર અને સ્ટાન્ડર્ડ લાઇબ્રેરી; [`antt/`](../../antt/README.md) પ્રૂફ ચેકર; [`stack/`](../../stack/README.md) વેબ એપ્લિકેશન સ્ટેક. તેની crates અનુક્રમણિકા દરેક શું કરે છે અને શેના પર આધારિત છે તે બતાવે છે.
- **દસ્તાવેજો:** [ભાષા માર્ગદર્શિકા](../../rattle/docs/GUIDE.md) `rattle/docs/` માં છે. મૂળના [`docs/`](../../docs/templates/project-yaml/README.md) માં પ્રોજેક્ટનાં YAML ટેમ્પલેટ છે; [`stack/docs/`](../../stack/docs/README.md) API પેજ બનાવતું સાધન છે.
- **સ્થિતિ:** અત્યારે શું ચાલે છે તે જોવા [crates અનુક્રમણિકા](../../stack/README.md) કે [પ્લેટફોર્મ સપોર્ટ](../../README.md#platform-support) થી શરૂ કરો. [PLAN](../../PLAN.yaml) હાલનાં લક્ષ્ય, [TODO](../../TODO.yaml) નક્કર ખુલ્લાં કામ અને [ROADMAP](../../ROADMAP.yaml) લાંબા ગાળાનાં પ્લેટફોર્મ લક્ષ્ય આપે છે.

## દસ મિનિટમાં અજમાવો

પ્રૂફ ચેકર AnTT Linux અને Apple silicon Mac પર Cargo વડે બિલ્ડ થાય છે. Git અને [rustup](https://rustup.rs) જોઈએ; પહેલું `cargo` રન નક્કી કરેલી ટૂલચેઇન ઇન્સ્ટોલ કરે છે.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

છેલ્લો કમાન્ડ AnTT સ્ટાન્ડર્ડ લાઇબ્રેરી તપાસે છે. તેની છેલ્લી લીટીમાં કેટલાં ડિક્લેરેશન સ્વીકારાયાં અને `0 not` દેખાવું જોઈએ. હવે `antt/lib` માંનો કોઈ પુરાવો બદલીને ફરી તપાસી શકો. [macOS પર AnTT બિલ્ડ કરવું](../../antt/docs/building-on-macos.md) માં વિગતો છે અને [ટ્યુટોરિયલ](../../antt/docs/primer.md) ભાષા શીખવે છે. Rattle કમ્પાઇલરને x86-64 Linux પર બિલ્ડ થવામાં વધુ સમય લાગે છે: [સોર્સમાંથી બિલ્ડ](../../rattle/README.md#building-from-source) જુઓ.

## તમારી પહેલી pull request

| પગલું | શું કરવું |
|---|---|
| 1. નાનું કામ પસંદ કરો | ટાઇપો, અસ્પષ્ટ દસ્તાવેજ પગલું કે [સારી પહેલી issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork અને બ્રાન્ચ | GitHub પર રિપોઝિટરી fork કરો, ફેરફારના નામે બ્રાન્ચ બનાવો |
| 3. ફેરફાર કરો | એક જ વિષય. commit કરો, `python3 tools/check.py`, બતાવે તે સુધારો (ફરજિયાત) |
| 4. pull request ખોલો | `main` પર. છપાયેલી લીટી ટેમ્પલેટમાં પેસ્ટ કરો, મદદ કરનાર AI મોડેલનું નામ લખો |
| 5. જવાબો વાંચો | સમીક્ષા અને કોમેન્ટ આવે છે. સુધારીને ફરી push કરો; બધું પાસ થાય ત્યારે મર્જ થાય છે |

## Open Rattle ની સરખામણી

પોતાના commit પ્રમાણે બધા Rattle ફોર્ક. [`tools/site-stats`](../../tools/site-stats) નું આંકડા કામ દર થોડી મિનિટે આ કોષ્ટક ફરી ગણીને દોરે છે; તે જ કોષ્ટક લખાણમાં જોવા ક્લિક કરો.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## મૂળ Rattle ઉપર અમે શું ઉમેરીએ છીએ

Open Rattle [Anthropic ના Rattle](https://github.com/anthropics/rattle) માંથી આવે છે અને તેમાં છે તે બધું રાખે છે. આ કોષ્ટક બંનેમાં પૂર્ણ સુવિધાઓ ગણે છે; તે [openrattle.org](https://openrattle.org/#original) પર પણ છે.

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

આયોજનમાં હોય કે નહીં, અમારી સુવિધા યાદી પ્રમાણે ગણેલું. અમે ઉમેરીએ તેમાંનું મોટા ભાગનું ટેસ્ટ થયેલું છે, હજી સાબિત નથી.

<!-- original:end -->

## પ્લેટફોર્મ સપોર્ટ

Rattle માં કેટલું પૂરું થયું: 25/150 એટલે 150 માંથી 25 પૂર્ણ; પૂર્ણ ગણતરી લીલી. દરેક સુવિધાને પોતાની હરોળ અને તપાસ મુકામ: UI કોષ્ટકો દરેક પ્લેટફોર્મ પરનાં દરેક ક્લિક, કી અને મેનુ બતાવે છે; તેમની નીચેની યાદીઓ દરેક પૂર્ણ સુવિધાનો ટેસ્ટ જણાવે છે; [ROADMAP.yaml](../../ROADMAP.yaml) A1 થી A3 પુરાવા સ્તર સમજાવે છે. આ જ કોષ્ટકો [openrattle.org](https://openrattle.org/#support) પર છે. બંને `main` ના [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) માંથી બને છે અને આપમેળે અનુસરે છે: કોઈ સુવિધા પૂર્ણ કરતી pull request મર્જ થયા પછી થોડી મિનિટમાં તે લીલી થાય છે.

<!-- support:start -->

🟢 પૂર્ણ: બધા તપાસ મુકામ પૂરા · 🟡 કામ ચાલુ: 25/150 એટલે 150 માંથી 25 પૂર્ણ · 🔴 આયોજનમાં નથી · ⚪ લાગુ નથી

**ઓપરેટિંગ સિસ્ટમ અને પ્રોસેસર**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**ફ્રન્ટએન્ડ અને UI: દરેક પ્લેટફોર્મ પરની દરેક સુવિધા**

**કેટલું ચાલે છે, ગણેલું**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**માઉસ, ટ્રેકપેડ અને પેન**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad અને Android ફોન તથા ટેબ્લેટ કમ્પ્યુટરની જેમ માઉસ કે ટ્રેકપેડ લે છે; iPhone માત્ર AssistiveTouch સેટિંગથી પોઇન્ટર બતાવે છે. સ્રોત: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**ટચસ્ક્રીન**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

ટચસ્ક્રીન Mac નવેમ્બર 2026 થી વેચાય છે તેથી macOS અહીં છે; બીજા Mac પર આ હરોળ માટે Sidecar થી જોડેલો iPad જોઈએ. સ્રોત: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**કીબોર્ડ, લખાણ અને ક્લિપબોર્ડ**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

ઍપની અંદરના શૉર્ટકટ હાર્ડવેર કીબોર્ડ વાળા iPhone, iPad અને Android પર પણ ચાલે છે. બીજી ઍપ આગળ હોય ત્યારે ચાલતા ગ્લોબલ શૉર્ટકટ ડેસ્કટોપ સિસ્ટમ માટે છે: iOS પર તેના માટે કોઈ કૉલ અમને મળ્યો નથી અને Android પર માત્ર ઍક્સેસિબિલિટી સેવા બીજી ઍપની કી જુએ છે. સ્રોત: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**ફોર્મ ફીલ્ડ**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**સ્ક્રોલિંગ અને લેઆઉટ**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**મેનુ, ડાયલૉગ અને પૉપઅપ**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**તૈયાર ઘટકો**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**દેખાવ, મીડિયા અને એનિમેશન**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**ઍક્સેસિબિલિટી અને ભાષાઓ**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**ઘટકો**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**સિગ્નલ અને સ્ટેટ**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**અસિંક કામ અને ટાઇમર**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**પેજ અને રાઉટિંગ**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**વેબ પેજ**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**સર્વર ફંક્શન**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**કમ્પ્યુટર કે ફોન પરની ઍપ**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad અને Android પણ એક ઍપની અનેક વિન્ડો ખોલે છે અને iPadOS 26 ઍપને મેનુ બાર આપે છે. કંપનમાં વેબ Vibration API (બધા બ્રાઉઝરમાં નથી), Mac ટ્રેકપેડ અને સપોર્ટ કરતાં Windows સાધનો આવે છે. સ્રોત: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**ડેવલપર સાધનો**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**ઇન્ફ્રાસ્ટ્રક્ચર: ચલાવવું અને ગોઠવવું**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**ઇન્ફ્રાસ્ટ્રક્ચર: સ્ટોરેજ, ડેટાબેઝ, કતાર અને AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**ઇન્ફ્રાસ્ટ્રક્ચર: એક જ પ્રદાતા પાસેની વસ્તુઓ**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**સાઇન-ઇન, ખાતાં અને ક્લાઉડ સેવ**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a એટલે પ્રદાતાના દસ્તાવેજમાં આવી સેવા નથી. GitHub, Amazon અને X યુઝર ID token આપતા નથી, તેથી કોણે સાઇન ઇન કર્યું તે Rattle તેમની API ને પૂછે છે. પ્રોગ્રામમાંથી પરવાનગી રદ કરવાનો રસ્તો Amazon અને LinkedIn એ દસ્તાવેજમાં આપ્યો નથી. આ કામ #70 માં ટ્રેક થાય છે. સ્રોત: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**ચિપ, Python અને PyTorch: કમ્પાઇલ અને રન**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

ટૂંકા શબ્દો Rattle વાપરવાનું છે તે ઉત્પાદકનાં પોતાનાં સાધનો છે. Python અને PyTorch ચિપ નથી: તેમાં લખેલા કોડ સુધી તે જ વસ્તુ કેવી રીતે પહોંચે તે તેમની કૉલમ કહે છે. RISC-V પ્રોસેસર છે, તેથી પ્રોગ્રામ તેના પર સીધો ચાલે છે અને કંઈ કોપી થતું નથી. આ કામ GPU માટે #22, TPU, Trainium અને Inferentia માટે #24, RISC-V માટે #14 અને Python તથા PyTorch માટે #26 માં ટ્રેક થાય છે. સ્રોત: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**ચિપ, Python અને PyTorch: ગણિત, મોડેલ અને અનેક ચિપ**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium અને Inferentia પોતાનો ઇન્સ્ટ્રક્શન સેટ પ્રકાશિત કરતાં નથી, તેથી Rattle StableHLO અને તેમના કમ્પાઇલર દ્વારા પહોંચે છે. સ્રોત: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**ચિપ, Python અને PyTorch: સાધનો, ટેસ્ટ અને પુરાવા**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

ઉત્પાદકોનાં કમ્પાઇલર, ડ્રાઇવર અને ચિપ પર ભરોસો રાખ્યો છે, સાબિત કર્યાં નથી.

**આખા સ્ટેકમાં**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**ભાષા: દરેક સુવિધા**

**પૂર્ણ**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**કામ ચાલુ**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**આયોજનમાં નથી**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**સ્ટાન્ડર્ડ લાઇબ્રેરી: દરેક સુવિધા**

**પૂર્ણ**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**કામ ચાલુ**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**કમ્પાઇલર: દરેક સુવિધા**

**પૂર્ણ**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**કામ ચાલુ**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**આયોજનમાં નથી**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**પુરાવા: દરેક સુવિધા**

**પૂર્ણ**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**કામ ચાલુ**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**સાધનો: દરેક સુવિધા**

**પૂર્ણ**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**કામ ચાલુ**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**બેકએન્ડ અને સર્વર: દરેક સુવિધા**

**પૂર્ણ**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**કામ ચાલુ**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**ક્લાઉડ અને ઇન્ફ્રાસ્ટ્રક્ચર: દરેક સુવિધા**

**પૂર્ણ**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**કામ ચાલુ**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, એક્સેલરેટર અને Python: દરેક સુવિધા**

**પૂર્ણ**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**કામ ચાલુ**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## ક્યાં મદદ કરી શકાય

| ક્ષેત્ર | ઉદાહરણો | Rattle બિલ્ડ જોઈએ? |
|---|---|---|
| દસ્તાવેજો | ટાઇપો, અસ્પષ્ટ પગલાં, માર્ગદર્શિકામાં વધુ ઉદાહરણો | ના |
| AnTT સાધનો | `antt-lsp`, ફોર્મેટર, ભૂલ સંદેશા | ના, AnTT Cargo વડે બિલ્ડ થાય છે |
| Mac | AnTT Apple silicon પર બિલ્ડ અને કેશ થાય છે: [કેવી રીતે](../../antt/docs/building-on-macos.md) | ના |
| પુરાવા અને ઉદાહરણો | [ઉદાહરણોમાં](../../rattle/examples) નવા ચકાસેલા પ્રોગ્રામ | હા |
| કમ્પાઇલર અને લાઇબ્રેરી | ડાયગ્નોસ્ટિક્સ, કરાર વાળાં લાઇબ્રેરી ફંક્શન | હા |
| સંશોધન | નીચેના [ખુલ્લા પ્રશ્નો](../../README.md#open-questions) | પહેલાં issue ખોલો |

Mac પર [AnTT](../../antt/docs/building-on-macos.md) થી શરૂ કરો: તે આશરે દસ મિનિટમાં બિલ્ડ થાય છે. સંપૂર્ણ Rattle કમ્પાઇલર x86-64 Linux પર બિલ્ડ થાય છે અને કલાકો લે છે; Mac પર x86-64 Linux વર્ચ્યુઅલ મશીન કામ આવે છે. લક્ષ્ય: Linux, macOS, Windows, iOS, Android, વેબ, ARM64, RISC-V અને GPU. [રોડમેપમાં](../../ROADMAP.yaml) દરેક માટે ટ્રેકિંગ issue છે.

## અમે કેવી રીતે કામ કરીએ છીએ

- કોણે કે શેણે લખ્યું તે ગમે તે હોય, દરેક યોગદાન આવકાર્ય છે. LLM એ મદદ કરી હોય તો જણાવો. PR ટેમ્પલેટ પૂછે છે.
- તમારી PR ની જવાબદારી તમારી. તે સમજાવવા તૈયાર રહો.
- AnTT પુરાવા તપાસે છે, તેથી પાસ થતો પુરાવો ગમે તે રીતે લખ્યો હોય તે માન્ય છે.
- [ભરોસાના પાયાના](../../CONTRIBUTING.yaml) ફેરફારની માણસ કાળજીથી સમીક્ષા કરે છે, કારણ કે ત્યાંની ભૂલ ખોટા પુરાવા પાસ થવા દઈ શકે.
- સૌજન્ય રાખો. અહીં ઘણા લોકો ઔપચારિક ચકાસણીમાં નવા છે. અમે શું જોવા માગીએ, શું ટાળવું અને કંઈ ખોટું થાય તો કેવી રીતે જણાવવું તે અમારા [કોમ્યુનિટી નિયમો](../../.github/CODE_OF_CONDUCT.md) કહે છે.

---

*આ README નો બાકીનો ભાગ મૂળ પ્રોજેક્ટમાંથી આવે છે અને Anthropic એ પ્રકાશિત કર્યા મુજબ Rattle નું વર્ણન કરે છે.*

> [!WARNING]
> Rattle નું સુરક્ષા ઓડિટ થયું નથી, તેથી અવિશ્વસનીય કે દૂષિત કોડ ચલાવવા કે ચકાસવા તેનો ઉપયોગ ન કરો.

Rattle ડિપેન્ડન્ટ ટાઇપ વાળી Rust જેવી ભાષા છે, આ લક્ષ્યો સાથે:

- **સાચાપણું**: લક્ષ્ય પ્રોસેસર પરના એક્ઝિક્યુટેબલ બાઇટ્સ સુધી સામાન્ય હેતુના પ્રોગ્રામની એન્ડ-ટુ-એન્ડ ચકાસણી Rattle શક્ય બનાવે છે. તે મૂળભૂત રીતે મેમરી સલામતી આવરે છે, પણ મોટી સિસ્ટમના ફંક્શનલ સાચાપણાના પુરાવા સુધી વિસ્તરે છે અને પર્યાવરણ વિશેની ધારણાઓ સ્પષ્ટ કરે છે.
- **ઝડપી કમ્પાઇલેશન**: Rattle નું લક્ષ્ય Rust કરતાં 10 ગણા ઝડપી debug બિલ્ડ અને ઇન્ક્રિમેન્ટલ મોડમાં એડિટથી binary સુધી 100ms થી ઓછા સમયના ઝડપી ઇન્ક્રિમેન્ટલ બિલ્ડ છે.
- **ઝડપી binary**: Rattle Rust જેટલી જ અભિવ્યક્ત છે અને OS kernel તથા ડ્રાઇવરથી લઈ ભાષા રનટાઇમ અને વિતરિત સિસ્ટમ સુધીના લો-લેવલ સિસ્ટમ્સ પ્રોગ્રામિંગને અનુકૂળ છે. તેનો LLVM O3 સાથે સ્પર્ધા કરતો, સંપૂર્ણ ચકાસાયેલો, પોતે કમ્પાઇલ થયેલો O3 બેકએન્ડ છે.

મજબૂત સાચાપણાની ખાતરી અને પ્રમાણમાં નાના ભરોસાના પાયા વાળા ઊંચા પર્ફોર્મન્સના પ્રોગ્રામ બનાવી શકાય તે માટે અમે Rattle બનાવીએ છીએ. તેની ડિઝાઇન મોટા કોડબેઝ અને મોડેલની બુદ્ધિ સાથે વિસ્તરવી જોઈએ; વધુ હોશિયાર મોડેલ વધુ જટિલ અમલીકરણના પુરાવા આપમેળે બનાવવામાં મદદ કરશે. LLM ઘણો કોડ લખે તે યુગમાં સાચા અને સુરક્ષિત સોફ્ટવેર માટે ઔપચારિક પ્રોગ્રામ ચકાસણી ચાવીરૂપ ટેકનોલોજી છે એમ અમે માનીએ છીએ.

આ રિપોઝિટરીમાં થોડા મુખ્ય ભાગ છે:

| ડિરેક્ટરી | સામગ્રી |
|---|---|
| [`rattle/`](../../rattle/README.md) | Rattle ભાષા: કમ્પાઇલર, પ્રોગ્રામ લૉજિક, સ્ટાન્ડર્ડ લાઇબ્રેરી અને ઉદાહરણો |
| [`antt/`](../../antt/README.md) | AnTT, કરાર અને પુરાવા લખવાની ડિપેન્ડન્ટ ટાઇપ થિયરી અને પ્રૂફ આસિસ્ટન્ટ |
| [`x86-model/`](../../x86-model/README.md) | Lean અને AnTT માં x86 પ્રોસેસર અને Linux પ્રોસેસનું ઔપચારિક મોડેલ |

## ઝલક

Rattle ફંક્શન સાથે AnTT માં લખેલા `requires` અને `ensures` કરાર જોડાય છે. દા.ત., આ [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) ઍક્સેસમાં બાઉન્ડ્સ ચેક નથી, કારણ કે દરેક કૉલર ઇન્ડેક્સ હદમાં હોવાનું સાબિત કરે છે.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

કમ્પાઇલરના વચલા રૂપ MIR પર Rattle નું સંપૂર્ણ વ્યાખ્યાયિત ઔપચારિક સિમેન્ટિક્સ છે અને ફંક્શન કરાર તેના MIR પરની પુરાવાની જવાબદારીઓ બને છે. પછી કમ્પાઇલર ચકાસાયેલા બેકએન્ડ વડે MIR ને x86 Linux એક્ઝિક્યુટેબલમાં ફેરવે છે, જે દરેકે મૂળ પ્રોગ્રામનું સિમેન્ટિક્સ જાળવ્યું છે તે સાબિત કરવું પડે છે. સપાટીની ભાષાનું વ્યાખ્યાયિત સિમેન્ટિક્સ હજી ન હોવાથી Rattle સોર્સ કોડથી MIR સુધીના અનુવાદ પર ભરોસો રાખ્યો છે. 

કમ્પાઇલર પોતે [સીધું AnTT થી બૂટસ્ટ્રેપ થાય છે](../../rattle/README.md#bootstrapping). વધુ વિગત [થ્રેટ મોડેલમાં](../../rattle/docs/THREAT_MODEL.md).

## ડેમો

### Rattle

- નાની એક્સપ્રેશન ભાષાથી x86 એક્ઝિક્યુટેબલ સુધીનું [ચકાસાયેલું કમ્પાઇલર](../../rattle/examples/exprc/README.md). તેનો સ્પેક માત્ર એક ઇન્ટરપ્રિટર છે અને પ્રમેય એક લીટીનો: નીકળેલા બાઇટ્સ Linux લોડ કરીને ચલાવે ત્યારે ઇન્ટરપ્રિટર આપે તે જ છાપે છે.
- અમારાં શરૂઆતનાં માપમાં સૌથી ઝડપી બિન-ચકાસાયેલી libdeflate લાઇબ્રેરી કરતાં આશરે 1.5 ગણી ઝડપે આખી ફાઇલ ખોલતી [ચકાસાયેલી zlib](../../rattle/examples/zlib/README.md). ત્રણ અમલીકરણ એ જ 500 લીટીનો સ્પેક પૂરો કરે છે અને inline AVX-512 assembly પણ સાબિત છે.
- વાસ્તવિક સંખ્યાઓ પરના ભૌતિકશાસ્ત્રથી ફ્લોટિંગ પોઇન્ટ, SIMD અને થ્રેડ સુધી સાબિત [ચકાસાયેલો રે ટ્રેસર](../../rattle/examples/ray_tracer/README.md). તેનો સ્પેક રેન્ડરિંગ સમીકરણ તરફ અભિસરે છે તે સાબિત છે અને લાખો આકારો પર અમલીકરણ ઔદ્યોગિક રે ટ્રેસર સાથે સ્પર્ધા કરે છે (પ્રાથમિક પરિણામ).

### AnTT

- AnTT લાઇબ્રેરી તરીકે [Lean ની લગભગ આખી Mathlib](../../antt/mathlib/README.md): 230,000 થી વધુ પ્રમેય, અનુવાદિત અને તપાસેલા.
- Levent Alpöge અને Claude ના પુરાવા પર આધારિત [સામાન્યીકૃત રીમાન પરિકલ્પનાનો Lean પુરાવો](../../antt/mathlib/README.md), 1.4 GB AnTT પ્રૂફ ટર્મમાં ફેરવીને તપાસ્યો. તમારા Rattle પ્રોગ્રામ ચકાસતો એ જ ચેકર સંશોધન ગણિત સુધી વિસ્તરે છે. આ પુરાવાની હજી પીઅર સમીક્ષા થઈ નથી તે ધ્યાનમાં રાખો.

### x86 પ્રોસેસરનું ઔપચારિક મોડેલ

- [મોડેલ પર Linux બૂટ થાય છે](../../x86-model/x86-examples/README.md), રીસેટથી shell સુધી ચાર પ્રોસેસર પર. તે વર્ચ્યુઅલ મશીનમાં બીજું Linux પણ બૂટ કરી શકે છે. મોડેલ (Lean માં) ચલાવી શકાય તેવું અને સાચા kernel માટે પૂરતું સંપૂર્ણ છે.
- GCC, Python, JIT સાથે Java, nginx અને Doom જેવી [સંપૂર્ણ યુઝર એપ્લિકેશન ચાલે છે](../../x86-model/x86-examples/README.md). Lean પણ મોડેલ પર ચાલે છે અને તેના પર ચાલતાં ચાલતાં મોડેલ વિશેના પુરાવા તપાસે છે.
- Rattle આવૃત્તિની સાથે [Lean માં નાની એક્સપ્રેશન ભાષા માટેનું ચકાસાયેલું કમ્પાઇલર](../../x86-model/x86-demo/README.md) મોડેલ પર પ્રોગ્રામ કેવી રીતે સાબિત કરવા તે બતાવે છે.

## શરૂઆત

- Rattle પ્રોગ્રામ લખવા [કમ્પાઇલર બિલ્ડ કરો](../../rattle/README.md#building-from-source) અને [માર્ગદર્શિકા](../../rattle/docs/GUIDE.md) વાંચો.
- AnTT શીખવા [ટ્યુટોરિયલ](../../antt/docs/primer.md) વાંચો.
- AI મોડેલ સાથે કામ કરવા તેને [skills](../../skills) આપો. તે Agent Skills ફોર્મેટમાં છે, તેથી તમારા સાધનના skills ફોલ્ડરમાં કોપી કરી શકાય.
- x86 પ્રોસેસર મોડેલ પર binary ચલાવવા [બિલ્ડ ગાઇડ](../../x86-model/README.md#building) અનુસરો અને [ઉદાહરણ એપ્લિકેશન](../../x86-model/x86-examples/README.md) જુઓ.

## સુરક્ષા બાબતો

[થ્રેટ મોડેલ](../../rattle/docs/THREAT_MODEL.md) ભરોસાનો પાયો અને જાણીતી ખામીઓ નોંધે છે. [AnTT README](../../antt/README.md#trusted-base) ચેકરનો ભરોસાનો પાયો સમજાવે છે.

- AnTT અને Rattle માં જાણીતી ખામીઓ છે અને હજી હોઈ શકે. બંને પ્રોડક્શનમાં ન વાપરો.
- Rattle બૂટસ્ટ્રેપ ટૂલચેઇન AnTT પર આધારિત છે; AnTT ચકાસાયેલું નથી અને તે જ Rust ટૂલચેઇન વાપરે છે. Rattle કમ્પાઇલર વિશેના પ્રમેય `rattle` એક્ઝિક્યુટેબલને ચોક્કસ લાગુ પડતા નથી, કારણ કે તે AnTT અને musl ને સ્ટેટિક લિંક કરે છે.
- અમારા પુરાવા x86 અને Linux ના મોડેલ પર અટકે છે; સાચી સિસ્ટમ સાથે તેનો મેળ ટેસ્ટ થયો છે, સાબિત નથી. મોડેલ પર્યાવરણ વિશે ધારણાઓ કરે છે અને ચાલતી વખતે કોઈ તેમને તપાસતું નથી. દા.ત., તે ધારે છે કે પ્રોસેસર અને kernel માં બગ નથી, કોઈ ડિબગર જોડાયેલું નથી અને કોઈ (પ્રોગ્રામ પોતે પણ) `/proc` દ્વારા તેની મેમરીમાં લખતું નથી. [થ્રેટ મોડેલનો સારાંશ](../../rattle/docs/THREAT_MODEL.md#the-machine) અને [Linux](../../x86-model/x86-user/docs/CLAIM.md) તથા [પ્રોસેસર](../../x86-model/x86/docs/CLAIM.md) ની પૂરી ધારણા યાદીઓ જુઓ.
- તપાસ શત્રુતાભરી બિલ્ડ ફાઇલો કે દૂષિત કેશ સામે રક્ષણ આપતી નથી. જેમના પર ભરોસો ન હોય તેવા લોકો કે કામ સાથે AnTT કે Bazel કેશ ન વહેંચો.
- પુરાવા વિના બનેલા પ્રોગ્રામ વિશે Rattle કોઈ ખાતરી આપતું નથી.
- `tools` અને `tests` ફોલ્ડરની સ્ક્રિપ્ટ માત્ર ભરોસાપાત્ર ઇનપુટ માટે છે.

## ખુલ્લા પ્રશ્નો

- **ઇફેક્ટ**: ફંક્શન કયા સિસ્ટમ કૉલ કરે, panic થઈ શકે કે ન પણ અટકે તે કરાર કહી શકે છે, પણ દરેક દાવાની અલગ વ્યવસ્થા છે. ભાષામાં ઇફેક્ટ સિસ્ટમ તેમને એક કરી શકે?
- **કરારની વાંચનક્ષમતા**: AnTT ન જાણનાર માટે કરાર વાંચી શકાય તેવા કેવી રીતે બનાવવા? ઔપચારિક પદ્ધતિ અપનાવાય તે માટે “સફળતાનો ખાડો” કેવી રીતે રચવો?
- **stack અને heap ઓવરફ્લો ક્રેશ ન હોવાનો પુરાવો**: Rattle સિમેન્ટિક્સ ઓવરફ્લો મોડેલ કરે છે પણ હજી નકારતું નથી. કરારમાં અને ઑપ્ટિમાઇઝિંગ બેકએન્ડ સુધી સંસાધન મર્યાદા કેવી હોવી જોઈએ?
- **લાઇવનેસ અને અચળ સમય સાબિત કરવા**: સમાપ્તિ સાબિત કરી શકાય છે, પણ લાઇવનેસ કે ટાઇમિંગ અને સાઇડ ચેનલના સુરક્ષા ગુણધર્મ નહીં.
- **FFI પુરાવો**: C ના કૉલ axiom તરીકે જાહેર કરેલા કરાર લે છે અને બનેલા એક્ઝિક્યુટેબલને કોઈ પ્રમેય આવરતો નથી. ભાષાઓ વચ્ચેના પ્રમેય સહેલાઈથી જોડી શકાય?
- **kernel વિકાસ માટે Rattle**: ઊંચી ખાતરીના kernel માટે Rattle યોગ્ય છે, પણ તેને ફ્રીસ્ટેન્ડિંગ લક્ષ્ય, હાર્ડવેર મોડેલ અને કૉલિંગ કન્વેન્શન ન પાળતા assembly સ્ટબ જોઈશે.
- **વધુ લક્ષ્ય**: અનેક આર્કિટેક્ચર અને ઓપરેટિંગ સિસ્ટમ માટે લાઇબ્રેરી crates કેવી રીતે સાબિત કરવા? હાલ માત્ર glibc વિનાના x86-64 Linux ને સપોર્ટ છે.
- **ચકાસણીનો વિસ્તાર**: આજે Rattle એક Linux યુઝર પ્રોસેસ ચકાસે છે. મોટી વિતરિત સિસ્ટમ વિશેના પ્રમેય સુધી કેવી રીતે વિસ્તરવું?
- **ધીમે ધીમે અપનાવવું**: હાલના Rust crate ગ્રાફમાં અને JavaScript, JVM, .NET જેવી બીજી ઇકોસિસ્ટમમાંથી Rattle ને તબક્કાવાર લાવવું સહેલું કેવી રીતે કરવું?
- **ટૂલચેઇન અને પેકેજ સંચાલન**: આજે Rattle Bazel ચલાવતા monorepo જેવી ગોઠવણ ધારે છે અને પેકેજ રજિસ્ટ્રી આપતું નથી.

## ઋણસ્વીકાર

પ્રોગ્રામિંગ ભાષા સમુદાયના દાયકાઓના કામ પર Rattle ઊભું છે. અમે ખાસ ઋણી છીએ:

- **Rust**: Rattle નો સિન્ટેક્સ, ટાઇપ સિસ્ટમ, MIR અને સ્ટાન્ડર્ડ લાઇબ્રેરી Rust ને અનુસરે છે અને અમારો બોરો ચેકર Polonius ને. અમારી pinning ડિઝાઇન withoutboats ના લેખો, ખાસ કરીને Pinned Places (withoutboats, 2024) પર આધારિત છે.
- **RustBelt અને તેના વારસ**: અમારું પ્રોગ્રામ લૉજિક Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) અને તેના વિસ્તરણ (Gäher et al., OOPSLA 2026) તથા Nola (Matsushita et al., PLDI 2025) પર બનેલું છે.
- **સિમેન્ટિક્સ**: MIR સિમેન્ટિક્સ MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) અને VIP (Lepigre et al., POPL 2022) પાસેથી લે છે.
- **સમાપ્તિ અને ડેડલૉક-મુક્તિ**: અમે Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) અને Ghost Signals (Reinhard et al., CAV 2021) અનુસરીએ છીએ.
- **ચકાસાયેલું કમ્પાઇલેશન**: અમારા બેકએન્ડ પુરાવા CompCert (Leroy, CACM 2009) અને Concurrent CompCert (Cuellar et al., Princeton TR 2020) નાં લખાણ તથા Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022) ને અનુસરે છે.
- **કમ્પાઇલર અને રનટાઇમ**: generics ની રીત Swift પાસેથી, ઘણાં ઑપ્ટિમાઇઝેશન LLVM પાસેથી, ડેટા-કેન્દ્રિત કમ્પાઇલર ડિઝાઇન Zig પાસેથી અને અલોકેટર ડિઝાઇન Mimalloc (Leijen et al., APLAS 2019) પાસેથી લીધી છે.
- **ટાઇપ થિયરી**: AnTT હાયર ઇન્ડક્ટિવ ટાઇપ (Cavallo et al., POPL 2019) સાથે Cartesian cubical ટાઇપ થિયરી (Angiuli et al., MSCS 2021) અમલમાં મૂકે છે. તે cooltt, redtt, Agda અને András Kovács ના cctt તથા smalltt પાસેથી લે છે; તેની લાઇબ્રેરી Lean અને Mathlib ને અનુસરે છે.
- **પ્રોસેસર અને મેમરી મોડેલિંગ**: x86 પ્રોસેસરનું વર્ણન કરતું પ્રમાણભૂત નૉન-ડિટર્મિનિસ્ટિક ઑપરેશનલ સિમેન્ટિક્સ અમે અમલમાં મૂકીએ છીએ. ઇન્સ્ટ્રક્શન સિમેન્ટિક્સ Intel અને AMD મેન્યુઅલ તથા અવલોકિત પ્રયોગ ડેટાના સંશ્લેષણમાંથી આવે છે, Stratified Synthesis (Heule et al., PLDI 2016) ની જેમ. અમે x86-TSO મેમરી મોડેલ (Sewell et al., CACM 2010) અમલમાં મૂકીએ છીએ.

પૂરી યાદીઓ [Rattle સંબંધિત કામ](../../rattle/RELATED_WORK.md), [AnTT સંદર્ભો](../../antt/docs/sources.md) અને [સૂચનાઓ](../../NOTICE) માં છે.

## આભાર

Open Rattle ને ટેકો આપવા બદલ [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) અને [Latchkey](https://latchkey.dev) નો આભાર.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## લાયસન્સ

Copyright 2026 Anthropic PBC

`NOTICE` કે ડિરેક્ટરીની લાયસન્સ ફાઇલ બીજું ન કહે ત્યાં કોડ [Apache 2.0 લાયસન્સ](../../LICENSE) હેઠળ છે. [`NOTICE`](../../NOTICE) બીજાના કામની સૂચનાઓ આપે છે.
