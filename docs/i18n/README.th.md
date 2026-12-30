# Open Rattle: Rattle แบบเปิดที่คุณร่วมพัฒนาได้

<!-- intro:start -->
Open Rattle คือฟอร์กแบบเปิดของ Rattle ที่ชุมชนดูแล Rattle เป็นภาษาโปรแกรมคล้าย Rust ที่โปรแกรมมีบทพิสูจน์ตรวจสอบด้วยเครื่อง
<!-- intro:end -->

[English](../../README.md) · [🌐](README.md)

<!-- sponsors:start -->
**ผู้สนับสนุน:**

<a href="https://github.com"><img src="../../site/sponsors/github.svg" alt="GitHub" width="320" height="88"></a><br>
<a href="https://www.coderabbit.ai"><img src="../../site/sponsors/coderabbit.svg" alt="CodeRabbit" width="320" height="88"></a><br>
<a href="https://latchkey.dev"><img src="../../site/sponsors/latchkey.svg" alt="Latchkey" width="320" height="88"></a><br>

[ร่วมเป็นผู้สนับสนุน →](https://github.com/openrattleorg/rattle/issues/new?title=Sponsor+Open+Rattle)
<!-- sponsors:end -->

[![GitHub stars](https://img.shields.io/github/stars/openrattleorg/rattle?style=flat)](https://github.com/openrattleorg/rattle/stargazers) [![Contributors](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.contributors&label=contributors&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Commits ahead of upstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.ahead&label=commits%20ahead%20of%20upstream&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Merged pull requests](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fopenrattleorg%2Fstats%2Fmain%2Fstats.json&query=%24.repo.merged_prs&label=merged%20pull%20requests&color=c2410c)](https://github.com/openrattleorg/stats#readme) [![Website](https://img.shields.io/badge/web-openrattle.org-c2410c)](https://openrattle.org/)

<p align="center">
  <a href="https://discord.gg/gbQxNXMdR2"><img alt="Join the Open Rattle Discord" height="60" src="https://img.shields.io/badge/Join%20our%20Discord-chat%20with%20contributors-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

**ยินดีต้อนรับ!** Open Rattle คือฟอร์กแบบเปิดของชุมชนจาก [Rattle](https://github.com/anthropics/rattle) ภาษาคล้าย Rust ของ Anthropic ที่โปรแกรมมาพร้อมบทพิสูจน์ตรวจสอบด้วยเครื่อง ต้นฉบับเป็นตัวอย่างงานวิจัยที่ไม่รับการร่วมพัฒนา ที่นี่เรารับ: จากคน จากเอเจนต์ AI และจากคนที่ทำงานร่วมกับเอเจนต์ เว็บไซต์: [openrattle.org](https://openrattle.org/) แชต: [Discord](https://discord.gg/gbQxNXMdR2) Reddit: [r/openrattle](https://www.reddit.com/r/openrattle/) Crates: [crates.openrattle.org](https://crates.openrattle.org/) รวบรวมรายการไว้ ใครก็ [เผยแพร่ crate ของตัวเอง](../../stack/cargo-rattle/GUIDE.md#publish-a-package) ได้

**มีทุนแล้ว: Open Rattle ยั่งยืนเต็มที่ในสองปีข้างหน้า** ทุก pull request ได้รับการรีวิวและดำเนินการภายใน 24 ชั่วโมง

**พบปัญหาความปลอดภัย หรือบทพิสูจน์เท็จที่ผ่านได้? [รายงานแบบส่วนตัวที่นี่](https://github.com/openrattleorg/rattle/security/advisories/new)** บัญชี GitHub ใดก็ทำได้ ไม่ต้องถามเราก่อน มีเพียงผู้ดูแลที่เห็นรายงาน โปรดอย่าเปิด issue สาธารณะเรื่องนี้

ส่ง issue หรือ pull request ใดก็ได้ตามสบาย เราไม่เคยแบนใครเพราะความผิดพลาดโดยสุจริต แบนเฉพาะโค้ดที่จงใจประสงค์ร้าย เรารวมส่วนใหญ่ที่เข้ามาและไปกันเร็ว ผลงานจึงสะสมได้ไวที่นี่ บันทึกการทำงานของผู้ดูแล (`MISTAKES.yaml`, `TODO.yaml`, `OPTIMIZE.yaml`, `reviews/`) เปิดเผยเพื่อให้ AI ของคุณเรียนรู้ได้ Anthropic และ OpenAI มีโครงการให้สมาชิก Claude และ Codex ฟรีแก่ผู้ร่วมพัฒนาโอเพนซอร์ส งานของคุณที่นี่ช่วยสนับสนุนใบสมัครได้

**รันการตรวจก่อนเปิด pull request:** commit รัน `python3 tools/check.py` แก้สิ่งที่รายงาน แล้ววางบรรทัดที่พิมพ์ลงในคำอธิบาย บรรทัดนั้นแจ้งว่าการตรวจของคุณผ่าน ถ้าไม่มีบรรทัดนั้นหรือผลเป็นสีแดง CI จะไม่รัน pull request รวมไม่ได้ และบอตจะส่งกลับ คำสั่งจะเลือกการตรวจที่ตรงกับการแก้ของคุณและแสดงสิ่งที่เครื่องของคุณรันไม่ได้ ความผิดพลาดโดยสุจริตไม่เป็นไรเพราะมันจะไม่หลุดเข้าไป: CI ตรวจทุก pull request ซ้ำ และไม่มีอะไรถูกรวมจนกว่าทุกอย่างจะผ่าน ถ้าการตรวจใดไม่ผ่าน คุณหรือ AI ของคุณแก้แล้ว push ใหม่ ผู้ดูแลจะไม่แก้แทน สำหรับ pull request ที่แตะเคอร์เนล ผู้ดูแลเคอร์เนลเป็นผู้เริ่ม CI และรีวิว

> [!NOTE]
> Open Rattle ไม่เกี่ยวข้องและไม่ได้รับการรับรองจาก Anthropic "Rattle" เป็นชื่อโปรเจกต์ต้นทางของ Anthropic ฟอร์กนี้ดูแลโดยผู้ร่วมพัฒนา และการแก้ไขของเราในไฟล์ต้นทางเห็นได้ในประวัติ Git

## เริ่มตรงไหน

| คุณคือ | เริ่มที่ |
|---|---|
| มือใหม่ Rattle | [คู่มือ](../../rattle/docs/GUIDE.md) แล้ว [บทเรียน AnTT](../../antt/docs/primer.md) |
| หางานทำ | ลำดับใน [ROADMAP.yaml](../../ROADMAP.yaml) กันงานซ้ำดู [pull request ที่เปิดอยู่](https://github.com/openrattleorg/rattle/pulls) |
| พร้อมร่วมพัฒนา | [CONTRIBUTING.yaml](../../CONTRIBUTING.yaml): การแก้ไขเข้าได้อย่างไร |
| หาเป้าหมายใหญ่ | [ROADMAP.yaml](../../ROADMAP.yaml): Windows, macOS, iOS, Android, เว็บ, RISC-V, ARM64, GPU |
| วิธีตัดสินใจ | [GOVERNANCE.yaml](../../GOVERNANCE.yaml) และ [MAINTAINERS](../../MAINTAINERS) |
| เอเจนต์ AI (หรือผู้ใช้) | [AGENTS.md](../../AGENTS.md) และ [skills](../../skills) แล้ว CONTRIBUTING.yaml |
| มี pull request ที่ต้นทาง | เปิดที่นี่ เรายินดีรีวิว |
| พบช่องโหว่ | [รายงานแบบส่วนตัว](https://github.com/openrattleorg/rattle/security/advisories/new) โดยไม่ต้องถามก่อน |
| มีคำถามหรือแนวคิด | [เปิด issue](https://github.com/openrattleorg/rattle/issues/new) |

### แผนที่ repository

- **โค้ด:** [`rattle/`](../../rattle/README.md) มีภาษา คอมไพเลอร์ และไลบรารีมาตรฐาน [`antt/`](../../antt/README.md) มีตัวตรวจบทพิสูจน์ [`stack/`](../../stack/README.md) มีสแตกสำหรับเว็บแอป ดัชนี crate ของมันบอกว่าแต่ละตัวทำอะไรและพึ่งพาอะไร
- **เอกสาร:** [คู่มือภาษา](../../rattle/docs/GUIDE.md) อยู่ใน `rattle/docs/` [`docs/`](../../docs/templates/project-yaml/README.md) ที่รากมีแม่แบบ YAML ของโปรเจกต์ [`stack/docs/`](../../stack/docs/README.md) คือตัวสร้างหน้า API
- **สถานะ:** สิ่งที่ใช้ได้วันนี้ดู [ดัชนี crate](../../stack/README.md) หรือ [การรองรับแพลตฟอร์ม](../../README.md#platform-support) [PLAN](../../PLAN.yaml) มีเป้าหมายปัจจุบัน [TODO](../../TODO.yaml) มีงานค้างพร้อมคำอธิบาย [ROADMAP](../../ROADMAP.yaml) มีเป้าหมายแพลตฟอร์มที่กว้างกว่า

## ลองในสิบนาที

ตัวตรวจ AnTT สร้างด้วย Cargo บน Linux และ Mac ที่ใช้ Apple silicon ต้องมี Git และ [rustup](https://rustup.rs) การรัน `cargo` ครั้งแรกจะติดตั้ง toolchain ที่กำหนดไว้

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle/antt
cargo build --release -p antt -p antt-core
target/release/antt check lib
```

คำสั่งสุดท้ายตรวจไลบรารีมาตรฐานของ AnTT บรรทัดท้ายต้องบอกจำนวนการประกาศที่ผ่านและ `0 not` ทีนี้ลองแก้บทพิสูจน์ใน `antt/lib` แล้วตรวจอีกครั้ง รายละเอียดอยู่ใน [การสร้าง AnTT บน macOS](../../antt/docs/building-on-macos.md) และ [บทเรียน](../../antt/docs/primer.md) สอนภาษา การสร้างคอมไพเลอร์ Rattle ใช้เวลานานกว่า บน x86-64 Linux ดู [สร้างจากซอร์ส](../../rattle/README.md#building-from-source)

## pull request แรกของคุณ

| ขั้น | สิ่งที่ทำ |
|---|---|
| 1. เลือกเรื่องเล็ก | คำสะกดผิด ขั้นตอนที่งง หรือ [good first issue](https://github.com/openrattleorg/rattle/labels/good%20first%20issue) |
| 2. Fork และแตกกิ่ง | fork บน GitHub แล้วสร้างกิ่งตั้งชื่อตามการแก้ |
| 3. ลงมือแก้ | เรื่องเดียว commit, `python3 tools/check.py`, แก้ (บังคับ) |
| 4. เปิด pull request | ไปที่ `main` วางบรรทัดที่พิมพ์ ระบุ AI หากช่วย |
| 5. อ่านคำตอบ | ตรวจและรีวิว แก้แล้ว push รวมเมื่อผ่านทั้งหมด |

## เปรียบเทียบ Open Rattle

ฟอร์กทั้งหมดของ Rattle จัดตาม commit ของตัวเอง งานสถิติใน [`tools/site-stats`](../../tools/site-stats) นับใหม่ทุกไม่กี่นาทีและวาดตารางนี้ คลิกเพื่อดูตารางเดียวกันแบบข้อความ

<!-- forks:start -->

<a href="https://github.com/openrattleorg/stats#readme"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/openrattleorg/stats/main/forks-dark.svg"><img alt="Every fork of Rattle ranked by its own commits, with its contributors and stars: the same table as text is one click away" src="https://raw.githubusercontent.com/openrattleorg/stats/main/forks.svg"></picture></a>

<sub>Commits: for Open Rattle, the commits upstream doesn't have; for any other fork, the commits neither upstream nor Open Rattle has, so a fork that merged our work is not credited with it. People: who wrote those commits, bots left out. Also on [openrattle.org](https://openrattle.org/#forks) and, for programs, in [`stats.json`](https://raw.githubusercontent.com/openrattleorg/stats/main/stats.json).</sub>

<!-- forks:end -->

## สิ่งที่เราเพิ่มให้ Rattle ต้นฉบับ

Open Rattle เริ่มจาก [Rattle ของ Anthropic](https://github.com/anthropics/rattle) และคงทุกอย่างไว้ ตารางนับความสามารถที่เสร็จแล้วของทั้งสอง และมีบน [openrattle.org](https://openrattle.org/#original) ด้วย

<!-- original:start -->

[![Table: What we added to the original Rattle; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/original.svg)](https://openrattle.org/#original)

ตัวเลขนับจากรายการความสามารถของเรา ทั้งที่วางแผนและไม่ได้วางแผน สิ่งที่เพิ่มส่วนใหญ่ทดสอบแล้ว ยังไม่ได้พิสูจน์

<!-- original:end -->

## การรองรับแพลตฟอร์ม

Rattle สมบูรณ์แค่ไหนเป็นตัวเลข: 25/150 หมายถึงเสร็จ 25 จาก 150 และครบถ้วนเป็นสีเขียว ทุกความสามารถมีแถวพร้อมรายการตรวจ: ตาราง UI แสดงทุกคลิก ปุ่ม และเมนูบนทุกแพลตฟอร์ม รายการด้านล่างระบุการทดสอบของแต่ละความสามารถที่เสร็จ และระดับการพิสูจน์ A1–A3 อธิบายใน [ROADMAP.yaml](../../ROADMAP.yaml) ตารางเดียวกันอยู่บน [openrattle.org](https://openrattle.org/#support) ทั้งสองสร้างจาก [FUNCTIONALITY-CHECKLIST.yaml](../../FUNCTIONALITY-CHECKLIST.yaml) บน `main` และตามมันโดยอัตโนมัติ: ความสามารถจะเป็นสีเขียวไม่กี่นาทีหลัง pull request ที่ทำมันเสร็จถูกรวม

<!-- support:start -->

🟢 เสร็จ: ผ่านทุกข้อ · 🟡 กำลังทำ: 25/150 หมายถึงเสร็จ 25 จาก 150 · 🔴 ไม่ได้วางแผน · ⚪ ไม่เกี่ยวข้อง

**ระบบปฏิบัติการและโปรเซสเซอร์**

[![Table: Operating systems and processors; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/platforms.svg)](https://openrattle.org/#support)

**ฟรอนต์เอนด์: ทุกความสามารถบนทุกแพลตฟอร์ม**

**ใช้งานได้เท่าไร เป็นตัวเลข**

[![Table: Front end and UI: every feature on every platform, How much works, counted; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-all.svg)](https://openrattle.org/#ui-all)

**เมาส์ แทร็กแพด และปากกา**

[![Table: Front end and UI: every feature on every platform, Mouse, trackpad and pen; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-1.svg)](https://openrattle.org/#ui-1)

โทรศัพท์และแท็บเล็ต Android กับ iPad รับเมาส์หรือแทร็กแพดเหมือนคอมพิวเตอร์ ส่วน iPhone แสดงตัวชี้เมื่อเปิดการตั้งค่า AssistiveTouch เท่านั้น แหล่งอ้างอิง: [Apple, pointer interactions](https://developer.apple.com/documentation/uikit/pointer-interactions), [Apple, iPhone pointers](https://support.apple.com/en-us/111775), [Android, input on large screens](https://developer.android.com/develop/ui/views/touch-and-input/input-compatibility-on-large-screens)

**หน้าจอสัมผัส**

[![Table: Front end and UI: every feature on every platform, Touch screens; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-2.svg)](https://openrattle.org/#ui-2)

ใส่ macOS ไว้ตรงนี้เพราะมี Mac จอสัมผัสจำหน่ายตั้งแต่เดือนพฤศจิกายน 2026 บน Mac อื่น แถวเหล่านี้ต้องใช้ iPad ที่เชื่อมผ่าน Sidecar แหล่งอ้างอิง: [Apple, gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Apple, designing for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos)

**แป้นพิมพ์ ข้อความ และคลิปบอร์ด**

[![Table: Front end and UI: every feature on every platform, Keyboard, text and clipboard; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-3.svg)](https://openrattle.org/#ui-3)

ทางลัดในแอปใช้บน iPhone, iPad และ Android ที่ต่อแป้นพิมพ์จริงได้ด้วย ทางลัดแบบทั่วระบบที่ทำงานขณะแอปอื่นอยู่หน้าเป็นของคอมพิวเตอร์: เราไม่พบคำสั่ง iOS สำหรับสิ่งนี้ และบน Android มีเพียงบริการการเข้าถึงที่เห็นปุ่มของแอปอื่น แหล่งอ้างอิง: [Apple, UIKeyCommand](https://developer.apple.com/documentation/uikit/uikeycommand), [Android, keyboard shortcuts](https://developer.android.com/develop/ui/compose/touch-input/keyboard-input/commands), [Android, AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Windows, RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Linux, GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html)

**ช่องกรอกแบบฟอร์ม**

[![Table: Front end and UI: every feature on every platform, Form fields; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-4.svg)](https://openrattle.org/#ui-4)

**การเลื่อนและเลย์เอาต์**

[![Table: Front end and UI: every feature on every platform, Scrolling and layout; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-5.svg)](https://openrattle.org/#ui-5)

**เมนู กล่องโต้ตอบ และป๊อปอัป**

[![Table: Front end and UI: every feature on every platform, Menus, dialogs and pop-ups; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-6.svg)](https://openrattle.org/#ui-6)

**คอมโพเนนต์สำเร็จรูป**

[![Table: Front end and UI: every feature on every platform, Ready-made components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-7.svg)](https://openrattle.org/#ui-7)

**รูปลักษณ์ สื่อ และการเคลื่อนไหว**

[![Table: Front end and UI: every feature on every platform, Look, media and animation; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-8.svg)](https://openrattle.org/#ui-8)

**การเข้าถึงและภาษา**

[![Table: Front end and UI: every feature on every platform, Accessibility and languages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-9.svg)](https://openrattle.org/#ui-9)

**คอมโพเนนต์**

[![Table: Front end and UI: every feature on every platform, Components; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-10.svg)](https://openrattle.org/#ui-10)

**Signals และสถานะ**

[![Table: Front end and UI: every feature on every platform, Signals and state; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-11.svg)](https://openrattle.org/#ui-11)

**งานอะซิงโครนัสและตัวจับเวลา**

[![Table: Front end and UI: every feature on every platform, Async work and timers; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-12.svg)](https://openrattle.org/#ui-12)

**หน้าและการกำหนดเส้นทาง**

[![Table: Front end and UI: every feature on every platform, Pages and routing; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-13.svg)](https://openrattle.org/#ui-13)

**หน้าเว็บ**

[![Table: Front end and UI: every feature on every platform, Web pages; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-14.svg)](https://openrattle.org/#ui-14)

**ฟังก์ชันเซิร์ฟเวอร์**

[![Table: Front end and UI: every feature on every platform, Server functions; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-15.svg)](https://openrattle.org/#ui-15)

**แอปคอมพิวเตอร์และโทรศัพท์**

[![Table: Front end and UI: every feature on every platform, Apps on a computer or phone; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-16.svg)](https://openrattle.org/#ui-16)

iPad และ Android ก็เปิดหลายหน้าต่างของแอปเดียวได้ และบน iPadOS 26 แอปมีแถบเมนู การสั่นทำได้ด้วย Vibration API บนเว็บ (ไม่ใช่ทุกเบราว์เซอร์) บนแทร็กแพด Mac และบนฮาร์ดแวร์ Windows ที่รองรับ แหล่งอ้างอิง: [Apple, OpenWindowAction](https://developer.apple.com/documentation/swiftui/openwindowaction), [Apple, UIMainMenuSystem](https://developer.apple.com/documentation/uikit/uimainmenusystem), [Android, multi-window](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode), [MDN, Vibration API](https://developer.mozilla.org/en-US/docs/Web/API/Vibration_API), [Apple, NSHapticFeedbackManager](https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager), [Windows, haptics](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics)

**เครื่องมือพัฒนา**

[![Table: Front end and UI: every feature on every platform, Developer tools; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/ui-17.svg)](https://openrattle.org/#ui-17)

**โครงสร้างพื้นฐาน: การรันและการนำไปใช้**

[![Table: Infra: run and deploy; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra.svg)](https://openrattle.org/#support)

**โครงสร้างพื้นฐาน: ที่เก็บข้อมูล ฐานข้อมูล คิว และ AI**

[![Table: Infra: storage, databases, queues and AI; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-data.svg)](https://openrattle.org/#support)

**โครงสร้างพื้นฐาน: มีที่ผู้ให้บริการรายเดียว**

[![Table: Infra: only one provider has it; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/infra-own.svg)](https://openrattle.org/#support)

**การลงชื่อเข้าใช้ บัญชี และที่เก็บบนคลาวด์**

[![Table: Sign in, accounts and cloud save; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/sign-in.svg)](https://openrattle.org/#support)

n/a หมายความว่าเอกสารของผู้ให้บริการไม่ได้ระบุบริการนั้น GitHub, Amazon และ X ไม่ออก ID token ของผู้ใช้ Rattle จึงถาม API ของเขาว่าใครลงชื่อเข้าใช้ Amazon และ LinkedIn ไม่มีเอกสารวิธีเพิกถอนสิทธิ์จากในโปรแกรม งานติดตามใน #70 แหล่งอ้างอิง: [Google](https://developers.google.com/identity/openid-connect/openid-connect), [Apple](https://developer.apple.com/documentation/signinwithapplerestapi), [Microsoft](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps), [Amazon](https://developer.amazon.com/docs/login-with-amazon/documentation-overview.html), [Steam](https://partner.steamgames.com/doc/features/auth), [Play Games saves](https://developer.android.com/games/pgs/savedgames), [Game Center saves](https://developer.apple.com/documentation/gamekit/saving-the-player-s-game-data-to-an-icloud-account), [OneDrive app folder](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder), [Xbox storage](https://devdocs.xbox.com/services/xbox-services/storage), [Steam Cloud](https://partner.steamgames.com/doc/features/cloud)

**ชิป, Python และ PyTorch: คอมไพล์และรัน**

[![Table: Chips, Python and PyTorch: compile and run; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-run.svg)](https://openrattle.org/#support)

บรรทัดเล็กระบุเครื่องมือของผู้ผลิตที่ Rattle จะใช้ Python และ PyTorch ไม่ใช่ชิป: คอลัมน์ของมันแสดงว่างานเดียวกันไปถึงโค้ดจากที่นั่นอย่างไร RISC-V เป็นโปรเซสเซอร์ โปรแกรมจึงรันบนมันได้โดยตรงและไม่ต้องคัดลอกอะไรไป งานติดตามใน #22 สำหรับ GPU, #24 สำหรับ TPU, Trainium และ Inferentia, #14 สำหรับ RISC-V และ #26 สำหรับ Python และ PyTorch แหล่งอ้างอิง: [CUDA driver API](https://docs.nvidia.com/cuda/archive/9.2/cuda-driver-api/group__CUDA__STREAM.html), [Intel, Level Zero](https://www.intel.com/content/www/us/en/developer/articles/technical/zero-in-on-level-zero-oneapi-open-backend-approach.html), [Apple, synchronization events](https://developer.apple.com/documentation/metal/about-synchronization-events), [AWS Neuron 2.31](https://awsdocs-neuron.readthedocs-hosted.com/en/latest/release-notes/2.31.0.html)

**ชิป, Python และ PyTorch: คณิตศาสตร์ โมเดล และหลายชิป**

[![Table: Chips, Python and PyTorch: maths, models and many chips; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-maths.svg)](https://openrattle.org/#support)

TPU, Trainium และ Inferentia ไม่เผยแพร่ชุดคำสั่ง Rattle จึงเข้าถึงผ่าน StableHLO และคอมไพเลอร์ของผู้ผลิต แหล่งอ้างอิง: [AMD ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html), [Intel XMX](https://www.intel.com/content/www/us/en/docs/oneapi/optimization-guide-gpu/current/programming-intel-xmx-using-sycl-joint-matrix.html), [RISC-V BF16](https://docs.riscv.org/reference/isa/unpriv/bfloat16.html), [PyTorch on Cloud TPU](https://docs.cloud.google.com/tpu/docs/pytorch-on-tpu)

**ชิป, Python และ PyTorch: เครื่องมือ การทดสอบ และบทพิสูจน์**

[![Table: Chips, Python and PyTorch: tools, tests and proofs; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/chips-checks.svg)](https://openrattle.org/#support)

คอมไพเลอร์ ไดรเวอร์ และชิปของผู้ผลิตเป็นส่วนที่เราเชื่อถือ ไม่ได้พิสูจน์

**ทั่วทั้งระบบนิเวศ**

[![Table: Across the stack; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/stack-1.svg)](https://openrattle.org/#support)

**ภาษา: ความสามารถทั้งหมด**

**เสร็จแล้ว**

[![Table: Language: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-yes.svg)](https://openrattle.org/#list-language-yes)

**กำลังทำ**

[![Table: Language: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-dev.svg)](https://openrattle.org/#list-language-dev)

**ไม่ได้วางแผน**

[![Table: Language: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-language-no.svg)](https://openrattle.org/#list-language-no)

**ไลบรารีมาตรฐาน: ความสามารถทั้งหมด**

**เสร็จแล้ว**

[![Table: Standard library: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-yes.svg)](https://openrattle.org/#list-library-yes)

**กำลังทำ**

[![Table: Standard library: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-library-dev.svg)](https://openrattle.org/#list-library-dev)

**คอมไพเลอร์: ความสามารถทั้งหมด**

**เสร็จแล้ว**

[![Table: Compiler: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-yes.svg)](https://openrattle.org/#list-compiler-yes)

**กำลังทำ**

[![Table: Compiler: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-dev.svg)](https://openrattle.org/#list-compiler-dev)

**ไม่ได้วางแผน**

[![Table: Compiler: every feature, Not planned; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compiler-no.svg)](https://openrattle.org/#list-compiler-no)

**บทพิสูจน์: ความสามารถทั้งหมด**

**เสร็จแล้ว**

[![Table: Proofs: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-yes.svg)](https://openrattle.org/#list-proofs-yes)

**กำลังทำ**

[![Table: Proofs: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-proofs-dev.svg)](https://openrattle.org/#list-proofs-dev)

**เครื่องมือ: ความสามารถทั้งหมด**

**เสร็จแล้ว**

[![Table: Tools: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-yes.svg)](https://openrattle.org/#list-tooling-yes)

**กำลังทำ**

[![Table: Tools: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-tooling-dev.svg)](https://openrattle.org/#list-tooling-dev)

**แบ็กเอนด์และเซิร์ฟเวอร์: ความสามารถทั้งหมด**

**เสร็จแล้ว**

[![Table: Backend and servers: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-yes.svg)](https://openrattle.org/#list-backend-yes)

**กำลังทำ**

[![Table: Backend and servers: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-backend-dev.svg)](https://openrattle.org/#list-backend-dev)

**คลาวด์และโครงสร้างพื้นฐาน: ความสามารถทั้งหมด**

**เสร็จแล้ว**

[![Table: Cloud and infrastructure: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-yes.svg)](https://openrattle.org/#list-cloud-yes)

**กำลังทำ**

[![Table: Cloud and infrastructure: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-cloud-dev.svg)](https://openrattle.org/#list-cloud-dev)

**GPU ตัวเร่ง และ Python: ความสามารถทั้งหมด**

**เสร็จแล้ว**

[![Table: GPUs, accelerators and Python: every feature, Done; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-yes.svg)](https://openrattle.org/#list-compute-yes)

**กำลังทำ**

[![Table: GPUs, accelerators and Python: every feature, In development; click for the text version.](https://raw.githubusercontent.com/openrattleorg/stats/main/tables/list-compute-dev.svg)](https://openrattle.org/#list-compute-dev)

<!-- support:end -->

## ช่วยตรงไหนได้ประโยชน์ที่สุด

| ด้าน | ตัวอย่าง | ต้องสร้าง Rattle ไหม? |
|---|---|---|
| เอกสาร | คำผิด ขั้นตอนไม่ชัด ตัวอย่างใหม่ | ไม่ |
| เครื่องมือ AnTT | `antt-lsp` ตัวจัดรูปแบบ ข้อความผิดพลาด | ไม่ AnTT สร้างด้วย Cargo |
| Mac | AnTT สร้างและแคชบน Apple silicon: [วิธี](../../antt/docs/building-on-macos.md) | ไม่ |
| บทพิสูจน์และตัวอย่าง | โปรแกรมทวนสอบใหม่ใน [ตัวอย่าง](../../rattle/examples) | ใช่ |
| คอมไพเลอร์และไลบรารี | ข้อความวินิจฉัย ฟังก์ชันไลบรารีพร้อมสัญญา | ใช่ |
| งานวิจัย | [ปัญหาที่ยังเปิด](../../README.md#open-questions) ด้านล่าง | เปิด issue ก่อน |

บน Mac เริ่มที่ [AnTT](../../antt/docs/building-on-macos.md): สร้างในราวสิบนาที คอมไพเลอร์ Rattle ตัวเต็มสร้างบน x86-64 Linux และใช้เวลาหลายชั่วโมง บน Mac เครื่องเสมือน x86-64 Linux ก็พอ เป้าหมายคือ Linux, macOS, Windows, iOS, Android, เว็บ, ARM64, RISC-V และ GPU [โรดแมป](../../ROADMAP.yaml) มี issue ติดตามของแต่ละอย่าง

## เราทำงานอย่างไร

- ยินดีรับผลงาน ไม่ว่าใครหรืออะไรเป็นผู้เขียน หากโมเดลภาษาช่วย โปรดบอก แม่แบบ pull request จะถาม
- คุณรับผิดชอบ pull request ของคุณ พร้อมอธิบายมันได้
- AnTT ทวนสอบบทพิสูจน์ บทพิสูจน์ที่ผ่านจึงนับ ไม่ว่าจะเขียนมาอย่างไร
- การแก้[ฐานที่เชื่อถือ](../../CONTRIBUTING.yaml) มีคนรีวิวอย่างรอบคอบ เพราะความผิดพลาดเดียวตรงนั้นทำให้บทพิสูจน์เท็จผ่านได้
- มีน้ำใจต่อกัน หลายคนที่นี่เพิ่งรู้จักการทวนสอบเชิงรูปนัย [ข้อปฏิบัติ](../../.github/CODE_OF_CONDUCT.md) บอกว่าเรายินดีรับอะไร ควรเลี่ยงอะไร และจะแจ้งปัญหาได้อย่างไร

---

*ส่วนที่เหลือของไฟล์นี้มาจากต้นทาง และอธิบาย Rattle ตามที่ Anthropic เผยแพร่*

> [!WARNING]
> Rattle ยังไม่ผ่านการตรวจสอบความปลอดภัย และไม่ควรใช้เพื่อนำไปใช้หรือทวนสอบโค้ดที่ไม่น่าเชื่อถือหรือประสงค์ร้าย

Rattle เป็นภาษาชนิดแบบพึ่งพาคล้าย Rust ที่มีเป้าหมายดังนี้:

- **ความถูกต้อง**: Rattle ทำให้ทวนสอบโปรแกรมทั่วไปได้ครบจนถึงไบต์ของไฟล์ปฏิบัติการบนซีพียูเป้าหมาย รับประกันความปลอดภัยของหน่วยความจำโดยปริยาย ขยายไปถึงการพิสูจน์ความถูกต้องเชิงหน้าที่ของระบบใหญ่ และระบุข้อสมมติเรื่องสภาพแวดล้อมอย่างชัดเจน
- **คอมไพล์เร็ว**: Rattle ตั้งเป้าสร้างแบบดีบักเร็วกว่า Rust 10 เท่าและสร้างแบบเพิ่มส่วนได้เร็ว: ไม่ถึง 100ms จากแก้ไขถึงไบนารีในโหมดเพิ่มส่วน
- **ไบนารีเร็ว**: Rattle แสดงออกได้เท่า Rust และเหมาะกับการเขียนโปรแกรมระบบระดับล่าง ตั้งแต่เคอร์เนลและไดรเวอร์ไปจนถึงรันไทม์ของภาษาและระบบกระจาย มีแบ็กเอนด์ O3 ของตัวเองที่ทวนสอบครบถ้วนและแข่งขันกับ LLVM O3 ได้

เราสร้าง Rattle เพื่อให้พัฒนาโปรแกรมทั่วไปที่เร็วได้พร้อมการรับประกันความถูกต้องที่แข็งแรงและฐานที่เชื่อถือค่อนข้างเล็ก ออกแบบให้ขยายตามฐานโค้ดที่ใหญ่ขึ้นและโมเดลที่ฉลาดขึ้น: โมเดลที่ฉลาดขึ้นช่วยทำบทพิสูจน์เชิงกลของการใช้งานที่ซับซ้อนขึ้นเรื่อย ๆ เราเชื่อว่าการทวนสอบเชิงรูปนัยเป็นเทคนิคหลักของซอฟต์แวร์ที่ถูกต้องและปลอดภัยเมื่อโมเดลภาษาเขียนโค้ดส่วนใหญ่

repository มีองค์ประกอบหลักดังนี้:

| ไดเรกทอรี | เนื้อหา |
|---|---|
| [`rattle/`](../../rattle/README.md) | ภาษา Rattle: คอมไพเลอร์ ตรรกะโปรแกรม ไลบรารีมาตรฐาน ตัวอย่าง |
| [`antt/`](../../antt/README.md) | AnTT: ทฤษฎีชนิดแบบพึ่งพาและผู้ช่วยพิสูจน์สำหรับสัญญาและบทพิสูจน์ |
| [`x86-model/`](../../x86-model/README.md) | แบบจำลองรูปนัยของโปรเซสเซอร์ x86 และโพรเซส Linux ใน Lean และ AnTT |

## ทัวร์สั้น ๆ

ฟังก์ชันใน Rattle มีสัญญาด้วย `requires` และ `ensures` ที่เขียนใน AnTT ตัวอย่างเช่น [ตัวเข้าถึง `Vec` นี้](../../rattle/tests/programs/vec/vec/src/lib.rt) ไม่ตรวจขอบเขต เพราะผู้เรียกทุกรายพิสูจน์ว่าดัชนีอยู่ในช่วง

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle มีอรรถศาสตร์รูปนัยที่นิยามครบสำหรับ MIR ซึ่งเป็นตัวแทนระดับกลางของคอมไพเลอร์ และสัญญาของฟังก์ชันกลายเป็นภาระพิสูจน์บน MIR จากนั้นคอมไพเลอร์ลดระดับ MIR ผ่านแบ็กเอนด์ที่ทวนสอบแล้วเป็นไฟล์ปฏิบัติการ x86 Linux และทุกแบ็กเอนด์ต้องพิสูจน์ว่ารักษาความหมายของโปรแกรมต้นฉบับ ภาษาระดับผิวยังไม่มีอรรถศาสตร์ที่นิยาม การลดระดับซอร์ส Rattle เป็น MIR โดยฟรอนต์เอนด์จึงต้องเชื่อถือเอา

ตัวคอมไพเลอร์เอง [bootstrap จาก AnTT โดยตรง](../../rattle/README.md#bootstrapping) อ่านเพิ่มใน [แบบจำลองภัยคุกคาม](../../rattle/docs/THREAT_MODEL.md)

## การสาธิต

### Rattle

- [คอมไพเลอร์ที่ทวนสอบแล้ว](../../rattle/examples/exprc/README.md) จากภาษานิพจน์เล็ก ๆ เป็นไฟล์ปฏิบัติการ x86 ข้อกำหนดมีเพียงอินเทอร์พรีเตอร์ และทฤษฎีบทมีบรรทัดเดียว: เมื่อ Linux โหลดและรันไบต์ผลลัพธ์ จะพิมพ์สิ่งที่อินเทอร์พรีเตอร์คืนค่า
- [ไลบรารี zlib ที่ทวนสอบแล้ว](../../rattle/examples/zlib/README.md) คลายไฟล์ทั้งไฟล์เร็วกว่า libdeflate ซึ่งเป็นไลบรารีไม่ทวนสอบที่เร็วที่สุด ราว 1.5 เท่าในการวัดเบื้องต้นของเรา การใช้งานสามแบบตรงตามข้อกำหนด 500 บรรทัดเดียวกัน และแม้แต่ assembly AVX-512 แบบฝังในโค้ดก็พิสูจน์แล้ว
- [ตัวติดตามรังสีที่ทวนสอบแล้ว](../../rattle/examples/ray_tracer/README.md) พิสูจน์ตั้งแต่ฟิสิกส์บนจำนวนจริงลงไปถึงจุดลอยตัว SIMD และเธรด ข้อกำหนดลู่เข้าสู่สมการเรนเดอร์อย่างพิสูจน์ได้ และการใช้งานเทียบกับตัวติดตามรังสีระดับผลิตภัณฑ์บนรูปทรงหลายล้านชิ้นได้ (เบื้องต้น)

### AnTT

- [Mathlib ของ Lean เกือบทั้งหมด](../../antt/mathlib/README.md) เป็นไลบรารี AnTT: ทฤษฎีบทกว่า 230,000 ข้อ แปลและตรวจแล้ว
- [บทพิสูจน์ Lean ที่มีอยู่ของสมมติฐานรีมันน์แบบทั่วไป](../../antt/mathlib/README.md) ซึ่งต่อยอดจากบทพิสูจน์ของ Levent Alpöge ร่วมกับ Claude ถูกแปลเป็นพจน์ AnTT ขนาด 1.4 GB และตรวจแล้ว ตัวตรวจเดียวกับที่ใช้กับโปรแกรม Rattle ของคุณไปถึงคณิตศาสตร์ระดับวิจัย หมายเหตุ: บทพิสูจน์นี้ยังไม่ผ่านการประเมินโดยผู้ทรงคุณวุฒิ

### แบบจำลองรูปนัยของโปรเซสเซอร์ x86

- [แบบจำลองบูต Linux ได้](../../x86-model/x86-examples/README.md) ตั้งแต่รีเซ็ตถึงเชลล์บนสี่ซีพียู และบูต Linux ตัวที่สองในเครื่องเสมือนได้ แบบจำลองรันได้ (ใน Lean) และสมบูรณ์พอจะรันเคอร์เนลจริง
- [แอปพลิเคชันผู้ใช้เต็มรูปแบบ](../../x86-model/x86-examples/README.md) รันได้: GCC, Python, Java พร้อม JIT, nginx และ Doom แม้แต่ Lean ก็รันบนแบบจำลองและตรวจบทพิสูจน์เกี่ยวกับตัวแบบจำลองบนนั้น
- [คอมไพเลอร์ภาษานิพจน์เล็กที่ทวนสอบใน Lean](../../x86-model/x86-demo/README.md) ซึ่งเป็นคู่แฝดของตัวใน Rattle แสดงให้เห็นว่าโปรแกรมถูกพิสูจน์เทียบกับแบบจำลองอย่างไร

## เริ่มต้น

- หากจะเขียนโปรแกรม Rattle ให้ [สร้างคอมไพเลอร์](../../rattle/README.md#building-from-source) และอ่าน [คู่มือ](../../rattle/docs/GUIDE.md)
- หากจะเรียน AnTT ให้อ่าน [บทเรียน](../../antt/docs/primer.md)
- ถ้าคุณทำงานกับโมเดล AI ให้ส่ง [skills](../../skills) ให้มัน ใช้รูปแบบ Agent Skills จึงคัดลอกลงไดเรกทอรี skills ของเครื่องมือคุณได้
- หากจะรันไบนารีบนแบบจำลองซีพียู x86 ให้ทำตาม [ขั้นตอนการสร้าง](../../x86-model/README.md#building) และดู [แอปสาธิต](../../x86-model/x86-examples/README.md)

## ข้อพิจารณาด้านความปลอดภัย

[แบบจำลองภัยคุกคาม](../../rattle/docs/THREAT_MODEL.md) แสดงฐานที่เชื่อถือและช่องว่างที่ทราบ ฐานที่เชื่อถือของตัวตรวจบทพิสูจน์อยู่ใน [README ของ AnTT](../../antt/README.md#trusted-base)

- ทั้ง AnTT และ Rattle มีช่องว่างที่ทราบอยู่และอาจมีอีก โปรดอย่าใช้งานจริง
- การ bootstrap toolchain ของ Rattle อาศัย AnTT ซึ่งยังไม่ได้ทวนสอบและใช้ toolchain ของ Rust ทฤษฎีบทเกี่ยวกับคอมไพเลอร์ Rattle ไม่ได้ถ่ายโอนไปยังไฟล์ปฏิบัติการ `rattle` อย่างเคร่งครัด เพราะลิงก์แบบสถิตกับ AnTT และ musl
- บทพิสูจน์ของเราจบที่แบบจำลองของ x86 และ Linux ซึ่งความตรงกับความจริงมาจากการทดสอบ ไม่ใช่การพิสูจน์ แบบจำลองสมมติเรื่องสภาพแวดล้อมที่ไม่มีสิ่งใดตรวจขณะรัน เช่น โปรเซสเซอร์และเคอร์เนลไม่มีบั๊ก ไม่มีดีบักเกอร์ต่ออยู่ และไม่มีใคร (รวมถึงตัวโปรแกรมเอง) เขียนหน่วยความจำของมันผ่าน `/proc` ดู [สรุปแบบจำลองภัยคุกคาม](../../rattle/docs/THREAT_MODEL.md#the-machine) และรายการข้อสมมติเต็มของ [Linux](../../x86-model/x86-user/docs/CLAIM.md) และ [โปรเซสเซอร์](../../x86-model/x86/docs/CLAIM.md)
- การตรวจไม่ป้องกันไฟล์สร้างที่ประสงค์ร้ายหรือแคชปลอม อย่าใช้แคช AnTT หรือ Bazel ร่วมกับคนหรืองานที่คุณไม่เชื่อถือ
- Rattle ไม่รับประกันสิ่งใดกับโปรแกรมที่สร้างโดยไม่มีบทพิสูจน์
- สคริปต์ในไดเรกทอรี `tools` และ `tests` ใช้กับข้อมูลนำเข้าที่เชื่อถือได้เท่านั้น

## ปัญหาที่ยังเปิด

- **Effects**: สัญญาบอกได้ว่าฟังก์ชันเรียก syscall ใด และอาจ panic หรือไม่จบหรือไม่ แต่ข้ออ้างแต่ละอย่างมีกลไกของตัวเอง จะรวมเป็นระบบ effect ในภาษาระดับผิวได้ไหม?
- **ความอ่านง่ายของสัญญา**: จะทำให้คนที่ไม่รู้ AnTT เข้าใจสัญญาได้อย่างไร จะสร้าง "หลุมแห่งความสำเร็จ" สำหรับการใช้วิธีรูปนัยได้อย่างไร
- **พิสูจน์ว่าสแตกหรือฮีปไม่หมดจนพัง**: อรรถศาสตร์ของ Rattle จำลองเรื่องนี้แต่ยังไม่ตัดออก ขีดจำกัดทรัพยากรควรอยู่ในสัญญาอย่างไรและส่งต่อไปยังแบ็กเอนด์ที่ปรับแต่งอย่างไร
- **พิสูจน์ liveness และเวลาคงที่**: เราพิสูจน์การจบการทำงานได้ แต่ยังพิสูจน์ liveness หรือคุณสมบัติความปลอดภัยเรื่องเวลาและช่องทางข้างเคียงไม่ได้
- **บทพิสูจน์สำหรับ FFI**: การเรียก C ถือสัญญาที่ระบุเป็นสัจพจน์ และไม่มีทฤษฎีบทครอบคลุมไบนารีสุดท้าย จะเชื่อมทฤษฎีบทข้ามภาษาได้ง่ายไหม?
- **Rattle สำหรับพัฒนาเคอร์เนล**: Rattle เหมาะกับเคอร์เนลที่ต้องการความมั่นใจสูง แต่ต้องมีเป้าหมายแบบเอกเทศ แบบจำลองฮาร์ดแวร์ และส่วน assembly นอกข้อตกลงการเรียก
- **เป้าหมายเพิ่มเติม**: จะพิสูจน์ crate ไลบรารีสำหรับสถาปัตยกรรมและระบบปฏิบัติการต่าง ๆ ได้อย่างไร ตอนนี้รองรับเฉพาะ x86-64 Linux ที่ไม่มี glibc
- **ขยายการทวนสอบ**: วันนี้ Rattle ทวนสอบโพรเซสผู้ใช้ Linux หนึ่งตัว จะไปถึงทฤษฎีบทของระบบกระจายขนาดใหญ่ได้อย่างไร
- **การนำมาใช้ทีละน้อย**: จะทำให้นำ Rattle มาใช้ทีละขั้นในกราฟ crate ของ Rust ที่มีอยู่ และจากระบบนิเวศอย่าง JavaScript, JVM และ .NET ได้ง่ายอย่างไร
- **เครื่องมือและแพ็กเกจ**: Rattle ยังสมมติว่าใช้ monorepo ที่จัดการด้วย Bazel และไม่มีทะเบียนแพ็กเกจ

## กิตติกรรมประกาศ

Rattle สร้างบนงานหลายทศวรรษของชุมชนภาษาโปรแกรม เราเป็นหนี้สิ่งเหล่านี้มากที่สุด:

- **Rust**: ไวยากรณ์ ระบบชนิด MIR และไลบรารีมาตรฐานของ Rattle ตามแบบ Rust และการตรวจการยืมตามแบบ Polonius การออกแบบ pinning มาจากงานเขียนของ withoutboats โดยเฉพาะ Pinned Places (withoutboats, 2024)
- **RustBelt และงานต่อยอด**: ตรรกะโปรแกรมของเราสร้างบน Iris (Jung et al., JFP 2018), RustBelt (Jung et al., POPL 2018), RustBelt Meets Relaxed Memory (Dang et al., POPL 2020), RustHornBelt (Matsushita et al., PLDI 2022), RefinedRust (Gäher et al., PLDI 2024), งานต่อเนื่อง (Gäher et al., OOPSLA 2026) และ Nola (Matsushita et al., PLDI 2025)
- **อรรถศาสตร์**: อรรถศาสตร์ของ MIR อาศัย MiniRust, Miri (Jung et al., POPL 2026), Interaction Trees (Xia et al., POPL 2020), Choice Trees (Chappe et al., POPL 2023) และ VIP (Lepigre et al., POPL 2022)
- **การจบการทำงานและการปราศจาก deadlock**: เราตาม Deadlock-Free Channels and Locks (Leino et al., ESOP 2010), Modular Termination Verification (Jacobs et al., ECOOP 2015) และ Ghost Signals (Reinhard et al., CAV 2021)
- **การคอมไพล์ที่ทวนสอบแล้ว**: บทพิสูจน์แบ็กเอนด์ของเราตามบทความ CompCert (Leroy, CACM 2009) และ Concurrent CompCert (Cuellar et al., Princeton TR 2020) และ Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency (Cho et al., PLDI 2022)
- **คอมไพเลอร์และรันไทม์**: เรารับรูปแบบ generic จาก Swift การปรับแต่งหลายอย่างจาก LLVM การออกแบบคอมไพเลอร์แบบเน้นข้อมูลจาก Zig และการออกแบบตัวจัดสรรจาก Mimalloc (Leijen et al., APLAS 2019)
- **ทฤษฎีชนิด**: AnTT ใช้ทฤษฎีชนิดลูกบาศก์แบบคาร์ทีเซียน (Angiuli et al., MSCS 2021) กับชนิดอุปนัยระดับสูง (Cavallo et al., POPL 2019) อาศัย cooltt, redtt, Agda, cctt และ smalltt ของ András Kovács และไลบรารีตามแบบ Lean และ Mathlib
- **การจำลองโปรเซสเซอร์และหน่วยความจำ**: เราใช้อรรถศาสตร์เชิงปฏิบัติการแบบไม่เชิงกำหนดตามมาตรฐานของโปรเซสเซอร์ x86 อรรถศาสตร์คำสั่งอาศัยคู่มือของ Intel และ AMD และการสังเคราะห์ข้อมูลทดลองที่สังเกตได้ คล้าย Stratified Synthesis (Heule et al., PLDI 2016) แบบจำลองหน่วยความจำคือ x86-TSO (Sewell et al., CACM 2010)

รายการเต็ม: [งานที่เกี่ยวข้องของ Rattle](../../rattle/RELATED_WORK.md), [เอกสารอ้างอิงของ AnTT](../../antt/docs/sources.md) และ [notices](../../NOTICE)

## ขอบคุณ

ขอบคุณ [GitHub](https://github.com), [CodeRabbit](https://www.coderabbit.ai) และ [Latchkey](https://latchkey.dev) ที่สนับสนุน Open Rattle

<a href="https://latchkey.dev/open-source?utm_source=oss-badge"><img src="https://raw.githubusercontent.com/latchkey-dev/badges/main/latchkey-open-source-badge.png" alt="Latchkey Open Source Program" height="28"></a>

## สัญญาอนุญาต

Copyright 2026 Anthropic PBC

โค้ดอยู่ภายใต้ [Apache License 2.0](../../LICENSE) เว้นแต่ไฟล์ `NOTICE` หรือสัญญาอนุญาตของไดเรกทอรีจะระบุเป็นอื่น [`NOTICE`](../../NOTICE) บันทึกประกาศเกี่ยวกับผลงานของผู้อื่น
