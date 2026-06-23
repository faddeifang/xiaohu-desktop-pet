# 小狐桌宠：节日提醒分支交接

更新时间：2026-06-24
分支：`feature/festival-reminder`

## 实现范围

- 管理员设置新增独立“节日提醒”页。
- 内置生日提醒，默认每年 10 月 1 日 09:00。
- 支持启用、名称、日期、时间、主文案、副文案、操作按钮文字编辑。
- 支持当日再次提醒，默认首次显示 120 分钟后再提醒一次。
- 主提醒按年度去重；同日补充提醒最多一次。
- 当天晚于设定时间启动会补发，第二天不补发。
- 2 月 29 日只在闰年触发。
- 预览不写入正式触发记录。
- 节日气泡强制使用暖色卡片结构，使用独立暖金/浅橙粉外观，不受全局简洁气泡选择影响。
- 节日气泡不会按普通气泡超时关闭。
- 节日优先级高于普通与设置气泡，低于健康和饥饿提醒；高优先级提醒存在时保持待显示状态。

## 配置兼容

`AppConfig` 新增 `festival_reminders`，使用 `#[serde(default)]` 兼容旧配置。缺失生日提醒时，清洗阶段自动补齐默认生日提醒。

## 运行记录

每条提醒记录：

- `last_triggered_year`
- 首次触发月、日和分钟
- 当日再次提醒是否已经发送

预览不会修改记录。

## 验证

合并前执行：

```powershell
cargo fmt --check
cargo check
cargo test
```

视觉验收仍需在 Windows 实际运行：

```powershell
$env:XIAOHU_PET_OPEN_SETTINGS="1"
cargo run
```

气泡预览：

```powershell
$env:XIAOHU_PET_PREVIEW_BUBBLE="festival"
cargo run
```
