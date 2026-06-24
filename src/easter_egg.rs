//! Easter egg definitions and constants.
//!
//! This module defines the static metadata for all interactive easter eggs in
//! the desktop pet. Each definition includes a stable identifier, a human
//! friendly name, the dialogue that appears when the egg is first found, a
//! short hint shown in the collection page before discovery, and embedded
//! icon assets for both the coloured (discovered) and grey (undiscovered)
//! variants.

/// A static definition for a single easter egg.
#[derive(Clone, Debug)]
pub struct EasterEggDefinition {
    /// Stable identifier used in save files and code. Do not change.
    pub id: &'static str,
    /// Localised display name shown in the collection UI once discovered.
    pub name: &'static str,
    /// Dialogue text displayed in the speech bubble when the egg is triggered.
    pub dialogue: &'static str,
    /// Hint text displayed in the collection UI before discovery.
    pub hint: &'static str,
    /// Embedded PNG bytes for the coloured icon used after discovery.
    pub color_icon: &'static [u8],
    /// Embedded PNG bytes for the grey icon used before discovery.
    pub grey_icon: &'static [u8],
}

/// All easter egg definitions used by the application. The order of items in
/// this array corresponds to the order in which they appear on the
/// collection page. Do not reorder items without updating persisted
/// state accordingly.
pub const EASTER_EGG_DEFINITIONS: &[EasterEggDefinition] = &[
    EasterEggDefinition {
        id: "hover_ear",
        name: "灵耳捕风",
        dialogue: "耳朵听得很清楚哦",
        hint: "小十一的耳朵似乎很灵敏",
        color_icon: include_bytes!("../assets/eggs/hover_ear_colored.png"),
        grey_icon: include_bytes!("../assets/eggs/hover_ear_grey.png"),
    },
    EasterEggDefinition {
        id: "hover_belly",
        name: "肚肚咕噜",
        dialogue: "小十一好像有一点饿了……",
        hint: "有时候，肚子也会说话",
        color_icon: include_bytes!("../assets/eggs/hover_belly_colored.png"),
        grey_icon: include_bytes!("../assets/eggs/hover_belly_grey.png"),
    },
    EasterEggDefinition {
        id: "long_drag",
        name: "漫长旅途",
        dialogue: "{owner_name}要带{pet_name}去哪里呀？",
        hint: "带小十一去远一点的地方看看",
        color_icon: include_bytes!("../assets/eggs/long_drag_colored.png"),
        grey_icon: include_bytes!("../assets/eggs/long_drag_grey.png"),
    },
    EasterEggDefinition {
        id: "hover_tail",
        name: "尾巴禁区",
        dialogue: "尾巴不可以随便碰哦！",
        hint: "有些地方不可以随便碰",
        color_icon: include_bytes!("../assets/eggs/hover_tail_colored.png"),
        grey_icon: include_bytes!("../assets/eggs/hover_tail_grey.png"),
    },
    EasterEggDefinition {
        id: "hover_paw",
        name: "握爪约定",
        dialogue: "要和{pet_name}握爪吗？",
        hint: "试着和小十一打个招呼",
        color_icon: include_bytes!("../assets/eggs/hover_paw_colored.png"),
        grey_icon: include_bytes!("../assets/eggs/hover_paw_grey.png"),
    },
    EasterEggDefinition {
        id: "head_pat",
        name: "摸头过量",
        dialogue: "再摸下去，耳朵都要乱掉啦……",
        hint: "喜欢也不能一直摸哦",
        color_icon: include_bytes!("../assets/eggs/head_pat_colored.png"),
        grey_icon: include_bytes!("../assets/eggs/head_pat_grey.png"),
    },
    EasterEggDefinition {
        id: "fast_drag",
        name: "旋风小狐",
        dialogue: "慢一点！{pet_name}要晕啦！",
        hint: "小十一不喜欢太快的旅行",
        color_icon: include_bytes!("../assets/eggs/fast_drag_colored.png"),
        grey_icon: include_bytes!("../assets/eggs/fast_drag_grey.png"),
    },
    EasterEggDefinition {
        id: "double_click",
        name: "听见呼唤",
        dialogue: "{owner_name}是在叫{pet_name}吗？",
        hint: "试着认真叫叫小十一",
        color_icon: include_bytes!("../assets/eggs/double_click_colored.png"),
        grey_icon: include_bytes!("../assets/eggs/double_click_grey.png"),
    },
    EasterEggDefinition {
        id: "mouse_circle",
        name: "晕乎圈圈",
        dialogue: "{owner_name}转得{pet_name}头晕啦……",
        hint: "绕来绕去会发生什么呢",
        color_icon: include_bytes!("../assets/eggs/mouse_circle_colored.png"),
        grey_icon: include_bytes!("../assets/eggs/mouse_circle_grey.png"),
    },
    EasterEggDefinition {
        id: "mouse_wave",
        name: "逗狐高手",
        dialogue: "{owner_name}是在逗{pet_name}玩吗？",
        hint: "{pet_name}会注意到眼前的动静",
        color_icon: include_bytes!("../assets/eggs/mouse_wave_colored.png"),
        grey_icon: include_bytes!("../assets/eggs/mouse_wave_grey.png"),
    },
    EasterEggDefinition {
        id: "late_night",
        name: "夜半相伴",
        dialogue: "{owner_name}，还没有睡吗？{pet_name}陪你一会儿",
        hint: "夜深以后，小十一还醒着吗",
        color_icon: include_bytes!("../assets/eggs/late_night_colored.png"),
        grey_icon: include_bytes!("../assets/eggs/late_night_grey.png"),
    },
];

/// Identifier for the final reward unlocked after all eggs have been discovered.
pub const FINAL_EGG_ID: &str = "all_easter_eggs";
/// Name shown for the final reward once unlocked.
pub const FINAL_EGG_NAME: &str = "最懂{pet_name}的人";
/// Dialogue presented when the final reward is triggered.
pub const FINAL_EGG_DIALOGUE: &str =
    "原来{owner_name}一直都在认真了解{pet_name}呀。以后也请继续陪着{pet_name}吧！";
/// Hint text for the final reward shown before unlocking.
pub const FINAL_EGG_HINT: &str = "集齐所有彩蛋后解锁终极奖励！";
/// Embedded icon for the final reward when unlocked.
pub const FINAL_EGG_COLOR_ICON: &[u8] =
    include_bytes!("../assets/eggs/all_easter_eggs_colored.png");
/// Embedded icon for the final reward before unlocking.
pub const FINAL_EGG_GREY_ICON: &[u8] =
    include_bytes!("../assets/eggs/all_easter_eggs_grey.png");