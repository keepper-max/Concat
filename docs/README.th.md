# 守密人

![守密人](../assets/brand/shoumirencut.png)

> This is the 守密人 fork maintained by keepper-max. No installers have been published by this fork yet. Upstream authorship and licensing notices are preserved in the repository.

[🇬🇧 English](../README.md) · [🇩🇪 Deutsch](README.de.md) · [🇪🇸 Español](README.es.md) · [🇫🇷 Français](README.fr.md) · [🇮🇹 Italiano](README.it.md) · [🇳🇱 Nederlands](README.nl.md) · [🇵🇱 Polski](README.pl.md) · [🇧🇷 Português (Brasil)](README.pt-BR.md) · [🇷🇺 Русский](README.ru.md) · [🇺🇦 Українська](README.uk.md) · [🇹🇷 Türkçe](README.tr.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇭🇷 Hrvatski](README.hr.md) · [🇭🇺 Magyar](README.hu.md) · [🇮🇩 Bahasa Indonesia](README.id.md) · [🇻🇳 Tiếng Việt](README.vi.md) · **🇹🇭 ไทย** · [🇯🇵 日本語](README.ja.md) · [🇰🇷 한국어](README.ko.md) · [🇨🇳 简体中文](README.zh-Hans.md) · [🇹🇼 繁體中文](README.zh-TW.md) · [🇸🇦 العربية](README.ar.md) · [🇮🇱 עברית](README.he.md) · [🇮🇷 فارسی](README.fa.md) · [🇮🇳 हिन्दी](README.hi.md) · [🇵🇰 اردو](README.ur.md) · [🇧🇩 বাংলা](README.bn.md)

> แปลจาก README ภาษาอังกฤษ ณ วันที่ 11 ตุลาคม 2026 ฉบับภาษาอังกฤษคือฉบับที่ได้รับการอัปเดตอยู่เสมอ


## เกี่ยวกับ 守密人

守密人 คือโปรแกรมตัดต่อวิดีโอที่ฟรีและเป็นโอเพนซอร์ส บน macOS, Windows, Linux และ Android ทำได้ครบในสิ่งที่งานตัดต่อส่วนใหญ่ต้องใช้ ทั้งคำบรรยายอัตโนมัติ แปลงข้อความเป็นเสียงพูด ลบพื้นหลัง แอนิเมชันคีย์เฟรม เอฟเฟกต์และไตเติล ตัดต่อหลายแทร็ก และส่งออก 4K โดยไม่มีข้อแม้ใด ๆ ไม่มีลายน้ำ ไม่ต้องมีบัญชี ไม่ต้องสมัครสมาชิก ไม่ต้องอัปโหลด

ทุกอย่างทำงานบนเครื่องของคุณเอง ด้วยเอนจิน Rust แบบเนทีฟพร้อมตัวคอมโพสิตบน GPU ติดตั้ง ลากฟุตเทจเข้ามา แล้วตัดได้เลย โมเดล AI สำหรับคำบรรยาย เสียงพูด และการตัดพื้นหลัง ดาวน์โหลดครั้งเดียวจากหน้าการตั้งค่า แล้วหลังจากนั้นก็ใช้งานแบบออฟไลน์ได้ ฟุตเทจของคุณไม่เคยออกจากดิสก์ของคุณ

**เหมาะสำหรับ:** TikTok, Reels และ Shorts, วิดีโอ YouTube, วิดีโอสอนและการบันทึกหน้าจอ, คลิปพอดแคสต์, มีม

## จุดเด่น

- 🚫 **ไม่มีลายน้ำ ไม่ต้องมีบัญชี ไม่มีส่วนที่ต้องจ่ายเงินเพื่อปลดล็อก** ตลอดไป
- 🔒 **ทำงานบนเครื่อง 100%** ไม่มีอะไรถูกอัปโหลด ใช้งานออฟไลน์ได้
- 💬 **คำบรรยายอัตโนมัติ** ใช้ Whisper บนเครื่อง เลือกขนาดโมเดล แล้วรับคำบรรยายพร้อมสไตล์บนไทม์ไลน์
- 🗣️ **แปลงข้อความเป็นเสียงพูด + โคลนเสียง** เสียงฟรีที่ทำงานบนเครื่อง หรือเสียงใดก็ได้จากการบันทึกเพียงไม่กี่วินาที
- 🧍 **ลบพื้นหลัง** คน วัตถุ หรือจะระบายมาสก์เองก็ได้
- 🎞️ **คีย์เฟรม** ตำแหน่ง สเกล การหมุน ความทึบ ระดับเสียง พารามิเตอร์ของเอฟเฟกต์ มีตัวแก้ไขเส้นโค้งในตัว
- ✨ **เอฟเฟกต์ ฟิลเตอร์ และทรานซิชัน 100 แบบ** เรนเดอร์ด้วย GPU เห็นผลสดในหน้าพรีวิว
- ✂️ **ตัดได้รวดเร็ว** แยกคลิป ทริม ripple รวมคลิป เฟรมค้าง ปรับความเร็ว และมีไทม์ไลน์แบบแม่เหล็กถ้าต้องการ
- 🎚️ **หลายแทร็ก หลายไทม์ไลน์** ตัดได้หลายเวอร์ชันในโปรเจกต์เดียว โหมดผสม ครอป พลิกภาพ
- 📝 **ไตเติล** ฟอนต์ เส้นขอบ เงา แผ่นพื้นหลัง พร้อมพรีเซ็ตให้เริ่มต้น
- 🎙️ **ปรับเสียงพูดให้สะอาดด้วยสวิตช์เดียว** ลดเสียงรบกวน ทำให้เสียงพูดชัดขึ้น ปรับระดับความดังให้เท่ากัน แถมเสียงชิปมังก์ หุ่นยนต์ โทรศัพท์ และอื่น ๆ อีกมาก
- 📤 **ส่งออก** H.264, HEVC, AV1 สูงสุด 4K 60 สี 10 บิต
- 🦀 **เอนจิน Rust แบบเนทีฟ** คอมโพสิตบน GPU, พร็อกซี, ถอดรหัสด้วยฮาร์ดแวร์ เลื่อนดูวิดีโอ 4K ได้ลื่นไหล
- 🤖 **สั่งงานด้วยสคริปต์ได้** มี API แบบ JSON-RPC ที่สคริปต์และเอเจนต์ AI ใช้ตัดต่อวิดีโอได้ ถ้าบิลด์จากซอร์สโค้ดจะได้เครื่องมือบรรทัดคำสั่งเพิ่มมาด้วย
- 🖥️ **macOS, Windows, Linux, Android** 27 ภาษา แอปเดียวกัน ไฟล์โปรเจกต์เดียวกัน

## Build and automation

[Build from source](../src/README.md) · [MCP](MCP.md) · [Project and issues](https://github.com/keepper-max/Concat) · [Brand changes](../REBRANDING.md)

The internal executable and crate names remain `shoumirencut`; Rust crate and protocol IDs retain their original names for compatibility. Product display names and installation identities use 守密人. Model downloads retain their upstream sources.

## Licence and origin

This fork is based on [Concat](https://github.com/jub0t/Concat). Code remains [AGPL-3.0-or-later](../LICENSE). [LICENSING.md](../LICENSING.md), [TRADEMARK.md](../TRADEMARK.md) and [CLA.md](../CLA.md) describe upstream rights and policies; they do not grant this fork a commercial licence.
