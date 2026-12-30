# Open Rattle: Rattle ໂອເພນຊອດທີ່ທ່ານປະກອບສ່ວນໄດ້

<!-- intro:start -->
Open Rattle ແມ່ນ community fork ໂອເພນຊອດຂອງ Rattle, ພາສາຂຽນໂປຣແກຣມຄ້າຍ Rust ທີ່ໂປຣແກຣມມີຂໍ້ພິສູດທີ່ເຄື່ອງກວດແລ້ວ.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**ຜູ້ສະໜັບສະໜູນ:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[ເປັນຜູ້ສະໜັບສະໜູນ →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**ຍິນດີຕ້ອນຮັບ!** Open Rattle ແມ່ນ community fork ໂອເພນຊອດຂອງ [Rattle](https://github.com/anthropics/rattle), ພາສາຄ້າຍ Rust ຈາກ Anthropic ທີ່ໂປຣແກຣມມາພ້ອມຂໍ້ພິສູດທີ່ເຄື່ອງກວດແລ້ວ. Upstream ເປັນ research preview ທີ່ບໍ່ຮັບການປະກອບສ່ວນ. ຢູ່ນີ້ ພວກເຮົາຮັບ: ຈາກຄົນ, ຈາກ AI agent, ແລະ ຈາກຄົນທີ່ເຮັດວຽກກັບ agent. ເວັບໄຊ: [openrattle.org](https://openrattle.org/). ລົມກັນ: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). ແພັກເກດ: [crates.openrattle.org](https://crates.openrattle.org/) ລາຍຊື່ໄວ້; ໃຜກໍ [ເຜີຍແຜ່ໄດ້](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**ມີທຶນຮັບປະກັນ: Open Rattle ຍືນຍົງຢ່າງເຕັມທີ່ສຳລັບສອງປີຂ້າງໜ້າ.** ທຸກ pull request ຖືກກວດ ແລະ ໄດ້ຮັບການຕັດສິນພາຍໃນ 24 ຊົ່ວໂມງ.

**ພົບຊ່ອງໂຫວ່ຄວາມປອດໄພ, ຫຼື ຂໍ້ພິສູດປອມທີ່ຜ່ານໄດ້? [ລາຍງານເປັນສ່ວນຕົວທີ່ນີ້](https://github.com/openrattleorg/rattle/security/advisories/new).** ບັນຊີ GitHub ໃດກໍສົ່ງໄດ້, ແລະ ທ່ານບໍ່ຈຳເປັນຕ້ອງຖາມພວກເຮົາກ່ອນ. ມີແຕ່ maintainer ເທົ່ານັ້ນທີ່ເຫັນ. ກະລຸນາຢ່າເປີດ issue ສາທາລະນະສຳລັບມັນ.

ເຊີນສົ່ງ issue ຫຼື pull request ໃດກໍໄດ້. ພວກເຮົາບໍ່ເຄີຍຫ້າມໃຜສຳລັບຄວາມຜິດພາດທີ່ສຸດຈະລິດ, ມີແຕ່ສຳລັບໂຄ້ດທີ່ເຈດຕະນາທຳລາຍ. ພວກເຮົາ merge ສ່ວນຫຼາຍທີ່ເຂົ້າມາ ແລະ ເຮັດວຽກໄວ, ດັ່ງນັ້ນການປະກອບສ່ວນສະສົມໄວຢູ່ນີ້. ບັນທຶກຂອງ maintainer ເອງ (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` ແລະ `reviews/`) ເປັນສາທາລະນະ, ດັ່ງນັ້ນ AI ຂອງທ່ານສາມາດຮຽນຮູ້ຈາກມັນ. Anthropic ແລະ OpenAI ມີໂຄງການໃຫ້ແພັກເກດ Claude ແລະ Codex ຟຣີແກ່ຜູ້ປະກອບສ່ວນໂອເພນຊອດ: ວຽກຂອງທ່ານຢູ່ນີ້ສາມາດສະໜັບສະໜູນການສະໝັກຂອງທ່ານ.

**ແລ່ນການກວດກ່ອນເປີດ pull request:** commit, ແລ່ນ `python3 tools/check.py`, ແກ້ສິ່ງທີ່ມັນລາຍງານ, ແລະ ໃສ່ແຖວທີ່ມັນພິມອອກໄວ້ໃນຄຳອະທິບາຍ PR: ມັນປະກາດວ່າການກວດຂອງທ່ານຜ່ານ. ຖ້າບໍ່ມີ, ຫຼື ຄຳຕອບເປັນສີແດງ, CI ຈະບໍ່ເລີ່ມ, PR merge ບໍ່ໄດ້, ແລະ bot ສົ່ງຄືນໃຫ້ທ່ານ. ຄຳສັ່ງເລືອກການກວດສຳລັບສິ່ງທີ່ທ່ານປ່ຽນ ແລະ ລາຍການສິ່ງທີ່ເຄື່ອງຂອງທ່ານແລ່ນບໍ່ໄດ້. ຄວາມຜິດພາດທີ່ສຸດຈະລິດບໍ່ເປັນຫຍັງ, ເພາະມັນຜ່ານໄປບໍ່ໄດ້: CI ກວດທຸກ pull request ອີກຄັ້ງ, ແລະ ບໍ່ມີຫຍັງຖືກ merge ຈົນກວ່າການກວດທັງໝົດຈະຜ່ານ. ເມື່ອອັນໜຶ່ງບໍ່ຜ່ານ, ທ່ານ ຫຼື AI ຂອງທ່ານແກ້ແລ້ວ push ອີກຄັ້ງ; maintainer ບໍ່ແກ້ໃຫ້ທ່ານ. core maintainer ເລີ່ມ CI ໃນ pull request ທີ່ແຕະ core, ແລະ review ມັນ.

> [!NOTE]
> Open Rattle ບໍ່ໄດ້ກ່ຽວຂ້ອງ ຫຼື ໄດ້ຮັບການຮັບຮອງຈາກ Anthropic. "Rattle" ແມ່ນຊື່ໂຄງການ upstream ຂອງ Anthropic. fork ນີ້ດຳເນີນໂດຍ contributor ຂອງມັນ, ແລະ ການປ່ຽນແປງຂອງພວກເຮົາຕໍ່ໄຟລ໌ upstream ຢູ່ໃນປະຫວັດ Git.

## ເລີ່ມທີ່ນີ້

| ທ່ານແມ່ນ | ເລີ່ມດ້ວຍ |
|---|---|
| ໃໝ່ກັບ Rattle | [ຄູ່ມື](../../rattle/docs/GUIDE.md), ຈາກນັ້ນ [AnTT primer](../../antt/docs/primer.md) |
| ກຳລັງຊອກຫາສິ່ງທີ່ຈະເຮັດ | ເບິ່ງ [ROADMAP.yaml](../../ROADMAP.yaml) ສຳລັບລຳດັບ ແລະ [pull request ທີ່ເປີດຢູ່](https://github.com/openrattleorg/rattle/pulls) ເພື່ອບໍ່ໃຫ້ວຽກຊ້ຳກັນ |
| ພ້ອມປະກອບສ່ວນ | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): ການປ່ຽນແປງເຂົ້າມາແນວໃດ |
| ຊອກຫາເປົ້າໝາຍໃຫຍ່ | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, ເວັບ, RISC-V, ARM64, GPU |
| ການຕັດສິນໃຈເຮັດແນວໃດ | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) ແລະ [MAINTAINERS](../../MAINTAINERS) |
| AI agent (ຫຼື ຄົນຂັບມັນ) | [AGENTS.md](../../AGENTS.md) ແລະ [skills](../../skills), ຈາກນັ້ນ CONTRIBUTING.yaml |
| ຜູ້ທີ່ມີ PR ໃນ upstream | ເປີດມັນຢູ່ນີ້ແທນ. ພວກເຮົາຍິນດີ review |
| ຜູ້ທີ່ພົບຊ່ອງໂຫວ່ຄວາມປອດໄພ | [ລາຍງານເປັນສ່ວນຕົວ](https://github.com/openrattleorg/rattle/security/advisories/new), ບໍ່ຕ້ອງຖາມກ່ອນ |
| ຜູ້ທີ່ມີຄຳຖາມ ຫຼື ແນວຄິດ | [ເປີດ issue](https://github.com/openrattleorg/rattle/issues/new) |

### ແຜນຜັງ repository

- **ໂຄ້ດ:** [`rattle/`](../../rattle/README.md) ມີພາສາ, compiler ແລະ standard library; [`antt/`](../../antt/README.md) ແມ່ນ proof checker; [`stack/`](../../stack/README.md) ແມ່ນ web application stack. crate index ຂອງມັນສະແດງວ່າແຕ່ລະ crate ເຮັດຫຍັງ ແລະ ຂຶ້ນກັບຫຍັງ.
- **ເອກະສານ:** [ຄູ່ມືພາສາ](../../rattle/docs/GUIDE.md) ຢູ່ພາຍໃຕ້ `rattle/docs/`. [`docs/`](../../docs/templates/project-yaml/README.md) ຢູ່ root ມີ template YAML ຂອງໂຄງການ; [`stack/docs/`](../../stack/docs/README.md) ແມ່ນເຄື່ອງມືສ້າງໜ້າ API.
- **ສະຖານະ:** ເລີ່ມຈາກ [crate index](../../stack/README.md) ຫຼື [ການຮອງຮັບ platform](../../README.md#platform-support) ສຳລັບສິ່ງທີ່ໃຊ້ໄດ້ດຽວນີ້. [PLAN](../../PLAN.yaml) ລາຍເປົ້າໝາຍປັດຈຸບັນ, [TODO](../../TODO.yaml) ລາຍວຽກສະເພາະທີ່ເປີດຢູ່, ແລະ [ROADMAP](../../ROADMAP.yaml) ວາງເປົ້າໝາຍ platform ໄລຍະຍາວ.

## ລອງໃນສິບນາທີ

AnTT, ຕົວກວດຂໍ້ພິສູດ, build ດ້ວຍ Cargo ໃນ Linux ແລະ Mac Apple silicon. ທ່ານຕ້ອງການ Git ແລະ [rustup](https://rustup.rs); ການ run `cargo` ຄັ້ງທຳອິດຕິດຕັ້ງ toolchain ທີ່ກຳນົດໄວ້.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

ຄຳສັ່ງສຸດທ້າຍກວດ standard library ຂອງ AnTT. ແຖວສຸດທ້າຍຄວນບອກວ່າ declaration ຈັກອັນຖືກຮັບ, ແລະ `0 not`. ດຽວນີ້ທ່ານສາມາດປ່ຽນຂໍ້ພິສູດໃນ `antt/lib` ແລ້ວກວດອີກ. [ການ build AnTT ໃນ macOS](../../antt/docs/building-on-macos.md) ມີລາຍລະອຽດ, ແລະ [primer](../../antt/docs/primer.md) ສອນພາສາ. compiler Rattle ເປັນ build ທີ່ດົນກວ່າ, ໃນ x86-64 Linux: ເບິ່ງ [ການ build ຈາກ source](../../rattle/README.md#building-from-source).

## pull request ທຳອິດຂອງທ່ານ

| ຂັ້ນຕອນ | ສິ່ງທີ່ຕ້ອງເຮັດ |
|---|---|
| 1. ເລືອກສິ່ງນ້ອຍໜຶ່ງອັນ | ຄຳພິມຜິດ, ຂັ້ນຕອນບໍ່ຈະແຈ້ງໃນເອກະສານ, ຫຼື [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork ແລະ branch | Fork repository ນີ້ໃນ GitHub ແລະ ສ້າງ branch ຕັ້ງຊື່ຕາມການປ່ຽນແປງ |
| 3. ເຮັດການປ່ຽນແປງ | ຫົວຂໍ້ດຽວ. Commit, ແລ່ນ `python3 tools/check.py` ແລະ ແກ້ສິ່ງທີ່ມັນລາຍງານ (ຈຳເປັນ) |
| 4. ເປີດ pull request | ເຂົ້າ `main`. ໃສ່ແຖວທີ່ຄຳສັ່ງພິມໄວ້ໃນ template, ແລະ ບອກວ່າ AI model ໃດຊ່ວຍ, ຖ້າມີ |
| 5. ອ່ານຄຳຕອບ | ການກວດ ແລະ review ກັບມາ. ແກ້ສິ່ງທີ່ພົບແລ້ວ push ອີກ; ມັນ merge ເມື່ອການກວດທັງໝົດຜ່ານ |

## ການປຽບທຽບ Open Rattle

ທຸກ fork ຂອງ Rattle, ຈັດອັນດັບຕາມ commit ຂອງຕົນເອງ. stats job ໃນ [`tools/site-stats`](../../tools/site-stats) ນັບຄືນ ແລະ ແຕ້ມຕາຕະລາງນີ້ໃໝ່ທຸກສອງສາມນາທີ; ຄລິກເພື່ອເບິ່ງຕາຕະລາງດຽວກັນເປັນຂໍ້ຄວາມ.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## ສິ່ງທີ່ພວກເຮົາເພີ່ມໃສ່ Rattle ຕົ້ນສະບັບ

Open Rattle ເລີ່ມຈາກ [Rattle ຂອງ Anthropic](https://github.com/anthropics/rattle) ແລະ ຮັກສາທຸກສິ່ງທີ່ມັນມີ. ຕາຕະລາງນີ້ນັບຄຸນສົມບັດທີ່ສຳເລັດແລ້ວຂອງທັງສອງ; ຕາຕະລາງຍັງຢູ່ໃນ [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

ນັບຕາມລາຍການຄຸນສົມບັດຂອງພວກເຮົາເອງ, ທັງທີ່ວາງແຜນ ແລະ ບໍ່ວາງແຜນ. ສ່ວນຫຼາຍທີ່ພວກເຮົາເພີ່ມໄດ້ test ແລ້ວ, ແຕ່ຍັງບໍ່ໄດ້ພິສູດ.

<!-- original:end -->

## ການຮອງຮັບ platform

Rattle ເຮັດແລ້ວຫຼາຍປານໃດ, ນັບເປັນຈຳນວນ: 25/150 ໝາຍວ່າ 25 ໃນ 150 ສຳເລັດແລ້ວ, ແລະ ຈຳນວນຄົບແມ່ນສີຂຽວ. ທຸກຄຸນສົມບັດມີແຖວ ແລະ checkpoint ຂອງຕົນ: ຕາຕະລາງ UI ສະແດງແຕ່ລະ click, key ແລະ menu ໃນແຕ່ລະ platform, ແລະ ລາຍການຂ້າງລຸ່ມບອກຊື່ test ທີ່ຢູ່ເບື້ອງຫຼັງແຕ່ລະຄຸນສົມບັດທີ່ສຳເລັດ; [ROADMAP.yaml](../../ROADMAP.yaml) ອະທິບາຍລະດັບຂໍ້ພິສູດ A1 ຫາ A3. ຕາຕະລາງດຽວກັນຢູ່ໃນ [openrattle.org](https://openrattle.org/#support). ທັງສອງສ້າງຈາກ [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) ໃນ `main` ແລະ ຕິດຕາມມັນໂດຍອັດຕະໂນມັດ: ຄຸນສົມບັດປ່ຽນເປັນສີຂຽວບໍ່ຈັກນາທີຫຼັງ pull request ທີ່ເຮັດມັນສຳເລັດເຂົ້າມາ.

<!-- support:start -->

🟢 ສຳເລັດ: ທຸກ checkpoint ເຮັດແລ້ວ · 🟡 ກຳລັງພັດທະນາ: 25/150 ໝາຍວ່າ 25 ໃນ 150 ແລ້ວ · 🔴 ບໍ່ໄດ້ວາງແຜນ · ⚪ ບໍ່ກ່ຽວຂ້ອງ

**ລະບົບປະຕິບັດການ ແລະ processor**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Front end ແລະ UI: ທຸກຄຸນສົມບັດໃນທຸກ platform**

**ໃຊ້ໄດ້ຫຼາຍປານໃດ, ນັບເປັນຈຳນວນ**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Mouse, trackpad ແລະ ປາກກາ**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad ແລະ ໂທລະສັບ ແລະ tablet Android ຮັບ mouse ຫຼື trackpad ຄືກັບຄອມພິວເຕີ; iPhone ສະແດງ pointer ຜ່ານການຕັ້ງຄ່າ AssistiveTouch ເທົ່ານັ້ນ. ແຫຼ່ງ: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input ໃນຈໍໃຫຍ່](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**ຈໍສຳຜັດ**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS ຢູ່ນີ້ເພາະ Mac ທີ່ມີຈໍສຳຜັດເລີ່ມວາງຂາຍໃນເດືອນພະຈິກ 2026; ໃນ Mac ອື່ນ ແຖວເຫຼົ່ານີ້ຕ້ອງການ iPad ທີ່ຕໍ່ດ້ວຍ Sidecar. ແຫຼ່ງ: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, ການອອກແບບສຳລັບ macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**ແປ້ນພິມ, ຂໍ້ຄວາມ ແລະ clipboard**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

shortcut ພາຍໃນ app ຍັງໃຊ້ໄດ້ໃນ iPhone, iPad ແລະ Android ດ້ວຍແປ້ນພິມ hardware. shortcut ທົ່ວລະບົບ, ທີ່ໃຊ້ໄດ້ຂະນະ app ອື່ນຢູ່ດ້ານໜ້າ, ແມ່ນສຳລັບລະບົບ desktop: ພວກເຮົາບໍ່ພົບ call iOS ສຳລັບມັນ, ແລະ ໃນ Android ມີແຕ່ accessibility service ເຫັນ key ທີ່ຕັ້ງໃຈໃຫ້ app ອື່ນ. ແຫຼ່ງ: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**ຊ່ອງ form**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**ການເລື່ອນ ແລະ layout**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Menu, dialog ແລະ pop-up**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**component ສຳເລັດຮູບ**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**ຮູບລັກ, media ແລະ animation**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Accessibility ແລະ ພາສາ**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Component**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Signal ແລະ state**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**ວຽກ async ແລະ timer**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**ໜ້າ ແລະ routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**ໜ້າເວັບ**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Server function**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**App ໃນຄອມພິວເຕີ ຫຼື ໂທລະສັບ**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad ແລະ Android ຍັງເປີດຫຼາຍໜ້າຕ່າງຂອງ app ດຽວ, ແລະ iPadOS 26 ມີ menu bar ສຳລັບ app. ການສັ່ນກວມ Vibration API ຂອງເວັບ (ບໍ່ມີໃນທຸກບຣາວເຊີ), trackpad Mac ແລະ ອຸປະກອນ Windows ທີ່ມີມັນ. ແຫຼ່ງ: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**ເຄື່ອງມືນັກພັດທະນາ**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Infra: ແລ່ນ ແລະ deploy**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Infra: storage, ຖານຂໍ້ມູນ, queue ແລະ AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Infra: ມີແຕ່ provider ດຽວ**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Sign in, ບັນຊີ ແລະ cloud save**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a ໝາຍວ່າເອກະສານຂອງ provider ເອງບໍ່ສະແດງບໍລິການນັ້ນ. GitHub, Amazon ແລະ X ບໍ່ໃຫ້ ID token ສຳລັບຜູ້ໃຊ້, ດັ່ງນັ້ນ Rattle ຈະຖາມ API ຂອງເຂົາວ່າໃຜ sign in. Amazon ແລະ LinkedIn ບໍ່ມີເອກະສານວິທີຖອນສິດເຂົ້າເຖິງຈາກໂປຣແກຣມ. ວຽກນີ້ຕິດຕາມໃນ #70. ແຫຼ່ງ: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Chip, Python ແລະ PyTorch: compile ແລະ run**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

ຄຳນ້ອຍໆບອກຊື່ເຄື່ອງມືຂອງຜູ້ຜະລິດທີ່ Rattle ຈະໃຊ້. Python ແລະ PyTorch ບໍ່ແມ່ນ chip: ຖັນຂອງມັນບອກວ່າສິ່ງດຽວກັນໄປຮອດໂຄ້ດທີ່ຂຽນໃນນັ້ນແນວໃດ. RISC-V ແມ່ນ processor, ດັ່ງນັ້ນໂປຣແກຣມແລ່ນເທິງມັນໂດຍກົງ ແລະ ບໍ່ມີຫຍັງຖືກສຳເນົາໄປຫາມັນ. ວຽກຕິດຕາມໃນ #22 ສຳລັບ GPU, #24 ສຳລັບ TPU, Trainium ແລະ Inferentia, #14 ສຳລັບ RISC-V ແລະ #26 ສຳລັບ Python ແລະ PyTorch. ແຫຼ່ງ: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Chip, Python ແລະ PyTorch: ຄະນິດສາດ, model ແລະ chip ຫຼາຍອັນ**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium ແລະ Inferentia ບໍ່ເຜີຍແຜ່ instruction set, ດັ່ງນັ້ນ Rattle ໄປຮອດມັນຜ່ານ StableHLO ແລະ compiler ຂອງມັນເອງ. ແຫຼ່ງ: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch ໃນ Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Chip, Python ແລະ PyTorch: ເຄື່ອງມື, test ແລະ ຂໍ້ພິສູດ**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

compiler, driver ແລະ chip ຂອງຜູ້ຜະລິດຖືກເຊື່ອໃຈ, ບໍ່ໄດ້ພິສູດ.

**ທົ່ວ stack**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**ພາສາ: ທຸກຄຸນສົມບັດ**

**ສຳເລັດ**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**ກຳລັງພັດທະນາ**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**ບໍ່ໄດ້ວາງແຜນ**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Standard library: ທຸກຄຸນສົມບັດ**

**ສຳເລັດ**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**ກຳລັງພັດທະນາ**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Compiler: ທຸກຄຸນສົມບັດ**

**ສຳເລັດ**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**ກຳລັງພັດທະນາ**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**ບໍ່ໄດ້ວາງແຜນ**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**ຂໍ້ພິສູດ: ທຸກຄຸນສົມບັດ**

**ສຳເລັດ**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**ກຳລັງພັດທະນາ**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**ເຄື່ອງມື: ທຸກຄຸນສົມບັດ**

**ສຳເລັດ**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**ກຳລັງພັດທະນາ**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend ແລະ server: ທຸກຄຸນສົມບັດ**

**ສຳເລັດ**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**ກຳລັງພັດທະນາ**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud ແລະ infrastructure: ທຸກຄຸນສົມບັດ**

**ສຳເລັດ**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**ກຳລັງພັດທະນາ**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, accelerator ແລະ Python: ທຸກຄຸນສົມບັດ**

**ສຳເລັດ**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**ກຳລັງພັດທະນາ**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## ບ່ອນທີ່ດີສຳລັບຊ່ວຍ

| ດ້ານ | ຕົວຢ່າງ | ຕ້ອງການ Rattle build? |
|---|---|---|
| ເອກະສານ | ຄຳພິມຜິດ, ຂັ້ນຕອນບໍ່ຈະແຈ້ງ, ຕົວຢ່າງເພີ່ມ | ບໍ່ |
| ເຄື່ອງມື AnTT | `antt-lsp`, formatter, ຂໍ້ຄວາມ error | ບໍ່, AnTT build ດ້ວຍ Cargo |
| Mac | AnTT build ແລະ cache ໃນ Apple silicon: [ວິທີ](../../antt/docs/building-on-macos.md) | ບໍ່ |
| ຂໍ້ພິສູດ ແລະ ຕົວຢ່າງ | ໂປຣແກຣມໃໝ່ທີ່ຢືນຢັນແລ້ວໃນ [ຕົວຢ່າງ](../../rattle/examples) | ແມ່ນ |
| Compiler ແລະ library | Diagnostic, function library ທີ່ມີ contract | ແມ່ນ |
| ວິໄຈ | [ຄຳຖາມທີ່ເປີດຢູ່](../../README.md#open-questions) ຂ້າງລຸ່ມ | ເປີດ issue ກ່ອນ |

ໃນ Mac, ເລີ່ມຈາກ [AnTT](../../antt/docs/building-on-macos.md): ມັນ build ໃນປະມານສິບນາທີ. compiler Rattle ເຕັມ build ໃນ x86-64 Linux ແລະ ໃຊ້ເວລາຫຼາຍຊົ່ວໂມງ; ໃນ Mac VM x86-64 Linux ໃຊ້ໄດ້. ເປົ້າໝາຍແມ່ນ Linux, macOS, Windows, iOS, Android, ເວັບ, ARM64, RISC-V ແລະ GPU. [ແຜນທີ່ທາງ](../../ROADMAP.yaml) ມີ tracking issue ສຳລັບແຕ່ລະອັນ.

## ວິທີທີ່ພວກເຮົາເຮັດວຽກ

- ຍິນດີຮັບທຸກການປະກອບສ່ວນ, ບໍ່ວ່າໃຜ ຫຼື ຫຍັງຂຽນ. ບອກຖ້າ LLM ຊ່ວຍ. PR template ຖາມ.
- ທ່ານຮັບຜິດຊອບ PR ຂອງທ່ານ. ພ້ອມອະທິບາຍມັນ.
- ຂໍ້ພິສູດຖືກກວດໂດຍ AnTT, ດັ່ງນັ້ນຂໍ້ພິສູດທີ່ຜ່ານຖືກນັບ, ບໍ່ວ່າຈະຂຽນແນວໃດ.
- ການປ່ຽນແປງຕໍ່ [ຖານທີ່ເຊື່ອໃຈ](../../CONTRIBUTING.yaml) ໄດ້ຮັບການ review ຢ່າງລະມັດລະວັງໂດຍຄົນ, ເພາະ bug ດຽວຢູ່ນັ້ນສາມາດເຮັດໃຫ້ຂໍ້ພິສູດປອມຜ່ານໄດ້.
- ມີເມດຕາ. ຫຼາຍຄົນຢູ່ນີ້ໃໝ່ກັບ formal verification. [ກົດລະບຽບຊຸມຊົນ](../../.github/CODE_OF_CONDUCT.md) ຂອງພວກເຮົາບອກສິ່ງທີ່ຢາກເຫັນ, ສິ່ງທີ່ຄວນງົດ ແລະ ວິທີບອກພວກເຮົາເມື່ອມີຫຍັງຜິດ.

---

*ສ່ວນທີ່ເຫຼືອຂອງ README ນີ້ມາຈາກ upstream ແລະ ອະທິບາຍ Rattle ຕາມທີ່ Anthropic ເຜີຍແຜ່.*

> [!WARNING]
> Rattle ຍັງບໍ່ໄດ້ audit ຄວາມປອດໄພ, ດັ່ງນັ້ນບໍ່ຄວນໃຊ້ສຳລັບການ deploy ຫຼື ຢືນຢັນໂຄ້ດທີ່ບໍ່ໜ້າເຊື່ອຖື ຫຼື ອັນຕະລາຍ.

Rattle ແມ່ນພາສາຄ້າຍ Rust ທີ່ມີ dependent type ດ້ວຍເປົ້າໝາຍຕໍ່ໄປນີ້:

- **ຄວາມຖືກຕ້ອງ**: Rattle ເຮັດໃຫ້ຢືນຢັນໂປຣແກຣມທົ່ວໄປໄດ້ຕັ້ງແຕ່ຕົ້ນຈົນຈົບ, ລົງຮອດ byte ຂອງ executable ທີ່ແລ່ນໃນ processor ເປົ້າໝາຍ. ມັນລວມ memory safety ຕາມ default ແຕ່ຂະຫຍາຍໄດ້ຮອດຂໍ້ພິສູດ functional correctness ຂອງລະບົບໃຫຍ່, ແລະ ບອກຢ່າງຈະແຈ້ງເຖິງການສົມມຸດກ່ຽວກັບສະພາບແວດລ້ອມຂອງມັນ.
- **compile ໄວ**: Rattle ຕັ້ງເປົ້າ debug build ໄວກວ່າ Rust 10x ແລະ incremental build ທີ່ໄວ, ໜ້ອຍກວ່າ 100ms ຈາກການແກ້ໄຂຮອດ binary ໃນ incremental mode.
- **binary ໄວ**: Rattle ມີຄວາມສາມາດສະແດງອອກເທົ່າ Rust ແລະ ເໝາະກັບ systems programming ລະດັບຕ່ຳ, ຈາກ OS kernel ແລະ driver ຮອດ language runtime ແລະ distributed system. ມັນມີ O3 backend ທີ່ຢືນຢັນຄົບຖ້ວນ ແລະ self-hosted ເຊິ່ງແຂ່ງຂັນກັບ LLVM O3 ໄດ້.

ພວກເຮົາສ້າງ Rattle ເພື່ອໃຫ້ພັດທະນາໂປຣແກຣມທົ່ວໄປປະສິດທິພາບສູງ ທີ່ມີການຮັບປະກັນຄວາມຖືກຕ້ອງເຂັ້ມແຂງ ແລະ trusted codebase ທີ່ຂ້ອນຂ້າງນ້ອຍ. ການອອກແບບ Rattle ຕັ້ງໃຈໃຫ້ຂະຫຍາຍໄປ codebase ໃຫຍ່ ແລະ ຕາມຄວາມສະຫຼາດຂອງ model ທີ່ເພີ່ມຂຶ້ນ, ບ່ອນທີ່ model ສະຫຼາດກວ່າສາມາດຊ່ວຍຂຽນຂໍ້ພິສູດສຳລັບ implementation ທີ່ຊັບຊ້ອນຂຶ້ນ. ພວກເຮົາເຊື່ອວ່າ formal verification ແມ່ນເທັກໂນໂລຊີສຳຄັນສຳລັບການພັດທະນາ software ທີ່ຖືກຕ້ອງ ແລະ ປອດໄພ ເມື່ອ LLM ຂຽນໂຄ້ດສ່ວນຫຼາຍ.

repository ນີ້ມີສ່ວນສຳຄັນຫຼາຍອັນ:

| Folder | ເນື້ອໃນ |
|---|---|
| [`rattle/`](../../rattle/README.md) | ພາສາ Rattle: compiler, program logic, standard library ແລະ ຕົວຢ່າງ |
| [`antt/`](../../antt/README.md) | AnTT, dependent type theory ແລະ proof assistant ທີ່ໃຊ້ຂຽນ contract ແລະ ຂໍ້ພິສູດ |
| [`x86-model/`](../../x86-model/README.md) | formal model ຂອງ processor x86 ແລະ process Linux, ທັງ Lean ແລະ AnTT |

## ພາບລວມ

function ຂອງ Rattle ໝາຍດ້ວຍ contract `requires` ແລະ `ensures`, ເຊິ່ງຂຽນດ້ວຍ AnTT. ຕົວຢ່າງ, accessor ນີ້ຂອງ [`Vec` ອັນໜຶ່ງ](../../rattle/tests/programs/vec/vec/src/lib.rt) ບໍ່ມີ bounds check, ເພາະຜູ້ເອີ້ນແຕ່ລະຄົນພິສູດວ່າ index ຢູ່ໃນຂອບເຂດ.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle ມີ formal semantics ທີ່ກຳນົດຄົບຖ້ວນເທິງ MIR, ຮູບແທນລະດັບກາງຂອງ compiler, ແລະ contract ຂອງ function ຖືກຍົກເປັນ proof obligation ເທິງ MIR ຂອງມັນ. ຈາກນັ້ນ compiler ແປງ MIR ລົງເປັນ executable x86 Linux ຜ່ານ backend ທີ່ຢືນຢັນແລ້ວ, ແລະ ແຕ່ລະ backend ຕ້ອງພິສູດວ່າມັນຮັກສາ semantics ຂອງໂປຣແກຣມເດີມ. ເພາະ surface language ປັດຈຸບັນຍັງບໍ່ມີ semantics ກຳນົດ, ການ compile ຂອງ frontend ຈາກ source Rattle ເປັນ MIR ຈຶ່ງຖືກເຊື່ອໃຈ.

compiler ເອງຖືກ [bootstrap ໂດຍກົງຈາກ AnTT](../../rattle/README.md#bootstrapping). ເບິ່ງ [threat model](../../rattle/docs/THREAT_MODEL.md) ສຳລັບລາຍລະອຽດເພີ່ມເຕີມ.

## Demo

### Rattle

- [compiler ທີ່ຢືນຢັນແລ້ວ](../../rattle/examples/exprc/README.md) ຈາກພາສາ expression ນ້ອຍໄປຫາ executable x86. specification ຂອງມັນເປັນພຽງ interpreter, ແລະ theorem ຂອງມັນມີແຖວດຽວ: ເມື່ອ Linux load ແລະ run byte ທີ່ມັນສ້າງ, ມັນພິມສິ່ງທີ່ interpreter ຄືນມາ.
- [zlib ທີ່ຢືນຢັນແລ້ວ](../../rattle/examples/zlib/README.md) ທີ່ decompress ໄຟລ໌ທັງໝົດໄວປະມານ 1.5x ຂອງ libdeflate, library ທີ່ບໍ່ໄດ້ຢືນຢັນທີ່ໄວທີ່ສຸດໃນ benchmark ເບື້ອງຕົ້ນຂອງພວກເຮົາ. implementation ສາມອັນຕອບ specification 500 ແຖວອັນດຽວກັນ, ແລະ ແມ່ນແຕ່ inline AVX-512 assembly ກໍພິສູດແລ້ວ.
- [ray tracer ທີ່ຢືນຢັນແລ້ວ](../../rattle/examples/ray_tracer/README.md), ພິສູດຈາກຟີຊິກເທິງຈຳນວນຈິງ ລົງຮອດ floating point, SIMD ແລະ thread. specification ຂອງມັນພິສູດແລ້ວວ່າ converge ຫາ rendering equation, ແລະ implementation ແຂ່ງຂັນກັບ ray tracer ອຸດສາຫະກຳໄດ້ໃນຮູບຊົງຫຼາຍລ້ານ (ເບື້ອງຕົ້ນ).

### AnTT

- [Mathlib ຂອງ Lean ເກືອບທັງໝົດ](../../antt/mathlib/README.md), ເປັນ library AnTT: theorem ຫຼາຍກວ່າ 230,000, ແປ ແລະ ກວດແລ້ວ.
- [ຂໍ້ພິສູດ Lean ທີ່ມີຢູ່ຂອງ Generalized Riemann Hypothesis](../../antt/mathlib/README.md), ອີງໃສ່ຂໍ້ພິສູດຂອງ Levent Alpöge ກັບ Claude, ແລະ ແປເປັນ proof term AnTT 1.4 GB ແລະ ກວດແລ້ວ. checker ອັນດຽວກັນທີ່ຢືນຢັນໂປຣແກຣມ Rattle ຂອງທ່ານ ຂະຫຍາຍໄດ້ຮອດຄະນິດສາດວິໄຈ. ໝາຍເຫດວ່າຂໍ້ພິສູດນີ້ຍັງບໍ່ໄດ້ peer review.

### formal model ຂອງ processor x86

- [Linux boot ເທິງ model](../../x86-model/x86-examples/README.md), ຈາກ reset ຮອດ shell ເທິງ processor ສີ່ອັນ. ມັນຍັງ boot Linux ໂຕທີສອງພາຍໃນ virtual machine ໄດ້. model ປະຕິບັດໄດ້ (ໃນ Lean) ແລະ ຄົບພໍທີ່ຈະ run kernel ແທ້.
- [app user-space ເຕັມ](../../x86-model/x86-examples/README.md), ເຊັ່ນ GCC, Python, Java ພ້ອມ JIT, nginx ແລະ Doom ແລ່ນໄດ້. ແມ່ນແຕ່ Lean ກໍແລ່ນເທິງ model, ບ່ອນທີ່ມັນກວດຂໍ້ພິສູດກ່ຽວກັບ model ຂະນະແລ່ນເທິງ model.
- [compiler ທີ່ຢືນຢັນແລ້ວສຳລັບພາສາ expression ນ້ອຍໃນ Lean](../../x86-model/x86-demo/README.md), ຄູ່ຂອງອັນ Rattle, ສະແດງວິທີພິສູດໂປຣແກຣມທຽບກັບ model.

## ການເລີ່ມຕົ້ນ

- ເພື່ອຂຽນໂປຣແກຣມ Rattle, [build compiler](../../rattle/README.md#building-from-source) ແລ້ວອ່ານ [ຄູ່ມື](../../rattle/docs/GUIDE.md).
- ເພື່ອຮຽນ AnTT, ອ່ານ [primer](../../antt/docs/primer.md).
- ເພື່ອເຮັດວຽກກັບ AI model, ໃຫ້ [skills](../../skills) ແກ່ມັນ. ມັນຕາມຮູບແບບ Agent Skills, ດັ່ງນັ້ນທ່ານສຳເນົາໄປໃສ່ folder skills ຂອງເຄື່ອງມືຂອງທ່ານໄດ້.
- ເພື່ອ run binary ເທິງ model processor x86, ຕາມ [ຄຳແນະນຳ build](../../x86-model/README.md#building) ແລະ ເບິ່ງ [app demo](../../x86-model/x86-examples/README.md).

## ຂໍ້ພິຈາລະນາຄວາມປອດໄພ

[threat model](../../rattle/docs/THREAT_MODEL.md) ລາຍ trusted base, ແລະ ຊ່ອງໂຫວ່ທີ່ຮູ້ແລ້ວ. [README ຂອງ AnTT](../../antt/README.md#trusted-base) ອະທິບາຍ trusted base ຂອງ proof checker.

- AnTT ແລະ Rattle ທັງສອງມີຊ່ອງໂຫວ່ທີ່ຮູ້ແລ້ວ, ແລະ ອາດມີອີກ. ກະລຸນາຢ່າໃຊ້ອັນໃດໃນ production.
- ການ bootstrap toolchain Rattle ຂຶ້ນກັບ AnTT, ເຊິ່ງປັດຈຸບັນຍັງບໍ່ໄດ້ຢືນຢັນ, ແລະ AnTT ໃຊ້ toolchain Rust. theorem ກ່ຽວກັບ compiler Rattle ບໍ່ໄດ້ໃຊ້ກັບ executable `rattle` ຢ່າງເຂັ້ມງວດ ເພາະມັນ link AnTT ແລະ musl ແບບ static.
- ຂໍ້ພິສູດຂອງພວກເຮົາສິ້ນສຸດທີ່ model ຂອງ x86 ແລະ Linux, ເຊິ່ງການກົງກັບຂອງແທ້ຖືກ test, ບໍ່ໄດ້ພິສູດ. ມັນສົມມຸດເຖິງສະພາບແວດລ້ອມ, ແລະ ບໍ່ມີຫຍັງກວດມັນຕອນ run. ຕົວຢ່າງ, ມັນສົມມຸດວ່າ processor ແລະ kernel ບໍ່ມີ bug, ບໍ່ມີ debugger ຕໍ່ຢູ່, ແລະ ບໍ່ມີໃຜ (ລວມທັງໂປຣແກຣມເອງ) ຂຽນໃສ່ memory ຂອງມັນຜ່ານ `/proc`. ເບິ່ງ [ບົດສະຫຼຸບ threat model](../../rattle/docs/THREAT_MODEL.md#the-machine) ແລະ ລາຍການການສົມມຸດເຕັມສຳລັບ [Linux](../../x86-model/x86-user/docs/CLAIM.md) ແລະ [processor](../../x86-model/x86/docs/CLAIM.md).
- ການກວດບໍ່ປ້ອງກັນຈາກໄຟລ໌ build ທີ່ເປັນສັດຕູ ຫຼື cache ປອມ. ຢ່າແບ່ງປັນ cache ຂອງ AnTT ຫຼື Bazel ກັບຄົນ ຫຼື job ທີ່ທ່ານບໍ່ເຊື່ອໃຈ.
- Rattle ບໍ່ຮັບປະກັນຫຍັງສຳລັບໂປຣແກຣມທີ່ build ໂດຍບໍ່ມີຂໍ້ພິສູດ.
- script ໃນ folder `tools` ແລະ `tests` ສຳລັບ input ທີ່ເຊື່ອໃຈເທົ່ານັ້ນ.

## ຄຳຖາມທີ່ເປີດຢູ່

- **Effects**: contract ບອກໄດ້ວ່າ function ເອີ້ນ system call ໃດ ແລະ ມັນອາດ panic ຫຼື ບໍ່ຈົບ, ແຕ່ແຕ່ລະຄຳຖະແຫຼງມີກົນໄກຂອງຕົນ. ພວກເຮົາສາມາດລວມມັນດ້ວຍ effect system ໃນ surface language ໄດ້ບໍ?
- **ຄວາມອ່ານງ່າຍຂອງ contract**: ເຮັດແນວໃດໃຫ້ contract ອ່ານໄດ້ສຳລັບຄົນທີ່ບໍ່ຄຸ້ນກັບ AnTT? ແລະ ຈະອອກແບບ "ຂຸມແຫ່ງຄວາມສຳເລັດ" ສຳລັບການນຳໃຊ້ formal methods ແນວໃດ?
- **ພິສູດ abort-freedom ກັບ stack ແລະ heap overflow**: semantics ຂອງ Rattle model stack ແລະ heap overflow ແຕ່ປັດຈຸບັນບໍ່ມີກົນໄກກັນມັນອອກ. ຂອບເຂດຊັບພະຍາກອນຄວນມີຮູບແນວໃດໃນ contract ແລະ ສົ່ງຕໍ່ໄປ optimizing backend ແນວໃດ?
- **ພິສູດ liveness ແລະ constant time**: ພວກເຮົາພິສູດ termination ໄດ້ ແຕ່ບໍ່ສາມາດສະແດງ liveness ຫຼື ຄຸນສົມບັດຄວາມປອດໄພກ່ຽວກັບ timing ຫຼື side channel.
- **ພິສູດ FFI**: ການເອີ້ນ C ເອົາ contract ທີ່ປະກາດເປັນ axiom, ແລະ ບໍ່ມີ theorem ກວມ executable ຜົນລັບ. ມີວິທີງ່າຍປະກອບ theorem ຂ້າມພາສາບໍ?
- **Rattle ສຳລັບ kernel development**: Rattle ເໝາະກັບ kernel ທີ່ຮັບປະກັນສູງ ແຕ່ຕ້ອງການ freestanding target, model ຂອງ hardware, ແລະ assembly stub ທີ່ບໍ່ຕາມ calling convention.
- **target ເພີ່ມເຕີມ**: library crate ຄວນຖືກພິສູດຂ້າມ architecture ແລະ OS ຫຼາຍອັນແນວໃດ? ປັດຈຸບັນພວກເຮົາຮອງຮັບແຕ່ x86-64 Linux ທີ່ບໍ່ມີ glibc.
- **ການຂະຫຍາຍ verification**: ປັດຈຸບັນ Rattle ຢືນຢັນ process Linux userspace ດຽວ. ມັນຈະຂະຫຍາຍໄປ theorem ສຳລັບ distributed system ໃຫຍ່ແນວໃດ?
- **ການນຳໃຊ້ເທື່ອລະນ້ອຍ**: ເຮັດແນວໃດໃຫ້ນຳ Rattle ເຂົ້າໃຊ້ເທື່ອລະນ້ອຍໄດ້ງ່າຍໃນ Rust crate graph ທີ່ມີຢູ່ ແລະ ຈາກ ecosystem ພາສາອື່ນ, ເຊັ່ນ JavaScript, JVM ແລະ .NET?
- **ການຈັດການ toolchain ແລະ ແພັກເກດ**: ປັດຈຸບັນ Rattle ສົມມຸດການຕັ້ງຄ້າຍ monorepo ທີ່ຂັບໂດຍ Bazel ແລະ ບໍ່ມີ package registry ໃດ.

## ຄຳຂອບໃຈ

Rattle ສ້າງເທິງວຽກຫຼາຍທົດສະວັດຈາກຊຸມຊົນພາສາຂຽນໂປຣແກຣມ. ພວກເຮົາເປັນໜີ້ບຸນຄຸນຫຼາຍທີ່ສຸດຕໍ່:

- **Rust**: syntax, ລະບົບ type, MIR, ແລະ standard library ຂອງ Rattle ລ້ວນຕາມ Rust, ແລະ borrow checker ຂອງພວກເຮົາຕາມ Polonius. ການອອກແບບ pinning ມາຈາກບົດຄວາມຂອງ withoutboats, ໂດຍສະເພາະ Pinned Places (withoutboats, 2024).
- **RustBelt ແລະ ຜູ້ສືບທອດ**: program logic ຂອງພວກເຮົາສ້າງເທິງ Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) ແລະ ວຽກຕໍ່ (Gäher et al., OOPSLA 2026), ແລະ Nola (Matsushita et al., PLDI 2025).
- **Semantics**: semantics ຂອງ MIR ດຶງຈາກ MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023), ແລະ VIP (Lepigre et al., POPL 2022).
- **Termination ແລະ ການປອດ deadlock**: ພວກເຮົາຕາມ Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015), ແລະ Ghost Signals (Reinhard et al., CAV 2021).
- **ການ compile ທີ່ຢືນຢັນແລ້ວ**: ຂໍ້ພິສູດ backend ຂອງພວກເຮົາຕາມເອກະສານກ່ຽວກັບ CompCert (Leroy, CACM 2009) ແລະ Concurrent CompCert (Cuellar et al., Princeton TR 2020), ພ້ອມກັບ Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Compiler ແລະ runtime**: ພວກເຮົາເອົາວິທີ generics ຈາກ Swift, optimization ຫຼາຍອັນຈາກ LLVM, ການອອກແບບ data-oriented ຂອງ compiler ຈາກ Zig, ແລະ ການອອກແບບ allocator ຈາກ Mimalloc (Leijen et al., APLAS 2019).
- **Type theory**: AnTT implement Cartesian cubical type theory (Angiuli et al., MSCS 2021) ພ້ອມ higher inductive types (Cavallo et al., POPL 2019). ມັນດຶງຈາກ cooltt, redtt, Agda, ແລະ cctt ແລະ smalltt ຂອງ András Kovács, ແລະ library ຂອງມັນຕາມ Lean ແລະ Mathlib.
- **ການ model processor ແລະ memory**: ພວກເຮົາ implement non-deterministic operational semantics ມາດຕະຖານທີ່ອະທິບາຍ processor x86. instruction semantics ອີງໃສ່ manual ຂອງ Intel ແລະ AMD, ພ້ອມທັງການສັງເຄາະຂໍ້ມູນການທົດລອງ, ຄ້າຍ Stratified Synthesis (Heule et al., PLDI 2016). ພວກເຮົາ implement x86-TSO memory model (Sewell et al., CACM 2010).

ເບິ່ງ [ວຽກທີ່ກ່ຽວຂ້ອງຂອງ Rattle](../../rattle/RELATED_WORK.md), [ແຫຼ່ງຂອງ AnTT](../../antt/docs/sources.md), ແລະ [notice](../../NOTICE) ສຳລັບລາຍການເຕັມ.

## ຂອບໃຈ

ຂໍຂອບໃຈ [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) ແລະ [Latchkey](https://latchkey.dev) ທີ່ສະໜັບສະໜູນ Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## ໃບອະນຸຍາດ

Copyright 2026 Anthropic PBC

ໂຄ້ດຢູ່ພາຍໃຕ້ [Apache License 2.0](../../LICENSE), ຍົກເວັ້ນບ່ອນທີ່ `NOTICE` ຫຼື ໄຟລ໌ license ຂອງ folder ບອກເປັນຢ່າງອື່ນ. [`NOTICE`](../../NOTICE) ລາຍ notice ສຳລັບວຽກຂອງຄົນອື່ນ.
