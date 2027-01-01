# Open Rattle: ang open source na Rattle na maaari mong ambagan

<!-- intro:start -->
Ang Open Rattle ay open source community fork ng Rattle, programming language na gaya ng Rust na ang mga programa ay may dalang patunay na sinusuri ng makina.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Mga sponsor:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Maging sponsor →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Maligayang pagdating!** Ang Open Rattle ay open source community fork ng [Rattle](https://github.com/anthropics/rattle), ang wikang gaya ng Rust mula sa Anthropic na ang mga programa ay may kasamang patunay na sinusuri ng makina. Ang orihinal na proyekto ay research preview na hindi tumatanggap ng ambag. Kami ay tumatanggap: mula sa mga tao, mga AI agent, at mga taong gumagamit ng agent. Website: [openrattle.org](https://openrattle.org/). Chat: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Mga package: nakalista sa [crates.openrattle.org](https://crates.openrattle.org/); kahit sino ay maaaring [mag-publish ng sarili](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Tiyak ang pondo: lubos na napapanatili ang Open Rattle sa susunod na dalawang taon.** Bawat pull request ay sinusuri at pinagpapasyahan sa loob ng 24 oras.

**May nakitang butas sa seguridad o maling patunay na pumapasa? [Iulat ito rito nang pribado](https://github.com/openrattleorg/rattle/security/advisories/new).** Kahit anong GitHub account ay makapagpapadala ng ulat, at hindi mo kailangang magtanong muna sa amin. Mga maintainer lang ang makakakita. Huwag magbukas ng pampublikong issue para rito.

Huwag mahiyang magpadala ng anumang issue o pull request. Wala kaming bina-ban dahil sa tapat na pagkakamali, para lang sa sadyang malisyosong code. Mine-merge namin ang karamihan ng dumarating at mabilis kaming kumilos, kaya mabilis maipon dito ang mga ambag. Pampubliko ang mga tala ng maintainer (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` at `reviews/`), kaya matututo mula rito ang iyong AI. May mga programa ang Anthropic at OpenAI na nagbibigay sa mga open source contributor ng libreng Claude at Codex plan: makatutulong ang gawa mo rito sa iyong aplikasyon.

**Bago magbukas ng pull request, patakbuhin ang mga pagsusuri:** mag-commit, patakbuhin ang `python3 tools/check.py`, ayusin ang iniuulat nito, at i-paste ang linyang ini-print nito sa paglalarawan ng PR: ipinahahayag nito na berde ang iyong mga pagsusuri. Kung wala ito, o may pulang resulta, hindi tatakbo ang CI, hindi mame-merge ang PR at ibabalik ito ng bot. Pinipili ng command ang mga pagsusuri mula sa binago mo at ini-print ang hindi mapatakbo ng iyong computer. Ayos lang ang tapat na pagkakamali, dahil hindi iyon lulusot: sinusuri muli ng CI ang bawat pull request at walang mame-merge hangga't hindi pumapasa ang bawat pagsusuri. Kapag may bumagsak, ikaw o ang iyong AI ang mag-aayos at magpapadala ulit; hindi ito aayusin ng mga maintainer para sa iyo. Ang pangunahing maintainer ang nagpapatakbo ng CI sa mga pull request na gumagalaw sa core, at sumusuri sa mga ito.

> [!NOTE]
> Ang Open Rattle ay hindi kaanib o ineendorso ng Anthropic. Ang “Rattle” ay pangalan ng orihinal na proyekto ng Anthropic. Ang fork na ito ay pinatatakbo ng mga contributor nito, at ang aming mga pagbabago sa orihinal na mga file ay nasa Git history.

## Magsimula rito

| Ikaw ay | Magsimula sa |
|---|---|
| Bago sa Rattle | [Gabay](../../rattle/docs/GUIDE.md), pagkatapos ay ang [AnTT tutorial](../../antt/docs/primer.md) |
| Naghahanap ng magagawa | Tingnan ang [ROADMAP.yaml](../../ROADMAP.yaml) para sa pagkakasunod, at ang [mga bukas na pull request](https://github.com/openrattleorg/rattle/pulls) para hindi madoble ang gawa |
| Handang mag-ambag | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): paano napapasok ang pagbabago |
| Naghahanap ng malaking layunin | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, web, RISC-V, ARM64, GPU |
| Paano ginagawa ang pasya | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) at [MAINTAINERS](../../MAINTAINERS) |
| AI agent (o gumagamit nito) | [AGENTS.md](../../AGENTS.md) at ang mga [skill](../../skills), pagkatapos ay CONTRIBUTING.yaml |
| May PR para sa orihinal na proyekto | Buksan dito. Malugod namin itong susuriin |
| Nakakita ng butas sa seguridad | [Iulat nang pribado](https://github.com/openrattleorg/rattle/security/advisories/new), hindi kailangang magtanong muna |
| May tanong o ideya | [Magbukas ng issue](https://github.com/openrattleorg/rattle/issues/new) |

### Mapa ng repository

- **Code:** nasa [`rattle/`](../../rattle/README.md) ang wika, compiler at standard library; ang [`antt/`](../../antt/README.md) ang proof checker; ang [`stack/`](../../stack/README.md) ang web application stack. Ipinapakita ng crate index nito ang ginagawa ng bawat isa at mga dependency nito.
- **Dokumentasyon:** ang [mga gabay sa wika](../../rattle/docs/GUIDE.md) ay nasa `rattle/docs/`. Ang [`docs/`](../../docs/templates/project-yaml/README.md) sa root ay may mga YAML template ng proyekto; ang [`stack/docs/`](../../stack/docs/README.md) ay tool na gumagawa ng mga API page.
- **Katayuan:** Magsimula sa [crate index](../../stack/README.md) o [suporta sa platform](../../README.md#platform-support) para makita ang gumagana ngayon. Nakalista sa [PLAN](../../PLAN.yaml) ang mga kasalukuyang layunin, sa [TODO](../../TODO.yaml) ang mga tiyak na bukas na gawain, at sa [ROADMAP](../../ROADMAP.yaml) ang pangmatagalang layunin sa platform.

## Subukan sa sampung minuto

Ang AnTT, ang proof checker, ay binubuo gamit ang Cargo sa Linux at Apple silicon Mac. Kailangan mo ang Git at [rustup](https://rustup.rs); ini-install ng unang `cargo` run ang naka-pin na toolchain.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Sinusuri ng huling command ang AnTT standard library. Dapat iulat ng huling linya nito kung ilang deklarasyon ang tinanggap, at `0 not`. Maaari mo nang baguhin ang patunay sa `antt/lib` at suriin muli. May mga detalye ang [Pag-build ng AnTT sa macOS](../../antt/docs/building-on-macos.md), at itinuturo ng [tutorial](../../antt/docs/primer.md) ang wika. Mas matagal i-build ang Rattle compiler, sa x86-64 Linux: tingnan ang [pag-build mula sa source](../../rattle/README.md#building-from-source).

## Ang iyong unang pull request

| Hakbang | Ang gagawin |
|---|---|
| 1. Pumili ng maliit | Typo, malabong hakbang sa dokumento, o [magandang unang issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork at branch | I-fork ang repository sa GitHub at gumawa ng branch na nakapangalan sa pagbabago |
| 3. Gawin ang pagbabago | Isang paksa. Mag-commit, `python3 tools/check.py`, at ayusin ang iniuulat (kinakailangan) |
| 4. Magbukas ng pull request | Sa `main`. I-paste ang na-print na linya sa template at pangalanan ang AI model na tumulong |
| 5. Basahin ang mga sagot | Susunod ang mga pagsusuri at komento. Ayusin at i-push ulit; mame-merge kapag pumasa ang lahat |

## Paghahambing ng Open Rattle

Lahat ng fork ng Rattle ayon sa sariling commit.

<!-- forks:start -->

<!-- table:forks -->

| # | Fork | Its&nbsp;own&nbsp;commits | People | Stars |
|--:|---|---|--:|--:|
| 1 | **[openrattleorg/rattle](https://github.com/openrattleorg/rattle)** | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟩&nbsp;7,355 | 134 | 158 |
| 2 | [guizo-lang/guizo](https://github.com/guizo-lang/guizo) | 🟨&#8288;🟨&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&nbsp;1,129 | 47 | 11 |
| 3 | [ever-guild/rattle](https://github.com/ever-guild/rattle) | 🟨&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&nbsp;744 | 12 | 3 |
| 4 | [parasxos/rattle-arm64](https://github.com/parasxos/rattle-arm64) | 🟨&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&nbsp;671 | 2 | 3 |
| 5 | [lambda-world-zen/rattle-zen](https://github.com/lambda-world-zen/rattle-zen) | 🟨&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&nbsp;664 | 17 | 2 |
| 6 | [roscopeco/rattle](https://github.com/roscopeco/rattle) | 🟨&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&nbsp;558 | 1 | 0 |
| 7 | [by77er/rattle](https://github.com/by77er/rattle) | 🟨&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&nbsp;557 | 2 | 0 |
| 8 | [kixel-ai/rattle](https://github.com/kixel-ai/rattle) | 🟨&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&nbsp;513 | 2 | 0 |
| 9 | [springmin/rattle](https://github.com/springmin/rattle) | 🟨&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&nbsp;390 | 1 | 0 |
| 10 | [disturbing/rattled](https://github.com/disturbing/rattled) | 🟨&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&#8288;⬜&nbsp;348 | 4 | 1 |

<!-- /table -->

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Ang idinadagdag namin sa orihinal na Rattle

Ang Open Rattle ay mula sa [Rattle ng Anthropic](https://github.com/anthropics/rattle) at pinananatili ang lahat ng mayroon ito. Binibilang ng talahanayang ito ang mga tapos na feature para sa dalawa; nasa [openrattle.org](https://openrattle.org/#original) din ito.

<!-- original:start -->

<!-- table:original -->

| Part | Original&nbsp;Rattle | Open&nbsp;Rattle |
|---|---|---|
| Language | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟨&nbsp;65/79&nbsp;features | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟨&nbsp;68/79&nbsp;features |
| Standard&nbsp;library | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟨&nbsp;38/48&nbsp;features | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟨&nbsp;43/48&nbsp;features |
| Compiler | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;6/19&nbsp;features | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;7/19&nbsp;features |
| Proofs | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;4/8&nbsp;features | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;4/8&nbsp;features |
| Developer&nbsp;tools | 🟩&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;6/33&nbsp;features | 🟩&#8288;🟩&#8288;🟩&#8288;🟨&#8288;🟨&nbsp;22/33&nbsp;features |
| Front&nbsp;end&nbsp;and&nbsp;UI | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/178&nbsp;features | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟨&nbsp;154/178&nbsp;features |
| Web&nbsp;server&nbsp;and&nbsp;databases | 🟩&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;1/33&nbsp;features | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟨&nbsp;31/33&nbsp;features |
| Cloud,&nbsp;deploy&nbsp;and&nbsp;sign-in | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/72&nbsp;features | 🟩&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;14/72&nbsp;features |
| Systems&nbsp;it&nbsp;runs&nbsp;on | 🟩&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;1/23&nbsp;features | 🟩&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;3/23&nbsp;features |
| GPUs,&nbsp;AI&nbsp;chips&nbsp;and&nbsp;Python | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/52&nbsp;features | 🟩&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;8/52&nbsp;features |
| Everything | 🟩&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;121/545&nbsp;features | 🟩&#8288;🟩&#8288;🟩&#8288;🟨&#8288;🟨&nbsp;354/545&nbsp;features |
| Takes&nbsp;contributions | 🟥&nbsp;No | 🟩&nbsp;Yes |

<!-- /table -->

Binilang ayon sa aming mga listahan ng feature, plano man o hindi. Karamihan ng idinadagdag namin ay nasubok na, hindi pa napatunayan.

<!-- original:end -->

## Suporta sa platform

Gaano karami sa Rattle ang tapos: ang 25/150 ay nangangahulugang 25 sa 150 ang tapos, at berde ang kumpletong bilang. Bawat feature ay may sariling hilera at mga checkpoint: ipinapakita ng mga UI table ang bawat click, key at menu sa bawat platform, at pinapangalanan ng mga listahan sa ilalim ang test ng bawat tapos na feature; ipinaliliwanag ng [ROADMAP.yaml](../../ROADMAP.yaml) ang mga antas ng patunay na A1 hanggang A3. Nasa [openrattle.org](https://openrattle.org/#support) ang parehong mga talahanayan.

<!-- support:start -->

🟩 Tapos: natugunan ang lahat ng checkpoint · 🟨 Ginagawa: ang 25/150 ay nangangahulugang 25 sa 150 ang tapos · 🟥 Hindi nakaplano · ⬜ Hindi naaangkop

**Mga operating system at processor**

<!-- table:platforms -->

|   | Linux&nbsp;x86-64 | Linux&nbsp;ARM64 | Linux&nbsp;RISC-V | macOS&nbsp;Apple&nbsp;silicon | Windows&nbsp;x86-64 | Windows&nbsp;ARM64 | iOS&nbsp;/&nbsp;iPadOS | Android | Web&nbsp;(Wasm) |
|---|---|---|---|---|---|---|---|---|---|
| AnTT&nbsp;proof&nbsp;checker&nbsp;runs&nbsp;on&nbsp;it | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;4/8&nbsp;features | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;4/8&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/8&nbsp;features | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;4/8&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/8&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/8&nbsp;features | 🟥&nbsp;Not&nbsp;planned&nbsp;·&nbsp;check&nbsp;on&nbsp;a&nbsp;computer | 🟥&nbsp;Not&nbsp;planned&nbsp;·&nbsp;check&nbsp;on&nbsp;a&nbsp;computer | 🟥&nbsp;Not&nbsp;planned&nbsp;·&nbsp;check&nbsp;on&nbsp;a&nbsp;computer |
| Rattle&nbsp;compiler&nbsp;runs&nbsp;on&nbsp;it | 🟩&#8288;🟩&#8288;🟩&#8288;🟨&#8288;🟨&nbsp;30/52&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/52&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/52&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/52&nbsp;features&nbsp;·&nbsp;use&nbsp;a&nbsp;Linux&nbsp;VM | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/52&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/52&nbsp;features | 🟥&nbsp;Not&nbsp;planned&nbsp;·&nbsp;compile&nbsp;on&nbsp;a&nbsp;computer | 🟥&nbsp;Not&nbsp;planned&nbsp;·&nbsp;compile&nbsp;on&nbsp;a&nbsp;computer | 🟥&nbsp;Not&nbsp;planned&nbsp;·&nbsp;compile&nbsp;on&nbsp;a&nbsp;computer |
| Compiles&nbsp;programs&nbsp;for&nbsp;it | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟨&nbsp;120/146&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/146&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/146&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/146&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/146&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/146&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/146&nbsp;features&nbsp;·&nbsp;libraries | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/146&nbsp;features&nbsp;·&nbsp;.so&nbsp;with&nbsp;JNI | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/146&nbsp;features&nbsp;·&nbsp;wasm32&nbsp;+&nbsp;WASI, 2027 |
| Proofs&nbsp;reach | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;4/8&nbsp;features&nbsp;·&nbsp;machine&nbsp;code | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/8&nbsp;features&nbsp;·&nbsp;machine&nbsp;code | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/8&nbsp;features&nbsp;·&nbsp;machine&nbsp;code | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/8&nbsp;features&nbsp;·&nbsp;machine&nbsp;code,&nbsp;OS assumed | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/8&nbsp;features&nbsp;·&nbsp;up&nbsp;to&nbsp;the&nbsp;OS | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/8&nbsp;features&nbsp;·&nbsp;up&nbsp;to&nbsp;the&nbsp;OS | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/8&nbsp;features&nbsp;·&nbsp;the&nbsp;program | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/8&nbsp;features&nbsp;·&nbsp;up&nbsp;to&nbsp;the&nbsp;OS | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/8&nbsp;features&nbsp;·&nbsp;up&nbsp;to&nbsp;the&nbsp;OS |
| CI&nbsp;on&nbsp;every&nbsp;pull&nbsp;request | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟩&nbsp;5/5&nbsp;checks | 🟩&#8288;🟩&#8288;🟩&#8288;🟨&#8288;🟨&nbsp;3/5&nbsp;checks&nbsp;·&nbsp;AnTT&nbsp;build | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/5&nbsp;checks | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;2/5&nbsp;checks&nbsp;·&nbsp;AnTT&nbsp;build | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;2/5&nbsp;checks | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;2/5&nbsp;checks | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/5&nbsp;checks | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/5&nbsp;checks | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/5&nbsp;checks |

<!-- /table -->

**Frontend at UI: bawat feature sa bawat platform**

**Gaano karami ang gumagana, binilang**

<!-- table:ui-all -->

| Feature | Shared&nbsp;code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Everything | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟨&nbsp;154/166&nbsp;features | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟨&nbsp;113/158&nbsp;features | 🟩&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;8/155&nbsp;features | 🟩&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;4/155&nbsp;features | 🟩&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;1/154&nbsp;features | 🟩&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;1/152&nbsp;features | 🟩&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;1/151&nbsp;features |
| Mouse,&nbsp;trackpad&nbsp;and&nbsp;pen | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟩&nbsp;9/9&nbsp;features | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟨&nbsp;8/10&nbsp;features | 🟩&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;1/10&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/10&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/10&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/10&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/10&nbsp;features |
| Touch&nbsp;screens | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟩&nbsp;8/8&nbsp;features | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟩&nbsp;8/8&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/8&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/8&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/8&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/8&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/8&nbsp;features |
| Keyboard,&nbsp;text&nbsp;and&nbsp;clipboard | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟩&nbsp;7/7&nbsp;features | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟨&nbsp;5/7&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/8&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/8&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/8&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/7&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/7&nbsp;features |
| Form&nbsp;fields | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟨&nbsp;13/14&nbsp;features | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟨&nbsp;10/14&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/14&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/14&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/14&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/14&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/14&nbsp;features |
| Scrolling&nbsp;and&nbsp;layout | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟨&nbsp;9/10&nbsp;features | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟨&nbsp;7/10&nbsp;features | 🟩&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;1/9&nbsp;features | 🟩&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;1/9&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/9&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/9&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/9&nbsp;features |
| Menus,&nbsp;dialogs&nbsp;and&nbsp;pop-ups | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟩&nbsp;8/8&nbsp;features | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;3/8&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/8&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/8&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/8&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/8&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/8&nbsp;features |
| Ready-made&nbsp;components | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟩&nbsp;14/14&nbsp;features | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟨&nbsp;11/14&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/14&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/14&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/14&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/14&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/14&nbsp;features |
| Look,&nbsp;media&nbsp;and&nbsp;animation | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟨&nbsp;10/11&nbsp;features | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟨&nbsp;10/11&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/11&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/11&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/11&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/11&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/11&nbsp;features |
| Accessibility&nbsp;and&nbsp;languages | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;features | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;features | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;features | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;features | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;features | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;features | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;features |
| Components | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟨&nbsp;11/12&nbsp;features | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟨&nbsp;11/12&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/12&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/12&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/12&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/12&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/12&nbsp;features |
| Signals&nbsp;and&nbsp;state | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟩&nbsp;14/14&nbsp;features | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟨&nbsp;13/14&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/14&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/14&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/14&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/14&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/14&nbsp;features |
| Async&nbsp;work&nbsp;and&nbsp;timers | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟩&nbsp;7/7&nbsp;features | 🟩&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;2/7&nbsp;features | 🟩&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;2/7&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/7&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/7&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/7&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/7&nbsp;features |
| Pages&nbsp;and&nbsp;routing | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟨&nbsp;6/7&nbsp;features | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟨&nbsp;6/7&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/7&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/7&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/7&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/7&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/7&nbsp;features |
| Web&nbsp;pages | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟩&nbsp;12/12&nbsp;features | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟩&nbsp;12/12&nbsp;features | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Server&nbsp;functions | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟩&nbsp;10/10&nbsp;features | 🟩&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;1/10&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/10&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/10&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/10&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/10&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/10&nbsp;features |
| Apps&nbsp;on&nbsp;a&nbsp;computer&nbsp;or&nbsp;phone | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;3/6&nbsp;features | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;3/6&nbsp;features | 🟩&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;4/15&nbsp;features | 🟩&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;3/15&nbsp;features | 🟩&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;1/14&nbsp;features | 🟩&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;1/13&nbsp;features | 🟩&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;1/12&nbsp;features |
| Developer&nbsp;tools | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟨&nbsp;10/14&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/5&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/5&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/5&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/5&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/5&nbsp;features | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/5&nbsp;features |

<!-- /table -->

**Mouse, trackpad at panulat**

<!-- table:ui-1 -->

| Feature | Shared&nbsp;code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Left&nbsp;click | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Right&nbsp;click&nbsp;(contextmenu&nbsp;event) | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Middle&nbsp;click&nbsp;and&nbsp;extra&nbsp;mouse&nbsp;buttons | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Double&nbsp;click | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Mouse&nbsp;hover:&nbsp;enter,&nbsp;move&nbsp;and&nbsp;leave | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Mouse&nbsp;wheel&nbsp;and&nbsp;trackpad&nbsp;scrolling | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Every&nbsp;DOM&nbsp;event:&nbsp;pointer,&nbsp;touch,&nbsp;wheel, drag,&nbsp;clipboard,&nbsp;media,&nbsp;animation, transition | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Pen&nbsp;and&nbsp;stylus,&nbsp;through&nbsp;pointer&nbsp;events | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Drag&nbsp;and&nbsp;drop,&nbsp;and&nbsp;file&nbsp;inputs&nbsp;that&nbsp;read file&nbsp;contents | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Trackpad&nbsp;gestures:&nbsp;pinch,&nbsp;rotate&nbsp;and&nbsp;swipe | ⬜&nbsp;n/a | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints |

<!-- /table -->

Tumatanggap ang iPad at mga Android phone at tablet ng mouse o trackpad gaya ng computer; nagpapakita lang ang iPhone ng pointer sa pamamagitan ng setting na AssistiveTouch. Mga sanggunian: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Touchscreen**

<!-- table:ui-2 -->

| Feature | Shared&nbsp;code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Touch:&nbsp;start,&nbsp;move,&nbsp;end&nbsp;and&nbsp;cancel | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Tap&nbsp;with&nbsp;a&nbsp;finger | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Double&nbsp;tap | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Long&nbsp;press&nbsp;(tap&nbsp;and&nbsp;hold) | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Swipe&nbsp;with&nbsp;a&nbsp;finger | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Pinch&nbsp;to&nbsp;zoom&nbsp;and&nbsp;rotate&nbsp;with&nbsp;two&nbsp;fingers | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Scroll&nbsp;and&nbsp;fling&nbsp;with&nbsp;a&nbsp;finger | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Long-press&nbsp;menu | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |

<!-- /table -->

Narito ang macOS dahil ibinebenta na ang mga Mac na may touchscreen mula Nobyembre 2026; sa ibang Mac, kailangan ng mga hilerang ito ang iPad na nakakonekta sa pamamagitan ng Sidecar. Mga sanggunian: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Keyboard, teksto at clipboard**

<!-- table:ui-3 -->

| Feature | Shared&nbsp;code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Event&nbsp;handlers&nbsp;on&nbsp;elements&nbsp;(click,&nbsp;input, submit,&nbsp;key) | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Key&nbsp;press&nbsp;and&nbsp;key&nbsp;release | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Keyboard&nbsp;shortcuts&nbsp;inside&nbsp;the&nbsp;app | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Focus&nbsp;and&nbsp;blur&nbsp;of&nbsp;a&nbsp;field | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Copy,&nbsp;cut&nbsp;and&nbsp;paste | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Text&nbsp;selection | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Arrow-key&nbsp;focus&nbsp;and&nbsp;typeahead&nbsp;in&nbsp;lists | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Global&nbsp;keyboard&nbsp;shortcuts,&nbsp;while&nbsp;another&nbsp;app is&nbsp;in&nbsp;front | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a |

<!-- /table -->

Gumagana rin ang mga in-app shortcut sa iPhone, iPad at Android na may hardware keyboard. Ang mga global shortcut, na gumagana habang ibang app ang nasa harap, ay para sa mga desktop system: wala kaming nakitang tawag para rito sa iOS, at sa Android ay accessibility service lang ang nakakakita ng key para sa ibang app. Mga sanggunian: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Mga field ng form**

<!-- table:ui-4 -->

| Feature | Shared&nbsp;code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Controlled&nbsp;form&nbsp;inputs&nbsp;and&nbsp;validation | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Text&nbsp;box | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Text&nbsp;area&nbsp;(several&nbsp;lines) | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Checkbox | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Radio&nbsp;buttons | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Drop-down&nbsp;list&nbsp;(the&nbsp;platform's&nbsp;own) | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| An&nbsp;accessible&nbsp;select | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| An&nbsp;accessible&nbsp;switch | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| An&nbsp;accessible&nbsp;slider | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Drop-down&nbsp;with&nbsp;search&nbsp;(combobox) | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Number&nbsp;field&nbsp;with&nbsp;step&nbsp;buttons | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Date&nbsp;picker&nbsp;and&nbsp;calendar | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Colour&nbsp;picker | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Rich&nbsp;text&nbsp;editor | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&nbsp;2/4&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&nbsp;2/4&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints |

<!-- /table -->

**Scrolling at layout**

<!-- table:ui-5 -->

| Feature | Shared&nbsp;code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Scroll&nbsp;position&nbsp;events | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Read&nbsp;an&nbsp;element's&nbsp;size&nbsp;and&nbsp;position,&nbsp;scroll it&nbsp;and&nbsp;focus&nbsp;it | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Resize&nbsp;and&nbsp;visibility&nbsp;observers&nbsp;on&nbsp;elements | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Styled&nbsp;scroll&nbsp;bar&nbsp;and&nbsp;scroll&nbsp;area | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Virtual&nbsp;list:&nbsp;only&nbsp;the&nbsp;visible&nbsp;rows&nbsp;are built | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Pull&nbsp;to&nbsp;refresh | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Split&nbsp;panels&nbsp;the&nbsp;user&nbsp;can&nbsp;resize | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Restore&nbsp;the&nbsp;scroll&nbsp;position&nbsp;when&nbsp;going&nbsp;back | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Signals&nbsp;for&nbsp;window&nbsp;size&nbsp;and&nbsp;media&nbsp;queries | 🟩&nbsp;1/1&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints |
| Safe&nbsp;areas&nbsp;and&nbsp;the&nbsp;on-screen&nbsp;keyboard | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints |

<!-- /table -->

**Mga menu, dialog at popup**

<!-- table:ui-6 -->

| Feature | Shared&nbsp;code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| An&nbsp;accessible&nbsp;tooltip | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| An&nbsp;accessible&nbsp;dropdown&nbsp;menu | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| An&nbsp;accessible&nbsp;popover | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Dialog&nbsp;(modal&nbsp;window)&nbsp;that&nbsp;keeps&nbsp;the&nbsp;focus inside | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Toasts&nbsp;that&nbsp;close&nbsp;on&nbsp;time&nbsp;and&nbsp;announce errors&nbsp;at&nbsp;once | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Right-click&nbsp;menu | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Hover&nbsp;card | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Alert&nbsp;dialog&nbsp;that&nbsp;must&nbsp;be&nbsp;answered | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |

<!-- /table -->

**Mga handang component**

<!-- table:ui-7 -->

| Feature | Shared&nbsp;code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| A&nbsp;first-party&nbsp;set&nbsp;of&nbsp;accessible&nbsp;primitive components&nbsp;(dialog,&nbsp;menu,&nbsp;tabs,&nbsp;slider) | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Accessible&nbsp;tabs | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| An&nbsp;accessible&nbsp;accordion | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Progress&nbsp;bar | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Loading&nbsp;spinner&nbsp;and&nbsp;skeleton | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Avatar&nbsp;and&nbsp;badge | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Breadcrumb | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Pagination | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Navigation&nbsp;menu&nbsp;and&nbsp;sidebar | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Toolbar&nbsp;and&nbsp;toggle&nbsp;group | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Table&nbsp;with&nbsp;sorting&nbsp;and&nbsp;filters | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Tree&nbsp;view | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Carousel | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Chart&nbsp;components | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |

<!-- /table -->

**Itsura, media at animation**

<!-- table:ui-8 -->

| Feature | Shared&nbsp;code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Styles:&nbsp;classes,&nbsp;inline&nbsp;styles&nbsp;and&nbsp;scoped CSS | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| SVG&nbsp;elements&nbsp;and&nbsp;attributes | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Scoped&nbsp;CSS&nbsp;modules&nbsp;with&nbsp;typed&nbsp;class&nbsp;names | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Utility-first&nbsp;CSS&nbsp;built&nbsp;in,&nbsp;with&nbsp;no&nbsp;Node install | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Styles&nbsp;for&nbsp;hover,&nbsp;focus&nbsp;and&nbsp;screen&nbsp;width | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Fonts&nbsp;and&nbsp;favicon&nbsp;bundled&nbsp;as&nbsp;assets | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Audio&nbsp;and&nbsp;video&nbsp;events:&nbsp;play,&nbsp;pause,&nbsp;time, ended | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| CSS&nbsp;animation&nbsp;and&nbsp;transition&nbsp;events | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Dark&nbsp;mode&nbsp;that&nbsp;follows&nbsp;the&nbsp;system | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Spring&nbsp;and&nbsp;keyframe&nbsp;animations&nbsp;from&nbsp;code | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Compile-time&nbsp;asset&nbsp;pipeline:&nbsp;hashed&nbsp;file names,&nbsp;image&nbsp;resizing&nbsp;and&nbsp;AVIF,&nbsp;minified&nbsp;CSS and&nbsp;JS | 🟩&#8288;🟩&#8288;🟩&#8288;🟨&#8288;🟨&nbsp;3/5&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&#8288;🟨&#8288;🟨&nbsp;3/5&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints |

<!-- /table -->

**Accessibility at mga wika**

<!-- table:ui-9 -->

| Feature | Shared&nbsp;code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Accessible&nbsp;output:&nbsp;roles,&nbsp;labels,&nbsp;focus order | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Translations&nbsp;for&nbsp;apps&nbsp;in&nbsp;several&nbsp;languages | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Right-to-left&nbsp;languages | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |

<!-- /table -->

**Mga component**

<!-- table:ui-10 -->

| Feature | Shared&nbsp;code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| An&nbsp;element&nbsp;tree:&nbsp;tags,&nbsp;attributes,&nbsp;text&nbsp;and keyed&nbsp;children | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Diff&nbsp;two&nbsp;trees&nbsp;into&nbsp;patches;&nbsp;applying&nbsp;them gives&nbsp;the&nbsp;new&nbsp;tree | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| An&nbsp;app&nbsp;runtime:&nbsp;messages&nbsp;in,&nbsp;new&nbsp;view, patches&nbsp;out | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| A&nbsp;markup&nbsp;macro&nbsp;to&nbsp;write&nbsp;elements&nbsp;like&nbsp;HTML | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Components&nbsp;with&nbsp;props&nbsp;and&nbsp;children | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Stable&nbsp;callbacks&nbsp;passed&nbsp;as&nbsp;props&nbsp;without re-rendering&nbsp;children | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Mount&nbsp;and&nbsp;destroy&nbsp;hooks | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Lists&nbsp;and&nbsp;conditional&nbsp;rendering&nbsp;with&nbsp;stable keys | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Optional,&nbsp;default&nbsp;and&nbsp;generic&nbsp;props,&nbsp;and attribute&nbsp;spread | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Spread&nbsp;a&nbsp;caller's&nbsp;attributes&nbsp;onto&nbsp;a component's&nbsp;root | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Error&nbsp;boundaries:&nbsp;a&nbsp;failing&nbsp;component&nbsp;shows a&nbsp;fallback,&nbsp;the&nbsp;rest&nbsp;of&nbsp;the&nbsp;page&nbsp;lives | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Markup&nbsp;is&nbsp;escaped&nbsp;by&nbsp;default;&nbsp;raw&nbsp;HTML&nbsp;only by&nbsp;explicit&nbsp;opt-in | 🟩&#8288;🟨&nbsp;1/2&nbsp;checkpoints | 🟩&#8288;🟨&nbsp;1/2&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints |

<!-- /table -->

**Mga signal at state**

<!-- table:ui-11 -->

| Feature | Shared&nbsp;code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Signals:&nbsp;a&nbsp;write&nbsp;wakes&nbsp;exactly&nbsp;the&nbsp;readers of&nbsp;that&nbsp;value | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Effects&nbsp;and&nbsp;memos&nbsp;that&nbsp;rerun&nbsp;when&nbsp;their inputs&nbsp;change | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Context&nbsp;shared&nbsp;down&nbsp;the&nbsp;tree&nbsp;without&nbsp;props | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Provide&nbsp;a&nbsp;context&nbsp;at&nbsp;the&nbsp;root&nbsp;from&nbsp;anywhere in&nbsp;the&nbsp;tree | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Stores:&nbsp;fine-grained&nbsp;reactive&nbsp;state&nbsp;inside nested&nbsp;structs&nbsp;and&nbsp;lists | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Global&nbsp;signals&nbsp;and&nbsp;memos&nbsp;usable&nbsp;from&nbsp;any component | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Rerun&nbsp;a&nbsp;hook&nbsp;when&nbsp;a&nbsp;plain&nbsp;(non-signal)&nbsp;prop changes | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| A&nbsp;diamond&nbsp;of&nbsp;memos&nbsp;never&nbsp;shows&nbsp;a half-updated&nbsp;value | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Memos&nbsp;are&nbsp;read-only&nbsp;signals | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Derive&nbsp;a&nbsp;read-only&nbsp;view&nbsp;of&nbsp;part&nbsp;of&nbsp;a&nbsp;signal without&nbsp;copying&nbsp;it | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| A&nbsp;selector&nbsp;that&nbsp;wakes&nbsp;only&nbsp;the&nbsp;item&nbsp;whose key&nbsp;matches&nbsp;a&nbsp;value | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| A&nbsp;sorted&nbsp;view&nbsp;of&nbsp;a&nbsp;list&nbsp;signal&nbsp;that&nbsp;stays sorted&nbsp;on&nbsp;change | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Warn&nbsp;when&nbsp;a&nbsp;component&nbsp;writes&nbsp;a&nbsp;signal&nbsp;while it&nbsp;renders | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Signals&nbsp;shared&nbsp;across&nbsp;threads | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |

<!-- /table -->

**Async na gawain at mga timer**

<!-- table:ui-12 -->

| Feature | Shared&nbsp;code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Load&nbsp;data&nbsp;asynchronously&nbsp;and&nbsp;show&nbsp;it&nbsp;when ready | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Suspense:&nbsp;show&nbsp;a&nbsp;placeholder&nbsp;until&nbsp;async children&nbsp;are&nbsp;ready | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Run&nbsp;code&nbsp;once&nbsp;every&nbsp;suspended&nbsp;child&nbsp;has resolved | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Coroutines&nbsp;and&nbsp;background&nbsp;futures&nbsp;tied&nbsp;to&nbsp;a component's&nbsp;life | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Actions:&nbsp;run&nbsp;an&nbsp;async&nbsp;task&nbsp;on&nbsp;demand&nbsp;and read&nbsp;its&nbsp;pending,&nbsp;result&nbsp;and&nbsp;error | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Async&nbsp;closures&nbsp;as&nbsp;event&nbsp;handlers | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Intervals&nbsp;and&nbsp;timeouts&nbsp;owned&nbsp;by&nbsp;a&nbsp;component, stopped&nbsp;when&nbsp;it&nbsp;unmounts | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |

<!-- /table -->

**Mga page at routing**

<!-- table:ui-13 -->

| Feature | Shared&nbsp;code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Client-side&nbsp;routing&nbsp;with&nbsp;typed&nbsp;routes&nbsp;and history | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Nested&nbsp;layouts&nbsp;and&nbsp;outlets&nbsp;in&nbsp;the&nbsp;router | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Typed&nbsp;query&nbsp;and&nbsp;hash-fragment&nbsp;parameters&nbsp;in routes | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Links,&nbsp;programmatic&nbsp;navigation,&nbsp;back&nbsp;and forward,&nbsp;redirects | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| A&nbsp;not-found&nbsp;route&nbsp;and&nbsp;route-level&nbsp;error pages | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Redirect&nbsp;chains&nbsp;arrive&nbsp;and&nbsp;redirect&nbsp;loops stop | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Links&nbsp;that&nbsp;open&nbsp;the&nbsp;app | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints |

<!-- /table -->

**Ang web page**

<!-- table:ui-14 -->

| Feature | Shared&nbsp;code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Render&nbsp;the&nbsp;tree&nbsp;to&nbsp;HTML&nbsp;on&nbsp;the&nbsp;server, escaped | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Hydrate&nbsp;server-rendered&nbsp;HTML&nbsp;in&nbsp;the&nbsp;browser | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| A&nbsp;browser&nbsp;renderer:&nbsp;apply&nbsp;patches&nbsp;to&nbsp;the&nbsp;DOM from&nbsp;wasm | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Call&nbsp;JavaScript&nbsp;and&nbsp;the&nbsp;DOM&nbsp;from&nbsp;Rattle&nbsp;in the&nbsp;browser | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Run&nbsp;JavaScript&nbsp;and&nbsp;exchange&nbsp;messages&nbsp;with&nbsp;it | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Use&nbsp;custom&nbsp;elements&nbsp;and&nbsp;web&nbsp;components | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Set&nbsp;the&nbsp;page&nbsp;title,&nbsp;meta&nbsp;tags,&nbsp;links, scripts&nbsp;and&nbsp;stylesheets&nbsp;from&nbsp;components | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Static&nbsp;site&nbsp;generation&nbsp;and&nbsp;incremental regeneration | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Stream&nbsp;server-rendered&nbsp;HTML&nbsp;as&nbsp;suspense boundaries&nbsp;resolve | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Server-driven&nbsp;UI:&nbsp;the&nbsp;app&nbsp;runs&nbsp;on&nbsp;the&nbsp;server and&nbsp;drives&nbsp;the&nbsp;browser&nbsp;over&nbsp;a&nbsp;socket | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Installable&nbsp;progressive&nbsp;web&nbsp;app&nbsp;with&nbsp;offline service&nbsp;worker | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Split&nbsp;the&nbsp;wasm&nbsp;bundle&nbsp;and&nbsp;load&nbsp;parts&nbsp;lazily | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |

<!-- /table -->

**Mga server function**

<!-- table:ui-15 -->

| Feature | Shared&nbsp;code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Server&nbsp;functions&nbsp;called&nbsp;from&nbsp;the&nbsp;client&nbsp;like local&nbsp;ones | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Server-sent&nbsp;events&nbsp;from&nbsp;a&nbsp;server&nbsp;function | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| WebSockets&nbsp;between&nbsp;client&nbsp;and&nbsp;server functions | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Streamed&nbsp;request&nbsp;and&nbsp;response&nbsp;bodies,&nbsp;and streamed&nbsp;file&nbsp;upload | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Form&nbsp;and&nbsp;multipart&nbsp;submissions&nbsp;to&nbsp;server functions | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Headers,&nbsp;cookies,&nbsp;query&nbsp;and&nbsp;full&nbsp;request access&nbsp;in&nbsp;server&nbsp;functions | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Middleware&nbsp;and&nbsp;auth&nbsp;on&nbsp;server&nbsp;functions | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Pick&nbsp;the&nbsp;wire&nbsp;format:&nbsp;JSON,&nbsp;CBOR, MessagePack,&nbsp;postcard | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Shared&nbsp;server&nbsp;state&nbsp;and&nbsp;a&nbsp;custom&nbsp;server around&nbsp;the&nbsp;app | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Code&nbsp;marked&nbsp;to&nbsp;run&nbsp;only&nbsp;on&nbsp;the&nbsp;server | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |

<!-- /table -->

**Ang app sa computer o phone**

<!-- table:ui-16 -->

| Feature | Shared&nbsp;code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| Vibration&nbsp;and&nbsp;haptics | ⬜&nbsp;n/a | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | ⬜&nbsp;n/a | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints |
| Render&nbsp;the&nbsp;same&nbsp;components&nbsp;in&nbsp;a&nbsp;terminal | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | ⬜&nbsp;n/a | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Share&nbsp;sheet | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Print&nbsp;a&nbsp;page | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| A&nbsp;desktop&nbsp;renderer:&nbsp;a&nbsp;native&nbsp;window&nbsp;on macOS,&nbsp;Windows&nbsp;and&nbsp;Linux | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Multiple&nbsp;windows,&nbsp;popups,&nbsp;zoom&nbsp;and&nbsp;window events | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟨&nbsp;1/2&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;0/8&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints |
| Icon&nbsp;in&nbsp;the&nbsp;system&nbsp;tray&nbsp;or&nbsp;menu&nbsp;bar | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| App&nbsp;menu&nbsp;bar&nbsp;with&nbsp;your&nbsp;own&nbsp;menus | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | ⬜&nbsp;n/a |
| A&nbsp;mobile&nbsp;renderer&nbsp;for&nbsp;iOS&nbsp;and&nbsp;Android | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints |
| A&nbsp;GPU-drawn&nbsp;native&nbsp;renderer&nbsp;with&nbsp;no&nbsp;web&nbsp;view | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints |
| Embed&nbsp;the&nbsp;UI&nbsp;in&nbsp;a&nbsp;game&nbsp;engine&nbsp;or&nbsp;a&nbsp;WGPU surface | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints |
| Call&nbsp;platform&nbsp;APIs&nbsp;from&nbsp;components (Kotlin/JNI,&nbsp;Swift/Objective-C) | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints |
| Bundle&nbsp;signed&nbsp;installers:&nbsp;.app,&nbsp;.dmg,&nbsp;.msi, .deb,&nbsp;.apk,&nbsp;.ipa | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints |
| Camera&nbsp;and&nbsp;microphone | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints |
| Push&nbsp;notifications | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints |
| Fingerprint&nbsp;and&nbsp;face&nbsp;sign-in | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints | 🟨&#8288;🟨&#8288;🟨&nbsp;0/3&nbsp;checkpoints |

<!-- /table -->

Nagbubukas din ang iPad at Android ng ilang window ng iisang app, at binibigyan ng iPadOS 26 ng menu bar ang mga app. Sakop ng vibration ang web Vibration API (wala sa lahat ng browser), mga Mac trackpad at mga Windows device na sumusuporta rito. Mga sanggunian: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Mga developer tool**

<!-- table:ui-17 -->

| Feature | Shared&nbsp;code | Web | macOS | Windows | Linux | iOS | Android |
|---|---|---|---|---|---|---|---|
| A&nbsp;CLI&nbsp;to&nbsp;create,&nbsp;serve&nbsp;and&nbsp;bundle&nbsp;an&nbsp;app | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Hot&nbsp;reload&nbsp;of&nbsp;markup&nbsp;while&nbsp;the&nbsp;app&nbsp;runs | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Formatter&nbsp;for&nbsp;markup&nbsp;inside&nbsp;the&nbsp;macro | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Translate&nbsp;HTML&nbsp;into&nbsp;the&nbsp;markup&nbsp;macro | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Lint&nbsp;hook&nbsp;rules&nbsp;(no&nbsp;hooks&nbsp;in&nbsp;conditionals&nbsp;or loops) | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Heavy&nbsp;work&nbsp;in&nbsp;a&nbsp;browser&nbsp;worker,&nbsp;so&nbsp;the&nbsp;page stays&nbsp;responsive | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Islands:&nbsp;only&nbsp;the&nbsp;interactive&nbsp;parts&nbsp;of&nbsp;a page&nbsp;are&nbsp;shipped&nbsp;and&nbsp;hydrated | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Cached&nbsp;server&nbsp;data&nbsp;with&nbsp;refetch&nbsp;and invalidation | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Show&nbsp;a&nbsp;change&nbsp;at&nbsp;once&nbsp;and&nbsp;take&nbsp;it&nbsp;back&nbsp;when the&nbsp;server&nbsp;refuses&nbsp;it | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Histograms&nbsp;of&nbsp;measurements | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints |
| Developer&nbsp;tools:&nbsp;logging&nbsp;and&nbsp;a&nbsp;dev&nbsp;overlay | 🟩&#8288;🟩&#8288;🟩&#8288;🟨&nbsp;3/4&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Test&nbsp;components&nbsp;headless&nbsp;and&nbsp;end&nbsp;to&nbsp;end&nbsp;in&nbsp;a browser | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Hot-patch&nbsp;compiled&nbsp;code&nbsp;while&nbsp;the&nbsp;app&nbsp;runs, keeping&nbsp;state | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Fetch&nbsp;ready-made&nbsp;components&nbsp;into&nbsp;a&nbsp;project from&nbsp;the&nbsp;CLI | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |

<!-- /table -->

**Imprastruktura: patakbuhin at i-deploy**

<!-- table:infra -->

|   | Google&nbsp;Cloud | AWS | Azure | Oracle&nbsp;Cloud | Cloudflare | Backblaze | GitHub |
|---|---|---|---|---|---|---|---|
| Run&nbsp;containers | 🟩&#8288;🟩&nbsp;2/2&nbsp;features&nbsp;·&nbsp;Cloud&nbsp;Run | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;ECS | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Container&nbsp;Apps | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;Container&nbsp;Instances | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Containers | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Kubernetes | 🟩&#8288;🟨&nbsp;1/2&nbsp;checkpoints&nbsp;·&nbsp;GKE,&nbsp;deploy&nbsp;file&nbsp;ready | 🟩&#8288;🟨&nbsp;1/2&nbsp;checkpoints&nbsp;·&nbsp;EKS,&nbsp;deploy&nbsp;file&nbsp;ready | 🟩&#8288;🟨&nbsp;1/2&nbsp;checkpoints&nbsp;·&nbsp;AKS,&nbsp;deploy&nbsp;file&nbsp;ready | 🟩&#8288;🟨&nbsp;1/2&nbsp;checkpoints&nbsp;·&nbsp;OKE,&nbsp;deploy&nbsp;file&nbsp;ready | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Serverless&nbsp;functions | 🟩&#8288;🟨&nbsp;1/2&nbsp;checkpoints&nbsp;·&nbsp;Cloud&nbsp;Run&nbsp;functions | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;Lambda | 🟩&#8288;🟨&nbsp;1/2&nbsp;checkpoints&nbsp;·&nbsp;Azure&nbsp;Functions | 🟩&#8288;🟨&nbsp;1/2&nbsp;checkpoints&nbsp;·&nbsp;OCI&nbsp;Functions | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Workers | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Functions&nbsp;beside&nbsp;the&nbsp;CDN | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Service&nbsp;Extensions | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;3/6&nbsp;checkpoints&nbsp;·&nbsp;Lambda@Edge | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Workers | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Scheduled&nbsp;jobs | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints&nbsp;·&nbsp;Cloud&nbsp;Scheduler | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints&nbsp;·&nbsp;EventBridge | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints&nbsp;·&nbsp;Logic&nbsp;Apps | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints&nbsp;·&nbsp;Resource&nbsp;Scheduler | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints&nbsp;·&nbsp;Cron&nbsp;Triggers | ⬜&nbsp;n/a | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints&nbsp;·&nbsp;Actions&nbsp;schedule |
| Static&nbsp;site&nbsp;and&nbsp;CDN | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;Cloud&nbsp;CDN | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;S3,&nbsp;CloudFront | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;Front&nbsp;Door | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;Object&nbsp;Storage | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;Workers,&nbsp;Pages | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;B2 | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;Pages |
| Container&nbsp;registry | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&nbsp;2/4&nbsp;checkpoints&nbsp;·&nbsp;Artifact&nbsp;Registry | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&nbsp;2/4&nbsp;checkpoints&nbsp;·&nbsp;ECR | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&nbsp;2/4&nbsp;checkpoints&nbsp;·&nbsp;ACR | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&nbsp;2/4&nbsp;checkpoints&nbsp;·&nbsp;OCIR | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&nbsp;2/4&nbsp;checkpoints&nbsp;·&nbsp;Containers registry | ⬜&nbsp;n/a | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;ghcr.io |
| Logs&nbsp;and&nbsp;metrics | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;Cloud&nbsp;Monitoring | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;CloudWatch | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;Azure&nbsp;Monitor | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;OCI&nbsp;Monitoring | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;Workers&nbsp;Logs | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Build&nbsp;and&nbsp;test&nbsp;images&nbsp;in&nbsp;CI | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Actions,&nbsp;x86-64&nbsp;and ARM64 |
| Deploy&nbsp;from&nbsp;CI | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&nbsp;2/4&nbsp;checkpoints&nbsp;·&nbsp;from&nbsp;Actions | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&nbsp;2/4&nbsp;checkpoints&nbsp;·&nbsp;from&nbsp;Actions | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&nbsp;2/4&nbsp;checkpoints&nbsp;·&nbsp;from&nbsp;Actions | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&nbsp;2/4&nbsp;checkpoints&nbsp;·&nbsp;from&nbsp;Actions | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&nbsp;2/4&nbsp;checkpoints&nbsp;·&nbsp;from&nbsp;Actions | ⬜&nbsp;n/a | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&nbsp;2/4&nbsp;checkpoints&nbsp;·&nbsp;the&nbsp;action&nbsp;itself |
| Setup&nbsp;as&nbsp;code | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&nbsp;2/4&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&nbsp;2/4&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&nbsp;2/4&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&nbsp;2/4&nbsp;checkpoints | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&nbsp;2/4&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a |

<!-- /table -->

**Imprastruktura: storage, database, queue at AI**

<!-- table:infra-data -->

|   | Google&nbsp;Cloud | AWS | Azure | Oracle&nbsp;Cloud | Cloudflare | Backblaze | GitHub |
|---|---|---|---|---|---|---|---|
| Object&nbsp;storage | 🟩&#8288;🟩&#8288;🟩&#8288;🟨&nbsp;3/4&nbsp;checkpoints&nbsp;·&nbsp;Cloud&nbsp;Storage | 🟩&#8288;🟩&#8288;🟩&#8288;🟨&nbsp;3/4&nbsp;checkpoints&nbsp;·&nbsp;S3 | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Blob&nbsp;Storage | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;Object&nbsp;Storage | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;R2 | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;B2 | ⬜&nbsp;n/a |
| Managed&nbsp;Postgres | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;Cloud&nbsp;SQL | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;RDS,&nbsp;Aurora | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;Azure&nbsp;Database | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;OCI&nbsp;PostgreSQL | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Message&nbsp;queues | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints&nbsp;·&nbsp;Pub/Sub | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints&nbsp;·&nbsp;SQS | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints&nbsp;·&nbsp;Service&nbsp;Bus | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints&nbsp;·&nbsp;OCI&nbsp;Queue | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints&nbsp;·&nbsp;Queues | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Secrets | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&nbsp;2/4&nbsp;checkpoints&nbsp;·&nbsp;Secret&nbsp;Manager | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&nbsp;2/4&nbsp;checkpoints&nbsp;·&nbsp;Secrets&nbsp;Manager | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&nbsp;2/4&nbsp;checkpoints&nbsp;·&nbsp;Key&nbsp;Vault | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&nbsp;2/4&nbsp;checkpoints&nbsp;·&nbsp;OCI&nbsp;Vault | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&nbsp;2/4&nbsp;checkpoints&nbsp;·&nbsp;Secrets&nbsp;Store | ⬜&nbsp;n/a | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&nbsp;2/4&nbsp;checkpoints&nbsp;·&nbsp;Actions&nbsp;secrets |
| Document&nbsp;and&nbsp;key-value&nbsp;database | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Firestore | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;DynamoDB | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Cosmos&nbsp;DB | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;OCI&nbsp;NoSQL | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Workers&nbsp;KV | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Data&nbsp;warehouse | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;BigQuery | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Redshift | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Synapse | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Autonomous&nbsp;Data Warehouse | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Basin&nbsp;SQL | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Hosted&nbsp;AI&nbsp;models | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;Vertex&nbsp;AI | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;Bedrock | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;Azure&nbsp;OpenAI | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;OCI&nbsp;Generative&nbsp;AI | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;Workers&nbsp;AI | ⬜&nbsp;n/a | ⬜&nbsp;n/a |

<!-- /table -->

**Imprastruktura: iisang provider lang ang mayroon**

<!-- table:infra-own -->

|   | Google&nbsp;Cloud | AWS | Azure | Oracle&nbsp;Cloud | Cloudflare | Backblaze | GitHub |
|---|---|---|---|---|---|---|---|
| Spanner&nbsp;database | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Aurora&nbsp;DSQL&nbsp;database | ⬜&nbsp;n/a | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Autonomous&nbsp;Database | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Durable&nbsp;Objects:&nbsp;state&nbsp;beside&nbsp;the&nbsp;code | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| D1:&nbsp;SQLite&nbsp;as&nbsp;a&nbsp;service | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Native&nbsp;B2&nbsp;API | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | ⬜&nbsp;n/a |
| Publish&nbsp;a&nbsp;release | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;Releases |

<!-- /table -->

**Sign-in, mga account at cloud save**

<!-- table:sign-in -->

| Provider | Website&nbsp;sign-in | App&nbsp;sign-in | Auth:&nbsp;who&nbsp;it&nbsp;is | Name&nbsp;and&nbsp;email | Stay&nbsp;signed&nbsp;in | Revoke&nbsp;access | Cloud&nbsp;save | Game&nbsp;scores |
|---|---|---|---|---|---|---|---|---|
| Google | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;ID&nbsp;token | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Drive,&nbsp;Play&nbsp;Games | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Play&nbsp;Games |
| Apple | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;ID&nbsp;token | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;first&nbsp;time&nbsp;only | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;iCloud | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Game&nbsp;Center |
| Microsoft | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Entra&nbsp;ID | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;ID&nbsp;token | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;all&nbsp;sessions | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;OneDrive,&nbsp;Xbox | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Xbox |
| GitHub | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;asks&nbsp;its&nbsp;API | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Facebook | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;ID&nbsp;token | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;long-lived&nbsp;token | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Amazon | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;asks&nbsp;its&nbsp;API | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| X | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;asks&nbsp;its&nbsp;API | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Discord | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;ID&nbsp;token | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| LinkedIn | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;ID&nbsp;token | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;partners&nbsp;only | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| GitLab | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;ID&nbsp;token | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Steam | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;session&nbsp;ticket | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Steam&nbsp;ID | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;name&nbsp;only | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Steam&nbsp;Cloud | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Steamworks |
| Any&nbsp;other&nbsp;OpenID&nbsp;provider | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;ID&nbsp;token | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Email&nbsp;and&nbsp;password | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;bearer&nbsp;token | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;our&nbsp;own&nbsp;token | ⬜&nbsp;n/a | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;session | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;ends&nbsp;sessions | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;your&nbsp;server | ⬜&nbsp;n/a |
| Passkey | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;signature | ⬜&nbsp;n/a | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;session | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;ends&nbsp;sessions | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Authenticator&nbsp;app&nbsp;code | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;second&nbsp;step | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;second&nbsp;step | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |

<!-- /table -->

Ang ibig sabihin ng n/a ay walang nakalistang ganoong serbisyo sa dokumentasyon ng provider. Hindi naglalabas ng user ID token ang GitHub, Amazon at X, kaya tatanungin ng Rattle ang kanilang API kung sino ang nag-sign in. Walang dokumentadong paraan ang Amazon at LinkedIn para bawiin ang access mula sa program. Sinusubaybayan ang gawaing ito sa #70. Mga sanggunian: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Mga chip, Python at PyTorch: i-compile at patakbuhin**

<!-- table:chips-run -->

|   | NVIDIA | AMD | Intel | Apple | Google&nbsp;TPU | AWS&nbsp;Trainium&nbsp;/&nbsp;Inferentia | RISC-V | Python | PyTorch |
|---|---|---|---|---|---|---|---|---|---|
| Compile&nbsp;Rattle&nbsp;code&nbsp;for&nbsp;it | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints&nbsp;·&nbsp;PTX | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;GPU&nbsp;code&nbsp;object | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;SPIR-V | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;SPIR-V,&nbsp;translated | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;StableHLO | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;StableHLO | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Linux&nbsp;programs | 🟩&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;1/4&nbsp;checkpoints&nbsp;·&nbsp;extension&nbsp;module | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;custom&nbsp;operator |
| Load&nbsp;a&nbsp;program&nbsp;and&nbsp;launch&nbsp;it | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints&nbsp;·&nbsp;CUDA&nbsp;driver | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;HIP | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Level&nbsp;Zero | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Metal | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;PJRT | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Neuron&nbsp;runtime | ⬜&nbsp;n/a | 🟩&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;1/4&nbsp;checkpoints&nbsp;·&nbsp;import | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;torch.ops |
| One&nbsp;kernel&nbsp;source&nbsp;for&nbsp;every&nbsp;chip | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;CPU&nbsp;and&nbsp;GPU |
| Hand-tuned&nbsp;kernels | 🟩&#8288;🟨&nbsp;1/2&nbsp;checkpoints&nbsp;·&nbsp;PTX | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;HIP | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;SYCL,&nbsp;SPIR-V | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Metal&nbsp;shaders | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Pallas | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;NKI | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Copy&nbsp;data&nbsp;in&nbsp;and&nbsp;out | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints&nbsp;·&nbsp;CUDA&nbsp;driver | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;HIP | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Level&nbsp;Zero | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Metal&nbsp;buffers | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;PJRT&nbsp;buffers | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Neuron&nbsp;runtime | ⬜&nbsp;n/a | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;buffer&nbsp;protocol | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;tensors |
| Share&nbsp;memory,&nbsp;no&nbsp;copy | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;managed&nbsp;memory | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;managed&nbsp;memory | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;shared&nbsp;USM | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;shared&nbsp;buffers | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;NumPy,&nbsp;DLPack | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;DLPack |
| Pinned&nbsp;memory&nbsp;for&nbsp;fast&nbsp;copies | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints&nbsp;·&nbsp;Rust&nbsp;host | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;HIP | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Level&nbsp;Zero | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;pin\_memory |
| Launch&nbsp;without&nbsp;waiting | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints&nbsp;·&nbsp;streams | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;streams | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;command&nbsp;lists | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;command&nbsp;queues | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;PJRT | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Neuron&nbsp;runtime | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;device&nbsp;streams |
| Wait&nbsp;for&nbsp;work&nbsp;and&nbsp;time&nbsp;it | 🟩&#8288;🟩&#8288;🟩&nbsp;3/3&nbsp;checkpoints&nbsp;·&nbsp;events | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;events | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;events | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;shared&nbsp;events | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;PJRT | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Neuron&nbsp;runtime | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;device&nbsp;events |
| Shared&nbsp;memory&nbsp;and&nbsp;barriers | 🟩&#8288;🟨&nbsp;1/2&nbsp;checkpoints&nbsp;·&nbsp;thread&nbsp;blocks | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;work&nbsp;groups | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;work&nbsp;groups | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;thread&nbsp;groups | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Atomic&nbsp;operations | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints&nbsp;·&nbsp;model&nbsp;only | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;A&nbsp;extension | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Clear&nbsp;errors&nbsp;from&nbsp;the&nbsp;chip | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | ⬜&nbsp;n/a | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;exceptions | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;exceptions |

<!-- /table -->

Ang maliliit na salita ay pangalan ng sariling mga tool ng gumawa na gagamitin ng Rattle. Hindi chip ang Python at PyTorch: sinasabi ng kanilang mga column kung paano umaabot ang parehong bagay sa code na sinulat doon. Processor ang RISC-V, kaya direktang tumatakbo roon ang program at walang kinokopya papunta rito. Sinusubaybayan ang gawaing ito sa #22 para sa GPU, #24 para sa TPU, Trainium at Inferentia, #14 para sa RISC-V, at #26 para sa Python at PyTorch. Mga sanggunian: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Mga chip, Python at PyTorch: math, mga model at maraming chip**

<!-- table:chips-maths -->

|   | NVIDIA | AMD | Intel | Apple | Google&nbsp;TPU | AWS&nbsp;Trainium&nbsp;/&nbsp;Inferentia | RISC-V | Python | PyTorch |
|---|---|---|---|---|---|---|---|---|---|
| 32-bit&nbsp;floats | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;FP32 | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;FP32 | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;FP32 | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;FP32 | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;FP32 | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;FP32 | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;F&nbsp;extension | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;float32 | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;float32 |
| 16-bit&nbsp;floats | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;FP16 | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;FP16,&nbsp;BF16 | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;FP16,&nbsp;BF16 | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;FP16,&nbsp;BF16 | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;BF16 | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;FP16,&nbsp;BF16 | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;FP16,&nbsp;BF16 | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;float16 | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;both |
| 8-bit&nbsp;integers | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;INT8 | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;INT8 | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;INT8 | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;INT8 | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;INT8 | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;INT8 | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;INT8 | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;int8 | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;int8 |
| Vector&nbsp;instructions | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;vector&nbsp;extension | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Matrix&nbsp;hardware | 🟩&#8288;🟨&nbsp;1/2&nbsp;checkpoints&nbsp;·&nbsp;tensor&nbsp;cores | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;matrix&nbsp;cores | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;XMX | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Metal&nbsp;tensors | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;through&nbsp;XLA | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;through&nbsp;Neuron | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Maths&nbsp;library | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;cuBLAS | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;rocBLAS | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;oneMKL | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Performance&nbsp;Shaders | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;NumPy&nbsp;arrays | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;tensors |
| Neural&nbsp;network&nbsp;library | 🟩&#8288;🟨&nbsp;1/2&nbsp;checkpoints&nbsp;·&nbsp;cuDNN | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;MIOpen | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;oneDNN | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;MPSGraph | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;StableHLO | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;StableHLO | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Add&nbsp;up&nbsp;a&nbsp;whole&nbsp;array | 🟩&#8288;🟨&nbsp;1/2&nbsp;checkpoints&nbsp;·&nbsp;sum | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;StableHLO | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;StableHLO | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Run&nbsp;an&nbsp;exported&nbsp;model | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;through&nbsp;XLA | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;through&nbsp;XLA | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;through&nbsp;XLA | ⬜&nbsp;n/a | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;StableHLO | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;StableHLO | ⬜&nbsp;n/a | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;JAX | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;torch.export |
| Several&nbsp;chips&nbsp;in&nbsp;one&nbsp;machine | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | ⬜&nbsp;n/a | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;NeuronLink | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;torch.distributed |
| Several&nbsp;machines | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;NCCL | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;RCCL | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;oneCCL | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;RDMA,&nbsp;Thunderbolt&nbsp;5 | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;TPU&nbsp;slices | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;UltraServers | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;torch.distributed |

<!-- /table -->

Hindi inilalathala ng TPU, Trainium at Inferentia ang kanilang instruction set, kaya inaabot sila ng Rattle sa pamamagitan ng StableHLO at sariling compiler nila. Mga sanggunian: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Mga chip, Python at PyTorch: mga tool, test at patunay**

<!-- table:chips-checks -->

|   | NVIDIA | AMD | Intel | Apple | Google&nbsp;TPU | AWS&nbsp;Trainium&nbsp;/&nbsp;Inferentia | RISC-V | Python | PyTorch |
|---|---|---|---|---|---|---|---|---|---|
| Ready-made&nbsp;package | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | ⬜&nbsp;n/a | 🟩&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;1/4&nbsp;checkpoints&nbsp;·&nbsp;wheel | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;wheel |
| Works&nbsp;in&nbsp;the&nbsp;maker's&nbsp;profiler | 🟩&nbsp;1/1&nbsp;checkpoints&nbsp;·&nbsp;Nsight | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;rocprofv3 | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;unitrace | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Instruments | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;XProf | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Neuron&nbsp;Explorer | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;torch.profiler |
| Works&nbsp;in&nbsp;the&nbsp;maker's&nbsp;debugger | 🟩&#8288;🟨&nbsp;1/2&nbsp;checkpoints&nbsp;·&nbsp;cuda-gdb | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;ROCgdb | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;gdb-oneapi | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;Metal&nbsp;debugger | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;GDB | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Tests&nbsp;without&nbsp;the&nbsp;chip | 🟩&#8288;🟨&nbsp;1/2&nbsp;checkpoints&nbsp;·&nbsp;PTX&nbsp;model | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;XLA&nbsp;on&nbsp;a&nbsp;CPU | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;XLA&nbsp;on&nbsp;a&nbsp;CPU | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;emulator | 🟩&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;1/4&nbsp;checkpoints&nbsp;·&nbsp;pytest | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints&nbsp;·&nbsp;pytest,&nbsp;CPU |
| Tests&nbsp;on&nbsp;the&nbsp;real&nbsp;chip&nbsp;in&nbsp;CI | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;run&nbsp;by&nbsp;hand | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a |
| Formal&nbsp;model&nbsp;for&nbsp;proofs | 🟩&#8288;🟩&#8288;🟩&#8288;🟨&#8288;🟨&nbsp;3/5&nbsp;checkpoints&nbsp;·&nbsp;PTX | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;SPIR-V | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints&nbsp;·&nbsp;SPIR-V | ⬜&nbsp;n/a | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;StableHLO | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;StableHLO | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;instruction&nbsp;set | ⬜&nbsp;n/a | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;StableHLO |
| No&nbsp;data&nbsp;races,&nbsp;checked | 🟩&#8288;🟨&nbsp;1/2&nbsp;checkpoints&nbsp;·&nbsp;PTX&nbsp;model | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | ⬜&nbsp;n/a | ⬜&nbsp;n/a | ⬜&nbsp;n/a | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;no&nbsp;shared&nbsp;arrays | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;no&nbsp;shared&nbsp;arrays |
| Proof&nbsp;of&nbsp;the&nbsp;result | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;the&nbsp;kernel | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;the&nbsp;kernel | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;the&nbsp;kernel | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;the&nbsp;kernel | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;the&nbsp;program | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;the&nbsp;program | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;machine&nbsp;code | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;the&nbsp;Rattle&nbsp;code | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints&nbsp;·&nbsp;the&nbsp;operator |

<!-- /table -->

Ang mga compiler, driver at chip ng mga gumawa ay pinagkakatiwalaan, hindi napatunayan.

**Sa buong stack**

<!-- table:stack-1 -->

| Part | Done | In&nbsp;development | All&nbsp;features |
|---|---|---|---|
| Everything | 🟩&#8288;🟩&#8288;🟩&#8288;🟨&#8288;🟨&nbsp;351/520&nbsp;features | 169 | 520 |
| Language | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟨&nbsp;68/78&nbsp;features | 10 | 78 |
| Standard&nbsp;library | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟨&nbsp;43/48&nbsp;features | 5 | 48 |
| Compiler | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;7/18&nbsp;features | 11 | 18 |
| Proofs | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;4/8&nbsp;features | 4 | 8 |
| Tools | 🟩&#8288;🟩&#8288;🟩&#8288;🟨&#8288;🟨&nbsp;22/33&nbsp;features | 11 | 33 |
| Front&nbsp;end&nbsp;and&nbsp;UI | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟨&nbsp;154/178&nbsp;features | 24 | 178 |
| Backend&nbsp;and&nbsp;servers | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟨&nbsp;31/33&nbsp;features | 2 | 33 |
| Cloud&nbsp;and&nbsp;infrastructure | 🟩&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;14/72&nbsp;features | 58 | 72 |
| GPUs,&nbsp;accelerators&nbsp;and&nbsp;Python | 🟩&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;8/52&nbsp;features | 44 | 52 |

<!-- /table -->

**Wika: bawat feature**

**Tapos**

<!-- table:list-language-yes -->

| Feature | Status | Proved&nbsp;by,&nbsp;or&nbsp;what&nbsp;is&nbsp;missing | Done&nbsp;on | Issue |
|---|---|---|---|---|
| One&nbsp;owner&nbsp;per&nbsp;value,&nbsp;shared&nbsp;&amp;&nbsp;and&nbsp;exclusive &amp;mut&nbsp;borrows | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Structs,&nbsp;enums&nbsp;and&nbsp;pattern&nbsp;matching | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Generics&nbsp;and&nbsp;traits,&nbsp;with&nbsp;impl&nbsp;Trait&nbsp;and&nbsp;dyn | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Closures&nbsp;that&nbsp;capture&nbsp;by&nbsp;reference&nbsp;or&nbsp;by move | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| async&nbsp;fn,&nbsp;async&nbsp;blocks&nbsp;and&nbsp;await | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Macros&nbsp;by&nbsp;example&nbsp;(macro\_rules!) | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| #[derive]&nbsp;for&nbsp;the&nbsp;standard&nbsp;traits | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Threads,&nbsp;locks&nbsp;and&nbsp;atomics | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| static&nbsp;mut | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | fn&nbsp;raw\_borrows | 2026-&#8288;12-&#8288;21 | #227 |
| include\_bytes!&nbsp;and&nbsp;include\_str! | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | include\_bytes | 2026-&#8288;12-&#8288;22 | #231 |
| Call&nbsp;C&nbsp;functions,&nbsp;and&nbsp;be&nbsp;called&nbsp;from&nbsp;C | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Modules,&nbsp;use&nbsp;paths,&nbsp;glob&nbsp;imports&nbsp;and pub(crate)&nbsp;visibility | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| extern&nbsp;crate&nbsp;and&nbsp;paths&nbsp;into&nbsp;other&nbsp;crates | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Type&nbsp;aliases | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| const&nbsp;and&nbsp;static&nbsp;items | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Thread-local&nbsp;statics | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| const&nbsp;fn&nbsp;evaluated&nbsp;at&nbsp;compile&nbsp;time | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Inline&nbsp;const&nbsp;blocks | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Const&nbsp;generic&nbsp;parameters | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Default&nbsp;type&nbsp;parameters | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| where&nbsp;clauses&nbsp;and&nbsp;supertraits | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Associated&nbsp;types&nbsp;and&nbsp;constants | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Bounds&nbsp;on&nbsp;associated&nbsp;types&nbsp;in&nbsp;place | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Generic&nbsp;associated&nbsp;types | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Higher-ranked&nbsp;trait&nbsp;bounds | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| impl&nbsp;Trait&nbsp;in&nbsp;argument&nbsp;and&nbsp;return&nbsp;position | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Precise&nbsp;capturing&nbsp;of&nbsp;impl&nbsp;Trait | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| impl&nbsp;Trait&nbsp;and&nbsp;async&nbsp;fn&nbsp;in&nbsp;traits | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Trait&nbsp;objects&nbsp;and&nbsp;upcasting&nbsp;to&nbsp;a&nbsp;supertrait | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Any&nbsp;and&nbsp;downcasting | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| ?Sized&nbsp;bounds&nbsp;over&nbsp;slices,&nbsp;str&nbsp;and&nbsp;dyn | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Operator&nbsp;overloading&nbsp;with&nbsp;Add,&nbsp;Index,&nbsp;Deref and&nbsp;the&nbsp;rest | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| From,&nbsp;Into,&nbsp;TryFrom,&nbsp;FromStr,&nbsp;AsRef&nbsp;and Borrow | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Destructors&nbsp;and&nbsp;drop&nbsp;order | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Pinning | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| unsafe&nbsp;blocks,&nbsp;unsafe&nbsp;fn&nbsp;and&nbsp;unsafe&nbsp;traits | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| unsafe&nbsp;extern&nbsp;blocks | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Raw&nbsp;pointers&nbsp;and&nbsp;raw&nbsp;references | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Function&nbsp;pointers | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Functions&nbsp;that&nbsp;never&nbsp;return | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Importing&nbsp;a&nbsp;variadic&nbsp;C&nbsp;function | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | fn&nbsp;printf | 2026-&#8288;12-&#8288;22 | #879 |
| let-else | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| let&nbsp;chains&nbsp;in&nbsp;if&nbsp;and&nbsp;while | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| while&nbsp;let&nbsp;loops | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Labeled&nbsp;loops&nbsp;and&nbsp;blocks,&nbsp;break&nbsp;with&nbsp;a&nbsp;value | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| The&nbsp;?&nbsp;operator&nbsp;on&nbsp;Result&nbsp;and&nbsp;Option | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| main&nbsp;returning&nbsp;a&nbsp;Result | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Struct&nbsp;update&nbsp;syntax | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Explicit&nbsp;enum&nbsp;discriminants&nbsp;and&nbsp;integer reprs | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Transparent&nbsp;newtypes | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Match&nbsp;guards&nbsp;and&nbsp;or-patterns | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| @&nbsp;bindings | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Slice&nbsp;patterns&nbsp;with&nbsp;rest | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Inclusive&nbsp;and&nbsp;exclusive&nbsp;range&nbsp;patterns | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Byte,&nbsp;raw,&nbsp;C-string&nbsp;and&nbsp;char&nbsp;literals | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Every&nbsp;integer&nbsp;width&nbsp;up&nbsp;to&nbsp;128&nbsp;bits,&nbsp;f32&nbsp;and f64 | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Local&nbsp;type&nbsp;inference | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Conditional&nbsp;compilation | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Unit&nbsp;tests&nbsp;and&nbsp;should\_panic | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| inline,&nbsp;cold,&nbsp;track\_caller,&nbsp;no\_mangle&nbsp;and export\_name | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Macro&nbsp;fragments&nbsp;and&nbsp;repetitions | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| env!,&nbsp;option\_env!,&nbsp;concat!,&nbsp;stringify!, include\_str!,&nbsp;offset\_of! | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| format!,&nbsp;println!,&nbsp;write!&nbsp;with&nbsp;{:?},&nbsp;{:#?}, widths&nbsp;and&nbsp;radixes | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Variables&nbsp;named&nbsp;inside&nbsp;format&nbsp;strings | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Tuples&nbsp;and&nbsp;parameter&nbsp;lists&nbsp;of&nbsp;any&nbsp;length | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Non-exhaustive&nbsp;types | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Several&nbsp;named&nbsp;impls&nbsp;of&nbsp;one&nbsp;trait&nbsp;for&nbsp;one type | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Linear&nbsp;types&nbsp;that&nbsp;must&nbsp;be&nbsp;used&nbsp;up | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |

<!-- /table -->

**Ginagawa**

<!-- table:list-language-dev -->

| Feature | Status | Proved&nbsp;by,&nbsp;or&nbsp;what&nbsp;is&nbsp;missing | Done&nbsp;on | Issue |
|---|---|---|---|---|
| Editions&nbsp;2015,&nbsp;2018&nbsp;and&nbsp;2021&nbsp;for&nbsp;.rs&nbsp;files | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟨&nbsp;7/9&nbsp;checkpoints | Left:&nbsp;use&nbsp;\*&nbsp;for&nbsp;the&nbsp;root&nbsp;in&nbsp;2015;&nbsp;names&nbsp;of 2015&nbsp;that&nbsp;are&nbsp;keywords&nbsp;since |  | #1500 |
| async&nbsp;closures&nbsp;that&nbsp;lend&nbsp;their&nbsp;captures,&nbsp;and AsyncFn | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | AsyncFn,&nbsp;AsyncFnMut&nbsp;and&nbsp;AsyncFnOnce&nbsp;bounds work&nbsp;(rattle/tests/dialect/async\_bounds). REFERENCE.md:&nbsp;an&nbsp;async&nbsp;closure&nbsp;can't&nbsp;lend its&nbsp;captures&nbsp;to&nbsp;its&nbsp;future&nbsp;yet,&nbsp;so&nbsp;one&nbsp;that changes&nbsp;a&nbsp;capture&nbsp;is&nbsp;only&nbsp;AsyncFnOnce. |  | #225 |
| Procedural&nbsp;macros&nbsp;(derive,&nbsp;attribute&nbsp;and function-like) | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | REFERENCE.md&nbsp;lists&nbsp;procedural&nbsp;macros&nbsp;as missing.&nbsp;Needs&nbsp;a&nbsp;design&nbsp;(an&nbsp;RFC)&nbsp;first. |  | #226 |
| union&nbsp;types | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | A&nbsp;union&nbsp;is&nbsp;defined,&nbsp;made&nbsp;from&nbsp;one&nbsp;field,&nbsp;and read&nbsp;and&nbsp;written&nbsp;by&nbsp;field&nbsp;in&nbsp;unsafe&nbsp;code (tests/dialect/unions).&nbsp;It&nbsp;can't&nbsp;be&nbsp;matched, held&nbsp;by&nbsp;a&nbsp;constant&nbsp;or&nbsp;passed&nbsp;to&nbsp;C&nbsp;by&nbsp;value, and&nbsp;fields&nbsp;of&nbsp;different&nbsp;types&nbsp;must&nbsp;have sizes&nbsp;known&nbsp;where&nbsp;it&nbsp;is&nbsp;declared. |  | #228 |
| repr(C)&nbsp;and&nbsp;repr(packed)&nbsp;layouts | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | repr(C)&nbsp;works&nbsp;on&nbsp;structs&nbsp;and&nbsp;on&nbsp;enums,&nbsp;and repr(packed)&nbsp;and&nbsp;repr(packed(N))&nbsp;on&nbsp;structs, tested&nbsp;in&nbsp;rattle/tests/dialect/c\_layouts against&nbsp;rustc's&nbsp;sizes&nbsp;and&nbsp;offsets.&nbsp;A&nbsp;packed struct's&nbsp;field&nbsp;that&nbsp;needs&nbsp;more&nbsp;alignment than&nbsp;N&nbsp;is&nbsp;kept&nbsp;as&nbsp;bytes&nbsp;and&nbsp;copied&nbsp;in&nbsp;and out,&nbsp;which&nbsp;no&nbsp;contract&nbsp;covers.&nbsp;It&nbsp;has&nbsp;to&nbsp;be Copy&nbsp;and&nbsp;of&nbsp;a&nbsp;type&nbsp;that&nbsp;isn't&nbsp;generic,&nbsp;a tuple&nbsp;or&nbsp;pinned,&nbsp;N&nbsp;has&nbsp;to&nbsp;be&nbsp;under&nbsp;16,&nbsp;and no&nbsp;constant&nbsp;can&nbsp;hold&nbsp;the&nbsp;struct.&nbsp;Still refused:&nbsp;a&nbsp;repr(C)&nbsp;enum&nbsp;where&nbsp;a&nbsp;variant's first&nbsp;field&nbsp;needs&nbsp;less&nbsp;alignment&nbsp;than another&nbsp;variant's&nbsp;fields.&nbsp;MIR&nbsp;has&nbsp;no&nbsp;layout rule&nbsp;for&nbsp;it. |  | #229 |
| Inline&nbsp;assembly&nbsp;(asm!)&nbsp;and&nbsp;core::arch intrinsics | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | REFERENCE.md&nbsp;lists&nbsp;both&nbsp;as&nbsp;missing. std::arch&nbsp;has&nbsp;a&nbsp;few&nbsp;x86-64&nbsp;functions&nbsp;in portable&nbsp;code,&nbsp;so&nbsp;that&nbsp;code&nbsp;with&nbsp;a&nbsp;path&nbsp;for them&nbsp;builds&nbsp;(#2077).&nbsp;SIMD&nbsp;and&nbsp;GPU&nbsp;work&nbsp;want core::arch. |  | #230 |
| Build&nbsp;scripts&nbsp;that&nbsp;run&nbsp;before&nbsp;a&nbsp;crate compiles | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | REFERENCE.md&nbsp;lists&nbsp;build&nbsp;scripts&nbsp;as&nbsp;missing; tied&nbsp;to&nbsp;the&nbsp;package&nbsp;manager&nbsp;design (rfcs/0157-packages.md). |  | #232 |
| Overflow&nbsp;checks&nbsp;that&nbsp;do&nbsp;not&nbsp;stop&nbsp;loops&nbsp;from vectorizing | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | Overflow&nbsp;checks&nbsp;keep&nbsp;a&nbsp;matmul&nbsp;loop&nbsp;scalar, 10-11x&nbsp;slower&nbsp;than&nbsp;Rust. |  | #108 |
| #[link],&nbsp;extern&nbsp;"system"&nbsp;and&nbsp;statics&nbsp;in extern&nbsp;blocks | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | Statics&nbsp;in&nbsp;extern&nbsp;"C"&nbsp;blocks&nbsp;work&nbsp;on&nbsp;x86-64 Linux&nbsp;(tests/ffi/statics).&nbsp;REFERENCE.md lists&nbsp;#[link]&nbsp;and&nbsp;extern&nbsp;"system"&nbsp;as refused. |  | #886 |
| Volatile&nbsp;memory&nbsp;access&nbsp;and&nbsp;a&nbsp;custom&nbsp;global allocator | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | Volatile&nbsp;reads&nbsp;and&nbsp;writes&nbsp;work (rattle/tests/dialect/volatile).&nbsp;GlobalAlloc is&nbsp;still&nbsp;refused. |  | #886 |

<!-- /table -->

**Hindi nakaplano**

<!-- table:list-language-no -->

| Feature | Status | Proved&nbsp;by,&nbsp;or&nbsp;what&nbsp;is&nbsp;missing | Done&nbsp;on | Issue |
|---|---|---|---|---|
| Panics&nbsp;that&nbsp;unwind&nbsp;and&nbsp;run&nbsp;destructors | 🟥&nbsp;Not&nbsp;planned | By&nbsp;default&nbsp;a&nbsp;panic&nbsp;aborts&nbsp;and&nbsp;nothing unwinds,&nbsp;so&nbsp;proofs&nbsp;never&nbsp;need&nbsp;an&nbsp;unwind path,&nbsp;and&nbsp;catch\_unwind&nbsp;can't&nbsp;catch&nbsp;a&nbsp;panic. A&nbsp;program&nbsp;built&nbsp;with&nbsp;--unproved&nbsp;--panic unwind&nbsp;runs&nbsp;its&nbsp;destructors,&nbsp;and catch\_unwind,&nbsp;join&nbsp;and&nbsp;a&nbsp;poisoned&nbsp;lock&nbsp;work as&nbsp;in&nbsp;Rust&nbsp;(rfcs/2080-unwinding.md).&nbsp;One difference&nbsp;stays:&nbsp;a&nbsp;panic&nbsp;that&nbsp;leaves&nbsp;a destructor&nbsp;always&nbsp;ends&nbsp;that&nbsp;program,&nbsp;and Rust&nbsp;unwinds&nbsp;unless&nbsp;another&nbsp;panic&nbsp;runs&nbsp;the destructor. |  |  |

<!-- /table -->

**Standard library: bawat feature**

**Tapos**

<!-- table:list-library-yes -->

| Feature | Status | Proved&nbsp;by,&nbsp;or&nbsp;what&nbsp;is&nbsp;missing | Done&nbsp;on | Issue |
|---|---|---|---|---|
| Vec,&nbsp;String,&nbsp;HashMap,&nbsp;BTreeMap,&nbsp;VecDeque, BinaryHeap&nbsp;and&nbsp;sets | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Files&nbsp;and&nbsp;directories | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| TCP&nbsp;and&nbsp;UDP&nbsp;sockets,&nbsp;IP&nbsp;addresses,&nbsp;DNS lookup | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| An&nbsp;async&nbsp;runtime:&nbsp;executor,&nbsp;timers&nbsp;and non-blocking&nbsp;sockets | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | many\_streams\_progress\_at\_once\_on\_one\_thread | 2026-&#8288;12-&#8288;21 | #240 |
| Calendar&nbsp;dates,&nbsp;time&nbsp;zones&nbsp;and&nbsp;HTTP&nbsp;dates | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | a\_zone\_file\_and\_its\_rule\_give\_the\_offset\_at\_each\_instant | 2026-&#8288;12-&#8288;20 | #241 |
| Monotonic&nbsp;and&nbsp;system&nbsp;clocks,&nbsp;durations | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Secure&nbsp;random&nbsp;numbers&nbsp;from&nbsp;the&nbsp;OS | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | the\_real\_source\_gives\_fresh\_bytes\_for\_every\_size\_and\_past\_one\_read\_of\_the\_kernel | 2026-&#8288;12-&#8288;22 | #242 |
| SHA-2,&nbsp;HMAC&nbsp;and&nbsp;constant-time&nbsp;compare | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | hmac\_known\_answers | 2026-&#8288;12-&#8288;20 | #243 |
| Option&nbsp;and&nbsp;Result&nbsp;with&nbsp;their&nbsp;combinators | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Iterator&nbsp;adapters:&nbsp;map,&nbsp;filter,&nbsp;zip,&nbsp;fold, flat\_map,&nbsp;peekable,&nbsp;step\_by,&nbsp;rev | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Slice&nbsp;methods:&nbsp;sort,&nbsp;binary\_search,&nbsp;chunks, windows | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| str&nbsp;and&nbsp;String:&nbsp;split,&nbsp;trim,&nbsp;parse,&nbsp;chars, char\_indices,&nbsp;UTF-8 | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| char&nbsp;methods&nbsp;and&nbsp;conversions | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Checked,&nbsp;wrapping&nbsp;and&nbsp;saturating&nbsp;arithmetic, bit&nbsp;counts,&nbsp;byte&nbsp;order | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Float&nbsp;math&nbsp;and&nbsp;constants | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Ordering,&nbsp;Reverse,&nbsp;Hash&nbsp;and&nbsp;Hasher | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Display&nbsp;and&nbsp;Debug,&nbsp;formatter&nbsp;builders | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| The&nbsp;Error&nbsp;trait&nbsp;and&nbsp;boxed&nbsp;errors | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Read,&nbsp;Write,&nbsp;BufRead,&nbsp;BufReader,&nbsp;BufWriter, Cursor,&nbsp;Seek,&nbsp;stdin&nbsp;and&nbsp;stdout | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Path,&nbsp;PathBuf,&nbsp;OsString,&nbsp;env::args&nbsp;and env::var | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| env::set\_var&nbsp;and&nbsp;env::remove\_var | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | fn&nbsp;are\_listed | 2026-&#8288;12-&#8288;23 | #1152 |
| CString,&nbsp;CStr&nbsp;and&nbsp;OsStr | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Box,&nbsp;Rc,&nbsp;Arc,&nbsp;Weak&nbsp;and&nbsp;Cow | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Cell,&nbsp;RefCell,&nbsp;OnceCell | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Mutex,&nbsp;RwLock,&nbsp;Condvar,&nbsp;Barrier,&nbsp;Once, OnceLock,&nbsp;LazyLock | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Atomic&nbsp;integers&nbsp;and&nbsp;fences | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Channels&nbsp;between&nbsp;threads | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Scoped&nbsp;threads,&nbsp;park,&nbsp;sleep,&nbsp;yield, available\_parallelism | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Future,&nbsp;Waker&nbsp;and&nbsp;Context | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| mem::swap/take/replace,&nbsp;MaybeUninit, ManuallyDrop,&nbsp;NonNull,&nbsp;PhantomData | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Exit&nbsp;codes&nbsp;and&nbsp;panic&nbsp;hooks | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Portable&nbsp;SIMD&nbsp;vectors | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| IPv6&nbsp;addresses&nbsp;and&nbsp;DNS&nbsp;lookups | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Socket&nbsp;timeouts,&nbsp;non-blocking&nbsp;mode&nbsp;and shutdown | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Unix&nbsp;domain&nbsp;sockets:&nbsp;streams,&nbsp;listeners&nbsp;and datagrams | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite | 2026-&#8288;12-&#8288;23 |  |
| Directories,&nbsp;metadata,&nbsp;permissions,&nbsp;symlinks and&nbsp;canonical&nbsp;paths | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Telling&nbsp;whether&nbsp;a&nbsp;stream&nbsp;is&nbsp;a&nbsp;terminal | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Handling&nbsp;Unix&nbsp;signals | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Layouts&nbsp;and&nbsp;raw&nbsp;allocation | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Optimizer&nbsp;hints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Array&nbsp;methods:&nbsp;map,&nbsp;from\_fn,&nbsp;iteration&nbsp;by value | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| The&nbsp;map&nbsp;entry&nbsp;API | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| VecDeque,&nbsp;BinaryHeap&nbsp;and&nbsp;LinkedList | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |

<!-- /table -->

**Ginagawa**

<!-- table:list-library-dev -->

| Feature | Status | Proved&nbsp;by,&nbsp;or&nbsp;what&nbsp;is&nbsp;missing | Done&nbsp;on | Issue |
|---|---|---|---|---|
| String,&nbsp;maps,&nbsp;Rc&nbsp;and&nbsp;Arc&nbsp;take&nbsp;an&nbsp;allocator | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;4/8&nbsp;checkpoints | Left:&nbsp;String;&nbsp;the&nbsp;maps;&nbsp;Rc;&nbsp;Arc |  | #238 |
| mmap,&nbsp;mprotect&nbsp;and&nbsp;io\_uring&nbsp;on&nbsp;Linux | 🟩&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;1/4&nbsp;checkpoints | Left:&nbsp;mprotect;&nbsp;file&nbsp;mappings;&nbsp;io\_uring |  | #239 |
| Every&nbsp;stable&nbsp;method&nbsp;of&nbsp;the&nbsp;usual&nbsp;std&nbsp;types | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | Left:&nbsp;the&nbsp;rarer&nbsp;methods;&nbsp;an&nbsp;allocator&nbsp;for String&nbsp;and&nbsp;the&nbsp;maps&nbsp;and&nbsp;VecDeque&nbsp;and&nbsp;Rc&nbsp;and Arc |  | #881 |
| Start&nbsp;a&nbsp;child&nbsp;process | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | REFERENCE.md:&nbsp;the&nbsp;standard&nbsp;library&nbsp;can't start&nbsp;a&nbsp;process. |  | #237 |
| Backtraces&nbsp;that&nbsp;name&nbsp;the&nbsp;calls&nbsp;that&nbsp;led&nbsp;to&nbsp;a point | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | On&nbsp;x86-64&nbsp;Linux&nbsp;it&nbsp;names&nbsp;the&nbsp;calls&nbsp;in&nbsp;every kind&nbsp;of&nbsp;build,&nbsp;without&nbsp;those&nbsp;that&nbsp;the optimizer&nbsp;inlined.&nbsp;No&nbsp;file&nbsp;or&nbsp;line&nbsp;yet,&nbsp;and unsupported&nbsp;on&nbsp;Windows,&nbsp;macOS&nbsp;and&nbsp;in&nbsp;a browser. |  | #1494 |

<!-- /table -->

**Compiler: bawat feature**

**Tapos**

<!-- table:list-compiler-yes -->

| Feature | Status | Proved&nbsp;by,&nbsp;or&nbsp;what&nbsp;is&nbsp;missing | Done&nbsp;on | Issue |
|---|---|---|---|---|
| Compile&nbsp;a&nbsp;program&nbsp;to&nbsp;a&nbsp;native&nbsp;Linux&nbsp;x86-64 executable | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Error&nbsp;messages&nbsp;that&nbsp;name&nbsp;the&nbsp;cause&nbsp;and&nbsp;where | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Panic&nbsp;messages&nbsp;that&nbsp;say&nbsp;what&nbsp;went&nbsp;wrong (index&nbsp;and&nbsp;length) | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | index&nbsp;out&nbsp;of&nbsp;bounds:&nbsp;the&nbsp;len&nbsp;is&nbsp;2&nbsp;but&nbsp;the index&nbsp;is&nbsp;2 | 2026-&#8288;12-&#8288;21 | #125 |
| Compile&nbsp;only&nbsp;the&nbsp;parts&nbsp;of&nbsp;a&nbsp;crate&nbsp;that changed | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite | 2026-&#8288;12-&#8288;23 |  |
| Optimized&nbsp;builds | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Run&nbsp;a&nbsp;program&nbsp;in&nbsp;an&nbsp;interpreter&nbsp;that&nbsp;checks undefined&nbsp;behavior | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Start&nbsp;a&nbsp;new&nbsp;crate&nbsp;from&nbsp;the&nbsp;command&nbsp;line | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |

<!-- /table -->

**Ginagawa**

<!-- table:list-compiler-dev -->

| Feature | Status | Proved&nbsp;by,&nbsp;or&nbsp;what&nbsp;is&nbsp;missing | Done&nbsp;on | Issue |
|---|---|---|---|---|
| A&nbsp;first&nbsp;hello&nbsp;world&nbsp;built&nbsp;and&nbsp;timed&nbsp;against Rust | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;2/5&nbsp;checkpoints | Left:&nbsp;built&nbsp;with&nbsp;a&nbsp;verified&nbsp;compiler;&nbsp;a check&nbsp;that&nbsp;fails&nbsp;when&nbsp;a&nbsp;number&nbsp;moves;&nbsp;the tutorial |  | #1371 |
| Cross-compile&nbsp;to&nbsp;iOS,&nbsp;Android&nbsp;and&nbsp;RISC-V through&nbsp;an&nbsp;LLVM&nbsp;backend&nbsp;(unproved) | 🟩&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;1/6&nbsp;checkpoints | Left:&nbsp;L1&nbsp;integers&nbsp;on&nbsp;x86-64&nbsp;Linux;&nbsp;L2&nbsp;memory and&nbsp;structs;&nbsp;L3&nbsp;RISC-V&nbsp;Linux;&nbsp;L5&nbsp;iOS;&nbsp;L6 Android |  | #779 |
| Download&nbsp;a&nbsp;prebuilt&nbsp;compiler&nbsp;and&nbsp;checker | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;3/9&nbsp;checkpoints | Left:&nbsp;the&nbsp;release&nbsp;key&nbsp;set&nbsp;by&nbsp;the&nbsp;owner;&nbsp;the notices&nbsp;of&nbsp;everything&nbsp;linked&nbsp;into&nbsp;the compiler&nbsp;in&nbsp;the&nbsp;package;&nbsp;a&nbsp;published release;&nbsp;macOS&nbsp;-&nbsp;a&nbsp;package&nbsp;once&nbsp;the&nbsp;compiler runs&nbsp;there;&nbsp;the&nbsp;checker&nbsp;in&nbsp;the&nbsp;package; package&nbsp;managers |  | #1371 |
| Bootstrap&nbsp;the&nbsp;compiler&nbsp;from&nbsp;source&nbsp;and&nbsp;get the&nbsp;same&nbsp;bytes | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | Two&nbsp;machines&nbsp;got&nbsp;the&nbsp;same&nbsp;bytes&nbsp;from&nbsp;source at&nbsp;163b03906 (rattle/docs/bootstrap-linux.md).&nbsp;The&nbsp;weekly bootstrap.yml&nbsp;now&nbsp;builds&nbsp;it&nbsp;twice&nbsp;and compares&nbsp;the&nbsp;bytes.&nbsp;It&nbsp;stays&nbsp;No&nbsp;until&nbsp;that has&nbsp;passed&nbsp;once. |  | #233 |
| Build&nbsp;a&nbsp;library&nbsp;that&nbsp;C&nbsp;can&nbsp;link:&nbsp;shared&nbsp;and static | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | On&nbsp;x86-64&nbsp;Linux,&nbsp;rattle\_shared\_library&nbsp;makes a&nbsp;.so,&nbsp;and&nbsp;rattle\_static\_library&nbsp;or&nbsp;`rattle archive`&nbsp;an&nbsp;.a.&nbsp;There&nbsp;is&nbsp;no&nbsp;.dylib&nbsp;or&nbsp;.dll, and&nbsp;cargo-rattle&nbsp;can't&nbsp;ask&nbsp;for&nbsp;either. |  | #1363 |
| Link-time&nbsp;optimization&nbsp;across&nbsp;crates | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | Each&nbsp;unit&nbsp;is&nbsp;optimized&nbsp;by&nbsp;itself. |  | #1364 |
| Profile-guided&nbsp;optimization | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | There&nbsp;is&nbsp;no&nbsp;way&nbsp;to&nbsp;record&nbsp;a&nbsp;profile&nbsp;or&nbsp;to use&nbsp;one. |  | #1364 |
| Debug&nbsp;information:&nbsp;line&nbsp;tables&nbsp;and&nbsp;unwind tables | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | REFERENCE.md:&nbsp;`rattle&nbsp;build&nbsp;--unproved&nbsp;-g` maps&nbsp;each&nbsp;function&nbsp;to&nbsp;the&nbsp;line&nbsp;of&nbsp;its&nbsp;`fn` and&nbsp;gives&nbsp;the&nbsp;types&nbsp;of&nbsp;its&nbsp;parameters&nbsp;and result,&nbsp;but&nbsp;does&nbsp;not&nbsp;map&nbsp;the&nbsp;statements inside&nbsp;or&nbsp;give&nbsp;local&nbsp;variables;&nbsp;no&nbsp;unwind tables,&nbsp;and&nbsp;proved&nbsp;builds&nbsp;have&nbsp;no&nbsp;line tables. |  | #234 |
| Machine-readable&nbsp;diagnostics&nbsp;for&nbsp;tools&nbsp;and agents | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;finished |  | #127 |
| Large&nbsp;return&nbsp;values&nbsp;as&nbsp;cheap&nbsp;as&nbsp;in&nbsp;Rust | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | Large&nbsp;inline&nbsp;return&nbsp;values&nbsp;cost&nbsp;about&nbsp;2.5x in&nbsp;a&nbsp;router&nbsp;hot&nbsp;path. |  | #95 |
| Warnings&nbsp;and&nbsp;lint&nbsp;levels | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | `rattle&nbsp;lint`&nbsp;finds&nbsp;unused&nbsp;variables, parameters,&nbsp;private&nbsp;items,&nbsp;imports&nbsp;and `mut`,&nbsp;and&nbsp;an&nbsp;unused&nbsp;Result&nbsp;or&nbsp;#[must\_use] of&nbsp;a&nbsp;function&nbsp;of&nbsp;the&nbsp;same&nbsp;crate,&nbsp;and&nbsp;a&nbsp;use of&nbsp;the&nbsp;crate's&nbsp;own&nbsp;deprecated&nbsp;items.&nbsp;It&nbsp;also finds&nbsp;code&nbsp;after&nbsp;a&nbsp;return,&nbsp;break&nbsp;or continue,&nbsp;needless&nbsp;parentheses&nbsp;and&nbsp;unusual names.&nbsp;It&nbsp;obeys&nbsp;allow,&nbsp;warn,&nbsp;deny,&nbsp;forbid and&nbsp;expect,&nbsp;and&nbsp;reports&nbsp;an&nbsp;unfulfilled #[expect]&nbsp;of&nbsp;unused\_variables&nbsp;and&nbsp;unused\_mut where&nbsp;it&nbsp;can&nbsp;be&nbsp;sure.&nbsp;Still&nbsp;missing: warnings&nbsp;from&nbsp;an&nbsp;ordinary&nbsp;build,&nbsp;an&nbsp;unused result&nbsp;or&nbsp;a&nbsp;deprecated&nbsp;item&nbsp;of&nbsp;another crate,&nbsp;#[must\_use]&nbsp;on&nbsp;a&nbsp;type,&nbsp;a&nbsp;deprecated field&nbsp;or&nbsp;method&nbsp;that&nbsp;needs&nbsp;types,&nbsp;code&nbsp;after a&nbsp;call&nbsp;that&nbsp;never&nbsp;returns,&nbsp;and&nbsp;an unfulfilled&nbsp;#[expect]&nbsp;of&nbsp;any&nbsp;other&nbsp;lint. |  | #878 |

<!-- /table -->

**Hindi nakaplano**

<!-- table:list-compiler-no -->

| Feature | Status | Proved&nbsp;by,&nbsp;or&nbsp;what&nbsp;is&nbsp;missing | Done&nbsp;on | Issue |
|---|---|---|---|---|
| A&nbsp;stack&nbsp;overflow&nbsp;prints&nbsp;a&nbsp;message&nbsp;instead&nbsp;of a&nbsp;bare&nbsp;trap | 🟥&nbsp;Not&nbsp;planned | No&nbsp;write&nbsp;before&nbsp;the&nbsp;trap&nbsp;can&nbsp;be&nbsp;proved&nbsp;to come&nbsp;back,&nbsp;so&nbsp;the&nbsp;runtime&nbsp;stays&nbsp;silent&nbsp;(RFC 1309).&nbsp;`cargo&nbsp;rattle&nbsp;run`,&nbsp;`test`&nbsp;and `bench`&nbsp;say&nbsp;after&nbsp;the&nbsp;program&nbsp;what&nbsp;a&nbsp;trap without&nbsp;a&nbsp;panic&nbsp;message&nbsp;probably&nbsp;means. |  |  |

<!-- /table -->

**Mga patunay: bawat feature**

**Tapos**

<!-- table:list-proofs-yes -->

| Feature | Status | Proved&nbsp;by,&nbsp;or&nbsp;what&nbsp;is&nbsp;missing | Done&nbsp;on | Issue |
|---|---|---|---|---|
| Every&nbsp;program&nbsp;is&nbsp;proved&nbsp;free&nbsp;of&nbsp;undefined behavior | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Contracts:&nbsp;requires,&nbsp;ensures,&nbsp;invariants, total | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Proofs&nbsp;reach&nbsp;the&nbsp;machine&nbsp;code&nbsp;(assurance level&nbsp;A3) | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| AnTT,&nbsp;the&nbsp;small&nbsp;checker&nbsp;every&nbsp;proof&nbsp;goes through | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |

<!-- /table -->

**Ginagawa**

<!-- table:list-proofs-dev -->

| Feature | Status | Proved&nbsp;by,&nbsp;or&nbsp;what&nbsp;is&nbsp;missing | Done&nbsp;on | Issue |
|---|---|---|---|---|
| Contracts&nbsp;for&nbsp;the&nbsp;whole&nbsp;standard&nbsp;library | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | Left:&nbsp;contracts&nbsp;for&nbsp;every&nbsp;module |  | #235 |
| A&nbsp;proved&nbsp;model&nbsp;of&nbsp;ARM64&nbsp;(A64)&nbsp;to&nbsp;carry proofs&nbsp;to&nbsp;ARM&nbsp;machine&nbsp;code | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | Left:&nbsp;the&nbsp;rest&nbsp;of&nbsp;integer&nbsp;user&nbsp;mode;&nbsp;the same&nbsp;model&nbsp;in&nbsp;AnTT |  | #7 |
| Generated&nbsp;proofs&nbsp;that&nbsp;always&nbsp;check | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | REFERENCE.md:&nbsp;some&nbsp;valid&nbsp;functions&nbsp;get&nbsp;'the proof&nbsp;generated&nbsp;doesn't&nbsp;check'. |  | #31 |
| Proofs&nbsp;of&nbsp;very&nbsp;large&nbsp;crates&nbsp;in&nbsp;one&nbsp;run | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | REFERENCE.md:&nbsp;3,000&nbsp;generated&nbsp;functions&nbsp;take over&nbsp;half&nbsp;of&nbsp;AnTT's&nbsp;step&nbsp;limit. |  | #236 |

<!-- /table -->

**Mga tool: bawat feature**

**Tapos**

<!-- table:list-tooling-yes -->

| Feature | Status | Proved&nbsp;by,&nbsp;or&nbsp;what&nbsp;is&nbsp;missing | Done&nbsp;on | Issue |
|---|---|---|---|---|
| A&nbsp;source&nbsp;formatter&nbsp;whose&nbsp;output&nbsp;is&nbsp;proved&nbsp;to keep&nbsp;the&nbsp;program | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| A&nbsp;language&nbsp;server&nbsp;for&nbsp;AnTT&nbsp;proofs | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Syntax&nbsp;highlighting&nbsp;grammars&nbsp;(TextMate, tree-sitter) | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| antt&nbsp;check&nbsp;of&nbsp;a&nbsp;project&nbsp;writes&nbsp;the&nbsp;project YAML&nbsp;notes&nbsp;its&nbsp;repository&nbsp;lacks;&nbsp;they&nbsp;are mandatory | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | a\_check\_of\_a\_project\_writes\_the\_missing\_notes | 2026-&#8288;12-&#8288;22 |  |
| Profiles&nbsp;that&nbsp;name&nbsp;inlined&nbsp;functions | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| One&nbsp;command&nbsp;that&nbsp;runs&nbsp;a&nbsp;crate's&nbsp;tests | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | test\_runs\_every\_test\_target\_and\_sums\_the\_counts | 2026-&#8288;12-&#8288;22 | #245 |
| Tests,&nbsp;examples,&nbsp;benches&nbsp;and&nbsp;several programs&nbsp;in&nbsp;one&nbsp;package | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | test\_bin\_and\_example\_each\_start\_the\_right\_program | 2026-&#8288;12-&#8288;23 | #1366 |
| API&nbsp;docs&nbsp;generated&nbsp;from&nbsp;doc&nbsp;comments | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | each\_public\_module\_gets\_a\_page\_linked\_from\_its\_parent | 2026-&#8288;12-&#8288;21 | #246 |
| Doc&nbsp;links&nbsp;to&nbsp;enum&nbsp;variants&nbsp;and&nbsp;public&nbsp;named struct&nbsp;fields | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | public\_type\_members\_have\_links\_on\_their\_types\_page | 2026-&#8288;12-&#8288;24 | #1801 |
| Benchmarks | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | test\_a\_program\_is\_built\_with\_the\_library\_and\_timed\_and\_compared | 2026-&#8288;12-&#8288;23 | #880 |
| Code&nbsp;coverage&nbsp;reports | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | test\_how\_often\_each\_line\_ran | 2026-&#8288;12-&#8288;24 | #880 |
| Fuzz&nbsp;testing&nbsp;of&nbsp;a&nbsp;user's&nbsp;crate | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | test\_coverage\_leads\_to\_a\_panic\_behind\_five\_conditions | 2026-&#8288;12-&#8288;23 | #880 |
| Examples&nbsp;in&nbsp;doc&nbsp;comments&nbsp;run&nbsp;as&nbsp;tests | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | test\_each\_example\_is\_built\_and\_run | 2026-&#8288;12-&#8288;23 | #880 |
| Hermetic&nbsp;builds&nbsp;of&nbsp;many&nbsp;crates | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Prove&nbsp;a&nbsp;program's&nbsp;largest&nbsp;stack&nbsp;depth | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Pack&nbsp;a&nbsp;package&nbsp;into&nbsp;an&nbsp;archive&nbsp;with&nbsp;its checksum | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | test\_pack\_writes\_archive\_with\_manifest\_and\_sha256 | 2026-&#8288;12-&#8288;20 |  |
| Warn&nbsp;when&nbsp;a&nbsp;dependency&nbsp;has&nbsp;a&nbsp;known vulnerability | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | test\_a\_known\_vulnerability\_in\_the\_lock\_exits\_nonzero | 2026-&#8288;12-&#8288;21 | #1156 |
| Add&nbsp;a&nbsp;dependency&nbsp;from&nbsp;the&nbsp;command&nbsp;line | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | test\_add\_writes\_entry\_and\_rechecks\_sha256 | 2026-&#8288;12-&#8288;20 |  |
| Print&nbsp;the&nbsp;dependency&nbsp;graph | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | test\_the\_tree\_is\_drawn\_like\_cargo\_tree | 2026-&#8288;12-&#8288;22 |  |
| Copy&nbsp;every&nbsp;dependency's&nbsp;source&nbsp;into&nbsp;the&nbsp;repo | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | test\_every\_package\_is\_copied\_into\_its\_folder\_and\_the\_paths\_are\_printed | 2026-&#8288;12-&#8288;22 |  |
| Machine-readable&nbsp;package&nbsp;and&nbsp;dependency&nbsp;data | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | test\_format\_version\_and\_one\_line | 2026-&#8288;12-&#8288;22 |  |
| A&nbsp;command&nbsp;that&nbsp;runs&nbsp;again&nbsp;after&nbsp;each&nbsp;change | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | test\_a\_save\_starts\_one\_more\_run | 2026-&#8288;12-&#8288;28 |  |

<!-- /table -->

**Ginagawa**

<!-- table:list-tooling-dev -->

| Feature | Status | Proved&nbsp;by,&nbsp;or&nbsp;what&nbsp;is&nbsp;missing | Done&nbsp;on | Issue |
|---|---|---|---|---|
| A&nbsp;package&nbsp;manager:&nbsp;depend&nbsp;on&nbsp;other&nbsp;people's crates&nbsp;by&nbsp;version | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | Left:&nbsp;an&nbsp;index&nbsp;that&nbsp;is&nbsp;online |  | #1381 |
| Try&nbsp;the&nbsp;language&nbsp;in&nbsp;a&nbsp;browser | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | stack/playground&nbsp;is&nbsp;a&nbsp;page&nbsp;of&nbsp;recorded examples.&nbsp;Neither&nbsp;the&nbsp;compiler&nbsp;nor&nbsp;antt&nbsp;runs in&nbsp;the&nbsp;browser. |  | #1370 |
| A&nbsp;language&nbsp;server&nbsp;for&nbsp;Rattle&nbsp;source&nbsp;in editors | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | stack/lsp&nbsp;shows&nbsp;the&nbsp;compiler's&nbsp;errors&nbsp;as&nbsp;you type&nbsp;and&nbsp;answers&nbsp;hover,&nbsp;go&nbsp;to&nbsp;definition, completion,&nbsp;references&nbsp;and&nbsp;document&nbsp;symbols by&nbsp;name&nbsp;and&nbsp;scope.&nbsp;With&nbsp;rattle&nbsp;analysis, hover&nbsp;and&nbsp;go&nbsp;to&nbsp;definition&nbsp;can&nbsp;use&nbsp;the compiler's&nbsp;choice&nbsp;of&nbsp;method.&nbsp;Rename&nbsp;still refuses&nbsp;ambiguous&nbsp;calls.&nbsp;Code&nbsp;actions&nbsp;are missing.&nbsp;antt-lsp&nbsp;serves&nbsp;AnTT&nbsp;files. |  | #1163 |
| Editor&nbsp;help&nbsp;that&nbsp;knows&nbsp;types:&nbsp;methods,&nbsp;code actions,&nbsp;inlay&nbsp;hints&nbsp;and&nbsp;signature&nbsp;help | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | With&nbsp;rattle&nbsp;analysis,&nbsp;stack/lsp&nbsp;can&nbsp;use&nbsp;the compiler's&nbsp;choice&nbsp;of&nbsp;method&nbsp;for&nbsp;hover&nbsp;and&nbsp;go to&nbsp;definition.&nbsp;Code&nbsp;actions,&nbsp;inlay&nbsp;hints&nbsp;and signature&nbsp;help&nbsp;are&nbsp;missing. |  | #1365 |
| An&nbsp;agent&nbsp;toolkit&nbsp;for&nbsp;proofs&nbsp;(MCP&nbsp;server,&nbsp;CI action,&nbsp;benchmark) | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;finished |  | #128 |
| A&nbsp;linter&nbsp;with&nbsp;style&nbsp;and&nbsp;correctness&nbsp;checks | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | Besides&nbsp;the&nbsp;compiler's&nbsp;own&nbsp;lints&nbsp;(see compiler-warnings),&nbsp;`rattle&nbsp;lint`&nbsp;has&nbsp;eleven of&nbsp;Clippy's&nbsp;by&nbsp;the&nbsp;same&nbsp;names:&nbsp;eq\_op, never\_loop,&nbsp;self\_assignment,&nbsp;collapsible\_if, collapsible\_else\_if,&nbsp;needless\_bool, needless\_return,&nbsp;redundant\_field\_names, redundant\_static\_lifetimes,&nbsp;unused\_unit&nbsp;and wildcard\_in\_or\_patterns,&nbsp;and&nbsp;the&nbsp;groups clippy::all,&nbsp;style,&nbsp;complexity&nbsp;and correctness.&nbsp;Clippy&nbsp;has&nbsp;several&nbsp;hundred.&nbsp;It also&nbsp;suggests&nbsp;loop&nbsp;for&nbsp;while&nbsp;true.&nbsp;It&nbsp;knows no&nbsp;types,&nbsp;so&nbsp;every&nbsp;lint&nbsp;that&nbsp;needs&nbsp;one&nbsp;is missing. |  | #878 |
| Workspaces,&nbsp;feature&nbsp;flags&nbsp;and&nbsp;a&nbsp;lock&nbsp;file | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | cargo&nbsp;rattle&nbsp;supports&nbsp;workspaces&nbsp;and&nbsp;a shared&nbsp;Rattle.lock.json,&nbsp;but&nbsp;manifest feature&nbsp;flags&nbsp;are&nbsp;still&nbsp;missing. |  | #897 |
| Publish&nbsp;a&nbsp;package&nbsp;to&nbsp;a&nbsp;shared&nbsp;index | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | cargo&nbsp;rattle&nbsp;publish&nbsp;writes&nbsp;the&nbsp;entry&nbsp;for&nbsp;an index,&nbsp;with&nbsp;tests&nbsp;against&nbsp;a&nbsp;sample&nbsp;one;&nbsp;no index&nbsp;is&nbsp;online&nbsp;yet. |  | #1381 |
| Search&nbsp;the&nbsp;package&nbsp;index&nbsp;from&nbsp;the&nbsp;command line | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | cargo&nbsp;rattle&nbsp;search&nbsp;reads&nbsp;an&nbsp;index,&nbsp;with tests&nbsp;against&nbsp;a&nbsp;sample&nbsp;one;&nbsp;no&nbsp;index&nbsp;is online&nbsp;yet. |  | #1381 |
| Build&nbsp;and&nbsp;install&nbsp;a&nbsp;binary&nbsp;package | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | `cargo&nbsp;rattle&nbsp;install`&nbsp;builds&nbsp;a&nbsp;program&nbsp;in&nbsp;a local&nbsp;module&nbsp;with&nbsp;Bazel&nbsp;and&nbsp;copies&nbsp;it;&nbsp;it cannot&nbsp;install&nbsp;a&nbsp;package&nbsp;by&nbsp;name&nbsp;yet. |  | #897 |
| Move&nbsp;dependencies&nbsp;to&nbsp;newer&nbsp;versions&nbsp;within their&nbsp;bounds | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | `cargo&nbsp;rattle&nbsp;update`&nbsp;works&nbsp;against&nbsp;an&nbsp;index folder;&nbsp;the&nbsp;public&nbsp;index&nbsp;holds&nbsp;no&nbsp;package yet&nbsp;(#405). |  | #897 |

<!-- /table -->

**Backend at server: bawat feature**

**Tapos**

<!-- table:list-backend-yes -->

| Feature | Status | Proved&nbsp;by,&nbsp;or&nbsp;what&nbsp;is&nbsp;missing | Done&nbsp;on | Issue |
|---|---|---|---|---|
| Parse&nbsp;HTTP/1.1&nbsp;request&nbsp;heads&nbsp;strictly, refusing&nbsp;smuggling&nbsp;tricks | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | malformed\_heads\_are\_refused | 2026-&#8288;12-&#8288;20 |  |
| Parse&nbsp;a&nbsp;head&nbsp;that&nbsp;arrives&nbsp;in&nbsp;pieces | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | every\_prefix\_of\_a\_head\_is\_incomplete\_never\_refused | 2026-&#8288;12-&#8288;20 |  |
| An&nbsp;HTTP&nbsp;parser&nbsp;proved&nbsp;against&nbsp;a&nbsp;written grammar | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | test\_this\_tree\_passes | 2026-&#8288;12-&#8288;22 | #151 |
| Build&nbsp;responses&nbsp;that&nbsp;carry&nbsp;the&nbsp;real&nbsp;length and&nbsp;refuse&nbsp;header&nbsp;injection | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | responses\_carry\_the\_real\_length\_and\_refuse\_split\_headers | 2026-&#8288;12-&#8288;20 |  |
| A&nbsp;router&nbsp;with&nbsp;path&nbsp;parameters&nbsp;and&nbsp;405&nbsp;with Allow | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | a\_path\_with\_other\_methods\_lists\_them | 2026-&#8288;12-&#8288;20 |  |
| JSON:&nbsp;strict&nbsp;decode,&nbsp;compact&nbsp;encode,&nbsp;round trip | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | decode\_reads\_back\_what\_encode\_wrote | 2026-&#8288;12-&#8288;20 |  |
| Turn&nbsp;structs&nbsp;to&nbsp;and&nbsp;from&nbsp;JSON&nbsp;without hand-written&nbsp;code | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | a\_record\_writes\_its\_fields\_in\_order\_and\_reads\_them\_back | 2026-&#8288;12-&#8288;20 | #267 |
| Serve&nbsp;HTTP&nbsp;over&nbsp;TCP&nbsp;with&nbsp;limits&nbsp;on&nbsp;body&nbsp;size and&nbsp;connections | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | the\_server\_answers\_over\_a\_real\_socket\_and\_survives\_a\_panic | 2026-&#8288;12-&#8288;20 |  |
| Answer&nbsp;503&nbsp;past&nbsp;the&nbsp;connection&nbsp;limit&nbsp;instead of&nbsp;falling&nbsp;over | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | past\_the\_connection\_limit\_a\_new\_connection\_gets\_503 | 2026-&#8288;12-&#8288;20 |  |
| A&nbsp;handler&nbsp;that&nbsp;panics&nbsp;gets&nbsp;500&nbsp;and&nbsp;the server&nbsp;keeps&nbsp;running | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | a\_panicking\_handler\_gets\_500 | 2026-&#8288;12-&#8288;20 |  |
| An&nbsp;example&nbsp;app:&nbsp;accounts,&nbsp;a&nbsp;page&nbsp;and&nbsp;a&nbsp;JSON API&nbsp;from&nbsp;the&nbsp;whole&nbsp;stack | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | a\_person\_signs\_up\_and\_keeps\_notes\_through\_the\_api | 2026-&#8288;12-&#8288;20 |  |
| Keep-alive:&nbsp;many&nbsp;requests&nbsp;on&nbsp;one&nbsp;connection | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | two\_requests\_share\_one\_connection\_until\_one\_asks\_to\_close | 2026-&#8288;12-&#8288;19 |  |
| Chunked&nbsp;transfer&nbsp;encoding&nbsp;and&nbsp;streamed bodies | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | a\_streamed\_response\_is\_chunked\_for\_http\_1\_1\_and\_until\_close\_for\_http\_1\_0 | 2026-&#8288;12-&#8288;19 |  |
| An&nbsp;async&nbsp;server&nbsp;instead&nbsp;of&nbsp;a&nbsp;thread&nbsp;per connection | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | a\_slow\_reader\_does\_not\_hold\_the\_event\_loop | 2026-&#8288;12-&#8288;22 | #270 |
| HTTP/3&nbsp;over&nbsp;QUIC | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | a\_client\_gets\_the\_answers\_that\_it\_would\_get\_over\_http\_2 | 2026-&#8288;12-&#8288;22 | #273 |
| WebSockets | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | three\_messages\_come\_back\_in\_order\_and\_the\_close\_is\_clean | 2026-&#8288;12-&#8288;20 | #274 |
| Serve&nbsp;static&nbsp;files&nbsp;with&nbsp;ETag&nbsp;and&nbsp;Range | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | files\_are\_served\_over\_a\_real\_socket\_with\_etag\_range\_and\_conditions | 2026-&#8288;12-&#8288;20 |  |
| Middleware:&nbsp;logging,&nbsp;timeouts,&nbsp;CORS, compression | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | text\_is\_compressed\_for\_a\_client\_that\_accepts\_gzip | 2026-&#8288;12-&#8288;20 | #276 |
| Limit&nbsp;how&nbsp;many&nbsp;requests&nbsp;a&nbsp;client&nbsp;may&nbsp;make | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | a\_burst\_passes\_and\_the\_next\_is\_refused\_with\_the\_time\_to\_wait | 2026-&#8288;12-&#8288;23 |  |
| Refuse&nbsp;requests&nbsp;that&nbsp;another&nbsp;site&nbsp;makes&nbsp;with a&nbsp;user's&nbsp;cookies | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | cross\_site\_same\_site\_and\_unknown\_values\_are\_refused | 2026-&#8288;12-&#8288;23 |  |
| Cookies&nbsp;and&nbsp;signed&nbsp;sessions | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | a\_session\_goes\_through\_the\_server\_and\_back | 2026-&#8288;12-&#8288;19 |  |
| Authentication:&nbsp;password&nbsp;hashing&nbsp;and&nbsp;bearer tokens | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | the\_hs256\_example\_of\_rfc\_7515\_verifies | 2026-&#8288;12-&#8288;20 | #278 |
| Graceful&nbsp;shutdown&nbsp;on&nbsp;SIGTERM:&nbsp;finish&nbsp;open requests,&nbsp;then&nbsp;stop | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | a\_signal\_finishes\_the\_request\_in\_flight\_and\_then\_serve\_returns | 2026-&#8288;12-&#8288;27 | #279 |
| An&nbsp;HTTP&nbsp;client | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | the\_client\_talks\_to\_the\_stack\_server | 2026-&#8288;12-&#8288;19 | #280 |
| An&nbsp;embedded&nbsp;SQL&nbsp;database | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | what\_committed\_is\_there\_when\_it\_opens\_again | 2026-&#8288;12-&#8288;21 |  |
| A&nbsp;Postgres&nbsp;client | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | a\_session\_signs\_in\_with\_scram\_asks\_and\_ends\_in\_order | 2026-&#8288;12-&#8288;20 |  |
| An&nbsp;ORM:&nbsp;tables&nbsp;as&nbsp;structs,&nbsp;and&nbsp;queries&nbsp;that the&nbsp;compiler&nbsp;checks | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | the\_embedded\_database\_passes\_the\_suite | 2026-&#8288;12-&#8288;23 | #69 |
| Structured&nbsp;logs&nbsp;and&nbsp;traces | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | a\_line\_is\_time\_level\_message\_then\_the\_fields | 2026-&#8288;12-&#8288;20 |  |
| Configuration&nbsp;from&nbsp;the&nbsp;environment&nbsp;and arguments | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | Rattle's&nbsp;own&nbsp;test&nbsp;suite |  |  |
| Background&nbsp;jobs&nbsp;and&nbsp;scheduled&nbsp;tasks | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | a\_queue\_retries\_failures\_with\_doubling\_waits\_and\_shuts\_down\_gracefully | 2026-&#8288;12-&#8288;20 | #284 |
| One-time&nbsp;codes&nbsp;from&nbsp;an&nbsp;authenticator&nbsp;app (TOTP&nbsp;and&nbsp;HOTP) | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | totp\_gives\_the\_values\_of\_rfc\_6238\_appendix\_b\_for\_the\_three\_hashes | 2026-&#8288;12-&#8288;21 |  |

<!-- /table -->

**Ginagawa**

<!-- table:list-backend-dev -->

| Feature | Status | Proved&nbsp;by,&nbsp;or&nbsp;what&nbsp;is&nbsp;missing | Done&nbsp;on | Issue |
|---|---|---|---|---|
| HTTPS&nbsp;(TLS&nbsp;1.3) | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&nbsp;2/4&nbsp;checkpoints | Left:&nbsp;runs&nbsp;against&nbsp;more&nbsp;clients;&nbsp;an&nbsp;outside review |  | #271 |
| HTTP/2 | 🟩&#8288;🟩&#8288;🟩&#8288;🟩&#8288;🟨&nbsp;5/6&nbsp;checkpoints | Left:&nbsp;runs&nbsp;against&nbsp;more&nbsp;clients |  | #272 |

<!-- /table -->

**Cloud at imprastruktura: bawat feature**

**Tapos**

<!-- table:list-cloud-yes -->

| Feature | Status | Proved&nbsp;by,&nbsp;or&nbsp;what&nbsp;is&nbsp;missing | Done&nbsp;on | Issue |
|---|---|---|---|---|
| A&nbsp;minimal&nbsp;container&nbsp;image:&nbsp;static&nbsp;binary, scratch&nbsp;base,&nbsp;non-root | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | 65534 | 2026-&#8288;12-&#8288;20 |  |
| Deploy&nbsp;templates&nbsp;for&nbsp;common&nbsp;hosts&nbsp;(Fly, Cloud&nbsp;Run,&nbsp;Kubernetes) | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | each\_file\_names\_the\_image\_port\_and\_health\_path | 2026-&#8288;12-&#8288;20 |  |
| Serverless&nbsp;functions | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | the\_loop\_answers\_each\_invocation\_and\_reports\_a\_bad\_one | 2026-&#8288;12-&#8288;20 |  |
| Health&nbsp;checks&nbsp;and&nbsp;metrics&nbsp;endpoints | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | the\_endpoints\_work\_over\_a\_real\_socket | 2026-&#8288;12-&#8288;19 |  |
| AWS:&nbsp;a&nbsp;deploy&nbsp;file&nbsp;for&nbsp;containers&nbsp;on&nbsp;ECS | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | an\_ecs\_template\_has\_the\_service\_and\_its\_two\_roles | 2026-&#8288;12-&#8288;23 |  |
| Oracle&nbsp;Cloud:&nbsp;a&nbsp;deploy&nbsp;file&nbsp;for&nbsp;Container Instances | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | an\_oracle\_instance\_runs\_without\_root\_on\_a\_read\_only\_root | 2026-&#8288;12-&#8288;23 |  |
| AI&nbsp;models&nbsp;hosted&nbsp;by&nbsp;a&nbsp;cloud,&nbsp;called&nbsp;from&nbsp;a server | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | a\_recorded\_answer\_is\_read\_whole\_and\_streamed | 2026-&#8288;12-&#8288;23 | #1431 |
| GitHub:&nbsp;publish&nbsp;built&nbsp;programs&nbsp;as&nbsp;a&nbsp;release | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | test\_every\_built\_file\_is\_published\_with\_its\_sum | 2026-&#8288;12-&#8288;23 | #1433 |
| Sign&nbsp;in&nbsp;with&nbsp;any&nbsp;OpenID&nbsp;Connect&nbsp;provider | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | a\_person\_signs\_in | 2026-&#8288;12-&#8288;23 | #1408 |
| Check&nbsp;a&nbsp;provider's&nbsp;ID&nbsp;token&nbsp;(RS256&nbsp;and&nbsp;ES256 signatures) | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | the\_examples\_of\_openid\_connect\_core\_verify | 2026-&#8288;12-&#8288;22 | #1375 |
| Read&nbsp;the&nbsp;signed-in&nbsp;person's&nbsp;name&nbsp;and&nbsp;email from&nbsp;the&nbsp;provider | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | the\_name\_and\_the\_address\_come\_from\_the\_provider\_and\_may\_be\_missing | 2026-&#8288;12-&#8288;23 | #1414 |
| Stay&nbsp;signed&nbsp;in:&nbsp;renew&nbsp;a&nbsp;provider's&nbsp;token | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | a\_renewal\_leaves\_the\_refresh\_token\_to\_use\_next | 2026-&#8288;12-&#8288;23 | #1414 |
| Sign&nbsp;out&nbsp;at&nbsp;the&nbsp;provider:&nbsp;revoke&nbsp;its&nbsp;token | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | a\_token\_that\_was\_given\_back\_is\_dead | 2026-&#8288;12-&#8288;23 | #1414 |
| Cloud&nbsp;save&nbsp;on&nbsp;your&nbsp;own&nbsp;server | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | two\_devices\_in\_conflict\_over\_the\_network | 2026-&#8288;12-&#8288;23 | #1434 |

<!-- /table -->

**Ginagawa**

<!-- table:list-cloud-dev -->

| Feature | Status | Proved&nbsp;by,&nbsp;or&nbsp;what&nbsp;is&nbsp;missing | Done&nbsp;on | Issue |
|---|---|---|---|---|
| Google&nbsp;Cloud:&nbsp;read&nbsp;and&nbsp;write&nbsp;Cloud&nbsp;Storage from&nbsp;a&nbsp;Rattle&nbsp;server | 🟩&#8288;🟩&#8288;🟩&#8288;🟨&nbsp;3/4&nbsp;checkpoints | Left:&nbsp;a&nbsp;run&nbsp;that&nbsp;stores&nbsp;and&nbsp;reads&nbsp;an&nbsp;object in&nbsp;a&nbsp;real&nbsp;bucket |  | #1417 |
| AWS:&nbsp;read&nbsp;and&nbsp;write&nbsp;S3&nbsp;with&nbsp;signed&nbsp;requests from&nbsp;a&nbsp;Rattle&nbsp;server | 🟩&#8288;🟩&#8288;🟩&#8288;🟨&nbsp;3/4&nbsp;checkpoints | Left:&nbsp;a&nbsp;run&nbsp;against&nbsp;AWS |  | #1416 |
| Oracle&nbsp;Cloud:&nbsp;read&nbsp;and&nbsp;write&nbsp;Object&nbsp;Storage | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | Left:&nbsp;a&nbsp;run&nbsp;against&nbsp;Oracle&nbsp;Cloud |  | #1416 |
| Backblaze:&nbsp;read&nbsp;and&nbsp;write&nbsp;B2&nbsp;storage | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | Left:&nbsp;a&nbsp;run&nbsp;against&nbsp;Backblaze |  | #1416 |
| The&nbsp;Kubernetes&nbsp;deploy&nbsp;file&nbsp;run&nbsp;on&nbsp;GKE,&nbsp;EKS, AKS&nbsp;and&nbsp;OKE | 🟩&#8288;🟨&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;1/5&nbsp;checkpoints | Left:&nbsp;Google&nbsp;Cloud&nbsp;-&nbsp;a&nbsp;run&nbsp;on&nbsp;GKE;&nbsp;AWS&nbsp;-&nbsp;a run&nbsp;on&nbsp;EKS;&nbsp;Azure&nbsp;-&nbsp;a&nbsp;run&nbsp;on&nbsp;AKS;&nbsp;Oracle Cloud&nbsp;-&nbsp;a&nbsp;run&nbsp;on&nbsp;OKE |  | #1423 |
| Google&nbsp;Cloud:&nbsp;serverless&nbsp;functions | 🟩&#8288;🟨&nbsp;1/2&nbsp;checkpoints | Left:&nbsp;a&nbsp;run&nbsp;on&nbsp;Cloud&nbsp;Run |  | #1421 |
| Azure:&nbsp;serverless&nbsp;functions | 🟩&#8288;🟨&nbsp;1/2&nbsp;checkpoints | Left:&nbsp;a&nbsp;run&nbsp;in&nbsp;the&nbsp;Azure&nbsp;Functions&nbsp;host |  | #1421 |
| Oracle&nbsp;Cloud:&nbsp;serverless&nbsp;functions | 🟩&#8288;🟨&nbsp;1/2&nbsp;checkpoints | Left:&nbsp;a&nbsp;run&nbsp;on&nbsp;Oracle&nbsp;Cloud |  | #1421 |
| Managed&nbsp;Postgres&nbsp;on&nbsp;each&nbsp;cloud,&nbsp;over&nbsp;TLS | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;2/6&nbsp;checkpoints | Left:&nbsp;Google&nbsp;Cloud&nbsp;-&nbsp;a&nbsp;run&nbsp;against&nbsp;Cloud SQL;&nbsp;AWS&nbsp;-&nbsp;a&nbsp;run&nbsp;against&nbsp;RDS;&nbsp;Azure&nbsp;-&nbsp;a&nbsp;run against&nbsp;Azure&nbsp;Database;&nbsp;Oracle&nbsp;Cloud&nbsp;-&nbsp;a&nbsp;run against&nbsp;OCI&nbsp;PostgreSQL |  | #1422 |
| Push&nbsp;images&nbsp;to&nbsp;each&nbsp;cloud's&nbsp;own&nbsp;registry | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&nbsp;2/4&nbsp;checkpoints | Left:&nbsp;a&nbsp;real&nbsp;run&nbsp;for&nbsp;each&nbsp;cloud&nbsp;that&nbsp;is linked&nbsp;in&nbsp;the&nbsp;pull&nbsp;request;&nbsp;Oracle&nbsp;Cloud |  | #1424 |
| Read&nbsp;secrets&nbsp;from&nbsp;each&nbsp;cloud's&nbsp;secret&nbsp;store | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&nbsp;2/4&nbsp;checkpoints | Left:&nbsp;a&nbsp;run&nbsp;that&nbsp;reads&nbsp;a&nbsp;real&nbsp;secret&nbsp;in&nbsp;each cloud;&nbsp;keys&nbsp;and&nbsp;tokens&nbsp;from&nbsp;the&nbsp;metadata service |  | #1425 |
| Message&nbsp;queues:&nbsp;send&nbsp;and&nbsp;receive&nbsp;jobs | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | Left:&nbsp;a&nbsp;run&nbsp;against&nbsp;a&nbsp;real&nbsp;queue;&nbsp;the&nbsp;queues of&nbsp;the&nbsp;other&nbsp;clouds |  | #1426 |
| Run&nbsp;a&nbsp;job&nbsp;on&nbsp;a&nbsp;schedule&nbsp;from&nbsp;the&nbsp;cloud | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | Left:&nbsp;a&nbsp;run&nbsp;with&nbsp;a&nbsp;job&nbsp;of&nbsp;the&nbsp;real scheduler;&nbsp;the&nbsp;schedulers&nbsp;of&nbsp;the&nbsp;other clouds |  | #1426 |
| Publish&nbsp;a&nbsp;static&nbsp;site&nbsp;to&nbsp;storage&nbsp;behind&nbsp;a CDN | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | Left:&nbsp;a&nbsp;run&nbsp;that&nbsp;publishes&nbsp;a&nbsp;site&nbsp;to&nbsp;a&nbsp;real bucket&nbsp;behind&nbsp;a&nbsp;CDN |  | #1427 |
| Send&nbsp;logs&nbsp;and&nbsp;metrics&nbsp;to&nbsp;each&nbsp;cloud's monitoring | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | Left:&nbsp;a&nbsp;run&nbsp;against&nbsp;the&nbsp;monitoring&nbsp;of&nbsp;each cloud |  | #1428 |
| Deploy&nbsp;from&nbsp;GitHub&nbsp;Actions&nbsp;to&nbsp;each&nbsp;cloud | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&nbsp;2/4&nbsp;checkpoints | Left:&nbsp;a&nbsp;real&nbsp;run&nbsp;for&nbsp;each&nbsp;cloud&nbsp;that&nbsp;is linked&nbsp;in&nbsp;the&nbsp;pull&nbsp;request;&nbsp;Oracle&nbsp;Cloud |  | #1424 |
| Describe&nbsp;the&nbsp;whole&nbsp;setup&nbsp;as&nbsp;code | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&nbsp;2/4&nbsp;checkpoints | Left:&nbsp;a&nbsp;run&nbsp;that&nbsp;makes&nbsp;the&nbsp;setup&nbsp;in&nbsp;a&nbsp;real project;&nbsp;a&nbsp;setup&nbsp;for&nbsp;the&nbsp;other&nbsp;clouds |  | #1423 |
| AWS:&nbsp;Lambda@Edge&nbsp;functions&nbsp;beside&nbsp;the&nbsp;CDN | 🟩&#8288;🟩&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;3/6&nbsp;checkpoints | Left:&nbsp;a&nbsp;run&nbsp;on&nbsp;the&nbsp;real&nbsp;service;&nbsp;another bucket&nbsp;as&nbsp;the&nbsp;origin;&nbsp;the&nbsp;deploy&nbsp;file |  | #70 |
| Cloudflare:&nbsp;read&nbsp;and&nbsp;write&nbsp;R2&nbsp;storage | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | Left:&nbsp;a&nbsp;run&nbsp;against&nbsp;Cloudflare |  | #1416 |
| Build&nbsp;and&nbsp;smoke-test&nbsp;the&nbsp;image&nbsp;on&nbsp;x86-64&nbsp;and arm64&nbsp;in&nbsp;CI | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | The&nbsp;image&nbsp;is&nbsp;built&nbsp;and&nbsp;smoke-tested&nbsp;on x86-64&nbsp;(.github/workflows/stack-cloud.yml). Rattle&nbsp;can't&nbsp;compile&nbsp;programs&nbsp;for&nbsp;Linux ARM64&nbsp;yet,&nbsp;so&nbsp;there&nbsp;is&nbsp;no&nbsp;arm64&nbsp;image. |  | #292 |
| Publish&nbsp;signed&nbsp;images&nbsp;to&nbsp;a&nbsp;registry | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | Publishing&nbsp;needs&nbsp;the&nbsp;owner's&nbsp;approval; nothing&nbsp;is&nbsp;pushed&nbsp;today. |  | #285 |
| Azure:&nbsp;a&nbsp;deploy&nbsp;file&nbsp;for&nbsp;Container&nbsp;Apps | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;Azure&nbsp;deploy&nbsp;file&nbsp;yet. |  | #70 |
| Azure:&nbsp;read&nbsp;and&nbsp;write&nbsp;Blob&nbsp;Storage | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;Azure&nbsp;storage&nbsp;client&nbsp;yet. |  | #70 |
| Document&nbsp;and&nbsp;key-value&nbsp;databases&nbsp;of&nbsp;the clouds | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | DynamoDB&nbsp;only&nbsp;(`stack/cloud-db`).&nbsp;Firestore and&nbsp;Cosmos&nbsp;DB&nbsp;are&nbsp;missing. |  | #1429 |
| Data&nbsp;warehouses:&nbsp;load&nbsp;rows&nbsp;and&nbsp;run&nbsp;queries | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;client&nbsp;yet. |  | #1430 |
| Google&nbsp;Cloud:&nbsp;Spanner&nbsp;database | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;client&nbsp;yet. |  | #1432 |
| AWS:&nbsp;Aurora&nbsp;DSQL&nbsp;database | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;client&nbsp;yet,&nbsp;and&nbsp;no&nbsp;signed&nbsp;sign-in&nbsp;tokens for&nbsp;it. |  | #1422 |
| Azure:&nbsp;sign&nbsp;in&nbsp;with&nbsp;Entra&nbsp;ID | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | The&nbsp;settings&nbsp;are&nbsp;in&nbsp;stack/openid;&nbsp;nobody&nbsp;has signed&nbsp;in&nbsp;with&nbsp;a&nbsp;real&nbsp;account&nbsp;yet. |  | #1409 |
| Oracle&nbsp;Cloud:&nbsp;Autonomous&nbsp;Database | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;Oracle&nbsp;Database&nbsp;driver&nbsp;yet. |  | #70 |
| Backblaze:&nbsp;the&nbsp;native&nbsp;B2&nbsp;API,&nbsp;beside&nbsp;the&nbsp;S3 one | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;client&nbsp;yet. |  | #70 |
| GitHub:&nbsp;sign&nbsp;in&nbsp;with&nbsp;GitHub | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | stack/openid&nbsp;does&nbsp;it&nbsp;against&nbsp;a&nbsp;test provider;&nbsp;nobody&nbsp;has&nbsp;signed&nbsp;in&nbsp;with&nbsp;a&nbsp;real account&nbsp;yet. |  | #1411 |
| Sign&nbsp;in&nbsp;with&nbsp;Google&nbsp;on&nbsp;a&nbsp;website | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | The&nbsp;settings&nbsp;are&nbsp;in&nbsp;stack/openid;&nbsp;nobody&nbsp;has signed&nbsp;in&nbsp;with&nbsp;a&nbsp;real&nbsp;account&nbsp;yet. |  | #1409 |
| Sign&nbsp;in&nbsp;with&nbsp;Apple&nbsp;on&nbsp;a&nbsp;website | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | The&nbsp;settings&nbsp;are&nbsp;in&nbsp;stack/openid;&nbsp;nobody&nbsp;has signed&nbsp;in&nbsp;with&nbsp;a&nbsp;real&nbsp;account&nbsp;yet. |  | #1410 |
| Sign&nbsp;in&nbsp;with&nbsp;Facebook | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;client&nbsp;yet. |  | #1411 |
| Sign&nbsp;in&nbsp;with&nbsp;Amazon | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;client&nbsp;yet. |  | #1411 |
| Sign&nbsp;in&nbsp;with&nbsp;X | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;client&nbsp;yet. |  | #1411 |
| Sign&nbsp;in&nbsp;with&nbsp;Discord | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | stack/openid&nbsp;does&nbsp;it&nbsp;against&nbsp;a&nbsp;test provider;&nbsp;nobody&nbsp;has&nbsp;signed&nbsp;in&nbsp;with&nbsp;a&nbsp;real account&nbsp;yet. |  | #1411 |
| Sign&nbsp;in&nbsp;with&nbsp;LinkedIn | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;client&nbsp;yet. |  | #1409 |
| Sign&nbsp;in&nbsp;with&nbsp;GitLab | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | The&nbsp;settings&nbsp;are&nbsp;in&nbsp;stack/openid;&nbsp;nobody&nbsp;has signed&nbsp;in&nbsp;with&nbsp;a&nbsp;real&nbsp;account&nbsp;yet. |  | #1409 |
| Sign&nbsp;in&nbsp;with&nbsp;Steam:&nbsp;website,&nbsp;session tickets,&nbsp;player&nbsp;name | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;client&nbsp;yet. |  | #1412 |
| Sign&nbsp;in&nbsp;from&nbsp;an&nbsp;app&nbsp;through&nbsp;the&nbsp;system's browser | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;client&nbsp;yet. |  | #1413 |
| Sign&nbsp;in&nbsp;with&nbsp;Google&nbsp;from&nbsp;an&nbsp;app | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;client&nbsp;yet. |  | #1413 |
| Sign&nbsp;in&nbsp;with&nbsp;Apple&nbsp;from&nbsp;an&nbsp;app,&nbsp;with&nbsp;the system's&nbsp;own&nbsp;sheet | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;client&nbsp;yet. |  | #1413 |
| Sign&nbsp;in&nbsp;with&nbsp;a&nbsp;passkey&nbsp;(WebAuthn) | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;client&nbsp;yet. |  | #1415 |
| Cloud&nbsp;save:&nbsp;Google&nbsp;Drive&nbsp;app&nbsp;folder&nbsp;and&nbsp;Play Games | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;client&nbsp;yet. |  | #1435 |
| Cloud&nbsp;save:&nbsp;iCloud&nbsp;and&nbsp;Game&nbsp;Center | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;client&nbsp;yet. |  | #1436 |
| Cloud&nbsp;save:&nbsp;OneDrive&nbsp;app&nbsp;folder&nbsp;and&nbsp;Xbox | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;client&nbsp;yet. |  | #1437 |
| Cloud&nbsp;save:&nbsp;Steam&nbsp;Cloud | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;client&nbsp;yet. |  | #1438 |
| Scores&nbsp;and&nbsp;achievements:&nbsp;Google&nbsp;Play&nbsp;Games | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;client&nbsp;yet. |  | #1435 |
| Scores&nbsp;and&nbsp;achievements:&nbsp;Game&nbsp;Center | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;client&nbsp;yet. |  | #1436 |
| Scores&nbsp;and&nbsp;achievements:&nbsp;Xbox | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;client&nbsp;yet. |  | #1437 |
| Scores&nbsp;and&nbsp;achievements:&nbsp;Steam | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;client&nbsp;yet. |  | #1438 |
| Cloudflare:&nbsp;a&nbsp;deploy&nbsp;file&nbsp;for&nbsp;Containers | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;Cloudflare&nbsp;deploy&nbsp;file&nbsp;yet;&nbsp;a&nbsp;container there&nbsp;is&nbsp;started&nbsp;by&nbsp;a&nbsp;Worker. |  | #1420 |
| Cloudflare:&nbsp;serverless&nbsp;functions&nbsp;(Workers) | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | Only&nbsp;the&nbsp;AWS&nbsp;Lambda&nbsp;loop&nbsp;exists (cloud-serverless);&nbsp;a&nbsp;Worker&nbsp;is&nbsp;a&nbsp;Wasm module. |  | #1419 |
| Google&nbsp;Cloud:&nbsp;Service&nbsp;Extensions&nbsp;plugins beside&nbsp;the&nbsp;CDN | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | Nothing&nbsp;builds&nbsp;a&nbsp;Proxy-Wasm&nbsp;plugin&nbsp;yet. |  | #70 |
| Cloudflare:&nbsp;Workers&nbsp;in&nbsp;front&nbsp;of&nbsp;the&nbsp;CDN cache | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | Needs&nbsp;infra-functions-cloudflare&nbsp;first. |  | #1419 |
| Cloudflare:&nbsp;D1,&nbsp;SQLite&nbsp;as&nbsp;a&nbsp;service | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | No&nbsp;client&nbsp;yet. |  | #1420 |
| Cloudflare:&nbsp;Durable&nbsp;Objects,&nbsp;state&nbsp;kept beside&nbsp;the&nbsp;code | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | Needs&nbsp;infra-functions-cloudflare&nbsp;first. |  | #1420 |

<!-- /table -->

**GPU, mga accelerator at Python: bawat feature**

**Tapos**

<!-- table:list-compute-yes -->

| Feature | Status | Proved&nbsp;by,&nbsp;or&nbsp;what&nbsp;is&nbsp;missing | Done&nbsp;on | Issue |
|---|---|---|---|---|
| NVIDIA:&nbsp;call&nbsp;cuBLAS | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | cublas\_multiplies\_packed\_rectangular\_matrices | 2026-&#8288;12-&#8288;29 | #297 |
| Use&nbsp;several&nbsp;devices&nbsp;at&nbsp;once | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | devices\_get\_balanced\_parts\_in\_order | 2026-&#8288;12-&#8288;27 | #1440 |
| A&nbsp;formal&nbsp;model&nbsp;of&nbsp;SPIR-V,&nbsp;for&nbsp;proofs&nbsp;about kernels | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | test\_vector\_vulkan | 2026-&#8288;12-&#8288;25 | #1441 |
| A&nbsp;failed&nbsp;launch&nbsp;or&nbsp;copy&nbsp;comes&nbsp;back&nbsp;as&nbsp;a Rattle&nbsp;error | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | launch\_and\_copy\_errors\_keep\_the\_driver\_call\_and\_code | 2026-&#8288;12-&#8288;29 | #1443 |
| 32-bit&nbsp;float&nbsp;maths&nbsp;in&nbsp;kernels | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | compare | 2026-&#8288;12-&#8288;25 | #1445 |
| 16-bit&nbsp;float&nbsp;maths&nbsp;in&nbsp;kernels&nbsp;(FP16&nbsp;and BF16) | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | native\_arithmetic | 2026-&#8288;12-&#8288;25 | #1445 |
| 8-bit&nbsp;integer&nbsp;maths&nbsp;in&nbsp;kernels | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | compare | 2026-&#8288;12-&#8288;25 | #1445 |
| Use&nbsp;the&nbsp;chips&nbsp;of&nbsp;several&nbsp;machines&nbsp;together | 🟩&#8288;🟩&nbsp;2/2&nbsp;checkpoints | remote\_parts\_return\_to\_their\_own\_places | 2026-&#8288;12-&#8288;27 | #1440 |

<!-- /table -->

**Ginagawa**

<!-- table:list-compute-dev -->

| Feature | Status | Proved&nbsp;by,&nbsp;or&nbsp;what&nbsp;is&nbsp;missing | Done&nbsp;on | Issue |
|---|---|---|---|---|
| Run&nbsp;kernels&nbsp;on&nbsp;NVIDIA&nbsp;GPUs&nbsp;(CUDA-compatible PTX,&nbsp;not&nbsp;a&nbsp;CUDA&nbsp;clone) | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | Left:&nbsp;a&nbsp;run&nbsp;on&nbsp;Linux;&nbsp;PTX&nbsp;made&nbsp;from&nbsp;Rattle code |  | #297 |
| Write&nbsp;Python&nbsp;extension&nbsp;modules&nbsp;and&nbsp;ship wheels | 🟩&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;1/4&nbsp;checkpoints | Left:&nbsp;C&nbsp;layout&nbsp;for&nbsp;structs;&nbsp;an&nbsp;extension module;&nbsp;a&nbsp;wheel |  | #302 |
| PyTorch&nbsp;operators&nbsp;written&nbsp;in&nbsp;Rattle (torch.library) | 🟩&#8288;🟩&#8288;🟨&nbsp;2/3&nbsp;checkpoints | Left:&nbsp;the&nbsp;test&nbsp;run&nbsp;against&nbsp;the&nbsp;joined library |  | #303 |
| NVIDIA:&nbsp;load&nbsp;a&nbsp;kernel,&nbsp;copy&nbsp;memory&nbsp;and launch&nbsp;it | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | Left:&nbsp;a&nbsp;run&nbsp;on&nbsp;Linux;&nbsp;the&nbsp;same&nbsp;from&nbsp;a&nbsp;Rattle program |  | #297 |
| A&nbsp;formal&nbsp;model&nbsp;of&nbsp;PTX,&nbsp;for&nbsp;proofs&nbsp;about kernels | 🟩&#8288;🟩&#8288;🟩&#8288;🟨&#8288;🟨&nbsp;3/5&nbsp;checkpoints | Left:&nbsp;the&nbsp;rest&nbsp;of&nbsp;PTX;&nbsp;the&nbsp;weaker&nbsp;order&nbsp;of memory |  | #22 |
| Hand-tuned&nbsp;kernels&nbsp;in&nbsp;each&nbsp;chip&nbsp;maker's&nbsp;own kernel&nbsp;language | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | Left:&nbsp;NVIDIA&nbsp;-&nbsp;the&nbsp;same&nbsp;from&nbsp;Rattle&nbsp;code; Other&nbsp;chips&nbsp;-&nbsp;the&nbsp;same&nbsp;for&nbsp;the&nbsp;other&nbsp;makers |  | #1442 |
| Copy&nbsp;data&nbsp;to&nbsp;a&nbsp;chip&nbsp;and&nbsp;back | 🟩&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;1/4&nbsp;checkpoints | Left:&nbsp;NVIDIA&nbsp;-&nbsp;a&nbsp;run&nbsp;on&nbsp;Linux;&nbsp;NVIDIA&nbsp;-&nbsp;the same&nbsp;from&nbsp;a&nbsp;Rattle&nbsp;program;&nbsp;Other&nbsp;chips&nbsp;- the&nbsp;same&nbsp;for&nbsp;the&nbsp;other&nbsp;makers |  | #22 |
| Pinned&nbsp;host&nbsp;memory,&nbsp;for&nbsp;faster&nbsp;copies&nbsp;to&nbsp;a GPU | 🟩&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;1/4&nbsp;checkpoints | Left:&nbsp;NVIDIA&nbsp;-&nbsp;a&nbsp;run&nbsp;on&nbsp;Linux;&nbsp;NVIDIA&nbsp;-&nbsp;the same&nbsp;from&nbsp;a&nbsp;Rattle&nbsp;program;&nbsp;Other&nbsp;chips&nbsp;- the&nbsp;same&nbsp;for&nbsp;the&nbsp;other&nbsp;makers |  | #22 |
| Start&nbsp;work&nbsp;on&nbsp;a&nbsp;chip&nbsp;and&nbsp;go&nbsp;on&nbsp;without waiting&nbsp;for&nbsp;it | 🟩&#8288;🟩&#8288;🟩&#8288;🟨&nbsp;3/4&nbsp;checkpoints | Left:&nbsp;Other&nbsp;chips&nbsp;-&nbsp;the&nbsp;same&nbsp;for&nbsp;the&nbsp;other makers |  | #1443 |
| Wait&nbsp;for&nbsp;work&nbsp;on&nbsp;a&nbsp;chip&nbsp;to&nbsp;finish,&nbsp;and&nbsp;time it | 🟩&#8288;🟩&#8288;🟩&#8288;🟨&nbsp;3/4&nbsp;checkpoints | Left:&nbsp;Other&nbsp;chips&nbsp;-&nbsp;the&nbsp;same&nbsp;for&nbsp;the&nbsp;other makers |  | #1443 |
| Memory&nbsp;and&nbsp;barriers&nbsp;shared&nbsp;by&nbsp;a&nbsp;group&nbsp;of&nbsp;GPU threads | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | Left:&nbsp;NVIDIA&nbsp;-&nbsp;the&nbsp;same&nbsp;from&nbsp;Rattle&nbsp;code; Other&nbsp;chips&nbsp;-&nbsp;the&nbsp;same&nbsp;for&nbsp;the&nbsp;other&nbsp;makers |  | #1444 |
| Atomic&nbsp;operations&nbsp;inside&nbsp;a&nbsp;kernel | 🟩&#8288;🟨&#8288;🟨&#8288;🟨&nbsp;1/4&nbsp;checkpoints | Left:&nbsp;NVIDIA&nbsp;-&nbsp;the&nbsp;other&nbsp;operations;&nbsp;NVIDIA -&nbsp;the&nbsp;same&nbsp;from&nbsp;Rattle&nbsp;code;&nbsp;Other&nbsp;chips&nbsp;- the&nbsp;same&nbsp;for&nbsp;the&nbsp;other&nbsp;makers |  | #1444 |
| Use&nbsp;the&nbsp;matrix&nbsp;units&nbsp;of&nbsp;a&nbsp;chip | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | Left:&nbsp;NVIDIA&nbsp;-&nbsp;the&nbsp;same&nbsp;from&nbsp;Rattle&nbsp;code; Other&nbsp;chips&nbsp;-&nbsp;the&nbsp;same&nbsp;for&nbsp;the&nbsp;other&nbsp;makers |  | #1446 |
| Call&nbsp;the&nbsp;chip&nbsp;makers'&nbsp;neural&nbsp;network libraries | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | Left:&nbsp;NVIDIA&nbsp;-&nbsp;the&nbsp;same&nbsp;from&nbsp;Rattle&nbsp;code; Other&nbsp;chips&nbsp;-&nbsp;the&nbsp;same&nbsp;for&nbsp;the&nbsp;other&nbsp;makers |  | #1446 |
| Reductions:&nbsp;one&nbsp;result&nbsp;from&nbsp;a&nbsp;whole&nbsp;array | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | Left:&nbsp;NVIDIA&nbsp;-&nbsp;the&nbsp;same&nbsp;from&nbsp;Rattle&nbsp;code; Other&nbsp;chips&nbsp;-&nbsp;the&nbsp;same&nbsp;for&nbsp;the&nbsp;other&nbsp;makers |  | #1447 |
| Rattle&nbsp;kernels&nbsp;show&nbsp;up&nbsp;in&nbsp;the&nbsp;chip&nbsp;maker's profiler | 🟩&#8288;🟨&nbsp;1/2&nbsp;checkpoints | Left:&nbsp;Other&nbsp;chips&nbsp;-&nbsp;check&nbsp;names&nbsp;in&nbsp;their profilers |  | #1448 |
| Step&nbsp;through&nbsp;a&nbsp;Rattle&nbsp;kernel&nbsp;in&nbsp;the&nbsp;chip maker's&nbsp;debugger | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | Left:&nbsp;NVIDIA&nbsp;-&nbsp;step&nbsp;through&nbsp;individual Rattle&nbsp;statements;&nbsp;Other&nbsp;chips&nbsp;-&nbsp;check&nbsp;their debuggers |  | #1448 |
| Test&nbsp;a&nbsp;kernel&nbsp;on&nbsp;a&nbsp;computer&nbsp;without&nbsp;the&nbsp;chip | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | Left:&nbsp;NVIDIA&nbsp;-&nbsp;the&nbsp;rest&nbsp;of&nbsp;PTX;&nbsp;Other&nbsp;chips -&nbsp;the&nbsp;same&nbsp;for&nbsp;the&nbsp;other&nbsp;makers |  | #1449 |
| A&nbsp;kernel&nbsp;is&nbsp;checked&nbsp;to&nbsp;have&nbsp;no&nbsp;data&nbsp;races | 🟩&#8288;🟨&#8288;🟨&nbsp;1/3&nbsp;checkpoints | Left:&nbsp;NVIDIA&nbsp;-&nbsp;kernels&nbsp;written&nbsp;in&nbsp;Rattle; Other&nbsp;chips&nbsp;-&nbsp;the&nbsp;same&nbsp;for&nbsp;the&nbsp;other&nbsp;makers |  | #1449 |
| Run&nbsp;kernels&nbsp;on&nbsp;AMD&nbsp;GPUs&nbsp;(ROCm&nbsp;/&nbsp;HIP) | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;finished |  | #298 |
| Run&nbsp;kernels&nbsp;through&nbsp;Vulkan&nbsp;or&nbsp;OpenCL (SPIR-V) | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;finished |  | #299 |
| Run&nbsp;kernels&nbsp;on&nbsp;Apple&nbsp;GPUs&nbsp;(Metal) | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;finished |  | #300 |
| Run&nbsp;on&nbsp;Google&nbsp;TPU&nbsp;and&nbsp;AWS&nbsp;Trainium&nbsp;/ Inferentia&nbsp;through&nbsp;StableHLO | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;finished |  | #24 |
| Portable&nbsp;SIMD&nbsp;on&nbsp;the&nbsp;CPU | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | core::arch&nbsp;is&nbsp;missing&nbsp;(lang-inline-asm). |  | #301 |
| AMD:&nbsp;load&nbsp;a&nbsp;kernel,&nbsp;copy&nbsp;memory&nbsp;and&nbsp;launch it | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;built&nbsp;yet. |  | #298 |
| Vulkan&nbsp;and&nbsp;OpenCL:&nbsp;load&nbsp;a&nbsp;kernel,&nbsp;copy memory&nbsp;and&nbsp;launch&nbsp;it | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;built&nbsp;yet. |  | #299 |
| Apple&nbsp;Metal:&nbsp;load&nbsp;a&nbsp;kernel,&nbsp;copy&nbsp;memory&nbsp;and launch&nbsp;it | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;built&nbsp;yet. |  | #300 |
| TPU&nbsp;and&nbsp;Trainium:&nbsp;hand&nbsp;a&nbsp;program&nbsp;to&nbsp;the runtime&nbsp;and&nbsp;run&nbsp;it | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;built&nbsp;yet. |  | #24 |
| AMD:&nbsp;call&nbsp;rocBLAS | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;built&nbsp;yet. |  | #298 |
| Apple:&nbsp;call&nbsp;Metal&nbsp;Performance&nbsp;Shaders | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;built&nbsp;yet. |  | #300 |
| Share&nbsp;arrays&nbsp;with&nbsp;Python&nbsp;without&nbsp;copying (NumPy,&nbsp;DLPack) | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;built&nbsp;yet. |  | #26 |
| Use&nbsp;several&nbsp;TPU&nbsp;or&nbsp;Trainium&nbsp;chips&nbsp;at&nbsp;once | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;built&nbsp;yet. |  | #24 |
| Test&nbsp;on&nbsp;real&nbsp;GPUs&nbsp;in&nbsp;CI | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | CI&nbsp;has&nbsp;no&nbsp;GPU&nbsp;runner;&nbsp;the&nbsp;hardware&nbsp;test&nbsp;of rattle/examples/ptx-host&nbsp;is&nbsp;run&nbsp;by&nbsp;hand. |  | #22 |
| Test&nbsp;on&nbsp;real&nbsp;TPU&nbsp;and&nbsp;Trainium&nbsp;in&nbsp;CI | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | CI&nbsp;has&nbsp;no&nbsp;such&nbsp;runner. |  | #24 |
| A&nbsp;formal&nbsp;model&nbsp;of&nbsp;StableHLO,&nbsp;for&nbsp;proofs about&nbsp;programs | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;built&nbsp;yet. |  | #24 |
| Intel:&nbsp;load&nbsp;a&nbsp;kernel,&nbsp;copy&nbsp;memory&nbsp;and&nbsp;launch it | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;built&nbsp;yet. |  | #1439 |
| Write&nbsp;a&nbsp;kernel&nbsp;once&nbsp;and&nbsp;compile&nbsp;it&nbsp;for&nbsp;every GPU | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;built&nbsp;yet. |  | #1442 |
| Memory&nbsp;shared&nbsp;by&nbsp;the&nbsp;processor&nbsp;and&nbsp;the&nbsp;GPU, with&nbsp;no&nbsp;copy | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;built&nbsp;yet. |  | #300 |
| Intel:&nbsp;call&nbsp;oneMKL | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;built&nbsp;yet. |  | #1439 |
| Read&nbsp;a&nbsp;model&nbsp;as&nbsp;StableHLO,&nbsp;check&nbsp;facts&nbsp;about it&nbsp;and&nbsp;run&nbsp;it | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;built&nbsp;yet. |  | #24 |
| A&nbsp;ready-made&nbsp;package&nbsp;for&nbsp;GPUs&nbsp;and accelerators | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | Planned&nbsp;as&nbsp;stack/gpu;&nbsp;see rfcs/0993-ptx-backend.md. |  | #22 |
| Test&nbsp;on&nbsp;real&nbsp;RISC-V&nbsp;hardware&nbsp;in&nbsp;CI | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | CI&nbsp;has&nbsp;no&nbsp;such&nbsp;runner. |  | #14 |
| A&nbsp;proof&nbsp;that&nbsp;a&nbsp;kernel&nbsp;or&nbsp;operator&nbsp;gives&nbsp;the right&nbsp;result | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;built&nbsp;yet. |  | #1449 |
| A&nbsp;formal&nbsp;model&nbsp;of&nbsp;RISC-V,&nbsp;for&nbsp;proofs&nbsp;about its&nbsp;machine&nbsp;code | 🟨&#8288;🟨&nbsp;0/2&nbsp;checkpoints | Not&nbsp;finished. |  | #14 |

<!-- /table -->

<!-- support:end -->

## Saan makatutulong

| Larangan | Halimbawa | Kailangan i-build ang Rattle? |
|---|---|---|
| Dokumentasyon | Mga typo, malabong hakbang, dagdag na halimbawa sa gabay | Hindi |
| Mga AnTT tool | `antt-lsp`, formatter, mga error message | Hindi, binubuo ang AnTT gamit ang Cargo |
| Mac | Nabubuo at naka-cache ang AnTT sa Apple silicon: [paano](../../antt/docs/building-on-macos.md) | Hindi |
| Mga patunay at halimbawa | Mga bagong beripikadong program sa mga [halimbawa](../../rattle/examples) | Oo |
| Compiler at library | Mga diagnostic, library function na may kontrata | Oo |
| Pananaliksik | Ang mga [bukas na tanong](../../README.md#open-questions) sa ibaba | Magbukas muna ng issue |

Sa Mac, magsimula sa [AnTT](../../antt/docs/building-on-macos.md): nabubuo ito sa loob ng mga sampung minuto. Ang buong Rattle compiler ay binubuo sa x86-64 Linux at tumatagal ng ilang oras; nakatutulong sa Mac ang x86-64 Linux virtual machine. Ang mga target ay Linux, macOS, Windows, iOS, Android, web, ARM64, RISC-V at GPU. May tracking issue ang bawat isa sa [roadmap](../../ROADMAP.yaml).

## Paano kami gumagawa

- Malugod ang bawat ambag, sino man o ano man ang sumulat. Sabihin kung may LLM na tumulong. Itinatanong iyon ng PR template.
- Ikaw ang may pananagutan sa iyong PR. Maging handang ipaliwanag ito.
- Sinusuri ng AnTT ang mga patunay, kaya balido ang patunay na pumapasa paano man ito isinulat.
- Ang mga pagbabago sa [pinagkakatiwalaang base](../../CONTRIBUTING.yaml) ay maingat na sinusuri ng tao, dahil ang isang pagkakamali roon ay maaaring magpapasa ng maling patunay.
- Maging mabait. Marami rito ang bago sa formal verification. Sinasabi ng aming [mga tuntunin ng komunidad](../../.github/CODE_OF_CONDUCT.md) ang gusto naming makita, ang dapat iwasan, at kung paano kami sasabihan kapag may mali.

---

*Ang natitira sa README na ito ay mula sa orihinal na proyekto, at inilalarawan ang Rattle gaya ng paglabas nito ng Anthropic.*

> [!WARNING]
> Hindi pa na-audit ang seguridad ng Rattle, kaya hindi ito dapat gamitin para mag-deploy o magberipika ng hindi pinagkakatiwalaan o malisyosong code.

Ang Rattle ay wikang gaya ng Rust na may dependent types, na may mga sumusunod na layunin:

- **Kawastuhan**: Pinahihintulutan ng Rattle ang end-to-end na beripikasyon ng mga pangkalahatang program hanggang sa mga byte ng executable sa target na processor. Sakop nito ang memory safety bilang default, ngunit umaabot hanggang sa mga patunay ng functional correctness ng malalaking system at malinaw na nagsasaad ng mga palagay tungkol sa kapaligiran.
- **Mabilis na pag-compile**: Target ng Rattle ang debug build na 10 beses na mas mabilis kaysa Rust at mabilis na incremental build, wala pang 100ms mula edit hanggang binary sa incremental mode.
- **Mabilis na binary**: Kasing-ekspresibo ng Rust ang Rattle at bagay sa low-level systems programming, mula sa mga OS kernel at driver hanggang sa mga language runtime at distributed system. Mayroon itong ganap na beripikado at sariling na-compile na O3 backend na kayang sumabay sa LLVM O3.

Binubuo namin ang Rattle para mapaunlad ang mga pangkalahatang program na mataas ang performance, may matibay na garantiya ng kawastuhan at medyo maliit na pinagkakatiwalaang base. Dapat lumaki ang disenyo nito kasabay ng malalaking codebase at ng talino ng mga modelo, kung saan tumutulong ang mas matatalinong modelo na gawing mekanikal ang mga patunay ng lalong masalimuot na implementasyon. Naniniwala kami na ang formal verification ng program ay mahalagang teknolohiya para sa tama at ligtas na software habang mga LLM ang sumusulat ng karamihan ng code.

Ang repository na ito ay may ilang pangunahing artifact:

| Direktoryo | Nilalaman |
|---|---|
| [`rattle/`](../../rattle/README.md) | Ang wikang Rattle: compiler, program logic, standard library at mga halimbawa |
| [`antt/`](../../antt/README.md) | AnTT, ang dependent type theory at proof assistant kung saan isinusulat ang mga kontrata at patunay |
| [`x86-model/`](../../x86-model/README.md) | Formal na modelo ng x86 processor at Linux process sa Lean at AnTT |

## Pangkalahatang-tanaw

Ang mga function ng Rattle ay may anotasyong kontratang `requires` at `ensures` na nakasaad sa AnTT. Halimbawa, ang access na ito sa [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) ay walang bounds check, dahil pinatutunayan ng bawat tumatawag na nasa saklaw ang index.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

May ganap na tinukoy na formal semantics ang Rattle sa ibabaw ng MIR nito, ang intermediate representation ng compiler, at ang mga kontrata ng function ay itinataas bilang mga proof obligation sa MIR nito. Pagkatapos ay ibinababa ng compiler ang MIR sa x86 Linux executable sa pamamagitan ng beripikadong backend, na bawat isa ay dapat magpatunay na napananatili nito ang semantics ng pinagmulang program. Dahil wala pang tinukoy na semantics ang surface language, pinagkakatiwalaan ang pagsasalin ng Rattle source code sa MIR. 

Ang compiler mismo ay [direktang na-bootstrap mula sa AnTT](../../rattle/README.md#bootstrapping). Tingnan pa sa [threat model](../../rattle/docs/THREAT_MODEL.md).

## Mga demo

### Rattle

- [Isang beripikadong compiler](../../rattle/examples/exprc/README.md) mula sa maliit na expression language patungong x86 executable. Isang interpreter lang ang specification nito, at isang linya ang theorem: kapag ni-load at pinatakbo ng Linux ang mga inilabas na byte, ini-print nito ang ibinabalik ng interpreter.
- [Isang beripikadong zlib](../../rattle/examples/zlib/README.md) na nagde-decompress ng buong file nang mga 1.5 beses na mas mabilis kaysa libdeflate, ang pinakamabilis na hindi beripikadong library sa aming paunang sukat. Tatlong implementasyon ang tumutugon sa iisang 500-linyang spec, at napatunayan din ang inline AVX-512 assembly.
- [Isang beripikadong ray tracer](../../rattle/examples/ray_tracer/README.md), napatunayan mula sa physics sa mga tunay na numero hanggang sa floating point, SIMD at mga thread. Napatunayang nagko-converge ang spec nito sa rendering equation, at kayang sumabay ng implementasyon sa mga pang-industriyang ray tracer sa milyon-milyong hugis (paunang resulta).

### AnTT

- [Halos buong Mathlib ng Lean](../../antt/mathlib/README.md) bilang AnTT library: mahigit 230,000 theorem, isinalin at sinuri.
- [Isang umiiral na Lean proof ng generalized Riemann hypothesis](../../antt/mathlib/README.md), batay sa patunay nina Levent Alpöge at Claude, ay inilipat sa 1.4 GB ng AnTT proof term at sinuri. Ang parehong checker na nagbeberipika ng iyong mga Rattle program ay umaabot hanggang sa research mathematics. Tandaan na hindi pa dumaan sa peer review ang patunay.

### Isang formal na modelo ng x86 processor

- [Nagbu-boot ang Linux sa modelo](../../x86-model/x86-examples/README.md), mula reset hanggang shell sa apat na processor. Kaya rin nitong mag-boot ng ikalawang Linux sa isang virtual machine. Naipatutupad ang modelo (sa Lean) at sapat na kumpleto para sa tunay na kernel.
- [Tumatakbo ang buong mga user application](../../x86-model/x86-examples/README.md) gaya ng GCC, Python, Java na may JIT, nginx at Doom. Pati Lean ay tumatakbo sa modelo, sinusuri ang mga patunay tungkol sa modelo habang tumatakbo mismo rito.
- Ipinapakita ng [isang beripikadong compiler ng maliit na expression language sa Lean](../../x86-model/x86-demo/README.md), kasama ng bersyong Rattle, kung paano magpatunay ng mga program laban sa modelo.

## Pagsisimula

- Kung gusto mong sumulat ng mga Rattle program, [i-build ang compiler](../../rattle/README.md#building-from-source) at basahin ang [gabay](../../rattle/docs/GUIDE.md).
- Kung gusto mong matutuhan ang AnTT, basahin ang [tutorial](../../antt/docs/primer.md).
- Para gumamit ng AI model, ibigay mo rito ang mga [skill](../../skills). Nasa Agent Skills format ang mga ito, kaya maaari mong kopyahin sa skills folder ng iyong tool.
- Para magpatakbo ng binary sa x86 processor model, sundin ang [gabay sa pag-build](../../x86-model/README.md#building) at tingnan ang [mga halimbawang application](../../x86-model/x86-examples/README.md).

## Mga konsiderasyon sa seguridad

Nakalista sa [threat model](../../rattle/docs/THREAT_MODEL.md) ang pinagkakatiwalaang base at mga kilalang butas. Ipinaliliwanag ng [AnTT README](../../antt/README.md#trusted-base) ang pinagkakatiwalaang base ng checker.

- May mga kilalang butas ang AnTT at Rattle, at maaaring may iba pa. Huwag gamitin ang alinman sa production.
- Nakasalalay ang Rattle bootstrap toolchain sa AnTT, na hindi beripikado at gumagamit mismo ng Rust toolchain. Hindi mahigpit na lumilipat sa `rattle` executable ang mga theorem tungkol sa Rattle compiler, dahil statically nitong nili-link ang AnTT at musl.
- Humihinto ang aming mga patunay sa isang modelo ng x86 at Linux, na ang pagtutugma sa tunay ay sinubok, hindi pinatunayan. May mga palagay ang modelo tungkol sa kapaligiran, at walang sumusuri sa mga ito habang tumatakbo. Halimbawa, ipinapalagay nitong walang bug ang processor at kernel, walang nakakabit na debugger, at walang sumusulat (ni ang program mismo) sa memory nito sa pamamagitan ng `/proc`. Tingnan ang [buod ng threat model](../../rattle/docs/THREAT_MODEL.md#the-machine) at ang buong listahan ng mga palagay para sa [Linux](../../x86-model/x86-user/docs/CLAIM.md) at sa [processor](../../x86-model/x86/docs/CLAIM.md).
- Hindi nagpoprotekta ang pagsusuri laban sa mapanirang build file o pekeng cache. Huwag ibahagi ang AnTT o Bazel cache sa mga tao o gawaing hindi mo pinagkakatiwalaan.
- Walang ginagarantiya ang Rattle para sa mga program na binuo nang walang patunay.
- Ang mga script sa mga folder na `tools` at `tests` ay para lang sa pinagkakatiwalaang input.

## Mga bukas na tanong

- **Mga effect**: Masasabi ng mga kontrata ang mga system call na ginagawa ng function at kung maaari itong mag-panic o hindi matapos, pero may kanya-kanyang mekanismo ang bawat claim. Mapag-iisa ba ang mga ito ng isang effect system sa wika?
- **Pagkabasa ng kontrata**: Paano gagawing mababasa ng taong hindi marunong ng AnTT ang mga kontrata? At paano magdidisenyo ng “pit of success” para sa paggamit ng formal method?
- **Pagpapatunay na walang crash mula sa stack at heap overflow**: Minomodelo ng semantics ng Rattle ang overflow, pero hindi pa ito maalis. Ano ang dapat na itsura ng mga limitasyon sa resource sa mga kontrata at pababa sa optimizing backend?
- **Pagpapatunay ng liveness at constant time**: Napatutunayan namin ang termination, pero hindi ang liveness o mga katangiang panseguridad tungkol sa timing at side channel.
- **Pagpapatunay ng FFI**: Ang mga tawag sa C ay gumagamit ng mga kontratang idineklara bilang axiom, at walang theorem na sumasaklaw sa nabuong executable. Madali bang mapagsasama ang mga theorem sa iba't ibang wika?
- **Rattle para sa kernel development**: Angkop ang Rattle sa high assurance kernel, pero kailangan nito ng freestanding target, modelo ng hardware, at mga assembly stub na hindi sumusunod sa calling convention.
- **Mas maraming target**: Paano magpapatunay ng mga library crates para sa ilang arkitektura at operating system? Sa ngayon, x86-64 Linux na walang glibc lang ang sinusuportahan namin.
- **Pagpapalawak ng beripikasyon**: Sa ngayon, isang Linux user process ang bineberipika ng Rattle. Paano ito palalawakin sa mga theorem tungkol sa malalaking distributed system?
- **Paunti-unting paggamit**: Paano gagawing madali ang paunti-unting pagpasok ng Rattle sa umiiral na Rust crates graph, at mula rin sa ibang ecosystem gaya ng JavaScript, JVM at .NET?
- **Toolchain at pamamahala ng package**: Sa ngayon, ipinapalagay ng Rattle ang setup na parang monorepo na pinatatakbo ng Bazel at walang package registry.

## Mga pagkilala

Ang Rattle ay nakatayo sa ilang dekada ng gawa ng komunidad ng programming language. Lubos kaming may utang na loob sa:

- **Rust**: sumusunod sa Rust ang syntax, type system, MIR at standard library ng Rattle, at sumusunod sa Polonius ang aming borrow checker. Humahango ang aming disenyo ng pinning sa mga artikulo ni withoutboats, lalo na ang Pinned Places (withoutboats, 2024).
- **RustBelt at mga sumunod**: nakabatay ang aming program logic sa Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) at ang karugtong nito (Gäher et al., OOPSLA 2026), at Nola (Matsushita et al., PLDI 2025).
- **Semantics**: humahango ang MIR semantics sa MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) at VIP (Lepigre et al., POPL 2022).
- **Termination at kalayaan sa deadlock**: sinusunod namin ang Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) at Ghost Signals (Reinhard et al., CAV 2021).
- **Beripikadong compilation**: sumusunod ang aming mga backend proof sa mga papel ng CompCert (Leroy, CACM 2009) at Concurrent CompCert (Cuellar et al., Princeton TR 2020), at sa Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Compiler at runtime**: kinuha namin ang paraan ng generics mula sa Swift, maraming optimization mula sa LLVM, ang data-oriented na disenyo ng compiler mula sa Zig, at ang disenyo ng allocator mula sa Mimalloc (Leijen et al., APLAS 2019).
- **Type theory**: ipinatutupad ng AnTT ang Cartesian cubical type theory (Angiuli et al., MSCS 2021) na may higher inductive types (Cavallo et al., POPL 2019). Humahango ito sa cooltt, redtt, Agda, at cctt at smalltt ni András Kovács, at sumusunod ang library nito sa Lean at Mathlib.
- **Pagmomodelo ng processor at memory**: ipinatutupad namin ang karaniwang nondeterministic operational semantics na naglalarawan sa x86 processor. Ang instruction semantics ay hinango mula sa mga manual ng Intel at AMD at binuo mula sa naobserbahang datos ng eksperimento, katulad ng Stratified Synthesis (Heule et al., PLDI 2016). Ipinatutupad namin ang x86-TSO memory model (Sewell et al., CACM 2010).

Ang buong listahan ay nasa [kaugnay na gawa ng Rattle](../../rattle/RELATED_WORK.md), sa [mga sanggunian ng AnTT](../../antt/docs/sources.md) at sa mga [notice](../../NOTICE).

## Salamat

Salamat sa [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) at [Latchkey](https://latchkey.dev) sa pagsuporta sa Open Rattle.

## Lisensya

Copyright 2026 Anthropic PBC

Ang code ay lisensyado sa ilalim ng [Apache 2.0 license](../../LICENSE), maliban kung iba ang sinasabi ng `NOTICE` o ng license file ng isang direktoryo. Ibinibigay ng [`NOTICE`](../../NOTICE) ang mga notice para sa gawa ng iba.
