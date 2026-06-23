# Xiaohu Pet 项目交接文档

更新时间：2026-06-21  
项目目录：`C:\Users\fangj\OneDrive\桌面\xiaohu pet`

## 最新交接摘要

### 2026-06-21 回滚完成：恢复 2026-06-20 15:06 功能版本

用户已明确确认回滚和重新打包。当前源码已恢复到 2026-06-20 15:06 对应的奶油橙色六分类设置页版本：

- 渲染后端恢复为 `eframe/glow`。
- 移除后续新增的 `wgpu`、`NativePetOverlay`、隐藏管理员设置和气泡内容管理。
- `src/app.rs`、`src/settings_window.rs`、`src/settings.rs` 的文件大小分别恢复为 `44,959`、`31,068`、`11,440` 字节。
- 设置页恢复为通用设置、外观与动画、提醒设置、互动设置、快捷键、关于小狐六分类。
- 保留即时保存、点击反馈、错误回滚、损坏配置备份和重置二次确认。
- 22 项单元测试全部通过，Clippy 无警告。
- `dist` 已删除并重新打包，资源文件为 `108 / 108`，发布程序短时启动通过。
- 当前发布程序：

```text
dist/xiaohu-pet.exe
大小：5,877,760 字节
SHA-256：CC97F46F0145A7F97053048BFF6FE6A1E63B6775C20E03DD4B059B7514AC62AB
打包时间：2026-06-21 02:09:58
```

原 2026-06-21 后续版本已备份到：

```text
rollback-backups/20260621-before-1506-rollback/
```

注意：本次是按当时的源码快照重新编译，EXE 尺寸与目标版本一致；由于重新生成了依赖锁定结果和 Release 二进制，SHA-256 不会与 2026-06-20 当时的旧二进制完全相同。

### 2026-06-21 最终交接：主桌宠不可见修复与发布包

本节是当前最高优先级交接内容。后续历史章节中关于主窗口使用 `glow`、透明 viewport、DWM alpha 或主窗口 color-key 的描述均已过时；以本节、当前源码和实际运行结果为准。

#### 最终结果

- 已修复“小狐进程正常、素材加载成功，但桌面完全看不到小狐”的问题。
- 默认小狐透明度为 `1.0`，即完全不透明。
- PNG 外部透明区域仍然透明，没有黑底、白底或矩形背景。
- 设置窗口圆角外透明正常，设置页打开时不会出现黑色小狐轮廓。
- 气泡继续使用原 Rust/egui 组件，没有改动内容管理、提醒或定位契约。
- 运行时继续优先加载 `assets/frames_2x/`。
- 头部活动继续保持 7 帧循环。
- 没有修改小狐形象、围巾、徽章、配色、毛绒风格或源素材。

#### 根因

本机为高 DPI、多显示器环境，GPU 为 Intel Arc 140V。原 `eframe/glow` 透明窗口存在以下组合问题：

1. 应用内部实际完成了纹理绘制，`PrintWindow` 可看到小狐和气泡。
2. Windows 桌面合成结果却只剩透明窗口，PNG 纹理没有进入最终桌面画面。
3. 主窗口 color-key、DWM alpha、`glow` 和透明 `wgpu` surface 均无法在该驱动组合下可靠合成纹理。
4. `wgpu` Vulkan/GL 普通 surface 能正确绘制内部画面，但直接透明合成时纹理层仍可能变黑或消失。
5. 高 DPI 下窗口逻辑尺寸、物理尺寸和保存缩放还会放大裁切与位置偏差。

因此根因不是素材损坏、纹理加载失败、透明度为零、隐藏模式或动画停止，而是 Windows/GPU 对透明 GPU surface 的合成兼容性问题。

#### 当前最终实现

技术栈仍为 Rust 2021、`eframe/egui 0.28`，但渲染后端已从 `glow` 改为 `wgpu`：

```toml
eframe = {
  version = "0.28",
  default-features = false,
  features = ["accesskit", "default_fonts", "wgpu"]
}
```

主窗口使用：

```text
wgpu GL 后端
普通无边框主窗口
Windows 原生 layered visual overlay
Windows 窗口区域裁剪
```

职责划分：

- 原主窗口继续负责交互、点击、拖动、自由缩放、气泡、隐藏模式和设置入口。
- `NativePetOverlay` 使用 `UpdateLayeredWindow` 显示当前 PNG 帧。
- PNG RGBA 在上传前转换为预乘 BGRA，透明度继续读取 `window.opacity`。
- 原生视觉层使用 `WS_EX_TRANSPARENT | WS_EX_NOACTIVATE`，不会抢焦点或吞掉主窗口交互。
- 主窗口区域按动画帧共同内部轮廓裁剪，避免出现黑色矩形或黑色描边。
- 气泡区域通过 `SpeechBubble::visible_rect()` 并入主窗口区域。
- 设置窗口打开时，原生小狐视觉层与主交互区域暂时隐藏；关闭设置后自动恢复。

不要把主窗口改回以下已验证失败的方案：

```text
eframe/glow 透明 viewport
主窗口仅依赖 clear_color alpha=0
主窗口 DWM 全客户区 alpha
主窗口 SetLayeredWindowAttributes color-key
透明 wgpu Vulkan surface
透明 wgpu GL surface
```

设置子窗口仍保留自己的透明 viewport 和 native color-key 兜底。不要把设置窗口和主桌宠窗口的透明逻辑重新合并。

#### 配置保护

`AppConfig::sanitized()` 当前保护：

```rust
window.opacity = window.opacity.clamp(0.4, 1.0);
window.scale = window.scale.clamp(...).clamp(0.6, 1.6);
```

默认值：

```rust
window.opacity = 1.0;
window.scale = 1.0;
startup.show_on_launch = true;
hide_mode.hidden = false;
```

启动时会：

- 检查保存位置是否仍与任一当前显示器相交。
- 真正越界时重置到主屏工作区右下角。
- 将修正后的透明度、缩放和位置重新写入配置。

实际配置文件路径是：

```text
%APPDATA%\PetApp\config\config.json
```

#### 主要修改文件

```text
Cargo.toml
Cargo.lock
src/main.rs
src/app.rs
src/animation.rs
src/speech_bubble.rs
src/settings.rs
src/settings_window.rs
```

素材文件未修改，因此本轮没有运行：

```powershell
python tools/process_frames.py
```

#### 验证结果

已通过：

```powershell
cargo fmt --check
cargo check
cargo test
cargo clippy --all-targets -- -D warnings
```

- 单元测试：28 项全部通过。
- Clippy：无警告。
- 开发版桌面合成截图确认小狐完整可见。
- 60% 缩放和高 DPI 环境已验证。
- PNG 外部透明，无矩形底色。
- 设置窗口圆角外透明，无黑框和黑色小狐轮廓。
- 发布版短时启动成功，使用 `dist/assets/frames_2x`，头部活动 7 帧。

#### 当前发布包

用户明确确认危险操作后已运行：

```powershell
.\scripts\package-dist.ps1
```

当前文件：

```text
dist/xiaohu-pet.exe
```

发布信息：

```text
大小：11,084,288 字节
打包时间：2026-06-21 01:12:29
SHA-256：DA1AC0BC459F5538099193394B59774F53B88019D35C0D02DB6B332DEB7EA939
```

资源验证：

```text
源资源：108
dist/assets：108
frames.json：32 帧
frames_2x：32 帧
head_exercise：7 帧
```

#### 下一位维护者操作顺序

1. 先阅读本节，再阅读当前 `src/app.rs`、`src/animation.rs`、`src/main.rs`。
2. 主窗口不可见或透明问题先检查 `NativePetOverlay`，不要重新启用旧透明 surface 方案。
3. 修改原生视觉层时必须测试：

   ```text
   默认 100% 不透明
   60% 和 160% 缩放
   主屏与副屏
   气泡显示/关闭
   设置窗口打开/关闭
   隐藏动画与洞口状态
   自由缩放和拖动
   ```

4. 不修改素材时不要运行 `tools/process_frames.py`。
5. 修改素材后必须先运行 `python tools/process_frames.py`，并确认头部活动仍为 7 帧。
6. 代码变更后运行格式、检查、测试和 Clippy。
7. `scripts/package-dist.ps1` 会删除并重建 `dist/`，每次执行前必须重新取得用户明确确认。

### 2026-06-20 最终交接：气泡内容管理、设置页与发布包

本节是当前最高优先级交接内容。后续历史章节若与本节冲突，以本节、当前源码和实际运行结果为准。

#### 项目边界

- 独立 Windows 离线桌宠，技术栈为 Rust 2021、`eframe/egui 0.28`、OpenGL/glow。
- 禁止引入 Electron、Tauri、React、Vue、WebView、联网服务、AI 对话、语音、麦克风、广告或自动更新。
- 当前目录不是 Git 仓库。
- 不要改变小狐形象、围巾、徽章、配色或毛绒风格。
- 运行时必须继续优先使用 `assets/frames_2x/`。
- 头部活动必须保持 7 帧循环，不得退回旧的 4 张 idle 占位帧。

#### 本轮完成内容

1. 设置窗口黑框修复继续保留：

   - 设置 viewport 透明。
   - 根 `CentralPanel` 和 `panel_fill` 透明。
   - 圆角外只绘制暖色半透明阴影。
   - 普通设置和管理员设置按各自 HWND 启用 Windows layered color-key 兜底。
   - 关闭时发送 `ViewportCommand::Close`，避免残影。

2. 普通设置页：

   - 导航仅包含：通用设置、外观与动画、互动设置、关于小狐。
   - “关于小狐”已删除“技术栈”和“反馈建议”。
   - 新增制作者 `FaddeiFang`。
   - 显示并可打开 `https://github.com/faddeifang`。
   - 版本号 `v0.1.0` 保留。

3. 隐藏管理员入口：

   - 进入“关于小狐”。
   - 在版本号区域连续右击 10 次。
   - 两次有效右击间隔超过 5 秒会清零。
   - 左击不计数，普通界面不公开提示入口。

4. 管理员设置页：

   - 提醒设置。
   - 快捷键。
   - 气泡内容管理。
   - 返回普通设置。
   - 快捷键页明确说明不注册全局快捷键，只调用已有真实功能。

5. 气泡内容管理：

   - 新增核心模块 `src/bubble_content.rs`。
   - 配置保存在 `AppConfig.bubble_content.entries`，随现有 `config.json` 持久化。
   - 旧配置通过 serde 默认值自动补齐，不需要人工迁移。
   - 支持搜索、触发方式筛选、新增自定义气泡、恢复默认、删除非内置项和正式气泡预览。
   - 可编辑字段包括：

     ```text
     启用状态
     管理名称
     气泡类型
     触发方式
     顶部标签
     主文案
     副文案
     按钮文案
     随机池
     冷却时间
     权重
     每日次数上限
     关闭按钮
     顶部标签显示
     底部按钮显示
     爪印装饰
     气泡尺寸
     按钮行为
     设置打开时是否允许触发
     ```

   - 内置气泡不能删除，可禁用或恢复默认。
   - 自定义气泡可以删除，删除前有确认窗口。
   - 主文案为空时显示校验提示。
   - UI 修改仍沿用项目的即时保存链路；“保存”按钮提供明确保存反馈。

6. 已接入实际运行逻辑的触发方式：

   - 健康提醒。
   - 饥饿提醒。
   - 设置入口。
   - 悬停随机。
   - 点击反馈。
   - 启动问候。
   - 手动预览。

   运行时会遵守启用状态、触发方式、随机池、冷却、权重、每日次数上限及设置窗口状态。气泡按钮行为已接入打开设置、喂食、健康动作、休息和关闭。

7. 气泡渲染：

   - 继续复用 `src/bubble_ui.rs` 的奶油色一体化尾巴组件。
   - 保留柔和橙色描边、虚线缝线、深棕文字和爪印装饰。
   - 支持小、标准、大三档尺寸。
   - 支持顶部标签、副文案、底部按钮、关闭按钮及爪印开关。
   - 没有修改小狐素材或气泡透明背景实现。

#### 主要修改文件

```text
src/bubble_content.rs
src/main.rs
src/settings.rs
src/settings_window.rs
src/speech_bubble.rs
src/bubble_ui.rs
src/app.rs
README.md
HANDOFF.md
```

本轮没有修改：

```text
assets/pet/
assets/frames/
assets/frames_2x/
assets/frames.json
assets/frames_contact_sheet.jpg
tools/process_frames.py
```

因此本轮没有运行 `python tools/process_frames.py`。

#### 源码与原生界面验证

已通过：

```powershell
cargo fmt --check
cargo check
cargo test
cargo clippy --all-targets -- -D warnings
```

- 单元测试：27 项全部通过。
- Clippy：无警告。
- 原生界面已检查：

  - 普通设置四项导航。
  - 设置窗口圆角外透明。
  - “关于小狐”制作者内容。
  - 版本号连续右击 10 次解锁。
  - 管理员三项导航。
  - 气泡列表、筛选、编辑字段和滚动区域。
  - 预览、恢复默认和删除入口。
  - 健康提醒从气泡配置读取并显示。

#### 当前发布包

用户已明确确认后执行：

```powershell
.\scripts\package-dist.ps1
```

当前发布目录：

```text
dist/
  xiaohu-pet.exe
  assets/
```

最终验证数据：

- `dist/xiaohu-pet.exe` 大小：`6,030,336` 字节。
- 打包时间：`2026-06-20 16:33:21`。
- SHA-256：

  ```text
  A4788117A4856CADEAD151EE87BCAA12BCEDD8C2C9BA5C85D2920560D9BAA2DA
  ```

- `target/release/xiaohu-pet.exe` 与 `dist/xiaohu-pet.exe` 哈希一致。
- 源资源：108 个。
- `dist/assets`：108 个。
- 缺失或多余资源：0。
- `frames_2x`：32 个文件。
- `frames.json`：32 帧，其中头部活动 7 帧。

发布版短时启动日志已确认：

```text
assets: using ...\dist\assets
animation: using 2x frame assets from ...\dist\assets\frames_2x
animation: loaded idle=6, hide=8, show=6, hole=1, head_exercise=7, eating=4
transparency: enabled alpha clear with native color-key fallback
```

#### 下一位维护者操作顺序

1. 先阅读本节，再阅读 `README.md`、`01.md`、`02.md`、`03.md`、`04.md`。
2. 设置页工作先检查：

   ```text
   src/settings_window.rs
   src/settings.rs
   src/config.rs
   ```

3. 气泡内容工作先检查：

   ```text
   src/bubble_content.rs
   src/speech_bubble.rs
   src/bubble_ui.rs
   src/app.rs
   ```

4. 不要将提醒设置、快捷键或气泡内容管理放回普通设置导航。
5. 不要公开管理员入口提示。
6. 不要删除设置子窗口的 Windows HWND 透明兜底。
7. 不修改素材时不要运行 `tools/process_frames.py`。
8. 修改源素材后必须先运行：

   ```powershell
   python tools/process_frames.py
   ```

   并确认 `head_exercise=7`。

9. 代码修改后运行：

   ```powershell
   cargo fmt --check
   cargo check
   cargo test
   cargo clippy --all-targets -- -D warnings
   ```

10. `scripts/package-dist.ps1` 会删除并重建 `dist/`，每次执行前都必须重新获得用户明确确认。

### 2026-06-20 气泡内容管理与关于页调整

- 新增 `src/bubble_content.rs`，气泡内容随 `AppConfig` 持久化，旧配置通过 `#[serde(default)]` 自动补齐默认内容。
- 管理员导航现包含：提醒设置、快捷键、气泡内容管理、返回普通设置。
- 气泡内容管理支持搜索、触发方式筛选、新增自定义气泡、编辑启用状态/名称/类型/触发方式/标签/主副文案/按钮文案/随机池/冷却/权重/每日上限/显示控制/尺寸/按钮行为、预览、保存提示、恢复默认和删除非内置项。
- 健康提醒、饥饿提醒、设置入口、悬停随机、点击反馈和启动问候均从气泡配置读取；禁用、冷却、权重和随机池会影响实际选择。
- 暖色气泡组件继续复用原一体化尾巴和奶油毛绒风格，并按配置支持标签、副文案、操作按钮、关闭按钮、爪印和三档尺寸。
- “关于小狐”已删除“技术栈”“反馈建议”，新增“制作者 FaddeiFang”和可打开的 `https://github.com/faddeifang`。
- 版本号连续右击 10 次、5 秒超时重置的管理员入口保持不变。
- 没有修改任何素材；`assets/frames_2x` 优先级和头部 7 帧循环保持不变，因此本轮未运行 `tools/process_frames.py`。
- 验证通过：`cargo fmt --check`、`cargo check`、`cargo test`（27 项）、`cargo clippy --all-targets -- -D warnings`。
- 原生界面验收通过：普通设置透明圆角、关于页、管理员解锁、管理员三项导航、气泡管理滚动编辑区，以及配置健康提醒气泡预览。
- 本节记录的是打包前状态；当前发布包以顶部“最终交接：气泡内容管理、设置页与发布包”为准。

### 2026-06-20 最终交接：管理员设置、透明修复与发布包

#### 本轮完成结果

- 普通设置导航只保留：通用设置、外观与动画、互动设置、关于小狐。
- “提醒设置”和“快捷键”已迁移到隐藏的“小狐管理员设置”页面。
- 隐藏入口：进入“关于小狐”，在版本号 `v0.1.0` 文字区域连续右击 10 次。
- 右击计数使用独立 `AdminUnlockState`；距上次有效右击超过 5 秒会清零，左击不计数。
- 管理员页面提供提醒设置、快捷键和“返回普通设置”，不在普通导航中暴露。
- 提醒设置继续复用原配置、即时保存和调度器重置逻辑，健康与饥饿提醒仍真实可用。
- 快捷键页明确采用降级方案：当前不注册全局快捷键，只提供调用现有功能的真实按钮。
- 设置窗口的圆角外透明、关闭残影问题已修复。

#### 黑色背景根因与修复

主桌宠窗口已有 alpha=0 清屏和 Windows layered color-key 兜底，但设置子 viewport 之前只有：

```rust
.with_transparent(true)
CentralPanel + Color32::TRANSPARENT
```

设置子窗口没有按自己的 HWND 应用 Windows 原生透明兜底，部分 `eframe/glow` 合成路径会在圆角外显示黑色矩形。关闭时仅改变 Rust 状态，也可能让子 viewport 的系统合成表面延迟销毁。

当前修复：

- 保留设置 viewport 的 `.with_transparent(true)`。
- 设置根 `CentralPanel` 保持透明。
- `style.visuals.panel_fill` 改为 `Color32::TRANSPARENT`。
- 圆角面板外阴影改为暖色半透明，不再绘制黑色阴影底。
- 使用设置窗口标题查找属于当前进程的实际 HWND。
- 普通设置和管理员设置分别按实际 HWND 启用 `WS_EX_LAYERED + LWA_COLORKEY` 兼容兜底。
- 记录已配置 HWND，避免每帧重复设置。
- 点击关闭按钮时主动发送 `ViewportCommand::Close`，并重置管理员解锁和透明状态。

原生运行验证确认：

- 普通设置圆角外透明。
- 管理员设置圆角外透明。
- 返回普通设置正常。
- 关闭设置页后窗口列表只剩 `Xiaohu Pet` 主窗口。
- 主桌宠窗口透明背景未被破坏。

#### 修改文件

```text
src/settings_window.rs
README.md
HANDOFF.md
```

本轮没有修改：

```text
assets/pet/
assets/frames/
assets/frames_2x/
assets/frames.json
assets/frames_contact_sheet.jpg
```

因此没有运行 `python tools/process_frames.py`。头部活动继续使用 7 帧循环，运行时继续优先使用 `assets/frames_2x/`。

#### 源码验证

已通过：

```powershell
cargo fmt --check
cargo check
cargo test
cargo clippy --all-targets -- -D warnings
cargo build
```

测试结果：24 项全部通过，Clippy 无警告。

#### 最新发布包

用户已明确确认危险操作后执行：

```powershell
.\scripts\package-dist.ps1
```

当前发布目录：

```text
dist/
  xiaohu-pet.exe
  assets/
```

最新验证数据：

- `target/release/xiaohu-pet.exe` SHA-256：
  `483D362B895E96CDCB2DD7690E9AA1ED39191438053DEF119CA0116A6D4E10A6`
- `dist/xiaohu-pet.exe` SHA-256：相同。
- `dist/xiaohu-pet.exe` 大小：`5,885,440` 字节。
- 打包时间：`2026-06-20 15:46:13`。
- 源资源文件：108 个。
- `dist/assets` 文件：108 个。
- 缺失资源：0。
- 多余资源：0。

发布程序短时启动日志已确认：

```text
assets: using ...\dist\assets
animation: using 2x frame assets from ...\dist\assets\frames_2x
animation: loaded idle=6, hide=8, show=6, hole=1, head_exercise=7, eating=4
transparency: enabled alpha clear with native color-key fallback
settings transparency: enabled native color-key fallback
```

#### 下一位维护者最短步骤

1. 先阅读本节，再读当前 `src/settings_window.rs`。
2. 不要把提醒设置或快捷键重新放回普通导航。
3. 不要公开显示管理员入口提示；入口必须保持版本号右击 10 次。
4. 不要删除设置子窗口的 Windows HWND 透明兜底。
5. 设置页变更后测试普通模式、管理员模式、返回、关闭及圆角外透明。
6. 不修改素材时不要运行 `tools/process_frames.py`。
7. 修改素材时必须先运行 `python tools/process_frames.py`，并确认头部活动仍为 7 帧。
8. 代码修改后运行格式、检查、测试和 Clippy。
9. `scripts/package-dist.ps1` 会删除并重建 `dist/`，再次执行前必须重新获得明确确认。

### 2026-06-20 追加交接：隐藏管理员设置与设置窗口透明修复

- 普通设置导航现只保留：通用设置、外观与动画、互动设置、关于小狐。
- 在“关于小狐”的版本号文字上连续右击 10 次，会切换为“小狐管理员设置”；任意两次有效点击之间超过 5 秒会重置计数。
- 管理员设置独立维护提醒设置和快捷键两个分类，并提供“返回普通设置”；入口未暴露在普通导航中。
- 提醒设置继续使用原配置字段和即时保存链路；快捷键继续采用明确的窗口内功能按钮降级方案，不伪装成全局热键。
- 设置子 viewport 继续使用透明 viewport、透明 `CentralPanel` 和 alpha=0 应用清屏，同时按设置窗口实际 HWND 单独启用 Windows layered color-key 兜底。
- 根视觉样式的 `panel_fill` 改为透明，圆角外阴影改为暖色半透明，不再绘制黑色阴影底；关闭按钮会发送 `ViewportCommand::Close`，关闭后只保留主桌宠窗口。
- 已实测普通四项导航、版本号右击 10 次解锁、管理员提醒/快捷键页面、返回普通设置和关闭后无残留窗口。
- 本节记录打包前状态；当前 `dist/` 已按上方“最终交接”重新打包。
- 验证通过：`cargo fmt --check`、`cargo check`、`cargo test`（24 项）、`cargo build`。

### 2026-06-20 最终交接：设置页面重构与发布包

本节记录本轮最终完成状态。设置页视觉来源为用户提供的最新示意图：

```text
C:\Users\fangj\AppData\Local\Temp\codex-clipboard-8fe53593-76a0-4a2c-916b-0fdcb71579c4.png
```

#### 已完成内容

- `src/settings_window.rs` 已重构为约 `940 × 680` 的原生奶油橙色双栏设置窗口。
- 设置窗口使用无系统标题栏设计，顶部包含爪印、标题、最小化和关闭按钮；标题区域可拖动窗口。
- 左侧固定显示六个分类：通用设置、外观与动画、提醒设置、互动设置、快捷键、关于小狐。
- 左下角装饰直接使用现有 `assets/frames_2x/idle_01.png`，没有生成或替换角色素材。
- 右侧为独立滚动的圆角设置卡片，采用暖色 Toggle、Slider、ComboBox、胶囊按钮和确认弹层。
- 所有可编辑设置均改为即时应用并写入配置，不再依赖“保存”按钮。
- 设置窗口保持置顶，避免主桌宠窗口遮挡设置控件。

#### 当前可见功能范围

- 通用设置：开机启动、窗口置顶、隐藏模式、启动时显示、正常显示模式、透明度、缩放、简体中文说明。
- 外观与动画：默认小狐、动画开关、FPS、低资源模式、自由缩放按钮、气泡动画和气泡样式。
- 提醒设置：健康提醒、饥饿提醒、间隔、文案、动作、循环次数和立即触发。
- 互动设置：气泡总开关、悬停气泡、点击反馈、悬停冷却、气泡时长、关闭按钮和台词文件入口。
- 快捷键：明确说明未实现全局热键，仅提供调用当前真实功能的快捷操作按钮。
- 关于小狐：版本、技术栈、离线更新说明、反馈说明、二次确认重置和退出应用。

以下未实现能力没有伪装成可用控件：

```text
点击穿透
额外皮肤
英语界面
语音音效
喝水提醒
休息提醒
全局快捷键
联网检查更新
```

#### 配置与错误处理

- 新增 `interaction.click_feedback_enabled`，默认开启；旧配置通过 `#[serde(default)]` 正常兼容。
- 开机启动注册表操作失败时会恢复原开关状态并在设置页显示错误。
- 配置保存或打开台词文件失败时会显示可见反馈，不再只输出日志。
- 配置 JSON 损坏时会备份为 `config.json.invalid`，然后恢复并写入默认配置。
- 恢复默认设置必须二次确认，重置后设置窗口保持打开并立即刷新。
- 开发预览可设置 `XIAOHU_PET_OPEN_SETTINGS=1`，正常发布不受影响。

#### 运行态验证

- 六分类导航切换正常。
- `click_feedback_enabled` 已验证可即时改变并写入测试配置。
- 设置窗口不会再被置顶的小狐本体遮挡。
- 测试配置位于：

```text
runtime-check/settings-redesign-config/
runtime-check/packaged-settings-config/
```

- 视觉和功能检查记录已追加到 `design-qa.md`，最终结果为 `passed`。
- 本轮没有修改小狐源素材，因此没有运行 `tools/process_frames.py`。

### 2026-06-20 当前权威状态

本节是下一位维护者的首要入口。若后续历史章节与本节冲突，以本节、当前源码和实际验证结果为准。

#### 项目与技术边界

- 项目是独立的 Windows 离线桌宠，不是 Codex 插件或网页应用。
- 技术栈：Rust 2021、`eframe/egui 0.28`、`glow`、Windows 原生透明窗口。
- 禁止引入 Electron、Tauri、React、Vue、WebView、联网服务、AI 对话、语音、麦克风、广告或自动更新。
- 当前目录不是 Git 仓库。
- 主窗口必须继续使用 alpha=0 透明清屏；不得增加全窗口不透明背景。

#### 最新气泡实现

气泡已经按最新控制文档进行结构性重构：

```text
C:\Users\fangj\.codex\attachments\b3ec8e27-b378-419a-a0d9-d3c26c55b40b\pasted-text.txt
```

正式运行时完全使用 Rust/egui 绘制，核心文件：

```text
src/bubble_ui.rs
src/speech_bubble.rs
src/main.rs
```

当前逻辑尺寸：

```rust
pub const CARD_WIDTH: f32 = 180.0;
pub const CARD_HEIGHT: f32 = 90.0;
pub const BODY_HEIGHT: f32 = 66.0;
pub const BODY_RADIUS: f32 = 14.0;
```

气泡与右耳定位参数位于 `src/speech_bubble.rs`：

```rust
const BUBBLE_EAR_GAP: f32 = 0.8;
const TAIL_CENTER_FROM_RIGHT: f32 = 42.0;
const RIGHT_EAR_FROM_PET_RIGHT: f32 = 42.0;
```

后续需要微调尾尖与右耳的距离时，只改 `BUBBLE_EAR_GAP`。数值越小越靠近耳朵；当前值 `0.8` 是最新用户指定值。横向对准由另外两个 `42.0` 常量共同控制，不应在没有运行态检查时随意改变。

视觉与行为契约：

- 浅奶油色大圆角主体，柔和橙色外描边。
- 内部使用自绘圆角虚线缝线。
- 左下角爪印由 egui 图形直接绘制，不再依赖 `assets/ui/paw.png`；当前使用更深的橙色填充，并为掌垫和趾垫增加深色描边。
- 无顶部标签、无底部操作按钮。
- 右上角保留圆形 `×` 关闭按钮，视觉尺寸约 21 逻辑点，命中区域额外扩展。
- 主文案深棕色、粗体，使用气泡主体内的完整消息矩形严格水平和垂直居中，不再使用固定 `58.0` 高度。
- 尾尖横向对准小狐右耳内侧，垂直方向与右耳保持 `0.8` 逻辑点间距，不遮挡耳朵。
- 健康、饥饿、设置入口、普通说话和悬停说话全部复用同一组件。
- 设置入口正文仍可点击并打开“小狐设置”窗口。
- 气泡外部保持透明。

一体化尾巴实现：

- `build_bubble_outline()` 顺时针生成主体圆角与尾巴的唯一闭合轮廓。
- 主体底边到达尾巴右侧根部后直接进入两段三次 Bézier 曲线，再从左侧根部继续底边。
- 不存在完整矩形底边横穿尾巴根部，也不存在独立三角尾巴。
- 凹形轮廓不能直接依赖 epaint 默认填充；当前用耳切三角化生成填充 `Mesh`。
- 填充、外描边和两层暖色阴影均来源于同一组轮廓点。
- 单元测试 `outline_enters_tail_instead_of_crossing_its_base` 检查底边不穿过尾巴，并校验三角化面积。

当前视觉证据：

```text
runtime-check/bubble-redesign-runtime.png
runtime-check/bubble-redesign-comparison.png
design-qa.md
```

注意：上述截图和 `design-qa.md` 仍记录旧的 `260 × 170` 版本，仅可用于确认奶油配色、一体化尾巴和透明背景，不可作为当前 `180 × 90` 尺寸与右耳间距的最终视觉证据。下一次视觉验收应重新生成运行截图。

#### 当前功能契约

- 鼠标悬停小狐随机说话，默认冷却 30 秒，不使用普通随机定时器。
- 健康提醒默认每 60 分钟触发，文案为“活动一下头部再继续工作呀”。
- 饥饿提醒默认每 330 分钟触发，文案为“小狐饿了”。
- 气泡优先级：饥饿 > 健康 > 设置 > 普通。
- 双击小狐进入洞口，双击洞口恢复。
- 右键小狐或洞口只显示设置入口气泡，不恢复传统右键菜单。
- 自由缩放继续使用小视觉按钮与 `26 × 26` 独立命中区域。
- 点击反馈可在互动设置中关闭，字段为 `interaction.click_feedback_enabled`。
- 设置项修改后立即应用并持久化，不再需要点击保存。
- 设置、缩放、提醒、隐藏和动画逻辑不应因气泡修改而改变。

#### 最新验证结果

2026-06-20 设置页重构完成后已重新执行：

```powershell
cargo fmt --check
cargo check
cargo test
cargo clippy --all-targets -- -D warnings
```

结果：

- 格式检查通过。
- `cargo check` 通过。
- 22 项单元测试全部通过。
- Clippy 无警告。
- `cargo check` 在交接文档整理前再次通过。
- 最新 Release 构建及 `dist` 打包已完成。

#### 发布包状态

当前发布目录：

```text
dist/
  xiaohu-pet.exe
  assets/
```

发布验证：

- `target/release/xiaohu-pet.exe` SHA-256：
  `483D362B895E96CDCB2DD7690E9AA1ED39191438053DEF119CA0116A6D4E10A6`
- `dist/xiaohu-pet.exe` SHA-256：相同。
- `dist/xiaohu-pet.exe` 大小：`5,885,440` 字节。
- 最新打包时间：`2026-06-20 15:46:13`。
- 源资源文件：108 个。
- `dist/assets` 文件：108 个。
- 资源清单无差异。
- `dist/xiaohu-pet.exe` 已使用独立测试配置完成短时启动验证。
- 当前 `dist` 已包含隐藏管理员设置页、设置窗口透明修复、`180 × 90` 气泡、居中文字、加深描边脚印，以及 `BUBBLE_EAR_GAP = 0.8` 的右耳定位。

重新打包会删除并重建 `dist/`，属于项目规范中的危险操作。执行前必须按以下格式获得明确确认：

```text
⚠️ 注意！检测到危险操作！
操作类型：删除并重建 dist，重新打包发布程序
影响范围：现有 dist 内容将被清除并替换
风险评估：旧发布包会被覆盖；若中断，目录可能暂时不完整
我得确认一下，你真要这么干？请明确回复“是”。
```

获得确认后执行：

```powershell
.\scripts\package-dist.ps1
```

#### 下一次继续工作的最短步骤

1. 先阅读文档顶部“最终交接：管理员设置、透明修复与发布包”和“当前权威状态”。
2. 设置页工作优先检查 `src/settings_window.rs`、`src/app.rs`、`src/settings.rs`、`src/config.rs` 和 `design-qa.md`。
3. 不要恢复旧的单列系统默认设置页，也不要重新加入点击无反应的假功能。
4. 气泡工作检查 `src/bubble_ui.rs` 和 `src/speech_bubble.rs`；不要恢复旧版 `130 × 85` 或 `260 × 170` 气泡。
5. 素材工作继续以 `assets/pet/` 为源，运行时优先 `assets/frames_2x/`；修改源素材后先运行 `python tools/process_frames.py`。
6. 修改代码后运行 `cargo fmt --check`、`cargo check`、完整测试和 Clippy。
7. 设置页视觉预览使用 `XIAOHU_PET_OPEN_SETTINGS=1`；气泡预览使用 `XIAOHU_PET_PREVIEW_BUBBLE=health|hunger|settings|hover`。
8. 重点人工检查普通设置四分类、管理员入口和两分类、即时保存、错误反馈、重置确认、100%/125%/150% DPI，以及气泡文字和尾尖定位。
9. 只有在用户明确确认后才能再次删除并重建 `dist/`。

### 2026-06-19 气泡 UI 历史状态（已被 2026-06-20 摘要覆盖）

本轮已按最新气泡重构要求，将所有主要气泡统一为独立的 Rust/egui 气泡绘制模块：

```rust
pub const CARD_WIDTH: f32 = 260.0;
pub const CARD_HEIGHT: f32 = 170.0;
```

位置：

```text
src/bubble_ui.rs
src/speech_bubble.rs
```

当前视觉与交互契约：

- 健康提醒、饥饿提醒、右键设置入口、普通说话和悬停说话均复用 `SpeechBubble`。
- 气泡使用奶油色背景、柔和橙色外边框、内部圆角虚线缝线、代码绘制的淡爪印、暖色阴影和右下圆润尾巴。
- `build_bubble_outline()` 顺时针生成包含主体和尾巴的唯一闭合轮廓，主体底边在尾巴根部断开并直接进入两侧 Bézier 曲线。
- 凹形轮廓使用耳切三角化生成填充 Mesh，外描边继续使用同一组轮廓点，避免 epaint 默认凹路径填充产生对角线。
- 已取消所有气泡的底部操作按钮。
- 仅保留右上角圆形 `×` 关闭按钮。
- 主文案在卡片内水平、垂直居中，并自动换行。
- 右键设置入口没有“点击设置”按钮；点击设置气泡的正文区域会关闭气泡并打开“小狐设置”窗口。
- 气泡之外继续使用 alpha=0 透明清屏，不得增加全窗口不透明背景。
- `warm_card` 当前运行 UI 不绘制顶部标签；`speech.bubble_show_label` 字段仍为兼容配置保留，不要误以为运行时一定会显示标签。
- 爪印纹理继续使用 `assets/ui/paw.png`，并通过 `include_bytes!` 嵌入程序。

当前相关文件：

```text
src/speech_bubble.rs
src/settings.rs
src/settings_window.rs
src/app.rs
assets/ui/paw.png
bubble-preview.html
design-qa.md
README.md
```

当前预览与 QA：

```text
runtime-check/bubble-preview-centered.png
runtime-check/bubble-100x80.png
design-qa.md
```

注意：`bubble-100x80.png` 与旧版 `130 × 85` 截图都不是当前最终效果。下次继续时应以 `runtime-check/bubble-redesign-runtime.png` 和 `src/bubble_ui.rs` 为准。

本轮最终源码验证：

```powershell
cargo fmt --check
cargo check
cargo test
cargo clippy --all-targets -- -D warnings
```

结果：

- 格式检查通过。
- `cargo check` 通过。
- 20 项单元测试全部通过。
- Clippy 无警告。

发布状态：

- 当前源码已经是 `260 × 170` 的最新简洁奶油气泡。
- `dist/xiaohu-pet.exe` 尚未在本次重构后重新打包，因此当前 dist 不包含本轮新气泡。
- 下次需要发布时，先退出所有正在运行的 `xiaohu-pet.exe`，再执行：

```powershell
.\scripts\package-dist.ps1
```

- 打包脚本会删除并重建 `dist/`；必须继续遵守项目危险操作确认规范。

后续继续工作的最短步骤：

1. 阅读本节和 `src/speech_bubble.rs`。
2. 构建 release。
3. 使用 `XIAOHU_PET_PREVIEW_BUBBLE=health` 截取 `260 × 170` 效果图。
4. 确认正文没有裁切、关闭按钮命中正常、尾巴没有断线。
5. 获得危险操作确认后运行 `scripts/package-dist.ps1`。
6. 验证 dist 哈希、108 个资源文件清单和透明背景。

2026-06-19 紧急透明背景修复：

- 根因是主窗口 `clear_color()` 使用 alpha=1 的不透明暗紫色，透明效果完全依赖原生色键；色键未命中当前顶层窗口时会直接显示深色/黑色矩形。
- `src/app.rs` 已将清屏 alpha 改为 0，主窗口以真实透明清屏为基础。
- Windows 原生色键保留为 `eframe/glow` 兼容兜底，并从全局布尔状态改为按实际顶层 HWND 跟踪；同一 HWND 只初始化一次，句柄变化时才为新窗口重新配置。
- 已检查 97 张 `assets/pet`、`assets/frames`、`assets/frames_2x` PNG，全部包含 alpha 且存在全透明像素。
- 新增透明清屏回归测试。
- 发布程序已重建到 `dist/xiaohu-pet.exe`。
- 运行证据：
  - `runtime-check/transparent-hotfix-desktop.png`
  - `runtime-check/transparent-hotfix-err.log`
- 实际桌面合成截图确认：小狐和气泡周围直接透出后方窗口，没有黑色、白色、灰色或深色矩形。
- 本次独立启动日志中的透明初始化只出现 1 次。

当前项目已经完成以下新增优化：

1. 修复自由缩放按钮无法可靠拖动的问题。
2. 修复缩放过程中透明色键被反复设置、放大残影持续频闪的问题。
3. 将缩放按钮视觉尺寸缩小到原来的四分之一，同时保留足够大的透明点击区域。
4. 洞口抗锯齿优化。
5. 右键小狐或洞口显示“点击设置”入口气泡。
6. 点击入口气泡后打开独立的“小狐设置”原生窗口。
7. 原传统右键菜单功能全部迁移到专属设置窗口。

当前发布程序：

```text
dist/xiaohu-pet.exe
```

最后一次完整验证：

```powershell
cargo fmt --check
cargo check
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
.\scripts\package-dist.ps1
```

验证结果：

- Rust 格式检查通过。
- `cargo check` 通过。
- 18 项单元测试全部通过。
- Clippy 无警告。
- Release 构建成功。
- `target/release/xiaohu-pet.exe` 已同步到 `dist/xiaohu-pet.exe`。
- 两个可执行文件的 SHA-256 一致。
- `dist/xiaohu-pet.exe` 使用独立临时配置短时启动成功。
- 本次透明初始化日志只出现 1 次，不再持续刷屏。
- 实际桌面合成截图确认主窗口背景完全透明。
- 已使用真实 Windows 鼠标输入验证：
  - 右键小狐后不出现传统菜单。
  - 小狐窗口为设置入口气泡预留顶部空间。
  - 点击入口后出现标题为“小狐设置”的第二个原生窗口。
- 本轮自由缩放修复没有完成自动真实鼠标拖动验收，原因见“已知限制”；需要使用者手动确认最终拖动手感。

最新运行证据：

```text
runtime-check/transparent-hotfix-desktop.png
runtime-check/transparent-hotfix-err.log
runtime-check/xiaohu-settings-window.png
runtime-check/flicker-fix-err.log
runtime-check/resize-interaction-fix-err.log
```

## 2026-06-19 紧急透明背景修复

### 故障现象

- 小狐窗口周围出现黑色或深色矩形。
- PNG 自身透明，但窗口未透出后方桌面内容。
- 缩放、动画、气泡或设置窗口操作后可能暴露不透明底色。

### 最终根因

项目不是 WebView、Tauri、Electron 或 Canvas 应用，而是 Rust + `eframe/egui` 原生桌面程序，因此 CSS、Canvas 和 Tauri 配置均不适用。

主窗口虽然通过 `ViewportBuilder::with_transparent(true)` 请求透明，但 `PetApp::clear_color()` 在 Windows 上返回：

```rust
[4.0 / 255.0, 0.0, 4.0 / 255.0, 1.0]
```

其中 alpha 为 `1.0`，实际绘制的是不透明暗紫色。过去窗口完全依赖 `SetLayeredWindowAttributes(..., LWA_COLORKEY)` 把该颜色扣成透明。一旦色键未应用到当前实际顶层 HWND，不透明清屏色就会显示为黑色或深色矩形。

### 修改内容

主要修改：

```text
src/app.rs
README.md
HANDOFF.md
```

`src/app.rs`：

1. 新增统一透明清屏常量：

```rust
const TRANSPARENT_CLEAR_COLOR: [f32; 4] =
    [4.0 / 255.0, 0.0, 4.0 / 255.0, 0.0];
```

2. `clear_color()` 始终返回 alpha 为 `0.0` 的透明颜色。
3. `CentralPanel` 继续使用 `Color32::TRANSPARENT`，没有全屏不透明根面板。
4. 原来的 `native_transparency_configured: bool` 改为：

```rust
native_transparency_hwnd: Option<isize>
```

5. 新增 `windows_root_hwnd()`，获取当前实际顶层窗口句柄。
6. Windows 色键仅作为旧版 `eframe/glow` 的兼容兜底：
   - 同一个 HWND 只初始化一次。
   - HWND 真正变化时才为新句柄初始化。
   - 不在动画、resize、hover 或图片切帧循环中反复设置。
7. 新增单元测试 `window_clear_color_stays_fully_transparent`，防止以后把清屏 alpha 改回不透明。

### 素材检查结论

已检查以下目录共 97 张 PNG：

```text
assets/pet/
assets/frames/
assets/frames_2x/
```

检查结果：

- 所有图片都包含 alpha 通道。
- 所有图片都存在全透明像素。
- `tools/process_frames.py` 使用 `RGBA` 处理和保存素材。
- 本次黑底不是素材 alpha 丢失导致。

不要为了修复此问题把素材转换成 RGB，也不要在透明区域合成黑色背景。

### 验证结果

已执行：

```powershell
cargo fmt --check
cargo check
cargo test
cargo clippy --all-targets -- -D warnings
.\scripts\package-dist.ps1
```

结果：

- 18 项测试全部通过。
- Clippy 无警告。
- Release 构建和 dist 打包成功。
- `dist/xiaohu-pet.exe` 与 `target/release/xiaohu-pet.exe` SHA-256 一致。
- 独立临时配置启动成功。
- 本次进程透明初始化日志数量为 1。
- 桌面合成截图中，小狐和气泡之外直接显示后方应用，没有黑色、白色、灰色或深色矩形。

关键证据：

```text
runtime-check/transparent-hotfix-desktop.png
runtime-check/transparent-hotfix-err.log
runtime-check/transparent-hotfix-config/
```

### 后续维护禁区

- 不要把 `clear_color()` 的 alpha 改回 `1.0`。
- 不要新增黑色、深色或其他不透明全屏背景。
- 不要删除 `with_transparent(true)`。
- 不要把原生透明初始化放进动画、resize、hover 或图片切换循环。
- 不要恢复仅靠全局布尔值记录透明初始化的做法，应继续按实际 HWND 跟踪。
- 不要使用接近桌面颜色的假透明。
- 不要引入 Electron、Tauri、WebView 或网页框架来绕过问题。

## 2026-06-19 自由缩放与频闪修复

### 问题现象

- 右下角缩放按钮显示后难以点击或按住无反应。
- 鼠标离开按钮或小狐区域后缩放可能中断。
- 缩放可能与小狐窗口拖动、单击说话或双击隐藏发生冲突。
- 使用过程中可能同时出现原大小小狐和放大残影。
- 放大残影持续频闪。
- 命令行反复输出：

```text
transparency: enabled native dark color key on hwnd=...
```

### 根因

1. 缩放按钮视觉尺寸从 `34 × 34` 缩小为 `8.5 × 8.5` 后，命中区域也随之变小，实际操作困难。
2. 原实现依赖 egui 窗口内指针状态，鼠标越过窗口边界后无法保证持续收到拖动事件。
3. 缩放时窗口本身会改变尺寸和位置，如果同时用窗口相对坐标计算鼠标位移，会形成坐标反馈并导致跳动。
4. `resize_for_content()` 每次调整窗口尺寸时都会重置 `native_transparency_configured`，使 Windows layered-window 色键 API 在连续重绘中被反复调用，引发日志刷屏和合成频闪。
5. 缩放期间通用的 `capture_position()` 可能覆盖底部中心锚点计算出的目标位置。

### 当前实现

主要修改文件：

```text
src/app.rs
```

实现要点：

- 缩放按钮视觉尺寸：

```rust
RESIZE_HANDLE_SIZE = 8.5
```

- 独立透明命中区域：

```rust
RESIZE_HANDLE_HIT_SIZE = 26.0
```

- 按钮中心放在小狐图像右下角外侧，避免遮挡主体。
- 绘制矩形和交互矩形分离：用户看到小按钮，但仍有 `26 × 26` 的可点击区域。
- Windows 下通过 `SetCapture` 捕获鼠标；松开、取消或进入隐藏模式时通过 `ReleaseCapture` 释放。
- Windows 下通过 `GetCursorPos` 使用系统屏幕坐标计算拖动距离，鼠标移出窗口后仍可继续缩放。
- 缩放期间保持窗口底部中心锚点。
- 缩放期间暂停通用位置捕获，并将锚定后的新位置同步到配置，避免结束时位置回跳。
- 缩放手势优先于小狐拖动、点击说话、双击隐藏和右键设置入口。
- 缩放开始时清除普通气泡并取消小狐指针手势。
- 缩放结束时保存统一的 `window.scale` 和最终窗口位置。
- 进入隐藏模式、退出隐藏模式或关闭自由缩放功能时会取消缩放并释放鼠标捕获。
- 隐藏模式下不显示小狐本体缩放按钮。
- 窗口动态改变尺寸时不再重置透明色键配置状态；同一窗口生命周期只配置一次原生透明色键。

### 本轮验证

执行：

```powershell
cargo fmt --check
cargo check
cargo test
cargo build --release
```

结果：

- 全部通过。
- 当前测试数：17。
- 新增测试覆盖“小视觉按钮 + 大命中区域”的几何关系。
- 原有测试继续覆盖缩放范围 clamp、单击、双击、窗口拖动和 Hover 状态。
- `dist/xiaohu-pet.exe` 短时启动正常。
- `runtime-check/resize-interaction-fix-err.log` 只出现一次透明色键日志。

### 必须人工验收

退出所有旧版 `xiaohu-pet.exe` 后运行：

```text
dist/xiaohu-pet.exe
```

逐项确认：

1. 鼠标悬停小狐时，右下角外侧出现小型缩放按钮。
2. 按钮视觉尺寸较小，但容易点击。
3. 按住按钮向右下拖动，小狐实时放大。
4. 按住按钮向左上拖动，小狐实时缩小。
5. 鼠标移出小狐和窗口区域后，按住状态下仍可继续缩放。
6. 拖动过程中按钮保持显示。
7. 缩放过程中小狐底部中心基本固定，没有明显跳动。
8. 缩放不会移动整只小狐。
9. 缩放不会触发说话气泡。
10. 缩放不会触发双击隐藏。
11. 松开鼠标后立即停止缩放。
12. 重启应用后恢复上次缩放比例和位置。
13. 藏进洞里后不显示小狐本体缩放按钮。
14. 命令行不再连续输出透明色键日志。
15. 不再出现一大一小两个小狐或放大残影频闪。

## 给新对话的指令

请先完整阅读：

1. `HANDOFF.md`
2. `01.md`
3. `02.md`
4. `03.md`
5. `04.md`
6. `README.md`

然后检查当前文件和构建结果，不要假设交接内容一定仍是最新状态。

本轮新增素材优化相关文件，开始工作前还应检查：

7. `tools/process_frames.py`
8. `assets/frames.json`
9. `assets/frames_contact_sheet.jpg`

然后重点检查：

10. `src/speech_bubble.rs`
11. `src/settings_window.rs`
12. `src/settings.rs`
13. `src/app.rs`

本项目的工作规范：

- 删除文件或目录、批量修改、移动系统文件前必须获得明确确认。
- 执行 `git commit`、`git push`、`git reset --hard` 前必须获得明确确认。
- 修改环境变量、系统设置、权限、数据库结构或生产环境数据前必须获得明确确认。
- 全局安装、卸载或更新核心依赖前必须获得明确确认。
- 不要引入 Electron、Tauri、React、Vue 或浏览器内核。
- 不要联网，不要增加 AI 对话、语音、麦克风、广告或自动更新。
- 当前目录不是 Git 仓库。
- 用户已明确授权本轮素材优化范围内的普通实现选择采用推荐方案，不必反复确认；但新对话仍应遵守上面的危险操作确认规范。

## 当前关键交互契约

### 右键设置入口

- 小狐本体和洞口均不再打开传统右键菜单。
- 右键后只显示一个设置入口气泡。
- 气泡内容只能是：

```text
点击设置
```

- “点击设置”使用手形光标，悬停时显示下划线。
- 点击后关闭入口气泡并打开独立的“小狐设置”窗口。
- 气泡右上角保留 `×`，点击只关闭气泡。
- 设置入口优先级高于普通说话和悬停说话，低于健康和饥饿提醒。
- 健康或饥饿提醒显示时，右键设置入口请求会被忽略。
- 右键帧必须绕过普通点击、双击、窗口拖动和自由缩放状态机。

配置契约：

```json
{
  "interaction": {
    "right_click_opens_settings_bubble": true,
    "show_traditional_context_menu": false
  }
}
```

`AppConfig::sanitized()` 会强制保持上述行为，旧配置不能重新启用传统菜单。

### 小狐设置窗口

设置窗口是独立的原生 egui viewport，标题为：

```text
小狐设置
```

窗口当前包含：

- 基础设置
- 显示设置
- 气泡设置
- 健康提醒设置
- 饥饿提醒设置
- 隐藏模式设置
- 素材与动画设置
- 交互设置

已迁移的旧菜单能力：

- 显示或隐藏小狐
- 窗口置顶
- 说话气泡开关
- 鼠标悬停说话开关
- 立即说一句
- 藏进洞里或从洞里出来
- 开机自启
- 固定缩放比例
- 自由缩放按钮开关
- 恢复默认大小
- 健康提醒开关和立即播放
- 饥饿提醒开关和立即触发
- 恢复默认设置
- 退出应用

设置窗口提供保存、取消、恢复默认设置、关闭和退出应用入口。普通配置编辑在点击“保存”后写入本地配置；明确的即时动作会立即执行。

设置窗口打开期间：

- 暂停普通悬停随机说话。
- 自动健康和饥饿提醒延后。
- 小狐仍保持显示和动画。

### 自由缩放

- 小狐正常显示时，鼠标悬停会在右下角主体外侧显示缩放按钮。
- 按钮视觉尺寸为 `8.5 × 8.5`，透明命中区域为 `26 × 26`。
- 小视觉尺寸与命中区域分离，不能将交互区域重新缩小到按钮视觉尺寸。
- 默认范围为 50%–180%。
- 缩放比例保存在统一的 `window.scale` 字段。
- 固定缩放按钮与自由缩放不使用两套状态。
- 拖动缩放期间不会触发窗口拖动、点击说话、双击隐藏或右键设置入口。
- 缩放时使用固定的窗口底部中心锚点。
- Windows 下必须保留 `SetCapture`、`ReleaseCapture` 和 `GetCursorPos` 逻辑，否则鼠标移出窗口后会再次中断。
- 动态窗口尺寸变化后不要反复调用 `SetLayeredWindowAttributes`。
- 缩放按钮状态与范围保存在：

```json
{
  "window": {
    "scale": 1.0,
    "free_resize_enabled": true,
    "min_scale": 0.5,
    "max_scale": 1.8
  }
}
```

### 洞口素材

- 洞口源素材：`assets/pet/hole.png`
- 1x 运行帧：`assets/frames/hole.png`
- 2x 运行帧：`assets/frames_2x/hole.png`
- 源洞口尺寸为 `220 × 90`。
- 源素材四周透明安全边距至少 18px。
- 洞口由 `tools/process_frames.py` 使用 4x 超采样、柔和阴影和 alpha feather 确定性绘制。
- 2x 洞口使用独立高分辨率绘制，不是低分辨率洞口简单放大。
- 完全透明像素的 RGB 已归零，避免透明残边。
- 不要直接手工修改派生的 `assets/frames/` 或 `assets/frames_2x/`。


## 项目概况

这是一个 Rust + `eframe/egui` 编写的 Windows 离线桌宠。

主要功能：

- 无边框、透明、置顶的狐狸桌宠窗口。
- 本地 PNG 动画和本地台词。
- 拖动桌宠并保存位置。
- 双击狐狸藏进洞里，双击洞口恢复。
- 右键小狐或洞口只显示“点击设置”气泡，点击后打开独立“小狐设置”窗口。
- 鼠标进入狐狸区域时随机说话，默认冷却 30 秒。
- 每 60 分钟头部活动提醒。
- 每 330 分钟饥饿提醒。

## 06：右键设置入口气泡与专属设置窗口

已完成：

- 小狐本体和洞口不再显示传统右键菜单。
- 右键只显示现有视觉风格的“点击设置”气泡。
- 设置入口可点击，使用手形光标和悬停下划线。
- 设置入口优先级高于普通/悬停台词，低于健康和饥饿提醒。
- 点击后关闭入口气泡并打开独立的“小狐设置”原生窗口。
- 设置窗口打开期间暂停普通悬停随机说话和自动提醒触发。
- 原菜单功能全部迁移到设置窗口，包括显示/隐藏、置顶、气泡、悬停说话、立即说一句、隐藏模式、开机自启、固定/自由缩放、健康/饥饿提醒、恢复默认设置和退出。
- 新增 `interaction.right_click_opens_settings_bubble=true` 和 `interaction.show_traditional_context_menu=false`；配置清理会保持这一交互契约。
- 真实 Windows 输入验证已确认：右键后窗口为入口气泡预留顶部空间，点击“点击设置”后出现标题为“小狐设置”的第二个原生窗口。
- 运行证据：`runtime-check/xiaohu-settings-window.png`。

## 四项任务完成状态

### 01：资源、透明背景、气泡和隐藏交互

已完成：

- 资源搜索顺序为：
  1. exe 同级 `assets/`
  2. 当前工作目录 `assets/`
  3. `CARGO_MANIFEST_DIR/assets`
- 资源根目录必须包含 `pet/`、`dialogues/` 和至少一个 `idle_*.png`。
- 加载失败会输出具体日志。
- 新增 `scripts/package-dist.ps1`。
- 发布结构：

```text
dist/
  xiaohu-pet.exe
  assets/
    pet/
    dialogues/
```

- Windows 主窗口使用 alpha=0 的真实透明清屏；原生 layered-window 暗色色键仅作为 `eframe/glow` 兼容兜底。
- 原生透明状态按实际顶层 HWND 跟踪；普通动态尺寸变化不会重复初始化，只有 HWND 变化时才为新句柄配置一次。
- Windows 自动加载微软雅黑或宋体，中文气泡不再显示方框。
- 气泡预留在狐狸上方，不覆盖狐狸本体。
- 气泡宽度和高度参与窗口尺寸计算。
- 删除了 `-` 最小化按钮。
- 单击洞口不会恢复，只允许双击或在“小狐设置”中恢复。
- hide/show/idle/hole 切换会重置动画帧并调整窗口尺寸。
- 不同尺寸帧使用动画组最大画布，底部居中绘制，避免裁切和明显跳动。
- 双击会取消待处理单击。
- 拖动使用 Windows 原生窗口拖动，不触发单击或双击。

### 02：每小时头部活动提醒

已完成：

- 配置项 `health_reminder`。
- 默认间隔 60 分钟。
- 默认文案：`活动一下头部再继续工作呀`。
- 默认播放 4 次头部活动循环。
- 动作速度为 7 FPS，约 143ms/帧。
- 隐藏时默认不触发。
- 拖动、设置窗口、hide/show 或其他一次性动画期间延后。
- “小狐设置”提供开关及立即播放入口。
- 手动立即播放不会重置原定时器。
- 动画结束后清除健康提醒气泡并恢复 idle。

当前头部素材复用了最接近的 idle 帧，是可运行降级方案。README 已说明后续可替换正式左右转头素材。

### 03：随机说话改为鼠标悬停

已完成：

- 删除普通随机说话定时调度。
- `scheduler.rs` 只调度健康和饥饿提醒。
- 鼠标从外部进入狐狸区域时才触发。
- 默认冷却 30 秒。
- 鼠标持续停留不会反复触发。
- 隐藏、拖动或播放一次性动画时不触发。
- 台词文件：`assets/dialogues/hover.txt`。
- 文件缺失或为空时静默跳过。
- “小狐设置”提供“鼠标悬停说话”开关。
- 设置窗口提供悬停开关、冷却时间和编辑台词入口。

`assets/dialogues/random.txt` 仍作为旧文件保留，但代码不再加载它。

### 04：饥饿提醒与吃饭动作

已完成：

- 配置项 `hunger_reminder`。
- 默认间隔 330 分钟。
- 默认文案：`小狐饿了`。
- 默认播放吃饭动作 4 次。
- 动作速度为 7 FPS，约 143ms/帧。
- 饥饿提醒优先级高于健康和普通气泡。
- 饥饿动画结束后清除饥饿气泡。
- 健康和饥饿同时到期时，先播放饥饿，再播放健康。
- 气泡总开关关闭时，可按配置继续播放吃饭动画。
- “小狐设置”提供开关及立即播放入口。

## 05：头部活动正式素材与高清边缘优化

已完成：

- 原有 `assets/pet/head_exercise/` 的 4 张素材只是 idle 帧复用：
  - `head_center_01` 来自 `idle_01`
  - `head_left_01` 来自 `idle_03`
  - `head_right_01` 来自 `idle_05`
  - `head_center_02` 来自 `idle_06`
- 已替换为 7 帧头部活动循环：

```text
head_center_01.png
head_left_01.png
head_left_02.png
head_center_02.png
head_right_01.png
head_right_02.png
head_center_03.png
```

- 播放顺序为：

```text
回正 → 左转一级 → 左转二级 → 回正 → 右转一级 → 右转二级 → 回正
```

- 未采用首轮生成式图片。该结果存在脸型、围巾徽章和比例漂移，已判定不合格且未写入项目。
- 最终扭头素材使用现有小狐 idle 原图进行确定性局部处理：
  - 身体、爪子、尾巴、蓝灰围巾和徽章固定。
  - 只改变头部区域的位置、朝向和轻微透视感。
  - 右转帧只处理头部，不镜像身体和徽章。
- 新增 `tools/process_frames.py`，负责：
  - 重建身份锁定的头部活动帧。
  - 清理 alpha 小于 8 的低透明度噪点。
  - 对半透明边缘进行颜色去污染。
  - 将所有运行帧放入统一画布。
  - 使用底部中心锚点对齐。
  - 生成 1x、2x 帧和 `frames.json`。
  - 生成素材总览图。
- 当前处理帧统一规格：
  - 1x：`248 × 264`
  - 2x：`496 × 528`
  - 逻辑锚点：`(124, 248)`
  - 锚点类型：底部中心
  - 最小透明安全边距：1x 16px，2x 32px
  - 2x 重采样：Lanczos
- 新增派生素材目录：

```text
assets/
  frames/
  frames_2x/
  frames.json
  frames_contact_sheet.jpg
```

- `assets/pet/` 仍是原始素材层；不要直接把派生帧当作原始素材维护。
- 程序运行时优先加载 `assets/frames_2x/`，并以 1x 逻辑尺寸显示，不会把小狐显示成两倍大。
- 如果 `frames_2x/` 不存在，程序会回退到原有 `assets/pet/`。
- egui 仍使用线性纹理过滤，并增加按 `pixels_per_point` 对齐物理像素的处理，减少 125%、150% DPI 或非整数缩放时的边缘抖动。
- 自由缩放按钮现在位于显式分配的右侧和底部透明操作槽中，绘制区域、命中区域和窗口空间一致，避免按钮可见但拖动事件落在裁剪区外。
- 没有引入 CSS、Canvas、网页框架或浏览器层；用户任务中的网页显示要求已等价落实到 Rust + egui 渲染链。
- `scripts/package-dist.ps1` 已改为复制并校验完整 `assets/`，包括：
  - 原始帧
  - 1x/2x 优化帧
  - 元数据
  - 总览图
  - 台词

## 关键代码

- `src/app.rs`
  - 主协调器。
  - 资源定位。
  - 提醒队列和优先级。
  - hide/show 状态切换。
  - 动态窗口尺寸。
  - Windows 原生透明窗口。
  - 中文字体加载。

- `src/animation.rs`
  - `Idle`、`Hide`、`Show`、`Hole`、`HeadExercise`、`Eating`。
  - 一次性动画循环和完成事件。
  - 缺失素材 fallback。
  - 动画组画布尺寸。

- `src/pet_window.rs`
  - 单击延迟。
  - 双击识别。
  - 原生拖动。
  - Hover 进入边沿事件。

- `src/speech_bubble.rs`
  - `Hunger > Health > Ordinary` 优先级。
  - 自动关闭和手动关闭。
  - 气泡尺寸估算和顶部布局。

- `src/scheduler.rs`
  - 健康与饥饿两个低频 deadline。
  - 普通悬停说话不使用定时器。

- `src/settings.rs`
  - 所有配置结构、默认值和范围清理。

- `src/settings_window.rs`
  - 悬停、健康和饥饿设置 UI。

- `src/tray.rs`
  - 旧桌宠右键菜单实现，已不再由 `main.rs` 编译或调用；保留文件仅供历史参考。

- `src/config.rs`
  - 默认配置路径。
  - 支持测试用 `XIAOHU_PET_CONFIG_DIR` 覆盖配置目录。

## 素材

基础素材：

```text
assets/pet/idle_*.png
assets/pet/hide_*.png
assets/pet/show_*.png
assets/pet/hole.png
```

头部活动：

```text
assets/pet/head_exercise/
```

处理后运行帧：

```text
assets/frames/
assets/frames_2x/
assets/frames.json
```

素材总览：

```text
assets/frames_contact_sheet.jpg
```

吃饭动作：

```text
assets/pet/eating/
```

台词：

```text
assets/dialogues/startup.txt
assets/dialogues/click.txt
assets/dialogues/hover.txt
assets/dialogues/drag_end.txt
assets/dialogues/menu.txt
```

## 已通过的验证

最后一次验证结果：

```powershell
python tools/process_frames.py
cargo fmt --check
cargo check
cargo test
cargo clippy --all-targets -- -D warnings
.\scripts\package-dist.ps1
```

结果：

- 素材处理脚本成功生成 32 张 1x 和 32 张 2x 帧。
- 所有 1x 帧均为 `248 × 264`。
- 所有 2x 帧均为 `496 × 528`。
- 所有帧满足安全边距要求。
- 所有输出帧透明角为 `(0, 0, 0, 0)`。
- 所有非零 alpha 均不小于 8。
- 原 idle 帧低 alpha 1–7 噪点：4087 → 0。
- 检测到的疑似青色边缘像素：4207 → 889。
- 12 项测试全部通过。
- Clippy 无警告。
- release 构建成功。
- dist 打包和结构验证成功。
- 源 `assets/` 与 `dist/assets/` 均为 106 个文件，文件清单完全一致。
- 短时启动 `dist/xiaohu-pet.exe` 后，日志确认：

```text
assets: using ...\dist\assets
animation: using 2x frame assets from ...\dist\assets\frames_2x
animation: loaded idle=6, hide=8, show=6, hole=1, head_exercise=7, eating=4; max canvas=248x264
transparency: enabled native dark color key
```

测试覆盖：

- 隐藏和恢复状态转换。
- 重复隐藏/恢复请求幂等。
- 提醒关闭后不唤醒。
- 单独重置一种提醒不影响另一种。
- 默认配置契约。
- 非法 `hidden=true + enabled=false` 自动修正。
- 气泡优先级和完成后清理。
- 延迟单击。
- 双击不产生延迟单击。
- 拖动不产生单击或双击。
- Hover 只在进入边沿触发。

## 运行时证据

证据目录：

```text
runtime-check/
```

重要文件：

- `dark-key-transparent.png`
  - 最新暗色色键透明截图。
  - 背景透出后方窗口，没有黑色矩形和亮青描边。

- `hidden-hole-composite.png`
  - 隐藏状态洞口完整显示，窗口尺寸适配。

- `event-hunger.png`
  - 饥饿文案和吃饭动作。

- `event-health.png`
  - 健康文案和头部活动动作。

- `health-during.png`
  - 健康动作播放中。

- `health-after-idle.png`
  - 健康动作完成后恢复 idle。

- `event-seq-err.log`
  - 饥饿完成后启动健康提醒的顺序日志。

- `health-done-err.log`
  - `HeadExercise` 完整循环 4 次、清除健康气泡、恢复 idle 的日志。

- `asset-opt-stderr.log`
  - 本轮素材优化后的短时启动日志。
  - 确认 dist 加载 `frames_2x`。
  - 确认 `head_exercise=7`。
  - 确认逻辑最大画布为 `248x264`。

运行日志会显示：

```text
assets: using ...\dist\assets
animation: using 2x frame assets from ...\assets\frames_2x
animation: loaded idle=6, hide=8, show=6, hole=1, head_exercise=7, eating=4; max canvas=248x264
transparency: enabled native dark color key
```

## 已知限制

- Codex 的 Windows Computer Use 插件当前存在 `@oai/sky` 包导出错误，无法自动发送鼠标双击和右键操作。
- 双击、拖动、Hover 和缩放几何已通过输入级或单元测试，但本轮自由缩放没有 Computer Use 录制的真实鼠标操作视频。
- 本轮再次尝试 Windows Computer Use，仍出现相同错误：

```text
Package subpath './dist/project/cua/sky_js/src/targets/windows/internal/computer_use_client_base.js'
is not defined by "exports" in @oai/sky/package.json
```

- 因此自由缩放的“移出窗口继续拖动”和最终手感仍需人工验收；当前自动证据为单元测试、release 构建、真实进程启动日志及透明色键调用次数。
- 当前扭头帧是基于现有小狐原图的确定性局部变换，不是新的完整 3D 渲染。优点是角色身份、围巾和徽章稳定；限制是极端侧脸角度不会像重新建模那样明显。
- `assets/frames_2x/` 是从当前源帧使用 Lanczos 生成的 2x 版本，可改善浏览器/egui 缩放采样，但不会凭空产生原图不存在的纹理细节。
- 原始 `spritesheet_reference.png` 自身仍带有明显青色边缘污染；当前运行帧经过处理后已明显减少，但检测仍存在少量疑似青色边缘像素。不要直接从参考图紧贴边缘重新切帧。
- `tools/process_frames.py` 当前依赖 Python、Pillow 和 NumPy。仓库没有单独的 Python 依赖锁文件。
- 当前没有真正的 Windows 系统托盘图标；`tray.rs` 的旧右键菜单代码已停用。
- Windows 当前以 alpha=0 透明清屏为基础，同时保留暗色色键兼容兜底；当前桌面合成截图符合透明要求。

## 下一步建议

优先级从高到低：

1. 先完成上述自由缩放 15 项人工验收；若仍有问题，记录鼠标拖动方向、系统缩放比例、起始 `window.scale` 和是否越过窗口边界。
2. Computer Use 插件恢复后，录制自由缩放真实拖动测试，并补录 100%、125%、150% DPI 下的运行截图。
3. 测试多显示器和不同 DPI 显示器之间拖动后的缩放行为，重点检查 `GetCursorPos` 屏幕坐标和 egui points 的换算。
4. 如果用户提供更高分辨率或分层的小狐源图，可在保持相同角色设定的前提下替换源帧，再运行 `tools/process_frames.py`。
5. 将当前内联素材校验逻辑整理成正式的 `tools/validate_frames.py`，方便 CI 或手动复验。
6. 为 `tools/process_frames.py` 增加依赖说明或轻量 requirements 文件。
7. 增加真正的 Windows 系统托盘，支持完全隐藏和恢复桌宠。

## 素材修改规则

后续维护必须保留：

- 橙色毛绒狐狸主体。
- 白色脸颊、胸口和尾尖。
- 蓝灰色围巾。
- 围巾上的现有徽章及顺序。
- 现有眼睛、鼻子、耳朵风格。
- 身体比例、坐姿、脚底基线和毛绒质感。

允许修改：

- 头部朝向。
- 眼神方向。
- 与头部转动直接相关的轻微颈部或围巾响应。
- 透明边缘、去污染、安全边距和画布对齐。

不允许：

- 重新设计脸型、身体或配色。
- 改变围巾或徽章。
- 镜像整只狐狸作为右转帧。
- 使用不同尺寸或不同锚点的运行帧。
- 在运行帧中保留青色网格、背景预览色或低 alpha 噪点。
- 直接手工修改 `assets/frames/` 或 `assets/frames_2x/` 后不更新源帧。

## 重新生成素材

在项目根目录运行：

```powershell
python tools/process_frames.py
```

重新生成后至少验证：

```powershell
cargo fmt --check
cargo check
cargo test
cargo clippy --all-targets -- -D warnings
.\scripts\package-dist.ps1
```

并检查：

- `assets/frames_contact_sheet.jpg`
- `assets/frames.json`
- `runtime-check/asset-opt-stderr.log`
- `dist/assets/frames_2x/head_exercise/`

## 新对话推荐开场提示

```text
请继续维护 C:\Users\fangj\OneDrive\桌面\xiaohu pet。

先完整阅读 HANDOFF.md、01.md、02.md、03.md、04.md、README.md 和 tools/process_frames.py，再检查 assets/frames.json、assets/frames_contact_sheet.jpg、当前源码及 dist，不要从头重做已经完成的工作。

当前功能任务和素材优化均已完成。运行时优先使用 assets/frames_2x，头部活动已经是 7 帧循环。不要把素材退回旧的 4 张 idle 占位帧，也不要改变小狐形象、围巾、徽章、配色或毛绒风格。

修改源素材后先运行 python tools/process_frames.py，再运行 cargo fmt --check、cargo check、cargo test、cargo clippy --all-targets -- -D warnings 和 scripts/package-dist.ps1。

遵守项目危险操作确认规范，不要使用 Electron、Tauri、网页框架、联网服务、AI 对话、语音、麦克风、广告或自动更新。
```
