//! Easter egg definitions and icon resources.

#[derive(Clone, Debug)]
pub struct EasterEggDefinition {
    pub id: &'static str,
    pub name: &'static str,
    pub dialogue: &'static str,
    pub hint: &'static str,
    pub color_icon: &'static [u8],
    pub grey_icon: &'static [u8],
}

pub const EASTER_EGG_DEFINITIONS: &[EasterEggDefinition] = &[
    EasterEggDefinition {
        id: "hover_ear",
        name: "灵耳捕风",
        dialogue: "耳朵听得很清楚哦",
        hint: "{pet_name}的耳朵似乎很灵敏",
        color_icon: include_bytes!("../assets/eggs/hover_ear_colored.png"),
        grey_icon: include_bytes!("../assets/eggs/hover_ear_grey.png"),
    },
    EasterEggDefinition {
        id: "hover_belly",
        name: "肚肚咕噜",
        dialogue: "{pet_name}好像有一点饿了……",
        hint: "有时候，肚子也会说话",
        color_icon: include_bytes!("../assets/eggs/hover_belly_colored.png"),
        grey_icon: include_bytes!("../assets/eggs/hover_belly_grey.png"),
    },
    EasterEggDefinition {
        id: "long_drag",
        name: "漫长旅途",
        dialogue: "{owner_name}要带{pet_name}去哪里呀？",
        hint: "带{pet_name}去远一点的地方看看",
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
        hint: "试着和{pet_name}打个招呼",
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
        hint: "{pet_name}不喜欢太快的旅行",
        color_icon: include_bytes!("../assets/eggs/fast_drag_colored.png"),
        grey_icon: include_bytes!("../assets/eggs/fast_drag_grey.png"),
    },
    EasterEggDefinition {
        id: "double_click",
        name: "听见呼唤",
        dialogue: "{owner_name}是在叫{pet_name}吗？",
        hint: "试着认真叫叫{pet_name}",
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
        hint: "夜深以后，{pet_name}还醒着吗",
        color_icon: include_bytes!("../assets/eggs/late_night_colored.png"),
        grey_icon: include_bytes!("../assets/eggs/late_night_grey.png"),
    },
];

pub const FINAL_EGG_ID: &str = "all_easter_eggs";
pub const FINAL_EGG_NAME: &str = "最懂{pet_name}的人";
pub const FINAL_EGG_DIALOGUE: &str =
    "原来{owner_name}一直都在认真了解{pet_name}呀。以后也请继续陪着{pet_name}吧！";
pub const FINAL_EGG_HINT: &str = "集齐所有彩蛋后解锁终极奖励！";
pub const FINAL_EGG_COLOR_ICON: &[u8] =
    include_bytes!("../assets/eggs/all_easter_eggs_colored.png");
pub const FINAL_EGG_GREY_ICON: &[u8] =
    include_bytes!("../assets/eggs/all_easter_eggs_grey.png");
