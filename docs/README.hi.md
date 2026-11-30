# 守密人

![守密人](../assets/brand/shoumirencut.png)

> This is the 守密人 fork maintained by keepper-max. No installers have been published by this fork yet. Upstream authorship and licensing notices are preserved in the repository.

[🇬🇧 English](../README.md) · [🇩🇪 Deutsch](README.de.md) · [🇪🇸 Español](README.es.md) · [🇫🇷 Français](README.fr.md) · [🇮🇹 Italiano](README.it.md) · [🇳🇱 Nederlands](README.nl.md) · [🇵🇱 Polski](README.pl.md) · [🇧🇷 Português (Brasil)](README.pt-BR.md) · [🇷🇺 Русский](README.ru.md) · [🇺🇦 Українська](README.uk.md) · [🇹🇷 Türkçe](README.tr.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇭🇷 Hrvatski](README.hr.md) · [🇭🇺 Magyar](README.hu.md) · [🇮🇩 Bahasa Indonesia](README.id.md) · [🇻🇳 Tiếng Việt](README.vi.md) · [🇹🇭 ไทย](README.th.md) · [🇯🇵 日本語](README.ja.md) · [🇰🇷 한국어](README.ko.md) · [🇨🇳 简体中文](README.zh-Hans.md) · [🇹🇼 繁體中文](README.zh-TW.md) · [🇸🇦 العربية](README.ar.md) · [🇮🇱 עברית](README.he.md) · [🇮🇷 فارسی](README.fa.md) · **🇮🇳 हिन्दी** · [🇵🇰 اردو](README.ur.md) · [🇧🇩 বাংলা](README.bn.md)

> 11 अक्टूबर 2026 को अंग्रेज़ी README से अनुवादित। अंग्रेज़ी संस्करण ही अद्यतन रखा जाता है।


## परिचय

守密人 macOS, Windows, Linux और Android के लिए एक मुफ़्त, ओपन-सोर्स वीडियो एडिटर है। ज़्यादातर एडिट में जो चाहिए, वह सब इसमें है: ऑटो-कैप्शन, टेक्स्ट-टू-स्पीच, बैकग्राउंड हटाना, कीफ़्रेम एनिमेशन, इफ़ेक्ट और टाइटल, मल्टी-ट्रैक कटिंग, 4K एक्सपोर्ट। और किसी शर्त के बिना: न वॉटरमार्क, न अकाउंट, न सब्सक्रिप्शन, न अपलोड।

सब कुछ GPU कंपोज़िटर वाले नेटिव Rust इंजन पर लोकली चलता है। इंस्टॉल करें, फ़ुटेज डालें, काटें। कैप्शन, आवाज़ और कटआउट के AI मॉडल सेटिंग्स से एक बार डाउनलोड होते हैं और उसके बाद ऑफ़लाइन काम करते हैं। आपकी फ़ुटेज कभी आपकी डिस्क से बाहर नहीं जाती।

**इनके लिए अच्छा:** TikTok, Reels और Shorts, YouTube वीडियो, ट्यूटोरियल और स्क्रीन रिकॉर्डिंग, पॉडकास्ट क्लिप, मीम।

## मुख्य बातें

- 🚫 **न वॉटरमार्क। न अकाउंट। न पेवॉल।** कभी नहीं।
- 🔒 **100 % लोकल।** कुछ भी अपलोड नहीं होता। ऑफ़लाइन काम करता है।
- 💬 **ऑटो-कैप्शन।** लोकल Whisper। मॉडल का आकार चुनें, टाइमलाइन पर स्टाइल किए कैप्शन पाएँ।
- 🗣️ **टेक्स्ट-टू-स्पीच + वॉइस क्लोनिंग।** मुफ़्त लोकल आवाज़ें, या कुछ सेकंड की रिकॉर्डिंग से कोई भी आवाज़।
- 🧍 **बैकग्राउंड हटाना।** लोग, वस्तुएँ, या मास्क खुद पेंट करें।
- 🎞️ **कीफ़्रेम।** स्थिति, स्केल, घुमाव, अपारदर्शिता, वॉल्यूम, इफ़ेक्ट पैरामीटर। कर्व एडिटर बिल्ट-इन।
- ✨ **100 इफ़ेक्ट, फ़िल्टर और ट्रांज़िशन।** GPU से रेंडर, प्रीव्यू में लाइव।
- ✂️ **तेज़ी से काटें।** स्प्लिट, ट्रिम, रिपल, मर्ज, फ़्रीज़ फ़्रेम, स्पीड। चाहें तो मैग्नेटिक टाइमलाइन।
- 🎚️ **मल्टी-ट्रैक, मल्टी-टाइमलाइन।** एक प्रोजेक्ट में कई कट। ब्लेंड मोड, क्रॉप, फ़्लिप।
- 📝 **टाइटल।** फ़ॉन्ट, स्ट्रोक, शैडो, बैकग्राउंड प्लेट। शुरू करने के लिए प्रीसेट।
- 🎙️ **एक स्विच से आवाज़ की सफ़ाई।** शोर हटाएँ, आवाज़ निखारें, लाउडनेस बराबर करें। साथ में चिपमंक, रोबोट, टेलीफ़ोन वगैरह।
- 📤 **एक्सपोर्ट।** H.264, HEVC, AV1। 4K 60 तक, 10-बिट रंग।
- 🦀 **नेटिव Rust इंजन।** GPU कंपोज़िटर, प्रॉक्सी, हार्डवेयर डिकोड। 4K आसानी से स्क्रब होता है।
- 🤖 **स्क्रिप्ट किया जा सकता है।** एक JSON-RPC API, जिससे स्क्रिप्ट और AI एजेंट वीडियो काट सकते हैं। सोर्स से बिल्ड करने पर एक कमांड-लाइन टूल भी मिलता है।
- 🖥️ **macOS, Windows, Linux, Android।** 27 भाषाएँ। वही ऐप, वही प्रोजेक्ट फ़ाइलें।

## Build and automation

[Build from source](../src/README.md) · [MCP](MCP.md) · [Project and issues](https://github.com/keepper-max/Concat) · [Brand changes](../REBRANDING.md)

The internal executable and crate names remain `shoumirencut`; Rust crate and protocol IDs retain their original names for compatibility. Product display names and installation identities use 守密人. Model downloads retain their upstream sources.

## Licence and origin

This fork is based on [Concat](https://github.com/jub0t/Concat). Code remains [AGPL-3.0-or-later](../LICENSE). [LICENSING.md](../LICENSING.md), [TRADEMARK.md](../TRADEMARK.md) and [CLA.md](../CLA.md) describe upstream rights and policies; they do not grant this fork a commercial licence.
