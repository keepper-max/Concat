# 守密人

![守密人](assets/brand/shoumirencut.png)

本地运行的开源视频编辑器。由 keepper-max 基于 [Concat](https://github.com/jub0t/Concat) 修改，使用独立的“守密人”名称和图标，不代表上游官方版本。

## 功能

- 多轨剪辑、字幕、标题、关键帧、变速、转场与特效。
- 本地语音识别、文字配音、声音克隆、人声分离与背景移除。
- GPU 预览、硬件编码与视频导出。
- MCP、JSON-RPC 与命令行自动化接口。

功能继承自上游。本分支的 Windows 安装包由 [Build app 工作流](https://github.com/keepper-max/Concat/actions/workflows/build-app.yml)构建并保存在运行记录的 Artifacts 中，尚未发布正式 Release。

## 从源码运行

需要 Rust 1.93.1（`src/rust-toolchain.toml` 已固定版本）、FFmpeg 7+ 开发库、CMake 和 C++ 编译器。Windows 需设置 `FFMPEG_DIR`，指向包含头文件、导入库与运行库的 FFmpeg shared 开发包。

本机已在 `H:\CodexStorage\tools` 配置便携工具链，先在项目根目录载入环境，再运行：

```powershell
. ./scripts/enter-build-env.ps1
cd src
cargo run -p concat
```

生成发布版：`cargo build --profile app -p concat`。构建缓存统一写入 `H:\CodexStorage\shoumiren-build\target`。Windows 安装包可在 Actions 手动运行 Build app，勾选 `windows_only`，获取 `.exe` 和 `.msi`。

中文界面的品牌名为“守密人”，英文品牌名为 `shoumirencut`。程序名为 `shoumirencut.exe`（Windows）或 `shoumirencut`（其他桌面系统），Logo 使用用户提供的黑底白色幽灵图。内部 Rust crate、工程格式与协议标识保持兼容。

## 品牌与自动化

- [品牌调整说明](REBRANDING.md)：覆盖范围、兼容性与验证限制。
- [引擎结构](src/README.md)：模块职责与源码构建说明。
- [MCP 接入](docs/MCP.md)：以 `shoumirencut --mcp` 启动内置服务。
- [项目主页与反馈](https://github.com/keepper-max/Concat)：本分支的代码、问题和未来版本发布。

## 数据与安装隔离

本分支使用 `io.github.keeppermax.shoumirencut` 作为应用身份，并使用独立的 Windows 安装器 ID 和 Linux 包名 `shoumirencut`，避免替换上游安装或搬迁上游配置。自动更新只查询本 Fork 的 Releases；在发布安装包前，不提供可安装版本。

模型下载仍使用上游提供的模型来源与校验规则，首次使用相关 AI 功能时可能下载模型。

## 许可证与来源

代码继续遵循 [AGPL-3.0-or-later](LICENSE)。原作者版权、第三方声明和上游商标政策完整保留；[LICENSING.md](LICENSING.md)、[TRADEMARK.md](TRADEMARK.md) 和 [CLA.md](CLA.md) 描述的是上游的权利与政策，不表示本 Fork 已获得商业授权。

本次修改基于上游提交 `22dcbdc776e4906d43a343f309c61e09bdf3c239`。
