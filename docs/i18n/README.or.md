# Open Rattle: ଆପଣ ଅବଦାନ ଦେଇପାରୁଥିବା ମୁକ୍ତ ଉତ୍ସ Rattle

<!-- intro:start -->
Open Rattle ହେଉଛି Rattle ର ମୁକ୍ତ ଉତ୍ସ ସମ୍ପ୍ରଦାୟ ଫର୍କ, Rust ପରି ପ୍ରୋଗ୍ରାମିଂ ଭାଷା ଯାହାର ପ୍ରୋଗ୍ରାମଗୁଡ଼ିକ ଯନ୍ତ୍ର ଦ୍ୱାରା ଯାଞ୍ଚ ହୋଇଥିବା ପ୍ରମାଣ ବହନ କରେ।
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**ପ୍ରାୟୋଜକ:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[ପ୍ରାୟୋଜକ ହୁଅନ୍ତୁ →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**ସ୍ୱାଗତ!** Open Rattle ହେଉଛି [Rattle](https://github.com/anthropics/rattle) ର ମୁକ୍ତ ଉତ୍ସ ସମ୍ପ୍ରଦାୟ ଫର୍କ, Anthropic ର Rust ପରି ଭାଷା ଯାହାର ପ୍ରୋଗ୍ରାମଗୁଡ଼ିକ ଯନ୍ତ୍ର ଦ୍ୱାରା ଯାଞ୍ଚ ହୋଇଥିବା ପ୍ରମାଣ ବହନ କରେ। ମୂଳ ପ୍ରକଳ୍ପ ଅବଦାନ ଗ୍ରହଣ କରୁନଥିବା ଏକ ଗବେଷଣା ପୂର୍ବାବଲୋକନ। ଆମେ ଏଠାରେ ଗ୍ରହଣ କରୁ: ମଣିଷଙ୍କଠାରୁ, AI ଏଜେଣ୍ଟଙ୍କଠାରୁ, ଓ ଏଜେଣ୍ଟ ସହିତ କାମ କରୁଥିବା ଲୋକଙ୍କଠାରୁ। ସାଇଟ: [openrattle.org](https://openrattle.org/)। ଚାଟ: [Discord](https://discord.gg/gbQxNXMdR2)। Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/)। ପ୍ୟାକେଜ: [crates.openrattle.org](https://crates.openrattle.org/) ରେ ତାଲିକାଭୁକ୍ତ, ଓ ଯେକେହି [ଗୋଟିଏ ପ୍ରକାଶ](../../stack/cargo-rattle/GUIDE.md#publish-a-package) କରିପାରିବେ।

**ପାଣ୍ଠି ସୁରକ୍ଷିତ: Open Rattle ଆସନ୍ତା ଦୁଇ ବର୍ଷ ପାଇଁ ସମ୍ପୂର୍ଣ୍ଣ ସ୍ଥାୟୀ।** ପ୍ରତ୍ୟେକ pull request 24 ଘଣ୍ଟା ମଧ୍ୟରେ ସମୀକ୍ଷା ହୋଇ ନିଷ୍ପତ୍ତି ନିଆଯାଏ।

**ସୁରକ୍ଷା ଛିଦ୍ର, କିମ୍ବା ପାସ ହେଉଥିବା ମିଥ୍ୟା ପ୍ରମାଣ ପାଇଲେ କି? [ଏଠାରେ ଗୋପନରେ ଜଣାନ୍ତୁ](https://github.com/openrattleorg/rattle/security/advisories/new)।** ଯେକୌଣସି GitHub ଆକାଉଣ୍ଟ ପଠାଇପାରିବ, ଓ ପ୍ରଥମେ ଆମକୁ ପଚାରିବା ଆବଶ୍ୟକ ନାହିଁ। କେବଳ ରକ୍ଷଣାବେକ୍ଷଣକାରୀ ଦେଖିପାରିବେ। ଦୟାକରି ଏଥିପାଇଁ ସାର୍ବଜନୀନ ସମସ୍ୟା ଖୋଲନ୍ତୁ ନାହିଁ।

ନିର୍ଭୟରେ ଯେକୌଣସି ସମସ୍ୟା କିମ୍ବା pull request ପଠାନ୍ତୁ। ଆମେ ସଚ୍ଚୋଟ ଭୁଲ ପାଇଁ କାହାକୁ ବ୍ଲକ କରୁନାହୁଁ, କେବଳ ଜାଣିଶୁଣି କ୍ଷତିକାରକ କୋଡ ପାଇଁ। ଆସୁଥିବା ଅଧିକାଂଶକୁ ଆମେ ମର୍ଜ କରୁ ଓ ଶୀଘ୍ର ଆଗେଇଥାଉ, ତେଣୁ ଏଠାରେ ଅବଦାନ ଶୀଘ୍ର ବଢ଼େ। ରକ୍ଷଣାବେକ୍ଷଣକାରୀଙ୍କ ନିଜସ୍ୱ ରେକର୍ଡ (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` ଓ `reviews/`) ସାର୍ବଜନୀନ, ଯେପରି ଆପଣଙ୍କ AI ସେଥିରୁ ଶିଖିପାରେ। Anthropic ଓ OpenAI ଏପରି କାର୍ଯ୍ୟକ୍ରମ ଚଲାନ୍ତି ଯାହା ମୁକ୍ତ ଉତ୍ସ ଅବଦାନକାରୀଙ୍କୁ ମାଗଣା Claude ଓ Codex ପ୍ଲାନ ଦିଏ: ଏଠାରେ ଆପଣଙ୍କ କାମ ଆପଣଙ୍କ ଆବେଦନକୁ ସମର୍ଥନ କରିପାରେ।

**pull request ଖୋଲିବା ପୂର୍ବରୁ ପରୀକ୍ଷା ଚଲାନ୍ତୁ:** commit କରନ୍ତୁ, `python3 tools/check.py` ଚଲାନ୍ତୁ, ଏହା ଯାହା ଜଣାଏ ତାହା ସଠିକ କରନ୍ତୁ, ଓ ଏହା ଛାପୁଥିବା ଧାଡ଼ିକୁ PR ବର୍ଣ୍ଣନାରେ ପେଷ୍ଟ କରନ୍ତୁ: ତାହା ଆପଣଙ୍କ ପରୀକ୍ଷା ସବୁଜ ବୋଲି ପ୍ରମାଣ କରେ। ଏହା ବିନା, କିମ୍ବା ପୁରୁଣା ଫଳ ସହିତ, CI ଚାଲେ ନାହିଁ, PR ମର୍ଜ ହୋଇପାରିବ ନାହିଁ ଓ ବଟ ତାହା ଆପଣଙ୍କୁ ଫେରାଇଦିଏ। କମାଣ୍ଡ ଆପଣଙ୍କ ପରିବର୍ତ୍ତନର ପରୀକ୍ଷା ବାଛେ ଓ ଆପଣଙ୍କ ଯନ୍ତ୍ର ଚଲାଇପାରୁନଥିବା ବିଷୟ ତାଲିକା କରେ। ସଚ୍ଚୋଟ ଭୁଲରେ ଅସୁବିଧା ନାହିଁ କାରଣ ସେଗୁଡ଼ିକ ପାରି ହୋଇପାରିବ ନାହିଁ: CI ପ୍ରତ୍ୟେକ pull request କୁ ପୁଣି ଯାଞ୍ଚ କରେ, ଓ ସମସ୍ତ ପରୀକ୍ଷା ପାସ ନହେବା ପର୍ଯ୍ୟନ୍ତ କିଛି ମର୍ଜ ହୁଏ ନାହିଁ। ଗୋଟିଏ ବିଫଳ ହେଲେ, ଆପଣ କିମ୍ବା ଆପଣଙ୍କ AI ସଠିକ କରି ପୁଣି push କରନ୍ତି; ରକ୍ଷଣାବେକ୍ଷଣକାରୀ ଆପଣଙ୍କ ପାଇଁ ସଠିକ କରନ୍ତି ନାହିଁ। ବଡ଼ pull request ରେ ମୁଖ୍ୟ ରକ୍ଷଣାବେକ୍ଷଣକାରୀ CI ଚଲାଇ ଦେଖନ୍ତି।

> [!NOTE]
> Open Rattle Anthropic ସହିତ ସମ୍ବନ୍ଧିତ ନୁହେଁ କି ସେମାନଙ୍କ ଦ୍ୱାରା ଅନୁମୋଦିତ ନୁହେଁ। "Rattle" Anthropic ର ମୂଳ ପ୍ରକଳ୍ପର ନାମ। ଏହି ଫର୍କ ଏହାର ଅବଦାନକାରୀଙ୍କୁ ରଖେ, ଓ ମୂଳ ଫାଇଲରେ ଆମ ପରିବର୍ତ୍ତନ Git ଇତିହାସରେ ଲିପିବଦ୍ଧ।

## ଏଠାରୁ ଆରମ୍ଭ କରନ୍ତୁ

| ଆପଣ | କେଉଁଠାରୁ |
|---|---|
| Rattle ରେ ନୂଆ | [ଗାଇଡ](../../rattle/docs/GUIDE.md), ତାପରେ [AnTT ପରିଚୟ](../../antt/docs/primer.md) |
| କାମ ଖୋଜୁଛନ୍ତି | କ୍ରମ ପାଇଁ [ROADMAP.yaml](../../ROADMAP.yaml), ଦୁଇଥର ନକରିବାକୁ [ଖୋଲା pull request](https://github.com/openrattleorg/rattle/pulls) |
| ଅବଦାନ ପାଇଁ ପ୍ରସ୍ତୁତ | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): ପରିବର୍ତ୍ତନ କିପରି ପ୍ରବେଶ କରେ |
| ବଡ଼ ଲକ୍ଷ୍ୟ ଖୋଜୁଛନ୍ତି | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, ୱେବ, RISC-V, ARM64, GPU |
| ନିଷ୍ପତ୍ତି କିପରି ହୁଏ | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) ଓ [MAINTAINERS](../../MAINTAINERS) |
| AI ଏଜେଣ୍ଟ (କିମ୍ବା ଜଣକୁ ପଠାଉଛନ୍ତି) | [AGENTS.md](../../AGENTS.md) ଓ [skills](../../skills), ତାପରେ CONTRIBUTING.yaml |
| ମୂଳ ପ୍ରକଳ୍ପରେ PR ଅଛି | ଏଠାରେ ଖୋଲନ୍ତୁ। ଆମେ ଦେଖିବାକୁ ଚାହୁଁ |
| ଛିଦ୍ର ପାଇଛନ୍ତି | [ଗୋପନରେ ଜଣାନ୍ତୁ](https://github.com/openrattleorg/rattle/security/advisories/new), ପ୍ରଥମେ ପଚାରନ୍ତୁ ନାହିଁ |
| ପ୍ରଶ୍ନ କିମ୍ବା ଧାରଣା ଅଛି | [ସମସ୍ୟା ଖୋଲନ୍ତୁ](https://github.com/openrattleorg/rattle/issues/new) |

### ରିପୋଜିଟୋରୀ ମାନଚିତ୍ର

- **କୋଡ:** ଭାଷା, କମ୍ପାଇଲର ଓ ମୂଳ ଲାଇବ୍ରେରୀ [`rattle/`](../../rattle/README.md) ରେ; ପ୍ରମାଣ ଯାଞ୍ଚକାରୀ [`antt/`](../../antt/README.md) ରେ; ୱେବ ଆପ୍ଲିକେସନ ଷ୍ଟାକ [`stack/`](../../stack/README.md) ରେ। ଏହାର crate ସୂଚୀ ପ୍ରତ୍ୟେକ crate କ'ଣ କରେ ଓ କାହା ଉପରେ ନିର୍ଭର କରେ ଦେଖାଏ।
- **ନଥି:** [ଭାଷା ଗାଇଡ](../../rattle/docs/GUIDE.md) `rattle/docs/` ରେ ଅଛି। ମୂଳ [`docs/`](../../docs/templates/project-yaml/README.md) ପ୍ରକଳ୍ପର YAML ଫର୍ମ ରଖେ; [`stack/docs/`](../../stack/docs/README.md) ହେଉଛି API ପୃଷ୍ଠା ନିର୍ମାଣ କରୁଥିବା ଟୁଲ।
- **ସ୍ଥିତି:** ଏବେ କ'ଣ କାମ କରେ ଜାଣିବାକୁ [crate ସୂଚୀ](../../stack/README.md) କିମ୍ବା [ପ୍ଲାଟଫର୍ମ ସମର୍ଥନ](../../README.md#platform-support) ରୁ ଆରମ୍ଭ କରନ୍ତୁ। [PLAN](../../PLAN.yaml) ବର୍ତ୍ତମାନର ଲକ୍ଷ୍ୟ, [TODO](../../TODO.yaml) ନିର୍ଦ୍ଦିଷ୍ଟ ଖୋଲା କାମ, ଓ [ROADMAP](../../ROADMAP.yaml) ଦୀର୍ଘମିଆଦୀ ପ୍ଲାଟଫର୍ମ ଲକ୍ଷ୍ୟ ତାଲିକା କରେ।

## ଦଶ ମିନିଟରେ ଚେଷ୍ଟା କରନ୍ତୁ

AnTT ପ୍ରମାଣ ଯାଞ୍ଚକାରୀ Linux ଓ Apple silicon Mac ରେ Cargo ସହିତ ନିର୍ମିତ ହୁଏ। Git ଓ [rustup](https://rustup.rs) ଆବଶ୍ୟକ; ପ୍ରଥମ `cargo` ନିର୍ଦ୍ଧାରିତ toolchain ଇନଷ୍ଟଲ କରେ।

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

ଶେଷ କମାଣ୍ଡ AnTT ମୂଳ ଲାଇବ୍ରେରୀ ଯାଞ୍ଚ କରେ। ଏହାର ଶେଷ ଧାଡ଼ି ଗୃହୀତ ଘୋଷଣା ସଂଖ୍ୟା ଓ `0 not` ଜଣାଇବା ଉଚିତ। ଏବେ `antt/lib` ରେ ଏକ ପ୍ରମାଣ ବଦଳାଇ ପୁଣି ଯାଞ୍ଚ କରିପାରିବେ। ଅଧିକ [macOS ରେ AnTT ନିର୍ମାଣ](../../antt/docs/building-on-macos.md) ରେ, ଓ [ପରିଚୟ](../../antt/docs/primer.md) ଭାଷା ଶିଖାଏ। Rattle କମ୍ପାଇଲର ନିର୍ମାଣ ଅଧିକ ସମୟ ନିଏ, x86-64 Linux ରେ: [ଉତ୍ସରୁ ନିର୍ମାଣ](../../rattle/README.md#building-from-source) ଦେଖନ୍ତୁ।

## ଆପଣଙ୍କ ପ୍ରଥମ pull request

| ପଦକ୍ଷେପ | କ'ଣ କରିବେ |
|---|---|
| 1. ଛୋଟ କିଛି ବାଛନ୍ତୁ | ବନାନ ଭୁଲ, ନଥିରେ ଭୁଲ ପଦକ୍ଷେପ, କିମ୍ବା [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. ଫର୍କ ଓ branch | GitHub ରେ ଏହି ରିପୋଜିଟୋରୀ ଫର୍କ କରି ପରିବର୍ତ୍ତନ ନାମରେ branch ତିଆରି କରନ୍ତୁ |
| 3. ପରିବର୍ତ୍ତନ କରନ୍ତୁ | ଗୋଟିଏ ବିଷୟ। commit କରି `python3 tools/check.py` ଚଲାଇ ସଠିକ କରନ୍ତୁ (ବାଧ୍ୟତାମୂଳକ) |
| 4. pull request ଖୋଲନ୍ତୁ | `main` କୁ। ଛାପା ଧାଡ଼ି ପେଷ୍ଟ କରନ୍ତୁ ଓ AI ସାହାଯ୍ୟ ଥିଲେ ମଡେଲ ନାମ ଦିଅନ୍ତୁ |
| 5. ଉତ୍ତର ପଢ଼ନ୍ତୁ | ପରୀକ୍ଷା ଓ ସମୀକ୍ଷା ଚାଲେ। ଫଳ ସଠିକ କରି push କରନ୍ତୁ; ସବୁ ପାସ ହେଲେ ମର୍ଜ ହୁଏ |

## Open Rattle କିପରି ତୁଳନା ହୁଏ

Rattle ର ସମସ୍ତ ଫର୍କ, ନିଜସ୍ୱ commit ଅନୁସାରେ କ୍ରମବଦ୍ଧ। [`tools/site-stats`](../../tools/site-stats) ରେ ଥିବା ପରିସଂଖ୍ୟାନ କାର୍ଯ୍ୟ ପ୍ରତି କିଛି ମିନିଟରେ ପୁଣି ଗଣି ଏହି ସାରଣୀ ପୁନଃ ଆଙ୍କେ; ପାଠ ଭାବେ ଦେଖିବାକୁ କ୍ଲିକ କରନ୍ତୁ।

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## ମୂଳ Rattle ରେ ଆମେ ଯାହା ଯୋଡ଼ୁ

Open Rattle [Anthropic ର Rattle](https://github.com/anthropics/rattle) ରୁ ଆରମ୍ଭ ହୋଇଥିଲା ଓ ସେଥିରେ ଥିବା ସବୁକିଛି ରଖେ। ସାରଣୀ ଦୁହିଁଙ୍କ ପ୍ରସ୍ତୁତ କାର୍ଯ୍ୟ ଗଣେ; [openrattle.org](https://openrattle.org/#original) ରେ ମଧ୍ୟ ଅଛି।

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

ଆମ ନିଜ କାର୍ଯ୍ୟ ତାଲିକା ବିରୁଦ୍ଧରେ ଗଣିତ, ଯୋଜନାବଦ୍ଧ ହେଉ କି ନହେଉ। ଆମର ଅଧିକାଂଶ ସଂଯୋଜନ ପରୀକ୍ଷିତ, ଏପର୍ଯ୍ୟନ୍ତ ପ୍ରମାଣିତ ନୁହେଁ।

<!-- original:end -->

## ପ୍ଲାଟଫର୍ମ ସମର୍ଥନ

Rattle ର କେତେ ପ୍ରସ୍ତୁତ, ଗଣିତ: 25/150 ଅର୍ଥାତ୍ 150 ରୁ 25, ମୋଟ ସବୁଜ। ପ୍ରତ୍ୟେକ କାର୍ଯ୍ୟର ନିଜ ଧାଡ଼ି ଓ ଯାଞ୍ଚ ବିନ୍ଦୁ ଅଛି: UI ସାରଣୀ ପ୍ରତ୍ୟେକ ପ୍ଲାଟଫର୍ମରେ ପ୍ରତ୍ୟେକ ଜେଶ୍ଚର, ବଟନ ଓ ମେନୁ ଦେଖାଏ, ଓ ତଳ ତାଲିକା ପ୍ରତ୍ୟେକ ପ୍ରସ୍ତୁତ କାର୍ଯ୍ୟର ପରୀକ୍ଷା ନାମ ଦିଏ; [ROADMAP.yaml](../../ROADMAP.yaml) ପ୍ରମାଣ ସ୍ତର A1 ରୁ A3 ବୁଝାଏ। ସମାନ ସାରଣୀ [openrattle.org](https://openrattle.org/#support) ରେ ଅଛି। ଉଭୟ `main` ର [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) ରୁ ତିଆରି ହୋଇ ନିଜେ ଅନୁସରଣ କରେ: କାର୍ଯ୍ୟ ସମ୍ପୂର୍ଣ୍ଣ କରୁଥିବା pull request ପ୍ରବେଶର କିଛି ମିନିଟ ପରେ ତାହା ସବୁଜ ହୁଏ।

<!-- support:start -->

🟢 ପ୍ରସ୍ତୁତ: ସମସ୍ତ ବିନ୍ଦୁ ସମ୍ପୂର୍ଣ୍ଣ · 🟡 ଆସୁଛି: 25/150 ଅର୍ଥାତ୍ 150 ରୁ 25 ସମ୍ପୂର୍ଣ୍ଣ · 🔴 ଯୋଜନାବଦ୍ଧ ନୁହେଁ · ⚪ ପ୍ରଯୁଜ୍ୟ ନୁହେଁ

**ଅପରେଟିଂ ସିଷ୍ଟମ ଓ ପ୍ରୋସେସର**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**ଫ୍ରଣ୍ଟଏଣ୍ଡ ଓ UI: ପ୍ରତ୍ୟେକ ପ୍ଲାଟଫର୍ମରେ ପ୍ରତ୍ୟେକ କାର୍ଯ୍ୟ**

**କେତେ କାମ, ଗଣିତ**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**ମାଉସ, trackpad ଓ stylus**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad ଓ Android ଫୋନ ଓ ଟାବଲେଟ କମ୍ପ୍ୟୁଟର ପରି ମାଉସ କିମ୍ବା trackpad ଗ୍ରହଣ କରେ; iPhone କେବଳ AssistiveTouch ସେଟିଂ ସହିତ ପଏଣ୍ଟର ଦେଖାଏ। ଉତ୍ସ: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, ବଡ଼ ସ୍କ୍ରିନ ଇନପୁଟ](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens)।

**ଟଚସ୍କ୍ରିନ**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS ଏଠାରେ ଅଛି କାରଣ ଟଚସ୍କ୍ରିନ Mac 2026 ନଭେମ୍ବରରେ ବିକ୍ରି ଆରମ୍ଭ ହେଲା; ଅନ୍ୟ Mac ରେ ଏହି ଧାଡ଼ିଗୁଡ଼ିକ Sidecar ଦେଇ iPad ଆବଶ୍ୟକ କରେ। ଉତ୍ସ: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos)।

**କୀବୋର୍ଡ, ପାଠ ଓ clipboard**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

ଆପ ଭିତରର ସର୍ଟକଟ iPhone, iPad ଓ Android ରେ ମଧ୍ୟ ଭୌତିକ କୀବୋର୍ଡ ସହିତ କାମ କରେ। ଗ୍ଲୋବାଲ ସର୍ଟକଟ, ଯାହା ଅନ୍ୟ ଆପ ଆଗରେ ଥିଲେ ମଧ୍ୟ କାମ କରେ, ଡେସ୍କଟପ ବୈଶିଷ୍ଟ୍ୟ: ଆମେ ଏଥିପାଇଁ କୌଣସି iOS କଲ ପାଇଲୁ ନାହିଁ, ଓ Android ରେ କେବଳ ଆକ୍ସେସିବିଲିଟି ସେବା ଅନ୍ୟ ଆପର କୀ ଦେଖେ। ଉତ୍ସ: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, କୀବୋର୍ଡ ସର୍ଟକଟ](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html)।

**ଫର୍ମ ଫିଲ୍ଡ**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**ସ୍କ୍ରୋଲିଂ ଓ ବିନ୍ୟାସ**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**ମେନୁ, ଡାଇଲଗ ଓ ପପଅପ**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**ପ୍ରସ୍ତୁତ ଉପାଦାନ**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**ରୂପ, ମିଡିଆ ଓ ଗତି**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**ଆକ୍ସେସିବିଲିଟି ଓ ଭାଷା**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**ଉପାଦାନ**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**ସିଗନାଲ ଓ ଅବସ୍ଥା**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**ଅସିଙ୍କ୍ରୋନସ କାମ ଓ ଟାଇମର**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**ପୃଷ୍ଠା ଓ routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**ୱେବସାଇଟ**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**ସର୍ଭର ସେବା**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**ଡେସ୍କଟପ କିମ୍ବା ଫୋନ ଆପ**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad ଓ Android ମଧ୍ୟ ଗୋଟିଏ ଆପର ଅନେକ ୱିଣ୍ଡୋ ଖୋଲେ, ଓ iPadOS 26 ରେ ଆପ ପାଇଁ ମେନୁ ବାର ଅଛି। କମ୍ପନ ୱେବ Vibration API (ସବୁ ବ୍ରାଉଜର ନୁହେଁ), Mac trackpad ଓ ଥିବା Windows ଡିଭାଇସ ଅନ୍ତର୍ଭୁକ୍ତ କରେ। ଉତ୍ସ: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics)।

**ବିକାଶକାରୀ ଟୁଲ**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**ଭିତ୍ତିଭୂମି: ଚଲାଇବା ଓ deploy**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**ଭିତ୍ତିଭୂମି: ଭଣ୍ଡାର, ଡାଟାବେସ, କ୍ୟୁ ଓ AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**ଭିତ୍ତିଭୂମି: କେବଳ ଗୋଟିଏ ପ୍ରଦାନକାରୀ ଦିଏ**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**ସାଇନ-ଇନ, ଆକାଉଣ୍ଟ ଓ କ୍ଲାଉଡ ଭଣ୍ଡାର**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a ଅର୍ଥ ପ୍ରଦାନକାରୀଙ୍କ ନିଜ ନଥିରେ ସେପରି ସେବା ଦେଖାଯାଏ ନାହିଁ। GitHub, Amazon ଓ X ପରିଚୟ ଟୋକନ ଦିଅନ୍ତି ନାହିଁ, ତେଣୁ Rattle କିଏ ସାଇନ ଇନ କରିଛି ସେମାନଙ୍କ API କୁ ପଚାରିବ। Amazon ଓ LinkedIn ଆପ ନିଜ ସାଇନ-ଇନ ରଦ୍ଦ କରିବାର ଉପାୟ ନଥିଭୁକ୍ତ କରିନାହାନ୍ତି। କାମ #70 ରେ ଅନୁସରଣ କରାଯାଏ। ଉତ୍ସ: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud)।

**ଚିପ, Python ଓ PyTorch: କମ୍ପାଇଲ ଓ ଚଲାଇବା**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

ସଂକ୍ଷିପ୍ତ ବିନ୍ଦୁଗୁଡ଼ିକ Rattle ବ୍ୟବହାର କରିବାକୁ ଥିବା ବିକ୍ରେତା ଟୁଲର ନାମ ଦିଏ। Python ଓ PyTorch ଚିପ ନୁହେଁ: ସେମାନଙ୍କ ସ୍ତମ୍ଭ କିଛି କିପରି ସେମାନଙ୍କ ପାଇଁ ଲେଖା କୋଡକୁ ଯାଏ କହେ। RISC-V ପ୍ରୋସେସର, ତେଣୁ ପ୍ରୋଗ୍ରାମ ସିଧାସଳଖ ଚାଲେ ଓ କିଛି କପି ହୁଏ ନାହିଁ। କାମ GPU ପାଇଁ #22, TPU, Trainium ଓ Inferentia ପାଇଁ #24, RISC-V ପାଇଁ #14 ଓ Python ଓ PyTorch ପାଇଁ #26 ରେ ଅନୁସରଣ କରାଯାଏ। ଉତ୍ସ: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html)।

**ଚିପ, Python ଓ PyTorch: ଗଣନା, ମଡ୍ୟୁଲ ଓ ଅନେକ ଚିପ**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium ଓ Inferentia ନିର୍ଦ୍ଦେଶ ସେଟ ପ୍ରକାଶ କରନ୍ତି ନାହିଁ, ତେଣୁ Rattle StableHLO ଓ ସେମାନଙ୍କ ନିଜ କମ୍ପାଇଲର ଦେଇ ସେମାନଙ୍କ ପାଖରେ ପହଞ୍ଚେ। ଉତ୍ସ: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [Cloud TPU ରେ PyTorch](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu)।

**ଚିପ, Python ଓ PyTorch: ଟୁଲ, ପରୀକ୍ଷା ଓ ପ୍ରମାଣ**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

ବିକ୍ରେତାଙ୍କ କମ୍ପାଇଲର, driver ଓ ଚିପ ଉପରେ ବିଶ୍ୱାସ କରାଯାଏ, ପ୍ରମାଣିତ ନୁହେଁ।

**ସମ୍ପୂର୍ଣ୍ଣ ଷ୍ଟାକରେ**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**ଭାଷା: ପ୍ରତ୍ୟେକ କାର୍ଯ୍ୟ**

**ପ୍ରସ୍ତୁତ**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**ଆସୁଛି**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**ଯୋଜନାବଦ୍ଧ ନୁହେଁ**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**ମୂଳ ଲାଇବ୍ରେରୀ: ପ୍ରତ୍ୟେକ କାର୍ଯ୍ୟ**

**ପ୍ରସ୍ତୁତ**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**ଆସୁଛି**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**କମ୍ପାଇଲର: ପ୍ରତ୍ୟେକ କାର୍ଯ୍ୟ**

**ପ୍ରସ୍ତୁତ**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**ଆସୁଛି**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**ଯୋଜନାବଦ୍ଧ ନୁହେଁ**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**ପ୍ରମାଣ: ପ୍ରତ୍ୟେକ କାର୍ଯ୍ୟ**

**ପ୍ରସ୍ତୁତ**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**ଆସୁଛି**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**ଟୁଲ: ପ୍ରତ୍ୟେକ କାର୍ଯ୍ୟ**

**ପ୍ରସ୍ତୁତ**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**ଆସୁଛି**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**ବ୍ୟାକଏଣ୍ଡ ଓ ସର୍ଭର: ପ୍ରତ୍ୟେକ କାର୍ଯ୍ୟ**

**ପ୍ରସ୍ତୁତ**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**ଆସୁଛି**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**କ୍ଲାଉଡ ଓ ଭିତ୍ତିଭୂମି: ପ୍ରତ୍ୟେକ କାର୍ଯ୍ୟ**

**ପ୍ରସ୍ତୁତ**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**ଆସୁଛି**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, accelerator ଓ Python: ପ୍ରତ୍ୟେକ କାର୍ଯ୍ୟ**

**ପ୍ରସ୍ତୁତ**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**ଆସୁଛି**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## ସାହାଯ୍ୟ କରିବାର ଭଲ ସ୍ଥାନ

| କ୍ଷେତ୍ର | ଉଦାହରଣ | Rattle ନିର୍ମାଣ ଆବଶ୍ୟକ? |
|---|---|---|
| ନଥି | ବନାନ ଭୁଲ, ଭୁଲ ପଦକ୍ଷେପ, ଗାଇଡରେ ଅଧିକ ଉଦାହରଣ | ନା |
| AnTT ଟୁଲ | `antt-lsp`, formatter, ତ୍ରୁଟି ବାର୍ତ୍ତା | ନା, AnTT Cargo ସହିତ ନିର୍ମିତ |
| Mac | Apple silicon ରେ AnTT ନିର୍ମାଣ ଓ cache କରନ୍ତୁ: [କିପରି](../../antt/docs/building-on-macos.md) | ନା |
| ପ୍ରମାଣ ଓ ଉଦାହରଣ | [ଉଦାହରଣ](../../rattle/examples) ରେ ନୂଆ ଯାଞ୍ଚିତ ପ୍ରୋଗ୍ରାମ | ହଁ |
| କମ୍ପାଇଲର ଓ ଲାଇବ୍ରେରୀ | ତ୍ରୁଟି ନିଦାନ, ଚୁକ୍ତି ଥିବା ଲାଇବ୍ରେରୀ କାର୍ଯ୍ୟ | ହଁ |
| ଗବେଷଣା | ତଳେ ଥିବା [ଖୋଲା ପ୍ରଶ୍ନ](../../README.md#open-questions) | ପ୍ରଥମେ ସମସ୍ୟା ଖୋଲନ୍ତୁ |

Mac ରେ [AnTT](../../antt/docs/building-on-macos.md) ସହିତ ଆରମ୍ଭ କରନ୍ତୁ: ଦଶ ମିନିଟରୁ କମରେ ନିର୍ମିତ ହୁଏ। ସମ୍ପୂର୍ଣ୍ଣ Rattle କମ୍ପାଇଲର x86-64 Linux ରେ ନିର୍ମିତ ହୁଏ ଓ ଘଣ୍ଟା ଘଣ୍ଟା ନିଏ; Mac ରେ ଭର୍ଚୁଆଲ ମେସିନରେ x86-64 Linux କାମ କରେ। ଲକ୍ଷ୍ୟ Linux, macOS, Windows, iOS, Android, ୱେବ, ARM64, RISC-V ଓ GPU। ପ୍ରତ୍ୟେକ ପାଇଁ [ରୋଡମ୍ୟାପ](../../ROADMAP.yaml) ରେ ଟ୍ରାକିଂ ସମସ୍ୟା ଅଛି।

## ଆମେ କିପରି କାମ କରୁ

- ଯିଏ କିମ୍ବା ଯାହା ଲେଖୁ, ସମସ୍ତ ଅବଦାନକୁ ସ୍ୱାଗତ। LLM ସାହାଯ୍ୟ କରିଥିଲେ କୁହନ୍ତୁ। PR ଫର୍ମ ପଚାରେ।
- ଆପଣଙ୍କ PR ର ଦାୟିତ୍ୱ ଆପଣଙ୍କର। ବୁଝାଇବାକୁ ପ୍ରସ୍ତୁତ ରୁହନ୍ତୁ।
- AnTT ପ୍ରମାଣ ଯାଞ୍ଚ କରେ, ତେଣୁ ପାସ ହେଉଥିବା ପ୍ରମାଣ ଯେପରି ଲେଖା ହେଉ ସଠିକ।
- [ବିଶ୍ୱସ୍ତ ଭିତ୍ତି](../../CONTRIBUTING.yaml) ରେ ପରିବର୍ତ୍ତନ ସତର୍କ ମାନବ ସମୀକ୍ଷା ପାଏ, କାରଣ ସେଠାରେ ଭୁଲ ମିଥ୍ୟା ପ୍ରମାଣକୁ ପାସ କରାଇପାରେ।
- ଦୟାଳୁ ରୁହନ୍ତୁ। ଏଠାରେ ଅନେକ ଲୋକ ଆନୁଷ୍ଠାନିକ ସତ୍ୟାପନରେ ନୂଆ। [ସମ୍ପ୍ରଦାୟ ମାନଦଣ୍ଡ](../../.github/CODE_OF_CONDUCT.md) ଆମେ କ'ଣ ଦେଖିବାକୁ ଚାହୁଁ, କ'ଣ ନୁହେଁ, ଓ କିଛି ଭୁଲ ହେଲେ କିପରି ଜଣାଇବେ କହେ।

---

*ଏହି README ର ବାକି ଅଂଶ ମୂଳ ପ୍ରକଳ୍ପରୁ ଆସିଛି ଓ Anthropic ପ୍ରକାଶ କରିଥିବା ଅନୁସାରେ Rattle ବର୍ଣ୍ଣନା କରେ।*

> [!WARNING]
> Rattle ର ସୁରକ୍ଷା ସମୀକ୍ଷା ହୋଇନାହିଁ ଓ deployment କିମ୍ବା ଅବିଶ୍ୱସ୍ତ କିମ୍ବା କ୍ଷତିକାରକ କୋଡ ଯାଞ୍ଚ ପାଇଁ ବ୍ୟବହାର କରିବା ଉଚିତ ନୁହେଁ।

Rattle ହେଉଛି ନିର୍ଭରଶୀଳ ପ୍ରକାର ଥିବା Rust ପରି ଭାଷା, ନିମ୍ନ ଲକ୍ଷ୍ୟ ସହିତ:

- **ସଠିକତା**: Rattle ସାଧାରଣ ପ୍ରୋଗ୍ରାମକୁ ଆରମ୍ଭରୁ ଶେଷ ପର୍ଯ୍ୟନ୍ତ, ଲକ୍ଷ୍ୟ ପ୍ରୋସେସରର କାର୍ଯ୍ୟକାରୀ ଫାଇଲର ବାଇଟ ପର୍ଯ୍ୟନ୍ତ ସତ୍ୟାପନ କରିବାକୁ ଦିଏ। ଏହା invariant ଦେଇ ମେମୋରୀ ସୁରକ୍ଷା ଅନ୍ତର୍ଭୁକ୍ତ କରେ, କିନ୍ତୁ ବଡ଼ ପ୍ରୋଗ୍ରାମର କାର୍ଯ୍ୟଗତ ସଠିକତା ପ୍ରମାଣ ପର୍ଯ୍ୟନ୍ତ ବିସ୍ତୃତ, ଓ ପରିବେଶ ବିଷୟରେ ନିଜ ଧାରଣା ସ୍ପଷ୍ଟ ଘୋଷଣା କରେ।
- **ଦ୍ରୁତ କମ୍ପାଇଲ**: Rattle Rust ଠାରୁ 10 ଗୁଣ ଦ୍ରୁତ debug build ଓ ଦ୍ରୁତ ବର୍ଦ୍ଧିତ build ଲକ୍ଷ୍ୟ କରେ, ବର୍ଦ୍ଧିତ ମୋଡରେ ସମ୍ପାଦନାରୁ binary 100ms ତଳେ।
- **ଦ୍ରୁତ binary**: Rattle Rust ପରି ଯୁକ୍ତି ପ୍ରକାଶ କରିପାରେ ଓ ଅପରେଟିଂ ସିଷ୍ଟମ kernel ଓ driver ରୁ ଭାଷା ରନଟାଇମ ଓ ବିତରିତ ସିଷ୍ଟମ ପର୍ଯ୍ୟନ୍ତ ନିମ୍ନ-ସ୍ତରୀୟ ସିଷ୍ଟମ ପ୍ରୋଗ୍ରାମିଂ ପାଇଁ ଉପଯୁକ୍ତ। ଏହାର ସମ୍ପୂର୍ଣ୍ଣ ସତ୍ୟାପିତ ନିଜସ୍ୱ O3 back end ଅଛି ଯାହା LLVM O3 ସହିତ ପ୍ରତିଯୋଗିତା କରେ।

ଦୃଢ଼ ସଠିକତା ନିଶ୍ଚୟତା ଓ ଛୋଟ ବିଶ୍ୱସ୍ତ କୋଡ ଭିତ୍ତି ସହିତ ବ୍ୟବହାରିକ ସାଧାରଣ ସିଷ୍ଟମ ନିର୍ମାଣ ପାଇଁ Rattle ନିର୍ମିତ। ବଡ଼ କୋଡ ଭିତ୍ତି ଓ ମଡେଲର ବଢ଼ୁଥିବା କ୍ଷମତାକୁ ବିସ୍ତାର ହେବା ପାଇଁ Rattle ଡିଜାଇନ ହୋଇଛି, ଯେଉଁଠାରେ ବୁଦ୍ଧିମାନ ମଡେଲ ଜଟିଳ କାର୍ଯ୍ୟାନ୍ୱୟନକୁ ସ୍ୱୟଂଚାଳିତ ଭାବେ ପ୍ରମାଣ କରିବାରେ ସାହାଯ୍ୟ କରିପାରେ। ଆମେ ବିଶ୍ୱାସ କରୁ ଯେ LLM ଅଧିକାଂଶ କୋଡ ଲେଖିବା ସମୟରେ, ସଠିକ ଓ ସୁରକ୍ଷିତ ସିଷ୍ଟମ ନିର୍ମାଣ ପାଇଁ ଆନୁଷ୍ଠାନିକ ପ୍ରୋଗ୍ରାମ ସତ୍ୟାପନ ଏକ ଗୁରୁତ୍ୱପୂର୍ଣ୍ଣ ପ୍ରଯୁକ୍ତି।

ଏହି ରିପୋଜିଟୋରୀରେ ଅନେକ ମୁଖ୍ୟ ଅଂଶ ଅଛି:

| ଫୋଲ୍ଡର | ବିଷୟବସ୍ତୁ |
|---|---|
| [`rattle/`](../../rattle/README.md) | Rattle ଭାଷା: କମ୍ପାଇଲର, ପ୍ରୋଗ୍ରାମ ଯୁକ୍ତି, ମୂଳ ଲାଇବ୍ରେରୀ, ଉଦାହରଣ |
| [`antt/`](../../antt/README.md) | AnTT, ନିର୍ଭରଶୀଳ ପ୍ରକାର ଯୁକ୍ତି ଓ ବିବରଣୀ ଓ ପ୍ରମାଣ ସହାୟକ |
| [`x86-model/`](../../x86-model/README.md) | Lean ଓ AnTT ରେ x86 ପ୍ରୋସେସର ଓ Linux ଇଣ୍ଟରଫେସର ଆନୁଷ୍ଠାନିକ ମଡେଲ |

## ସାରସଂକ୍ଷେପ

Rattle କାର୍ଯ୍ୟଗୁଡ଼ିକ AnTT ରେ ଘୋଷିତ `requires` ଓ `ensures` ଚୁକ୍ତି ସହିତ ଚିହ୍ନିତ। ଉଦାହରଣ ସ୍ୱରୂପ, ଏହି [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) ପ୍ରବେଶ କାର୍ଯ୍ୟ ସୀମା ଯାଞ୍ଚ କରେ ନାହିଁ, କାରଣ ପ୍ରତ୍ୟେକ କଲର ଇଣ୍ଡେକ୍ସ ସୀମା ଭିତରେ ବୋଲି ପ୍ରମାଣ କରେ।

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle ର MIR, କମ୍ପାଇଲରର ମଧ୍ୟବର୍ତ୍ତୀ ଉପସ୍ଥାପନା, ରେ ସମ୍ପୂର୍ଣ୍ଣ ସଂଜ୍ଞାୟିତ ଆନୁଷ୍ଠାନିକ ଅର୍ଥବିଜ୍ଞାନ ଅଛି, ଓ କାର୍ଯ୍ୟଗତ ବିବରଣୀ MIR ର ପ୍ରମାଣ ଦାୟିତ୍ୱକୁ ଉନ୍ନୀତ ହୁଏ। ତାପରେ କମ୍ପାଇଲର ସତ୍ୟାପିତ back end ଦେଇ MIR କୁ x86 Linux binary କୁ ଓହ୍ଲାଏ, ପ୍ରତ୍ୟେକ ଉତ୍ସ ପ୍ରୋଗ୍ରାମର ଅର୍ଥ ରକ୍ଷା କରେ ବୋଲି ପ୍ରମାଣ କରିବାକୁ ହେବ। ପୃଷ୍ଠ ଭାଷାର ଏପର୍ଯ୍ୟନ୍ତ ସଂଜ୍ଞାୟିତ ଅର୍ଥବିଜ୍ଞାନ ନଥିବାରୁ, front end Rattle ଉତ୍ସକୁ MIR କୁ କମ୍ପାଇଲ କରେ ବୋଲି ବିଶ୍ୱାସ କରାଯାଏ।

କମ୍ପାଇଲର ନିଜେ [ସିଧାସଳଖ AnTT ରୁ bootstrap ହୋଇଛି](../../rattle/README.md#bootstrapping)। ଅଧିକ ଆମ [ବିପଦ ମଡେଲ](../../rattle/docs/THREAT_MODEL.md) ରେ।

## ପ୍ରଦର୍ଶନ

### Rattle

- ଏକ ଛୋଟ ଅଭିବ୍ୟକ୍ତି ଭାଷାରୁ x86 କାର୍ଯ୍ୟକାରୀ ଫାଇଲ ପର୍ଯ୍ୟନ୍ତ [ସତ୍ୟାପିତ କମ୍ପାଇଲର](../../rattle/examples/exprc/README.md)। ଏହାର ବିବରଣୀ ଏକ ସରଳ interpreter, ଓ ଏହାର ଉପପାଦ୍ୟ ଗୋଟିଏ ଧାଡ଼ି: Linux ନିର୍ଗତ ବାଇଟ ଲୋଡ କରି ଚଲାଇଲେ, ସେଗୁଡ଼ିକ interpreter ଫେରାଉଥିବା ବିଷୟ ଛାପେ।
- ସମ୍ପୂର୍ଣ୍ଣ ଫାଇଲକୁ libdeflate ଠାରୁ ପ୍ରାୟ 1.5 ଗୁଣ ଶୀଘ୍ର ଡିକମ୍ପ୍ରେସ କରୁଥିବା [ସତ୍ୟାପିତ zlib](../../rattle/examples/zlib/README.md), ଯାହା ଆମ ପ୍ରାରମ୍ଭିକ ବେଞ୍ଚମାର୍କରେ ସବୁଠାରୁ ଦ୍ରୁତ ଅସତ୍ୟାପିତ ଲାଇବ୍ରେରୀ। ତିନୋଟି କାର୍ଯ୍ୟାନ୍ୱୟନ ସମାନ 500-ଧାଡ଼ି ବିବରଣୀ ପୂରଣ କରେ, ଓ ଇନଲାଇନ AVX-512 assembly ମଧ୍ୟ ପ୍ରମାଣିତ।
- [ସତ୍ୟାପିତ ray tracer](../../rattle/examples/ray_tracer/README.md): ବାସ୍ତବ ସଂଖ୍ୟାର ପଦାର୍ଥ ବିଜ୍ଞାନରୁ floating-point ତ୍ରୁଟି, SIMD ଓ thread ପର୍ଯ୍ୟନ୍ତ ପ୍ରମାଣିତ। ଏହାର ବିବରଣୀ ସମ୍ଭାବ୍ୟତା ଭାବେ rendering ସମୀକରଣର ନିକଟତର ହୁଏ, ଓ ଏହାର କାର୍ଯ୍ୟାନ୍ୱୟନ ନିୟୁତ ଆକୃତିର ଦୃଶ୍ୟରେ ଶିଳ୍ପ ray tracer ସହିତ ପ୍ରତିଯୋଗିତା କରେ (ପ୍ରାରମ୍ଭିକ ଫଳ)।

### AnTT

- AnTT ଲାଇବ୍ରେରୀ ଭାବେ [ପ୍ରାୟ ସମ୍ପୂର୍ଣ୍ଣ Lean Mathlib](../../antt/mathlib/README.md): 230,000 ରୁ ଅଧିକ ଉପପାଦ୍ୟ ଅନୁବାଦ ଓ ଯାଞ୍ଚ ହୋଇଛି।
- [ବିସ୍ତାରିତ ରିମାନ ପରିକଳ୍ପନାର ଏକ ବିଦ୍ୟମାନ Lean ପ୍ରମାଣ](../../antt/mathlib/README.md), Levent Alpöge ଙ୍କ ପ୍ରମାଣ ଉପରେ ଆଧାରିତ, Claude ସହିତ ଆନୁଷ୍ଠାନିକ, 1.4 GB AnTT ପ୍ରମାଣ ପଦକୁ ଅନୁବାଦିତ ଓ ଯାଞ୍ଚିତ। ଆପଣଙ୍କ Rattle ପ୍ରୋଗ୍ରାମ ଯାଞ୍ଚ କରୁଥିବା ସେହି ଯାଞ୍ଚକାରୀ ଗବେଷଣା ଗଣିତ ପର୍ଯ୍ୟନ୍ତ ବିସ୍ତାର ହୁଏ। ଧ୍ୟାନ ଦିଅନ୍ତୁ ଯେ ଏହି ପ୍ରମାଣ ଏପର୍ଯ୍ୟନ୍ତ ସମକକ୍ଷ ସମୀକ୍ଷା ପାରି ହୋଇନାହିଁ।

### x86 ପ୍ରୋସେସରର ଆନୁଷ୍ଠାନିକ ମଡେଲ

- [ମଡେଲ ଭିତରେ Linux boot ହୁଏ](../../x86-model/x86-examples/README.md), ଚାରୋଟି ପ୍ରୋସେସରରେ reset ରୁ shell ପର୍ଯ୍ୟନ୍ତ। ଏପରିକି ଭର୍ଚୁଆଲ ମେସିନରେ ଦ୍ୱିତୀୟ Linux ମଧ୍ୟ boot କରିପାରେ। ମଡେଲ କାର୍ଯ୍ୟକ୍ଷମ (Lean ରେ) ଓ ପ୍ରକୃତ kernel ଚଲାଇବା ପାଇଁ ଯଥେଷ୍ଟ ସମ୍ପୂର୍ଣ୍ଣ।
- GCC, Python, JIT ସହିତ Java, nginx ଓ Doom ପରି [ସମ୍ପୂର୍ଣ୍ଣ userspace ପ୍ରୋଗ୍ରାମ](../../x86-model/x86-examples/README.md) କାମ କରେ। ଏପରିକି Lean ମଡେଲ ଭିତରେ କାମ କରେ ଓ ମଡେଲ ବିଷୟରେ ପ୍ରମାଣ ନିଜେ ଯାଞ୍ଚ କରେ।
- Rattle ପ୍ରଦର୍ଶନର Lean ସମକକ୍ଷ, [Lean ରେ ଛୋଟ ଅଭିବ୍ୟକ୍ତି ଭାଷାର ସତ୍ୟାପିତ କମ୍ପାଇଲର](../../x86-model/x86-demo/README.md), ମଡେଲ ବିରୁଦ୍ଧରେ ପ୍ରୋଗ୍ରାମ କିପରି ପ୍ରମାଣିତ ହୁଏ ଦେଖାଏ।

## ଆରମ୍ଭ

- Rattle ରେ ସିଷ୍ଟମ ଲେଖିବା ପାଇଁ [କମ୍ପାଇଲର ନିର୍ମାଣ](../../rattle/README.md#building-from-source) କରନ୍ତୁ ଓ [ଗାଇଡ](../../rattle/docs/GUIDE.md) ପଢ଼ନ୍ତୁ।
- AnTT ଶିଖିବା ପାଇଁ [ପରିଚୟ](../../antt/docs/primer.md) ପଢ଼ନ୍ତୁ।
- AI ମଡେଲ ସହିତ କାମ କରିବା ପାଇଁ ତାକୁ [skills](../../skills) ଦିଅନ୍ତୁ। ସେଗୁଡ଼ିକ Agent Skills ମାନକ ଅନୁସରଣ କରେ, ତେଣୁ ଆପଣଙ୍କ ଟୁଲର skills ଫୋଲ୍ଡରକୁ କପି କରିହୁଏ।
- x86 ପ୍ରୋସେସର ମଡେଲରେ binary ଚଲାଇବା ପାଇଁ [build ନିର୍ଦ୍ଦେଶ](../../x86-model/README.md#building) ଅନୁସରଣ କରନ୍ତୁ ଓ [demo ପ୍ରୋଗ୍ରାମ](../../x86-model/x86-examples/README.md) ଦେଖନ୍ତୁ।

## ସୁରକ୍ଷା ଟିପ୍ପଣୀ

[ବିପଦ ମଡେଲ](../../rattle/docs/THREAT_MODEL.md) ବିଶ୍ୱସ୍ତ ଭିତ୍ତି ଓ ଜଣାଶୁଣା ଫାଙ୍କ ତାଲିକା କରେ। [AnTT README](../../antt/README.md#trusted-base) ପ୍ରମାଣ ଯାଞ୍ଚକାରୀର ବିଶ୍ୱସ୍ତ ଭିତ୍ତି ବର୍ଣ୍ଣନା କରେ।

- AnTT ଓ Rattle ଉଭୟରେ ଜଣାଶୁଣା ଓ ସମ୍ଭବତଃ ଅନ୍ୟ ଫାଙ୍କ ଅଛି। ଦୟାକରି ପ୍ରଡକ୍ସନରେ ବ୍ୟବହାର କରନ୍ତୁ ନାହିଁ।
- Rattle ର ବର୍ତ୍ତମାନ bootstrap toolchain ଅସତ୍ୟାପିତ AnTT ଉପରେ ନିର୍ଭର କରେ, ଯାହା Rust toolchain ଉପରେ ନିର୍ଭର କରେ। `rattle` କାର୍ଯ୍ୟକାରୀ ଫାଇଲ AnTT ଓ musl କୁ ସ୍ଥିର ଭାବେ ଲିଙ୍କ କରୁଥିବାରୁ, Rattle କମ୍ପାଇଲରର ଉପପାଦ୍ୟ ଏଥିରେ ଠିକ ଭାବେ ପ୍ରଯୁଜ୍ୟ ନୁହେଁ।
- ଆମ ପ୍ରମାଣ x86 ଓ Linux ର ଏପରି ମଡେଲରେ ଶେଷ ହୁଏ ଯାହା ପ୍ରମାଣିତ ନୁହେଁ, କେବଳ ପ୍ରକୃତ ପ୍ରତି ବିଶ୍ୱସ୍ତ ବୋଲି ପରୀକ୍ଷିତ। ଏହା ପରିବେଶ ବିଷୟରେ ଏପରି ଧାରଣା କରେ ଯାହାକୁ ଚଲାଇବା ସମୟରେ କିଛି ଯାଞ୍ଚ କରେ ନାହିଁ। ଉଦାହରଣ ସ୍ୱରୂପ, ପ୍ରୋସେସର ଓ kernel ବଗମୁକ୍ତ, କୌଣସି debugger ସଂଲଗ୍ନ ନାହିଁ, ଓ କେହି (ପ୍ରୋଗ୍ରାମ ସମେତ) `/proc` ଦେଇ ଏହାର ମେମୋରୀରେ ଲେଖେ ନାହିଁ ବୋଲି ଧରେ। [ବିପଦ ମଡେଲ ସାରାଂଶ](../../rattle/docs/THREAT_MODEL.md#the-machine) ଓ [Linux](../../x86-model/x86-user/docs/CLAIM.md) ଓ [ପ୍ରୋସେସର](../../x86-model/x86/docs/CLAIM.md) ର ସମ୍ପୂର୍ଣ୍ଣ ଧାରଣା ଦେଖନ୍ତୁ।
- ସତ୍ୟାପନ ଆପଣଙ୍କୁ ଶତ୍ରୁତାପୂର୍ଣ୍ଣ build ଫାଇଲ କିମ୍ବା ବିଷାକ୍ତ cache ରୁ ରକ୍ଷା କରେ ନାହିଁ। ଆପଣ ବିଶ୍ୱାସ ନକରୁଥିବା ଲୋକ କିମ୍ବା କାର୍ଯ୍ୟ ସହିତ AnTT କିମ୍ବା Bazel cache ବାଣ୍ଟନ୍ତୁ ନାହିଁ।
- ପ୍ରମାଣ ବିନା ନିର୍ମିତ ପ୍ରୋଗ୍ରାମ ବିଷୟରେ Rattle କୌଣସି ନିଶ୍ଚୟତା ଦିଏ ନାହିଁ।
- `tools` ଓ `tests` ର ସ୍କ୍ରିପ୍ଟ କେବଳ ବିଶ୍ୱସ୍ତ ଇନପୁଟ ପାଇଁ।

## ଖୋଲା ପ୍ରଶ୍ନ

- **ପ୍ରଭାବ**: ବିବରଣୀ ଏକ କାର୍ଯ୍ୟ କେଉଁ ସିଷ୍ଟମ କଲ କରେ, ଓ panic କିମ୍ବା ଅସମାପ୍ତ ହୋଇପାରେ କି କହିପାରେ, କିନ୍ତୁ ପ୍ରତ୍ୟେକ ଦାବିର ନିଜ ବ୍ୟବସ୍ଥା ଅଛି। ପୃଷ୍ଠ ଭାଷାରେ ପ୍ରଭାବ ବ୍ୟବସ୍ଥା ସେଗୁଡ଼ିକୁ ଏକ କରିପାରିବ କି?
- **ବିବରଣୀ ପଠନୀୟତା**: AnTT ନଜାଣୁଥିବା ପାଠକଙ୍କ ପାଇଁ ବିବରଣୀକୁ କିପରି ବୋଧଗମ୍ୟ କରିବା? ଓ tactic ଗ୍ରହଣ ପାଇଁ "ସଫଳତାର ଗଭୀରତା" କିପରି ଡିଜାଇନ କରିବା?
- **stack ଓ heap ଆବଣ୍ଟନ ସହିତ ଅଚଳାବସ୍ଥା-ମୁକ୍ତି ପ୍ରମାଣ**: Rattle ର ଅର୍ଥବିଜ୍ଞାନ stack ଓ heap ସରିବା ମଡେଲ କରେ, କିନ୍ତୁ ଏପର୍ଯ୍ୟନ୍ତ ରୋକିବାର ଉପାୟ ଦିଏ ନାହିଁ। ସମ୍ବଳ ସୀମା ବିବରଣୀରେ କିପରି ଦେଖାଯିବା ଉଚିତ, ଓ optimizing back end କୁ କିପରି ଯିବା ଉଚିତ?
- **liveness ଓ ସ୍ଥିର-ସମୟ ପ୍ରମାଣ**: ସମାପ୍ତି ପ୍ରମାଣ କରିହୁଏ, କିନ୍ତୁ ସମୟ ଓ side channel କୁ ଛୁଉଁଥିବା liveness କିମ୍ବା ସୁରକ୍ଷା ଧର୍ମ ଦେଖାଇହୁଏ ନାହିଁ।
- **FFI ପ୍ରମାଣ**: C କୁ କଲ axiom ଭାବେ ଘୋଷିତ ବିବରଣୀ ପାଏ, ଓ କୌଣସି ଉପପାଦ୍ୟ ଫଳ binary କୁ ଅନ୍ତର୍ଭୁକ୍ତ କରେ ନାହିଁ। ଭାଷା ମଧ୍ୟରେ ଉପପାଦ୍ୟ ଯୋଡ଼ିବାର ହାଲୁକା ଉପାୟ ଅଛି କି?
- **kernel ପ୍ରୋଗ୍ରାମିଂ ପାଇଁ Rattle**: Rattle ବିଶ୍ୱସ୍ତ kernel ପ୍ରୋଗ୍ରାମିଂ ପାଇଁ ଉପଯୁକ୍ତ, କିନ୍ତୁ freestanding ଲକ୍ଷ୍ୟ, ହାର୍ଡୱେୟାର ମଡେଲ, ଓ କଲିଂ କନଭେନସନ ଅନୁସରଣ ନକରୁଥିବା assembly ଅଂଶ ଆବଶ୍ୟକ।
- **ଅଧିକ ଲକ୍ଷ୍ୟ**: ଅନେକ build କନଫିଗରେସନ ଓ ଅପରେଟିଂ ସିଷ୍ଟମରେ ଆମେ ଲାଇବ୍ରେରୀ crate କିପରି ପ୍ରମାଣ କରିବା? ଆଜି କେବଳ glibc ନଥିବା x86-64 Linux ସମର୍ଥିତ।
- **ସତ୍ୟାପନ ବିସ୍ତାର**: ଆଜି Rattle ଗୋଟିଏ Linux userspace ପ୍ରକ୍ରିୟା ସତ୍ୟାପନ କରେ। ବଡ଼ ବିତରିତ ସିଷ୍ଟମ ଉପପାଦ୍ୟ ପର୍ଯ୍ୟନ୍ତ କିପରି ଯିବା?
- **କ୍ରମିକ ଗ୍ରହଣ**: ବିଦ୍ୟମାନ Rust crate ଗ୍ରାଫରେ, ଓ JavaScript, JVM ଓ .NET ପରି ଅନ୍ୟ ଇକୋସିଷ୍ଟମରୁ Rattle କ୍ରମିକ ଗ୍ରହଣ କିପରି ସହଜ କରିବା?
- **ଟୁଲ ଓ ପ୍ୟାକେଜ ପରିଚାଳନା**: Rattle ବର୍ତ୍ତମାନ Bazel ପରିଚାଳିତ monorepo ପରି ବିନ୍ୟାସ ଧରେ ଓ ପ୍ୟାକେଜ ରେଜିଷ୍ଟ୍ରି ନାହିଁ।

## କୃତଜ୍ଞତା ସ୍ୱୀକାର

Rattle ପ୍ରୋଗ୍ରାମିଂ ଭାଷା ସମ୍ପ୍ରଦାୟର ଦଶନ୍ଧିର କାମ ଉପରେ ଆଧାରିତ। ଆମେ ସବୁଠାରୁ ଅଧିକ ଋଣୀ:

- **Rust**: Rattle ର ବାକ୍ୟବିନ୍ୟାସ, ପ୍ରକାର ବ୍ୟବସ୍ଥା, MIR ଓ ମୂଳ ଲାଇବ୍ରେରୀ Rust କୁ ଅନୁସରଣ କରେ, ଓ ଆମ borrow checker Polonius କୁ ଅନୁସରଣ କରେ। ଆମ pinning ଡିଜାଇନ withoutboats ଙ୍କ ଲେଖାରୁ ଆସିଛି, ବିଶେଷକରି Pinned Places (withoutboats, 2024)।
- **RustBelt ଓ ଏହାର ଉତ୍ତରାଧିକାରୀ**: ଆମ ପ୍ରୋଗ୍ରାମ ଯୁକ୍ତି Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) ଓ ଏହାର ସମ୍ପ୍ରସାରଣ (Gäher et al., OOPSLA 2026), ଓ Nola (Matsushita et al., PLDI 2025) ଉପରେ ନିର୍ମିତ।
- **ଅର୍ଥବିଜ୍ଞାନ**: ଆମ MIR ଅର୍ଥବିଜ୍ଞାନ MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) ଓ VIP (Lepigre et al., POPL 2022) ଉପରେ ନିର୍ଭର କରେ।
- **ସମାପ୍ତି ଓ ଅଚଳାବସ୍ଥା-ମୁକ୍ତି**: ଆମେ Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) ଓ Ghost Signals (Reinhard et al., CAV 2021) ଅନୁସରଣ କରୁ।
- **ସତ୍ୟାପିତ କମ୍ପାଇଲ**: ଆମ back end ପ୍ରମାଣ CompCert (Leroy, CACM 2009) ଓ Concurrent CompCert (Cuellar et al., Princeton TR 2020) ପ୍ରବନ୍ଧ, ଓ Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022) ଅନୁସରଣ କରେ।
- **କମ୍ପାଇଲର ଓ ରନଟାଇମ**: ଆମେ generics ପାଇଁ Swift ର ପଦ୍ଧତି, ଅନେକ LLVM ଅପ୍ଟିମାଇଜେସନ, Zig କମ୍ପାଇଲରର ଡାଟା-କେନ୍ଦ୍ରିକ ଡିଜାଇନ ଓ Mimalloc allocator ଡିଜାଇନ (Leijen et al., APLAS 2019) ଗ୍ରହଣ କରିଛୁ।
- **ପ୍ରକାର ଯୁକ୍ତି**: AnTT ଉଚ୍ଚ ଆଗମନାତ୍ମକ ପ୍ରକାର (Cavallo et al., POPL 2019) ସହିତ Cartesian cubical type theory (Angiuli et al., MSCS 2021) କାର୍ଯ୍ୟକାରୀ କରେ। ଏହା cooltt, redtt, Agda, ଓ András Kovács ଙ୍କ cctt ଓ smalltt ଉପରେ ନିର୍ମିତ, ଓ ଏହାର ଲାଇବ୍ରେରୀ Lean ଓ Mathlib କୁ ଅନୁସରଣ କରେ।
- **ପ୍ରୋସେସର ଓ ମେମୋରୀ ମଡେଲ**: ଆମେ x86 ପ୍ରୋସେସର ବର୍ଣ୍ଣନା କରୁଥିବା ମାନକ ଅନିର୍ଣ୍ଣାୟକ କାର୍ଯ୍ୟଗତ ଅର୍ଥବିଜ୍ଞାନ କାର୍ଯ୍ୟକାରୀ କରୁ। ନିର୍ଦ୍ଦେଶ ଅର୍ଥବିଜ୍ଞାନ Intel ଓ AMD ହସ୍ତପୁସ୍ତକ, ଓ Stratified Synthesis (Heule et al., PLDI 2016) ପରି ପର୍ଯ୍ୟବେକ୍ଷିତ ପରୀକ୍ଷା ଡାଟାର ମିଶ୍ରଣ ଉପରେ ଆଧାରିତ। ଆମେ x86-TSO ମେମୋରୀ ମଡେଲ କରୁ (Sewell et al., CACM 2010)।

ସମ୍ପୂର୍ଣ୍ଣ ତାଲିକା ପାଇଁ [Rattle ର ସମ୍ବନ୍ଧିତ କାମ](../../rattle/RELATED_WORK.md), [AnTT ସନ୍ଦର୍ଭ](../../antt/docs/sources.md) ଓ [notice](../../NOTICE) ଦେଖନ୍ତୁ।

## ଧନ୍ୟବାଦ

Open Rattle କୁ ସମର୍ଥନ କରିଥିବାରୁ ଧନ୍ୟବାଦ, [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) ଓ [Latchkey](https://latchkey.dev)।

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## ଲାଇସେନ୍ସ

Copyright 2026 Anthropic PBC

`NOTICE` କିମ୍ବା କୌଣସି ଫାଇଲ କି ଫୋଲ୍ଡରର ଲାଇସେନ୍ସ ଅନ୍ୟ କିଛି ନକହିଲେ, କୋଡ [Apache License 2.0](../../LICENSE) ଅଧୀନରେ। [`NOTICE`](../../NOTICE) ତୃତୀୟ ପକ୍ଷ କାମର ବିଜ୍ଞପ୍ତି ତାଲିକା କରେ।
