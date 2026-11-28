use eframe::egui::Color32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum BackgroundId {
    CubeCityDay = 0,
    CubeCityDusk = 1,
    Battlefield = 2,
    SnowStorm = 3,
    DarkVoid = 4,
    BonfireFinale = 5,
}

impl BackgroundId {
    pub const ALL: [Self; 6] = [
        Self::CubeCityDay,
        Self::CubeCityDusk,
        Self::Battlefield,
        Self::SnowStorm,
        Self::DarkVoid,
        Self::BonfireFinale,
    ];

    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::CubeCityDay,
            1 => Self::CubeCityDusk,
            2 => Self::Battlefield,
            3 => Self::SnowStorm,
            4 => Self::DarkVoid,
            5 => Self::BonfireFinale,
            _ => Self::CubeCityDay,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::CubeCityDay => "Город кубов (День)",
            Self::CubeCityDusk => "Сумерки вторжения",
            Self::Battlefield => "Поле войны",
            Self::SnowStorm => "Вьюга Деда Мороза",
            Self::DarkVoid => "Тёмный разлом Изума",
            Self::BonfireFinale => "Костёр финала",
        }
    }

    pub fn accent_color(self) -> Color32 {
        match self {
            Self::CubeCityDay => Color32::from_rgb(56, 189, 248),
            Self::CubeCityDusk => Color32::from_rgb(249, 115, 22),
            Self::Battlefield => Color32::from_rgb(239, 68, 68),
            Self::SnowStorm => Color32::from_rgb(147, 197, 253),
            Self::DarkVoid => Color32::from_rgb(34, 197, 94),
            Self::BonfireFinale => Color32::from_rgb(251, 146, 60),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum WeatherFx {
    None = 0,
    Snowfall = 1,
    BattleSparks = 2,
    DarkGlitch = 3,
    FireEmbers = 4,
    ScreenShake = 5,
}

impl WeatherFx {
    pub const ALL: [Self; 6] = [
        Self::None,
        Self::Snowfall,
        Self::BattleSparks,
        Self::DarkGlitch,
        Self::FireEmbers,
        Self::ScreenShake,
    ];

    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::None,
            1 => Self::Snowfall,
            2 => Self::BattleSparks,
            3 => Self::DarkGlitch,
            4 => Self::FireEmbers,
            5 => Self::ScreenShake,
            _ => Self::None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::None => "Без эффекта",
            Self::Snowfall => "Снегопад",
            Self::BattleSparks => "Искры боя",
            Self::DarkGlitch => "Тёмные разряды",
            Self::FireEmbers => "Пламя и угли",
            Self::ScreenShake => "Тряска экрана",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CharacterId {
    Narrator = 0,
    NormalCube = 1,
    BuK = 2,
    CodeCracker = 3,
    Azum = 4,
    Astra = 5,
    Santa = 6,
    EvilCopy = 7,
    IzumDark = 8,
    IzumNormal = 9,
}

impl CharacterId {
    pub const ALL: [Self; 10] = [
        Self::Narrator,
        Self::NormalCube,
        Self::BuK,
        Self::CodeCracker,
        Self::Azum,
        Self::Astra,
        Self::Santa,
        Self::EvilCopy,
        Self::IzumDark,
        Self::IzumNormal,
    ];

    pub const SPRITES: [Self; 9] = [
        Self::NormalCube,
        Self::BuK,
        Self::CodeCracker,
        Self::Azum,
        Self::Astra,
        Self::Santa,
        Self::EvilCopy,
        Self::IzumDark,
        Self::IzumNormal,
    ];

    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::Narrator,
            1 => Self::NormalCube,
            2 => Self::BuK,
            3 => Self::CodeCracker,
            4 => Self::Azum,
            5 => Self::Astra,
            6 => Self::Santa,
            7 => Self::EvilCopy,
            8 => Self::IzumDark,
            9 => Self::IzumNormal,
            _ => Self::Narrator,
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Narrator => "Рассказчик",
            Self::NormalCube => "Обычный куб",
            Self::BuK => "буК",
            Self::CodeCracker => "CodeCracker",
            Self::Azum => "Азум",
            Self::Astra => "Астра",
            Self::Santa => "Дед Мороз (Санта)",
            Self::EvilCopy => "Злая белая копия",
            Self::IzumDark => "Изум (Тёмный)",
            Self::IzumNormal => "Изум",
        }
    }

    pub fn badge_color(self) -> Color32 {
        match self {
            Self::Narrator => Color32::from_rgb(100, 116, 139),
            Self::NormalCube => Color32::from_rgb(51, 65, 85),
            Self::BuK => Color32::from_rgb(14, 165, 233),
            Self::CodeCracker => Color32::from_rgb(99, 102, 241),
            Self::Azum => Color32::from_rgb(37, 99, 235),
            Self::Astra => Color32::from_rgb(236, 72, 153),
            Self::Santa => Color32::from_rgb(220, 38, 38),
            Self::EvilCopy => Color32::from_rgb(148, 163, 184),
            Self::IzumDark => Color32::from_rgb(22, 163, 74),
            Self::IzumNormal => Color32::from_rgb(16, 185, 129),
        }
    }

    pub fn role_title(self) -> &'static str {
        match self {
            Self::Narrator => "Хроника мира CB4",
            Self::NormalCube => "Житель цивилизации кубов",
            Self::BuK => "Добрый инвертированный куб",
            Self::CodeCracker => "Полу-инвертированный помощник буКа",
            Self::Azum => "Голубой кот, обладатель второй жизни",
            Self::Astra => "Розовая кошка, невеста Азума",
            Self::Santa => "Добрый маг Нового года и сражений",
            Self::EvilCopy => "Враг из белейшей материи",
            Self::IzumDark => "Возрождённый брат Азума",
            Self::IzumNormal => "Очистившийся брат Азума",
        }
    }

    pub fn lore_summary(self) -> &'static str {
        match self {
            Self::Narrator => {
                "Летопись мира Cubic Battle 4: цивилизация кубов без пола и прошлого, война с белыми копиями и финал."
            }
            Self::NormalCube => {
                "Чёрный куб с белыми квадратными глазами. Не знает, откуда появился. Вне боя может принимать облик человека."
            }
            Self::BuK => {
                "Инвертированный куб: белый корпус и чёрные глаза. Всё наоборот, но характер исключительно добрый."
            }
            Self::CodeCracker => {
                "Полу-инвертированный, полу-обычный куб. Верный помощник и технарь буКа."
            }
            Self::Azum => {
                "Голубой кот с белыми глазами. Убил брата Изума ради второй жизни — и в войне эта вторая жизнь его спасла."
            }
            Self::Astra => {
                "Розовая кошка и невеста Азума. Сражается рядом с ним до самого финала."
            }
            Self::Santa => {
                "Добрый маг в красном натянутом пальто, шапке и с посохом. Приходит в Новый год или в разгар боя: на войне завалил копии кучей снега."
            }
            Self::EvilCopy => {
                "Злая белая копия, которая белее оригинала. Если все копии погибнут, они перестанут появляться."
            }
            Self::IzumDark => {
                "Изум возродился сам: чёрный кот с зелёными глазами. В ярости атаковал всех подряд, пока его не остановили."
            }
            Self::IzumNormal => {
                "После гибели своей тёмной версии Изум вновь появился сам — уже нормальным. Вместе с героями сжёг копии в финале."
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CharacterForm {
    Normal = 0,
    Battle = 1,
    Human = 2,
    Hurt = 3,
    Magic = 4,
}

impl CharacterForm {
    pub const ALL: [Self; 5] = [
        Self::Normal,
        Self::Battle,
        Self::Human,
        Self::Hurt,
        Self::Magic,
    ];

    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::Normal,
            1 => Self::Battle,
            2 => Self::Human,
            3 => Self::Hurt,
            4 => Self::Magic,
            _ => Self::Normal,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Normal => "Обычный",
            Self::Battle => "В бою",
            Self::Human => "Человек (вне боя)",
            Self::Hurt => "Ранен",
            Self::Magic => "Магия",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SpriteSlot {
    Left = 0,
    Center = 1,
    Right = 2,
}

impl SpriteSlot {
    pub const ALL: [Self; 3] = [Self::Left, Self::Center, Self::Right];

    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::Left,
            1 => Self::Center,
            2 => Self::Right,
            _ => Self::Center,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Left => "Слева",
            Self::Center => "Центр",
            Self::Right => "Справа",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpritePlacement {
    pub character: CharacterId,
    pub slot: SpriteSlot,
    pub form: CharacterForm,
    pub highlighted: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ChoiceAccent {
    Default = 0,
    Heroic = 1,
    Mystery = 2,
    Danger = 3,
    Magic = 4,
}

impl ChoiceAccent {
    pub const ALL: [Self; 5] = [
        Self::Default,
        Self::Heroic,
        Self::Mystery,
        Self::Danger,
        Self::Magic,
    ];

    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::Default,
            1 => Self::Heroic,
            2 => Self::Mystery,
            3 => Self::Danger,
            4 => Self::Magic,
            _ => Self::Default,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Default => "Стандарт",
            Self::Heroic => "Героизм",
            Self::Mystery => "Тайна",
            Self::Danger => "Риск/Бой",
            Self::Magic => "Магия",
        }
    }

    pub fn color(self) -> Color32 {
        match self {
            Self::Default => Color32::from_rgb(37, 99, 235),
            Self::Heroic => Color32::from_rgb(16, 185, 129),
            Self::Mystery => Color32::from_rgb(139, 92, 246),
            Self::Danger => Color32::from_rgb(220, 38, 38),
            Self::Magic => Color32::from_rgb(245, 158, 11),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChoiceOption {
    pub label: String,
    pub target_node: String,
    pub set_flag: Option<String>,
    pub required_flag: Option<String>,
    pub accent: ChoiceAccent,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoryNode {
    pub id: String,
    pub chapter: u8,
    pub chapter_title: String,
    pub background: BackgroundId,
    pub fx: WeatherFx,
    pub sprites: Vec<SpritePlacement>,
    pub speaker: CharacterId,
    pub text: String,
    pub choices: Vec<ChoiceOption>,
    pub next_node: Option<String>,
    pub set_flag_on_enter: Option<String>,
    pub is_ending: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoryProject {
    pub title: String,
    pub start_node: String,
    pub nodes: Vec<StoryNode>,
}

impl StoryProject {
    pub fn find_node(&self, id: &str) -> Option<&StoryNode> {
        self.nodes.iter().find(|n| n.id == id)
    }

    pub fn find_node_index(&self, id: &str) -> Option<usize> {
        self.nodes.iter().position(|n| n.id == id)
    }

    pub fn chapter_starts(&self) -> Vec<(u8, String, String)> {
        let mut seen = Vec::new();
        let mut result = Vec::new();
        for node in &self.nodes {
            if !seen.contains(&node.chapter) {
                seen.push(node.chapter);
                result.push((node.chapter, node.chapter_title.clone(), node.id.clone()));
            }
        }
        result
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BacklogEntry {
    pub chapter: u8,
    pub speaker: CharacterId,
    pub text: String,
}
