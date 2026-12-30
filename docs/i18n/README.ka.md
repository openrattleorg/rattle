# Open Rattle: ღია კოდის Rattle, რომელშიც წვლილის შეტანა შეგიძლიათ

<!-- intro:start -->
Open Rattle არის Rattle-ის ღია კოდის საზოგადოებრივი fork; Rattle არის Rust-ის მსგავსი პროგრამირების ენა, რომლის პროგრამებს მანქანურად შემოწმებული დამტკიცებები ახლავს.
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**სპონსორები:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[გახდით სპონსორი →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**მოგესალმებით!** Open Rattle არის [Rattle](https://github.com/anthropics/rattle)-ის ღია კოდის საზოგადოებრივი fork; Rattle არის Anthropic-ის Rust-ის მსგავსი ენა, რომლის პროგრამებს მანქანურად შემოწმებული დამტკიცებები მოჰყვება. Upstream არის research preview, რომელიც წვლილს არ იღებს. აქ ჩვენ ვიღებთ: ადამიანებისგან, AI აგენტებისგან და აგენტებთან მომუშავე ადამიანებისგან. ვებსაიტი: [openrattle.org](https://openrattle.org/). ჩატი: [Discord](https://discord.gg/gbQxNXMdR2). Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/). პაკეტები: [crates.openrattle.org](https://crates.openrattle.org/) ჩამოთვლის მათ; ნებისმიერს შეუძლია [გამოქვეყნება](../../stack/cargo-rattle/GUIDE.md#publish-a-package).

**დაფინანსება უზრუნველყოფილია: Open Rattle სრულად მდგრადია მომდევნო ორი წლის განმავლობაში.** ყველა pull request მოწმდება და 24 საათში იღებს გადაწყვეტილებას.

**იპოვეთ უსაფრთხოების ხვრელი ან ყალბი დამტკიცება, რომელიც გადის? [აქ შეგვატყობინეთ პირადად](https://github.com/openrattleorg/rattle/security/advisories/new).** გაგზავნა შეუძლია ნებისმიერ GitHub ანგარიშს, წინასწარ ნებართვის თხოვნა საჭირო არ არის. მხოლოდ maintainer-ები ხედავენ. გთხოვთ, ამისთვის საჯარო issue არ გახსნათ.

თავისუფლად გამოგზავნეთ ნებისმიერი issue ან pull request. პატიოსანი შეცდომისთვის არავის ვბლოკავთ, მხოლოდ განზრახ მავნე კოდისთვის. შემოსულის უმეტესობას ვაერთებთ და სწრაფად ვმოძრაობთ, ამიტომ წვლილი აქ სწრაფად გროვდება. Maintainer-ების საკუთარი ჩანაწერები (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml` და `reviews/`) საჯაროა, ასე რომ თქვენს AI-ს შეუძლია მათგან ისწავლოს. Anthropic-სა და OpenAI-ს აქვთ პროგრამები, რომლებიც ღია კოდის მონაწილეებს უფასო Claude და Codex გეგმებს აძლევს: აქ შესრულებული ნამუშევარი თქვენს განაცხადს გაამყარებს.

**pull request-ის გახსნამდე გაუშვით შემოწმებები:** გააკეთეთ commit, გაუშვით `python3 tools/check.py`, გაასწორეთ რასაც აჩვენებს და მის მიერ დაბეჭდილი ხაზი ჩასვით PR-ის აღწერაში: ის აცხადებს, რომ თქვენი შემოწმებები მწვანეა. მის გარეშე ან წითელი პასუხით CI არ იწყება, PR ვერ შეერთდება და ბოტი უკან დაგიბრუნებთ. ბრძანება ირჩევს შემოწმებებს თქვენი ცვლილებების მიხედვით და ჩამოთვლის, რისი გაშვება ვერ შეძლო თქვენმა მანქანამ. პატიოსანი შეცდომა ნორმალურია, რადგან ვერ გაივლის: CI ყველა pull request-ს ხელახლა ამოწმებს და არაფერი ერწყმის, სანამ ყველა შემოწმება არ გაივლის. როცა რომელიმე ჩავარდება, თქვენ ან თქვენი AI ასწორებს და ხელახლა აგზავნის; maintainer-ები თქვენ ნაცვლად არ ასწორებენ. Core maintainer იწყებს CI-ს pull request-ზე, რომელიც core-ს ეხება, და განიხილავს მას.

> [!NOTE]
> Open Rattle არ არის დაკავშირებული Anthropic-თან და არც მის მიერაა მოწონებული. "Rattle" არის Anthropic-ის upstream პროექტის სახელი. ამ fork-ს მისი კონტრიბუტორები მართავენ და upstream ფაილებში ჩვენი ცვლილებები Git-ის ისტორიაშია.

## დაიწყეთ აქედან

| თქვენ ხართ | დაიწყეთ |
|---|---|
| ახალი Rattle-ში | [სახელმძღვანელო](../../rattle/docs/GUIDE.md), შემდეგ [AnTT primer](../../antt/docs/primer.md) |
| ეძებთ საქმეს | ნახეთ [ROADMAP.yaml](../../ROADMAP.yaml) თანმიმდევრობისთვის და [ღია pull request-ები](https://github.com/openrattleorg/rattle/pulls), რომ სამუშაო არ გაიმეოროთ |
| მზად ხართ წვლილისთვის | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): როგორ შედის ცვლილება |
| ეძებთ დიდ მიზანს | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, ვები, RISC-V, ARM64, GPU |
| როგორ მიიღება გადაწყვეტილებები | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) და [MAINTAINERS](../../MAINTAINERS) |
| AI აგენტი (ან მართავთ მას) | [AGENTS.md](../../AGENTS.md) და [skills](../../skills), შემდეგ CONTRIBUTING.yaml |
| გაქვთ PR upstream-ში | გახსენით აქ. სიამოვნებით განვიხილავთ |
| იპოვეთ უსაფრთხოების ხვრელი | [შეგვატყობინეთ პირადად](https://github.com/openrattleorg/rattle/security/advisories/new), წინასწარ კითხვა საჭირო არ არის |
| გაქვთ კითხვა ან იდეა | [გახსენით issue](https://github.com/openrattleorg/rattle/issues/new) |

### რეპოზიტორიის რუკა

- **კოდი:** [`rattle/`](../../rattle/README.md) შეიცავს ენას, კომპილატორსა და standard library-ს; [`antt/`](../../antt/README.md) არის proof checker; [`stack/`](../../stack/README.md) არის ვებ აპლიკაციის stack. მისი crate-ების ინდექსი აჩვენებს, რას აკეთებს თითოეული crate და რაზეა დამოკიდებული.
- **დოკუმენტაცია:** [ენის სახელმძღვანელო](../../rattle/docs/GUIDE.md) მდებარეობს `rattle/docs/`-ში. ძირეული [`docs/`](../../docs/templates/project-yaml/README.md) შეიცავს პროექტის YAML შაბლონებს; [`stack/docs/`](../../stack/docs/README.md) არის ხელსაწყო, რომელიც API გვერდებს აგენერირებს.
- **სტატუსი:** დაიწყეთ [crate-ების ინდექსით](../../stack/README.md) ან [პლატფორმების მხარდაჭერით](../../README.md#platform-support), რომ ნახოთ, რა მუშაობს ახლა. [PLAN](../../PLAN.yaml) ჩამოთვლის მიმდინარე მიზნებს, [TODO](../../TODO.yaml) კონკრეტულ ღია ამოცანებს, ხოლო [ROADMAP](../../ROADMAP.yaml) ასახავს გრძელვადიან პლატფორმულ სამიზნეებს.

## სცადეთ ათ წუთში

AnTT, დამტკიცების შემმოწმებელი, იგება Cargo-თი Linux-ზე და Apple silicon Mac-ებზე. საჭიროა Git და [rustup](https://rustup.rs); პირველი `cargo` გაშვება დააინსტალირებს მიბმულ toolchain-ს.

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

ბოლო ბრძანება ამოწმებს AnTT-ის standard library-ს. მისმა ბოლო ხაზმა უნდა თქვას, რამდენი დეკლარაცია იქნა მიღებული, და `0 not`. ახლა შეგიძლიათ შეცვალოთ დამტკიცება `antt/lib`-ში და ხელახლა შეამოწმოთ. დეტალები იხილეთ [AnTT-ის აგება macOS-ზე](../../antt/docs/building-on-macos.md)-ში, ხოლო [primer](../../antt/docs/primer.md) ენას გასწავლით. Rattle კომპილატორის აგება უფრო ხანგრძლივია, x86-64 Linux-ზე: ნახეთ [აგება წყაროდან](../../rattle/README.md#building-from-source).

## თქვენი პირველი pull request

| ნაბიჯი | რა გააკეთოთ |
|---|---|
| 1. აირჩიეთ ერთი პატარა რამ | ბეჭდვითი შეცდომა, გაურკვეველი ნაბიჯი დოკუმენტში ან [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork და branch | გააკეთეთ ამ რეპოზიტორიის fork GitHub-ზე და შექმენით ცვლილების სახელის branch |
| 3. შეიტანეთ ცვლილება | ერთი თემა. გააკეთეთ commit, გაუშვით `python3 tools/check.py` და გაასწორეთ რასაც აჩვენებს (სავალდებულოა) |
| 4. გახსენით pull request | `main`-ში. ბრძანების დაბეჭდილი ხაზი ჩასვით შაბლონში და მიუთითეთ, რომელი AI მოდელი დაგეხმარათ, თუ ასეთი იყო |
| 5. წაიკითხეთ პასუხი | ბრუნდება შემოწმებები და განხილვა. გაასწორეთ ნაპოვნი და ხელახლა გაგზავნეთ; ერწყმის, როცა ყველა შემოწმება გაივლის |

## როგორ შეედრება Open Rattle

Rattle-ის ყველა fork, დალაგებული საკუთარი commit-ების მიხედვით. [`tools/site-stats`](../../tools/site-stats)-ის stats job რამდენიმე წუთში ერთხელ ხელახლა ითვლის და ამ ცხრილს თავიდან ხატავს; დააწკაპუნეთ, რომ იგივე ცხრილი ტექსტად ნახოთ.

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## რა დავამატეთ ორიგინალ Rattle-ს

Open Rattle იწყება [Anthropic-ის Rattle](https://github.com/anthropics/rattle)-დან და ინარჩუნებს ყველაფერს, რაც მას ჰქონდა. ეს ცხრილი ორივეს დასრულებულ ფუნქციებს ითვლის; ცხრილი ასევეა [openrattle.org](https://openrattle.org/#original)-ზე.

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

დათვლილია ჩვენი საკუთარი ფუნქციების სიით, დაგეგმილი თუ არა. ჩვენი დამატებების უმეტესობა ტესტირებულია, ჯერ არ არის დამტკიცებული.

<!-- original:end -->

## პლატფორმების მხარდაჭერა

Rattle-ის რა ნაწილია შესრულებული, დათვლილი: 25/150 ნიშნავს, რომ 150-დან 25 შესრულებულია, ხოლო სრული რაოდენობა მწვანეა. ყველა ფუნქციას თავისი სტრიქონი და საკონტროლო წერტილები აქვს: UI ცხრილი აჩვენებს თითოეულ დაწკაპუნებას, კლავიშსა და მენიუს თითოეულ პლატფორმაზე, ხოლო მის ქვემოთ სიები ასახელებს ტესტს ყოველი დასრულებული ფუნქციის უკან; [ROADMAP.yaml](../../ROADMAP.yaml) ხსნის დამტკიცების დონეებს A1-დან A3-მდე. იგივე ცხრილებია [openrattle.org](https://openrattle.org/#support)-ზე. ორივე იქმნება [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml)-დან `main`-ზე და მას თავისით მიჰყვება: ფუნქცია მწვანე ხდება წუთების შემდეგ, რაც მის დამსრულებელ pull request-ს შეაერთებენ.

<!-- support:start -->

🟢 დასრულებული: ყველა საკონტროლო წერტილი შესრულებულია · 🟡 შემუშავებაშია: 25/150 ნიშნავს, რომ 150-დან 25 შესრულებულია · 🔴 არ იგეგმება · ⚪ არ ეხება

**ოპერაციული სისტემები და პროცესორები**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**Front end და UI: ყველა ფუნქცია ყველა პლატფორმაზე**

**რამდენი მუშაობს, დათვლილი**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**მაუსი, trackpad და კალამი**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

iPad-ები და Android ტელეფონები და ტაბლეტები მაუსს ან trackpad-ს კომპიუტერივით იღებენ; iPhone მაჩვენებელს აჩვენებს მხოლოდ AssistiveTouch პარამეტრით. წყაროები: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, შეყვანა დიდ ეკრანებზე](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens).

**სენსორული ეკრანები**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

macOS აქ იმიტომაა, რომ სენსორული ეკრანის მქონე Mac-ები 2026 წლის ნოემბერში გაიყიდა; სხვა Mac-ებზე ამ სტრიქონებს Sidecar-ით დაკავშირებული iPad სჭირდება. წყაროები: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, დიზაინი macOS-ისთვის](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos).

**კლავიატურა, ტექსტი და clipboard**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

აპის შიდა მალსახმობები iPhone-ზე, iPad-სა და Android-ზეც მუშაობს აპარატული კლავიატურით. გლობალური მალსახმობები, რომლებიც სხვა აპის წინა პლანზე ყოფნისას მუშაობს, დესკტოპ სისტემებისთვისაა: მათთვის iOS გამოძახება ვერ ვიპოვეთ, Android-ზე კი სხვა აპებისთვის განკუთვნილ კლავიშებს მხოლოდ accessibility service ხედავს. წყაროები: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, კლავიატურის მალსახმობები](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html).

**ფორმის ველები**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**გადახვევა და განლაგება**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**მენიუები, დიალოგები და pop-up-ები**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**მზა კომპონენტები**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**იერსახე, მედია და ანიმაცია**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**ხელმისაწვდომობა და ენები**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**კომპონენტები**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**სიგნალები და მდგომარეობა**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**ასინქრონული სამუშაო და ტაიმერები**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**გვერდები და routing**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**ვებგვერდები**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**სერვერის ფუნქციები**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**აპები კომპიუტერზე ან ტელეფონზე**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad-ები და Android ერთი აპის რამდენიმე ფანჯარასაც ხსნის, iPadOS 26-ს კი აპებისთვის მენიუს ზოლი აქვს. ვიბრაცია მოიცავს ვების Vibration API-ს (ყველა ბრაუზერში არ არის), Mac-ის trackpad-ებსა და Windows მოწყობილობებს, რომლებსაც ის აქვთ. წყაროები: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics).

**დეველოპერის ხელსაწყოები**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**ინფრა: გაშვება და deploy**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**ინფრა: საცავი, მონაცემთა ბაზები, რიგები და AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**ინფრა: მხოლოდ ერთ პროვაიდერს აქვს**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**შესვლა, ანგარიშები და ღრუბლოვანი შენახვა**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a ნიშნავს, რომ პროვაიდერის საკუთარი დოკუმენტაცია ასეთ სერვისს არ აჩვენებს. GitHub, Amazon და X მომხმარებლისთვის ID token-ს არ იძლევა, ამიტომ Rattle მათ API-ს ჰკითხავს, ვინ შევიდა. Amazon და LinkedIn არ აღწერენ პროგრამიდან წვდომის გაუქმების გზას. სამუშაო #70-ში ტარდება. წყაროები: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud).

**ჩიპები, Python და PyTorch: კომპილაცია და გაშვება**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

პატარა სიტყვები ასახელებს მწარმოებლის საკუთარ ხელსაწყოს, რომელსაც Rattle გამოიყენებდა. Python და PyTorch ჩიპები არ არის: მათი სვეტები ამბობს, როგორ აღწევს იგივე მათზე დაწერილ კოდამდე. RISC-V პროცესორია, ამიტომ პროგრამები მასზე პირდაპირ ეშვება და არაფერი კოპირდება. სამუშაო ტარდება #22-ში GPU-სთვის, #24-ში TPU-სთვის, Trainium-ისა და Inferentia-სთვის, #14-ში RISC-V-სთვის და #26-ში Python-ისა და PyTorch-ისთვის. წყაროები: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html).

**ჩიპები, Python და PyTorch: მათემატიკა, მოდელები და მრავალი ჩიპი**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium და Inferentia ინსტრუქციების ნაკრებს არ აქვეყნებენ, ამიტომ Rattle მათ StableHLO-სა და მათი კომპილატორების მეშვეობით აღწევს. წყაროები: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch Cloud TPU-ზე](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu).

**ჩიპები, Python და PyTorch: ხელსაწყოები, ტესტები და დამტკიცებები**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

მწარმოებლის კომპილატორს, დრაივერსა და ჩიპს ენდობიან, ისინი დამტკიცებული არ არის.

**მთელ stack-ში**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**ენა: ყველა ფუნქცია**

**შესრულებული**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**შემუშავებაშია**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**არ იგეგმება**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**Standard library: ყველა ფუნქცია**

**შესრულებული**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**შემუშავებაშია**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**კომპილატორი: ყველა ფუნქცია**

**შესრულებული**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**შემუშავებაშია**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**არ იგეგმება**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**დამტკიცებები: ყველა ფუნქცია**

**შესრულებული**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**შემუშავებაშია**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**ხელსაწყოები: ყველა ფუნქცია**

**შესრულებული**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**შემუშავებაშია**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**Backend და სერვერები: ყველა ფუნქცია**

**შესრულებული**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**შემუშავებაშია**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**Cloud და ინფრასტრუქტურა: ყველა ფუნქცია**

**შესრულებული**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**შემუშავებაშია**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU, ამაჩქარებლები და Python: ყველა ფუნქცია**

**შესრულებული**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**შემუშავებაშია**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## კარგი ადგილები დასახმარებლად

| სფერო | მაგალითები | საჭიროა Rattle build? |
|---|---|---|
| დოკუმენტაცია | ბეჭდვითი შეცდომები, გაურკვეველი ნაბიჯები, მეტი მაგალითი სახელმძღვანელოში | არა |
| AnTT ხელსაწყოები | `antt-lsp`, ფორმატერი, შეცდომის შეტყობინებები | არა, AnTT Cargo-თი იგება |
| Mac | AnTT იგება და ქეშირდება Apple silicon-ზე: [როგორ](../../antt/docs/building-on-macos.md) | არა |
| დამტკიცებები და მაგალითები | ახალი დამოწმებული პროგრამები [მაგალითებში](../../rattle/examples) | დიახ |
| კომპილატორი და ბიბლიოთეკა | დიაგნოსტიკა, ბიბლიოთეკის ფუნქციები კონტრაქტებით | დიახ |
| კვლევა | ქვემოთ მოცემული [ღია კითხვები](../../README.md#open-questions) | ჯერ გახსენით issue |

Mac-ზე დაიწყეთ [AnTT](../../antt/docs/building-on-macos.md)-ით: ის დაახლოებით ათ წუთში იგება. სრული Rattle კომპილატორი x86-64 Linux-ზე იგება და საათები სჭირდება; Mac-ზე x86-64 Linux VM მუშაობს. მიზანია Linux, macOS, Windows, iOS, Android, ვები, ARM64, RISC-V და GPU. [საგზაო რუკას](../../ROADMAP.yaml) თითოეულისთვის tracking issue აქვს.

## როგორ ვმუშაობთ

- ყველა წვლილი მისასალმებელია, ვინც ან რამაც არ უნდა დაწეროს. თქვით, თუ LLM დაგეხმარათ. PR-ის შაბლონი ამას კითხულობს.
- თქვენ პასუხისმგებელი ხართ თქვენს PR-ზე. მზად იყავით, ახსნათ.
- დამტკიცებებს AnTT ამოწმებს, ამიტომ დამტკიცება, რომელიც გადის, ითვლება, როგორც არ უნდა იყოს დაწერილი.
- [სანდო ბაზის](../../CONTRIBUTING.yaml) ცვლილებები ადამიანის გულდასმით განხილვას გადის, რადგან იქ ერთმა ბაგმა შეიძლება ყალბი დამტკიცებები გაატაროს.
- იყავით კეთილი. აქ ბევრი ფორმალურ ვერიფიკაციაში ახალია. ჩვენი [საზოგადოების წესები](../../.github/CODE_OF_CONDUCT.md) ამბობს, რისი ნახვა გვიყვარს, რა უნდა გამოტოვოთ და როგორ შეგვატყობინოთ, როცა რამე არასწორია.

---

*ამ README-ის დანარჩენი ნაწილი upstream-იდანაა და Rattle-ს აღწერს ისე, როგორც Anthropic-მა გამოუშვა.*

> [!WARNING]
> Rattle-ს უსაფრთხოების აუდიტი არ გაუვლია, ამიტომ ის არ უნდა გამოიყენოთ deploy-ისთვის ან არასანდო თუ მავნე კოდის ვერიფიკაციისთვის.

Rattle არის Rust-ის მსგავსი, დამოკიდებული ტიპების მქონე ენა შემდეგი მიზნებით:

- **სისწორე**: Rattle საშუალებას იძლევა ზოგადი დანიშნულების პროგრამების სრული ვერიფიკაციისა, სამიზნე პროცესორზე გაშვებული მათი შესრულებადი ფაილის ბაიტებამდე. ნაგულისხმევად მოიცავს მეხსიერების უსაფრთხოებას, მაგრამ ფართოვდება დიდი სისტემების ფუნქციური სისწორის დამტკიცებებამდე და ნათლად აცხადებს თავის დაშვებებს გარემოს შესახებ.
- **სწრაფი კომპილაცია**: Rattle მიზნად ისახავს Rust-ზე 10x სწრაფ debug build-ებს და სწრაფ ინკრემენტულ build-ებს, ინკრემენტულ რეჟიმში რედაქტირებიდან ბინარამდე 100ms-ზე ნაკლები.
- **სწრაფი ბინარები**: Rattle ისეთივე გამომსახველობითია, როგორც Rust, და ვარგისია დაბალდონიანი სისტემური პროგრამირებისთვის, OS ბირთვებიდან და დრაივერებიდან ენის runtime-ებამდე და განაწილებულ სისტემებამდე. მას აქვს სრულად დამოწმებული, self-hosted O3 backend, რომელიც LLVM O3-ს უწევს კონკურენციას.

Rattle შევქმენით, რათა შესაძლებელი გავხადოთ მაღალი წარმადობის, ზოგადი დანიშნულების პროგრამების შემუშავება სისწორის ძლიერი გარანტიებითა და შედარებით მცირე სანდო კოდის ბაზით. Rattle-ის ჩვენი დიზაინი განკუთვნილია დიდი კოდის ბაზებისთვის და მოდელების ზრდად ინტელექტთან ერთად მასშტაბირებისთვის, სადაც უფრო ჭკვიან მოდელებს შეუძლიათ დაგვეხმარონ სულ უფრო რთული იმპლემენტაციების დამტკიცებების მექანიზაციაში. ვფიქრობთ, პროგრამების ფორმალური ვერიფიკაცია კრიტიკული ტექნოლოგიაა სწორი და უსაფრთხო პროგრამული უზრუნველყოფის შესაქმნელად, როცა კოდის უმეტესობას LLM-ები წერენ.

ეს რეპოზიტორია შეიცავს რამდენიმე მთავარ არტეფაქტს:

| საქაღალდე | შიგთავსი |
|---|---|
| [`rattle/`](../../rattle/README.md) | Rattle ენა: კომპილატორი, პროგრამის ლოგიკა, standard library და მაგალითები |
| [`antt/`](../../antt/README.md) | AnTT, დამოკიდებული ტიპების თეორია და proof assistant, რომელშიც კონტრაქტები და დამტკიცებები იწერება |
| [`x86-model/`](../../x86-model/README.md) | x86 პროცესორებისა და Linux პროცესების ფორმალური მოდელი Lean-ში და AnTT-ში |

## მიმოხილვა

Rattle-ის ფუნქციები ანოტირებულია `requires` და `ensures` კონტრაქტებით, რომლებიც AnTT-ში გამოიხატება. მაგალითად, [`Vec`-ის](../../rattle/tests/programs/vec/vec/src/lib.rt) ამ accessor-ს საზღვრების შემოწმება არ აქვს, რადგან ყოველი გამომძახებელი ამტკიცებს, რომ ინდექსი საზღვრებშია.

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle-ს სრულად განსაზღვრული ფორმალური სემანტიკა აქვს თავის MIR-ზე, კომპილატორის შუალედურ წარმოდგენაზე, ხოლო ფუნქციის კონტრაქტები MIR-ზე დამტკიცების ვალდებულებებად აიწევა. შემდეგ კომპილატორი MIR-ს დამოწმებული backend-ების მეშვეობით x86 Linux შესრულებად ფაილად აქვეითებს და თითოეულმა backend-მა უნდა დაამტკიცოს, რომ ინარჩუნებს ორიგინალი პროგრამის სემანტიკას. რადგან surface ენას ამჟამად განსაზღვრული სემანტიკა არ აქვს, frontend-ის მიერ Rattle წყაროს MIR-ად კომპილაციას ენდობიან.

თავად კომპილატორი [პირდაპირ AnTT-იდან არის bootstrap-ებული](../../rattle/README.md#bootstrapping). დეტალებისთვის ნახეთ [საფრთხეების მოდელი](../../rattle/docs/THREAT_MODEL.md).

## დემოები

### Rattle

- [დამოწმებული კომპილატორი](../../rattle/examples/exprc/README.md) პატარა გამოსახულებების ენიდან x86 შესრულებად ფაილებზე. მისი სპეციფიკაცია უბრალოდ ინტერპრეტატორია, თეორემა კი ერთი ხაზია: როცა Linux ტვირთავს და უშვებს მის მიერ გამოცემულ ბაიტებს, ისინი ბეჭდავენ იმას, რასაც ინტერპრეტატორი აბრუნებს.
- [დამოწმებული zlib](../../rattle/examples/zlib/README.md), რომელიც მთლიან ფაილებს დაახლოებით 1.5x უფრო სწრაფად აშლის, ვიდრე libdeflate, ყველაზე სწრაფი დაუმოწმებელი ბიბლიოთეკა ჩვენს წინასწარ benchmark-ში. სამი იმპლემენტაცია ერთსა და იმავე 500-ხაზიან სპეციფიკაციას აკმაყოფილებს და inline AVX-512 assembly-ც კი დამტკიცებულია.
- [დამოწმებული ray tracer](../../rattle/examples/ray_tracer/README.md), დამტკიცებული ფიზიკიდან ნამდვილ რიცხვებზე floating point-ამდე, SIMD-მდე და thread-ებამდე. მისი სპეციფიკაცია დამტკიცებულად კრებადია რენდერინგის განტოლებისკენ, იმპლემენტაცია კი მილიონობით ფიგურაზე ინდუსტრიულ ray tracer-ებს უწევს კონკურენციას (წინასწარი).

### AnTT

- [Lean-ის Mathlib-ის თითქმის მთელი](../../antt/mathlib/README.md), როგორც AnTT ბიბლიოთეკა: 230,000-ზე მეტი თეორემა, ნათარგმნი და შემოწმებული.
- [რიმანის განზოგადებული ჰიპოთეზის არსებული Lean დამტკიცება](../../antt/mathlib/README.md), დაფუძნებული Levent Alpöge-ის Claude-თან ერთად შესრულებულ დამტკიცებაზე, ნათარგმნი 1.4 GB AnTT proof term-ებად და შემოწმებული. იგივე checker, რომელიც თქვენს Rattle პროგრამებს ამოწმებს, საკვლევ მათემატიკამდე მასშტაბირდება. გაითვალისწინეთ, რომ ეს დამტკიცება ჯერ რეცენზირებული არ არის.

### x86 პროცესორის ფორმალური მოდელი

- [Linux ჩაიტვირთება მოდელზე](../../x86-model/x86-examples/README.md), reset-იდან shell-მდე ოთხ პროცესორზე. მას ასევე შეუძლია მეორე Linux ვირტუალურ მანქანაში ჩატვირთოს. მოდელი შესრულებადია (Lean-ში) და საკმარისად სრული ნამდვილი ბირთვის გასაშვებად.
- [სრული user-space აპლიკაციები](../../x86-model/x86-examples/README.md), როგორიცაა GCC, Python, Java თავისი JIT-ით, nginx და Doom, ეშვება. Lean-იც კი მუშაობს მოდელზე, სადაც მოდელზე გაშვებული ამოწმებს დამტკიცებას თავად მოდელის შესახებ.
- [დამოწმებული კომპილატორი პატარა გამოსახულებების ენისთვის Lean-ში](../../x86-model/x86-demo/README.md), Rattle-ის ანალოგის წყვილი, აჩვენებს, როგორ დაამტკიცოთ პროგრამები მოდელის მიმართ.

## დასაწყისი

- Rattle პროგრამების დასაწერად [ააგეთ კომპილატორი](../../rattle/README.md#building-from-source) და წაიკითხეთ [სახელმძღვანელო](../../rattle/docs/GUIDE.md).
- AnTT-ის სასწავლად წაიკითხეთ [primer](../../antt/docs/primer.md).
- AI მოდელთან სამუშაოდ მიეცით მას [skills](../../skills). ისინი Agent Skills ფორმატს მიჰყვება, ამიტომ შეგიძლიათ თქვენი ხელსაწყოს skills საქაღალდეში დააკოპიროთ.
- x86 პროცესორის მოდელზე ბინარების გასაშვებად მიჰყევით [მის აგების ინსტრუქციას](../../x86-model/README.md#building) და ნახეთ [დემო აპლიკაციები](../../x86-model/x86-examples/README.md).

## უსაფრთხოების მოსაზრებები

[საფრთხეების მოდელი](../../rattle/docs/THREAT_MODEL.md) ჩამოთვლის სანდო ბაზას და ცნობილ ხარვეზებს. [AnTT-ის README](../../antt/README.md#trusted-base) აღწერს proof checker-ის სანდო ბაზას.

- AnTT-სა და Rattle-ს ორივეს აქვს ცნობილი ხარვეზები და შესაძლოა მეტიც იყოს. გთხოვთ, არცერთი არ გამოიყენოთ production-ში.
- Rattle toolchain-ის bootstrap დამოკიდებულია AnTT-ზე, რომელიც ამჟამად დაუმოწმებელია და თავის მხრივ Rust toolchain-ს იყენებს. თეორემები Rattle კომპილატორის შესახებ მკაცრად არ გადადის `rattle` შესრულებად ფაილზე, რადგან ის სტატიკურად აკავშირებს AnTT-სა და musl-ს.
- ჩვენი დამტკიცებები მთავრდება x86-ისა და Linux-ის მოდელზე, რომლის შესაბამისობა რეალურებთან ტესტირებულია, არა დამტკიცებული. ის გარემოს შესახებ დაშვებებს აკეთებს და გაშვებისას მათ არაფერი ამოწმებს. მაგალითად, ის უშვებს, რომ პროცესორსა და ბირთვს ბაგები არ აქვს, debugger არ არის მიბმული და არავინ (თავად პროგრამის ჩათვლით) წერს მის მეხსიერებაში `/proc`-ის მეშვეობით. ნახეთ [საფრთხეების მოდელის შეჯამება](../../rattle/docs/THREAT_MODEL.md#the-machine) და დაშვებების სრული სიები [Linux-ისთვის](../../x86-model/x86-user/docs/CLAIM.md) და [პროცესორისთვის](../../x86-model/x86/docs/CLAIM.md).
- შემოწმება არ იცავს მტრული build ფაილებისა თუ გაყალბებული ქეშისგან. არ გაუზიაროთ AnTT-ის ან Bazel-ის ქეში ადამიანებს ან job-ებს, რომლებსაც არ ენდობით.
- Rattle არანაირ გარანტიას არ იძლევა პროგრამისთვის, რომელიც დამტკიცებების გარეშეა აგებული.
- `tools` და `tests` საქაღალდეების სკრიპტები მხოლოდ სანდო შესავალი მონაცემებისთვისაა.

## ღია კითხვები

- **ეფექტები**: კონტრაქტებს შეუძლია თქვას, რომელ სისტემურ გამოძახებებს აკეთებს ფუნქცია და შეუძლია თუ არა panic ან დაუსრულებლობა, მაგრამ თითოეულ განაცხადს საკუთარი მექანიზმი აქვს. შეგვიძლია მათი გაერთიანება surface ენაში effect სისტემით?
- **კონტრაქტების წაკითხვადობა**: როგორ გავხადოთ კონტრაქტები გასაგები იმ მკითხველი ადამიანებისთვის, ვინც AnTT-ს არ იცნობს? და როგორ დავაპროექტოთ "წარმატების ორმო" ფორმალური მეთოდების ასათვისებლად?
- **abort-freedom-ის დამტკიცება stack და heap overflow-ებით**: Rattle-ის სემანტიკა აღწერს stack და heap overflow-ებს, მაგრამ ამჟამად მათ გამორიცხვის მექანიზმს არ იძლევა. როგორ უნდა გამოიყურებოდეს რესურსების საზღვრები კონტრაქტებში და როგორ გადაეცეს ოპტიმიზაციის backend-ს?
- **liveness-ისა და constant time-ის დამტკიცება**: ტერმინაციის დამტკიცება შეგვიძლია, მაგრამ ვერ ვაჩვენებთ liveness-ს ან უსაფრთხოების თვისებებს timing-ისა თუ side channel-ების მიმართ.
- **FFI-ის დამტკიცება**: C-ის გამოძახებები გამოცხადებულ კონტრაქტს აქსიომად იღებს და შედეგად მიღებულ შესრულებად ფაილს არცერთი თეორემა არ ფარავს. არსებობს გზა, ენებს შორის თეორემები ადვილად შევაერთოთ?
- **Rattle ბირთვის შემუშავებისთვის**: Rattle იდეალურია მაღალი სანდოობის ბირთვის შესაქმნელად, მაგრამ სჭირდება freestanding სამიზნე, აპარატურის მოდელი და assembly stub-ები, რომლებიც calling convention-ს არ ემორჩილება.
- **მეტი სამიზნე**: როგორ დამტკიცდეს ბიბლიოთეკის crate-ები რამდენიმე სამიზნე არქიტექტურასა და ოპერაციულ სისტემაზე? ამჟამად მხოლოდ x86-64 Linux-ს ვუჭერთ მხარს glibc-ის გარეშე.
- **ვერიფიკაციის მასშტაბირება**: Rattle ამჟამად ერთ userspace Linux პროცესს ამოწმებს. როგორ შეიძლება მასშტაბირდეს დიდი განაწილებული სისტემების თეორემებამდე?
- **თანდათანობითი დანერგვა**: როგორ გავაადვილოთ Rattle-ის ეტაპობრივი დანერგვა არსებულ Rust crate გრაფში, ასევე სხვა ენობრივი ეკოსისტემებიდან, როგორიცაა JavaScript, JVM და .NET?
- **Toolchain-ისა და პაკეტების მართვა**: Rattle ამჟამად Bazel-ით მართულ monorepo-ს მსგავს წყობას გულისხმობს და პაკეტების რეესტრს არ იძლევა.

## მადლობები

Rattle ეფუძნება პროგრამირების ენების საზოგადოების ათწლეულების შრომას. ყველაზე მეტად ვალში ვართ:

- **Rust**: Rattle-ის სინტაქსი, ტიპების სისტემა, MIR და standard library ყველაფერი Rust-ს მიჰყვება, ჩვენი borrow checker კი Polonius-ს. ჩვენი pinning-ის დიზაინი წამოვიდა withoutboats-ის სტატიებიდან, განსაკუთრებით Pinned Places (withoutboats, 2024).
- **RustBelt და მისი მემკვიდრეები**: ჩვენი პროგრამის ლოგიკა ეფუძნება Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024) და მის გაგრძელებას (Gäher et al., OOPSLA 2026), და Nola (Matsushita et al., PLDI 2025).
- **სემანტიკა**: MIR-ის სემანტიკა ეყრდნობა MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) და VIP (Lepigre et al., POPL 2022).
- **ტერმინაცია და deadlock-ისგან თავისუფლება**: მივყვებით Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) და Ghost Signals (Reinhard et al., CAV 2021).
- **დამოწმებული კომპილაცია**: ჩვენი backend-ის დამტკიცებები მიჰყვება ნაშრომებს CompCert-ზე (Leroy, CACM 2009) და Concurrent CompCert-ზე (Cuellar et al., Princeton TR 2020), ასევე Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022).
- **კომპილატორები და runtime-ები**: generics-ისადმი მიდგომა ავიღეთ Swift-იდან, ბევრი ოპტიმიზაცია LLVM-იდან, კომპილატორის data-oriented დიზაინი Zig-იდან, ხოლო allocator-ის დიზაინი Mimalloc-იდან (Leijen et al., APLAS 2019).
- **ტიპების თეორია**: AnTT ახორციელებს Cartesian cubical type theory-ს (Angiuli et al., MSCS 2021) higher inductive type-ებით (Cavallo et al., POPL 2019). ის ეყრდნობა cooltt-ს, redtt-ს, Agda-ს და András Kovács-ის cctt-სა და smalltt-ს, მისი ბიბლიოთეკები კი Lean-სა და Mathlib-ს მიჰყვება.
- **პროცესორისა და მეხსიერების მოდელირება**: ვახორციელებთ სტანდარტულ არადეტერმინისტულ ოპერაციულ სემანტიკას, რომელიც x86 პროცესორებს აღწერს. ინსტრუქციების სემანტიკა ეფუძნება Intel-ისა და AMD-ის სახელმძღვანელოებს, ასევე დაკვირვებული ექსპერიმენტული მონაცემების სინთეზს, Stratified Synthesis-ის მსგავსად (Heule et al., PLDI 2016). ვახორციელებთ x86-TSO მეხსიერების მოდელს (Sewell et al., CACM 2010).

სრული სიებისთვის ნახეთ [Rattle-ის დაკავშირებული ნაშრომები](../../rattle/RELATED_WORK.md), [AnTT-ის წყაროები](../../antt/docs/sources.md) და [notices](../../NOTICE).

## მადლობა

მადლობა [GitHub](https://github.com)-ს, [CodeRabbit](https://www.coderabbit.ai)-სა და [Latchkey](https://latchkey.dev)-ს Open Rattle-ის მხარდაჭერისთვის.

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## ლიცენზია

Copyright 2026 Anthropic PBC

კოდი [Apache License 2.0](../../LICENSE)-ის ქვეშაა, გარდა იმ შემთხვევისა, როცა საქაღალდის `NOTICE` ან ლიცენზიის ფაილი სხვას ამბობს. [`NOTICE`](../../NOTICE) ჩამოთვლის სხვების ნამუშევრის შესახებ შენიშვნებს.
