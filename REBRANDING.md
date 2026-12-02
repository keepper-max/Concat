# 守密人 / shoumirencut 品牌调整

最终品牌规格：中文界面显示“守密人”，英文品牌与可执行程序使用 `shoumirencut`；Logo 为用户提供的黑底白色幽灵图。原图逐字节保存在 `assets/brand/shoumirencut-source.png`，只进行尺寸与格式转换，不重新绘制或改变配色。

## 已调整

- 桌面标题、启动失败弹窗、设置与启动页文案，以及全部内置语言中的品牌名称。
- Windows 文件属性、安装器名称、快捷方式与独立安装 ID；macOS 应用名称、应用 ID 与打包产物名称。
- Android 显示名称、启动图标、applicationId、导出目录，以及关联日志路径和冒烟测试配置。
- Linux 包名、安装路径、桌面入口与图标标识；Nix 显示名称和包描述。
- MCP 产品展示名称、项目主页、反馈入口与更新仓库。
- 用户提供的黑色 Logo 及其 PNG、ICO、Android 图标；旧品牌截图、赞助图片与旧 Logo 编辑源文件已从工作区移除。

## 保留的技术标识与来源

Rust crate、模块、Kotlin namespace、JNI 符号、MCP 工具名、环境变量和工程格式保持兼容。桌面程序名为 `shoumirencut`，配套 CLI/MCP 程序名为 `shoumirencut-cli` / `shoumirencut-mcp`。旧资源文件名作为内部构建路径保留，内容已换成用户提供的 Logo。

上游的版权、许可证、作者署名、历史问题链接及模型镜像地址保留原样。它们用于记录来源或下载模型，并非“守密人”的品牌承诺。配置不继承或搬迁上游应用目录。

自动更新仓库为 `keepper-max/Concat`，不再从上游仓库选择安装包。远程仓库名称 `Concat` 是既有 Fork 的地址，不影响本地产品显示名称。发布清单的安装包名称与链接同样使用 `shoumirencut` 和本 Fork；模型下载仍使用上游镜像。调试中间产物不参与正式发布下载匹配。

## 图标再生成

在 Windows 中运行 `./scripts/generate-brand.ps1`。脚本从保存的用户 Logo 原图生成各平台 PNG/ICO，并生成嵌入原图的 SVG 包装文件，需要 PowerShell、Python 和 Pillow。保持原图的黑底白色配色，不创建新的图形。脚本不会修改 Git 历史。

## 验证与限制

本次执行品牌文本扫描、语言键与占位符检查、JSON/XML/YAML 解析、图标可读性检查、模型清单检查和 Git diff 检查。具体验证结果以本次交付说明为准。

本机已配置 H 盘便携环境：Rust/Cargo 1.93.1、LLVM/Clang 21.1.0、Windows SDK 10.0.26100、CMake 4.4.5、Ninja、FFmpeg 8.1.3 开发库及 ONNX Runtime 1.28.0。通过 `. ./scripts/enter-build-env.ps1` 载入，只影响当前 PowerShell 会话，不改全局 PATH。

已通过 Rust 与 C++ 编译链接探针、CMake 原生编译探针、`cargo check -p concat-media --locked` 及完整应用的 `cargo check -p concat --locked`（含最终英文名与用户 Logo 版本）。已通过核心引擎 96 项单元测试与 2 项文档测试、工程文档模型 289 项测试、特效 78 项测试、文字渲染 82 项测试、后台工作进程 14 项测试；修复多行提示后另复验工程文件 16 项测试。另通过日志 33 项、特效 78 项、MCP 11 项、更新器 8 项单元测试及 MCP 2 项集成测试；完整 MCP 编辑/预览/导出测试在本机的预览帧调用处超时，硬件与软件适配器均已复现。`cargo fmt --check` 通过。完整工作区 Clippy 和其他平台安装包尚未验证。

本机未安装 Inno Setup/WiX。Windows 安装包使用 GitHub Actions 的现有工具构建；该流程在打包前检查程序启动、视频导出和旧 CPU 兼容性。安装包构建与冒烟验证结果见实际运行记录。

Windows 构建兼容性：便携 Clang 开启 C++ 异常支持；LLVM 资源编译器通过 UTF-8 包装器读取中文品牌文字。Intel SDE 无法表示当前代码页之外的路径字符，冒烟测试对同一程序使用 ASCII 临时副本；已用含代码页外字符的路径复现其启动错误，并验证 ASCII 路径可以运行。云端保留已通过普通启动/导出测试的 Windows 中间产物，并在失败时缓存构建结果。

## 最终 Windows 安装包验收（2026-11-30）

[构建记录 46334578210](https://github.com/keepper-max/Concat/actions/runs/46334578210) 使用应用源码 `e632d711596505264910f806c29e9eaf1ea910fe`，生成 `shoumirencut-0.2.13-windows-x86_64-setup.exe` 和 `shoumirencut-0.2.13-windows-x86_64.msi`。Windows 启动、视频导出、Ivy Bridge / Sandy Bridge 模拟运行与指令集扫描均已通过。

下载后核验 GitHub 产物 SHA-256，并生成安装包各自的 `SHA256SUMS.txt`。程序与 EXE 安装器内嵌的 6 个尺寸图标均与提供的 Logo 图标数据一致；文件属性、MSI 产品名/发布者、安装目录和快捷方式目标正确。在本机仅保留 Windows 系统 PATH 时，程序退出码为 0，输出 `shoumirencut 0.2.13`。

两个安装包均未签名，未在本机执行安装。其他平台安装包和本机 MCP 预览超时的验证限制仍按上文记录。
## 0.2.14 安装包验收（2026-11-30）

首次启动默认简体中文，保留手动选择的语言；欢迎标题为“欢迎使用 守密人剪辑器”。宽屏和窄屏的项目主页卡片、GitHub、文档入口已移除，只保留一个跳转 `https://shoumiren.online` 的“报告问题”入口。

修复了默认中文暴露的初始化顺序问题：语言必须在面板生成默认项目名之前选定，否则第二次新建会把英文默认名当作手动名称，导致同名目录冲突。本机隔离环境复现修复前两次导出分别退出 0、1；修复后两次均退出 0，自动创建“未命名项目”和“未命名项目 2”，并生成两个非空 MP4。

[构建 46371601742](https://github.com/keepper-max/Concat/actions/runs/46371601742) 使用源码 `2c46ef9922ad80b720c56a31ebbf14df72360d1f`，完整通过编译、启动、重复导出、旧 CPU 模拟与指令集扫描，生成 Windows x86_64 的 EXE 和 MSI 安装器。

下载后验证 GitHub 产物 SHA-256、安装包各自哈希、产品版本 0.2.14、程序与安装器的 6 个尺寸 Logo，并确认 MSI 升级身份与 0.2.13 相同且版本递增。另核对程序内嵌欢迎文字和官网地址，以及移除入口的语言键已消失。安装包仍未签名，未在本机执行安装。
## Android 中文版（0.2.14）

Android 原生 Compose 界面已单独中文化，显示名称为“守密人剪辑器”，applicationId 保持 `io.github.keeppermax.shoumirencut`，品牌图标沿用用户原图。工程管理、编辑工具、字幕、配音、模型下载、导出与通知使用简体中文；内置效果、参数、模型和处理阶段的英文元数据仅在显示层翻译，JSON 协议、JNI、模型与效果 ID 不变。用户自定义名称保持原样。

修复原 ASCII 文件名过滤器会将中文名称替换成下划线的问题；复制工程与导出统一保留 Unicode 字母、组合标记和数字，并过滤路径分隔符与控制字符。最近打开时间与默认工程日期使用中文显示。

Release APK 仍必须包含真实 Rust 引擎；只生成 UI 的 FakeEngine 包不作为交付。最终编译、16 KB 页对齐和模拟器导出结果以 mobile.yml 的中文源码构建记录为准。

Android 的长期发布签名存放在仓库以外的本机私密目录，不进入 Git。更换签名会影响覆盖升级，后续同 applicationId 的版本须沿用该签名。APK 分发前验证签名、applicationId、版本、原生引擎和 SHA-256。

## 安卓中文安装包验收（2026-11-30）

Android 原生 Kotlin / Compose 界面已完成简体中文本地化，应用名为“守密人剪辑器”，applicationId 为 `io.github.keeppermax.shoumirencut`。效果、模型与进度的中文名称仅在显示层转换，协议字段、JNI 和功能 ID 保持不变；中文工程名与导出文件名不再被 ASCII 文件名过滤规则替换。

修正 Android 冒烟脚本仍匹配旧中文品牌的问题，使其检查真实原生日志中的 `shoumirencut <version> starting`，保留启动、原生引擎、崩溃/卡死与导出检查。

[构建 46452693456](https://github.com/keepper-max/Concat/actions/runs/46452693456) 使用源码 `f0f2b2cfc7495a818ec05bec15b89ee85f2ffd80`，arm64、x86_64 编译及 Android 11 / Android 15 模拟器启动、真实引擎导出检查全部通过。4 个原生库通过 16KB 页对齐检查。

交付文件为 `shoumirencut-0.2.14-android-arm64.apk`，46,498,866 字节，版本 code 为 16777742，最低系统 Android 8.0（API 26）。使用独立长期发布签名，官方 apksig v2/v3 验证通过；重签前后的 AndroidManifest、资源、DEX 与原生库内容一致。签名私钥及密码独立保存在受限的本机存储中，不入代码库。

APK SHA-256：`205a529d60e27d07d80cdfe0a626384d11f81ab5e621b5348bfcac5d87fb7cc4`。
证书 SHA-256：`2b7098979aee6f32f430209c04b8b6f550327e972a6104a4594a19efa33c85f2`。

本轮完成模拟器验证，尚未执行真实手机安装测试。x86_64 冒烟包不作为用户安装包分发。

## 0.2.15 双平台发行（2026-12-01）

语音转文字模型的桌面名称和说明接入本地化，切换语言后即时刷新显示。Windows 与 Android 均明确区分“仅英语”和“多语言，支持中文”，模型 ID、下载地址与识别引擎保持兼容。

发行源码为 `7eea13038e9461e3ffb46eea6f1ba783c9246431`。[Windows 构建 46465131933](https://github.com/keepper-max/Concat/actions/runs/46465131933) 通过启动、导出、旧 CPU 仿真与指令集扫描；[Android 构建 46465253330](https://github.com/keepper-max/Concat/actions/runs/46465253330) 通过双架构编译及 Android 11 / 15 启动和导出检查。

Android APK 使用与 0.2.14 相同的发布证书，版本 code 为 16777743，最低 API 26。v2/v3 签名、重签前后资源/DEX/原生代码一致性及 4 个原生库的 16KB 对齐均通过。文件大小 46,507,058 字节，SHA-256 为 `d716626fb59f8bd721aa307a90c2bc8da6ae7ed8684f39ea2a024fe3d441dc51`。未执行真实手机测试。

Windows EXE / MSI 版本元数据均为 0.2.15，MSI UpgradeCode 与 0.2.14 一致；安装器未做代码签名。此轮未在本机执行实际安装覆盖，云端启动与导出检查使用最终打包 payload。

[正式发行 0.2.15](https://github.com/keepper-max/Concat/releases/tag/0.2.15) 仅包含已验证的 Windows x64 与 Android arm64 安装包、schema 2 更新清单、校验和及构建来源。裸数字标签受现有更新器支持，并避免触发 v* 标签的全平台自动发行。发布后匿名读取公开发行 API 和 manifest.json 成功，上传附件的字节大小与 SHA-256 均与本地一致。

## 0.2.16 中文界面补全（2026-12-01）

发行源码 `74d2fbe4ba93c8595a4964ee4e1afe4cdb1cb27d`。显示层加入 604 条中文映射，覆盖 476 条内置效果名称、分类、参数、选项与说明，并补齐保存状态、默认时间线、文字预设、模型说明和常见错误提示。分类索引、模型/插件 ID、协议字段与自定义内容保留原义；空时间线转场的保护性拒绝改用中文说明操作未执行、工程未改变。

[Windows 构建 46566644213](https://github.com/keepper-max/Concat/actions/runs/46566644213) 的编译、窗口启动、真实引擎导出、旧 CPU 仿真、指令集扫描及 EXE/MSI 打包均通过。两安装器版本为 0.2.16，MSI UpgradeCode 与 0.2.15 相同，安装器仍未进行代码签名。

[Android 构建 46566650460](https://github.com/keepper-max/Concat/actions/runs/46566650460) 的双架构编译、Android 11 / 15 模拟器启动与真实导出检查全部通过。APK 沿用此前发布证书，versionCode 为 16777744、最低 API 26；v2/v3 签名、重签前后 payload 一致性及 4 个原生库的 16KB 对齐通过，签后 DEX 包含新的中文报错和词典。

本地最终 cargo check、格式和语言清单检查通过，3 项独立显示逻辑回归测试通过。本机欢迎页无障碍文本已确认简体中文；桌面交互验收被用户按 Esc 停止，因此未完成本机空时间线点击转场的界面复现，也未进行安卓真机测试。

交付文件 SHA-256：
- EXE（103,156,455 字节）：`2747ec2b4fa090c56fe21e389d048a4238c8c6ead34f5dd4d0f41762e9a945f7`
- MSI（119,771,136 字节）：`e38068bf56ff135fb7cde1430fcc0dfee727565162161286a32d8cb7e6875b67`
- APK（46,519,346 字节）：`0750fcf5f1b0ee8edc6c7379af98088dff9be939ed12ee756bf5b684e427ac96`

[正式发行 0.2.16](https://github.com/keepper-max/Concat/releases/tag/0.2.16) 含三个安装包、schema 2 更新清单、校验和与构建来源。六个上传附件均逐项核验大小与 SHA-256；匿名发行 API 和 manifest.json 已确认可读取，清单与本地完全一致。

专题站 https://cut.shoumiren.online 已同步 0.2.16，旧站保留可回滚；三安装包在服务器通过完整 SHA-256 核验，公网下载支持 Range，文件大小、首段字节及校验清单与本地一致。


## 0.2.16 macOS 发行：Intel 已上线

Intel 芯片 DMG 已通过[构建与运行验证](https://github.com/keepper-max/Concat/actions/runs/46646525003)，以及[最终磁盘镜像验收](https://github.com/keepper-max/Concat/actions/runs/46669344271)。后者只检出检查脚本和测试素材，在独立工作目录、系统 PATH 下挂载实际下载的 DMG，检查应用结构、图标、许可证、中文名称、签名、依赖加载、窗口启动和真实视频导出。

- 最低系统声明为 macOS 14，随包依赖已按此版本严格检查；运行测试使用 macOS 15，未另行进行 macOS 14 或实体 Mac 手工测试。
- 程序源码为 `91a403416a86bb2d98cba062fc4eee65e5f73558`，打包工作流为 `28d84f0d592fff2976228717583561e417a95eb3`，两者分别记录在 `BUILD.json`；源码中的两处等价 Clippy 写法已在主线单独修正。
- 安装包使用临时签名，未经 Apple 公证。用户首次打开可能需要在系统设置中允许，参见专题站安装说明。
- Windows EXE/MSI 与安卓 APK 文件保持原样；发行更新清单保留既有模型信息，新增已验证的 Intel DMG。专题站已原子切换并保留旧站回滚副本，四份安装包的服务器完整 SHA-256、公网 Range 下载与校验清单一致性已核验。
- [源码检查](https://github.com/keepper-max/Concat/actions/runs/46644207436)的 Linux 引擎测试及静态检查、Windows 测试、声音测试、格式/语言/模型检查通过；两项额外 Mac CI 因构建机容量取消，未宣称全量 CI 通过。

Intel DMG：115,826,746 字节，SHA-256 `dba46c24ebf5df372118e77c6d04f27a765bb910978e6b7028ff7a1139bb8e38`。

Apple 芯片版曾在严格检查中发现其媒体库要求 macOS 15；已将其系统声明与验收要求单独调整为 15，后续验收与发布结果见下节。

## 0.2.16 Apple 芯片发行（2026-12-02）

Apple 芯片版在 GitHub 构建机容量恢复后完成[第 9 轮构建](https://github.com/keepper-max/Concat/actions/runs/46669353715)。编译、打包、临时签名、依赖检查、窗口启动和真实视频导出全部通过；随后[最终 DMG 挂载验收](https://github.com/keepper-max/Concat/actions/runs/46801453592)再次核验镜像完整性、中文名称、图标、许可证、最低系统、签名、依赖及镜像内应用的启动与导出。

- 程序源码为 `411e4a3e3c224f16125737697012c80ab00dc850`，打包工作流为 `55eb6684109b7f3d79b7d30bee989b2057dcfad2`；最终镜像验收工作流为 `f1e433901f3f35097e8a30fc2fa1d5be249f0136`，均已记录到 `BUILD.json`。
- Apple 芯片版最低系统为 macOS 15，Intel 版仍为 macOS 14；两者均在 macOS 15 云端验证，未进行实体 Mac 手工安装测试。安装包使用临时签名，未经苹果公证。
- Apple DMG 为 87,036,361 字节，SHA-256 为 `8baab213ade488f1e7fa318333508d4c6678e38c2bf541a5d5caf1bbcda30eee`。Windows、Android 与 Intel 安装包的原有字节、校验值和发布附件身份均保持不变，模型清单完整保留。
- 正式发行现有 5 份安装包和 3 份元数据，8 个附件的大小与 SHA-256 全部核验，3 份元数据下载后逐字节比对通过。专题站已加入两种 Mac 下载与对应系统要求，保留前一版站点供回滚。
- 专题站检查通过：86 个文件、0 错误、0 警告及 23 条原有提示；构建、内部链接和 241 页中文搜索索引通过。服务器核验 5 份安装包完整 SHA-256，公网下载 Range、文件大小、首段字节及校验清单一致；原官网健康检查通过，部署传输进程已停止。
