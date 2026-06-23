# Xiaohu Pet 交接文档：版本号 / 小狐名字 / 主人名字 / 气泡模板 / 文字居中

更新时间：2026-06-21  
项目目录：`C:\Users\fangj\OneDrive\桌面\xiaohu pet`

## 1. 本次交接结论

本轮是在“管理员设置页 + 气泡内容管理”基线上继续追加，已完成：

1. 对外显示版本号改为 `0.10.01`。
2. `Cargo.toml` 实际构建版本改为 `0.10.1`，避免 Cargo 前导零问题。
3. 普通设置页“通用设置”新增“小狐名字”选择。
4. 可选名字为“森森”和“小十一”。
5. 默认名字为“小十一”。
6. 主人名字统一固定为“十一”。
7. 气泡和对话支持 `{pet_name}` / `{owner_name}` 模板变量。
8. 气泡内容管理保存模板原文，预览和正式显示时再渲染模板。
9. 气泡主文案、副文案、标签文字改为按有效内容区域视觉居中。
10. 已完成 `cargo fmt`、`cargo check`、`cargo test` 和重新打包 `dist/`。

## 2. 本次明确没有动的内容

以下基础链路没有主动改：

- 主窗口透明逻辑
- native color-key fallback
- 小狐拖动逻辑
- 右下角缩放逻辑
- 右击小狐打开设置逻辑
- 启动位置逻辑
- 主窗口画布尺寸算法
- 气泡轮廓、尾巴和爪印主体绘制逻辑

说明：

- `src/speech_bubble.rs` 只调整了气泡内部文本排版，不改轮廓和尾巴。
- `src/app.rs` 只把气泡/对话文本接到模板渲染，不碰透明和交互主链路。

## 3. 本次修改的文件

- `Cargo.toml`
- `src/settings.rs`
- `src/main.rs`
- `src/settings_window.rs`
- `src/bubble_content.rs`
- `src/app.rs`
- `src/speech_bubble.rs`
- `assets/dialogues/startup.txt`
- `assets/dialogues/click.txt`
- `assets/dialogues/hover.txt`

## 4. 版本号实现方式

### 4.1 统一常量

在 `src/settings.rs` 中新增：

- `APP_NAME = "小狐桌宠"`
- `APP_DISPLAY_VERSION = "0.10.01"`
- `OWNER_NAME = "十一"`

### 4.2 Cargo 版本

`Cargo.toml` 当前为：

```toml
version = "0.10.1"
```

### 4.3 关于页显示

“关于小狐”页的版本展示改为：

```text
版本号：0.10.01
```

管理员入口仍然绑定在这一行文本的右击计数区域上，没有改解锁规则。

## 5. 小狐名字配置结构

在 `src/settings.rs` 中新增：

- `GeneralSettings`
- `PetName`

当前结构：

```rust
pub struct AppConfig {
    pub general: GeneralSettings,
    // ...
}

pub struct GeneralSettings {
    pub pet_name: PetName,
}
```

`PetName` 只有两个值：

- `Sensen`
- `XiaoShiyi`

并提供：

```rust
pub fn display_name(self) -> &'static str
```

返回：

- `森森`
- `小十一`

## 6. 默认值和兼容性

当前兼容行为：

1. 新安装默认 `pet_name = XiaoShiyi`。
2. 旧配置没有 `general.pet_name` 时通过 `serde(default)` 自动补默认值。
3. 不会因为旧配置缺少该字段导致启动失败。
4. 在设置页切换名字后，会立即走现有 `Apply(AppConfig)` 保存链路。
5. 重开设置页和重启应用后会保留当前名字。

## 7. 主人名字统一来源

主人名字没有做成可编辑项，统一固定为：

```rust
OWNER_NAME
```

并通过：

```rust
AppConfig::owner_display_name()
```

读取。

## 8. 模板变量实现

### 8.1 统一渲染入口

在 `src/settings.rs` 中新增：

- `render_dialogue_template(template, pet_name, owner_name)`
- `AppConfig::render_dialogue(template)`
- `AppConfig::render_bubble_entry(entry)`

### 8.2 当前支持变量

- `{pet_name}`
- `{owner_name}`

### 8.3 当前渲染范围

会渲染以下内容：

- 气泡标签 `badge_text`
- 主文案 `title_text`
- 副文案 `subtitle_text`
- 按钮文案 `action_text`
- `assets/dialogues` 中读取到的启动/点击/悬停台词
- 健康提醒和饥饿提醒回退文案
- 设置入口回退文案

### 8.4 当前不会替换的产品名称

以下仍保持固定名称：

- 小狐桌宠
- 小狐设置
- 关于小狐
- 小狐管理员设置

## 9. 默认模板文案更新情况

`src/bubble_content.rs` 默认内置气泡已改为模板化：

- 健康提醒：`{owner_name}，活动一下头部再继续工作呀`
- 饥饿提醒主文案：`{pet_name}饿了`
- 饥饿提醒副文案：`肚子咕咕叫，{pet_name}想吃点东西了～`
- 设置入口：`{owner_name}，需要{pet_name}帮你调整点什么吗？`
- 悬停随机 1：`{owner_name}，今天也要一起加油呀`
- 悬停随机 2：`工作辛苦啦，{owner_name}要不要休息一下？`
- 悬停随机 3：`摸摸{pet_name}会开心一点吗？`
- 点击反馈：`嘿嘿，{pet_name}在这里`
- 启动问候：`{owner_name}，{pet_name}来陪你啦`

另外更新了：

- `assets/dialogues/startup.txt`
- `assets/dialogues/click.txt`
- `assets/dialogues/hover.txt`

## 10. 气泡内容管理当前状态

### 10.1 新增说明

`src/settings_window.rs` 的“气泡内容管理”顶部新增变量说明：

```text
可用变量：{pet_name} 表示当前小狐名字，{owner_name} 表示主人名字“十一”。
```

### 10.2 保存策略

当前仍然保存模板原文到：

```rust
AppConfig.bubble_content
```

不会把预览后的“森森”或“小十一”写回配置。

### 10.3 预览行为

预览动作现在携带一份当前 `AppConfig`，会：

1. 读取当前小狐名字。
2. 用当前名字和主人名字渲染模板。
3. 只把渲染结果送去气泡预览。
4. 不反写编辑框原文。

## 11. 气泡文字居中实现

### 11.1 主文案和副文案

`src/speech_bubble.rs` 中把原来的普通 `ui.label()` 纵向堆叠改成：

1. 先计算 `content_rect`。
2. 用 `LayoutJob` 设置 `halign = Center`。
3. 生成标题和副标题各自的 `galley`。
4. 把标题和副标题作为一个文本组整体垂直居中绘制。

### 11.2 多行居中

多行不是靠默认 `Label` 左对齐换行，而是：

- 限制 `max_width = content_rect.width()`
- `LayoutJob.halign = Center`
- 绘制时按每个 `galley` 的宽高反算中心点

### 11.3 标签居中

顶部标签现在单独占一个中心矩形区域，使用同样的居中排版方法绘制。

### 11.4 关闭按钮和底部按钮

本轮没有改按钮/关闭按钮的外形和位置算法，只保留原有按钮控件居中渲染方式。  
从代码结构看没有引入偏移，但这一项仍建议做真实 GUI 目测确认。

## 12. 运行时接线位置

主要代码入口：

- `src/app.rs`
  - `say()`
  - `show_configured_bubble()`
  - `apply_settings_action()`
- `src/settings_window.rs`
  - 通用设置页“小狐名字”
  - 关于页版本号显示与管理员入口
  - 气泡内容管理变量说明与预览动作
- `src/speech_bubble.rs`
  - 气泡内部文本居中绘制

## 13. 校验结果

本轮已执行：

- `cargo fmt`
- `cargo check`
- `cargo test`
- `powershell -ExecutionPolicy Bypass -File scripts\package-dist.ps1`

结果：

- 全部通过

## 14. 打包结果

当前发布产物：

```text
dist\xiaohu-pet.exe
大小：6,039,040 bytes
时间：2026-06-21 16:27:45
```

已做轻量烟测，启动日志包含：

- `assets: using ...dist\assets`
- `animation: using 2x frame assets ...`
- `transparency: enabled alpha clear with native color-key fallback ...`

## 15. 当前仍需手动验证的项目

这些项目本轮没有做真实 GUI 人工点验，接手后建议优先手测：

1. 普通设置页“通用设置”里“小狐名字”控件显示是否符合预期。
2. 切换“森森”后，新出现的气泡是否立即变成“森森”。
3. 切回“小十一”后，新出现的气泡是否立即变回“小十一”。
4. “关于小狐”中的 `版本号：0.10.01` 连续右击 10 次是否仍能打开管理员设置。
5. 顶部标签文字是否视觉居中。
6. 多行主文案是否每一行都居中。
7. 主文案 + 副文案组合是否整体垂直居中。
8. 按钮文字和关闭按钮里的 `×` 是否仍然视觉居中。
9. 小狐拖动是否正常。
10. 右下角缩放是否正常。
11. 右击小狐打开设置是否正常。
12. 透明背景是否正常。
13. 气泡尾巴和爪印装饰是否没有因为文本重排而显得错位。

## 16. 接手注意事项

1. 用户明确要求“不要修改主窗口透明、拖动、缩放、右键设置、启动位置和气泡外形逻辑”，继续改时不要越界。
2. 如果继续改气泡布局，优先只在 `src/speech_bubble.rs` 的文本排版层处理，不要回头改 `src/bubble_ui.rs` 的轮廓算法。
3. 如果要继续打包，`scripts/package-dist.ps1` 会删除并重建 `dist/`，仍然属于确认后再执行的危险操作。
4. 用户提到的 `docs/codex/subtask-rules/version-name-and-bubble-text-update.md` 在当前工作区中不存在；本轮是按用户提供的追加任务文本直接落地实现的。
5. 当前目录下的 `.git` 状态异常，命令行 `git status` / `git rev-parse` 返回“not a git repository”；后续如果要做 git 相关动作，先重新确认真实仓库根目录。

## 17. 建议的下一步顺序

1. 先读本文件。
2. 再读 `src/settings.rs`，确认版本/名字/模板入口。
3. 再读 `src/settings_window.rs`，确认通用设置和预览行为。
4. 再读 `src/app.rs` 的 `show_configured_bubble()`。
5. 最后读 `src/speech_bubble.rs` 的居中绘制实现并跑 GUI 手测。
