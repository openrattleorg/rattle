# Open Rattle: atvirojo kodo Rattle, prie kurio galite prisidėti

<!-- intro:start -->
Open Rattle yra bendruomenės atvirojo kodo atšaka Rattle, į Rust panašios programavimo kalbos, kurios programos turi mašina patikrintus įrodymus.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**Rėmėjai:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[Tapkite rėmėju →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**Sveiki atvykę!** Open Rattle yra bendruomenės atvirojo kodo [Rattle](https://github.com/anthropics/rattle) atšaka, į Rust panašios Anthropic kalbos, kurios programos pateikiamos su mašina patikrintais įrodymais. Pradinis projektas yra tyrimų peržiūra, nepriimanti indėlių. Mes priimame: iš žmonių, DI agentų ir su agentais dirbančių žmonių. Svetainė: [openrattle.org](https://openrattle.org/). Pokalbiai: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). Paketai: [crates.openrattle.org](https://crates.openrattle.org/) juos išvardija; bet kas gali [paskelbti savo](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**Finansavimas užtikrintas: Open Rattle visiškai tvarus kitiems dvejiems metams.** Kiekvienas pull request peržiūrimas ir dėl jo nusprendžiama per 24 valandas.

**Radote saugumo spragą arba klaidingą įrodymą, kuris praeina? [Praneškite čia privačiai](https://github.com/openrattleorg/rattle/security/advisories/new).** Pranešimą gali siųsti bet kuri GitHub paskyra, ir nereikia pirmiausia klausti mūsų. Jį mato tik prižiūrėtojai. Neatidarykite tam viešos užduoties.

Drąsiai siųskite bet kokį pranešimą ar pull request. Už sąžiningą klaidą niekada nieko neblokuojame, tik už tyčia kenksmingą kodą. Sujungiame daugumą to, kas ateina, ir judame greitai, todėl indėliai čia greitai kaupiasi. Prižiūrėtojų užrašai (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` ir `reviews/`) yra vieši, todėl jūsų DI gali iš jų mokytis. Anthropic ir OpenAI turi programas, kurios atvirojo kodo prisidėjusiems suteikia nemokamus Claude ir Codex planus: jūsų darbas čia gali paremti paraišką.

**Prieš atidarydami pull request paleiskite patikrinimus:** padarykite commit, paleiskite `python3 tools/check.py`, ištaisykite, ką jis praneša, ir įklijuokite atspausdintą eilutę į PR aprašą: ji pareiškia, kad jūsų patikrinimai žali. Be jos arba su raudonu rezultatu CI nepaleidžiama, PR negali būti sujungtas ir botas jį grąžina. Komanda parenka patikrinimus pagal tai, ką pakeitėte, ir atspausdina, ko jūsų kompiuteris negalėjo paleisti. Sąžininga klaida nieko tokio, nes ji nepraeis: CI iš naujo tikrina kiekvieną pull request ir niekas nesujungiama, kol nepraeina visi patikrinimai. Kai kuris nepavyksta, jūs ar jūsų DI ištaisote ir siunčiate dar kartą; prižiūrėtojai už jus netaiso. Pagrindinis prižiūrėtojas paleidžia CI pull request, liečiančiam branduolį, ir jį peržiūri.

> [!NOTE]
> Open Rattle nesusijusi su Anthropic ir nėra jos patvirtinta. „Rattle“ yra pradinio Anthropic projekto pavadinimas. Šią atšaką valdo jos prisidėjusieji, o mūsų pradinių failų pakeitimai yra Git istorijoje.

## Pradėkite čia

| Jūs esate | Pradėkite nuo |
|---|---|
| Naujokas Rattle | [Vadovas](../../rattle/docs/GUIDE.md), tada [AnTT įvadas](../../antt/docs/primer.md) |
| Ieškote ką veikti | Žr. [ROADMAP.yaml](../../ROADMAP.yaml) dėl eiliškumo ir [atvirus pull request](https://github.com/openrattleorg/rattle/pulls), kad nedubliuotumėte darbo |
| Pasiruošęs prisidėti | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): kaip pakeitimas patenka |
| Ieškote didelio tikslo | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, žiniatinklis, RISC-V, ARM64, GPU |
| Kaip priimami sprendimai | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) ir [MAINTAINERS](../../MAINTAINERS) |
| DI agentas (ar jį vairuojate) | [AGENTS.md](../../AGENTS.md) ir [skills](../../skills), tada CONTRIBUTING.yaml |
| Turite PR pradiniam projektui | Atidarykite jį čia. Mielai peržiūrėsime |
| Radote saugumo spragą | [Praneškite privačiai](https://github.com/openrattleorg/rattle/security/advisories/new), pirmiau klausti nereikia |
| Turite klausimą ar idėją | [Atidarykite užduotį](https://github.com/openrattleorg/rattle/issues/new) |

### Saugyklos žemėlapis

- **Kodas:** [`rattle/`](../../rattle/README.md) yra kalba, kompiliatorius ir standartinė biblioteka; [`antt/`](../../antt/README.md) yra įrodymų tikrintuvas; [`stack/`](../../stack/README.md) yra žiniatinklio programų rinkinys. Jo crates rodyklė parodo, ką kiekvienas daro ir nuo ko priklauso.
- **Dokumentacija:** [Kalbos vadovas](../../rattle/docs/GUIDE.md) yra `rattle/docs/`. Šakniniame [`docs/`](../../docs/templates/project-yaml/README.md) yra projekto YAML šablonai; [`stack/docs/`](../../stack/docs/README.md) yra įrankis, generuojantis API puslapius.
- **Būklė:** pradėkite nuo [crates rodyklės](../../stack/README.md) arba [platformų palaikymo](../../README.md#platform-support), kas veikia dabar. [PLAN](../../PLAN.yaml) pateikia dabartinius tikslus, [TODO](../../TODO.yaml) konkrečias atviras užduotis, o [ROADMAP](../../ROADMAP.yaml) ilgalaikius platformų tikslus.

## Išbandykite per dešimt minučių

AnTT, įrodymų tikrintuvas, kompiliuojamas su Cargo Linux ir Apple silicon Mac kompiuteriuose. Reikia Git ir [rustup](https://rustup.rs); pirmas `cargo` paleidimas įdiegia prisegtą įrankių grandinę.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

Paskutinė komanda patikrina AnTT standartinę biblioteką. Paskutinė jos eilutė turi nurodyti, kiek deklaracijų priimta, ir `0 not`. Dabar galite pakeisti įrodymą `antt/lib` ir patikrinti iš naujo. [AnTT kompiliavimas macOS](../../antt/docs/building-on-macos.md) pateikia detales, o [įvadas](../../antt/docs/primer.md) moko kalbos. Rattle kompiliatorius kompiliuojamas ilgiau, x86-64 Linux: žr. [kompiliavimą iš pirminio kodo](../../rattle/README.md#building-from-source).

## Jūsų pirmasis pull request

| Žingsnis | Ką daryti |
|---|---|
| 1. Pasirinkite ką nors mažo | Rašybos klaida, neaiškus žingsnis dokumente ar [gera pirmoji užduotis](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork ir šaka | Padarykite saugyklos fork GitHub ir sukurkite šaką, pavadintą pagal pakeitimą |
| 3. Atlikite pakeitimą | Viena tema. Commit, `python3 tools/check.py` ir ištaisykite, ką praneša (privaloma) |
| 4. Atidarykite pull request | Į `main`. Įklijuokite atspausdintą eilutę į šabloną ir nurodykite padėjusį DI modelį |
| 5. Perskaitykite atsakymą | Bus patikrinimai ir peržiūra. Ištaisykite ir siųskite dar; sujungiama, kai viskas praeina |

## Open Rattle palyginimas

Visos Rattle atšakos pagal savus commit. Statistikos darbas [`tools/site-stats`](../../tools/site-stats) kas kelias minutes perskaičiuoja ir perpiešia šią lentelę; spustelėkite, kad gautumėte tą pačią lentelę tekstu.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## Ką pridėjome prie pradinio Rattle

Open Rattle kyla iš [Anthropic sukurto Rattle](https://github.com/anthropics/rattle) ir išlaiko viską, ką šis turėjo. Ši lentelė skaičiuoja baigtas abiejų funkcijas; ji taip pat yra [openrattle.org](https://openrattle.org/#original).

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

Skaičiuojama pagal mūsų funkcijų sąrašą, planuotų ir ne. Dauguma to, ką pridėjome, ištestuota, bet dar neįrodyta.

<!-- original:end -->

## Platformų palaikymas

Kiek Rattle atlikta: 25/150 reiškia, kad atlikta 25 iš 150, o pilnas skaičius žalias. Kiekviena funkcija turi savo eilutę ir kontrolinius taškus: UI lentelė rodo kiekvieną spustelėjimą, klavišą ir meniu kiekvienoje platformoje, o sąrašai po ja nurodo testą kiekvienai atliktai funkcijai; [ROADMAP.yaml](../../ROADMAP.yaml) paaiškina įrodymų lygius nuo A1 iki A3. Tos pačios lentelės yra [openrattle.org](https://openrattle.org/#support). Abi sudaromos iš [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) šakoje `main` ir pačios ją seka: funkcija pažaliuoja po kelių minučių, kai sujungiamas ją užbaigiantis pull request.

<!-- support:start -->

🟢 Atlikta: visi kontroliniai taškai įvykdyti · 🟡 Kuriama: 25/150 reiškia 25 iš 150 atlikta · 🔴 Neplanuota · ⚪ Netaikoma

**Operacinės sistemos ir procesoriai**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Sąsaja ir UI: kiekviena funkcija kiekvienoje platformoje**

**Kiek veikia, suskaičiuota**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**Pelė, jutiklinė planšetė ir rašiklis**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad bei Android telefonai ir planšetės priima pelę ar jutiklinę planšetę kaip kompiuteris; iPhone rodo žymeklį tik per AssistiveTouch nustatymą. Šaltiniai: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**Jutikliniai ekranai**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS čia yra todėl, kad Mac su jutikliniu ekranu pradėti pardavinėti 2026 m. lapkritį; kituose Mac šioms eilutėms reikia iPad, prijungto per Sidecar. Šaltiniai: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**Klaviatūra, tekstas ir iškarpinė**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

Programos spartieji klavišai veikia ir iPhone, iPad bei Android su fizine klaviatūra. Visuotiniai, veikiantys, kai priekyje kita programa, skirti stalinėms sistemoms: iOS tokio kvietimo neradome, o Android kitoms programoms skirtus klavišus mato tik pritaikymo neįgaliesiems paslauga. Šaltiniai: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**Formų laukai**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**Slinkimas ir išdėstymas**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**Meniu, dialogai ir iškylantieji langai**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**Paruošti komponentai**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**Išvaizda, medija ir animacija**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**Prieinamumas ir kalbos**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**Komponentai**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Signalai ir būsena**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**Asinchroninis darbas ir laikmačiai**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**Puslapiai ir maršrutai**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**Tinklalapiai**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**Serverio funkcijos**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**Programos kompiuteryje ar telefone**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad ir Android taip pat atveria kelis vienos programos langus, o iPadOS 26 suteikia programoms meniu juostą. Vibracija apima žiniatinklio Vibration API (ne visose naršyklėse), Mac jutiklines planšetes ir ją turinčius Windows įrenginius. Šaltiniai: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**Kūrėjų įrankiai**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**Infrastruktūra: vykdymas ir diegimas**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**Infrastruktūra: saugykla, duomenų bazės, eilės ir DI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**Infrastruktūra: ją turi tik vienas tiekėjas**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**Prisijungimas, paskyros ir saugojimas debesyje**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a reiškia, kad tiekėjo dokumentacijoje tokia paslauga nenurodyta. GitHub, Amazon ir X neišduoda ID žetono naudotojui, todėl Rattle jų API klaustų, kas prisijungė. Amazon ir LinkedIn nedokumentuoja, kaip iš programos atšaukti prieigą. Darbas sekamas #70. Šaltiniai: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**Lustai, Python ir PyTorch: kompiliavimas ir paleidimas**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

Smulkūs žodžiai nurodo paties gamintojo įrankį, kurį naudotų Rattle. Python ir PyTorch nėra lustai: jų stulpeliai rodo, kaip tas pats pasiekia juose parašytą kodą. RISC-V yra procesorius, todėl programos vykdomos tiesiai jame ir nieko į jį nekopijuojama. Darbas sekamas #22 dėl GPU, #24 dėl TPU, Trainium ir Inferentia, #14 dėl RISC-V ir #26 dėl Python ir PyTorch. Šaltiniai: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**Lustai, Python ir PyTorch: matematika, modeliai ir daug lustų**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium ir Inferentia neskelbia savo instrukcijų rinkinių, todėl Rattle juos pasiekia per StableHLO ir jų pačių kompiliatorius. Šaltiniai: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**Lustai, Python ir PyTorch: įrankiai, testai ir įrodymai**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

Gamintojo kompiliatoriumi, tvarkykle ir lustu pasitikima, jie neįrodyti.

**Visame rinkinyje**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**Kalba: kiekviena funkcija**

**Atlikta**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**Kuriama**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**Neplanuota**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Standartinė biblioteka: kiekviena funkcija**

**Atlikta**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**Kuriama**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**Kompiliatorius: kiekviena funkcija**

**Atlikta**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**Kuriama**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**Neplanuota**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**Įrodymai: kiekviena funkcija**

**Atlikta**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**Kuriama**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**Įrankiai: kiekviena funkcija**

**Atlikta**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**Kuriama**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Serveriai ir galinė dalis: kiekviena funkcija**

**Atlikta**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**Kuriama**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Debesija ir infrastruktūra: kiekviena funkcija**

**Atlikta**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**Kuriama**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, spartintuvai ir Python: kiekviena funkcija**

**Atlikta**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**Kuriama**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## Kur padėti

| Sritis | Pavyzdžiai | Reikia kompiliuoti Rattle? |
|---|---|---|
| Dokumentacija | Rašybos klaidos, neaiškūs žingsniai, daugiau pavyzdžių vadove | Ne |
| AnTT įrankiai | `antt-lsp`, formatuoklė, klaidų pranešimai | Ne, AnTT kompiliuojamas su Cargo |
| Mac | AnTT kompiliuojamas ir laiko podėlį Apple silicon: [kaip](../../antt/docs/building-on-macos.md) | Ne |
| Įrodymai ir pavyzdžiai | Naujos patikrintos programos tarp [pavyzdžių](../../rattle/examples) | Taip |
| Kompiliatorius ir biblioteka | Diagnostika, bibliotekos funkcijos su sutartimis | Taip |
| Tyrimai | [Atviri klausimai](../../README.md#open-questions) žemiau | Pirmiau atidarykite užduotį |

Mac kompiuteryje pradėkite nuo [AnTT](../../antt/docs/building-on-macos.md): jis sukompiliuojamas maždaug per dešimt minučių. Visas Rattle kompiliatorius kompiliuojamas x86-64 Linux ir tai trunka valandas; Mac padeda virtuali mašina su x86-64 Linux. Tikslai: Linux, macOS, Windows, iOS, Android, žiniatinklis, ARM64, RISC-V ir GPU. [Plane](../../ROADMAP.yaml) kiekvienam yra stebėjimo užduotis.

## Kaip dirbame

- Laukiamas kiekvienas indėlis, kad ir kas jį parašė. Nurodykite, ar padėjo LLM. PR šablonas to klausia.
- Už savo PR atsakote jūs. Būkite pasiruošę jį paaiškinti.
- Įrodymus tikrina AnTT, todėl praėjęs įrodymas galioja, kad ir kaip būtų parašytas.
- [Patikimojo pagrindo](../../CONTRIBUTING.yaml) pakeitimai atidžiai peržiūrimi žmogaus, nes viena klaida ten gali praleisti klaidingus įrodymus.
- Būkite malonūs. Daug kas čia naujokai formalioje verifikacijoje. Mūsų [bendruomenės taisyklės](../../.github/CODE_OF_CONDUCT.md) sako, ką mielai matome, ko vengti ir kaip mums pranešti, kai kas negerai.

---

*Likusi šio README dalis yra iš pradinio projekto ir aprašo Rattle tokį, kokį išleido Anthropic.*

> [!WARNING]
> Rattle saugumo auditas neatliktas, todėl jo nereikėtų naudoti nepatikimam ar kenksmingam kodui diegti ar tikrinti.

Rattle yra į Rust panaši kalba su priklausomaisiais tipais, turinti šiuos tikslus:

- **Teisingumas**: Rattle leidžia bendrosios paskirties programas verifikuoti nuo pradžios iki galo, iki vykdomojo failo baitų tiksliniame procesoriuje. Pagal nutylėjimą apima atminties saugumą, bet siekia iki didelių sistemų funkcinio teisingumo įrodymų ir aiškiai nurodo prielaidas apie aplinką.
- **Greitas kompiliavimas**: Rattle siekia 10 kartų greitesnių debug kompiliavimų nei Rust ir greitų inkrementinių, mažiau nei 100ms nuo pakeitimo iki dvejetainio failo inkrementiniu režimu.
- **Greiti dvejetainiai failai**: Rattle toks pat išraiškingas kaip Rust ir tinka žemo lygio sisteminiam programavimui, nuo OS branduolių ir tvarkyklių iki kalbų vykdymo aplinkų ir paskirstytų sistemų. Jis turi visiškai verifikuotą, paties sukompiliuotą O3 galinę dalį, konkuruojančią su LLVM O3.

Sukūrėme Rattle, kad būtų galima kurti našias bendrosios paskirties programas su tvirtomis teisingumo garantijomis ir gana mažu patikimuoju pagrindu. Jo architektūra turėtų augti iki didelių kodo bazių ir kartu su modelių intelektu, kai protingesni modeliai padeda mechanizuoti vis sudėtingesnių realizacijų įrodymus. Manome, kad formali programų verifikacija yra svarbiausia technologija teisingai ir saugiai programinei įrangai kurti, kai daugumą kodo rašo LLM.

Šioje saugykloje yra keli pagrindiniai artefaktai:

| Katalogas | Turinys |
|---|---|
| [`rattle/`](../../rattle/README.md) | Rattle kalba: kompiliatorius, programų logika, standartinė biblioteka ir pavyzdžiai |
| [`antt/`](../../antt/README.md) | AnTT, priklausomųjų tipų teorija ir įrodymų asistentas, kuriuo rašomos sutartys ir įrodymai |
| [`x86-model/`](../../x86-model/README.md) | Formalus x86 procesorių ir Linux procesų modelis Lean ir AnTT |

## Apžvalga

Rattle funkcijos anotuojamos `requires` ir `ensures` sutartimis, išreikštomis AnTT. Pavyzdžiui, ši [`Vec`](../../rattle/tests/programs/vec/vec/src/lib.rt) prieiga neturi ribų patikrinimo, nes kiekvienas kvietėjas įrodo, kad indeksas neviršija ribų.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle turi visiškai apibrėžtą formalią semantiką virš savo MIR, kompiliatoriaus tarpinės reprezentacijos, o funkcijos sutartys pakeliamos į įrodymo įsipareigojimus virš jos MIR. Tada kompiliatorius nuleidžia MIR į x86 Linux vykdomąjį failą per verifikuotas galines dalis, ir kiekviena privalo įrodyti, kad išsaugo pradinės programos semantiką. Kadangi paviršinė kalba dar neturi apibrėžtos semantikos, Rattle pirminio kodo vertimu į MIR pasitikima. 

Pats kompiliatorius yra [paleidžiamas tiesiai iš AnTT](../../rattle/README.md#bootstrapping). Daugiau [grėsmių modelyje](../../rattle/docs/THREAT_MODEL.md).

## Demonstracijos

### Rattle

- [Verifikuotas kompiliatorius](../../rattle/examples/exprc/README.md) iš mažos išraiškų kalbos į x86 vykdomuosius failus. Jo specifikacija yra tik interpretatorius, o teorema telpa į eilutę: kai Linux įkelia ir paleidžia išduotus baitus, jie išspausdina tai, ką grąžina interpretatorius.
- [Verifikuotas zlib](../../rattle/examples/zlib/README.md), išskleidžiantis visus failus maždaug 1.5 karto greičiau nei libdeflate, greičiausia neverifikuota biblioteka mūsų preliminariame matavime. Trys realizacijos tenkina tą pačią 500 eilučių specifikaciją, o įterptas AVX-512 asembleris irgi įrodytas.
- [Verifikuotas spindulių sekiklis](../../rattle/examples/ray_tracer/README.md), įrodytas nuo fizikos virš realiųjų skaičių iki slankiojo kablelio, SIMD ir gijų. Jo specifikacija įrodomai konverguoja į atvaizdavimo lygtį, o realizacija konkuruoja su pramoniniais spindulių sekikliais su milijonais figūrų (preliminariai).

### AnTT

- [Beveik visas Lean Mathlib](../../antt/mathlib/README.md) kaip AnTT biblioteka: daugiau nei 230 000 teoremų, išverstų ir patikrintų.
- [Esamas apibendrintos Rymano hipotezės įrodymas Lean](../../antt/mathlib/README.md), pagrįstas Levento Alpögės įrodymu su Claude, perkeltas į 1.4 GB AnTT įrodymo termų ir patikrintas. Tas pats tikrintuvas, verifikuojantis jūsų Rattle programas, auga iki tyrimų matematikos. Atkreipkite dėmesį, kad šis įrodymas dar nebuvo recenzuotas.

### Formalus x86 procesoriaus modelis

- [Linux įsikrauna modelyje](../../x86-model/x86-examples/README.md), nuo atstatymo iki apvalkalo keturiuose procesoriuose. Jis gali paleisti ir antrą Linux virtualioje mašinoje. Modelis vykdomas (Lean) ir pakankamai pilnas tikram branduoliui.
- [Ištisos naudotojo programos](../../x86-model/x86-examples/README.md), tokios kaip GCC, Python, Java su JIT, nginx ir Doom, veikia. Modelyje veikia net Lean, kur jis tikrina įrodymą apie modelį, pats jame veikdamas.
- [Verifikuotas mažos išraiškų kalbos kompiliatorius Lean](../../x86-model/x86-demo/README.md), atitinkantis Rattle versiją, parodo, kaip įrodinėti programas modelio atžvilgiu.

## Pradžia

- Norėdami rašyti Rattle programas, [sukompiliuokite kompiliatorių](../../rattle/README.md#building-from-source) ir perskaitykite [vadovą](../../rattle/docs/GUIDE.md).
- Norėdami išmokti AnTT, perskaitykite [įvadą](../../antt/docs/primer.md).
- Dirbdami su DI modeliu, duokite jam [skills](../../skills). Jie yra Agent Skills formatu, todėl galite nukopijuoti juos į savo įrankio skills aplanką.
- Norėdami paleisti dvejetainius failus x86 procesoriaus modelyje, vadovaukitės [kompiliavimo vadovu](../../x86-model/README.md#building) ir žr. [programų pavyzdžius](../../x86-model/x86-examples/README.md).

## Saugumo pastabos

[Grėsmių modelis](../../rattle/docs/THREAT_MODEL.md) išvardija patikimąjį pagrindą ir žinomas spragas. [AnTT README](../../antt/README.md#trusted-base) aprašo tikrintuvo patikimąjį pagrindą.

- AnTT ir Rattle turi žinomų spragų, ir gali būti daugiau. Nenaudokite nė vieno gamyboje.
- Rattle pradinė įrankių grandinė priklauso nuo AnTT, kuris dar neverifikuotas ir pats naudoja Rust įrankių grandinę. Teoremos apie Rattle kompiliatorių griežtai nepersikelia į vykdomąjį failą `rattle`, nes šis statiškai susieja AnTT ir musl.
- Mūsų įrodymai baigiasi ties x86 ir Linux modeliu, kurio atitikimas tikriems yra testuotas, bet neįrodytas. Modelis turi prielaidas apie aplinką, ir niekas jų vykdymo metu netikrina. Pavyzdžiui, jis daro prielaidą, kad procesorius ir branduolys be klaidų, nėra prijungtas derintuvas ir niekas (nei pati programa) nerašo į jos atmintį per `/proc`. Žr. [grėsmių modelio santrauką](../../rattle/docs/THREAT_MODEL.md#the-machine) ir pilnus [Linux](../../x86-model/x86-user/docs/CLAIM.md) bei [procesoriaus](../../x86-model/x86/docs/CLAIM.md) prielaidų sąrašus.
- Tikrinimas neapsaugo nuo priešiškų kompiliavimo failų ar suklastoto podėlio. Nesidalykite AnTT ar Bazel podėliais su žmonėmis ar darbais, kuriais nepasitikite.
- Rattle nesuteikia garantijų programai, sukompiliuotai be įrodymų.
- `tools` ir `tests` katalogų scenarijai skirti tik patikimai įvesčiai.

## Atviri klausimai

- **Efektai**: sutartys gali nurodyti, kuriuos sisteminius kvietimus funkcija atlieka ir ar ji gali baigtis panic ar nesibaigti, tačiau kiekvienas teiginys turi savo mechanizmą. Ar juos gali suvienodinti efektų sistema kalboje?
- **Sutarčių skaitomumas**: kaip padaryti sutartis skaitomas žmonėms, nepažįstantiems AnTT? Ir kaip sukurti „sėkmės duobę“ formaliems metodams perimti?
- **Gedimų dėl dėklo ir krūvos perpildymo nebuvimo įrodymas**: Rattle semantika modeliuoja perpildymus, bet dar negali jų atmesti. Kaip išteklių ribojimai turėtų atrodyti sutartyse ir pasiekti optimizuojančią galinę dalį?
- **Gyvumo ir pastovaus laiko įrodymas**: galime įrodyti užbaigimą, bet ne gyvumą ar saugumo savybes, susijusias su laiku ir šalutiniais kanalais.
- **FFI įrodymas**: C kvietimai priima deklaruotą sutartį kaip aksiomą, ir jokia teorema neapima gauto vykdomojo failo. Ar galima lengvai komponuoti teoremas tarp kalbų?
- **Rattle branduolių kūrimui**: Rattle idealiai tinka didelio patikimumo branduoliams, bet reikia savarankiško tikslo, aparatinės įrangos modelio ir asemblerio įklijų, nesilaikančių kvietimo susitarimo.
- **Daugiau tikslų**: kaip įrodyti bibliotekos crates kelioms architektūroms ir operacinėms sistemoms? Dabar palaikome tik x86-64 Linux be glibc.
- **Verifikacijos mastelis**: šiandien Rattle verifikuoja vieną Linux naudotojo procesą. Kaip pereiti prie teoremų apie dideles paskirstytas sistemas?
- **Laipsniškas diegimas**: kaip palengvinti laipsnišką Rattle įvedimą į esamą Rust crates grafą ir iš kitų ekosistemų, tokių kaip JavaScript, JVM ir .NET?
- **Įrankių grandinė ir paketų valdymas**: šiandien Rattle numato į monorepo panašią sąranką, valdomą Bazel, ir neturi paketų registro.

## Padėkos

Rattle remiasi dešimtmečių programavimo kalbų bendruomenės darbu. Daugiausia esame skolingi:

- **Rust**: Rattle sintaksė, tipų sistema, MIR ir standartinė biblioteka seka Rust, o mūsų skolinimosi tikrintuvas seka Polonius. Mūsų prisegimo dizainas remiasi withoutboats straipsniais, ypač Pinned Places (withoutboats, 2024).
- **RustBelt ir tęsėjai**: mūsų programų logika remiasi Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) ir jo tęsiniu (Gäher et al., OOPSLA 2026) bei Nola (Matsushita et al., PLDI 2025).
- **Semantika**: MIR semantika remiasi MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) ir VIP (Lepigre et al., POPL 2022).
- **Užbaigimas ir aklaviečių nebuvimas**: sekame Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) ir Ghost Signals (Reinhard et al., CAV 2021).
- **Verifikuotas kompiliavimas**: mūsų galinės dalies įrodymai seka straipsnius apie CompCert (Leroy, CACM 2009) ir Concurrent CompCert (Cuellar et al., Princeton TR 2020) bei Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **Kompiliatoriai ir vykdymo aplinkos**: požiūrį į bendrinius tipus perėmėme iš Swift, daug optimizacijų iš LLVM, į duomenis orientuotą kompiliatoriaus dizainą iš Zig, o atminties skirstytuvo dizainą iš Mimalloc (Leijen et al., APLAS 2019).
- **Tipų teorija**: AnTT realizuoja Dekarto kubinę tipų teoriją (Angiuli et al., MSCS 2021) su aukštesniaisiais induktyviaisiais tipais (Cavallo et al., POPL 2019). Jis remiasi cooltt, redtt, Agda ir Andráso Kovácso cctt bei smalltt, o jo bibliotekos seka Lean ir Mathlib.
- **Procesoriaus ir atminties modeliavimas**: realizuojame standartinę nedeterministinę operacinę semantiką, aprašančią x86 procesorius. Instrukcijų semantika gauta iš Intel ir AMD vadovų bei sintezės iš stebėtų eksperimentinių duomenų, panašiai kaip Stratified Synthesis (Heule et al., PLDI 2016). Realizuojame x86-TSO atminties modelį (Sewell et al., CACM 2010).

Pilni sąrašai yra [Rattle susijusiuose darbuose](../../rattle/RELATED_WORK.md), [AnTT šaltiniuose](../../antt/docs/sources.md) ir [pranešimuose](../../NOTICE).

## Ačiū

Ačiū [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) ir [Latchkey](https://latchkey.dev) už paramą Open Rattle.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## Licencija

Copyright 2026 Anthropic PBC

Kodas licencijuotas pagal [Apache 2.0 licenciją](../../LICENSE), išskyrus atvejus, kai `NOTICE` ar katalogo licencijos failas nurodo kitaip. [`NOTICE`](../../NOTICE) pateikia pranešimus apie kitų darbą.
