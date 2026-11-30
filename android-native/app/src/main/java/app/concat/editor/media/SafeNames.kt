// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

package app.concat.editor.media

/** Preserve Chinese and other Unicode names while excluding path separators and control characters. */
internal fun safeFileName(value: String): String =
    value.replace(Regex("[^\\p{L}\\p{M}\\p{N} ._-]"), "_").trim().trim('.').ifBlank { "未命名项目" }
