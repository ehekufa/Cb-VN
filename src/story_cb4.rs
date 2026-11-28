use crate::model::{
    BackgroundId, CharacterForm, CharacterId, ChoiceAccent, ChoiceOption, SpritePlacement,
    SpriteSlot, StoryNode, StoryProject, WeatherFx,
};

fn sp(character: CharacterId, slot: SpriteSlot, form: CharacterForm, highlighted: bool) -> SpritePlacement {
    SpritePlacement {
        character,
        slot,
        form,
        highlighted,
    }
}

fn choice(
    label: &str,
    target_node: &str,
    set_flag: Option<&str>,
    required_flag: Option<&str>,
    accent: ChoiceAccent,
) -> ChoiceOption {
    ChoiceOption {
        label: label.to_owned(),
        target_node: target_node.to_owned(),
        set_flag: set_flag.map(str::to_owned),
        required_flag: required_flag.map(str::to_owned),
        accent,
    }
}

pub fn build_cb4_story() -> StoryProject {
    let nodes = vec![
        // =========================================================================
        // ГЛАВА 1 - ЦИВИЛИЗАЦИЯ КУБОВ
        // =========================================================================
        StoryNode {
            id: "ch1_intro".into(),
            chapter: 1,
            chapter_title: "Глава 1 — Цивилизация кубов".into(),
            background: BackgroundId::CubeCityDay,
            fx: WeatherFx::None,
            sprites: vec![sp(CharacterId::NormalCube, SpriteSlot::Center, CharacterForm::Normal, false)],
            speaker: CharacterId::Narrator,
            text: "Высоко над бесконечной пустошью парит Цивилизация кубов — строгие геометрические башни, живые кристаллы света и тишина, в которой начинается история Cubic Battle 4.".into(),
            choices: vec![],
            next_node: Some("ch1_origins".into()),
            set_flag_on_enter: None,
            is_ending: false,
        },
        StoryNode {
            id: "ch1_origins".into(),
            chapter: 1,
            chapter_title: "Глава 1 — Цивилизация кубов".into(),
            background: BackgroundId::CubeCityDay,
            fx: WeatherFx::None,
            sprites: vec![sp(CharacterId::NormalCube, SpriteSlot::Center, CharacterForm::Normal, true)],
            speaker: CharacterId::NormalCube,
            text: "Никто из нас не знает, откуда взялась наша цивилизация. У кубов нет пола и нет прошлого — только грани, белый квадратный взгляд и сегодняшний день.".into(),
            choices: vec![],
            next_node: Some("ch1_human_rule".into()),
            set_flag_on_enter: None,
            is_ending: false,
        },
        StoryNode {
            id: "ch1_human_rule".into(),
            chapter: 1,
            chapter_title: "Глава 1 — Цивилизация кубов".into(),
            background: BackgroundId::CubeCityDay,
            fx: WeatherFx::None,
            sprites: vec![sp(CharacterId::NormalCube, SpriteSlot::Center, CharacterForm::Human, true)],
            speaker: CharacterId::NormalCube,
            text: "В мирное время мы можем менять облик — превращаться в человека. Но стоит начаться бою, как человеческая форма исчезает, и каждый снова становится чистым кубом.".into(),
            choices: vec![
                choice(
                    "Осмотреть древний обелиск происхождения",
                    "ch1_monolith",
                    Some("explored_monolith"),
                    None,
                    ChoiceAccent::Mystery,
                ),
                choice(
                    "Потренировать переключение из человеческой формы в боевую",
                    "ch1_practice",
                    Some("practiced_human"),
                    None,
                    ChoiceAccent::Heroic,
                ),
            ],
            next_node: None,
            set_flag_on_enter: None,
            is_ending: false,
        },
        StoryNode {
            id: "ch1_monolith".into(),
            chapter: 1,
            chapter_title: "Глава 1 — Цивилизация кубов".into(),
            background: BackgroundId::CubeCityDay,
            fx: WeatherFx::None,
            sprites: vec![sp(CharacterId::NormalCube, SpriteSlot::Center, CharacterForm::Normal, true)],
            speaker: CharacterId::NormalCube,
            text: "Поверхность обелиска гладкая и пустая. Никакой истории, ни одного имени. Будто кто-то просто нажал «создать мир» — и мы появились.".into(),
            choices: vec![],
            next_node: Some("ch2_buk_intro".into()),
            set_flag_on_enter: None,
            is_ending: false,
        },
        StoryNode {
            id: "ch1_practice".into(),
            chapter: 1,
            chapter_title: "Глава 1 — Цивилизация кубов".into(),
            background: BackgroundId::CubeCityDay,
            fx: WeatherFx::BattleSparks,
            sprites: vec![sp(CharacterId::NormalCube, SpriteSlot::Center, CharacterForm::Battle, true)],
            speaker: CharacterId::NormalCube,
            text: "Щёлк! Стоило лишь напрячься как перед боем — человеческий силуэт тут же схлопнулся в чёрный куб. Это правило работает безотказно.".into(),
            choices: vec![],
            next_node: Some("ch2_buk_intro".into()),
            set_flag_on_enter: None,
            is_ending: false,
        },

        // =========================================================================
        // ГЛАВА 2 - ПЕРСОНАЖИ
        // =========================================================================
        StoryNode {
            id: "ch2_buk_intro".into(),
            chapter: 2,
            chapter_title: "Глава 2 — Персонажи".into(),
            background: BackgroundId::CubeCityDay,
            fx: WeatherFx::None,
            sprites: vec![
                sp(CharacterId::NormalCube, SpriteSlot::Left, CharacterForm::Normal, false),
                sp(CharacterId::BuK, SpriteSlot::Center, CharacterForm::Normal, true),
                sp(CharacterId::CodeCracker, SpriteSlot::Right, CharacterForm::Normal, false),
            ],
            speaker: CharacterId::BuK,
            text: "Привет! Я — буК. Обычные кубы чёрные с белыми квадратными глазами, а я инвертированный: белый корпус, чёрные глаза — всё наоборот! Зато нрав у меня добрый.".into(),
            choices: vec![],
            next_node: Some("ch2_codecracker".into()),
            set_flag_on_enter: None,
            is_ending: false,
        },
        StoryNode {
            id: "ch2_codecracker".into(),
            chapter: 2,
            chapter_title: "Глава 2 — Персонажи".into(),
            background: BackgroundId::CubeCityDay,
            fx: WeatherFx::None,
            sprites: vec![
                sp(CharacterId::BuK, SpriteSlot::Left, CharacterForm::Normal, false),
                sp(CharacterId::CodeCracker, SpriteSlot::Right, CharacterForm::Normal, true),
            ],
            speaker: CharacterId::CodeCracker,
            text: "А я CodeCracker — полу-инвертированный, полу-обычный куб и верный помощник буКа. Моя левая грань хранит тьму, правая — свет, а внутри крутятся защитные алгоритмы города.".into(),
            choices: vec![],
            next_node: Some("ch2_azum_astra".into()),
            set_flag_on_enter: None,
            is_ending: false,
        },
        StoryNode {
            id: "ch2_azum_astra".into(),
            chapter: 2,
            chapter_title: "Глава 2 — Персонажи".into(),
            background: BackgroundId::CubeCityDay,
            fx: WeatherFx::None,
            sprites: vec![
                sp(CharacterId::Azum, SpriteSlot::Left, CharacterForm::Normal, true),
                sp(CharacterId::Astra, SpriteSlot::Right, CharacterForm::Normal, false),
            ],
            speaker: CharacterId::Azum,
            text: "Мы не из кубов — я голубой кот Азум с белыми глазами. Рядом со мной Астра, моя невеста. Но за спокойной улыбкой я храню тяжёлую тайну...".into(),
            choices: vec![],
            next_node: Some("ch2_azum_secret".into()),
            set_flag_on_enter: None,
            is_ending: false,
        },
        StoryNode {
            id: "ch2_azum_secret".into(),
            chapter: 2,
            chapter_title: "Глава 2 — Персонажи".into(),
            background: BackgroundId::CubeCityDusk,
            fx: WeatherFx::None,
            sprites: vec![
                sp(CharacterId::Azum, SpriteSlot::Left, CharacterForm::Normal, false),
                sp(CharacterId::Astra, SpriteSlot::Right, CharacterForm::Normal, true),
            ],
            speaker: CharacterId::Narrator,
            text: "Когда-то у Азума был брат Изум. Азум убил родного брата ради второй жизни — мрачной силы, которая однажды спасёт его в самой страшной битве. Астра знает эту цену и всё равно держит его за лапу.".into(),
            choices: vec![],
            next_node: Some("ch2_santa".into()),
            set_flag_on_enter: None,
            is_ending: false,
        },
        StoryNode {
            id: "ch2_santa".into(),
            chapter: 2,
            chapter_title: "Глава 2 — Персонажи".into(),
            background: BackgroundId::CubeCityDusk,
            fx: WeatherFx::Snowfall,
            sprites: vec![
                sp(CharacterId::Santa, SpriteSlot::Center, CharacterForm::Magic, true),
                sp(CharacterId::BuK, SpriteSlot::Left, CharacterForm::Normal, false),
            ],
            speaker: CharacterId::Santa,
            text: "Хо-хо! Не забывайте и про старого доброго мага. Я — Санта, или Дед Мороз. В красном натянутом пальто, шапке и с посохом я прихожу либо в Новый год, либо прямо в разгар боя, чтобы помочь всем!".into(),
            choices: vec![
                choice(
                    "Спросить Азума о цене его второй жизни",
                    "ch2_ask_azum",
                    Some("asked_azum_secret"),
                    None,
                    ChoiceAccent::Mystery,
                ),
                choice(
                    "Помочь CodeCracker откалибровать сенсоры периметра",
                    "ch2_help_cc",
                    Some("helped_codecracker"),
                    None,
                    ChoiceAccent::Default,
                ),
            ],
            next_node: None,
            set_flag_on_enter: None,
            is_ending: false,
        },
        StoryNode {
            id: "ch2_ask_azum".into(),
            chapter: 2,
            chapter_title: "Глава 2 — Персонажи".into(),
            background: BackgroundId::CubeCityDusk,
            fx: WeatherFx::None,
            sprites: vec![
                sp(CharacterId::Azum, SpriteSlot::Left, CharacterForm::Normal, true),
                sp(CharacterId::Astra, SpriteSlot::Right, CharacterForm::Normal, false),
            ],
            speaker: CharacterId::Azum,
            text: "Я не горжусь тем, что сделал с Изумом. Но вторая жизнь — это щит, который однажды не даст мне упасть замертво, когда враги придут за Астрой и этим городом.".into(),
            choices: vec![],
            next_node: Some("ch3_copies_appear".into()),
            set_flag_on_enter: None,
            is_ending: false,
        },
        StoryNode {
            id: "ch2_help_cc".into(),
            chapter: 2,
            chapter_title: "Глава 2 — Персонажи".into(),
            background: BackgroundId::CubeCityDusk,
            fx: WeatherFx::None,
            sprites: vec![
                sp(CharacterId::CodeCracker, SpriteSlot::Center, CharacterForm::Normal, true),
                sp(CharacterId::BuK, SpriteSlot::Left, CharacterForm::Normal, false),
            ],
            speaker: CharacterId::CodeCracker,
            text: "Спасибо! Сигналы странные: на границе фиксируется ослепляющий белый свет. Он... даже белее, чем корпус буКа. Это не похоже на обычных кубов!".into(),
            choices: vec![],
            next_node: Some("ch3_copies_appear".into()),
            set_flag_on_enter: None,
            is_ending: false,
        },

        // =========================================================================
        // ГЛАВА 3 - ЗЛЫЕ КОПИИ
        // =========================================================================
        StoryNode {
            id: "ch3_copies_appear".into(),
            chapter: 3,
            chapter_title: "Глава 3 — Злые копии".into(),
            background: BackgroundId::CubeCityDusk,
            fx: WeatherFx::DarkGlitch,
            sprites: vec![
                sp(CharacterId::EvilCopy, SpriteSlot::Center, CharacterForm::Battle, true),
                sp(CharacterId::NormalCube, SpriteSlot::Left, CharacterForm::Battle, false),
            ],
            speaker: CharacterId::Narrator,
            text: "Тревога разорвала сумерки! У кубов начали появляться двойники — злые белые копии. Они были неестественно, ослепительно белыми: белее самого оригинала!".into(),
            choices: vec![],
            next_node: Some("ch3_rule".into()),
            set_flag_on_enter: None,
            is_ending: false,
        },
        StoryNode {
            id: "ch3_rule".into(),
            chapter: 3,
            chapter_title: "Глава 3 — Злые копии".into(),
            background: BackgroundId::CubeCityDusk,
            fx: WeatherFx::BattleSparks,
            sprites: vec![
                sp(CharacterId::CodeCracker, SpriteSlot::Left, CharacterForm::Battle, true),
                sp(CharacterId::BuK, SpriteSlot::Center, CharacterForm::Battle, false),
                sp(CharacterId::EvilCopy, SpriteSlot::Right, CharacterForm::Battle, false),
            ],
            speaker: CharacterId::CodeCracker,
            text: "Я вычислил их главное правило! Копии бесконечно плодятся, но есть условие: если умрут АБСОЛЮТНО ВСЕ злые копии до последней — они навсегда перестанут появляться!".into(),
            choices: vec![],
            next_node: Some("ch3_tactic_choice".into()),
            set_flag_on_enter: None,
            is_ending: false,
        },
        StoryNode {
            id: "ch3_tactic_choice".into(),
            chapter: 3,
            chapter_title: "Глава 3 — Злые копии".into(),
            background: BackgroundId::CubeCityDusk,
            fx: WeatherFx::None,
            sprites: vec![
                sp(CharacterId::BuK, SpriteSlot::Left, CharacterForm::Battle, true),
                sp(CharacterId::Azum, SpriteSlot::Right, CharacterForm::Battle, false),
            ],
            speaker: CharacterId::BuK,
            text: "Человеческую форму в бою использовать нельзя — все переходим в боевой режим! Как действуем перед большой атакой?".into(),
            choices: vec![
                choice(
                    "Выследить главный источник копий вместе с CodeCracker",
                    "ch3_scout_rift",
                    Some("scouted_rift"),
                    None,
                    ChoiceAccent::Mystery,
                ),
                choice(
                    "Укрепить оборону площади с Азумом и Астрой",
                    "ch3_guard_city",
                    Some("guarded_city"),
                    None,
                    ChoiceAccent::Heroic,
                ),
            ],
            next_node: None,
            set_flag_on_enter: None,
            is_ending: false,
        },
        StoryNode {
            id: "ch3_scout_rift".into(),
            chapter: 3,
            chapter_title: "Глава 3 — Злые копии".into(),
            background: BackgroundId::Battlefield,
            fx: WeatherFx::DarkGlitch,
            sprites: vec![
                sp(CharacterId::CodeCracker, SpriteSlot::Left, CharacterForm::Battle, true),
                sp(CharacterId::EvilCopy, SpriteSlot::Right, CharacterForm::Battle, false),
            ],
            speaker: CharacterId::CodeCracker,
            text: "Их десятки... Нет, сотни! Они выходят прямо из белых трещин и сразу бросаются на всё живое. Начинается настоящая война!".into(),
            choices: vec![],
            next_node: Some("ch4_war_begins".into()),
            set_flag_on_enter: None,
            is_ending: false,
        },
        StoryNode {
            id: "ch3_guard_city".into(),
            chapter: 3,
            chapter_title: "Глава 3 — Злые копии".into(),
            background: BackgroundId::Battlefield,
            fx: WeatherFx::BattleSparks,
            sprites: vec![
                sp(CharacterId::Azum, SpriteSlot::Left, CharacterForm::Battle, false),
                sp(CharacterId::Astra, SpriteSlot::Right, CharacterForm::Battle, true),
            ],
            speaker: CharacterId::Astra,
            text: "Держись ближе, Азум! Копии идут стеной со всех сторон — мы больше не можем только защищаться!".into(),
            choices: vec![],
            next_node: Some("ch4_war_begins".into()),
            set_flag_on_enter: None,
            is_ending: false,
        },

        // =========================================================================
        // ГЛАВА 4 - ВОЙНА
        // =========================================================================
        StoryNode {
            id: "ch4_war_begins".into(),
            chapter: 4,
            chapter_title: "Глава 4 — Война".into(),
            background: BackgroundId::Battlefield,
            fx: WeatherFx::BattleSparks,
            sprites: vec![
                sp(CharacterId::BuK, SpriteSlot::Left, CharacterForm::Battle, false),
                sp(CharacterId::NormalCube, SpriteSlot::Center, CharacterForm::Battle, true),
                sp(CharacterId::EvilCopy, SpriteSlot::Right, CharacterForm::Battle, false),
            ],
            speaker: CharacterId::NormalCube,
            text: "Злые копии начали атаковать всех подряд! Но цивилизация кубов не сдалась — все защитники разом перешли в яростную контратаку!".into(),
            choices: vec![],
            next_node: Some("ch4_heroes_beaten".into()),
            set_flag_on_enter: None,
            is_ending: false,
        },
        StoryNode {
            id: "ch4_heroes_beaten".into(),
            chapter: 4,
            chapter_title: "Глава 4 — Война".into(),
            background: BackgroundId::Battlefield,
            fx: WeatherFx::ScreenShake,
            sprites: vec![
                sp(CharacterId::BuK, SpriteSlot::Left, CharacterForm::Hurt, true),
                sp(CharacterId::CodeCracker, SpriteSlot::Center, CharacterForm::Hurt, false),
                sp(CharacterId::NormalCube, SpriteSlot::Right, CharacterForm::Hurt, false),
            ],
            speaker: CharacterId::BuK,
            text: "Агх!.. Их слишком много... Злые белые копии прорвали строй, жестоко избили меня, CodeCracker и почти всех добрых кубиков!".into(),
            choices: vec![],
            next_node: Some("ch4_azum_second_life".into()),
            set_flag_on_enter: None,
            is_ending: false,
        },
        StoryNode {
            id: "ch4_azum_second_life".into(),
            chapter: 4,
            chapter_title: "Глава 4 — Война".into(),
            background: BackgroundId::Battlefield,
            fx: WeatherFx::BattleSparks,
            sprites: vec![
                sp(CharacterId::Azum, SpriteSlot::Left, CharacterForm::Magic, true),
                sp(CharacterId::Astra, SpriteSlot::Center, CharacterForm::Battle, false),
                sp(CharacterId::EvilCopy, SpriteSlot::Right, CharacterForm::Battle, false),
            ],
            speaker: CharacterId::Azum,
            text: "Мощный удар копии почти сбил меня с ног... Но тут вспыхнула моя вторая жизнь! Та самая, ради которой погиб Изум. В разгар боя она удержала меня на краю гибели!".into(),
            choices: vec![],
            next_node: Some("ch4_santa_snow".into()),
            set_flag_on_enter: Some("azum_second_life_used".into()),
            is_ending: false,
        },
        StoryNode {
            id: "ch4_santa_snow".into(),
            chapter: 4,
            chapter_title: "Глава 4 — Война".into(),
            background: BackgroundId::SnowStorm,
            fx: WeatherFx::Snowfall,
            sprites: vec![
                sp(CharacterId::Santa, SpriteSlot::Center, CharacterForm::Magic, true),
                sp(CharacterId::EvilCopy, SpriteSlot::Right, CharacterForm::Hurt, false),
            ],
            speaker: CharacterId::Santa,
            text: "В этой войне оказался и я! Красное пальто, посох и метель — я не стал затягивать дуэли, а просто помог всем: взмахнул посохом и высыпал на злые копии целую гору ледяного снега!".into(),
            choices: vec![
                choice(
                    "Прикрыть раненых буКа и CodeCracker, пока снег сковывает врагов",
                    "ch4_shield_buk",
                    Some("shielded_buk"),
                    None,
                    ChoiceAccent::Heroic,
                ),
                choice(
                    "Ударить по заваленным снегом копиям вместе с Азумом и Астрой",
                    "ch4_combo_snow",
                    Some("combo_snow_attack"),
                    None,
                    ChoiceAccent::Magic,
                ),
            ],
            next_node: None,
            set_flag_on_enter: None,
            is_ending: false,
        },
        StoryNode {
            id: "ch4_shield_buk".into(),
            chapter: 4,
            chapter_title: "Глава 4 — Война".into(),
            background: BackgroundId::SnowStorm,
            fx: WeatherFx::Snowfall,
            sprites: vec![
                sp(CharacterId::BuK, SpriteSlot::Left, CharacterForm::Hurt, true),
                sp(CharacterId::CodeCracker, SpriteSlot::Right, CharacterForm::Hurt, false),
            ],
            speaker: CharacterId::CodeCracker,
            text: "Мы выстояли... Благодаря снегу Деда Мороза и твоему прикрытию мы успели восстановить силы. Но чувствую, приближается нечто ещё более пугающее.".into(),
            choices: vec![],
            next_node: Some("ch5_izum_returns".into()),
            set_flag_on_enter: None,
            is_ending: false,
        },
        StoryNode {
            id: "ch4_combo_snow".into(),
            chapter: 4,
            chapter_title: "Глава 4 — Война".into(),
            background: BackgroundId::SnowStorm,
            fx: WeatherFx::Snowfall,
            sprites: vec![
                sp(CharacterId::Santa, SpriteSlot::Left, CharacterForm::Magic, false),
                sp(CharacterId::Azum, SpriteSlot::Center, CharacterForm::Battle, true),
                sp(CharacterId::Astra, SpriteSlot::Right, CharacterForm::Battle, false),
            ],
            speaker: CharacterId::Azum,
            text: "Сугробы Деда Мороза переломили ход битвы! Целая волна копий разбита — но небо вдруг почернело, и запылал зелёный свет...".into(),
            choices: vec![],
            next_node: Some("ch5_izum_returns".into()),
            set_flag_on_enter: None,
            is_ending: false,
        },

        // =========================================================================
        // ГЛАВА 5 - ВОЗВРАЩЕНИЕ ИЗУМА
        // =========================================================================
        StoryNode {
            id: "ch5_izum_returns".into(),
            chapter: 5,
            chapter_title: "Глава 5 — Возвращение Изума".into(),
            background: BackgroundId::DarkVoid,
            fx: WeatherFx::DarkGlitch,
            sprites: vec![
                sp(CharacterId::IzumDark, SpriteSlot::Center, CharacterForm::Battle, true),
                sp(CharacterId::Azum, SpriteSlot::Left, CharacterForm::Battle, false),
            ],
            speaker: CharacterId::Narrator,
            text: "Невозможное случилось прямо посреди руин: Изум сам возродился! Он вернулся совершенно чёрным, с горящими зелёными глазами, полными неутолимой ярости.".into(),
            choices: vec![],
            next_node: Some("ch5_izum_rampage".into()),
            set_flag_on_enter: None,
            is_ending: false,
        },
        StoryNode {
            id: "ch5_izum_rampage".into(),
            chapter: 5,
            chapter_title: "Глава 5 — Возвращение Изума".into(),
            background: BackgroundId::DarkVoid,
            fx: WeatherFx::ScreenShake,
            sprites: vec![
                sp(CharacterId::IzumDark, SpriteSlot::Center, CharacterForm::Battle, true),
                sp(CharacterId::Azum, SpriteSlot::Left, CharacterForm::Hurt, false),
                sp(CharacterId::Astra, SpriteSlot::Right, CharacterForm::Battle, false),
            ],
            speaker: CharacterId::IzumDark,
            text: "Никому нет пощады!.. Ни копиям, ни живым, ни брату! Чёрный Изум бросился в бой и начал убивать всех подряд без разбора!".into(),
            choices: vec![],
            next_node: Some("ch5_izum_killed".into()),
            set_flag_on_enter: None,
            is_ending: false,
        },
        StoryNode {
            id: "ch5_izum_killed".into(),
            chapter: 5,
            chapter_title: "Глава 5 — Возвращение Изума".into(),
            background: BackgroundId::DarkVoid,
            fx: WeatherFx::BattleSparks,
            sprites: vec![
                sp(CharacterId::Azum, SpriteSlot::Left, CharacterForm::Battle, true),
                sp(CharacterId::Astra, SpriteSlot::Right, CharacterForm::Battle, false),
            ],
            speaker: CharacterId::Azum,
            text: "Прости меня снова, брат... Чтобы он не уничтожил всех вокруг, нам пришлось объединиться и убить тёмного Изума. Над полем повисла тяжёлая тишина.".into(),
            choices: vec![],
            next_node: Some("ch5_izum_normal".into()),
            set_flag_on_enter: None,
            is_ending: false,
        },
        StoryNode {
            id: "ch5_izum_normal".into(),
            chapter: 5,
            chapter_title: "Глава 5 — Возвращение Изума".into(),
            background: BackgroundId::CubeCityDay,
            fx: WeatherFx::None,
            sprites: vec![
                sp(CharacterId::IzumNormal, SpriteSlot::Center, CharacterForm::Normal, true),
                sp(CharacterId::Azum, SpriteSlot::Left, CharacterForm::Normal, false),
                sp(CharacterId::Astra, SpriteSlot::Right, CharacterForm::Normal, false),
            ],
            speaker: CharacterId::IzumNormal,
            text: "А потом... произошло чудо. Изум сам появился снова — но на этот раз без проклятой тьмы, совершенно нормальный! Как будто смерть сожгла только злобу.".into(),
            choices: vec![
                choice(
                    "Азум просит прощения и принимает Изума в отряд",
                    "ch5_forgive",
                    Some("izum_forgiven"),
                    None,
                    ChoiceAccent::Heroic,
                ),
                choice(
                    "Держаться настороже, но сражаться плечом к плечу до конца",
                    "ch5_truce",
                    None,
                    None,
                    ChoiceAccent::Default,
                ),
            ],
            next_node: None,
            set_flag_on_enter: None,
            is_ending: false,
        },
        StoryNode {
            id: "ch5_forgive".into(),
            chapter: 5,
            chapter_title: "Глава 5 — Возвращение Изума".into(),
            background: BackgroundId::CubeCityDay,
            fx: WeatherFx::None,
            sprites: vec![
                sp(CharacterId::Azum, SpriteSlot::Left, CharacterForm::Normal, false),
                sp(CharacterId::IzumNormal, SpriteSlot::Center, CharacterForm::Normal, true),
                sp(CharacterId::Astra, SpriteSlot::Right, CharacterForm::Normal, false),
            ],
            speaker: CharacterId::IzumNormal,
            text: "Прошлое уже не переписать, брат. Но сейчас у нас один враг — белые копии. Пора закончить эту войну раз и навсегда!".into(),
            choices: vec![],
            next_node: Some("ch6_final_alliance".into()),
            set_flag_on_enter: None,
            is_ending: false,
        },
        StoryNode {
            id: "ch5_truce".into(),
            chapter: 5,
            chapter_title: "Глава 5 — Возвращение Изума".into(),
            background: BackgroundId::CubeCityDay,
            fx: WeatherFx::None,
            sprites: vec![
                sp(CharacterId::Azum, SpriteSlot::Left, CharacterForm::Battle, true),
                sp(CharacterId::IzumNormal, SpriteSlot::Center, CharacterForm::Normal, false),
            ],
            speaker: CharacterId::Azum,
            text: "Раз ты снова нормальный, Изум, докажем дело в бою. Остались последние злые копии — ни одна не должна уйти!".into(),
            choices: vec![],
            next_node: Some("ch6_final_alliance".into()),
            set_flag_on_enter: None,
            is_ending: false,
        },

        // =========================================================================
        // ГЛАВА 6 - ФИНАЛ
        // =========================================================================
        StoryNode {
            id: "ch6_final_alliance".into(),
            chapter: 6,
            chapter_title: "Глава 6 — Финал".into(),
            background: BackgroundId::Battlefield,
            fx: WeatherFx::BattleSparks,
            sprites: vec![
                sp(CharacterId::Azum, SpriteSlot::Left, CharacterForm::Battle, false),
                sp(CharacterId::Astra, SpriteSlot::Center, CharacterForm::Battle, true),
                sp(CharacterId::IzumNormal, SpriteSlot::Right, CharacterForm::Battle, false),
            ],
            speaker: CharacterId::Astra,
            text: "Пятёрка героев вышла на последний рубеж: Азум, Астра, Изум, оправившийся буК и CodeCracker! Против нас — последние остатки злых белых копий.".into(),
            choices: vec![],
            next_node: Some("ch6_copies_defeated".into()),
            set_flag_on_enter: None,
            is_ending: false,
        },
        StoryNode {
            id: "ch6_copies_defeated".into(),
            chapter: 6,
            chapter_title: "Глава 6 — Финал".into(),
            background: BackgroundId::Battlefield,
            fx: WeatherFx::BattleSparks,
            sprites: vec![
                sp(CharacterId::BuK, SpriteSlot::Left, CharacterForm::Battle, true),
                sp(CharacterId::CodeCracker, SpriteSlot::Center, CharacterForm::Battle, false),
                sp(CharacterId::EvilCopy, SpriteSlot::Right, CharacterForm::Hurt, false),
            ],
            speaker: CharacterId::BuK,
            text: "Последняя белая копия пала! Правило сработало: раз погибли абсолютно все, злые копии больше никогда не появятся в мире кубов!".into(),
            choices: vec![],
            next_node: Some("ch6_burn_box".into()),
            set_flag_on_enter: None,
            is_ending: false,
        },
        StoryNode {
            id: "ch6_burn_box".into(),
            chapter: 6,
            chapter_title: "Глава 6 — Финал".into(),
            background: BackgroundId::BonfireFinale,
            fx: WeatherFx::FireEmbers,
            sprites: vec![
                sp(CharacterId::Azum, SpriteSlot::Left, CharacterForm::Normal, false),
                sp(CharacterId::IzumNormal, SpriteSlot::Center, CharacterForm::Normal, false),
                sp(CharacterId::BuK, SpriteSlot::Right, CharacterForm::Human, true),
            ],
            speaker: CharacterId::Narrator,
            text: "После победы Азум, Астра, Изум, буК и CodeCracker собрали все поверженные злые копии, сложили их до единой в большой ящик и сожгли. В небо поднялся яркий, тёплый огонь.".into(),
            choices: vec![],
            next_node: Some("ch6_epilogue".into()),
            set_flag_on_enter: None,
            is_ending: false,
        },
        StoryNode {
            id: "ch6_epilogue".into(),
            chapter: 6,
            chapter_title: "Глава 6 — Финал".into(),
            background: BackgroundId::BonfireFinale,
            fx: WeatherFx::FireEmbers,
            sprites: vec![
                sp(CharacterId::Azum, SpriteSlot::Left, CharacterForm::Normal, true),
                sp(CharacterId::Astra, SpriteSlot::Center, CharacterForm::Normal, false),
                sp(CharacterId::Santa, SpriteSlot::Right, CharacterForm::Normal, false),
            ],
            speaker: CharacterId::Narrator,
            text: "Бой окончен. Кубы снова могут принимать человеческий облик в мирном городе, Дед Мороз готовит подарки к Новому году, а Азум, Астра, Изум, буК и CodeCracker смотрят на рассвет Cubic Battle 4. Конец истории!".into(),
            choices: vec![],
            next_node: None,
            set_flag_on_enter: None,
            is_ending: true,
        },
    ];

    StoryProject {
        title: "Cubic Battle 4 — Визуальная новелла".into(),
        start_node: "ch1_intro".into(),
        nodes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn story_graph_links_are_valid() {
        let story = build_cb4_story();
        assert!(story.find_node(&story.start_node).is_some());
        for node in &story.nodes {
            if let Some(next) = &node.next_node {
                assert!(
                    story.find_node(next).is_some(),
                    "Missing next_node '{}' from '{}'",
                    next,
                    node.id
                );
            }
            for ch in &node.choices {
                assert!(
                    story.find_node(&ch.target_node).is_some(),
                    "Missing choice target '{}' from '{}'",
                    ch.target_node,
                    node.id
                );
            }
        }
        let chapters = story.chapter_starts();
        assert_eq!(chapters.len(), 6);
    }
}
