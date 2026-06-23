# Xiaohu Pet 交接文档：简洁气泡显示完整性、正文对齐与最终发布包

更新时间：2026-06-22  
项目目录：`C:\Users\fangj\OneDrive\桌面\xiaohu pet`

## 1. 文档优先级

本文件记录 2026-06-22 简洁气泡专项修复、实际 Windows 验收和重新打包后的最终状态。

涉及以下内容时，以本文件为准：

- 简洁气泡显示不全
- 正文前缀被裁切
- 多行正文对齐
- 简洁气泡尾巴、描边和阴影安全边距
- 当前源码哈希
- 当前 `dist/xiaohu-pet.exe` 信息

外部协作和后续合并边界仍应同时遵守：

```text
HANDOFF-2026-06-21-bubble-frontend-collaboration.md
```

## 2. 本轮最终结论

本轮处理了简洁气泡的通用显示问题，不是针对某一句文案打补丁。

最终行为：

1. 简洁气泡短文本、两行文本、长文本、模板文本和主副文案均可完整显示。
2. 文本块整体位于气泡主体中央。
3. 同一文本块内部按左边缘对齐：
   - 第二行第一个字与第一行第一个字对齐。
   - 后续各行依次保持相同左边缘。
4. 单行文本仍保持文本块整体居中。
5. 正文中心只基于圆角矩形主体计算，尾巴不参与正文居中。
6. 关闭按钮显示或隐藏不会改变正文的水平中心。
7. 关闭按钮在简洁气泡本层最后绘制。
8. 尾巴、描边和向下阴影均包含在分配矩形内。
9. 气泡外部继续保持透明。
10. 主体和尾巴继续使用一体化闭合轮廓，没有恢复独立三角尾巴。

## 3. 使用的外部交付

本轮检查了：

```text
C:\Users\fangj\Downloads\xiaohu-simple-bubble-optimization-20260622-0048.zip
C:\Users\fangj\Downloads\simple-bubble-optimization-incremental.patch
C:\Users\fangj\Downloads\README-DELIVERY.md
```

压缩包 SHA-256：

```text
20A5E9386389B637C5948E0709CEAFFC4049C7388BC2F31C45F8EBE4A88161D2
```

核验结果：

- 与用户提供的 SHA-256 一致。
- 当前项目已经合并上一版 `xiaohu-bubble-ui-delivery-20260621-205422`。
- 因此选择增量补丁，而不是完整补丁。
- 增量补丁不能整体干净应用。
- 冲突位于 `src/speech_bubble.rs` 测试区域附近。
- 冲突原因是当前文件已经经过本机 rustfmt，并保留了上一轮 Clippy 零警告初始化修复。
- 最终采用逐模块手工移植，没有覆盖整个文件。

## 4. 实际根因

### 4.1 不是图层问题

简洁气泡已经使用：

```rust
.order(egui::Order::Foreground)
```

实际运行确认小狐没有把气泡正文盖住，因此问题不属于主绘制层级错误。

### 4.2 通用文本前缀裁切

外部交付补丁加入安全边距后，实际 Windows 运行仍发现：

- 启动问候缺少前半段。
- 健康提醒缺少前半段。
- 悬停文本也出现同类问题。

最终定位到统一文本绘制 helper。

旧实现同时做了：

```rust
LayoutJob.halign = Center
```

并在计算绘制位置时再次减去半个 `galley` 宽度。

egui 的居中 `galley.rect` 横向原点本身已经位于文本中心附近，再减半宽会让整个文本块向左偏移，随后被 `clip_rect` 裁掉前缀。

修复后，绘制位置使用 `galley.rect` 的真实中心：

```rust
rect.center() - galley_rect.center()
```

不再假设 galley 原点始终位于左上角。

### 4.3 动态高度低估

旧简洁气泡主要根据字符数估算换行和高度，可能低估：

- 中文字体真实宽度
- 实际行高
- 显式 `\n`
- 主文案和副文案组合高度

当前实现：

- 按显式换行逐段估算。
- 字符宽度估算增加安全系数。
- 使用更保守的行高和主体最小高度。
- 实际绘制时读取真实 galley 高度。
- 超过正文区域时有限度缩小标题、副标题和间距。

### 4.4 分配矩形和实际绘制范围

旧版尾巴、描边和阴影接近分配矩形边缘。

现在区分：

```text
outer_rect   完整分配矩形
visual_rect  实际气泡轮廓范围
body_rect    不含尾巴的主体
content_rect 正文布局区域
```

外部安全边距：

```text
左 / 右：3 px
顶部：3 px
底部：6 px
```

用于容纳：

- 1.2 px 描边
- 最多 4 px 向下阴影
- 完整尾尖

## 5. 正文最终对齐规则

用户最后明确要求：

```text
第二行第一个字要与第一行第一个字左对齐，依次类推
```

当前实现采用：

```rust
job.halign = egui::Align::LEFT;
```

但绘制时仍将整个 galley 文本块放在内容区域中央。

因此最终效果是：

- 文本块整体居中。
- 块内各行左对齐。
- 多行共享同一个起始 X 坐标。
- 单行自然居中。

该规则用于暖色卡片和简洁气泡的主文案、副文案。

## 6. 修改文件

仅修改：

```text
src/bubble_ui.rs
src/speech_bubble.rs
```

没有修改：

```text
src/app.rs
src/bubble_content.rs
src/settings.rs
src/settings_window.rs
Cargo.toml
Cargo.lock
assets/
```

没有改动：

- 气泡配置结构
- 模板变量规则
- 触发方式
- 优先级
- 冷却、权重和随机池
- 提醒计时
- 主窗口透明逻辑
- native color-key fallback
- 小狐拖动和缩放
- 右击打开设置
- 设置页和管理员入口
- 启动位置

## 7. 关键实现位置

### `src/bubble_ui.rs`

- `SIMPLE_PAINT_GUARD_X`
- `SIMPLE_PAINT_GUARD_TOP`
- `SIMPLE_PAINT_GUARD_BOTTOM`
- `simple_bubble_visual_rect(...)`
- `simple_bubble_body_rect(...)`
- `paint_simple_bubble_chrome(...)`

### `src/speech_bubble.rs`

- `simple_ui(...)`
- `simple_bubble_size(...)`
- `estimated_max_line_width(...)`
- `estimated_wrapped_line_count(...)`
- `centered_text_galley(...)`
- `paint_fitted_centered_text_group(...)`
- `paint_centered_text_group_impl(...)`
- `centered_galley_pos(...)`
- `simple_bubble_rects(...)`

简洁气泡绘制顺序：

```text
1. 分配 outer_rect
2. 绘制气泡主体、尾巴、描边和阴影
3. 计算正文区域和主体安全裁切区域
4. 绘制正文
5. 注册设置入口正文点击
6. 最后绘制关闭按钮
```

## 8. 自动验证

最终执行结果：

```text
cargo fmt --check                    通过
cargo check                          通过
cargo test                           通过
cargo clippy --all-targets -- -D warnings
                                     通过
```

测试结果：

```text
37 passed
0 failed
0 ignored
```

新增或相关测试包括：

- 简洁气泡主体排除尾巴空间
- 尾巴和阴影位于外部分配区
- 关闭按钮不改变正文中心
- 显式换行数量估算
- 动态预留尺寸与实际绘制尺寸一致
- galley 定位考虑其真实坐标原点

## 9. 实际 Windows 运行验证

使用隔离配置目录切换到简洁气泡，没有修改用户现有配置。

实际检查文案：

```text
小十一饿了
十一，今天也要一起加油呀
十一，活动一下头部再继续工作呀
十一，小十一来陪你啦
肚子咕咕叫，小十一想吃点东西了～
```

已确认：

- 短文本完整。
- 两行文本完整。
- 长文本完整。
- 主副文案完整。
- 模板变量渲染后的文本完整。
- 多行左边缘一致。
- 文本块整体居中。
- 关闭按钮完整可见。
- 尾巴完整可见并靠近小狐右耳。
- 主体描边没有缺口。
- 阴影没有被窗口边缘截断。
- 气泡没有被小狐遮挡。
- 气泡外部透明。

### 截图限制

验证目录：

```text
runtime-check/simple-bubble-optimization-20260622/
```

普通 `CopyFromScreen` 全桌面截图无法捕获 Windows 透明分层窗口，因此目录中的：

```text
simple-short-after.png
simple-medium-after.png
simple-long-after.png
simple-template-after.png
simple-desktop-transparent-after.png
```

没有包含小狐透明窗口，不能作为最终视觉证据。

实际视觉判断使用 Windows 图形窗口捕获完成。`PrintWindow` 对透明窗口也可能只截取局部，因此后续不要只凭某一种截图方式判断。

## 10. 合并前备份

备份目录：

```text
merge-backups/20260622-0048-simple-bubble-before-merge/
```

其中包含修改前的：

```text
src/bubble_ui.rs
src/speech_bubble.rs
```

## 11. 当前源码哈希

```text
src/bubble_ui.rs
05C154F1D9440E1D68EBBB12313453C17A4E0251479839378DD49EBCDF57B883

src/speech_bubble.rs
4616A495831237038AB409A25DF0524097AEC461EF1B8F9E4937F5974025C1A6

src/bubble_content.rs
CBB331E4B63515CC8945D69FCF8666355947D347C2F5C43CD6D34B64C2D17B0B

src/app.rs
A5D440CCF86C0A7E0E50B59DE66E6A7141CE28F4A5E9F616CB776E86A6C01F5B

src/settings.rs
BA72392C7764D7E5EBFECB51526B64B7487C25309A0F9766F3074F9E248DD5AF

src/settings_window.rs
878DAFE0D8512248A615597938934D0F1AA53413EA6614C955B4404B1DEA7C0B

Cargo.toml
B0B1C03D5DFFE519867CBE6F221F2C4AF9F4B4065377645D084BD75751BF4845

Cargo.lock
D383FA40EF445AAEBA4979EF293149CA1667F74F4C90CA162582BB665EF8884D
```

## 12. 当前发布包

发布文件：

```text
C:\Users\fangj\OneDrive\桌面\xiaohu pet\dist\xiaohu-pet.exe
```

文件信息：

```text
大小：6,060,544 字节
时间：2026-06-22 01:56:20
SHA-256：7DD96F9910217E0A589174857089D046CB9569AFEA70671BE5056D24BB7654B0
```

资源一致性：

```text
assets：108
dist/assets：108
缺失：0
```

发布版短时烟测通过：

```text
assets: using ...\dist\assets
animation: using 2x frame assets from ...\dist\assets\frames_2x
transparency: enabled alpha clear with native color-key fallback ...
```

发布版运行 5 秒保持存活，没有 panic。

## 13. 后续维护规则

1. 简洁气泡问题优先检查统一文本 helper，不要为单条文案增加偏移。
2. 不要把多行正文改回逐行居中；当前要求是块内左对齐。
3. 不要恢复“关闭按钮出现时扩大正文左右留白”的旧逻辑。
4. 不要将正文裁切重新限制为过小的 `content_rect`。
5. 不要移除 `outer_rect` 的绘制安全边距。
6. 不要让尾巴参与正文中心计算。
7. 不要将一体化尾巴改成独立三角形。
8. 如调整 `LayoutJob.halign`，必须同步检查 `galley.rect` 的坐标原点。
9. 气泡视觉修改后必须实际运行，至少覆盖短、中、长和主副文案。
10. 不要只依赖普通全屏截图判断透明窗口。
11. 打包前必须重新执行格式、编译、测试和 Clippy。
12. `scripts/package-dist.ps1` 会删除并重建 `dist/`，执行前必须取得明确确认。

## 14. 当前未验证项

本轮重点验证了气泡显示完整性、对齐、透明和发布版启动。

没有重新完成长时间人工压力测试，例如：

- 连续长时间随机触发全部气泡
- 多显示器边缘的所有分辨率组合
- 100% / 125% / 150% DPI 的逐项截图对比
- 所有自由缩放比例下的逐像素检查

相关基础代码未在本轮越界修改，自动测试和短时运行均通过。后续若面向更多设备发布，建议补充以上矩阵验证。
