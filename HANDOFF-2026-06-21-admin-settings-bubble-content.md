# Xiaohu Pet 交接文档：管理员设置页 / 关于页 / 气泡内容管理

更新时间：2026-06-21  
项目目录：`C:\Users\fangj\OneDrive\桌面\xiaohu pet`

## 1. 本次交接结论

本轮工作已基于当前回滚后的稳定版本完成以下内容：

1. 新增隐藏的管理员设置页。
2. 调整普通设置页“关于小狐”内容。
3. 新增管理员设置页中的“气泡内容管理”。
4. 将健康提醒、饥饿提醒、悬停随机、设置入口、点击反馈、启动问候接入到气泡内容配置。
5. 已重新打包 `dist/`。

本轮没有把之前高风险的主窗口透明、渲染后端、窗口区域裁剪、Native Overlay 方案带回当前分支。

## 2. 本次明确没有动的内容

以下基础逻辑没有改：

- 主窗口透明逻辑
- 小狐拖动逻辑
- 右下角缩放逻辑
- 右键打开设置逻辑
- 启动位置逻辑
- 气泡位置算法主体
- 气泡外形绘制逻辑主体

说明：

- `src/bubble_ui.rs` 只加了一个 `show_paw_decoration` 开关，用于控制是否绘制爪印装饰。
- 没有改气泡轮廓、尾巴、窗口透明方案。

## 3. 本次修改的文件

- `src/main.rs`
- `src/settings.rs`
- `src/settings_window.rs`
- `src/speech_bubble.rs`
- `src/bubble_ui.rs`
- `src/app.rs`
- `src/bubble_content.rs`（新增）

## 4. 新增的核心数据结构

### 4.1 设置页运行时状态

- `SettingsMode`
  - `Normal`
  - `Admin`
- `NormalSettingsTab`
  - `General`
  - `Appearance`
  - `Interaction`
  - `About`
- `AdminSettingsTab`
  - `Reminders`
  - `Shortcuts`
  - `BubbleContent`
- `AdminUnlockState`

### 4.2 气泡配置结构

新增文件：`src/bubble_content.rs`

主要结构：

- `BubbleContentConfig`
- `BubbleEntryConfig`
- `BubbleRuntimeState`
- `BubbleType`
- `BubbleTriggerMode`
- `BubbleActionBehavior`
- `BubbleSizePreset`
- `AnimationHint`

## 5. 普通设置页当前状态

普通设置页左侧导航现在只保留：

- 通用设置
- 外观与动画
- 互动设置
- 关于小狐

从普通设置页移除：

- 提醒设置
- 快捷键

注意：

- 这里只是移出普通导航，不是删除功能。
- 提醒设置和快捷键已经迁移到管理员设置页。

## 6. 管理员设置页当前状态

### 6.1 触发方式

打开路径：

1. 进入普通设置页
2. 切到“关于小狐”
3. 在版本号 `v0.1.0` 区域连续右击 10 次

### 6.2 右击 10 次逻辑

实现位置：`src/settings_window.rs`

规则：

- 右击一次，计数 `+1`
- 两次有效右击间隔超过 5 秒则清零
- 左键不参与
- 达到 10 次后切到管理员设置页
- 触发后计数清零

### 6.3 管理员设置页导航

管理员设置页左侧包含：

- 提醒设置
- 快捷键
- 气泡内容管理
- 返回普通设置

返回普通设置后：

- 模式切回 `Normal`
- 当前普通页默认回到 `About`

## 7. “关于小狐”页当前状态

### 7.1 已删除内容

- 技术栈
- 反馈建议

### 7.2 当前保留内容

- 小狐桌宠
- 版本号 `v0.1.0`
- 检查更新
- 制作者：FaddeiFang
- GitHub 链接 `https://github.com/faddeifang`
- 重置设置
- 退出应用

### 7.3 制作者链接展示方式

当前实现：

- “制作者：FaddeiFang”作为标题
- `https://github.com/faddeifang` 作为说明文本显示
- 右侧提供真实可用的“打开主页”按钮

说明：

- 链接不是假链接
- 点击按钮会走系统浏览器打开地址

## 8. 气泡内容管理当前状态

### 8.1 当前已支持的编辑字段

- 启用状态
- 唯一 ID（只读）
- 管理名称
- 气泡类型
- 触发方式
- 标签文案
- 主文案
- 副文案
- 按钮文案
- 加入随机池
- 冷却时间
- 权重
- 每日次数限制
- 显示关闭按钮
- 显示顶部标签
- 显示底部按钮
- 显示爪印装饰
- 气泡尺寸
- 按钮行为

### 8.2 当前已支持的操作

- 查看气泡列表
- 搜索
- 触发方式筛选
- 选择气泡
- 新增自定义气泡
- 编辑字段
- 预览气泡
- 保存
- 恢复默认
- 删除非内置气泡

### 8.3 当前保存策略

不是独立文件，直接并入：

```rust
AppConfig.bubble_content
```

依赖现有配置存储链路读写。

### 8.4 默认内置气泡

当前默认内置包含：

- 健康提醒
- 饥饿提醒
- 设置入口
- 悬停随机 1
- 悬停随机 2
- 悬停随机 3
- 点击反馈
- 启动问候

## 9. 已接入的实际触发逻辑

实现位置主要在：

- `src/app.rs`
- `src/speech_bubble.rs`
- `src/bubble_content.rs`

### 9.1 已接入触发方式

- `HealthReminder`
- `HungerReminder`
- `SettingsEntry`
- `HoverRandom`
- `ClickFeedback`
- `StartupGreeting`
- `ManualOnly`（仅手动预览/自定义用）

### 9.2 当前行为说明

#### 健康提醒

- 优先读取 `bubble_content` 中 `trigger_mode == HealthReminder` 的启用项
- 若没有可用项，回退到旧的 `health_reminder.message`
- 按钮行为支持触发健康动作
- 若配置 `reset_timer_on_action = true`，点击按钮时会重置健康提醒计时

#### 饥饿提醒

- 优先读取 `bubble_content` 中 `trigger_mode == HungerReminder` 的启用项
- 若没有可用项，回退到旧的 `hunger_reminder.message`
- 按钮行为支持喂食动作
- 若配置 `reset_timer_on_action = true`，点击按钮时会重置饥饿提醒计时

#### 悬停随机

- 从 `trigger_mode == HoverRandom`
- 且 `enabled == true`
- 且 `random_pool_enabled == true`
- 且不在冷却中的项里选取

若没有可用项：

- 回退到旧的本地 hover 台词逻辑

#### 设置入口

- 优先读取 `trigger_mode == SettingsEntry`
- 按钮行为支持打开设置

若没有可用项：

- 回退到旧的默认设置入口文案

#### 点击反馈

- 点击小狐后优先读取 `trigger_mode == ClickFeedback`
- 若没有可用项则回退到旧的点击反馈台词

#### 启动问候

- 启动时优先读取 `trigger_mode == StartupGreeting`
- 若没有可用项则回退到旧的启动问候台词

## 10. 配置兼容与持久化

### 10.1 兼容性

- `AppConfig` 新增 `bubble_content`
- 所有新增结构都带 `serde(default)`
- 旧配置缺少字段时会自动补默认值
- `AppConfig::sanitized()` 会对 `bubble_content` 做清洗

### 10.2 持久化行为

- 设置修改后仍走现有配置保存链路
- 重启后可保留
- 气泡运行时冷却状态不写入配置
- 冷却和每日次数计数只存在于运行时 `BubbleRuntimeState`

## 11. 编译与打包状态

### 11.1 校验结果

已执行：

- `cargo fmt`
- `cargo check`

结果：

- 均通过

### 11.2 重新打包

已执行：

```powershell
powershell -ExecutionPolicy Bypass -File scripts\package-dist.ps1
```

结果：

- `dist/` 已删除并重建
- 发布包校验通过

当前发布产物：

```text
dist\xiaohu-pet.exe
大小：6,027,776 bytes
时间：2026-06-21 15:47:45
```

## 12. 当前仍需手动验证的项目

以下项未在本轮通过真实 GUI 完整点击验证，接手后应手测：

1. 小狐正常显示
2. 小狐拖动正常
3. 右下角缩放正常
4. 右击小狐仍能打开设置
5. 普通设置页只有 4 个导航项
6. 关于页版本号右击 10 次能打开管理员设置
7. 管理员页“返回普通设置”可用
8. 健康提醒配置改文案后立即触发是否生效
9. 饥饿提醒配置改文案后立即触发是否生效
10. 悬停随机是否按随机池和权重工作
11. 设置入口气泡按钮是否能打开设置
12. 点击反馈气泡是否生效
13. 启动问候气泡是否生效
14. 自定义气泡新增、删除、恢复默认、预览
15. 气泡显示是否完整
16. 透明背景是否正常

## 13. 如果下一个人继续改，注意事项

1. 不要把提醒设置和快捷键放回普通设置导航。
2. 不要把管理员设置入口做成明文可见按钮。
3. 不要把“制作者链接”做成看似可点但无实际行为的假链接。
4. 不要改主窗口透明、拖动、缩放、右键设置这几条基础链路，除非用户明确要求且重新评估风险。
5. 不要把之前回滚掉的 `wgpu` / `NativePetOverlay` / 主窗口区域裁剪方案重新带回。
6. 如果继续改气泡管理，优先保持当前 `AppConfig.bubble_content` 兼容，不要再拆出第二套冲突配置。

## 14. 建议的接手顺序

1. 先读本文件。
2. 再读 `src/settings_window.rs`。
3. 再读 `src/bubble_content.rs`。
4. 再看 `src/app.rs` 中 `show_configured_bubble()` 和 `apply_settings_action()`。
5. 最后再跑程序做 GUI 手测。
