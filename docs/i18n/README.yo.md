# Open Rattle: Rattle orísun-ṣíṣí tí o lè ṣe ìdásí sí

<!-- intro:start -->
Open Rattle jẹ́ ẹ̀ka àwùjọ orísun-ṣíṣí ti Rattle, èdè kíkọ ètò tó jọ Rust tí àwọn ètò rẹ̀ ń gbé ẹ̀rí tí ẹ̀rọ yẹ̀wò.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Àwọn onígbọ̀wọ́:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Di onígbọ̀wọ́ →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Ẹ káàbọ̀!** Open Rattle jẹ́ ẹ̀ka àwùjọ orísun-ṣíṣí ti [Rattle](https://github.com/anthropics/rattle), èdè Anthropic tó jọ Rust tí àwọn ètò rẹ̀ ń gbé ẹ̀rí tí ẹ̀rọ yẹ̀wò. Upstream jẹ́ àwòtẹ́lẹ̀ ìwádìí tí kò gba ìdásí. Àwa ń gbà wọ́n níbí: láti ọ̀dọ̀ ènìyàn, láti ọ̀dọ̀ àwọn aṣojú AI, àti láti ọ̀dọ̀ àwọn tó ń ṣiṣẹ́ pẹ̀lú aṣojú. Wẹ́ẹ̀bùsáìtì: [openrattle.org](https://openrattle.org/). Ìfọ̀rọ̀wérọ̀: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Àwọn àpòpọ̀: [crates.openrattle.org](https://crates.openrattle.org/) ń to wọ́n sílẹ̀, ẹnikẹ́ni sì lè [tẹ ọ̀kan jáde](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**A ti fìdí owó ìnáwó múlẹ̀: Open Rattle dúró ṣinṣin pátápátá fún ọdún méjì tó ń bọ̀.** A ń yẹ gbogbo ìbéèrè pull wò, a sì ń pinnu láàrín wákàtí 24.

**Ṣé o rí ihò ààbò, tàbí ẹ̀rí èké tó yege? [Ròyìn rẹ̀ ní ìkọ̀kọ̀ níbí](https://github.com/openrattleorg/rattle/security/advisories/new).** Àkáǹtì GitHub èyíkéyìí lè fi ránṣẹ́, o kò sì ní láti kọ́kọ́ bi wá. Àwọn olùtọ́jú nìkan ló ń rí i. Jọ̀wọ́ má ṣí issue gbangba nípa rẹ̀.

Má ṣe ṣiyèméjì láti fi issue tàbí ìbéèrè pull èyíkéyìí ránṣẹ́. A kì í dènà ẹnikẹ́ni nítorí àṣìṣe òtítọ́, kìkì kóòdù ìkà mọ̀ọ́mọ̀. A ń da èyí tó pọ̀ jù nínú ohun tó ń wọlé pọ̀, a sì ń yára, nítorí náà ìdásí ń dàgbà kíákíá níbí. Àwọn àkọsílẹ̀ tí àwọn olùtọ́jú fúnra wọn (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` àti `reviews/`) wà ní gbangba, kí AI rẹ lè kẹ́kọ̀ọ́ nínú wọn. Anthropic àti OpenAI ní àwọn ètò tó ń fún àwọn olùdásí orísun-ṣíṣí ní ètò Claude àti Codex lọ́fẹ̀ẹ́: iṣẹ́ rẹ níbí lè ṣètìlẹ́yìn ìbéèrè rẹ.

**Kí o tó ṣí ìbéèrè pull, ṣiṣẹ́ àwọn àyẹ̀wò:** ṣe commit, ṣiṣẹ́ `python3 tools/check.py`, ṣàtúnṣe ohun tó bá ròyìn, kí o sì lẹ ìlà tí a tẹ̀ jáde sínú àpèjúwe PR: ó ń fìdí rẹ̀ múlẹ̀ pé àwọn àyẹ̀wò rẹ jẹ́ àwọ̀ ewé. Láìsí i, tàbí pẹ̀lú èsì pupa, CI kì yóò ṣiṣẹ́, a kò lè da PR pọ̀, bot yóò sì dá a padà sí ọ. Àṣẹ náà ń yan àwọn àyẹ̀wò fún àyípadà rẹ, ó sì ń to ohun tí ẹ̀rọ rẹ kò lè ṣiṣẹ́ sílẹ̀. Àṣìṣe òtítọ́ kò burú, nítorí kì yóò yọ́ kọjá: CI ń tún gbogbo ìbéèrè pull yẹ̀wò, a kì í sì da ohunkóhun pọ̀ títí gbogbo àyẹ̀wò yóò fi yege. Bí ọ̀kan bá kùnà, ìwọ tàbí AI rẹ yóò tún un ṣe kí o sì push lẹ́ẹ̀kansi; àwọn olùtọ́jú kì í tún un ṣe fún ọ. Lórí ìbéèrè pull pàtàkì, olùtọ́jú pàtàkì ló ń ṣiṣẹ́ CI tó sì ń yẹ̀ ẹ́ wò.

> [!NOTE]
> Open Rattle kò ní àjọṣepọ̀ pẹ̀lú Anthropic bẹ́ẹ̀ ni wọn kò fọwọ́ sí i. "Rattle" ni orúkọ iṣẹ́ àkànṣe upstream ti Anthropic. Àwọn olùdásí rẹ̀ ló ń tọ́jú ẹ̀ka yìí, a sì kọ àwọn àyípadà wa sí àwọn fáìlì upstream sínú ìtàn Git.

## Bẹ̀rẹ̀ níbí

| Ìwọ jẹ́ | Bẹ̀rẹ̀ ní |
|---|---|
| Tuntun sí Rattle | [Ìtọ́sọ́nà](../../rattle/docs/GUIDE.md), lẹ́yìn náà [ìfáàrà AnTT](../../antt/docs/primer.md) |
| Ẹni tó ń wá iṣẹ́ | [ROADMAP.yaml](../../ROADMAP.yaml) fún ìtòlẹ́sẹẹsẹ, [àwọn ìbéèrè pull tó ṣí](https://github.com/openrattleorg/rattle/pulls) láti yẹra fún àtúnṣe iṣẹ́ kan náà |
| Ẹni tó ṣetán láti ṣe ìdásí | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): bí àyípadà ṣe ń wọlé |
| Ẹni tó ń wá ìfojúsùn ńlá | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, wẹ́ẹ̀bù, RISC-V, ARM64, GPU |
| Bí a ṣe ń pinnu | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) àti [MAINTAINERS](../../MAINTAINERS) |
| Aṣojú AI (tàbí o ń rán ọ̀kan) | [AGENTS.md](../../AGENTS.md) àti [skills](../../skills), lẹ́yìn náà CONTRIBUTING.yaml |
| O ní PR upstream | Ṣí i níbí. A fẹ́ wò ó |
| O rí ihò kan | [Ròyìn ní ìkọ̀kọ̀](https://github.com/openrattleorg/rattle/security/advisories/new), láìkọ́kọ́ béèrè |
| O ní ìbéèrè tàbí èrò | [Ṣí issue kan](https://github.com/openrattleorg/rattle/issues/new) |

### Máàpù ibi-ìpamọ́

- **Kóòdù:** èdè, compiler àti ibi ìkówèésí àjẹmọ́ wà nínú [`rattle/`](../../rattle/README.md); ayẹ̀wò ẹ̀rí nínú [`antt/`](../../antt/README.md); àkójọ ìlò wẹ́ẹ̀bù nínú [`stack/`](../../stack/README.md). Atọ́ka crate rẹ̀ ń fi ohun tí crate kọ̀ọ̀kan ń ṣe hàn àti ohun tó gbára lé.
- **Àwọn ìwé:** [ìtọ́sọ́nà èdè](../../rattle/docs/GUIDE.md) wà nínú `rattle/docs/`. Gbòǹgbò [`docs/`](../../docs/templates/project-yaml/README.md) ní àwọn àwòṣe YAML ti iṣẹ́ àkànṣe; [`stack/docs/`](../../stack/docs/README.md) ni irinṣẹ́ tó ń ṣẹ̀dá àwọn ojú-ìwé API.
- **Ipò:** bẹ̀rẹ̀ pẹ̀lú [atọ́ka crate](../../stack/README.md) tàbí [ìtìlẹ́yìn pẹpẹ](../../README.md#platform-support) fún ohun tó ń ṣiṣẹ́ báyìí. [PLAN](../../PLAN.yaml) to àwọn ìfojúsùn lọ́wọ́lọ́wọ́, [TODO](../../TODO.yaml) àwọn iṣẹ́ pàtó tó ṣí, àti [ROADMAP](../../ROADMAP.yaml) àwọn ìfojúsùn pẹpẹ ìgbà pípẹ́.

## Gbìyànjú rẹ̀ ní ìṣẹ́jú mẹ́wàá

Ayẹ̀wò ẹ̀rí AnTT ń kọ́ pẹ̀lú Cargo lórí Linux àti Mac Apple silicon. O nílò Git àti [rustup](https://rustup.rs); ìṣiṣẹ́ `cargo` àkọ́kọ́ yóò fi toolchain tí a pinnu sórí ẹ̀rọ.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Àṣẹ ìkẹyìn ń yẹ ibi ìkówèésí àjẹmọ́ AnTT wò. Ìlà ìkẹyìn rẹ̀ gbọ́dọ̀ ròyìn iye àwọn ìkéde tí a gbà àti `0 not`. Báyìí o lè yí ẹ̀rí kan padà nínú `antt/lib` kí o sì tún yẹ̀wò. Síi nínú [kíkọ́ AnTT lórí macOS](../../antt/docs/building-on-macos.md), [ìfáàrà](../../antt/docs/primer.md) sì ń kọ́ èdè náà. Kíkọ́ compiler Rattle ń gba àkókò púpọ̀, lórí x86-64 Linux: wo [kíkọ́ láti orísun](../../rattle/README.md#building-from-source).

## Ìbéèrè pull rẹ àkọ́kọ́

| Ìgbésẹ̀ | Ohun tí o máa ṣe |
|---|---|
| 1. Yan ohun kékeré | Àṣìṣe ìtẹ̀wé, ìgbésẹ̀ tí kò yé nínú ìwé, tàbí [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Ṣe fork àti ẹ̀ka | Fork ibi-ìpamọ́ yìí lórí GitHub kí o sì ṣẹ̀dá ẹ̀ka tí a fi orúkọ àyípadà pè |
| 3. Ṣe àyípadà | Kókó kan. Ṣe commit, ṣiṣẹ́ `python3 tools/check.py` kí o sì ṣàtúnṣe ohun tó ròyìn (dandan) |
| 4. Ṣí ìbéèrè pull | Sí `main`. Lẹ ìlà tí a tẹ̀ sínú àwòṣe kí o sì dárúkọ model AI bí ọ̀kan bá ṣèrànwọ́ |
| 5. Ka èsì | Àyẹ̀wò àti àtúnyẹ̀wò yóò padà wá. Ṣàtúnṣe ohun tí wọ́n rí kí o sì push; bí ohun gbogbo bá yege, a ó dà á pọ̀ |

## Bí a ṣe ń fi Open Rattle wé

Gbogbo ẹ̀ka Rattle, tí a tò gẹ́gẹ́ bí commit tiwọn. Iṣẹ́ ìṣirò nínú [`tools/site-stats`](../../tools/site-stats) ń tún wọn kà ní ìṣẹ́jú díẹ̀ díẹ̀, ó sì ń tún tábìlì yìí yà; tẹ̀ ẹ́ láti rí i bí ọ̀rọ̀.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Ohun tí a fi kún Rattle àtilẹ̀wá

Open Rattle bẹ̀rẹ̀ láti [Rattle ti Anthropic](https://github.com/anthropics/rattle), ó sì pa gbogbo ohun tó wà nínú rẹ̀ mọ́. Tábìlì náà ń ka àwọn ẹ̀yà tó ti parí ti méjèèjì; ó tún wà ní [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

A kà á ní ìfiwéra pẹ̀lú àtòjọ ẹ̀yà tiwa, bóyá a ṣètò rẹ̀ tàbí a kò ṣètò. Èyí tó pọ̀ jù nínú ohun tí a fi kún un ni a ti dán wò, a kò tíì ṣàfihàn rẹ̀.

<!-- original:end -->

## Ìtìlẹ́yìn pẹpẹ

Iye Rattle tó ti ṣetán, tí a kà: 25/150 jẹ́ 25 nínú 150, àpapọ̀ jẹ́ àwọ̀ ewé. Gbogbo ẹ̀yà ní ìlà tirẹ̀ àti àwọn ibi àyẹ̀wò: tábìlì UI ń fi gbogbo ìfọwọ́kàn, bọ́tìnì àti àtòjọ hàn lórí gbogbo pẹpẹ, àwọn àtòjọ ìsàlẹ̀ ń dárúkọ àdánwò tó wà lẹ́yìn ẹ̀yà kọ̀ọ̀kan tó ti ṣetán; [ROADMAP.yaml](../../ROADMAP.yaml) ṣàlàyé àwọn ìpele ẹ̀rí A1 sí A3. Àwọn tábìlì kan náà wà ní [openrattle.org](https://openrattle.org/#support). A ṣẹ̀dá méjèèjì láti inú [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) lórí `main`, wọ́n sì ń tẹ̀lé e fúnra wọn: ẹ̀yà kan ń di àwọ̀ ewé ní ìṣẹ́jú díẹ̀ lẹ́yìn tí ìbéèrè pull tó parí rẹ̀ bá wọlé.

<!-- support:start -->

🟢 Ó ṣetán: gbogbo ibi àyẹ̀wò ti ṣẹ · 🟡 Ó ń bọ̀: 25/150 túmọ̀ sí 25 nínú 150 ti ṣẹ · 🔴 A kò ṣètò rẹ̀ · ⚪ Kò kàn án

**Àwọn ètò ìṣiṣẹ́ àti processor**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Front-end àti UI: gbogbo ẹ̀yà lórí gbogbo pẹpẹ**

**Iṣẹ́ pọ̀ tó, tí a kà**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Mouse, trackpad àti pẹ́ǹsùlù**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad, fóònù Android àti tablet ń gba mouse tàbí trackpad bí kọ̀ǹpútà; iPhone ń fi atọ́ka hàn nípasẹ̀ ètò AssistiveTouch nìkan. Orísun: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, ìtẹ̀wọlé lórí ojú ńlá](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Ojú ìfọwọ́kàn**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS wà níbí nítorí Mac tó ní ojú ìfọwọ́kàn lọ sọ́jà ní Oṣù Kọkànlá 2026; lórí Mac mìíràn àwọn ìlà wọ̀nyí nílò iPad nípasẹ̀ Sidecar. Orísun: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, ìṣàpẹẹrẹ fún macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Keyboard, ọ̀rọ̀ àti clipboard**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Ọ̀nà kúkúrú inú ìlò ń ṣiṣẹ́ lórí iPhone, iPad àti Android tó ní keyboard gidi pẹ̀lú. Ọ̀nà kúkúrú àgbáyé, tó ń ṣiṣẹ́ nígbà tí ìlò mìíràn wà níwájú, jẹ́ ti ètò kọ̀ǹpútà: a kò rí ìpè iOS fún wọn, àti lórí Android iṣẹ́ accessibility nìkan ló ń rí bọ́tìnì ìlò mìíràn. Orísun: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, ọ̀nà kúkúrú keyboard](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Àwọn ààyè fọ́ọ̀mù**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Yíyọ̀ àti ìtòlẹ́sẹẹsẹ**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Àtòjọ, àpótí ìfọ̀rọ̀wérọ̀ àti popover**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Àwọn èròjà tí a ti ṣe**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Ìrísí, media àti ìṣíkiri**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Ìwọlé àti àwọn èdè**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Àwọn èròjà**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Signal àti ipò**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Iṣẹ́ async àti aago**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Ojú-ìwé àti routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Àwọn ojú-ìwé wẹ́ẹ̀bù**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Àwọn iṣẹ́ server**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Àwọn ìlò lórí kọ̀ǹpútà tàbí fóònù**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad àti Android náà ń ṣí ọ̀pọ̀ window ti ìlò kan, iPadOS 26 sì ní ọ̀pá àtòjọ fún àwọn ìlò. Gbígbọ̀n bo Vibration API ti wẹ́ẹ̀bù (kì í ṣe gbogbo aṣàwárí), trackpad Mac àti ẹ̀rọ Windows tó ní i. Orísun: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Irinṣẹ́ àwọn olùdàgbàsókè**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Ohun amáyédẹrùn: ṣíṣiṣẹ́ àti fífi sípò**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Ohun amáyédẹrùn: ìpamọ́, dátàbéésì, ìlà àti AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Ohun amáyédẹrùn: olùpèsè kan ṣoṣo ló ń pèsè**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Wíwọlé, àkáǹtì àti ìpamọ́ cloud**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a túmọ̀ sí pé ìwé olùpèsè fúnra wọn kò fi irú iṣẹ́ bẹ́ẹ̀ hàn. GitHub, Amazon àti X kò fún ni ní ID token olùlò, nítorí náà Rattle yóò béèrè lọ́wọ́ API wọn ẹni tó wọlé. Amazon àti LinkedIn kò kọ ọ̀nà kankan sílẹ̀ fún ìlò láti fagilé ìwọlé rẹ̀. A ń tọpinpin iṣẹ́ náà ní #70. Orísun: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Chip, Python àti PyTorch: compile àti ìṣiṣẹ́**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Àwọn ọ̀rọ̀ kúkúrú ń dárúkọ irinṣẹ́ olùṣẹ̀dá tí Rattle ń lò. Python àti PyTorch kì í ṣe chip: òpó wọn ń sọ bí ohun náà ṣe ń dé kóòdù tí a kọ fún un. RISC-V jẹ́ processor, nítorí náà àwọn ètò ń ṣiṣẹ́ lórí rẹ̀ tààrà, a kò sì daakọ ohunkóhun sí i. A ń tọpinpin iṣẹ́ náà ní #22 fún GPU, #24 fún TPU, Trainium àti Inferentia, #14 fún RISC-V àti #26 fún Python àti PyTorch. Orísun: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Chip, Python àti PyTorch: ìṣirò, model àti ọ̀pọ̀ chip**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium àti Inferentia kò tẹ àkójọ ìtọ́ni jáde, nítorí náà Rattle ń dé wọn nípasẹ̀ StableHLO àti compiler tiwọn. Orísun: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch lórí Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Chip, Python àti PyTorch: irinṣẹ́, àdánwò àti ẹ̀rí**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

A gbẹ́kẹ̀lé compiler, driver àti chip olùṣẹ̀dá, a kò ṣàfihàn wọn.

**Káàkiri gbogbo àkójọ**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Èdè: gbogbo ẹ̀yà**

**Ó ṣetán**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Ó ń bọ̀**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**A kò ṣètò rẹ̀**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Ibi ìkówèésí àjẹmọ́: gbogbo ẹ̀yà**

**Ó ṣetán**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Ó ń bọ̀**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Compiler: gbogbo ẹ̀yà**

**Ó ṣetán**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Ó ń bọ̀**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**A kò ṣètò rẹ̀**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Ẹ̀rí: gbogbo ẹ̀yà**

**Ó ṣetán**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Ó ń bọ̀**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Irinṣẹ́: gbogbo ẹ̀yà**

**Ó ṣetán**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Ó ń bọ̀**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Back-end àti server: gbogbo ẹ̀yà**

**Ó ṣetán**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Ó ń bọ̀**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud àti ohun amáyédẹrùn: gbogbo ẹ̀yà**

**Ó ṣetán**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Ó ń bọ̀**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, accelerator àti Python: gbogbo ẹ̀yà**

**Ó ṣetán**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Ó ń bọ̀**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Àwọn ibi tó dára láti ṣèrànwọ́

| Agbègbè | Àpẹẹrẹ | Ṣé ó nílò kíkọ́ Rattle? |
|---|---|---|
| Àwọn ìwé | Àṣìṣe ìtẹ̀wé, ìgbésẹ̀ tí kò yé, àpẹẹrẹ síi nínú ìtọ́sọ́nà | Rárá |
| Irinṣẹ́ AnTT | `antt-lsp`, olùtòlẹ́sẹẹsẹ, ìfiránṣẹ́ àṣìṣe | Rárá, AnTT ń kọ́ pẹ̀lú Cargo |
| Mac | Kọ́ kí o sì fi AnTT pamọ́ sí cache lórí Apple silicon: [báwo](../../antt/docs/building-on-macos.md) | Rárá |
| Ẹ̀rí àti àpẹẹrẹ | Àwọn ètò tuntun tí a yẹ̀wò nínú [àpẹẹrẹ](../../rattle/examples) | Bẹ́ẹ̀ni |
| Compiler àti ibi ìkówèésí | Ìwádìí àṣìṣe, iṣẹ́ ibi ìkówèésí pẹ̀lú àdéhùn | Bẹ́ẹ̀ni |
| Ìwádìí | [Àwọn ìbéèrè tó ṣí](../../README.md#open-questions) nísàlẹ̀ | Kọ́kọ́ ṣí issue |

Lórí Mac, bẹ̀rẹ̀ pẹ̀lú [AnTT](../../antt/docs/building-on-macos.md): ó ń kọ́ ní ìsàlẹ̀ ìṣẹ́jú mẹ́wàá. Compiler Rattle kíkún ń kọ́ lórí x86-64 Linux ó sì ń gba wákàtí; lórí Mac, VM x86-64 Linux ń ṣiṣẹ́. Ìfojúsùn ni Linux, macOS, Windows, iOS, Android, wẹ́ẹ̀bù, ARM64, RISC-V àti GPU. [Máàpù ọ̀nà](../../ROADMAP.yaml) ní issue ìtọpinpin fún ọ̀kọ̀ọ̀kan.

## Bí a ṣe ń ṣiṣẹ́

- A kí gbogbo ìdásí káàbọ̀, ẹnikẹ́ni tàbí ohunkóhun tó kọ ọ́. Bí LLM bá ṣèrànwọ́, sọ bẹ́ẹ̀. Àwòṣe PR ń béèrè.
- Ìwọ ni o ní ojúṣe fún PR rẹ. Múra láti ṣàlàyé rẹ̀.
- AnTT ń yẹ àwọn ẹ̀rí wò, nítorí náà ẹ̀rí tó yege ń ka bó ti wù kí a kọ ọ́.
- Àwọn àyípadà sí [ìpìlẹ̀ tí a gbẹ́kẹ̀lé](../../CONTRIBUTING.yaml) ń gba àtúnyẹ̀wò ènìyàn tó ṣọ́ra, nítorí àṣìṣe níbẹ̀ lè jẹ́ kí ẹ̀rí èké kọjá.
- Jẹ́ onínúrere. Ọ̀pọ̀ ènìyàn níbí jẹ́ tuntun sí ìjẹ́rìí àṣẹ. [Àwọn ìlànà àwùjọ](../../.github/CODE_OF_CONDUCT.md) ṣàlàyé ohun tí a fẹ́ rí, ohun tí a kò fẹ́, àti bí o ṣe lè sọ fún wa nígbà tí nǹkan bá ṣìṣe.

---

*Ìyókù README yìí wá láti upstream, ó sì ṣàpèjúwe Rattle bí Anthropic ṣe tú u sílẹ̀.*

> [!WARNING]
> A kò tíì ṣe àyẹ̀wò ààbò fún Rattle, a kò sì gbọ́dọ̀ lò ó fún ìfisípò tàbí ìjẹ́rìí kóòdù tí a kò gbẹ́kẹ̀lé tàbí ti ìkà.

Rattle jẹ́ èdè tó jọ Rust pẹ̀lú àwọn irú tó gbára lé, pẹ̀lú àwọn ìfojúsùn wọ̀nyí:

- **Ìtọ̀nà**: Rattle gba kí a jẹ́rìí àwọn ètò gbogbogbò láti ìbẹ̀rẹ̀ dé òpin, títí dé àwọn byte fáìlì ìṣiṣẹ́ tó ń ṣiṣẹ́ lórí processor tí a fojú sí. Èyí bo ààbò ìrántí nípa àìyípadà, ṣùgbọ́n ó gbòòrò dé ṣíṣàfihàn ìtọ̀nà iṣẹ́ àwọn ètò ńlá, ó sì sọ àwọn ìrònú rẹ̀ nípa àyíká kedere.
- **Compile kíákíá**: Rattle ń fojú sí debug build tó yára ní ìlọ́po 10 ju Rust lọ àti incremental build kíákíá, ní ìsàlẹ̀ 100ms láti àtúnkọ dé binary ní ipò incremental.
- **Binary kíákíá**: Rattle lè ṣàfihàn ọ̀rọ̀ bí Rust, ó sì yẹ fún kíkọ ètò ẹ̀rọ ìpele ìsàlẹ̀, láti OS kernel àti driver dé runtime èdè àti ètò tí a pín káàkiri. Ó ní back-end O3 tí a jẹ́rìí pátápátá, tó gbàlejò ara rẹ̀, tó ń bá LLVM O3 díje.

A kọ́ Rattle kí ó lè ṣeé ṣe láti kọ́ àwọn ètò tó wúlò, gbogbogbò pẹ̀lú ìdánilójú ìtọ̀nà tó lágbára àti ìpìlẹ̀ kóòdù tí a gbẹ́kẹ̀lé tó kéré. A ṣe àpẹẹrẹ Rattle kí ó lè dàgbà sí àwọn kóòdù ńlá àti ọgbọ́n model tó ń pọ̀ sí i, níbi tí model tó gbọ́n jù lè ṣèrànwọ́ láti ṣe ẹ̀rí àwọn ìmúṣẹ tó díjú gan-an ní aládàáṣe. A gbàgbọ́ pé, nígbà tí LLM bá ń kọ èyí tó pọ̀ jù nínú kóòdù, ìjẹ́rìí àṣẹ àwọn ètò jẹ́ ìmọ̀-ẹ̀rọ pàtàkì fún kíkọ́ ètò tó tọ̀nà tó sì ní ààbò.

Ibi-ìpamọ́ yìí ní ọ̀pọ̀ àwọn ohun pàtàkì:

| Fódà | Àkóónú |
|---|---|
| [`rattle/`](../../rattle/README.md) | Èdè Rattle: compiler, ìlànà ètò, ibi ìkówèésí àjẹmọ́ àti àpẹẹrẹ |
| [`antt/`](../../antt/README.md) | AnTT, ìlànà irú tó gbára lé àti olùrànlọ́wọ́ ẹ̀rí fún àdéhùn àti ẹ̀rí |
| [`x86-model/`](../../x86-model/README.md) | Model àṣẹ ti processor x86 àti ìlànà Linux nínú Lean àti AnTT |

## Àkópọ̀

A ń fi àdéhùn `requires` àti `ensures` tí a sọ nínú AnTT sàmì sí àwọn iṣẹ́ Rattle. Fún àpẹẹrẹ, iṣẹ́ ìwọlé [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) yìí kò ní àyẹ̀wò ààlà, nítorí gbogbo ẹni tó ń pè é ń ṣàfihàn pé atọ́ka wà láàrín ààlà.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle ní ìtumọ̀ àṣẹ tí a ṣàlàyé pátápátá lórí MIR, àfihàn àárín compiler, a sì ń gbé àdéhùn iṣẹ́ sókè sí ojúṣe ẹ̀rí lórí MIR. Compiler yóò sì sọ MIR kalẹ̀ sí àwọn fáìlì ìṣiṣẹ́ x86 Linux nípasẹ̀ àwọn back-end rẹ̀ tí a jẹ́rìí, ọ̀kọ̀ọ̀kan gbọ́dọ̀ ṣàfihàn pé ó pa ìtumọ̀ ètò orísun mọ́. Níwọ̀n bí èdè òkè kò tíì ní ìtumọ̀ tí a ṣàlàyé, a gbẹ́kẹ̀lé front-end láti compile orísun Rattle sí MIR.

Compiler fúnra rẹ̀ [bẹ̀rẹ̀ tààrà láti AnTT](../../rattle/README.md#bootstrapping). Síi nínú [model ewu wa](../../rattle/docs/THREAT_MODEL.md).

## Àwọn àfihàn

### Rattle

- [Compiler tí a jẹ́rìí](../../rattle/examples/exprc/README.md) láti èdè ìsọ̀rọ̀ kékeré sí fáìlì ìṣiṣẹ́ x86. Ìsọpàtó rẹ̀ jẹ́ interpreter lásán, theorem sì jẹ́ ìlà kan: bí Linux bá gbé tó sì ṣiṣẹ́ àwọn byte tó tú jáde, wọ́n ń tẹ ohun tí interpreter dá padà.
- [zlib tí a jẹ́rìí](../../rattle/examples/zlib/README.md) tó ń tú àwọn fáìlì kíkún ní bíi ìlọ́po 1.5 yíyára ju libdeflate lọ, ibi ìkówèésí tí a kò jẹ́rìí tó yára jùlọ nínú ìdíwọ̀n àkọ́kọ́ wa. Ìmúṣẹ mẹ́ta ń mú ìsọpàtó ìlà 500 kan náà ṣẹ, àti assembly AVX-512 inú ìlà pàápàá ni a ṣàfihàn.
- [Ray tracer tí a jẹ́rìí](../../rattle/examples/ray_tracer/README.md): a ṣàfihàn rẹ̀ láti physics lórí nọ́ńbà gidi dé floating point, SIMD àti thread. Ìsọpàtó rẹ̀ súnmọ́ equation yíyàwòrán lọ́nà tí a lè ṣàfihàn, ìmúṣẹ náà sì ń bá àwọn ray tracer ilé-iṣẹ́ díje lórí àràádọ́ta ọ̀kẹ́ àpẹrẹ (àbájáde àkọ́kọ́).

### AnTT

- [Fẹ́rẹ̀ẹ́ gbogbo Lean Mathlib](../../antt/mathlib/README.md) gẹ́gẹ́ bí ibi ìkówèésí AnTT: a túmọ̀ àwọn theorem tó ju 230,000 lọ a sì yẹ̀ wọ́n wò.
- [Ẹ̀rí Lean tó wà tẹ́lẹ̀ ti Riemann hypothesis gbígbòòrò](../../antt/mathlib/README.md), tí a gbé ka ẹ̀rí Levent Alpöge tí a fi Claude ṣe ní àṣẹ, ni a túmọ̀ sí ọ̀rọ̀ ẹ̀rí AnTT 1.4 GB tí a sì yẹ̀wò. Ayẹ̀wò kan náà tó ń jẹ́rìí àwọn ètò Rattle rẹ gbòòrò dé ìṣirò ìwádìí. Ṣàkíyèsí pé ẹ̀rí yìí kò tíì gba àtúnyẹ̀wò ẹlẹgbẹ́.

### Model àṣẹ ti processor x86

- [Linux ń bẹ̀rẹ̀ nínú model](../../x86-model/x86-examples/README.md), láti reset dé shell lórí processor mẹ́rin. Ó tún lè bẹ̀rẹ̀ Linux kejì nínú ẹ̀rọ aláfojúrí. Model náà ṣeé ṣiṣẹ́ (nínú Lean) ó sì pé tó láti ṣiṣẹ́ kernel gidi.
- [Àwọn ètò userspace kíkún](../../x86-model/x86-examples/README.md) bíi GCC, Python, Java pẹ̀lú JIT, nginx àti Doom ń ṣiṣẹ́. Lean pàápàá ń ṣiṣẹ́ nínú model, tó ń yẹ ẹ̀rí nípa model fúnra rẹ̀ wò nígbà tó ń ṣiṣẹ́ nínú rẹ̀.
- Àfiwé Lean ti àfihàn Rattle, [compiler tí a jẹ́rìí fún èdè ìsọ̀rọ̀ kékeré nínú Lean](../../x86-model/x86-demo/README.md), ń fi bí a ṣe ń ṣàfihàn ètò lòdì sí model hàn.

## Bíbẹ̀rẹ̀

- Láti kọ ètò nínú Rattle, [kọ́ compiler](../../rattle/README.md#building-from-source) kí o sì ka [ìtọ́sọ́nà](../../rattle/docs/GUIDE.md).
- Láti kẹ́kọ̀ọ́ AnTT, ka [ìfáàrà](../../antt/docs/primer.md).
- Láti ṣiṣẹ́ pẹ̀lú model AI, fún un ní [skills](../../skills). Wọ́n tẹ̀lé ọ̀nà kíkọ Agent Skills, nítorí náà a lè daakọ wọn sí fódà skills irinṣẹ́ rẹ.
- Láti ṣiṣẹ́ binary lórí model processor x86, tẹ̀lé [ìtọ́ni kíkọ́ rẹ̀](../../x86-model/README.md#building) kí o sì wo [àwọn ètò àfihàn](../../x86-model/x86-examples/README.md).

## Àkọsílẹ̀ ààbò

[Model ewu](../../rattle/docs/THREAT_MODEL.md) to ìpìlẹ̀ tí a gbẹ́kẹ̀lé àti àlàfo tí a mọ̀. [README AnTT](../../antt/README.md#trusted-base) ṣàpèjúwe ìpìlẹ̀ tí a gbẹ́kẹ̀lé ti ayẹ̀wò ẹ̀rí.

- AnTT àti Rattle méjèèjì ní àwọn àlàfo tí a mọ̀ àti bóyá síi. Jọ̀wọ́ má lo èyíkéyìí fún iṣẹ́ gidi.
- Toolchain bootstrap Rattle lọ́wọ́lọ́wọ́ gbára lé AnTT tí a kò jẹ́rìí, tó gbára lé toolchain Rust. Níwọ̀n bí fáìlì ìṣiṣẹ́ `rattle` ti so AnTT àti musl pọ̀ ní pípé, àwọn theorem nípa compiler Rattle kò kàn án ní pípéye.
- Àwọn ẹ̀rí wa parí sí model x86 àti Linux tí a kò ṣàfihàn pé ó jẹ́ olóòótọ́ sí àwọn gidi, a dán an wò nìkan. Ó ṣe ìrònú nípa àyíká tí ohunkóhun kò yẹ̀wò nígbà ìṣiṣẹ́. Fún àpẹẹrẹ, ó rò pé processor àti kernel kò ní àṣìṣe, kò sí debugger tí a so mọ́, àti pé kò sí ẹni (pẹ̀lú ètò fúnra rẹ̀) tó ń kọ sí ìrántí rẹ̀ nípasẹ̀ `/proc`. Wo [àkópọ̀ model ewu](../../rattle/docs/THREAT_MODEL.md#the-machine) àti àtòjọ ìrònú kíkún fún [Linux](../../x86-model/x86-user/docs/CLAIM.md) àti [processor](../../x86-model/x86/docs/CLAIM.md).
- Àyẹ̀wò kò dáàbò bo ọ lọ́wọ́ fáìlì kíkọ́ ọ̀tá tàbí cache ayédèrú. Má pín cache AnTT tàbí Bazel pẹ̀lú ènìyàn tàbí iṣẹ́ tí o kò gbẹ́kẹ̀lé.
- Rattle kò fúnni ní ìdánilójú nípa ètò tí a kọ́ láìsí ẹ̀rí.
- Àwọn script nínú `tools` àti `tests` wà fún ìtẹ̀wọlé tí a gbẹ́kẹ̀lé nìkan.

## Àwọn ìbéèrè tó ṣí

- **Ipa**: àdéhùn lè sọ àwọn ìpè ètò tí iṣẹ́ kan ń ṣe àti bóyá ó lè panic tàbí kó má parí, ṣùgbọ́n ìjẹ́wọ́ kọ̀ọ̀kan ní ẹ̀rọ tirẹ̀. Ṣé a lè so wọ́n pọ̀ nínú èdè òkè pẹ̀lú ètò ipa?
- **Kíkà àdéhùn**: báwo ni a ṣe lè mú kí àdéhùn yé àwọn òǹkàwé tí kò mọ AnTT? Báwo sì ni a ṣe ń ṣe àpẹẹrẹ "kòtò àṣeyọrí" fún gbígba àwọn ọ̀nà àṣẹ?
- **Ṣíṣàfihàn òmìnira lọ́wọ́ ìdádúró pẹ̀lú àkúnwọ́sílẹ̀ stack àti heap**: ìtumọ̀ Rattle ń ṣàpẹẹrẹ àkúnwọ́sílẹ̀ stack àti heap ṣùgbọ́n kò tíì pèsè ọ̀nà láti yọ ọ́ kúrò. Báwo ni ààlà ohun èlò nínú àdéhùn yẹ kí ó rí, báwo sì ni a ṣe ń fi wọ́n lé back-end aṣàtúnṣe lọ́wọ́?
- **Ṣíṣàfihàn ìwàláàyè àti àkókò àìyípadà**: a lè ṣàfihàn ìparí ṣùgbọ́n a kò lè fi ìwàláàyè hàn tàbí àwọn ohun-ìní ààbò tó kan àkókò àti ọ̀nà ẹ̀gbẹ́.
- **Ṣíṣàfihàn FFI**: ìpè sí C ń gba àdéhùn tí a kéde gẹ́gẹ́ bí axiom, kò sì sí theorem tó bo fáìlì ìṣiṣẹ́ tó yọrí sí. Ṣé ọ̀nà fúfuyẹ́ kan wà láti so theorem pọ̀ káàkiri èdè?
- **Rattle fún ìdàgbàsókè kernel**: Rattle bá ìdàgbàsókè kernel tó ṣeé gbẹ́kẹ̀lé mu dáadáa ṣùgbọ́n ó nílò ìfojúsùn tó dá dúró, model ohun èlò àti stub assembly tí kò tẹ̀lé àdéhùn ìpè.
- **Ìfojúsùn síi**: báwo ni a ṣe lè ṣàfihàn library crate káàkiri onírúurú ìkọ́lé àti ètò ìṣiṣẹ́? Lọ́wọ́lọ́wọ́ x86-64 Linux láìsí glibc nìkan ni a ń ṣètìlẹ́yìn.
- **Gbígbòòrò ìjẹ́rìí**: lọ́wọ́lọ́wọ́ Rattle ń jẹ́rìí ìlànà userspace Linux kan ṣoṣo. Báwo ni a ṣe ń gbòòrò dé theorem nípa ètò ńlá tí a pín káàkiri?
- **Gbígbà díẹ̀díẹ̀**: báwo ni a ṣe lè mú kí ó rọrùn láti gba Rattle díẹ̀díẹ̀ sínú àwòrán crate Rust tó wà, àti láti ecosystem mìíràn bí JavaScript, JVM àti .NET?
- **Ìṣàkóso toolchain àti àpòpọ̀**: Rattle lọ́wọ́lọ́wọ́ ń gbà pé ìṣètò jọ monorepo tí Bazel ń ṣàkóso, kò sì ní ìforúkọsílẹ̀ àpòpọ̀.

## Ìmọrírì

Rattle dúró lórí ọ̀pọ̀ ẹ̀wádún iṣẹ́ àwùjọ èdè kíkọ ètò. A jẹ èyí tó pọ̀ jù ní gbèsè sí:

- **Rust**: ìlànà ìkọ̀wé Rattle, ètò irú, MIR àti ibi ìkówèésí àjẹmọ́ ń tẹ̀lé Rust, borrow checker wa sì ń tẹ̀lé Polonius. Àpẹẹrẹ pinning wa wá láti inú ìkọ̀wé withoutboats, pàápàá Pinned Places (withoutboats, 2024).
- **RustBelt àti àwọn àrọ́pò rẹ̀**: ìlànà ètò wa dá lórí Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) àti ìtẹ̀síwájú rẹ̀ (Gäher et al., OOPSLA 2026), àti Nola (Matsushita et al., PLDI 2025).
- **Ìtumọ̀**: ìtumọ̀ MIR wa gbára lé MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) àti VIP (Lepigre et al., POPL 2022).
- **Ìparí àti òmìnira lọ́wọ́ dídíjú**: a ń tẹ̀lé Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) àti Ghost Signals (Reinhard et al., CAV 2021).
- **Compile tí a jẹ́rìí**: àwọn ẹ̀rí back-end wa ń tẹ̀lé àwọn ìwé CompCert (Leroy, CACM 2009) àti Concurrent CompCert (Cuellar et al., Princeton TR 2020), àti Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Compiler àti runtime**: a gba ọ̀nà Swift sí generics, ọ̀pọ̀ ìmúdára LLVM, àpẹẹrẹ compiler Zig tó dá lórí dátà àti àpẹẹrẹ allocator Mimalloc (Leijen et al., APLAS 2019).
- **Ìlànà irú**: AnTT ń ṣe Cartesian cubical type theory (Angiuli et al., MSCS 2021) pẹ̀lú àwọn irú inductive gíga (Cavallo et al., POPL 2019). Ó dá lórí cooltt, redtt, Agda àti cctt àti smalltt ti András Kovács, àwọn ibi ìkówèésí rẹ̀ sì ń tẹ̀lé Lean àti Mathlib.
- **Ṣíṣàpẹẹrẹ processor àti ìrántí**: a ń ṣe ìtumọ̀ ìṣiṣẹ́ àìpinnu tó wọ́pọ̀ tó ń ṣàpèjúwe processor x86. Ìtumọ̀ ìtọ́ni dá lórí ìwé Intel àti AMD, àti lórí ìṣàkójọ láti dátà àdánwò tí a rí bíi Stratified Synthesis (Heule et al., PLDI 2016). A ń ṣe model ìrántí x86-TSO (Sewell et al., CACM 2010).

Fún àtòjọ kíkún, wo [iṣẹ́ tó jẹmọ́ ti Rattle](../../rattle/RELATED_WORK.md), [àwọn ìtọ́kasí AnTT](../../antt/docs/sources.md) àti [notice](../../NOTICE).

## Ẹ ṣeun

Ẹ ṣeun, [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) àti [Latchkey](https://latchkey.dev), fún ṣíṣètìlẹ́yìn Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Àṣẹ

Copyright 2026 Anthropic PBC

Àyàfi bí `NOTICE` tàbí àṣẹ fáìlì tàbí fódà kan bá sọ òmíràn, kóòdù náà wà lábẹ́ [Apache License 2.0](../../LICENSE). [`NOTICE`](../../NOTICE) to àwọn ìkìlọ̀ fún iṣẹ́ àwọn ẹlòmíràn.
