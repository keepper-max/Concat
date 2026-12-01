// SPDX-License-Identifier: AGPL-3.0-or-later
package app.concat.editor.api

/** Screen text only: API error codes and original diagnostics remain unchanged. */
internal fun userFacingError(message: String): String {
    REFUSAL_WORDS[message]?.let { return it }
    if (message in listOf("Cancelled", "Canceled", "cancelled")) return "已取消"
    val broken = "That edit would leave the project broken: "
    if (message.startsWith(broken)) {
        val details = message.removePrefix(broken).trimEnd('.')
        if (details.split("; ").all { it.endsWith(": NothingBeneath") }) {
            return "转场下方没有素材，请先添加视频或图片。此次操作未执行，工程内容未改变。"
        }
        return "该操作不符合工程约束，已取消，工程内容未改变。请分享日志了解详细原因。"
    }
    if (message.startsWith("The ") && message.endsWith(" is no longer there.")) {
        return "选中的内容已不存在，请重新选择。"
    }
    if (message.any { it in '\u3400'..'\u9fff' }) return message
    if (message.contains("Permission denied") || message.contains("Access is denied")) {
        return "没有访问权限，请检查文件和文件夹权限后重试。"
    }
    if (message.contains("No such file") || message.contains("cannot find the file")) {
        return "找不到所需文件，请确认文件位置或重新链接素材。"
    }
    if (message.contains("timed out") || message.contains("timeout")) {
        return "操作超时，请检查网络或稍后重试。"
    }
    if (message.any { it in 'A'..'Z' || it in 'a'..'z' }) {
        return "操作未能完成，请在设置中分享日志以查看详细原因。"
    }
    return message
}

private val REFUSAL_WORDS = mapOf(
    "A freeze frame is made inside the clip." to "请将播放头放在片段内部，再创建定格画面。",
    "A freeze frame of a video needs its still." to "视频定格需要先生成对应的静止画面。",
    "A knob needs a name." to "参数缺少名称。",
    "A number in that edit is not a number." to "输入的数值无效，请检查后重试。",
    "A project keeps at least one timeline." to "工程必须至少保留一条时间线。",
    "A selected clip no longer exists." to "选中的片段已不存在，请重新选择。",
    "A timeline keeps at least one lane." to "时间线必须至少保留一条轨道。",
    "Choose two or more clips to consolidate." to "请先选择至少两个片段再整合。",
    "Clips above other visible content cannot be merged into an opaque video." to "这些片段下方还有可见内容，无法合并为不透明视频。",
    "Include both sides of a transition in the merge." to "合并时请同时选中转场两侧的片段。",
    "Merged pieces must touch." to "要合并的片段必须首尾相接。",
    "Only a template's slot can be filled." to "只能将素材放入模板的素材槽。",
    "Only clips on one lane can be consolidated." to "只能整合同一轨道上的片段。",
    "Only pieces of one clip can be merged." to "只能合并由同一个素材切分出的片段。",
    "Only pieces on one lane can be merged." to "只能合并同一轨道上的片段。",
    "Overlapping clips cannot be merged." to "相互重叠的片段无法合并。",
    "Pieces can be merged only in the order they were cut." to "请按原来的切分顺序合并片段。",
    "Reattach detached audio before merging its video clips." to "请先重新附加已分离的音频，再合并视频片段。",
    "Select every clip inside the span to merge." to "请选中合并范围内的所有片段。",
    "Select two or more distinct video clips to merge." to "请先选择至少两个不同的视频片段再合并。",
    "Select video clips on the same track to merge." to "请在同一轨道选择要合并的视频片段。",
    "That timeline is placed inside another; take it out of there first." to "这条时间线已嵌套在另一条时间线中，请先解除嵌套。",
    "That track no longer exists." to "该轨道已不存在。",
    "The project has no more room for new things." to "工程已达到可添加对象的数量上限。",
    "There is no timeline open." to "请先打开一条时间线。",
)
