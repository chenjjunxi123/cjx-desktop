# CJX desktop

免费、无广告的 Windows 桌面美化工具 · 作者：陈俊熹

当前版本：**1.2.2**（单文件 exe，无需随附任何 DLL）

## 功能

- **动态场景 / 壁纸编辑器**：图片、视频底图；叠加图片、视频、粒子、波纹与音频响应图层；支持暗角、圆形、线性、圆角蒙版与图层蒙版；场景文件（`.cjxscene`）可保存、导出、再次导入；后台壁纸播放器支持开机自启与全屏应用暂停。
- **自定义特效编辑器**：内置 JS 实时特效绘制；HLSL 调用系统 `d3dcompiler_47.dll` 的 D3DCompile 检查语法；C++ 调用本机 MSVC 编译器检查语法；源码随场景保存与导出。
- **自定义光标模块**：导入 `.cur` / `.ani`；图片生成静态指针；视频提取多帧生成 `.ani` 动画光标；设置热点；点击反馈动画（水波 / 柔光 / 光环，独立透明窗口，不拦截点击）；导出光标包（`.cjxpack`）。
- **Dock 栏**：应用图标、位置、大小、间距、材质、透明度、自动隐藏；鱼眼放大 / 上浮弹跳 / 发光悬停动画；弹跳 / 脉冲 / 光环点击动画；闲置呼吸动画；使用 JS 编写自定义 Dock 动画与装饰效果。
- **桌面组件**：时钟、农历日历、实时天气、倒计时、便签、待办、系统状态、音乐卡片、应用文件夹、动态岛；玻璃 / 深色 / 浅色材质，可自由拖动并保存位置。
- **桌面互动**：雨雪雷电雾霜雹沙尘、星尘圣诞树、钢琴、古筝、音乐盒、节奏光点、鼠标光绘、风筝、桌面钓鱼、锦鲤池、音乐极光、水面倒影、旋焦、玻璃水雾、水幕涟漪、昼夜光影。
- **真实天气**：自动定位与城市搜索，按实况同步雨雪、雷电、大雾、冰雹、沙尘，0°C 以下自动结霜。
- **Windows 原生界面美化**：深色模式、透明效果、桌面图标显隐、任务栏自动隐藏与透明、任务栏底色与不透明度；Windows 11 下提供开始菜单 / 通知中心底色与不透明度选项；可用选项随 Windows 版本变化。
- **系统增强模组**：文件扩展名、隐藏文件、经典右键菜单、任务栏靠左、搜索建议、小组件、菜单速度、窗口贴靠等，仅修改当前用户设置并可一键还原。
- **资源监控**：CPU、内存、GPU、桌面层帧率与当前运行状态。

## 硬件与系统要求

最低配置：

- 系统：Windows 10 22H2 64 位
- CPU：i3-8100 或同级别
- 内存：8 GB
- 显卡：UHD 630 同级别，支持 DirectX 11（feature level 11_0）
- DirectX：11
- 磁盘：至少 1 GB 空闲；自行放置视频 / 壁纸需额外空间
- 网络：Steam、创意工坊需要联网

推荐配置：

- 系统：Windows 11 64 位
- CPU：i5-10400 / R5 3600 同级
- 内存：16 GB
- 显卡：GTX1650 / RX6400 同级
- 磁盘：预留 2 GB

## 素材文件要求

- 壁纸底材：图片、视频文件（常规图片、视频格式）
- 光标素材：`.cur`、`.ani`，或者图片 / 视频
- 自定义特效：支持 HLSL、C++ 编写效果（保存并检查语法）；Dock 动画使用 JS
- 导出保存：软件自有场景文件（`.cjxscene`）保存整套美化工程，光标包（`.cjxpack`）保存光标素材

## 下载

- 安装包：`CJX-desktop-Setup-1.2.2.exe`
- 绿色版：`CJX-desktop-portable-1.2.2.zip`（解压后仅一个 `cjx-desktop.exe`）
- 源码包：`CJX-desktop-src-1.2.2.zip`
- 签名证书：`cjx-codesign.cer`（自签名 CN=CJX Studio）

官网：<https://37pghtrqy9rutsi8v98.traesite.cn>  
GitHub Releases：<https://github.com/chenjjunxi123/cjx-desktop/releases>

## 构建

```powershell
$env:CARGO_TARGET_DIR='C:\Users\admin\AppData\Local\Temp\cjx-target-122'
cargo build --release
```

产物位于 `%CARGO_TARGET_DIR%\release\cjx-desktop.exe`。`vendor/webview2-com-sys` 为静态链接运行库的精简修补版本，`src/msvc_compat.rs` 提供 MinGW 链接所需的最小兼容符号。

安装包使用 Inno Setup 6 编译 `installer/setup.iss`。

## 许可

免费软件，详见 `installer/EULA.txt`。

QQ 交流群：1137730731
