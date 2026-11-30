# 守密人

![守密人](../assets/brand/shoumirencut.png)

> This is the 守密人 fork maintained by keepper-max. No installers have been published by this fork yet. Upstream authorship and licensing notices are preserved in the repository.

[🇬🇧 English](../README.md) · [🇩🇪 Deutsch](README.de.md) · [🇪🇸 Español](README.es.md) · [🇫🇷 Français](README.fr.md) · [🇮🇹 Italiano](README.it.md) · [🇳🇱 Nederlands](README.nl.md) · [🇵🇱 Polski](README.pl.md) · [🇧🇷 Português (Brasil)](README.pt-BR.md) · [🇷🇺 Русский](README.ru.md) · [🇺🇦 Українська](README.uk.md) · [🇹🇷 Türkçe](README.tr.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇭🇷 Hrvatski](README.hr.md) · [🇭🇺 Magyar](README.hu.md) · [🇮🇩 Bahasa Indonesia](README.id.md) · **🇻🇳 Tiếng Việt** · [🇹🇭 ไทย](README.th.md) · [🇯🇵 日本語](README.ja.md) · [🇰🇷 한국어](README.ko.md) · [🇨🇳 简体中文](README.zh-Hans.md) · [🇹🇼 繁體中文](README.zh-TW.md) · [🇸🇦 العربية](README.ar.md) · [🇮🇱 עברית](README.he.md) · [🇮🇷 فارسی](README.fa.md) · [🇮🇳 हिन्दी](README.hi.md) · [🇵🇰 اردو](README.ur.md) · [🇧🇩 বাংলা](README.bn.md)

> Dịch từ README tiếng Anh ngày 11 tháng 10 năm 2026. Bản tiếng Anh là bản được cập nhật thường xuyên.


## Giới thiệu

守密人 là trình biên tập video miễn phí, mã nguồn mở cho macOS, Windows, Linux và Android. Nó có những gì phần lớn các bản dựng cần: phụ đề tự động, chuyển văn bản thành giọng nói, xóa nền, hoạt ảnh keyframe, hiệu ứng và tiêu đề, cắt nhiều track, xuất 4K. Không có bất kỳ ràng buộc nào: không watermark, không tài khoản, không đăng ký, không tải lên.

Mọi thứ chạy cục bộ trên engine Rust gốc với trình tổng hợp GPU. Cài đặt, kéo thả footage, cắt. Các mô hình AI cho phụ đề, giọng nói và tách nền tải một lần từ Cài đặt và sau đó hoạt động ngoại tuyến. Footage của bạn không bao giờ rời khỏi ổ đĩa của bạn.

**Phù hợp cho:** TikTok, Reels và Shorts, video YouTube, hướng dẫn và ghi màn hình, trích đoạn podcast, meme.

## Điểm nổi bật

- 🚫 **Không watermark. Không tài khoản. Không tường phí.** Mãi mãi.
- 🔒 **100 % cục bộ.** Không tải lên gì cả. Hoạt động ngoại tuyến.
- 💬 **Phụ đề tự động.** Whisper cục bộ. Chọn kích thước mô hình, nhận phụ đề có kiểu dáng trên timeline.
- 🗣️ **Chuyển văn bản thành giọng nói + nhân bản giọng.** Giọng cục bộ miễn phí, hoặc bất kỳ giọng nào từ vài giây ghi âm.
- 🧍 **Xóa nền.** Người, vật thể, hoặc tự vẽ mặt nạ.
- 🎞️ **Keyframe.** Vị trí, tỷ lệ, xoay, độ mờ, âm lượng, tham số hiệu ứng. Trình chỉnh sửa đường cong tích hợp.
- ✨ **100 hiệu ứng, bộ lọc và chuyển cảnh.** Kết xuất bằng GPU, xem trực tiếp trong bản xem trước.
- ✂️ **Cắt nhanh.** Tách, cắt gọt, ripple, gộp, đóng băng khung hình, tốc độ. Timeline từ tính nếu bạn muốn.
- 🎚️ **Nhiều track, nhiều timeline.** Nhiều bản dựng trong một dự án. Chế độ hòa trộn, cắt khung, lật.
- 📝 **Tiêu đề.** Phông chữ, viền, bóng đổ, nền. Preset để bắt đầu.
- 🎙️ **Làm sạch giọng nói bằng một công tắc.** Khử ồn, tăng cường giọng, cân bằng âm lượng. Thêm giọng sóc, robot, điện thoại và các bạn.
- 📤 **Xuất.** H.264, HEVC, AV1. Lên đến 4K 60, màu 10-bit.
- 🦀 **Engine Rust gốc.** Trình tổng hợp GPU, proxy, giải mã phần cứng. Tua 4K mượt mà.
- 🤖 **Có thể lập trình.** API JSON-RPC để script và các tác nhân AI cắt video. Bản dựng từ mã nguồn có thêm công cụ dòng lệnh.
- 🖥️ **macOS, Windows, Linux, Android.** 27 ngôn ngữ. Cùng một ứng dụng, cùng tệp dự án.

## Build and automation

[Build from source](../src/README.md) · [MCP](MCP.md) · [Project and issues](https://github.com/keepper-max/Concat) · [Brand changes](../REBRANDING.md)

The internal executable and crate names remain `shoumirencut`; Rust crate and protocol IDs retain their original names for compatibility. Product display names and installation identities use 守密人. Model downloads retain their upstream sources.

## Licence and origin

This fork is based on [Concat](https://github.com/jub0t/Concat). Code remains [AGPL-3.0-or-later](../LICENSE). [LICENSING.md](../LICENSING.md), [TRADEMARK.md](../TRADEMARK.md) and [CLA.md](../CLA.md) describe upstream rights and policies; they do not grant this fork a commercial licence.
