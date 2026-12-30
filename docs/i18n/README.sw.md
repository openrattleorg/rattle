# Open Rattle: Rattle huria unayoweza kuchangia

<!-- intro:start -->
Open Rattle ni tawi huria la jumuiya la Rattle, lugha ya programu kama Rust ambayo programu zake hubeba uthibitisho unaokaguliwa na mashine.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Wafadhili:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Kuwa mfadhili →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Karibu!** Open Rattle ni tawi huria la jumuiya la [Rattle](https://github.com/anthropics/rattle), lugha kama Rust kutoka Anthropic ambayo programu zake huja na uthibitisho unaokaguliwa na mashine. Mradi asilia ni onyesho la awali la utafiti lisilopokea michango. Sisi tunapokea: kutoka kwa watu, mawakala wa AI, na watu wanaofanya kazi na mawakala. Tovuti: [openrattle.org](https://openrattle.org/). Gumzo: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Vifurushi: [crates.openrattle.org](https://crates.openrattle.org/) vimeorodheshwa; yeyote anaweza [kuchapisha chake](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Ufadhili umehakikishwa: Open Rattle ni endelevu kikamilifu kwa miaka miwili ijayo.** Kila pull request hukaguliwa na kuamuliwa ndani ya saa 24.

**Umepata tundu la usalama au uthibitisho wa uongo unaopita? [Uripoti hapa kwa faragha](https://github.com/openrattleorg/rattle/security/advisories/new).** Akaunti yoyote ya GitHub inaweza kutuma ripoti, na huhitaji kutuuliza kwanza. Watunzaji tu ndio wanaouona. Usifungue suala la umma kwa ajili yake.

Jisikie huru kutuma suala au pull request yoyote. Hatumpigi marufuku yeyote kwa kosa la kweli, ila kwa msimbo wenye nia mbaya ya makusudi tu. Tunaunganisha mengi yanayokuja na tunakwenda haraka, hivyo michango hukusanyika haraka hapa. Maelezo ya watunzaji (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` na `reviews/`) ni ya umma, hivyo AI yako inaweza kujifunza kutoka kwayo. Anthropic na OpenAI wana programu zinazowapa wachangiaji wa chanzo huria mipango ya Claude na Codex bila malipo: kazi yako hapa inaweza kuunga mkono maombi yako.

**Kabla ya kufungua pull request, endesha ukaguzi:** fanya commit, endesha `python3 tools/check.py`, rekebisha inachoripoti, na bandika mstari inaouchapisha kwenye maelezo ya PR: unatangaza kuwa ukaguzi wako ni wa kijani. Bila huo, au ukiwa na matokeo mekundu, CI haiendeshwi, PR haiwezi kuunganishwa na boti huirudisha. Amri huchagua ukaguzi kulingana na ulichobadilisha na kuchapisha kile kompyuta yako haikuweza kuendesha. Makosa ya kweli ni sawa, kwa sababu hayatapita: CI hukagua kila pull request tena na hakuna kinachounganishwa hadi kila ukaguzi upite. Mmoja ukishindwa, wewe au AI yako mnaurekebisha na kutuma tena; watunzaji hawaurekebishi kwa niaba yako. Mtunzaji mkuu huendesha CI kwenye pull request zinazogusa kiini, na kuzikagua.

> [!NOTE]
> Open Rattle haihusiani na wala haijaidhinishwa na Anthropic. “Rattle” ni jina la mradi asilia wa Anthropic. Tawi hili linaendeshwa na wachangiaji wake, na mabadiliko yetu kwenye faili asilia yamo katika historia ya Git.

## Anzia hapa

| Wewe ni | Anza na |
|---|---|
| Mgeni kwa Rattle | [Mwongozo](../../rattle/docs/GUIDE.md), kisha [mafunzo ya AnTT](../../antt/docs/primer.md) |
| Unatafuta cha kufanya | Tazama [ROADMAP.yaml](../../ROADMAP.yaml) kwa mpangilio, na [pull request zilizo wazi](https://github.com/openrattleorg/rattle/pulls) ili kazi isirudiwe |
| Tayari kuchangia | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): jinsi badiliko linavyoingia |
| Unatafuta lengo kubwa | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, wavuti, RISC-V, ARM64, GPU |
| Jinsi maamuzi yanavyofanywa | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) na [MAINTAINERS](../../MAINTAINERS) |
| Wakala wa AI (au unayemwongoza) | [AGENTS.md](../../AGENTS.md) na [ujuzi](../../skills), kisha CONTRIBUTING.yaml |
| Una PR ya mradi asilia | Ifungue hapa. Tutaikagua kwa furaha |
| Umepata tundu la usalama | [Ripoti kwa faragha](https://github.com/openrattleorg/rattle/security/advisories/new), huhitaji kuuliza kwanza |
| Una swali au wazo | [Fungua suala](https://github.com/openrattleorg/rattle/issues/new) |

### Ramani ya hazina

- **Msimbo:** [`rattle/`](../../rattle/README.md) ina lugha, kompaila na maktaba ya kawaida; [`antt/`](../../antt/README.md) ni kikagua uthibitisho; [`stack/`](../../stack/README.md) ni rafu ya programu za wavuti. Faharasa yake ya crates inaonyesha kazi ya kila moja na tegemezi zake.
- **Nyaraka:** [Miongozo ya lugha](../../rattle/docs/GUIDE.md) imo katika `rattle/docs/`. [`docs/`](../../docs/templates/project-yaml/README.md) ya mzizi ina violezo vya YAML vya mradi; [`stack/docs/`](../../stack/docs/README.md) ni zana inayozalisha kurasa za API.
- **Hali:** Anza na [faharasa ya crates](../../stack/README.md) au [usaidizi wa majukwaa](../../README.md#platform-support) kuona kinachofanya kazi sasa. [PLAN](../../PLAN.yaml) inaorodhesha malengo ya sasa, [TODO](../../TODO.yaml) kazi mahususi zilizo wazi, na [ROADMAP](../../ROADMAP.yaml) malengo ya muda mrefu ya majukwaa.

## Ijaribu kwa dakika kumi

AnTT, kikagua uthibitisho, inajengwa kwa Cargo kwenye Linux na Mac za Apple silicon. Unahitaji Git na [rustup](https://rustup.rs); uendeshaji wa kwanza wa `cargo` unasakinisha mnyororo wa zana uliobainishwa.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Amri ya mwisho inakagua maktaba ya kawaida ya AnTT. Mstari wake wa mwisho unapaswa kuripoti matamko mangapi yamekubaliwa, na `0 not`. Sasa unaweza kubadilisha uthibitisho katika `antt/lib` na kuukagua tena. [Kujenga AnTT kwenye macOS](../../antt/docs/building-on-macos.md) ina maelezo, na [mafunzo](../../antt/docs/primer.md) yanafundisha lugha. Kompaila ya Rattle inachukua muda mrefu zaidi kujengwa, kwenye x86-64 Linux: tazama [kujenga kutoka chanzo](../../rattle/README.md#building-from-source).

## Pull request yako ya kwanza

| Hatua | Cha kufanya |
|---|---|
| 1. Chagua kitu kidogo | Kosa la tahajia, hatua isiyo wazi ya nyaraka, au [suala zuri la kuanzia](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork na tawi | Fanya fork ya hazina kwenye GitHub na uunde tawi lenye jina la badiliko |
| 3. Fanya badiliko | Mada moja. Commit, `python3 tools/check.py`, na urekebishe inachoripoti (lazima) |
| 4. Fungua pull request | Kwa `main`. Bandika mstari uliochapishwa kwenye kiolezo na utaje modeli ya AI iliyosaidia |
| 5. Soma majibu | Ukaguzi na maoni hufuata. Rekebisha na utume tena; inaunganishwa kila kitu kikipita |

## Ulinganisho wa Open Rattle

Matawi yote ya Rattle kwa commit zao wenyewe. Kazi ya takwimu katika [`tools/site-stats`](../../tools/site-stats) huhesabu upya na kuchora upya jedwali hili kila baada ya dakika chache; bofya kuona jedwali hilo hilo kwa maandishi.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Tunachoongeza juu ya Rattle asilia

Open Rattle inatokana na [Rattle ya Anthropic](https://github.com/anthropics/rattle) na inahifadhi kila kitu ilicho nacho. Jedwali hili linahesabu vipengele vilivyokamilika kwa zote mbili; limo pia kwenye [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Limehesabiwa kwa orodha zetu za vipengele, vilivyopangwa au la. Mengi tunayoongeza yamejaribiwa, bado hayajathibitishwa.

<!-- original:end -->

## Usaidizi wa majukwaa

Kiasi gani cha Rattle kimekamilika: 25/150 inamaanisha 25 kati ya 150 zimekamilika, na hesabu kamili ni ya kijani. Kila kipengele kina safu yake na vituo vyake vya ukaguzi: majedwali ya UI yanaonyesha kila kubofya, kitufe na menyu kwenye kila jukwaa, na orodha zilizo chini zinataja jaribio la kila kipengele kilichokamilika; [ROADMAP.yaml](../../ROADMAP.yaml) inaeleza viwango vya uthibitisho A1 hadi A3. Majedwali hayo hayo yamo kwenye [openrattle.org](https://openrattle.org/#support). Yote mawili yanajengwa kutoka [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) kwenye `main` na kuifuata yenyewe: kipengele kinageuka kijani dakika chache baada ya pull request iliyokikamilisha kuunganishwa.

<!-- support:start -->

🟢 Imekamilika: vituo vyote vya ukaguzi vimetimizwa · 🟡 Inaandaliwa: 25/150 inamaanisha 25 kati ya 150 zimekamilika · 🔴 Haijapangwa · ⚪ Haihusiki

**Mifumo ya uendeshaji na vichakataji**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Sehemu ya mbele na UI: kila kipengele kwenye kila jukwaa**

**Kiasi gani kinafanya kazi, kikihesabiwa**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Kipanya, padi ya kugusa na kalamu**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad na simu na kompyuta kibao za Android hupokea kipanya au padi ya kugusa kama kompyuta; iPhone inaonyesha kielekezi kupitia mpangilio wa AssistiveTouch tu. Vyanzo: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Skrini ya kugusa**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS imo hapa kwa sababu Mac zenye skrini ya kugusa zinauzwa tangu Novemba 2026; kwenye Mac nyingine safu hizi zinahitaji iPad iliyounganishwa kupitia Sidecar. Vyanzo: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Kibodi, maandishi na ubao wa kunakili**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Njia za mkato ndani ya programu zinafanya kazi pia kwenye iPhone, iPad na Android zenye kibodi halisi. Njia za mkato za jumla, zinazofanya kazi programu nyingine ikiwa mbele, ni za mifumo ya mezani: hatukupata wito wake kwenye iOS, na kwenye Android ni huduma ya ufikivu tu inayoona vitufe vya programu nyingine. Vyanzo: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Sehemu za fomu**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Kusogeza na mpangilio**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Menyu, vidadisi na madirisha ibukizi**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Vijenzi vilivyo tayari**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Mwonekano, midia na uhuishaji**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Ufikivu na lugha**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Vijenzi**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Ishara na hali**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Kazi zisizo sambamba na vipima muda**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Kurasa na uelekezaji**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Ukurasa wa wavuti**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Vitendaji vya seva**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Programu kwenye kompyuta au simu**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad na Android pia hufungua madirisha kadhaa ya programu moja, na iPadOS 26 inazipa programu upau wa menyu. Mtetemo unahusu Vibration API ya wavuti (haimo katika kila kivinjari), padi za kugusa za Mac na vifaa vya Windows vinavyoisaidia. Vyanzo: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Zana za wasanidi**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Miundombinu: endesha na usambaze**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Miundombinu: hifadhi, hifadhidata, foleni na AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Miundombinu: mtoa huduma mmoja tu anazo**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Kuingia, akaunti na hifadhi ya wingu**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a inamaanisha nyaraka za mtoa huduma hazina huduma ya aina hiyo. GitHub, Amazon na X hazitoi tokeni ya kitambulisho cha mtumiaji, hivyo Rattle itauliza API yao ni nani aliyeingia. Amazon na LinkedIn hazijaandika njia yoyote ya kuondoa ruhusa kutoka kwenye programu. Kazi hii inafuatiliwa katika #70. Vyanzo: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Chipu, Python na PyTorch: kusanya na uendeshe**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Maneno madogo yanataja zana za mtengenezaji mwenyewe ambazo Rattle itatumia. Python na PyTorch si chipu: safu wima zake zinasema jinsi jambo hilo hilo linavyofikia msimbo ulioandikwa nazo. RISC-V ni kichakataji, hivyo programu huendeshwa moja kwa moja juu yake na hakuna kinachonakiliwa kwenda kwake. Kazi hii inafuatiliwa katika #22 kwa GPU, #24 kwa TPU, Trainium na Inferentia, #14 kwa RISC-V, na #26 kwa Python na PyTorch. Vyanzo: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Chipu, Python na PyTorch: hesabu, modeli na chipu nyingi**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium na Inferentia hazichapishi seti zao za maelekezo, hivyo Rattle inazifikia kupitia StableHLO na kompaila zao wenyewe. Vyanzo: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Chipu, Python na PyTorch: zana, majaribio na uthibitisho**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Kompaila, viendeshi na chipu za watengenezaji zinaaminiwa, hazijathibitishwa.

**Katika rafu nzima**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Lugha: kila kipengele**

**Imekamilika**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Inaandaliwa**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Haijapangwa**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Maktaba ya kawaida: kila kipengele**

**Imekamilika**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Inaandaliwa**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Kompaila: kila kipengele**

**Imekamilika**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Inaandaliwa**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Haijapangwa**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Uthibitisho: kila kipengele**

**Imekamilika**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Inaandaliwa**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Zana: kila kipengele**

**Imekamilika**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Inaandaliwa**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Sehemu ya nyuma na seva: kila kipengele**

**Imekamilika**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Inaandaliwa**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Wingu na miundombinu: kila kipengele**

**Imekamilika**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Inaandaliwa**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, viongeza kasi na Python: kila kipengele**

**Imekamilika**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Inaandaliwa**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Unapoweza kusaidia

| Eneo | Mifano | Unahitaji kujenga Rattle? |
|---|---|---|
| Nyaraka | Makosa ya tahajia, hatua zisizo wazi, mifano zaidi katika miongozo | Hapana |
| Zana za AnTT | `antt-lsp`, kipanga muundo, ujumbe wa makosa | Hapana, AnTT inajengwa kwa Cargo |
| Mac | AnTT inajengwa na kuhifadhiwa kwenye akiba kwenye Apple silicon: [jinsi](../../antt/docs/building-on-macos.md) | Hapana |
| Uthibitisho na mifano | Programu mpya zilizohakikiwa kati ya [mifano](../../rattle/examples) | Ndiyo |
| Kompaila na maktaba | Uchunguzi wa makosa, vitendaji vya maktaba vyenye mikataba | Ndiyo |
| Utafiti | [Maswali yaliyo wazi](../../README.md#open-questions) hapa chini | Fungua suala kwanza |

Kwenye Mac, anza na [AnTT](../../antt/docs/building-on-macos.md): inajengwa kwa takriban dakika kumi. Kompaila kamili ya Rattle inajengwa kwenye x86-64 Linux na inachukua saa kadhaa; mashine pepe ya x86-64 Linux husaidia kwenye Mac. Malengo ni Linux, macOS, Windows, iOS, Android, wavuti, ARM64, RISC-V na GPU. [Ramani ya kazi](../../ROADMAP.yaml) ina suala la kufuatilia kwa kila moja.

## Jinsi tunavyofanya kazi

- Kila mchango unakaribishwa, bila kujali ni nani au nini kiliuandika. Sema kama LLM ilisaidia. Kiolezo cha PR kinauliza.
- Unawajibika kwa PR yako. Uwe tayari kuieleza.
- AnTT hukagua uthibitisho, hivyo uthibitisho unaopita ni halali bila kujali ulivyoandikwa.
- Mabadiliko kwenye [msingi unaoaminiwa](../../CONTRIBUTING.yaml) hupata ukaguzi makini wa binadamu, kwa sababu kosa moja hapo linaweza kuruhusu uthibitisho wa uongo kupita.
- Uwe mkarimu. Wengi hapa ni wageni katika uthibitishaji rasmi. [Sheria zetu za jumuiya](../../.github/CODE_OF_CONDUCT.md) zinasema tunachopenda kuona, cha kuepuka, na jinsi ya kutuambia jambo linapokwenda vibaya.

---

*Sehemu iliyobaki ya README hii inatoka kwenye mradi asilia, na inaeleza Rattle kama Anthropic ilivyoitoa.*

> [!WARNING]
> Rattle haijakaguliwa kiusalama, kwa hivyo haipaswi kutumika kusambaza au kuhakiki msimbo usioaminika au wenye nia mbaya.

Rattle ni lugha kama Rust yenye aina tegemezi, yenye malengo yafuatayo:

- **Usahihi**: Rattle inawezesha uhakiki wa mwanzo hadi mwisho wa programu za matumizi ya jumla hadi baiti za faili tekelezi kwenye kichakataji lengwa. Inashughulikia usalama wa kumbukumbu kwa chaguo-msingi, lakini inapanuka hadi uthibitisho wa usahihi wa utendaji wa mifumo mikubwa na inaeleza wazi dhana kuhusu mazingira.
- **Ukusanyaji wa haraka**: Rattle inalenga ujenzi wa debug wa haraka mara 10 kuliko Rust na ujenzi wa nyongeza wa haraka, chini ya 100ms kutoka kuhariri hadi binary katika hali ya nyongeza.
- **Binary za haraka**: Rattle ina uwezo wa kujieleza kama Rust na inafaa uandishi wa mifumo wa kiwango cha chini, kuanzia kernel za OS na viendeshi hadi runtime za lugha na mifumo iliyosambazwa. Ina mfumo wa nyuma wa O3 uliohakikiwa kikamilifu na uliojikusanya wenyewe, unaoshindana na LLVM O3.

Tunajenga Rattle ili kuwezesha uundaji wa programu za matumizi ya jumla zenye utendaji wa juu, zenye dhamana imara za usahihi na msingi unaoaminiwa ulio mdogo kiasi. Usanifu wake unapaswa kukua pamoja na hazina kubwa za msimbo na akili ya modeli, ambapo modeli zenye akili zaidi husaidia kufanya kimashine uthibitisho wa utekelezaji unaozidi kuwa changamano. Tunaamini uhakiki rasmi wa programu ni teknolojia muhimu kwa programu sahihi na salama huku LLM zikiandika msimbo mwingi.

Hazina hii ina vitu vikuu kadhaa:

| Saraka | Yaliyomo |
|---|---|
| [`rattle/`](../../rattle/README.md) | Lugha ya Rattle: kompaila, mantiki ya programu, maktaba ya kawaida na mifano |
| [`antt/`](../../antt/README.md) | AnTT, nadharia ya aina tegemezi na msaidizi wa uthibitisho ambamo mikataba na uthibitisho huandikwa |
| [`x86-model/`](../../x86-model/README.md) | Modeli rasmi ya vichakataji vya x86 na michakato ya Linux katika Lean na AnTT |

## Muhtasari

Vitendaji vya Rattle vimewekewa mikataba ya `requires` na `ensures` iliyoelezwa katika AnTT. Kwa mfano, ufikiaji huu wa [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) hauna ukaguzi wa mipaka, kwa sababu kila anayeuita anathibitisha kuwa faharasa imo ndani ya mipaka.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle ina semantiki rasmi iliyofafanuliwa kikamilifu juu ya MIR yake, uwakilishi wa kati wa kompaila, na mikataba ya vitendaji inainuliwa kuwa wajibu wa uthibitisho juu ya MIR yake. Kisha kompaila inashusha MIR hadi faili tekelezi za x86 Linux kupitia mfumo wa nyuma uliohakikiwa, ambapo kila mmoja lazima athibitishe anahifadhi semantiki ya programu chanzo. Kwa kuwa lugha ya juu bado haina semantiki iliyofafanuliwa, utafsiri wa msimbo chanzo wa Rattle kuwa MIR unaaminiwa. 

Kompaila yenyewe [imeanzishwa moja kwa moja kutoka AnTT](../../rattle/README.md#bootstrapping). Tazama zaidi katika [modeli ya vitisho](../../rattle/docs/THREAT_MODEL.md).

## Maonyesho

### Rattle

- [Kompaila iliyohakikiwa](../../rattle/examples/exprc/README.md) kutoka lugha ndogo ya misemo hadi faili tekelezi za x86. Ubainishaji wake ni mkalimani tu, na nadharia yake ni mstari mmoja: Linux inapopakia na kuendesha baiti zilizotolewa, inachapisha kile mkalimani anachorudisha.
- [zlib iliyohakikiwa](../../rattle/examples/zlib/README.md) inayofungua faili nzima kwa kasi ya takriban mara 1.5 kuliko libdeflate, maktaba isiyohakikiwa yenye kasi zaidi katika vipimo vyetu vya awali. Utekelezaji mitatu unatimiza ubainishaji ule ule wa mistari 500, na assembly ya AVX-512 ndani ya msimbo pia imethibitishwa.
- [Kifuatilia miale kilichohakikiwa](../../rattle/examples/ray_tracer/README.md), kilichothibitishwa kuanzia fizikia juu ya namba halisi hadi namba za desimali za kompyuta, SIMD na nyuzi. Ubainishaji wake umethibitishwa kukaribia mlinganyo wa uchoraji, na utekelezaji wake unashindana na vifuatilia miale vya kiviwanda kwenye mamilioni ya maumbo (matokeo ya awali).

### AnTT

- [Karibu Mathlib yote ya Lean](../../antt/mathlib/README.md) kama maktaba ya AnTT: nadharia zaidi ya 230,000, zilizotafsiriwa na kukaguliwa.
- [Uthibitisho uliopo wa Lean wa dhana ya Riemann iliyopanuliwa](../../antt/mathlib/README.md), unaotegemea uthibitisho wa Levent Alpöge na Claude, umehamishiwa katika GB 1.4 za istilahi za uthibitisho za AnTT na kukaguliwa. Kikagua kile kile kinachohakiki programu zako za Rattle kinapanuka hadi hisabati ya utafiti. Kumbuka kuwa uthibitisho huu bado haujapitiwa na wataalamu wenzao.

### Modeli rasmi ya vichakataji vya x86

- [Linux inawaka kwenye modeli](../../x86-model/x86-examples/README.md), kuanzia kuwekwa upya hadi shell kwenye vichakataji vinne. Inaweza pia kuwasha Linux ya pili katika mashine pepe. Modeli inaweza kutekelezwa (katika Lean) na imekamilika vya kutosha kwa kernel halisi.
- [Programu nzima za watumiaji zinaendeshwa](../../x86-model/x86-examples/README.md), kama GCC, Python, Java yenye JIT, nginx na Doom. Hata Lean inaendeshwa kwenye modeli, ikikagua uthibitisho kuhusu modeli huku yenyewe ikiendeshwa juu yake.
- [Kompaila iliyohakikiwa ya lugha ndogo ya misemo katika Lean](../../x86-model/x86-demo/README.md), mwenza wa toleo la Rattle, inaonyesha jinsi ya kuthibitisha programu dhidi ya modeli.

## Kuanza

- Ikiwa unataka kuandika programu za Rattle, [jenga kompaila](../../rattle/README.md#building-from-source) na usome [mwongozo](../../rattle/docs/GUIDE.md).
- Ikiwa unataka kujifunza AnTT, soma [mafunzo](../../antt/docs/primer.md).
- Ili kufanya kazi na modeli ya AI, ipe [ujuzi](../../skills). Uko katika muundo wa Agent Skills, hivyo unaweza kuunakili kwenye folda ya ujuzi ya zana yako.
- Ili kuendesha binary kwenye modeli ya kichakataji cha x86, fuata [mwongozo wa ujenzi](../../x86-model/README.md#building) na utazame [mifano ya programu](../../x86-model/x86-examples/README.md).

## Masuala ya usalama

[Modeli ya vitisho](../../rattle/docs/THREAT_MODEL.md) inaorodhesha msingi unaoaminiwa na matundu yanayojulikana. [README ya AnTT](../../antt/README.md#trusted-base) inaeleza msingi unaoaminiwa wa kikagua.

- AnTT na Rattle zina matundu yanayojulikana, na huenda kuna mengine zaidi. Usitumie yoyote kati yake katika uzalishaji.
- Mnyororo wa zana wa kuanzisha Rattle unategemea AnTT, ambayo haijahakikiwa na yenyewe inatumia mnyororo wa zana wa Rust. Nadharia kuhusu kompaila ya Rattle hazihamii kikamilifu kwenye faili tekelezi ya `rattle`, kwa sababu inaunganisha AnTT na musl moja kwa moja.
- Uthibitisho wetu unaishia kwenye modeli ya x86 na Linux, ambayo ulinganifu wake na halisi umejaribiwa, haujathibitishwa. Modeli ina dhana kuhusu mazingira, na hakuna kinachozikagua wakati wa kuendesha. Kwa mfano, inadhani kuwa kichakataji na kernel havina hitilafu, hakuna kitatuzi kilichoambatishwa, na hakuna mtu (wala programu yenyewe) anayeandika kwenye kumbukumbu yake kupitia `/proc`. Tazama [muhtasari wa modeli ya vitisho](../../rattle/docs/THREAT_MODEL.md#the-machine) na orodha kamili za dhana za [Linux](../../x86-model/x86-user/docs/CLAIM.md) na [kichakataji](../../x86-model/x86/docs/CLAIM.md).
- Ukaguzi haulindi dhidi ya faili hasidi za ujenzi au akiba ya kughushi. Usishiriki akiba ya AnTT au Bazel na watu au kazi usizoziamini.
- Rattle haitoi dhamana kwa programu zilizojengwa bila uthibitisho.
- Hati katika folda za `tools` na `tests` ni za ingizo linaloaminika tu.

## Maswali yaliyo wazi

- **Athari**: Mikataba inaweza kueleza wito wa mfumo ambao kitendaji hufanya na kama kinaweza kupata panic au kutomalizika, lakini kila dai lina utaratibu wake. Je, mfumo wa athari katika lugha unaweza kuyaunganisha?
- **Usomekaji wa mikataba**: Tunawezaje kufanya mikataba isomeke na watu wasiojua AnTT? Na tunawezaje kusanifu “shimo la mafanikio” kwa matumizi ya mbinu rasmi?
- **Kuthibitisha kutokuwepo kwa mianguko kutokana na kufurika kwa stack na heap**: Semantiki ya Rattle inaigiza kufurika, lakini bado haiwezi kukuondoa. Vikwazo vya rasilimali vinapaswa kuonekanaje katika mikataba na hadi mfumo wa nyuma wa uboreshaji?
- **Kuthibitisha uhai na muda usiobadilika**: Tunaweza kuthibitisha kumalizika, lakini si uhai wala sifa za usalama kuhusu muda na njia za pembeni.
- **Kuthibitisha FFI**: Wito kwa C huchukua mikataba iliyotangazwa kama aksiomu, na hakuna nadharia inayofunika faili tekelezi inayopatikana. Je, nadharia zinaweza kuunganishwa kwa urahisi kati ya lugha?
- **Rattle kwa uundaji wa kernel**: Rattle inafaa kernel za uhakika wa juu, lakini inahitaji lengo linalojitegemea, modeli ya maunzi, na vipande vya assembly visivyofuata kanuni za wito.
- **Malengo zaidi**: Tunawezaje kuthibitisha crates za maktaba kwa usanifu na mifumo ya uendeshaji kadhaa? Kwa sasa tunasaidia tu x86-64 Linux bila glibc.
- **Kupanua uhakiki**: Leo Rattle inahakiki mchakato mmoja wa mtumiaji wa Linux. Tunawezaje kuupanua hadi nadharia kuhusu mifumo mikubwa iliyosambazwa?
- **Matumizi ya hatua kwa hatua**: Tunawezaje kurahisisha kuleta Rattle hatua kwa hatua katika grafu zilizopo za crates za Rust, na pia kutoka mifumo mingine kama JavaScript, JVM na .NET?
- **Mnyororo wa zana na usimamizi wa vifurushi**: Leo Rattle inadhani mpangilio kama monorepo unaoendeshwa na Bazel na haina sajili ya vifurushi.

## Shukrani

Rattle inajengwa juu ya kazi ya miongo kadhaa ya jumuiya ya lugha za programu. Tunadaiwa zaidi:

- **Rust**: sintaksia, mfumo wa aina, MIR na maktaba ya kawaida ya Rattle zinafuata Rust, na kikagua chetu cha ukopaji kinafuata Polonius. Usanifu wetu wa pinning unatumia makala za withoutboats, hasa Pinned Places (withoutboats, 2024).
- **RustBelt na warithi wake**: mantiki yetu ya programu inajengwa juu ya Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) na upanuzi wake (Gäher et al., OOPSLA 2026), na Nola (Matsushita et al., PLDI 2025).
- **Semantiki**: semantiki ya MIR inachota kutoka MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) na VIP (Lepigre et al., POPL 2022).
- **Kumalizika na kutokuwepo kwa mkwamo**: tunafuata Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) na Ghost Signals (Reinhard et al., CAV 2021).
- **Ukusanyaji uliohakikiwa**: uthibitisho wa mfumo wetu wa nyuma unafuata makala za CompCert (Leroy, CACM 2009) na Concurrent CompCert (Cuellar et al., Princeton TR 2020), na Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Kompaila na runtime**: tulichukua mbinu ya generics kutoka Swift, uboreshaji mwingi kutoka LLVM, usanifu wa kompaila unaolenga data kutoka Zig, na usanifu wa kigawaji kumbukumbu kutoka Mimalloc (Leijen et al., APLAS 2019).
- **Nadharia ya aina**: AnTT inatekeleza nadharia ya aina ya Cartesian cubical (Angiuli et al., MSCS 2021) yenye aina za juu za kiindaktivu (Cavallo et al., POPL 2019). Inachota kutoka cooltt, redtt, Agda, na cctt na smalltt za András Kovács, na maktaba yake inafuata Lean na Mathlib.
- **Uigaji wa vichakataji na kumbukumbu**: tunatekeleza semantiki ya kawaida ya utendaji isiyo ya uhakika inayoeleza vichakataji vya x86. Semantiki ya maelekezo imetolewa kwenye miongozo ya Intel na AMD na kuunganishwa kutoka data ya majaribio iliyoonekana, sawa na Stratified Synthesis (Heule et al., PLDI 2016). Tunatekeleza modeli ya kumbukumbu ya x86-TSO (Sewell et al., CACM 2010).

Orodha kamili imo katika [kazi husika za Rattle](../../rattle/RELATED_WORK.md), [marejeleo ya AnTT](../../antt/docs/sources.md) na [matangazo](../../NOTICE).

## Asante

Asante kwa [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) na [Latchkey](https://latchkey.dev) kwa kuiunga mkono Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Leseni

Copyright 2026 Anthropic PBC

Msimbo una leseni chini ya [leseni ya Apache 2.0](../../LICENSE), isipokuwa pale `NOTICE` au faili ya leseni ya saraka inaposema vingine. [`NOTICE`](../../NOTICE) inatoa matangazo ya kazi za wengine.
