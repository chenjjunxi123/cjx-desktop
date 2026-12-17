# CJX desktop

免费、无广告的 Windows 桌面美化工具 · 作者：陈俊熹

当前版本：**1.2.1**（单文件 exe，无需随附任何 DLL）

## 功能

- **动态壁纸**：极光流、星空、流光、樱花夜等程序动画，支持导入图片与 MP4 / WebM 视频；画面适配、速度、音量、亮度、对比度、饱和度、色相、伽马，全屏与电池智能暂停。
- **桌面组件**：时钟、农历日历、实时天气、倒计时、便签、待办、系统状态、音乐卡片、应用文件夹、动态岛；玻璃 / 深色 / 浅色材质，可自由拖动并保存位置。
- **桌面互动**：雨雪雷电雾霜雹沙尘、星尘圣诞树、钢琴、古筝、音乐盒、节奏光点、鼠标光绘、风筝、桌面钓鱼、锦鲤池、音乐极光、水面倒影、旋焦、玻璃水雾、水幕涟漪、昼夜光影。
- **Dock 栏**：玻璃 / 深色 / 浅色主题、运行指示、回收站、应用文件夹、标签与自动隐藏。
- **真实天气**：自动定位与城市搜索，按实况同步雨雪、雷电、大雾、冰雹、沙尘，0°C 以下自动结霜。
- **系统模组**：深色模式、透明效果、桌面图标显隐、任务栏自动隐藏、文件扩展名、隐藏文件、经典右键菜单等，仅修改当前用户设置并可一键还原。
- **鼠标指针**：内置指针方案、CUR / ANI 导入、图片生成指针、大小 / 轨迹 / 阴影 / 精度调节。
- **资源监控**：CPU、内存、GPU、桌面层帧率与当前运行状态。

## 下载

- 安装包：`CJX-desktop-Setup-1.2.1.exe`
- 绿色版：`CJX-desktop-portable-1.2.1.zip`（解压后仅一个 `cjx-desktop.exe`）
- 源码包：`CJX-desktop-src-1.2.1.zip`
- 签名证书：`cjx-codesign.cer`（自签名 CN=CJX Studio）

官网：<https://37pghtrqy9rutsi8v98.traesite.cn>  
GitHub Releases：<https://github.com/chenjjunxi123/cjx-desktop/releases>

## 系统要求

- Windows 10 1809+ / Windows 11（64 位）
- 普通用户权限即可，无需管理员
- 单个 exe 直接运行，安装与使用过程不需要额外安装运行库

## 构建

```powershell
$env:CARGO_TARGET_DIR='C:\Users\admin\AppData\Local\Temp\cjx-target-121'
cargo build --release
```

产物位于 `%CARGO_TARGET_DIR%\release\cjx-desktop.exe`。`vendor/webview2-com-sys` 为静态链接运行库的精简修补版本，`src/msvc_compat.rs` 提供 MinGW 链接所需的最小兼容符号。

安装包使用 Inno Setup 6 编译 `installer/setup.iss`。

## 许可

免费软件，详见 `installer/EULA.txt`。

QQ 交流群：1137730731
