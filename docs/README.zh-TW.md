# 守密人

![守密人](../assets/brand/shoumirencut.png)

> This is the 守密人 fork maintained by keepper-max. No installers have been published by this fork yet. Upstream authorship and licensing notices are preserved in the repository.

[🇬🇧 English](../README.md) · [🇩🇪 Deutsch](README.de.md) · [🇪🇸 Español](README.es.md) · [🇫🇷 Français](README.fr.md) · [🇮🇹 Italiano](README.it.md) · [🇳🇱 Nederlands](README.nl.md) · [🇵🇱 Polski](README.pl.md) · [🇧🇷 Português (Brasil)](README.pt-BR.md) · [🇷🇺 Русский](README.ru.md) · [🇺🇦 Українська](README.uk.md) · [🇹🇷 Türkçe](README.tr.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇭🇷 Hrvatski](README.hr.md) · [🇭🇺 Magyar](README.hu.md) · [🇮🇩 Bahasa Indonesia](README.id.md) · [🇻🇳 Tiếng Việt](README.vi.md) · [🇹🇭 ไทย](README.th.md) · [🇯🇵 日本語](README.ja.md) · [🇰🇷 한국어](README.ko.md) · [🇨🇳 简体中文](README.zh-Hans.md) · **🇹🇼 繁體中文** · [🇸🇦 العربية](README.ar.md) · [🇮🇱 עברית](README.he.md) · [🇮🇷 فارسی](README.fa.md) · [🇮🇳 हिन्दी](README.hi.md) · [🇵🇰 اردو](README.ur.md) · [🇧🇩 বাংলা](README.bn.md)

> 譯自 2026 年 10 月 11 日的英文 README。以英文版為準，它才是持續更新的版本。


## 關於

守密人 是一款免費、開源的影片編輯器，支援 macOS、Windows、Linux 與 Android。它涵蓋了大多數剪輯所需的功能：自動字幕、文字轉語音、背景移除、關鍵影格動畫、特效與標題、多軌剪輯、4K 輸出。而且沒有任何陷阱：無浮水印、不需帳號、不需訂閱、不上傳。

一切都在本機執行，基於帶 GPU 合成器的原生 Rust 引擎。安裝、拖入素材、開剪。字幕、語音與去背所用的 AI 模型只需在設定中下載一次，之後離線可用。您的素材永遠不會離開您的硬碟。

**適合：** TikTok、Reels 與 Shorts，YouTube 影片，教學與螢幕錄影，Podcast 片段，迷因。

## 亮點

- 🚫 **無浮水印。無帳號。無付費牆。** 永遠如此。
- 🔒 **100 % 本機。** 不上傳任何內容。離線可用。
- 💬 **自動字幕。** 本機 Whisper。選一個模型大小，帶樣式的字幕就排進時間軸。
- 🗣️ **文字轉語音 + 聲音複製。** 免費的本機聲音，或用幾秒鐘錄音複製任何聲音。
- 🧍 **背景移除。** 人物、物體，或者自己塗抹遮罩。
- 🎞️ **關鍵影格。** 位置、縮放、旋轉、不透明度、音量、特效參數。內建曲線編輯器。
- ✨ **100 種特效、濾鏡與轉場。** GPU 算繪，預覽中即時呈現。
- ✂️ **快剪。** 分割、修剪、漣漪、合併、定格、變速。想要的話還有磁性時間軸。
- 🎚️ **多軌、多時間軸。** 一個專案裡放多個剪輯版本。混合模式、裁切、翻轉。
- 📝 **標題。** 字型、描邊、陰影、背景底板。有預設可作起點。
- 🎙️ **一鍵人聲淨化。** 降噪、增強人聲、響度均衡。還有花栗鼠、機器人、電話等效果。
- 📤 **輸出。** H.264、HEVC、AV1。最高 4K 60，10 位元色彩。
- 🦀 **原生 Rust 引擎。** GPU 合成器、代理、硬體解碼。4K 拖曳也順暢。
- 🤖 **可指令碼化。** 提供 JSON-RPC API，指令碼與 AI 代理可以用它剪影片。從原始碼建置還會加上命令列工具。
- 🖥️ **macOS、Windows、Linux、Android。** 27 種語言。同一個應用程式，同樣的專案檔。

## Build and automation

[Build from source](../src/README.md) · [MCP](MCP.md) · [Project and issues](https://github.com/keepper-max/Concat) · [Brand changes](../REBRANDING.md)

The internal executable and crate names remain `shoumirencut`; Rust crate and protocol IDs retain their original names for compatibility. Product display names and installation identities use 守密人. Model downloads retain their upstream sources.

## Licence and origin

This fork is based on [Concat](https://github.com/jub0t/Concat). Code remains [AGPL-3.0-or-later](../LICENSE). [LICENSING.md](../LICENSING.md), [TRADEMARK.md](../TRADEMARK.md) and [CLA.md](../CLA.md) describe upstream rights and policies; they do not grant this fork a commercial licence.
