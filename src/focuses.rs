use crate::sim::Country;
use macroquad::prelude::*;

pub const FOCUS_COUNT: usize = 56;
pub const FOCUS_COLS: usize = 8;

pub fn focus_col_name(col: u8) -> &'static str {
    match col {
        0 => "МОНАРХ.",
        1 => "ДЕМОКР.",
        2 => "КОММУН.",
        3 => "НАЦИОН.",
        4 => "ЭКОНОМИКА",
        5 => "АРМИЯ",
        6 => "ФЛОТ",
        _ => "АВИАЦИЯ",
    }
}

pub fn focus_col_color(col: u8) -> Color {
    match col {
        0 => Color::from_rgba(218, 192, 118, 255),
        1 => Color::from_rgba(88, 168, 242, 255),
        2 => Color::from_rgba(228, 86, 78, 255),
        3 => Color::from_rgba(232, 142, 58, 255),
        4 => Color::from_rgba(238, 198, 92, 255),
        5 => Color::from_rgba(128, 206, 128, 255),
        6 => Color::from_rgba(104, 212, 232, 255),
        _ => Color::from_rgba(154, 198, 246, 255),
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum FocusReward {
    Pp(f32),
    Stab(f32),
    WarSup(f32),
    ArmyXp(f32),
    Rifles(f32),
    Artillery(f32),
    ResearchSlot,
    ImproveEconSpirit,
    ImproveArmySpirit,
    PartyPop { ideo: u8, delta: f32 }, // 0=mon,1=dem,2=com,3=nat
    Resource { kind: u8, amount: u16 }, // 0=coal,1=oil,2=iron,3=rubber,4=tung,5=alum
}

#[derive(Clone, Copy)]
pub struct FocusDef {
    pub idx: usize,
    pub days: u16,
    pub prereq: Option<usize>,
    pub col: u8,
    pub row: u8,
    pub title: &'static str,
    pub hint: &'static str,
    pub rewards: &'static [FocusReward],
}

pub fn focuses_for_country(cid: usize) -> &'static [FocusDef; FOCUS_COUNT] {
    use FocusReward::*;
    static RUS: [FocusDef; FOCUS_COUNT] = [
        FocusDef { idx:  0, days: 35, prereq: None    , col: 0, row:  0, title: "Реформа Столыпина", hint: "+8% МОН · +25 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(25.0)] },
        FocusDef { idx:  1, days: 45, prereq: Some(0) , col: 0, row:  1, title: "Третьеиюньский блок", hint: "+6% стаб. · +25 ПВ", rewards: &[Stab(6.0), Pp(25.0)] },
        FocusDef { idx:  2, days: 45, prereq: Some(1) , col: 0, row:  2, title: "Охранное отделение", hint: "+8% МОН · +30 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(30.0)] },
        FocusDef { idx:  3, days: 50, prereq: Some(2) , col: 0, row:  3, title: "Славянский комитет", hint: "+6% ВП · +35 ПВ", rewards: &[WarSup(6.0), Pp(35.0)] },
        FocusDef { idx:  4, days: 50, prereq: Some(3) , col: 0, row:  4, title: "Союз с Францией", hint: "+8% стаб. · +5% ВП", rewards: &[Stab(8.0), WarSup(5.0)] },
        FocusDef { idx:  5, days: 55, prereq: Some(4) , col: 0, row:  5, title: "Антанта с Британией", hint: "+10% стаб. · +40 ПВ", rewards: &[Stab(10.0), Pp(40.0)] },
        FocusDef { idx:  6, days: 35, prereq: None    , col: 1, row:  0, title: "Голос Гос. Думы", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  7, days: 45, prereq: Some(6) , col: 1, row:  1, title: "Союз кадетов", hint: "+10% ДЕМ · +5% стаб.", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, Stab(5.0)] },
        FocusDef { idx:  8, days: 45, prereq: Some(7) , col: 1, row:  2, title: "Ответств. министерство", hint: "+8% ДЕМ · +30 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(30.0)] },
        FocusDef { idx:  9, days: 50, prereq: Some(8) , col: 1, row:  3, title: "Земская республика", hint: "+6% стаб. · +25 ПВ", rewards: &[Stab(6.0), Pp(25.0)] },
        FocusDef { idx: 10, days: 50, prereq: Some(9) , col: 1, row:  4, title: "Конституц. хартия", hint: "+10% ДЕМ · +5% ВП", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, WarSup(5.0)] },
        FocusDef { idx: 11, days: 55, prereq: Some(10), col: 1, row:  5, title: "Демократич. Россия", hint: "+12% стаб. · +40 ПВ", rewards: &[Stab(12.0), Pp(40.0)] },
        FocusDef { idx: 12, days: 35, prereq: None    , col: 2, row:  0, title: "Съезд большевиков", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 13, days: 45, prereq: Some(12), col: 2, row:  1, title: "Рабочие стачки", hint: "+10% КОМ · +5% ВП", rewards: &[PartyPop { ideo: 2, delta: 10.0 }, WarSup(5.0)] },
        FocusDef { idx: 14, days: 45, prereq: Some(13), col: 2, row:  2, title: "Советы рабочих", hint: "+10% КОМ · +150 винт.", rewards: &[PartyPop { ideo: 2, delta: 10.0 }, Rifles(150.0)] },
        FocusDef { idx: 15, days: 50, prereq: Some(14), col: 2, row:  3, title: "Штурм самодержавия", hint: "+10% КОМ · +30 ПВ", rewards: &[PartyPop { ideo: 2, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx: 16, days: 50, prereq: Some(15), col: 2, row:  4, title: "Декрет о земле", hint: "+8% ВП · +20 опыт", rewards: &[WarSup(8.0), ArmyXp(20.0)] },
        FocusDef { idx: 17, days: 55, prereq: Some(16), col: 2, row:  5, title: "Советская Республика", hint: "+10% стаб. · +40 ПВ", rewards: &[Stab(10.0), Pp(40.0)] },
        FocusDef { idx: 18, days: 35, prereq: None    , col: 3, row:  0, title: "Союз рус. народа", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 19, days: 45, prereq: Some(18), col: 3, row:  1, title: "Нац. манифест", hint: "+10% НАЦ · +7% ВП", rewards: &[PartyPop { ideo: 3, delta: 10.0 }, WarSup(7.0)] },
        FocusDef { idx: 20, days: 45, prereq: Some(19), col: 3, row:  2, title: "Черносотенный корпус", hint: "+10% НАЦ · +20 опыт", rewards: &[PartyPop { ideo: 3, delta: 10.0 }, ArmyXp(20.0)] },
        FocusDef { idx: 21, days: 50, prereq: Some(20), col: 3, row:  3, title: "Мобилизация духа", hint: "+180 винт. · +40 арт.", rewards: &[Rifles(180.0), Artillery(40.0)] },
        FocusDef { idx: 22, days: 50, prereq: Some(21), col: 3, row:  4, title: "Имперская диктатура", hint: "+10% НАЦ · +8% ВП", rewards: &[PartyPop { ideo: 3, delta: 10.0 }, WarSup(8.0)] },
        FocusDef { idx: 23, days: 55, prereq: Some(22), col: 3, row:  5, title: "Единая и Неделимая", hint: "+10% ВП · +40 ПВ", rewards: &[WarSup(10.0), Pp(40.0)] },
        FocusDef { idx: 24, days: 40, prereq: None    , col: 4, row:  0, title: "Шахты Донбасса", hint: "+18 УГ · +12 ЖЛ", rewards: &[Resource { kind: 0, amount: 18 }, Resource { kind: 2, amount: 12 }] },
        FocusDef { idx: 25, days: 45, prereq: Some(24), col: 4, row:  1, title: "Индустрия Урала", hint: "+16 ЖЛ · +14 УГ", rewards: &[Resource { kind: 2, amount: 16 }, Resource { kind: 0, amount: 14 }] },
        FocusDef { idx: 26, days: 45, prereq: Some(25), col: 4, row:  2, title: "Бакинская нефть", hint: "+18 НФ · +20 ПВ", rewards: &[Resource { kind: 1, amount: 18 }, Pp(20.0)] },
        FocusDef { idx: 27, days: 50, prereq: Some(26), col: 4, row:  3, title: "Бокситы Тихвина", hint: "+16 АЛ · +20 ПВ", rewards: &[Resource { kind: 5, amount: 16 }, Pp(20.0)] },
        FocusDef { idx: 28, days: 55, prereq: Some(27), col: 4, row:  4, title: "Академия наук", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ImproveEconSpirit, Pp(15.0)] },
        FocusDef { idx: 29, days: 45, prereq: Some(28), col: 4, row:  5, title: "Транссибирская ветка", hint: "+30 ПВ · +5% стаб.", rewards: &[Pp(30.0), Stab(5.0)] },
        FocusDef { idx: 30, days: 50, prereq: Some(29), col: 4, row:  6, title: "Вольфрам Забайкалья", hint: "+16 КЧ · +12 ВЛ", rewards: &[Resource { kind: 3, amount: 16 }, Resource { kind: 4, amount: 12 }] },
        FocusDef { idx: 31, days: 50, prereq: Some(30), col: 4, row:  7, title: "Путиловский завод", hint: "+200 винт. · +50 арт.", rewards: &[Rifles(200.0), Artillery(50.0)] },
        FocusDef { idx: 32, days: 55, prereq: Some(31), col: 4, row:  8, title: "Волга-Балт канал", hint: "+35 ПВ · +6% стаб.", rewards: &[Pp(35.0), Stab(6.0)] },
        FocusDef { idx: 33, days: 60, prereq: Some(32), col: 4, row:  9, title: "Импер. технопарк", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ImproveEconSpirit, ArmyXp(15.0)] },
        FocusDef { idx: 34, days: 35, prereq: None    , col: 5, row:  0, title: "Большая программа", hint: "+220 винт. · +15 опыт", rewards: &[Rifles(220.0), ArmyXp(15.0)] },
        FocusDef { idx: 35, days: 40, prereq: Some(34), col: 5, row:  1, title: "Винтовка Мосина", hint: "+260 винт. · +10 опыт", rewards: &[Rifles(260.0), ArmyXp(10.0)] },
        FocusDef { idx: 36, days: 45, prereq: Some(35), col: 5, row:  2, title: "Путиловские орудия", hint: "+75 арт. · +15 опыт", rewards: &[Artillery(75.0), ArmyXp(15.0)] },
        FocusDef { idx: 37, days: 45, prereq: Some(36), col: 5, row:  3, title: "Казачьи корпуса", hint: "+20 опыт · +5% ВП", rewards: &[ArmyXp(20.0), WarSup(5.0)] },
        FocusDef { idx: 38, days: 45, prereq: Some(37), col: 5, row:  4, title: "Осадная артиллерия", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 39, days: 50, prereq: Some(38), col: 5, row:  5, title: "Реформа Генштаба", hint: "+90 арт. · +15 опыт", rewards: &[ImproveArmySpirit, Artillery(90.0), ArmyXp(15.0)] },
        FocusDef { idx: 40, days: 50, prereq: Some(39), col: 5, row:  6, title: "Осовецкие форты", hint: "+240 винт. · +15 опыт", rewards: &[Rifles(240.0), ArmyXp(15.0)] },
        FocusDef { idx: 41, days: 50, prereq: Some(40), col: 5, row:  7, title: "Офицерская академия", hint: "+25 опыт · +6% стаб.", rewards: &[ArmyXp(25.0), Stab(6.0)] },
        FocusDef { idx: 42, days: 50, prereq: Some(41), col: 5, row:  8, title: "Автоброневой дивиз.", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 43, days: 55, prereq: Some(42), col: 5, row:  9, title: "Брусиловская доктрина", hint: "+30 опыт · +60 арт.", rewards: &[ArmyXp(30.0), Artillery(60.0)] },
        FocusDef { idx: 44, days: 55, prereq: Some(43), col: 5, row: 10, title: "Ударные армии", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 45, days: 60, prereq: Some(44), col: 5, row: 11, title: "Победный прорыв", hint: "+40 опыт · +8% ВП", rewards: &[ImproveArmySpirit, ArmyXp(40.0), WarSup(8.0)] },
        FocusDef { idx: 46, days: 40, prereq: None    , col: 6, row:  0, title: "Программа 1912", hint: "+20 опыт · +25 ПВ", rewards: &[ArmyXp(20.0), Pp(25.0)] },
        FocusDef { idx: 47, days: 45, prereq: Some(46), col: 6, row:  1, title: "Балтийские верфи", hint: "+14 ЖЛ · +20 опыт", rewards: &[Resource { kind: 2, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 48, days: 45, prereq: Some(47), col: 6, row:  2, title: "Черноморск. эскадра", hint: "+25 опыт · +5% ВП", rewards: &[ArmyXp(25.0), WarSup(5.0)] },
        FocusDef { idx: 49, days: 50, prereq: Some(48), col: 6, row:  3, title: "Линкоры Севастополь", hint: "+30 опыт · +25 ПВ", rewards: &[ArmyXp(30.0), Pp(25.0)] },
        FocusDef { idx: 50, days: 50, prereq: Some(49), col: 6, row:  4, title: "Минные заграждения", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 51, days: 55, prereq: Some(50), col: 6, row:  5, title: "Подлодки типа Барс", hint: "+35 опыт · +30 ПВ", rewards: &[ArmyXp(35.0), Pp(30.0)] },
        FocusDef { idx: 52, days: 40, prereq: None    , col: 7, row:  0, title: "Офицерск. возд. школа", hint: "+15 опыт · +20 ПВ", rewards: &[ArmyXp(15.0), Pp(20.0)] },
        FocusDef { idx: 53, days: 45, prereq: Some(52), col: 7, row:  1, title: "Заводы РБВЗ", hint: "+14 АЛ · +20 опыт", rewards: &[Resource { kind: 5, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 54, days: 50, prereq: Some(53), col: 7, row:  2, title: "«Илья Муромец»", hint: "+25 опыт · +6% ВП", rewards: &[ArmyXp(25.0), WarSup(6.0)] },
        FocusDef { idx: 55, days: 55, prereq: Some(54), col: 7, row:  3, title: "Импер. возд. флот", hint: "+35 опыт · +30 ПВ", rewards: &[ArmyXp(35.0), Pp(30.0)] },
    ];
    static GER: [FocusDef; FOCUS_COUNT] = [
        FocusDef { idx:  0, days: 35, prereq: None    , col: 0, row:  0, title: "Блок Бетмана", hint: "+8% МОН · +25 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(25.0)] },
        FocusDef { idx:  1, days: 45, prereq: Some(0) , col: 0, row:  1, title: "Единство рейхстага", hint: "+6% стаб. · +25 ПВ", rewards: &[Stab(6.0), Pp(25.0)] },
        FocusDef { idx:  2, days: 45, prereq: Some(1) , col: 0, row:  2, title: "Место под солнцем", hint: "+8% МОН · +30 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(30.0)] },
        FocusDef { idx:  3, days: 50, prereq: Some(2) , col: 0, row:  3, title: "Тройственный союз", hint: "+6% ВП · +35 ПВ", rewards: &[WarSup(6.0), Pp(35.0)] },
        FocusDef { idx:  4, days: 50, prereq: Some(3) , col: 0, row:  4, title: "Военная конвенция", hint: "+8% стаб. · +5% ВП", rewards: &[Stab(8.0), WarSup(5.0)] },
        FocusDef { idx:  5, days: 55, prereq: Some(4) , col: 0, row:  5, title: "Гражданский мир 1914", hint: "+10% стаб. · +40 ПВ", rewards: &[Stab(10.0), Pp(40.0)] },
        FocusDef { idx:  6, days: 35, prereq: None    , col: 1, row:  0, title: "Прогрессивн. блок", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  7, days: 45, prereq: Some(6) , col: 1, row:  1, title: "Власть рейхстага", hint: "+10% ДЕМ · +5% стаб.", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, Stab(5.0)] },
        FocusDef { idx:  8, days: 45, prereq: Some(7) , col: 1, row:  2, title: "Права рабочих", hint: "+8% ДЕМ · +30 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(30.0)] },
        FocusDef { idx:  9, days: 50, prereq: Some(8) , col: 1, row:  3, title: "Парламент. реформа", hint: "+6% стаб. · +25 ПВ", rewards: &[Stab(6.0), Pp(25.0)] },
        FocusDef { idx: 10, days: 50, prereq: Some(9) , col: 1, row:  4, title: "Федерация земель", hint: "+10% ДЕМ · +5% ВП", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, WarSup(5.0)] },
        FocusDef { idx: 11, days: 55, prereq: Some(10), col: 1, row:  5, title: "Германск. Республика", hint: "+12% стаб. · +40 ПВ", rewards: &[Stab(12.0), Pp(40.0)] },
        FocusDef { idx: 12, days: 35, prereq: None    , col: 2, row:  0, title: "Кружок Спартака", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 13, days: 45, prereq: Some(12), col: 2, row:  1, title: "Стачки Рура", hint: "+10% КОМ · +5% ВП", rewards: &[PartyPop { ideo: 2, delta: 10.0 }, WarSup(5.0)] },
        FocusDef { idx: 14, days: 45, prereq: Some(13), col: 2, row:  2, title: "Красная гвардия", hint: "+10% КОМ · +150 винт.", rewards: &[PartyPop { ideo: 2, delta: 10.0 }, Rifles(150.0)] },
        FocusDef { idx: 15, days: 50, prereq: Some(14), col: 2, row:  3, title: "Всеобщий Совет", hint: "+10% КОМ · +30 ПВ", rewards: &[PartyPop { ideo: 2, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx: 16, days: 50, prereq: Some(15), col: 2, row:  4, title: "Советск. промышл.", hint: "+8% ВП · +20 опыт", rewards: &[WarSup(8.0), ArmyXp(20.0)] },
        FocusDef { idx: 17, days: 55, prereq: Some(16), col: 2, row:  5, title: "Республика Советов", hint: "+10% стаб. · +40 ПВ", rewards: &[Stab(10.0), Pp(40.0)] },
        FocusDef { idx: 18, days: 35, prereq: None    , col: 3, row:  0, title: "Пангерманский союз", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 19, days: 45, prereq: Some(18), col: 3, row:  1, title: "Железная воля", hint: "+10% НАЦ · +7% ВП", rewards: &[PartyPop { ideo: 3, delta: 10.0 }, WarSup(7.0)] },
        FocusDef { idx: 20, days: 45, prereq: Some(19), col: 3, row:  2, title: "Молодой Фронт", hint: "+10% НАЦ · +20 опыт", rewards: &[PartyPop { ideo: 3, delta: 10.0 }, ArmyXp(20.0)] },
        FocusDef { idx: 21, days: 50, prereq: Some(20), col: 3, row:  3, title: "Милитаризм Кайзера", hint: "+180 винт. · +40 арт.", rewards: &[Rifles(180.0), Artillery(40.0)] },
        FocusDef { idx: 22, days: 50, prereq: Some(21), col: 3, row:  4, title: "Диктатура штаба", hint: "+10% НАЦ · +8% ВП", rewards: &[PartyPop { ideo: 3, delta: 10.0 }, WarSup(8.0)] },
        FocusDef { idx: 23, days: 55, prereq: Some(22), col: 3, row:  5, title: "Величие Рейха", hint: "+10% ВП · +40 ПВ", rewards: &[WarSup(10.0), Pp(40.0)] },
        FocusDef { idx: 24, days: 40, prereq: None    , col: 4, row:  0, title: "Рурский бум", hint: "+18 УГ · +12 ЖЛ", rewards: &[Resource { kind: 0, amount: 18 }, Resource { kind: 2, amount: 12 }] },
        FocusDef { idx: 25, days: 45, prereq: Some(24), col: 4, row:  1, title: "Сталь Круппа", hint: "+16 ЖЛ · +14 УГ", rewards: &[Resource { kind: 2, amount: 16 }, Resource { kind: 0, amount: 14 }] },
        FocusDef { idx: 26, days: 45, prereq: Some(25), col: 4, row:  2, title: "Уголь Силезии", hint: "+18 НФ · +20 ПВ", rewards: &[Resource { kind: 1, amount: 18 }, Pp(20.0)] },
        FocusDef { idx: 27, days: 50, prereq: Some(26), col: 4, row:  3, title: "Алюминий Баварии", hint: "+16 АЛ · +20 ПВ", rewards: &[Resource { kind: 5, amount: 16 }, Pp(20.0)] },
        FocusDef { idx: 28, days: 55, prereq: Some(27), col: 4, row:  4, title: "Институты Вильгельма", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ImproveEconSpirit, Pp(15.0)] },
        FocusDef { idx: 29, days: 45, prereq: Some(28), col: 4, row:  5, title: "Железные дороги", hint: "+30 ПВ · +5% стаб.", rewards: &[Pp(30.0), Stab(5.0)] },
        FocusDef { idx: 30, days: 50, prereq: Some(29), col: 4, row:  6, title: "Синтетич. аммиак", hint: "+16 КЧ · +12 ВЛ", rewards: &[Resource { kind: 3, amount: 16 }, Resource { kind: 4, amount: 12 }] },
        FocusDef { idx: 31, days: 50, prereq: Some(30), col: 4, row:  7, title: "Берлинские верфи", hint: "+200 винт. · +50 арт.", rewards: &[Rifles(200.0), Artillery(50.0)] },
        FocusDef { idx: 32, days: 55, prereq: Some(31), col: 4, row:  8, title: "Вольфрамовые сплавы", hint: "+35 ПВ · +6% стаб.", rewards: &[Pp(35.0), Stab(6.0)] },
        FocusDef { idx: 33, days: 60, prereq: Some(32), col: 4, row:  9, title: "Хим. картель IG", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ImproveEconSpirit, ArmyXp(15.0)] },
        FocusDef { idx: 34, days: 35, prereq: None    , col: 5, row:  0, title: "План Шлиффена", hint: "+220 винт. · +15 опыт", rewards: &[Rifles(220.0), ArmyXp(15.0)] },
        FocusDef { idx: 35, days: 40, prereq: Some(34), col: 5, row:  1, title: "Маузер 98", hint: "+260 винт. · +10 опыт", rewards: &[Rifles(260.0), ArmyXp(10.0)] },
        FocusDef { idx: 36, days: 45, prereq: Some(35), col: 5, row:  2, title: "Гаубицы Круппа", hint: "+75 арт. · +15 опыт", rewards: &[Artillery(75.0), ArmyXp(15.0)] },
        FocusDef { idx: 37, days: 45, prereq: Some(36), col: 5, row:  3, title: "Прусский Генштаб", hint: "+20 опыт · +5% ВП", rewards: &[ArmyXp(20.0), WarSup(5.0)] },
        FocusDef { idx: 38, days: 45, prereq: Some(37), col: 5, row:  4, title: "Большая Берта", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 39, days: 50, prereq: Some(38), col: 5, row:  5, title: "Резервные корпуса", hint: "+90 арт. · +15 опыт", rewards: &[ImproveArmySpirit, Artillery(90.0), ArmyXp(15.0)] },
        FocusDef { idx: 40, days: 50, prereq: Some(39), col: 5, row:  6, title: "Штурмовые батальоны", hint: "+240 винт. · +15 опыт", rewards: &[Rifles(240.0), ArmyXp(15.0)] },
        FocusDef { idx: 41, days: 50, prereq: Some(40), col: 5, row:  7, title: "Инженеры Эльзаса", hint: "+25 опыт · +6% стаб.", rewards: &[ArmyXp(25.0), Stab(6.0)] },
        FocusDef { idx: 42, days: 50, prereq: Some(41), col: 5, row:  8, title: "Комитет A7V", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 43, days: 55, prereq: Some(42), col: 5, row:  9, title: "Доктрина Хутьера", hint: "+30 опыт · +60 арт.", rewards: &[ArmyXp(30.0), Artillery(60.0)] },
        FocusDef { idx: 44, days: 55, prereq: Some(43), col: 5, row: 10, title: "Элитные гренадеры", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 45, days: 60, prereq: Some(44), col: 5, row: 11, title: "Кампфгруппы", hint: "+40 опыт · +8% ВП", rewards: &[ImproveArmySpirit, ArmyXp(40.0), WarSup(8.0)] },
        FocusDef { idx: 46, days: 40, prereq: None    , col: 6, row:  0, title: "Флот Тирпица", hint: "+20 опыт · +25 ПВ", rewards: &[ArmyXp(20.0), Pp(25.0)] },
        FocusDef { idx: 47, days: 45, prereq: Some(46), col: 6, row:  1, title: "Верфи Киля", hint: "+14 ЖЛ · +20 опыт", rewards: &[Resource { kind: 2, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 48, days: 45, prereq: Some(47), col: 6, row:  2, title: "Кильский канал", hint: "+25 опыт · +5% ВП", rewards: &[ArmyXp(25.0), WarSup(5.0)] },
        FocusDef { idx: 49, days: 50, prereq: Some(48), col: 6, row:  3, title: "Дредноуты Кайзера", hint: "+30 опыт · +25 ПВ", rewards: &[ArmyXp(30.0), Pp(25.0)] },
        FocusDef { idx: 50, days: 50, prereq: Some(49), col: 6, row:  4, title: "Подводная война", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 51, days: 55, prereq: Some(50), col: 6, row:  5, title: "Флот Открытого моря", hint: "+35 опыт · +30 ПВ", rewards: &[ArmyXp(35.0), Pp(30.0)] },
        FocusDef { idx: 52, days: 40, prereq: None    , col: 7, row:  0, title: "Дирижабли Цеппелин", hint: "+15 опыт · +20 ПВ", rewards: &[ArmyXp(15.0), Pp(20.0)] },
        FocusDef { idx: 53, days: 45, prereq: Some(52), col: 7, row:  1, title: "Заводы Фоккера", hint: "+14 АЛ · +20 опыт", rewards: &[Resource { kind: 5, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 54, days: 50, prereq: Some(53), col: 7, row:  2, title: "Воздушные цирки", hint: "+25 опыт · +6% ВП", rewards: &[ArmyXp(25.0), WarSup(6.0)] },
        FocusDef { idx: 55, days: 55, prereq: Some(54), col: 7, row:  3, title: "Luftstreitkräfte", hint: "+35 опыт · +30 ПВ", rewards: &[ArmyXp(35.0), Pp(30.0)] },
    ];
    static AUH: [FocusDef; FOCUS_COUNT] = [
        FocusDef { idx:  0, days: 35, prereq: None    , col: 0, row:  0, title: "Единство империи", hint: "+8% МОН · +25 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(25.0)] },
        FocusDef { idx:  1, days: 45, prereq: Some(0) , col: 0, row:  1, title: "Австро-венг. диалог", hint: "+6% стаб. · +25 ПВ", rewards: &[Stab(6.0), Pp(25.0)] },
        FocusDef { idx:  2, days: 45, prereq: Some(1) , col: 0, row:  2, title: "Балканская политика", hint: "+8% МОН · +30 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(30.0)] },
        FocusDef { idx:  3, days: 50, prereq: Some(2) , col: 0, row:  3, title: "Пакт с Берлином", hint: "+6% ВП · +35 ПВ", rewards: &[WarSup(6.0), Pp(35.0)] },
        FocusDef { idx:  4, days: 50, prereq: Some(3) , col: 0, row:  4, title: "Совет короны", hint: "+8% стаб. · +5% ВП", rewards: &[Stab(8.0), WarSup(5.0)] },
        FocusDef { idx:  5, days: 55, prereq: Some(4) , col: 0, row:  5, title: "Держава Габсбургов", hint: "+10% стаб. · +40 ПВ", rewards: &[Stab(10.0), Pp(40.0)] },
        FocusDef { idx:  6, days: 35, prereq: None    , col: 1, row:  0, title: "Парламент Вены", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  7, days: 45, prereq: Some(6) , col: 1, row:  1, title: "Права народов", hint: "+10% ДЕМ · +5% стаб.", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, Stab(5.0)] },
        FocusDef { idx:  8, days: 45, prereq: Some(7) , col: 1, row:  2, title: "Дунайская хартия", hint: "+8% ДЕМ · +30 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(30.0)] },
        FocusDef { idx:  9, days: 50, prereq: Some(8) , col: 1, row:  3, title: "Союз республик", hint: "+6% стаб. · +25 ПВ", rewards: &[Stab(6.0), Pp(25.0)] },
        FocusDef { idx: 10, days: 50, prereq: Some(9) , col: 1, row:  4, title: "Свободн. собрания", hint: "+10% ДЕМ · +5% ВП", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, WarSup(5.0)] },
        FocusDef { idx: 11, days: 55, prereq: Some(10), col: 1, row:  5, title: "Соединённые Штаты", hint: "+12% стаб. · +40 ПВ", rewards: &[Stab(12.0), Pp(40.0)] },
        FocusDef { idx: 12, days: 35, prereq: None    , col: 2, row:  0, title: "Венский съезд", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 13, days: 45, prereq: Some(12), col: 2, row:  1, title: "Стачки в Богемии", hint: "+10% КОМ · +5% ВП", rewards: &[PartyPop { ideo: 2, delta: 10.0 }, WarSup(5.0)] },
        FocusDef { idx: 14, days: 45, prereq: Some(13), col: 2, row:  2, title: "Советы Будапешта", hint: "+10% КОМ · +150 винт.", rewards: &[PartyPop { ideo: 2, delta: 10.0 }, Rifles(150.0)] },
        FocusDef { idx: 15, days: 50, prereq: Some(14), col: 2, row:  3, title: "Красная Дунайская", hint: "+10% КОМ · +30 ПВ", rewards: &[PartyPop { ideo: 2, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx: 16, days: 50, prereq: Some(15), col: 2, row:  4, title: "Народный контроль", hint: "+8% ВП · +20 опыт", rewards: &[WarSup(8.0), ArmyXp(20.0)] },
        FocusDef { idx: 17, days: 55, prereq: Some(16), col: 2, row:  5, title: "Дунайская Коммуна", hint: "+10% стаб. · +40 ПВ", rewards: &[Stab(10.0), Pp(40.0)] },
        FocusDef { idx: 18, days: 35, prereq: None    , col: 3, row:  0, title: "Национал. лига", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 19, days: 45, prereq: Some(18), col: 3, row:  1, title: "Имперская стража", hint: "+10% НАЦ · +7% ВП", rewards: &[PartyPop { ideo: 3, delta: 10.0 }, WarSup(7.0)] },
        FocusDef { idx: 20, days: 45, prereq: Some(19), col: 3, row:  2, title: "Поход на Балканы", hint: "+10% НАЦ · +20 опыт", rewards: &[PartyPop { ideo: 3, delta: 10.0 }, ArmyXp(20.0)] },
        FocusDef { idx: 21, days: 50, prereq: Some(20), col: 3, row:  3, title: "Воля Вены", hint: "+180 винт. · +40 арт.", rewards: &[Rifles(180.0), Artillery(40.0)] },
        FocusDef { idx: 22, days: 50, prereq: Some(21), col: 3, row:  4, title: "Сильный штаб", hint: "+10% НАЦ · +8% ВП", rewards: &[PartyPop { ideo: 3, delta: 10.0 }, WarSup(8.0)] },
        FocusDef { idx: 23, days: 55, prereq: Some(22), col: 3, row:  5, title: "Великая Австрия", hint: "+10% ВП · +40 ПВ", rewards: &[WarSup(10.0), Pp(40.0)] },
        FocusDef { idx: 24, days: 40, prereq: None    , col: 4, row:  0, title: "Галицийская нефть", hint: "+18 УГ · +12 ЖЛ", rewards: &[Resource { kind: 0, amount: 18 }, Resource { kind: 2, amount: 12 }] },
        FocusDef { idx: 25, days: 45, prereq: Some(24), col: 4, row:  1, title: "Шахты Богемии", hint: "+16 ЖЛ · +14 УГ", rewards: &[Resource { kind: 2, amount: 16 }, Resource { kind: 0, amount: 14 }] },
        FocusDef { idx: 26, days: 45, prereq: Some(25), col: 4, row:  2, title: "Штирийская сталь", hint: "+18 НФ · +20 ПВ", rewards: &[Resource { kind: 1, amount: 18 }, Pp(20.0)] },
        FocusDef { idx: 27, days: 50, prereq: Some(26), col: 4, row:  3, title: "Бокситы Венгрии", hint: "+16 АЛ · +20 ПВ", rewards: &[Resource { kind: 5, amount: 16 }, Pp(20.0)] },
        FocusDef { idx: 28, days: 55, prereq: Some(27), col: 4, row:  4, title: "Венская академия", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ImproveEconSpirit, Pp(15.0)] },
        FocusDef { idx: 29, days: 45, prereq: Some(28), col: 4, row:  5, title: "Дунайская торговля", hint: "+30 ПВ · +5% стаб.", rewards: &[Pp(30.0), Stab(5.0)] },
        FocusDef { idx: 30, days: 50, prereq: Some(29), col: 4, row:  6, title: "Карпатский вольфрам", hint: "+16 КЧ · +12 ВЛ", rewards: &[Resource { kind: 3, amount: 16 }, Resource { kind: 4, amount: 12 }] },
        FocusDef { idx: 31, days: 50, prereq: Some(30), col: 4, row:  7, title: "Заводы Шкода", hint: "+200 винт. · +50 арт.", rewards: &[Rifles(200.0), Artillery(50.0)] },
        FocusDef { idx: 32, days: 55, prereq: Some(31), col: 4, row:  8, title: "Железн. узел Праги", hint: "+35 ПВ · +6% стаб.", rewards: &[Pp(35.0), Stab(6.0)] },
        FocusDef { idx: 33, days: 60, prereq: Some(32), col: 4, row:  9, title: "Пражский политех", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ImproveEconSpirit, ArmyXp(15.0)] },
        FocusDef { idx: 34, days: 35, prereq: None    , col: 5, row:  0, title: "Реформа Конрада", hint: "+220 винт. · +15 опыт", rewards: &[Rifles(220.0), ArmyXp(15.0)] },
        FocusDef { idx: 35, days: 40, prereq: Some(34), col: 5, row:  1, title: "Винтовки Манлихера", hint: "+260 винт. · +10 опыт", rewards: &[Rifles(260.0), ArmyXp(10.0)] },
        FocusDef { idx: 36, days: 45, prereq: Some(35), col: 5, row:  2, title: "Мортиры 305мм", hint: "+75 арт. · +15 опыт", rewards: &[Artillery(75.0), ArmyXp(15.0)] },
        FocusDef { idx: 37, days: 45, prereq: Some(36), col: 5, row:  3, title: "Альпийские стрелки", hint: "+20 опыт · +5% ВП", rewards: &[ArmyXp(20.0), WarSup(5.0)] },
        FocusDef { idx: 38, days: 45, prereq: Some(37), col: 5, row:  4, title: "Гонвед и Ландвер", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 39, days: 50, prereq: Some(38), col: 5, row:  5, title: "Крепость Перемышль", hint: "+90 арт. · +15 опыт", rewards: &[ImproveArmySpirit, Artillery(90.0), ArmyXp(15.0)] },
        FocusDef { idx: 40, days: 50, prereq: Some(39), col: 5, row:  6, title: "Тирольская оборона", hint: "+240 винт. · +15 опыт", rewards: &[Rifles(240.0), ArmyXp(15.0)] },
        FocusDef { idx: 41, days: 50, prereq: Some(40), col: 5, row:  7, title: "Единый штаб k.u.k.", hint: "+25 опыт · +6% стаб.", rewards: &[ArmyXp(25.0), Stab(6.0)] },
        FocusDef { idx: 42, days: 50, prereq: Some(41), col: 5, row:  8, title: "Бронепоезда Галиции", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 43, days: 55, prereq: Some(42), col: 5, row:  9, title: "Ударный кулак", hint: "+30 опыт · +60 арт.", rewards: &[ArmyXp(30.0), Artillery(60.0)] },
        FocusDef { idx: 44, days: 55, prereq: Some(43), col: 5, row: 10, title: "Карпатские егеря", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 45, days: 60, prereq: Some(44), col: 5, row: 11, title: "Железная стена", hint: "+40 опыт · +8% ВП", rewards: &[ImproveArmySpirit, ArmyXp(40.0), WarSup(8.0)] },
        FocusDef { idx: 46, days: 40, prereq: None    , col: 6, row:  0, title: "База Пола", hint: "+20 опыт · +25 ПВ", rewards: &[ArmyXp(20.0), Pp(25.0)] },
        FocusDef { idx: 47, days: 45, prereq: Some(46), col: 6, row:  1, title: "Верфи Триеста", hint: "+14 ЖЛ · +20 опыт", rewards: &[Resource { kind: 2, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 48, days: 45, prereq: Some(47), col: 6, row:  2, title: "Класс Тегеттхофф", hint: "+25 опыт · +5% ВП", rewards: &[ArmyXp(25.0), WarSup(5.0)] },
        FocusDef { idx: 49, days: 50, prereq: Some(48), col: 6, row:  3, title: "Оборона Адриатики", hint: "+30 опыт · +25 ПВ", rewards: &[ArmyXp(30.0), Pp(25.0)] },
        FocusDef { idx: 50, days: 50, prereq: Some(49), col: 6, row:  4, title: "Подлодки SM U", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 51, days: 55, prereq: Some(50), col: 6, row:  5, title: "Дунайская флотилия", hint: "+35 опыт · +30 ПВ", rewards: &[ArmyXp(35.0), Pp(30.0)] },
        FocusDef { idx: 52, days: 40, prereq: None    , col: 7, row:  0, title: "Импер. авиапарк", hint: "+15 опыт · +20 ПВ", rewards: &[ArmyXp(15.0), Pp(20.0)] },
        FocusDef { idx: 53, days: 45, prereq: Some(52), col: 7, row:  1, title: "Заводы Лонер", hint: "+14 АЛ · +20 опыт", rewards: &[Resource { kind: 5, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 54, days: 50, prereq: Some(53), col: 7, row:  2, title: "Горная разведка", hint: "+25 опыт · +6% ВП", rewards: &[ArmyXp(25.0), WarSup(6.0)] },
        FocusDef { idx: 55, days: 55, prereq: Some(54), col: 7, row:  3, title: "Luftfahrtruppen", hint: "+35 опыт · +30 ПВ", rewards: &[ArmyXp(35.0), Pp(30.0)] },
    ];
    static FRA: [FocusDef; FOCUS_COUNT] = [
        FocusDef { idx:  0, days: 35, prereq: None    , col: 0, row:  0, title: "Аксьон Франсез", hint: "+8% МОН · +25 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(25.0)] },
        FocusDef { idx:  1, days: 45, prereq: Some(0) , col: 0, row:  1, title: "Союз роялистов", hint: "+6% стаб. · +25 ПВ", rewards: &[Stab(6.0), Pp(25.0)] },
        FocusDef { idx:  2, days: 45, prereq: Some(1) , col: 0, row:  2, title: "Слово маршалов", hint: "+8% МОН · +30 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(30.0)] },
        FocusDef { idx:  3, days: 50, prereq: Some(2) , col: 0, row:  3, title: "Реставрация короны", hint: "+6% ВП · +35 ПВ", rewards: &[WarSup(6.0), Pp(35.0)] },
        FocusDef { idx:  4, days: 50, prereq: Some(3) , col: 0, row:  4, title: "Католический пакт", hint: "+8% стаб. · +5% ВП", rewards: &[Stab(8.0), WarSup(5.0)] },
        FocusDef { idx:  5, days: 55, prereq: Some(4) , col: 0, row:  5, title: "Королевство Франция", hint: "+10% стаб. · +40 ПВ", rewards: &[Stab(10.0), Pp(40.0)] },
        FocusDef { idx:  6, days: 35, prereq: None    , col: 1, row:  0, title: "Священный союз", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  7, days: 45, prereq: Some(6) , col: 1, row:  1, title: "Третья республика", hint: "+10% ДЕМ · +5% стаб.", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, Stab(5.0)] },
        FocusDef { idx:  8, days: 45, prereq: Some(7) , col: 1, row:  2, title: "Единство палат", hint: "+8% ДЕМ · +30 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(30.0)] },
        FocusDef { idx:  9, days: 50, prereq: Some(8) , col: 1, row:  3, title: "Укрепить Антанту", hint: "+6% стаб. · +25 ПВ", rewards: &[Stab(6.0), Pp(25.0)] },
        FocusDef { idx: 10, days: 50, prereq: Some(9) , col: 1, row:  4, title: "Колониальный совет", hint: "+10% ДЕМ · +5% ВП", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, WarSup(5.0)] },
        FocusDef { idx: 11, days: 55, prereq: Some(10), col: 1, row:  5, title: "Воля Республики", hint: "+12% стаб. · +40 ПВ", rewards: &[Stab(12.0), Pp(40.0)] },
        FocusDef { idx: 12, days: 35, prereq: None    , col: 2, row:  0, title: "Наследие Коммуны", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 13, days: 45, prereq: Some(12), col: 2, row:  1, title: "Стачки Лиона", hint: "+10% КОМ · +5% ВП", rewards: &[PartyPop { ideo: 2, delta: 10.0 }, WarSup(5.0)] },
        FocusDef { idx: 14, days: 45, prereq: Some(13), col: 2, row:  2, title: "Красная гвардия", hint: "+10% КОМ · +150 винт.", rewards: &[PartyPop { ideo: 2, delta: 10.0 }, Rifles(150.0)] },
        FocusDef { idx: 15, days: 50, prereq: Some(14), col: 2, row:  3, title: "Фронт рабочих", hint: "+10% КОМ · +30 ПВ", rewards: &[PartyPop { ideo: 2, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx: 16, days: 50, prereq: Some(15), col: 2, row:  4, title: "Национализация", hint: "+8% ВП · +20 опыт", rewards: &[WarSup(8.0), ArmyXp(20.0)] },
        FocusDef { idx: 17, days: 55, prereq: Some(16), col: 2, row:  5, title: "Соц. Республика", hint: "+10% стаб. · +40 ПВ", rewards: &[Stab(10.0), Pp(40.0)] },
        FocusDef { idx: 18, days: 35, prereq: None    , col: 3, row:  0, title: "Лига патриотов", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 19, days: 45, prereq: Some(18), col: 3, row:  1, title: "Реваншизм", hint: "+10% НАЦ · +7% ВП", rewards: &[PartyPop { ideo: 3, delta: 10.0 }, WarSup(7.0)] },
        FocusDef { idx: 20, days: 45, prereq: Some(19), col: 3, row:  2, title: "Память об Эльзасе", hint: "+10% НАЦ · +20 опыт", rewards: &[PartyPop { ideo: 3, delta: 10.0 }, ArmyXp(20.0)] },
        FocusDef { idx: 21, days: 50, prereq: Some(20), col: 3, row:  3, title: "Стальная Франция", hint: "+180 винт. · +40 арт.", rewards: &[Rifles(180.0), Artillery(40.0)] },
        FocusDef { idx: 22, days: 50, prereq: Some(21), col: 3, row:  4, title: "Нац. диктатура", hint: "+10% НАЦ · +8% ВП", rewards: &[PartyPop { ideo: 3, delta: 10.0 }, WarSup(8.0)] },
        FocusDef { idx: 23, days: 55, prereq: Some(22), col: 3, row:  5, title: "Великая Нация", hint: "+10% ВП · +40 ПВ", rewards: &[WarSup(10.0), Pp(40.0)] },
        FocusDef { idx: 24, days: 40, prereq: None    , col: 4, row:  0, title: "Бокситы Прованса", hint: "+18 УГ · +12 ЖЛ", rewards: &[Resource { kind: 0, amount: 18 }, Resource { kind: 2, amount: 12 }] },
        FocusDef { idx: 25, days: 45, prereq: Some(24), col: 4, row:  1, title: "Железо Лотарингии", hint: "+16 ЖЛ · +14 УГ", rewards: &[Resource { kind: 2, amount: 16 }, Resource { kind: 0, amount: 14 }] },
        FocusDef { idx: 26, days: 45, prereq: Some(25), col: 4, row:  2, title: "Уголь Па-де-Кале", hint: "+18 НФ · +20 ПВ", rewards: &[Resource { kind: 1, amount: 18 }, Pp(20.0)] },
        FocusDef { idx: 27, days: 50, prereq: Some(26), col: 4, row:  3, title: "Заводы Рено", hint: "+16 АЛ · +20 ПВ", rewards: &[Resource { kind: 5, amount: 16 }, Pp(20.0)] },
        FocusDef { idx: 28, days: 55, prereq: Some(27), col: 4, row:  4, title: "Сорбонна и наука", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ImproveEconSpirit, Pp(15.0)] },
        FocusDef { idx: 29, days: 45, prereq: Some(28), col: 4, row:  5, title: "Парижские арсеналы", hint: "+30 ПВ · +5% стаб.", rewards: &[Pp(30.0), Stab(5.0)] },
        FocusDef { idx: 30, days: 50, prereq: Some(29), col: 4, row:  6, title: "Каучук Индокитая", hint: "+16 КЧ · +12 ВЛ", rewards: &[Resource { kind: 3, amount: 16 }, Resource { kind: 4, amount: 12 }] },
        FocusDef { idx: 31, days: 50, prereq: Some(30), col: 4, row:  7, title: "Заводы Шнейдер", hint: "+200 винт. · +50 арт.", rewards: &[Rifles(200.0), Artillery(50.0)] },
        FocusDef { idx: 32, days: 55, prereq: Some(31), col: 4, row:  8, title: "Лионский шёлк", hint: "+35 ПВ · +6% стаб.", rewards: &[Pp(35.0), Stab(6.0)] },
        FocusDef { idx: 33, days: 60, prereq: Some(32), col: 4, row:  9, title: "Политехникум", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ImproveEconSpirit, ArmyXp(15.0)] },
        FocusDef { idx: 34, days: 35, prereq: None    , col: 5, row:  0, title: "Закон о 3 годах", hint: "+220 винт. · +15 опыт", rewards: &[Rifles(220.0), ArmyXp(15.0)] },
        FocusDef { idx: 35, days: 40, prereq: Some(34), col: 5, row:  1, title: "Пушки 75мм", hint: "+260 винт. · +10 опыт", rewards: &[Rifles(260.0), ArmyXp(10.0)] },
        FocusDef { idx: 36, days: 45, prereq: Some(35), col: 5, row:  2, title: "Винтовка Лебеля", hint: "+75 арт. · +15 опыт", rewards: &[Artillery(75.0), ArmyXp(15.0)] },
        FocusDef { idx: 37, days: 45, prereq: Some(36), col: 5, row:  3, title: "План XVII", hint: "+20 опыт · +5% ВП", rewards: &[ArmyXp(20.0), WarSup(5.0)] },
        FocusDef { idx: 38, days: 45, prereq: Some(37), col: 5, row:  4, title: "Укрепления Вердена", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 39, days: 50, prereq: Some(38), col: 5, row:  5, title: "Иностранный легион", hint: "+90 арт. · +15 опыт", rewards: &[ImproveArmySpirit, Artillery(90.0), ArmyXp(15.0)] },
        FocusDef { idx: 40, days: 50, prereq: Some(39), col: 5, row:  6, title: "Тактика Фоша", hint: "+240 винт. · +15 опыт", rewards: &[Rifles(240.0), ArmyXp(15.0)] },
        FocusDef { idx: 41, days: 50, prereq: Some(40), col: 5, row:  7, title: "Танки Рено FT", hint: "+25 опыт · +6% стаб.", rewards: &[ArmyXp(25.0), Stab(6.0)] },
        FocusDef { idx: 42, days: 50, prereq: Some(41), col: 5, row:  8, title: "Тяжёлая артиллерия", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 43, days: 55, prereq: Some(42), col: 5, row:  9, title: "Огневой вал", hint: "+30 опыт · +60 арт.", rewards: &[ArmyXp(30.0), Artillery(60.0)] },
        FocusDef { idx: 44, days: 55, prereq: Some(43), col: 5, row: 10, title: "Бронекулак", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 45, days: 60, prereq: Some(44), col: 5, row: 11, title: "Победа на Марне", hint: "+40 опыт · +8% ВП", rewards: &[ImproveArmySpirit, ArmyXp(40.0), WarSup(8.0)] },
        FocusDef { idx: 46, days: 40, prereq: None    , col: 6, row:  0, title: "Флот Средиземноморья", hint: "+20 опыт · +25 ПВ", rewards: &[ArmyXp(20.0), Pp(25.0)] },
        FocusDef { idx: 47, days: 45, prereq: Some(46), col: 6, row:  1, title: "База Тулон", hint: "+14 ЖЛ · +20 опыт", rewards: &[Resource { kind: 2, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 48, days: 45, prereq: Some(47), col: 6, row:  2, title: "Линкоры Курбэ", hint: "+25 опыт · +5% ВП", rewards: &[ArmyXp(25.0), WarSup(5.0)] },
        FocusDef { idx: 49, days: 50, prereq: Some(48), col: 6, row:  3, title: "Конвои Атлантики", hint: "+30 опыт · +25 ПВ", rewards: &[ArmyXp(30.0), Pp(25.0)] },
        FocusDef { idx: 50, days: 50, prereq: Some(49), col: 6, row:  4, title: "Атлантические мины", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 51, days: 55, prereq: Some(50), col: 6, row:  5, title: "Эскортные эсминцы", hint: "+35 опыт · +30 ПВ", rewards: &[ArmyXp(35.0), Pp(30.0)] },
        FocusDef { idx: 52, days: 40, prereq: None    , col: 7, row:  0, title: "Школа Блерио", hint: "+15 опыт · +20 ПВ", rewards: &[ArmyXp(15.0), Pp(20.0)] },
        FocusDef { idx: 53, days: 45, prereq: Some(52), col: 7, row:  1, title: "Заводы СПАД", hint: "+14 АЛ · +20 опыт", rewards: &[Resource { kind: 5, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 54, days: 50, prereq: Some(53), col: 7, row:  2, title: "Истребители Ньюпор", hint: "+25 опыт · +6% ВП", rewards: &[ArmyXp(25.0), WarSup(6.0)] },
        FocusDef { idx: 55, days: 55, prereq: Some(54), col: 7, row:  3, title: "Aéronautique", hint: "+35 опыт · +30 ПВ", rewards: &[ArmyXp(35.0), Pp(30.0)] },
    ];
    static BRI: [FocusDef; FOCUS_COUNT] = [
        FocusDef { idx:  0, days: 35, prereq: None    , col: 0, row:  0, title: "Закон о парламенте", hint: "+8% МОН · +25 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(25.0)] },
        FocusDef { idx:  1, days: 45, prereq: Some(0) , col: 0, row:  1, title: "Имперская конфер.", hint: "+6% стаб. · +25 ПВ", rewards: &[Stab(6.0), Pp(25.0)] },
        FocusDef { idx:  2, days: 45, prereq: Some(1) , col: 0, row:  2, title: "Связь с доминионами", hint: "+8% МОН · +30 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(30.0)] },
        FocusDef { idx:  3, days: 50, prereq: Some(2) , col: 0, row:  3, title: "Колониальная служба", hint: "+6% ВП · +35 ПВ", rewards: &[WarSup(6.0), Pp(35.0)] },
        FocusDef { idx:  4, days: 50, prereq: Some(3) , col: 0, row:  4, title: "Индийский совет", hint: "+8% стаб. · +5% ВП", rewards: &[Stab(8.0), WarSup(5.0)] },
        FocusDef { idx:  5, days: 55, prereq: Some(4) , col: 0, row:  5, title: "Владычица морей", hint: "+10% стаб. · +40 ПВ", rewards: &[Stab(10.0), Pp(40.0)] },
        FocusDef { idx:  6, days: 35, prereq: None    , col: 1, row:  0, title: "Либеральн. реформа", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  7, days: 45, prereq: Some(6) , col: 1, row:  1, title: "Союз лейбористов", hint: "+10% ДЕМ · +5% стаб.", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, Stab(5.0)] },
        FocusDef { idx:  8, days: 45, prereq: Some(7) , col: 1, row:  2, title: "Гомруль Ирландии", hint: "+8% ДЕМ · +30 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(30.0)] },
        FocusDef { idx:  9, days: 50, prereq: Some(8) , col: 1, row:  3, title: "Открытые рынки", hint: "+6% стаб. · +25 ПВ", rewards: &[Stab(6.0), Pp(25.0)] },
        FocusDef { idx: 10, days: 50, prereq: Some(9) , col: 1, row:  4, title: "Всеобщее право", hint: "+10% ДЕМ · +5% ВП", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, WarSup(5.0)] },
        FocusDef { idx: 11, days: 55, prereq: Some(10), col: 1, row:  5, title: "Народная Империя", hint: "+12% стаб. · +40 ПВ", rewards: &[Stab(12.0), Pp(40.0)] },
        FocusDef { idx: 12, days: 35, prereq: None    , col: 2, row:  0, title: "Британск. соцпартия", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 13, days: 45, prereq: Some(12), col: 2, row:  1, title: "Стачки шахтёров", hint: "+10% КОМ · +5% ВП", rewards: &[PartyPop { ideo: 2, delta: 10.0 }, WarSup(5.0)] },
        FocusDef { idx: 14, days: 45, prereq: Some(13), col: 2, row:  2, title: "Советы Уэльса", hint: "+10% КОМ · +150 винт.", rewards: &[PartyPop { ideo: 2, delta: 10.0 }, Rifles(150.0)] },
        FocusDef { idx: 15, days: 50, prereq: Some(14), col: 2, row:  3, title: "Красная Британия", hint: "+10% КОМ · +30 ПВ", rewards: &[PartyPop { ideo: 2, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx: 16, days: 50, prereq: Some(15), col: 2, row:  4, title: "Общие заводы", hint: "+8% ВП · +20 опыт", rewards: &[WarSup(8.0), ArmyXp(20.0)] },
        FocusDef { idx: 17, days: 55, prereq: Some(16), col: 2, row:  5, title: "Союз Коммун", hint: "+10% стаб. · +40 ПВ", rewards: &[Stab(10.0), Pp(40.0)] },
        FocusDef { idx: 18, days: 35, prereq: None    , col: 3, row:  0, title: "Имперская лига", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 19, days: 45, prereq: Some(18), col: 3, row:  1, title: "Железный флот", hint: "+10% НАЦ · +7% ВП", rewards: &[PartyPop { ideo: 3, delta: 10.0 }, WarSup(7.0)] },
        FocusDef { idx: 20, days: 45, prereq: Some(19), col: 3, row:  2, title: "Английская воля", hint: "+10% НАЦ · +20 опыт", rewards: &[PartyPop { ideo: 3, delta: 10.0 }, ArmyXp(20.0)] },
        FocusDef { idx: 21, days: 50, prereq: Some(20), col: 3, row:  3, title: "Защита колоний", hint: "+180 винт. · +40 арт.", rewards: &[Rifles(180.0), Artillery(40.0)] },
        FocusDef { idx: 22, days: 50, prereq: Some(21), col: 3, row:  4, title: "Жёсткий кабинет", hint: "+10% НАЦ · +8% ВП", rewards: &[PartyPop { ideo: 3, delta: 10.0 }, WarSup(8.0)] },
        FocusDef { idx: 23, days: 55, prereq: Some(22), col: 3, row:  5, title: "Правит Британия", hint: "+10% ВП · +40 ПВ", rewards: &[WarSup(10.0), Pp(40.0)] },
        FocusDef { idx: 24, days: 40, prereq: None    , col: 4, row:  0, title: "Уголь Уэльса", hint: "+18 УГ · +12 ЖЛ", rewards: &[Resource { kind: 0, amount: 18 }, Resource { kind: 2, amount: 12 }] },
        FocusDef { idx: 25, days: 45, prereq: Some(24), col: 4, row:  1, title: "Сталь Шеффилда", hint: "+16 ЖЛ · +14 УГ", rewards: &[Resource { kind: 2, amount: 16 }, Resource { kind: 0, amount: 14 }] },
        FocusDef { idx: 26, days: 45, prereq: Some(25), col: 4, row:  2, title: "Нефть Персии", hint: "+18 НФ · +20 ПВ", rewards: &[Resource { kind: 1, amount: 18 }, Pp(20.0)] },
        FocusDef { idx: 27, days: 50, prereq: Some(26), col: 4, row:  3, title: "Алюминий Шотландии", hint: "+16 АЛ · +20 ПВ", rewards: &[Resource { kind: 5, amount: 16 }, Pp(20.0)] },
        FocusDef { idx: 28, days: 55, prereq: Some(27), col: 4, row:  4, title: "Оксфордский совет", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ImproveEconSpirit, Pp(15.0)] },
        FocusDef { idx: 29, days: 45, prereq: Some(28), col: 4, row:  5, title: "Лондонский Сити", hint: "+30 ПВ · +5% стаб.", rewards: &[Pp(30.0), Stab(5.0)] },
        FocusDef { idx: 30, days: 50, prereq: Some(29), col: 4, row:  6, title: "Каучук Малайи", hint: "+16 КЧ · +12 ВЛ", rewards: &[Resource { kind: 3, amount: 16 }, Resource { kind: 4, amount: 12 }] },
        FocusDef { idx: 31, days: 50, prereq: Some(30), col: 4, row:  7, title: "Заводы Виккерс", hint: "+200 винт. · +50 арт.", rewards: &[Rifles(200.0), Artillery(50.0)] },
        FocusDef { idx: 32, days: 55, prereq: Some(31), col: 4, row:  8, title: "Вольфрам Бирмы", hint: "+35 ПВ · +6% стаб.", rewards: &[Pp(35.0), Stab(6.0)] },
        FocusDef { idx: 33, days: 60, prereq: Some(32), col: 4, row:  9, title: "Кембридж и наука", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ImproveEconSpirit, ArmyXp(15.0)] },
        FocusDef { idx: 34, days: 35, prereq: None    , col: 5, row:  0, title: "Экспед. силы BEF", hint: "+220 винт. · +15 опыт", rewards: &[Rifles(220.0), ArmyXp(15.0)] },
        FocusDef { idx: 35, days: 40, prereq: Some(34), col: 5, row:  1, title: "Винтовки Ли-Энфилд", hint: "+260 винт. · +10 опыт", rewards: &[Rifles(260.0), ArmyXp(10.0)] },
        FocusDef { idx: 36, days: 45, prereq: Some(35), col: 5, row:  2, title: "Пулемёты Виккерс", hint: "+75 арт. · +15 опыт", rewards: &[Artillery(75.0), ArmyXp(15.0)] },
        FocusDef { idx: 37, days: 45, prereq: Some(36), col: 5, row:  3, title: "Территор. армия", hint: "+20 опыт · +5% ВП", rewards: &[ArmyXp(20.0), WarSup(5.0)] },
        FocusDef { idx: 38, days: 45, prereq: Some(37), col: 5, row:  4, title: "Корпуса ANZAC", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 39, days: 50, prereq: Some(38), col: 5, row:  5, title: "Реформы Холдейна", hint: "+90 арт. · +15 опыт", rewards: &[ImproveArmySpirit, Artillery(90.0), ArmyXp(15.0)] },
        FocusDef { idx: 40, days: 50, prereq: Some(39), col: 5, row:  6, title: "Комитет кораблей", hint: "+240 винт. · +15 опыт", rewards: &[Rifles(240.0), ArmyXp(15.0)] },
        FocusDef { idx: 41, days: 50, prereq: Some(40), col: 5, row:  7, title: "Танки Mark I", hint: "+25 опыт · +6% стаб.", rewards: &[ArmyXp(25.0), Stab(6.0)] },
        FocusDef { idx: 42, days: 50, prereq: Some(41), col: 5, row:  8, title: "Артиллерия Соммы", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 43, days: 55, prereq: Some(42), col: 5, row:  9, title: "Закон о призыве", hint: "+30 опыт · +60 арт.", rewards: &[ArmyXp(30.0), Artillery(60.0)] },
        FocusDef { idx: 44, days: 55, prereq: Some(43), col: 5, row: 10, title: "Канадский корпус", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 45, days: 60, prereq: Some(44), col: 5, row: 11, title: "Наступление 100 дней", hint: "+40 опыт · +8% ВП", rewards: &[ImproveArmySpirit, ArmyXp(40.0), WarSup(8.0)] },
        FocusDef { idx: 46, days: 40, prereq: None    , col: 6, row:  0, title: "Морской закон 1910", hint: "+20 опыт · +25 ПВ", rewards: &[ArmyXp(20.0), Pp(25.0)] },
        FocusDef { idx: 47, days: 45, prereq: Some(46), col: 6, row:  1, title: "Гранд-Флит", hint: "+14 ЖЛ · +20 опыт", rewards: &[Resource { kind: 2, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 48, days: 45, prereq: Some(47), col: 6, row:  2, title: "Верфи Клайда", hint: "+25 опыт · +5% ВП", rewards: &[ArmyXp(25.0), WarSup(5.0)] },
        FocusDef { idx: 49, days: 50, prereq: Some(48), col: 6, row:  3, title: "Супердредноуты", hint: "+30 опыт · +25 ПВ", rewards: &[ArmyXp(30.0), Pp(25.0)] },
        FocusDef { idx: 50, days: 50, prereq: Some(49), col: 6, row:  4, title: "Блокада Сев. моря", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 51, days: 55, prereq: Some(50), col: 6, row:  5, title: "Система конвоев", hint: "+35 опыт · +30 ПВ", rewards: &[ArmyXp(35.0), Pp(30.0)] },
        FocusDef { idx: 52, days: 40, prereq: None    , col: 7, row:  0, title: "Лётный корпус RFC", hint: "+15 опыт · +20 ПВ", rewards: &[ArmyXp(15.0), Pp(20.0)] },
        FocusDef { idx: 53, days: 45, prereq: Some(52), col: 7, row:  1, title: "Заводы Сопвич", hint: "+14 АЛ · +20 опыт", rewards: &[Resource { kind: 5, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 54, days: 50, prereq: Some(53), col: 7, row:  2, title: "Морская ав. RNAS", hint: "+25 опыт · +6% ВП", rewards: &[ArmyXp(25.0), WarSup(6.0)] },
        FocusDef { idx: 55, days: 55, prereq: Some(54), col: 7, row:  3, title: "Создание RAF", hint: "+35 опыт · +30 ПВ", rewards: &[ArmyXp(35.0), Pp(30.0)] },
    ];
    static OTT: [FocusDef; FOCUS_COUNT] = [
        FocusDef { idx:  0, days: 35, prereq: None    , col: 0, row:  0, title: "Власть Султана", hint: "+8% МОН · +25 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(25.0)] },
        FocusDef { idx:  1, days: 45, prereq: Some(0) , col: 0, row:  1, title: "Халифат и единство", hint: "+6% стаб. · +25 ПВ", rewards: &[Stab(6.0), Pp(25.0)] },
        FocusDef { idx:  2, days: 45, prereq: Some(1) , col: 0, row:  2, title: "Двор Топкапы", hint: "+8% МОН · +30 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(30.0)] },
        FocusDef { idx:  3, days: 50, prereq: Some(2) , col: 0, row:  3, title: "Поддержка улемов", hint: "+6% ВП · +35 ПВ", rewards: &[WarSup(6.0), Pp(35.0)] },
        FocusDef { idx:  4, days: 50, prereq: Some(3) , col: 0, row:  4, title: "Традиции империи", hint: "+8% стаб. · +5% ВП", rewards: &[Stab(8.0), WarSup(5.0)] },
        FocusDef { idx:  5, days: 55, prereq: Some(4) , col: 0, row:  5, title: "Великий Халифат", hint: "+10% стаб. · +40 ПВ", rewards: &[Stab(10.0), Pp(40.0)] },
        FocusDef { idx:  6, days: 35, prereq: None    , col: 1, row:  0, title: "Парламент Порты", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  7, days: 45, prereq: Some(6) , col: 1, row:  1, title: "Либеральн. союз", hint: "+10% ДЕМ · +5% стаб.", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, Stab(5.0)] },
        FocusDef { idx:  8, days: 45, prereq: Some(7) , col: 1, row:  2, title: "Равенство народов", hint: "+8% ДЕМ · +30 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(30.0)] },
        FocusDef { idx:  9, days: 50, prereq: Some(8) , col: 1, row:  3, title: "Реформа вилайетов", hint: "+6% стаб. · +25 ПВ", rewards: &[Stab(6.0), Pp(25.0)] },
        FocusDef { idx: 10, days: 50, prereq: Some(9) , col: 1, row:  4, title: "Торговая свобода", hint: "+10% ДЕМ · +5% ВП", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, WarSup(5.0)] },
        FocusDef { idx: 11, days: 55, prereq: Some(10), col: 1, row:  5, title: "Конституц. Порта", hint: "+12% стаб. · +40 ПВ", rewards: &[Stab(12.0), Pp(40.0)] },
        FocusDef { idx: 12, days: 35, prereq: None    , col: 2, row:  0, title: "Кружок рабочих", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 13, days: 45, prereq: Some(12), col: 2, row:  1, title: "Стачки Измира", hint: "+10% КОМ · +5% ВП", rewards: &[PartyPop { ideo: 2, delta: 10.0 }, WarSup(5.0)] },
        FocusDef { idx: 14, days: 45, prereq: Some(13), col: 2, row:  2, title: "Советы Анатолии", hint: "+10% КОМ · +150 винт.", rewards: &[PartyPop { ideo: 2, delta: 10.0 }, Rifles(150.0)] },
        FocusDef { idx: 15, days: 50, prereq: Some(14), col: 2, row:  3, title: "Народный фронт", hint: "+10% КОМ · +30 ПВ", rewards: &[PartyPop { ideo: 2, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx: 16, days: 50, prereq: Some(15), col: 2, row:  4, title: "Земля крестьянам", hint: "+8% ВП · +20 опыт", rewards: &[WarSup(8.0), ArmyXp(20.0)] },
        FocusDef { idx: 17, days: 55, prereq: Some(16), col: 2, row:  5, title: "Соц. Анатолия", hint: "+10% стаб. · +40 ПВ", rewards: &[Stab(10.0), Pp(40.0)] },
        FocusDef { idx: 18, days: 35, prereq: None    , col: 3, row:  0, title: "Младотурки", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 19, days: 45, prereq: Some(18), col: 3, row:  1, title: "Курс Энвер-паши", hint: "+10% НАЦ · +7% ВП", rewards: &[PartyPop { ideo: 3, delta: 10.0 }, WarSup(7.0)] },
        FocusDef { idx: 20, days: 45, prereq: Some(19), col: 3, row:  2, title: "Османизм", hint: "+10% НАЦ · +20 опыт", rewards: &[PartyPop { ideo: 3, delta: 10.0 }, ArmyXp(20.0)] },
        FocusDef { idx: 21, days: 50, prereq: Some(20), col: 3, row:  3, title: "Союз с Германией", hint: "+180 винт. · +40 арт.", rewards: &[Rifles(180.0), Artillery(40.0)] },
        FocusDef { idx: 22, days: 50, prereq: Some(21), col: 3, row:  4, title: "Призыв к единству", hint: "+10% НАЦ · +8% ВП", rewards: &[PartyPop { ideo: 3, delta: 10.0 }, WarSup(8.0)] },
        FocusDef { idx: 23, days: 55, prereq: Some(22), col: 3, row:  5, title: "Великий Туран", hint: "+10% ВП · +40 ПВ", rewards: &[WarSup(10.0), Pp(40.0)] },
        FocusDef { idx: 24, days: 40, prereq: None    , col: 4, row:  0, title: "Уголь Зонгулдака", hint: "+18 УГ · +12 ЖЛ", rewards: &[Resource { kind: 0, amount: 18 }, Resource { kind: 2, amount: 12 }] },
        FocusDef { idx: 25, days: 45, prereq: Some(24), col: 4, row:  1, title: "Железо Анатолии", hint: "+16 ЖЛ · +14 УГ", rewards: &[Resource { kind: 2, amount: 16 }, Resource { kind: 0, amount: 14 }] },
        FocusDef { idx: 26, days: 45, prereq: Some(25), col: 4, row:  2, title: "Нефть Мосула", hint: "+18 НФ · +20 ПВ", rewards: &[Resource { kind: 1, amount: 18 }, Pp(20.0)] },
        FocusDef { idx: 27, days: 50, prereq: Some(26), col: 4, row:  3, title: "Багдадская ж/д", hint: "+16 АЛ · +20 ПВ", rewards: &[Resource { kind: 5, amount: 16 }, Pp(20.0)] },
        FocusDef { idx: 28, days: 55, prereq: Some(27), col: 4, row:  4, title: "Универс. Стамбула", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ImproveEconSpirit, Pp(15.0)] },
        FocusDef { idx: 29, days: 45, prereq: Some(28), col: 4, row:  5, title: "Порты Леванта", hint: "+30 ПВ · +5% стаб.", rewards: &[Pp(30.0), Stab(5.0)] },
        FocusDef { idx: 30, days: 50, prereq: Some(29), col: 4, row:  6, title: "Бокситы Тавра", hint: "+16 КЧ · +12 ВЛ", rewards: &[Resource { kind: 3, amount: 16 }, Resource { kind: 4, amount: 12 }] },
        FocusDef { idx: 31, days: 50, prereq: Some(30), col: 4, row:  7, title: "Арсенал Топхане", hint: "+200 винт. · +50 арт.", rewards: &[Rifles(200.0), Artillery(50.0)] },
        FocusDef { idx: 32, days: 55, prereq: Some(31), col: 4, row:  8, title: "Вольфрам М. Азии", hint: "+35 ПВ · +6% стаб.", rewards: &[Pp(35.0), Stab(6.0)] },
        FocusDef { idx: 33, days: 60, prereq: Some(32), col: 4, row:  9, title: "Инженерная школа", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ImproveEconSpirit, ArmyXp(15.0)] },
        FocusDef { idx: 34, days: 35, prereq: None    , col: 5, row:  0, title: "Воен. миссия", hint: "+220 винт. · +15 опыт", rewards: &[Rifles(220.0), ArmyXp(15.0)] },
        FocusDef { idx: 35, days: 40, prereq: Some(34), col: 5, row:  1, title: "Винтовки Маузер", hint: "+260 винт. · +10 опыт", rewards: &[Rifles(260.0), ArmyXp(10.0)] },
        FocusDef { idx: 36, days: 45, prereq: Some(35), col: 5, row:  2, title: "Батареи Дарданелл", hint: "+75 арт. · +15 опыт", rewards: &[Artillery(75.0), ArmyXp(15.0)] },
        FocusDef { idx: 37, days: 45, prereq: Some(36), col: 5, row:  3, title: "Низам-корпуса", hint: "+20 опыт · +5% ВП", rewards: &[ArmyXp(20.0), WarSup(5.0)] },
        FocusDef { idx: 38, days: 45, prereq: Some(37), col: 5, row:  4, title: "Пустынная конница", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 39, days: 50, prereq: Some(38), col: 5, row:  5, title: "Реформа Сандерса", hint: "+90 арт. · +15 опыт", rewards: &[ImproveArmySpirit, Artillery(90.0), ArmyXp(15.0)] },
        FocusDef { idx: 40, days: 50, prereq: Some(39), col: 5, row:  6, title: "Оборона Галлиполи", hint: "+240 винт. · +15 опыт", rewards: &[Rifles(240.0), ArmyXp(15.0)] },
        FocusDef { idx: 41, days: 50, prereq: Some(40), col: 5, row:  7, title: "Кавказский фронт", hint: "+25 опыт · +6% стаб.", rewards: &[ArmyXp(25.0), Stab(6.0)] },
        FocusDef { idx: 42, days: 50, prereq: Some(41), col: 5, row:  8, title: "Полевая артиллерия", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 43, days: 55, prereq: Some(42), col: 5, row:  9, title: "Щит империи", hint: "+30 опыт · +60 арт.", rewards: &[ArmyXp(30.0), Artillery(60.0)] },
        FocusDef { idx: 44, days: 55, prereq: Some(43), col: 5, row: 10, title: "Ударная пехота", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 45, days: 60, prereq: Some(44), col: 5, row: 11, title: "Гвардия Проливов", hint: "+40 опыт · +8% ВП", rewards: &[ImproveArmySpirit, ArmyXp(40.0), WarSup(8.0)] },
        FocusDef { idx: 46, days: 40, prereq: None    , col: 6, row:  0, title: "Доки Золотого Рога", hint: "+20 опыт · +25 ПВ", rewards: &[ArmyXp(20.0), Pp(25.0)] },
        FocusDef { idx: 47, days: 45, prereq: Some(46), col: 6, row:  1, title: "Крейсеры Проливов", hint: "+14 ЖЛ · +20 опыт", rewards: &[Resource { kind: 2, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 48, days: 45, prereq: Some(47), col: 6, row:  2, title: "Закупка дредноутов", hint: "+25 опыт · +5% ВП", rewards: &[ArmyXp(25.0), WarSup(5.0)] },
        FocusDef { idx: 49, days: 50, prereq: Some(48), col: 6, row:  3, title: "Мины Босфора", hint: "+30 опыт · +25 ПВ", rewards: &[ArmyXp(30.0), Pp(25.0)] },
        FocusDef { idx: 50, days: 50, prereq: Some(49), col: 6, row:  4, title: "Защита Эгеи", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 51, days: 55, prereq: Some(50), col: 6, row:  5, title: "Османский флот", hint: "+35 опыт · +30 ПВ", rewards: &[ArmyXp(35.0), Pp(30.0)] },
        FocusDef { idx: 52, days: 40, prereq: None    , col: 7, row:  0, title: "Школа Ешилькёй", hint: "+15 опыт · +20 ПВ", rewards: &[ArmyXp(15.0), Pp(20.0)] },
        FocusDef { idx: 53, days: 45, prereq: Some(52), col: 7, row:  1, title: "Немецк. инструкторы", hint: "+14 АЛ · +20 опыт", rewards: &[Resource { kind: 5, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 54, days: 50, prereq: Some(53), col: 7, row:  2, title: "Разведка Синая", hint: "+25 опыт · +6% ВП", rewards: &[ArmyXp(25.0), WarSup(6.0)] },
        FocusDef { idx: 55, days: 55, prereq: Some(54), col: 7, row:  3, title: "Османская авиация", hint: "+35 опыт · +30 ПВ", rewards: &[ArmyXp(35.0), Pp(30.0)] },
    ];
    static ITA: [FocusDef; FOCUS_COUNT] = [
        FocusDef { idx:  0, days: 35, prereq: None    , col: 0, row:  0, title: "Реформа Джолитти", hint: "+8% МОН · +25 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(25.0)] },
        FocusDef { idx:  1, days: 45, prereq: Some(0) , col: 0, row:  1, title: "Савойский престиж", hint: "+6% стаб. · +25 ПВ", rewards: &[Stab(6.0), Pp(25.0)] },
        FocusDef { idx:  2, days: 45, prereq: Some(1) , col: 0, row:  2, title: "Единство короны", hint: "+8% МОН · +30 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(30.0)] },
        FocusDef { idx:  3, days: 50, prereq: Some(2) , col: 0, row:  3, title: "Кампания в Ливии", hint: "+6% ВП · +35 ПВ", rewards: &[WarSup(6.0), Pp(35.0)] },
        FocusDef { idx:  4, days: 50, prereq: Some(3) , col: 0, row:  4, title: "Средиземномор. курс", hint: "+8% стаб. · +5% ВП", rewards: &[Stab(8.0), WarSup(5.0)] },
        FocusDef { idx:  5, days: 55, prereq: Some(4) , col: 0, row:  5, title: "Империя Савойи", hint: "+10% стаб. · +40 ПВ", rewards: &[Stab(10.0), Pp(40.0)] },
        FocusDef { idx:  6, days: 35, prereq: None    , col: 1, row:  0, title: "Всеобщее право", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  7, days: 45, prereq: Some(6) , col: 1, row:  1, title: "Блок радикалов", hint: "+10% ДЕМ · +5% стаб.", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, Stab(5.0)] },
        FocusDef { idx:  8, days: 45, prereq: Some(7) , col: 1, row:  2, title: "Реформа Юга", hint: "+8% ДЕМ · +30 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(30.0)] },
        FocusDef { idx:  9, days: 50, prereq: Some(8) , col: 1, row:  3, title: "Мирный договор", hint: "+6% стаб. · +25 ПВ", rewards: &[Stab(6.0), Pp(25.0)] },
        FocusDef { idx: 10, days: 50, prereq: Some(9) , col: 1, row:  4, title: "Союз с Антантой", hint: "+10% ДЕМ · +5% ВП", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, WarSup(5.0)] },
        FocusDef { idx: 11, days: 55, prereq: Some(10), col: 1, row:  5, title: "Республика Италии", hint: "+12% стаб. · +40 ПВ", rewards: &[Stab(12.0), Pp(40.0)] },
        FocusDef { idx: 12, days: 35, prereq: None    , col: 2, row:  0, title: "Рабочий Турин", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 13, days: 45, prereq: Some(12), col: 2, row:  1, title: "Красное двухлетие", hint: "+10% КОМ · +5% ВП", rewards: &[PartyPop { ideo: 2, delta: 10.0 }, WarSup(5.0)] },
        FocusDef { idx: 14, days: 45, prereq: Some(13), col: 2, row:  2, title: "Советы Милана", hint: "+10% КОМ · +150 винт.", rewards: &[PartyPop { ideo: 2, delta: 10.0 }, Rifles(150.0)] },
        FocusDef { idx: 15, days: 50, prereq: Some(14), col: 2, row:  3, title: "Поход рабочих", hint: "+10% КОМ · +30 ПВ", rewards: &[PartyPop { ideo: 2, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx: 16, days: 50, prereq: Some(15), col: 2, row:  4, title: "Коллект. заводы", hint: "+8% ВП · +20 опыт", rewards: &[WarSup(8.0), ArmyXp(20.0)] },
        FocusDef { idx: 17, days: 55, prereq: Some(16), col: 2, row:  5, title: "Советская Италия", hint: "+10% стаб. · +40 ПВ", rewards: &[Stab(10.0), Pp(40.0)] },
        FocusDef { idx: 18, days: 35, prereq: None    , col: 3, row:  0, title: "Национал. союз", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 19, days: 45, prereq: Some(18), col: 3, row:  1, title: "Ирредентизм", hint: "+10% НАЦ · +7% ВП", rewards: &[PartyPop { ideo: 3, delta: 10.0 }, WarSup(7.0)] },
        FocusDef { idx: 20, days: 45, prereq: Some(19), col: 3, row:  2, title: "Футуризм и воля", hint: "+10% НАЦ · +20 опыт", rewards: &[PartyPop { ideo: 3, delta: 10.0 }, ArmyXp(20.0)] },
        FocusDef { idx: 21, days: 50, prereq: Some(20), col: 3, row:  3, title: "Марш на Рим", hint: "+180 винт. · +40 арт.", rewards: &[Rifles(180.0), Artillery(40.0)] },
        FocusDef { idx: 22, days: 50, prereq: Some(21), col: 3, row:  4, title: "Корпоративн. путь", hint: "+10% НАЦ · +8% ВП", rewards: &[PartyPop { ideo: 3, delta: 10.0 }, WarSup(8.0)] },
        FocusDef { idx: 23, days: 55, prereq: Some(22), col: 3, row:  5, title: "Mare Nostrum", hint: "+10% ВП · +40 ПВ", rewards: &[WarSup(10.0), Pp(40.0)] },
        FocusDef { idx: 24, days: 40, prereq: None    , col: 4, row:  0, title: "Индустрия Севера", hint: "+18 УГ · +12 ЖЛ", rewards: &[Resource { kind: 0, amount: 18 }, Resource { kind: 2, amount: 12 }] },
        FocusDef { idx: 25, days: 45, prereq: Some(24), col: 4, row:  1, title: "Сталь Терни", hint: "+16 ЖЛ · +14 УГ", rewards: &[Resource { kind: 2, amount: 16 }, Resource { kind: 0, amount: 14 }] },
        FocusDef { idx: 26, days: 45, prereq: Some(25), col: 4, row:  2, title: "Ливийская нефть", hint: "+18 НФ · +20 ПВ", rewards: &[Resource { kind: 1, amount: 18 }, Pp(20.0)] },
        FocusDef { idx: 27, days: 50, prereq: Some(26), col: 4, row:  3, title: "Альпийск. гидро", hint: "+16 АЛ · +20 ПВ", rewards: &[Resource { kind: 5, amount: 16 }, Pp(20.0)] },
        FocusDef { idx: 28, days: 55, prereq: Some(27), col: 4, row:  4, title: "Римская академия", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ImproveEconSpirit, Pp(15.0)] },
        FocusDef { idx: 29, days: 45, prereq: Some(28), col: 4, row:  5, title: "Железн. дороги Юга", hint: "+30 ПВ · +5% стаб.", rewards: &[Pp(30.0), Stab(5.0)] },
        FocusDef { idx: 30, days: 50, prereq: Some(29), col: 4, row:  6, title: "Сардинские рудники", hint: "+16 КЧ · +12 ВЛ", rewards: &[Resource { kind: 3, amount: 16 }, Resource { kind: 4, amount: 12 }] },
        FocusDef { idx: 31, days: 50, prereq: Some(30), col: 4, row:  7, title: "Заводы FIAT", hint: "+200 винт. · +50 арт.", rewards: &[Rifles(200.0), Artillery(50.0)] },
        FocusDef { idx: 32, days: 55, prereq: Some(31), col: 4, row:  8, title: "Вольфрам Калабрии", hint: "+35 ПВ · +6% стаб.", rewards: &[Pp(35.0), Stab(6.0)] },
        FocusDef { idx: 33, days: 60, prereq: Some(32), col: 4, row:  9, title: "Политех Милана", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ImproveEconSpirit, ArmyXp(15.0)] },
        FocusDef { idx: 34, days: 35, prereq: None    , col: 5, row:  0, title: "Берсальеры", hint: "+220 винт. · +15 опыт", rewards: &[Rifles(220.0), ArmyXp(15.0)] },
        FocusDef { idx: 35, days: 40, prereq: Some(34), col: 5, row:  1, title: "Винтовка Каркано", hint: "+260 винт. · +10 опыт", rewards: &[Rifles(260.0), ArmyXp(10.0)] },
        FocusDef { idx: 36, days: 45, prereq: Some(35), col: 5, row:  2, title: "Горная артиллерия", hint: "+75 арт. · +15 опыт", rewards: &[Artillery(75.0), ArmyXp(15.0)] },
        FocusDef { idx: 37, days: 45, prereq: Some(36), col: 5, row:  3, title: "Альпини", hint: "+20 опыт · +5% ВП", rewards: &[ArmyXp(20.0), WarSup(5.0)] },
        FocusDef { idx: 38, days: 45, prereq: Some(37), col: 5, row:  4, title: "Ливийский опыт", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 39, days: 50, prereq: Some(38), col: 5, row:  5, title: "Штаб Кадорны", hint: "+90 арт. · +15 опыт", rewards: &[ImproveArmySpirit, Artillery(90.0), ArmyXp(15.0)] },
        FocusDef { idx: 40, days: 50, prereq: Some(39), col: 5, row:  6, title: "Отряды Ардити", hint: "+240 винт. · +15 опыт", rewards: &[Rifles(240.0), ArmyXp(15.0)] },
        FocusDef { idx: 41, days: 50, prereq: Some(40), col: 5, row:  7, title: "Изонцские позиции", hint: "+25 опыт · +6% стаб.", rewards: &[ArmyXp(25.0), Stab(6.0)] },
        FocusDef { idx: 42, days: 50, prereq: Some(41), col: 5, row:  8, title: "Тяжёлые гаубицы", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 43, days: 55, prereq: Some(42), col: 5, row:  9, title: "Реформа Диаса", hint: "+30 опыт · +60 арт.", rewards: &[ArmyXp(30.0), Artillery(60.0)] },
        FocusDef { idx: 44, days: 55, prereq: Some(43), col: 5, row: 10, title: "Бронемашины Lancia", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 45, days: 60, prereq: Some(44), col: 5, row: 11, title: "Прорыв Витторио", hint: "+40 опыт · +8% ВП", rewards: &[ImproveArmySpirit, ArmyXp(40.0), WarSup(8.0)] },
        FocusDef { idx: 46, days: 40, prereq: None    , col: 6, row:  0, title: "Адриатический флот", hint: "+20 опыт · +25 ПВ", rewards: &[ArmyXp(20.0), Pp(25.0)] },
        FocusDef { idx: 47, days: 45, prereq: Some(46), col: 6, row:  1, title: "Верфи Генуи", hint: "+14 ЖЛ · +20 опыт", rewards: &[Resource { kind: 2, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 48, days: 45, prereq: Some(47), col: 6, row:  2, title: "Данте Алигьери", hint: "+25 опыт · +5% ВП", rewards: &[ArmyXp(25.0), WarSup(5.0)] },
        FocusDef { idx: 49, days: 50, prereq: Some(48), col: 6, row:  3, title: "База Таранто", hint: "+30 опыт · +25 ПВ", rewards: &[ArmyXp(30.0), Pp(25.0)] },
        FocusDef { idx: 50, days: 50, prereq: Some(49), col: 6, row:  4, title: "Катера MAS", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 51, days: 55, prereq: Some(50), col: 6, row:  5, title: "Хозяева Адриатики", hint: "+35 опыт · +30 ПВ", rewards: &[ArmyXp(35.0), Pp(30.0)] },
        FocusDef { idx: 52, days: 40, prereq: None    , col: 7, row:  0, title: "Дирижабли Форланини", hint: "+15 опыт · +20 ПВ", rewards: &[ArmyXp(15.0), Pp(20.0)] },
        FocusDef { idx: 53, days: 45, prereq: Some(52), col: 7, row:  1, title: "Заводы Капрони", hint: "+14 АЛ · +20 опыт", rewards: &[Resource { kind: 5, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 54, days: 50, prereq: Some(53), col: 7, row:  2, title: "Альпийск. разведка", hint: "+25 опыт · +6% ВП", rewards: &[ArmyXp(25.0), WarSup(6.0)] },
        FocusDef { idx: 55, days: 55, prereq: Some(54), col: 7, row:  3, title: "Корпус ВВС Италии", hint: "+35 опыт · +30 ПВ", rewards: &[ArmyXp(35.0), Pp(30.0)] },
    ];
    static USA: [FocusDef; FOCUS_COUNT] = [
        FocusDef { idx:  0, days: 35, prereq: None    , col: 0, row:  0, title: "Сильный президент", hint: "+8% МОН · +25 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(25.0)] },
        FocusDef { idx:  1, days: 45, prereq: Some(0) , col: 0, row:  1, title: "Династия капитала", hint: "+6% стаб. · +25 ПВ", rewards: &[Stab(6.0), Pp(25.0)] },
        FocusDef { idx:  2, days: 45, prereq: Some(1) , col: 0, row:  2, title: "Федеральн. гвардия", hint: "+8% МОН · +30 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(30.0)] },
        FocusDef { idx:  3, days: 50, prereq: Some(2) , col: 0, row:  3, title: "Доктрина Монро", hint: "+6% ВП · +35 ПВ", rewards: &[WarSup(6.0), Pp(35.0)] },
        FocusDef { idx:  4, days: 50, prereq: Some(3) , col: 0, row:  4, title: "Гегемония Запада", hint: "+8% стаб. · +5% ВП", rewards: &[Stab(8.0), WarSup(5.0)] },
        FocusDef { idx:  5, days: 55, prereq: Some(4) , col: 0, row:  5, title: "Американск. корона", hint: "+10% стаб. · +40 ПВ", rewards: &[Stab(10.0), Pp(40.0)] },
        FocusDef { idx:  6, days: 35, prereq: None    , col: 1, row:  0, title: "Прогрессивная эра", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  7, days: 45, prereq: Some(6) , col: 1, row:  1, title: "Федеральн. резерв", hint: "+10% ДЕМ · +5% стаб.", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, Stab(5.0)] },
        FocusDef { idx:  8, days: 45, prereq: Some(7) , col: 1, row:  2, title: "Антитрестов. меры", hint: "+8% ДЕМ · +30 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(30.0)] },
        FocusDef { idx:  9, days: 50, prereq: Some(8) , col: 1, row:  3, title: "Панамский канал", hint: "+6% стаб. · +25 ПВ", rewards: &[Stab(6.0), Pp(25.0)] },
        FocusDef { idx: 10, days: 50, prereq: Some(9) , col: 1, row:  4, title: "Лига свободных", hint: "+10% ДЕМ · +5% ВП", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, WarSup(5.0)] },
        FocusDef { idx: 11, days: 55, prereq: Some(10), col: 1, row:  5, title: "Американский век", hint: "+12% стаб. · +40 ПВ", rewards: &[Stab(12.0), Pp(40.0)] },
        FocusDef { idx: 12, days: 35, prereq: None    , col: 2, row:  0, title: "Союз IWW", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 13, days: 45, prereq: Some(12), col: 2, row:  1, title: "Стачки шахтёров", hint: "+10% КОМ · +5% ВП", rewards: &[PartyPop { ideo: 2, delta: 10.0 }, WarSup(5.0)] },
        FocusDef { idx: 14, days: 45, prereq: Some(13), col: 2, row:  2, title: "Рабочий Чикаго", hint: "+10% КОМ · +150 винт.", rewards: &[PartyPop { ideo: 2, delta: 10.0 }, Rifles(150.0)] },
        FocusDef { idx: 15, days: 50, prereq: Some(14), col: 2, row:  3, title: "Красная Америка", hint: "+10% КОМ · +30 ПВ", rewards: &[PartyPop { ideo: 2, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx: 16, days: 50, prereq: Some(15), col: 2, row:  4, title: "Заводы народу", hint: "+8% ВП · +20 опыт", rewards: &[WarSup(8.0), ArmyXp(20.0)] },
        FocusDef { idx: 17, days: 55, prereq: Some(16), col: 2, row:  5, title: "Союз Штатов Труда", hint: "+10% стаб. · +40 ПВ", rewards: &[Stab(10.0), Pp(40.0)] },
        FocusDef { idx: 18, days: 35, prereq: None    , col: 3, row:  0, title: "Америка превыше", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 19, days: 45, prereq: Some(18), col: 3, row:  1, title: "Милитаризация", hint: "+10% НАЦ · +7% ВП", rewards: &[PartyPop { ideo: 3, delta: 10.0 }, WarSup(7.0)] },
        FocusDef { idx: 20, days: 45, prereq: Some(19), col: 3, row:  2, title: "Стальной орел", hint: "+10% НАЦ · +20 опыт", rewards: &[PartyPop { ideo: 3, delta: 10.0 }, ArmyXp(20.0)] },
        FocusDef { idx: 21, days: 50, prereq: Some(20), col: 3, row:  3, title: "Поход на Мексику", hint: "+180 винт. · +40 арт.", rewards: &[Rifles(180.0), Artillery(40.0)] },
        FocusDef { idx: 22, days: 50, prereq: Some(21), col: 3, row:  4, title: "Тихоок. бастион", hint: "+10% НАЦ · +8% ВП", rewards: &[PartyPop { ideo: 3, delta: 10.0 }, WarSup(8.0)] },
        FocusDef { idx: 23, days: 55, prereq: Some(22), col: 3, row:  5, title: "Новая Империя", hint: "+10% ВП · +40 ПВ", rewards: &[WarSup(10.0), Pp(40.0)] },
        FocusDef { idx: 24, days: 40, prereq: None    , col: 4, row:  0, title: "Пенсильванск. уголь", hint: "+18 УГ · +12 ЖЛ", rewards: &[Resource { kind: 0, amount: 18 }, Resource { kind: 2, amount: 12 }] },
        FocusDef { idx: 25, days: 45, prereq: Some(24), col: 4, row:  1, title: "Трест US Steel", hint: "+16 ЖЛ · +14 УГ", rewards: &[Resource { kind: 2, amount: 16 }, Resource { kind: 0, amount: 14 }] },
        FocusDef { idx: 26, days: 45, prereq: Some(25), col: 4, row:  2, title: "Нефть Техаса", hint: "+18 НФ · +20 ПВ", rewards: &[Resource { kind: 1, amount: 18 }, Pp(20.0)] },
        FocusDef { idx: 27, days: 50, prereq: Some(26), col: 4, row:  3, title: "Алюминий Арканзаса", hint: "+16 АЛ · +20 ПВ", rewards: &[Resource { kind: 5, amount: 16 }, Pp(20.0)] },
        FocusDef { idx: 28, days: 55, prereq: Some(27), col: 4, row:  4, title: "Институт MIT", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ImproveEconSpirit, Pp(15.0)] },
        FocusDef { idx: 29, days: 45, prereq: Some(28), col: 4, row:  5, title: "Панамск. транзит", hint: "+30 ПВ · +5% стаб.", rewards: &[Pp(30.0), Stab(5.0)] },
        FocusDef { idx: 30, days: 50, prereq: Some(29), col: 4, row:  6, title: "Вольфрам Колорадо", hint: "+16 КЧ · +12 ВЛ", rewards: &[Resource { kind: 3, amount: 16 }, Resource { kind: 4, amount: 12 }] },
        FocusDef { idx: 31, days: 50, prereq: Some(30), col: 4, row:  7, title: "Конвейер Форда", hint: "+200 винт. · +50 арт.", rewards: &[Rifles(200.0), Artillery(50.0)] },
        FocusDef { idx: 32, days: 55, prereq: Some(31), col: 4, row:  8, title: "Заводы Бессемера", hint: "+35 ПВ · +6% стаб.", rewards: &[Pp(35.0), Stab(6.0)] },
        FocusDef { idx: 33, days: 60, prereq: Some(32), col: 4, row:  9, title: "Лабор. Эдисона", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ImproveEconSpirit, ArmyXp(15.0)] },
        FocusDef { idx: 34, days: 35, prereq: None    , col: 5, row:  0, title: "Федеральная армия", hint: "+220 винт. · +15 опыт", rewards: &[Rifles(220.0), ArmyXp(15.0)] },
        FocusDef { idx: 35, days: 40, prereq: Some(34), col: 5, row:  1, title: "Спрингфилд M1903", hint: "+260 винт. · +10 опыт", rewards: &[Rifles(260.0), ArmyXp(10.0)] },
        FocusDef { idx: 36, days: 45, prereq: Some(35), col: 5, row:  2, title: "Артиллерия США", hint: "+75 арт. · +15 опыт", rewards: &[Artillery(75.0), ArmyXp(15.0)] },
        FocusDef { idx: 37, days: 45, prereq: Some(36), col: 5, row:  3, title: "Нац. гвардия", hint: "+20 опыт · +5% ВП", rewards: &[ArmyXp(20.0), WarSup(5.0)] },
        FocusDef { idx: 38, days: 45, prereq: Some(37), col: 5, row:  4, title: "Академ. Вест-Пойнт", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 39, days: 50, prereq: Some(38), col: 5, row:  5, title: "Пулемёты Браунинга", hint: "+90 арт. · +15 опыт", rewards: &[ImproveArmySpirit, Artillery(90.0), ArmyXp(15.0)] },
        FocusDef { idx: 40, days: 50, prereq: Some(39), col: 5, row:  6, title: "Морская пехота", hint: "+240 винт. · +15 опыт", rewards: &[Rifles(240.0), ArmyXp(15.0)] },
        FocusDef { idx: 41, days: 50, prereq: Some(40), col: 5, row:  7, title: "Мексиканский опыт", hint: "+25 опыт · +6% стаб.", rewards: &[ArmyXp(25.0), Stab(6.0)] },
        FocusDef { idx: 42, days: 50, prereq: Some(41), col: 5, row:  8, title: "Экспед. корпус AEF", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 43, days: 55, prereq: Some(42), col: 5, row:  9, title: "Логистика Атлантики", hint: "+30 опыт · +60 арт.", rewards: &[ArmyXp(30.0), Artillery(60.0)] },
        FocusDef { idx: 44, days: 55, prereq: Some(43), col: 5, row: 10, title: "Танковый корпус", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 45, days: 60, prereq: Some(44), col: 5, row: 11, title: "Ударный фронт", hint: "+40 опыт · +8% ВП", rewards: &[ImproveArmySpirit, ArmyXp(40.0), WarSup(8.0)] },
        FocusDef { idx: 46, days: 40, prereq: None    , col: 6, row:  0, title: "Великий белый флот", hint: "+20 опыт · +25 ПВ", rewards: &[ArmyXp(20.0), Pp(25.0)] },
        FocusDef { idx: 47, days: 45, prereq: Some(46), col: 6, row:  1, title: "Ньюпорт-Ньюс", hint: "+14 ЖЛ · +20 опыт", rewards: &[Resource { kind: 2, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 48, days: 45, prereq: Some(47), col: 6, row:  2, title: "Линкоры Нью-Йорк", hint: "+25 опыт · +5% ВП", rewards: &[ArmyXp(25.0), WarSup(5.0)] },
        FocusDef { idx: 49, days: 50, prereq: Some(48), col: 6, row:  3, title: "Тихоокеан. флот", hint: "+30 опыт · +25 ПВ", rewards: &[ArmyXp(30.0), Pp(25.0)] },
        FocusDef { idx: 50, days: 50, prereq: Some(49), col: 6, row:  4, title: "Закон о флоте 1916", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 51, days: 55, prereq: Some(50), col: 6, row:  5, title: "Паритет морей", hint: "+35 опыт · +30 ПВ", rewards: &[ArmyXp(35.0), Pp(30.0)] },
        FocusDef { idx: 52, days: 40, prereq: None    , col: 7, row:  0, title: "Заводы бр. Райт", hint: "+15 опыт · +20 ПВ", rewards: &[ArmyXp(15.0), Pp(20.0)] },
        FocusDef { idx: 53, days: 45, prereq: Some(52), col: 7, row:  1, title: "Авиазавод Кёртисс", hint: "+14 АЛ · +20 опыт", rewards: &[Resource { kind: 5, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 54, days: 50, prereq: Some(53), col: 7, row:  2, title: "Разведка ВВС США", hint: "+25 опыт · +6% ВП", rewards: &[ArmyXp(25.0), WarSup(6.0)] },
        FocusDef { idx: 55, days: 55, prereq: Some(54), col: 7, row:  3, title: "Воздушная служба", hint: "+35 опыт · +30 ПВ", rewards: &[ArmyXp(35.0), Pp(30.0)] },
    ];
    static QNG: [FocusDef; FOCUS_COUNT] = [
        FocusDef { idx:  0, days: 35, prereq: None    , col: 0, row:  0, title: "Реформа двора", hint: "+8% МОН · +25 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(25.0)] },
        FocusDef { idx:  1, days: 45, prereq: Some(0) , col: 0, row:  1, title: "Новая политика Цин", hint: "+6% стаб. · +25 ПВ", rewards: &[Stab(6.0), Pp(25.0)] },
        FocusDef { idx:  2, days: 45, prereq: Some(1) , col: 0, row:  2, title: "Имперский совет", hint: "+8% МОН · +30 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(30.0)] },
        FocusDef { idx:  3, days: 50, prereq: Some(2) , col: 0, row:  3, title: "Защита Маньчжурии", hint: "+6% ВП · +35 ПВ", rewards: &[WarSup(6.0), Pp(35.0)] },
        FocusDef { idx:  4, days: 50, prereq: Some(3) , col: 0, row:  4, title: "Почтовая и ж/д", hint: "+8% стаб. · +5% ВП", rewards: &[Stab(8.0), WarSup(5.0)] },
        FocusDef { idx:  5, days: 55, prereq: Some(4) , col: 0, row:  5, title: "Возрождение Цин", hint: "+10% стаб. · +40 ПВ", rewards: &[Stab(10.0), Pp(40.0)] },
        FocusDef { idx:  6, days: 35, prereq: None    , col: 1, row:  0, title: "Тунмэнхой", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  7, days: 45, prereq: Some(6) , col: 1, row:  1, title: "Собрание провинций", hint: "+10% ДЕМ · +5% стаб.", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, Stab(5.0)] },
        FocusDef { idx:  8, days: 45, prereq: Some(7) , col: 1, row:  2, title: "Три принципа", hint: "+8% ДЕМ · +30 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(30.0)] },
        FocusDef { idx:  9, days: 50, prereq: Some(8) , col: 1, row:  3, title: "Конституц. Китай", hint: "+6% стаб. · +25 ПВ", rewards: &[Stab(6.0), Pp(25.0)] },
        FocusDef { idx: 10, days: 50, prereq: Some(9) , col: 1, row:  4, title: "Мирная республика", hint: "+10% ДЕМ · +5% ВП", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, WarSup(5.0)] },
        FocusDef { idx: 11, days: 55, prereq: Some(10), col: 1, row:  5, title: "Республика Китай", hint: "+12% стаб. · +40 ПВ", rewards: &[Stab(12.0), Pp(40.0)] },
        FocusDef { idx: 12, days: 35, prereq: None    , col: 2, row:  0, title: "Кружок рабочих", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 13, days: 45, prereq: Some(12), col: 2, row:  1, title: "Восстание шахтёров", hint: "+10% КОМ · +5% ВП", rewards: &[PartyPop { ideo: 2, delta: 10.0 }, WarSup(5.0)] },
        FocusDef { idx: 14, days: 45, prereq: Some(13), col: 2, row:  2, title: "Советы Шанхая", hint: "+10% КОМ · +150 винт.", rewards: &[PartyPop { ideo: 2, delta: 10.0 }, Rifles(150.0)] },
        FocusDef { idx: 15, days: 50, prereq: Some(14), col: 2, row:  3, title: "Красная гвардия", hint: "+10% КОМ · +30 ПВ", rewards: &[PartyPop { ideo: 2, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx: 16, days: 50, prereq: Some(15), col: 2, row:  4, title: "Земля крестьянам", hint: "+8% ВП · +20 опыт", rewards: &[WarSup(8.0), ArmyXp(20.0)] },
        FocusDef { idx: 17, days: 55, prereq: Some(16), col: 2, row:  5, title: "Народный Китай", hint: "+10% стаб. · +40 ПВ", rewards: &[Stab(10.0), Pp(40.0)] },
        FocusDef { idx: 18, days: 35, prereq: None    , col: 3, row:  0, title: "Бэйянский блок", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 19, days: 45, prereq: Some(18), col: 3, row:  1, title: "Железный маршал", hint: "+10% НАЦ · +7% ВП", rewards: &[PartyPop { ideo: 3, delta: 10.0 }, WarSup(7.0)] },
        FocusDef { idx: 20, days: 45, prereq: Some(19), col: 3, row:  2, title: "Отмена концессий", hint: "+10% НАЦ · +20 опыт", rewards: &[PartyPop { ideo: 3, delta: 10.0 }, ArmyXp(20.0)] },
        FocusDef { idx: 21, days: 50, prereq: Some(20), col: 3, row:  3, title: "Народный порыв", hint: "+180 винт. · +40 арт.", rewards: &[Rifles(180.0), Artillery(40.0)] },
        FocusDef { idx: 22, days: 50, prereq: Some(21), col: 3, row:  4, title: "Единый Китай", hint: "+10% НАЦ · +8% ВП", rewards: &[PartyPop { ideo: 3, delta: 10.0 }, WarSup(8.0)] },
        FocusDef { idx: 23, days: 55, prereq: Some(22), col: 3, row:  5, title: "Великий Дракон", hint: "+10% ВП · +40 ПВ", rewards: &[WarSup(10.0), Pp(40.0)] },
        FocusDef { idx: 24, days: 40, prereq: None    , col: 4, row:  0, title: "Уголь Шаньси", hint: "+18 УГ · +12 ЖЛ", rewards: &[Resource { kind: 0, amount: 18 }, Resource { kind: 2, amount: 12 }] },
        FocusDef { idx: 25, days: 45, prereq: Some(24), col: 4, row:  1, title: "Шахты Юньнани", hint: "+16 ЖЛ · +14 УГ", rewards: &[Resource { kind: 2, amount: 16 }, Resource { kind: 0, amount: 14 }] },
        FocusDef { idx: 26, days: 45, prereq: Some(25), col: 4, row:  2, title: "Сычуаньск. нефть", hint: "+18 НФ · +20 ПВ", rewards: &[Resource { kind: 1, amount: 18 }, Pp(20.0)] },
        FocusDef { idx: 27, days: 50, prereq: Some(26), col: 4, row:  3, title: "Фуцзяньск. вольфрам", hint: "+16 АЛ · +20 ПВ", rewards: &[Resource { kind: 5, amount: 16 }, Pp(20.0)] },
        FocusDef { idx: 28, days: 55, prereq: Some(27), col: 4, row:  4, title: "Имперск. академия", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ImproveEconSpirit, Pp(15.0)] },
        FocusDef { idx: 29, days: 45, prereq: Some(28), col: 4, row:  5, title: "Канал и дороги", hint: "+30 ПВ · +5% стаб.", rewards: &[Pp(30.0), Stab(5.0)] },
        FocusDef { idx: 30, days: 50, prereq: Some(29), col: 4, row:  6, title: "Каучук Хайнаня", hint: "+16 КЧ · +12 ВЛ", rewards: &[Resource { kind: 3, amount: 16 }, Resource { kind: 4, amount: 12 }] },
        FocusDef { idx: 31, days: 50, prereq: Some(30), col: 4, row:  7, title: "Ханьянские заводы", hint: "+200 винт. · +50 арт.", rewards: &[Rifles(200.0), Artillery(50.0)] },
        FocusDef { idx: 32, days: 55, prereq: Some(31), col: 4, row:  8, title: "Алюминий Гуанси", hint: "+35 ПВ · +6% стаб.", rewards: &[Pp(35.0), Stab(6.0)] },
        FocusDef { idx: 33, days: 60, prereq: Some(32), col: 4, row:  9, title: "Пекинск. универс.", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ImproveEconSpirit, ArmyXp(15.0)] },
        FocusDef { idx: 34, days: 35, prereq: None    , col: 5, row:  0, title: "Бэйянская армия", hint: "+220 винт. · +15 опыт", rewards: &[Rifles(220.0), ArmyXp(15.0)] },
        FocusDef { idx: 35, days: 40, prereq: Some(34), col: 5, row:  1, title: "Арсенал Цзяннань", hint: "+260 винт. · +10 опыт", rewards: &[Rifles(260.0), ArmyXp(10.0)] },
        FocusDef { idx: 36, days: 45, prereq: Some(35), col: 5, row:  2, title: "Орудия Круппа", hint: "+75 арт. · +15 опыт", rewards: &[Artillery(75.0), ArmyXp(15.0)] },
        FocusDef { idx: 37, days: 45, prereq: Some(36), col: 5, row:  3, title: "Офицерская школа", hint: "+20 опыт · +5% ВП", rewards: &[ArmyXp(20.0), WarSup(5.0)] },
        FocusDef { idx: 38, days: 45, prereq: Some(37), col: 5, row:  4, title: "Оборона Пекина", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 39, days: 50, prereq: Some(38), col: 5, row:  5, title: "Конница Монголии", hint: "+90 арт. · +15 опыт", rewards: &[ImproveArmySpirit, Artillery(90.0), ArmyXp(15.0)] },
        FocusDef { idx: 40, days: 50, prereq: Some(39), col: 5, row:  6, title: "Дивизии Юга", hint: "+240 винт. · +15 опыт", rewards: &[Rifles(240.0), ArmyXp(15.0)] },
        FocusDef { idx: 41, days: 50, prereq: Some(40), col: 5, row:  7, title: "Крепости Янцзы", hint: "+25 опыт · +6% стаб.", rewards: &[ArmyXp(25.0), Stab(6.0)] },
        FocusDef { idx: 42, days: 50, prereq: Some(41), col: 5, row:  8, title: "Совр. Генштаб", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 43, days: 55, prereq: Some(42), col: 5, row:  9, title: "Сталь Поднебесной", hint: "+30 опыт · +60 арт.", rewards: &[ArmyXp(30.0), Artillery(60.0)] },
        FocusDef { idx: 44, days: 55, prereq: Some(43), col: 5, row: 10, title: "Отборные корпуса", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 45, days: 60, prereq: Some(44), col: 5, row: 11, title: "Великий марш", hint: "+40 опыт · +8% ВП", rewards: &[ImproveArmySpirit, ArmyXp(40.0), WarSup(8.0)] },
        FocusDef { idx: 46, days: 40, prereq: None    , col: 6, row:  0, title: "Фучжоуские верфи", hint: "+20 опыт · +25 ПВ", rewards: &[ArmyXp(20.0), Pp(25.0)] },
        FocusDef { idx: 47, days: 45, prereq: Some(46), col: 6, row:  1, title: "Крейсеры Хай-Ци", hint: "+14 ЖЛ · +20 опыт", rewards: &[Resource { kind: 2, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 48, days: 45, prereq: Some(47), col: 6, row:  2, title: "База Вэйхайвэй", hint: "+25 опыт · +5% ВП", rewards: &[ArmyXp(25.0), WarSup(5.0)] },
        FocusDef { idx: 49, days: 50, prereq: Some(48), col: 6, row:  3, title: "Флотилия Янцзы", hint: "+30 опыт · +25 ПВ", rewards: &[ArmyXp(30.0), Pp(25.0)] },
        FocusDef { idx: 50, days: 50, prereq: Some(49), col: 6, row:  4, title: "Берег. оборона", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 51, days: 55, prereq: Some(50), col: 6, row:  5, title: "Новый Бэйян", hint: "+35 опыт · +30 ПВ", rewards: &[ArmyXp(35.0), Pp(30.0)] },
        FocusDef { idx: 52, days: 40, prereq: None    , col: 7, row:  0, title: "Школа Наньюань", hint: "+15 опыт · +20 ПВ", rewards: &[ArmyXp(15.0), Pp(20.0)] },
        FocusDef { idx: 53, days: 45, prereq: Some(52), col: 7, row:  1, title: "Закупка бипланов", hint: "+14 АЛ · +20 опыт", rewards: &[Resource { kind: 5, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 54, days: 50, prereq: Some(53), col: 7, row:  2, title: "Возд. разведка", hint: "+25 опыт · +6% ВП", rewards: &[ArmyXp(25.0), WarSup(6.0)] },
        FocusDef { idx: 55, days: 55, prereq: Some(54), col: 7, row:  3, title: "Авиакорпус Цин", hint: "+35 опыт · +30 ПВ", rewards: &[ArmyXp(35.0), Pp(30.0)] },
    ];
    static GENERIC: [FocusDef; FOCUS_COUNT] = [
        FocusDef { idx:  0, days: 35, prereq: None    , col: 0, row:  0, title: "Власть короны", hint: "+8% МОН · +25 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(25.0)] },
        FocusDef { idx:  1, days: 45, prereq: Some(0) , col: 0, row:  1, title: "Укрепление двора", hint: "+6% стаб. · +25 ПВ", rewards: &[Stab(6.0), Pp(25.0)] },
        FocusDef { idx:  2, days: 45, prereq: Some(1) , col: 0, row:  2, title: "Союз знати", hint: "+8% МОН · +30 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(30.0)] },
        FocusDef { idx:  3, days: 50, prereq: Some(2) , col: 0, row:  3, title: "Традицион. курс", hint: "+6% ВП · +35 ПВ", rewards: &[WarSup(6.0), Pp(35.0)] },
        FocusDef { idx:  4, days: 50, prereq: Some(3) , col: 0, row:  4, title: "Порядок и честь", hint: "+8% стаб. · +5% ВП", rewards: &[Stab(8.0), WarSup(5.0)] },
        FocusDef { idx:  5, days: 55, prereq: Some(4) , col: 0, row:  5, title: "Слава династии", hint: "+10% стаб. · +40 ПВ", rewards: &[Stab(10.0), Pp(40.0)] },
        FocusDef { idx:  6, days: 35, prereq: None    , col: 1, row:  0, title: "Голос парламента", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  7, days: 45, prereq: Some(6) , col: 1, row:  1, title: "Свободн. выборы", hint: "+10% ДЕМ · +5% стаб.", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, Stab(5.0)] },
        FocusDef { idx:  8, days: 45, prereq: Some(7) , col: 1, row:  2, title: "Гражданск. права", hint: "+8% ДЕМ · +30 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(30.0)] },
        FocusDef { idx:  9, days: 50, prereq: Some(8) , col: 1, row:  3, title: "Мирные договоры", hint: "+6% стаб. · +25 ПВ", rewards: &[Stab(6.0), Pp(25.0)] },
        FocusDef { idx: 10, days: 50, prereq: Some(9) , col: 1, row:  4, title: "Открытая торговля", hint: "+10% ДЕМ · +5% ВП", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, WarSup(5.0)] },
        FocusDef { idx: 11, days: 55, prereq: Some(10), col: 1, row:  5, title: "Демократ. подъём", hint: "+12% стаб. · +40 ПВ", rewards: &[Stab(12.0), Pp(40.0)] },
        FocusDef { idx: 12, days: 35, prereq: None    , col: 2, row:  0, title: "Союз рабочих", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 13, days: 45, prereq: Some(12), col: 2, row:  1, title: "Всеобщие стачки", hint: "+10% КОМ · +5% ВП", rewards: &[PartyPop { ideo: 2, delta: 10.0 }, WarSup(5.0)] },
        FocusDef { idx: 14, days: 45, prereq: Some(13), col: 2, row:  2, title: "Народные советы", hint: "+10% КОМ · +150 винт.", rewards: &[PartyPop { ideo: 2, delta: 10.0 }, Rifles(150.0)] },
        FocusDef { idx: 15, days: 50, prereq: Some(14), col: 2, row:  3, title: "Красная стража", hint: "+10% КОМ · +30 ПВ", rewards: &[PartyPop { ideo: 2, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx: 16, days: 50, prereq: Some(15), col: 2, row:  4, title: "Общее хозяйство", hint: "+8% ВП · +20 опыт", rewards: &[WarSup(8.0), ArmyXp(20.0)] },
        FocusDef { idx: 17, days: 55, prereq: Some(16), col: 2, row:  5, title: "Власть трудящихся", hint: "+10% стаб. · +40 ПВ", rewards: &[Stab(10.0), Pp(40.0)] },
        FocusDef { idx: 18, days: 35, prereq: None    , col: 3, row:  0, title: "Национал. фронт", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 19, days: 45, prereq: Some(18), col: 3, row:  1, title: "Воля народа", hint: "+10% НАЦ · +7% ВП", rewards: &[PartyPop { ideo: 3, delta: 10.0 }, WarSup(7.0)] },
        FocusDef { idx: 20, days: 45, prereq: Some(19), col: 3, row:  2, title: "Твёрдая рука", hint: "+10% НАЦ · +20 опыт", rewards: &[PartyPop { ideo: 3, delta: 10.0 }, ArmyXp(20.0)] },
        FocusDef { idx: 21, days: 50, prereq: Some(20), col: 3, row:  3, title: "Сильная граница", hint: "+180 винт. · +40 арт.", rewards: &[Rifles(180.0), Artillery(40.0)] },
        FocusDef { idx: 22, days: 50, prereq: Some(21), col: 3, row:  4, title: "Время действий", hint: "+10% НАЦ · +8% ВП", rewards: &[PartyPop { ideo: 3, delta: 10.0 }, WarSup(8.0)] },
        FocusDef { idx: 23, days: 55, prereq: Some(22), col: 3, row:  5, title: "Великая держава", hint: "+10% ВП · +40 ПВ", rewards: &[WarSup(10.0), Pp(40.0)] },
        FocusDef { idx: 24, days: 40, prereq: None    , col: 4, row:  0, title: "Развитие шахт", hint: "+18 УГ · +12 ЖЛ", rewards: &[Resource { kind: 0, amount: 18 }, Resource { kind: 2, amount: 12 }] },
        FocusDef { idx: 25, days: 45, prereq: Some(24), col: 4, row:  1, title: "Металлургия", hint: "+16 ЖЛ · +14 УГ", rewards: &[Resource { kind: 2, amount: 16 }, Resource { kind: 0, amount: 14 }] },
        FocusDef { idx: 26, days: 45, prereq: Some(25), col: 4, row:  2, title: "Поиск нефти", hint: "+18 НФ · +20 ПВ", rewards: &[Resource { kind: 1, amount: 18 }, Pp(20.0)] },
        FocusDef { idx: 27, days: 50, prereq: Some(26), col: 4, row:  3, title: "Промышл. подъём", hint: "+16 АЛ · +20 ПВ", rewards: &[Resource { kind: 5, amount: 16 }, Pp(20.0)] },
        FocusDef { idx: 28, days: 55, prereq: Some(27), col: 4, row:  4, title: "Научный институт", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ImproveEconSpirit, Pp(15.0)] },
        FocusDef { idx: 29, days: 45, prereq: Some(28), col: 4, row:  5, title: "Железные дороги", hint: "+30 ПВ · +5% стаб.", rewards: &[Pp(30.0), Stab(5.0)] },
        FocusDef { idx: 30, days: 50, prereq: Some(29), col: 4, row:  6, title: "Редкие металлы", hint: "+16 КЧ · +12 ВЛ", rewards: &[Resource { kind: 3, amount: 16 }, Resource { kind: 4, amount: 12 }] },
        FocusDef { idx: 31, days: 50, prereq: Some(30), col: 4, row:  7, title: "Гос. арсеналы", hint: "+200 винт. · +50 арт.", rewards: &[Rifles(200.0), Artillery(50.0)] },
        FocusDef { idx: 32, days: 55, prereq: Some(31), col: 4, row:  8, title: "Торговые порты", hint: "+35 ПВ · +6% стаб.", rewards: &[Pp(35.0), Stab(6.0)] },
        FocusDef { idx: 33, days: 60, prereq: Some(32), col: 4, row:  9, title: "Высшая техшкола", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ImproveEconSpirit, ArmyXp(15.0)] },
        FocusDef { idx: 34, days: 35, prereq: None    , col: 5, row:  0, title: "Модернизация армии", hint: "+220 винт. · +15 опыт", rewards: &[Rifles(220.0), ArmyXp(15.0)] },
        FocusDef { idx: 35, days: 40, prereq: Some(34), col: 5, row:  1, title: "Новые винтовки", hint: "+260 винт. · +10 опыт", rewards: &[Rifles(260.0), ArmyXp(10.0)] },
        FocusDef { idx: 36, days: 45, prereq: Some(35), col: 5, row:  2, title: "Полевая артиллерия", hint: "+75 арт. · +15 опыт", rewards: &[Artillery(75.0), ArmyXp(15.0)] },
        FocusDef { idx: 37, days: 45, prereq: Some(36), col: 5, row:  3, title: "Военное училище", hint: "+20 опыт · +5% ВП", rewards: &[ArmyXp(20.0), WarSup(5.0)] },
        FocusDef { idx: 38, days: 45, prereq: Some(37), col: 5, row:  4, title: "Оборонные линии", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 39, days: 50, prereq: Some(38), col: 5, row:  5, title: "Резервная служба", hint: "+90 арт. · +15 опыт", rewards: &[ImproveArmySpirit, Artillery(90.0), ArmyXp(15.0)] },
        FocusDef { idx: 40, days: 50, prereq: Some(39), col: 5, row:  6, title: "Ударные части", hint: "+240 винт. · +15 опыт", rewards: &[Rifles(240.0), ArmyXp(15.0)] },
        FocusDef { idx: 41, days: 50, prereq: Some(40), col: 5, row:  7, title: "Инженерные войска", hint: "+25 опыт · +6% стаб.", rewards: &[ArmyXp(25.0), Stab(6.0)] },
        FocusDef { idx: 42, days: 50, prereq: Some(41), col: 5, row:  8, title: "Генеральный штаб", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 43, days: 55, prereq: Some(42), col: 5, row:  9, title: "Оборонная доктрина", hint: "+30 опыт · +60 арт.", rewards: &[ArmyXp(30.0), Artillery(60.0)] },
        FocusDef { idx: 44, days: 55, prereq: Some(43), col: 5, row: 10, title: "Элитная гвардия", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 45, days: 60, prereq: Some(44), col: 5, row: 11, title: "Решающий удар", hint: "+40 опыт · +8% ВП", rewards: &[ImproveArmySpirit, ArmyXp(40.0), WarSup(8.0)] },
        FocusDef { idx: 46, days: 40, prereq: None    , col: 6, row:  0, title: "Портовая программа", hint: "+20 опыт · +25 ПВ", rewards: &[ArmyXp(20.0), Pp(25.0)] },
        FocusDef { idx: 47, days: 45, prereq: Some(46), col: 6, row:  1, title: "Береговые верфи", hint: "+14 ЖЛ · +20 опыт", rewards: &[Resource { kind: 2, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 48, days: 45, prereq: Some(47), col: 6, row:  2, title: "Патрульные корабли", hint: "+25 опыт · +5% ВП", rewards: &[ArmyXp(25.0), WarSup(5.0)] },
        FocusDef { idx: 49, days: 50, prereq: Some(48), col: 6, row:  3, title: "Морская академия", hint: "+30 опыт · +25 ПВ", rewards: &[ArmyXp(30.0), Pp(25.0)] },
        FocusDef { idx: 50, days: 50, prereq: Some(49), col: 6, row:  4, title: "Минная оборона", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 51, days: 55, prereq: Some(50), col: 6, row:  5, title: "Флот защиты", hint: "+35 опыт · +30 ПВ", rewards: &[ArmyXp(35.0), Pp(30.0)] },
        FocusDef { idx: 52, days: 40, prereq: None    , col: 7, row:  0, title: "Лётный отряд", hint: "+15 опыт · +20 ПВ", rewards: &[ArmyXp(15.0), Pp(20.0)] },
        FocusDef { idx: 53, days: 45, prereq: Some(52), col: 7, row:  1, title: "Учебные бипланы", hint: "+14 АЛ · +20 опыт", rewards: &[Resource { kind: 5, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 54, days: 50, prereq: Some(53), col: 7, row:  2, title: "Развед. авиация", hint: "+25 опыт · +6% ВП", rewards: &[ArmyXp(25.0), WarSup(6.0)] },
        FocusDef { idx: 55, days: 55, prereq: Some(54), col: 7, row:  3, title: "Национальные ВВС", hint: "+35 опыт · +30 ПВ", rewards: &[ArmyXp(35.0), Pp(30.0)] },
    ];
    match cid {
        0 => &RUS,
        1 => &GER,
        2 => &AUH,
        3 => &FRA,
        4 => &BRI,
        5 => &OTT,
        6 => &ITA,
        7 => &USA,
        9 => &QNG,
        _ => &GENERIC,
    }
}


pub fn focus_lore_text(col: u8, row: u8, cname: &str) -> String {
    match col {
        0 => match row {
            0 => format!("Двор {} укрепляет традиционную вертикаль власти и опору на корону.", cname),
            1 => format!("Правящая элита {} консолидирует союзников ради стабильности режима.", cname),
            2 => format!("Цензура и охранные органы {} подавляют смуту и укрепляют порядок.", cname),
            3 => format!("{} формулирует великодержавный курс на сохранение престижа.", cname),
            4 => format!("Дипломаты {} ищут прочные династические и военные союзы.", cname),
            _ => format!("Корона {} достигает пика авторитета — путь к триумфу традиций.", cname),
        },
        1 => match row {
            0 => format!("В обществе {} набирают силу сторонники парламента и гражданских свобод.", cname),
            1 => format!("Реформаторы {} требуют ответственного правительства и реформ.", cname),
            2 => format!("Новые партии {} добиваются расширения прав и демократического курса.", cname),
            3 => format!("{} заключает соглашения о свободной торговле и мире.", cname),
            4 => format!("Гражданское общество {} формирует устойчивый демократический блок.", cname),
            _ => format!("{} вступает в эпоху зрелой демократии и конституционного порядка.", cname),
        },
        2 => match row {
            0 => format!("На заводах и в городах {} зарождается организованное рабочее движение.", cname),
            1 => format!("Забастовки и стачки {} подтачивают старый сословный порядок.", cname),
            2 => format!("Рабочие советы {} формируют отряды народной самообороны.", cname),
            3 => format!("Революционный авангард {} готовит решающий перелом власти.", cname),
            4 => format!("{} передаёт землю и ключевые фабрики в общественное управление.", cname),
            _ => format!("{} строит новое социалистическое государство рабочих и крестьян.", cname),
        },
        3 => match row {
            0 => format!("В {} растёт стремление к национальному величию и жёсткой руке.", cname),
            1 => format!("Патриотические лиги {} требуют пересмотра старых границ и уступок.", cname),
            2 => format!("Молодые радикалы {} настаивают на ускоренной милитаризации.", cname),
            3 => format!("{} мобилизует ресурсы и общество ради будущей большой войны.", cname),
            4 => format!("Национальная диктатура {} подчиняет экономику единой воле.", cname),
            _ => format!("{} заявляет о праве на господство — выбор пути окончательно закреплён.", cname),
        },
        4 => match row {
            0 | 1 => format!("{} расширяет добычу угля и железа, закладывая основу тяжёлой индустрии.", cname),
            2 | 3 => format!("Новые месторождения и энергоузлы снимают дебаффы экономики {}.", cname),
            4 | 9 => format!("{} вкладывается в научные школы и получает дополнительную ячейку.", cname),
            _ => format!("Промышленная модернизация {} ускоряет строительство заводов и арсеналов.", cname),
        },
        5 => match row {
            0 | 1 => format!("{} преодолевает децентрализацию армии и обновляет стрелковое вооружение.", cname),
            2 | 3 => format!("Генеральный штаб {} вводит единые стандарты артиллерии и обучения.", cname),
            _ => format!("Реформа доктрины {} превращает армию в современную ударную силу.", cname),
        },
        6 => format!("{} развивает верфи, броненосный флот и защиту морских коммуникаций.", cname),
        _ => format!("{} создаёт современную авиацию и дирижабли для разведки и ударов.", cname),
    }
}

/// Проверяет взаимоисключаемость идеологических веток (col 0..=3) как в HoI4.
pub fn focus_locked_by_excl(list: &[FocusDef; FOCUS_COUNT], focus_done: u128, active_focus: Option<u8>, target: &FocusDef) -> bool {
    if target.col > 3 {
        return false;
    }
    for other in list.iter() {
        if other.col <= 3 && other.col != target.col {
            let other_done = (focus_done & (1u128 << other.idx)) != 0;
            let other_act = active_focus == Some(other.idx as u8);
            if other_done || other_act {
                return true;
            }
        }
    }
    false
}

/// Тематическая векторная иллюстрация фокуса (как иконки в HoI4).
fn draw_focus_icon(col: u8, row: u8, cx: f32, cy: f32, sz: f32, dimmed: bool) {
    let r = sz * 0.5;
    let a = if dimmed { 125 } else { 250 };
    let bg = match col {
        0 => Color::from_rgba(44, 36, 18, a),
        1 => Color::from_rgba(18, 34, 54, a),
        2 => Color::from_rgba(52, 18, 18, a),
        3 => Color::from_rgba(48, 30, 14, a),
        4 => Color::from_rgba(44, 38, 18, a),
        5 => Color::from_rgba(24, 40, 24, a),
        6 => Color::from_rgba(16, 38, 48, a),
        _ => Color::from_rgba(20, 34, 52, a),
    };
    draw_rectangle(cx - r, cy - r, sz, sz, bg);
    draw_rectangle_lines(cx - r, cy - r, sz, sz, (sz * 0.05).max(0.8), Color::from_rgba(180, 160, 110, if dimmed { 90 } else { 210 }));

    match col {
        0 => {
            // Императорская корона
            let g = Color::from_rgba(232, 198, 92, a);
            draw_triangle(vec2(cx - r * 0.65, cy + r * 0.35), vec2(cx - r * 0.55, cy - r * 0.25), vec2(cx - r * 0.2, cy + r * 0.1), g);
            draw_triangle(vec2(cx - r * 0.25, cy + r * 0.35), vec2(cx, cy - r * 0.48), vec2(cx + r * 0.25, cy + r * 0.35), g);
            draw_triangle(vec2(cx + r * 0.65, cy + r * 0.35), vec2(cx + r * 0.55, cy - r * 0.25), vec2(cx + r * 0.2, cy + r * 0.1), g);
            draw_rectangle(cx - r * 0.65, cy + r * 0.22, r * 1.3, r * 0.24, g);
            draw_circle(cx, cy - r * 0.52, r * 0.11, Color::from_rgba(220, 62, 58, a));
        }
        1 => {
            // Парламентский купол и колонны
            let b = Color::from_rgba(116, 186, 248, a);
            draw_circle(cx, cy - r * 0.12, r * 0.42, b);
            draw_rectangle(cx - r * 0.58, cy - r * 0.08, r * 1.16, r * 0.22, b);
            for ci in [-0.40f32, -0.13, 0.13, 0.40] {
                draw_rectangle(cx + ci * r - r * 0.06, cy + r * 0.12, r * 0.12, r * 0.42, WHITE);
            }
            draw_rectangle(cx - r * 0.66, cy + r * 0.5, r * 1.32, r * 0.12, b);
        }
        2 => {
            // Революция: горящее здание, красные флаги и пламя!
            let bldg = Color::from_rgba(72, 62, 58, a);
            draw_rectangle(cx - r * 0.58, cy + r * 0.02, r * 1.16, r * 0.56, bldg);
            // Яркое пламя над зданием
            draw_triangle(vec2(cx - r * 0.42, cy + r * 0.04), vec2(cx - r * 0.15, cy - r * 0.58), vec2(cx + r * 0.12, cy + r * 0.04), Color::from_rgba(242, 118, 36, a));
            draw_triangle(vec2(cx - r * 0.10, cy + r * 0.04), vec2(cx + r * 0.18, cy - r * 0.46), vec2(cx + r * 0.44, cy + r * 0.04), Color::from_rgba(255, 204, 62, a));
            // Красный флаг на переднем плане
            draw_line(cx - r * 0.52, cy + r * 0.62, cx - r * 0.52, cy - r * 0.42, (sz * 0.06).max(1.0), Color::from_rgba(220, 220, 220, a));
            draw_triangle(vec2(cx - r * 0.52, cy - r * 0.42), vec2(cx + r * 0.02, cy - r * 0.25), vec2(cx - r * 0.52, cy - r * 0.06), Color::from_rgba(232, 42, 38, a));
            // Красный флаг справа
            draw_line(cx + r * 0.48, cy + r * 0.62, cx + r * 0.48, cy - r * 0.26, (sz * 0.05).max(0.9), Color::from_rgba(220, 220, 220, a));
            draw_triangle(vec2(cx + r * 0.48, cy - r * 0.26), vec2(cx + r * 0.80, cy - r * 0.12), vec2(cx + r * 0.48, cy + r * 0.02), Color::from_rgba(220, 38, 34, a));
        }
        3 => {
            // Национализм: железный щит и крылья
            let o = Color::from_rgba(240, 152, 62, a);
            draw_triangle(vec2(cx - r * 0.68, cy - r * 0.22), vec2(cx, cy - r * 0.05), vec2(cx - r * 0.18, cy + r * 0.24), o);
            draw_triangle(vec2(cx + r * 0.68, cy - r * 0.22), vec2(cx, cy - r * 0.05), vec2(cx + r * 0.18, cy + r * 0.24), o);
            draw_triangle(vec2(cx - r * 0.34, cy - r * 0.42), vec2(cx + r * 0.34, cy - r * 0.42), vec2(cx, cy + r * 0.58), Color::from_rgba(224, 194, 128, a));
        }
        4 => {
            if row == 4 || row == 9 {
                // Колба (научная ячейка)
                let g = Color::from_rgba(116, 238, 192, a);
                draw_rectangle(cx - r * 0.14, cy - r * 0.54, r * 0.28, r * 0.36, LIGHTGRAY);
                draw_triangle(vec2(cx - r * 0.52, cy + r * 0.52), vec2(cx + r * 0.52, cy + r * 0.52), vec2(cx, cy - r * 0.20), g);
            } else {
                // Завод с трубами и дымом
                let f = Color::from_rgba(232, 196, 102, a);
                draw_rectangle(cx - r * 0.58, cy + r * 0.02, r * 1.16, r * 0.54, f);
                draw_rectangle(cx - r * 0.42, cy - r * 0.46, r * 0.22, r * 0.52, Color::from_rgba(164, 148, 118, a));
                draw_rectangle(cx + r * 0.12, cy - r * 0.36, r * 0.22, r * 0.42, Color::from_rgba(164, 148, 118, a));
                draw_circle(cx - r * 0.26, cy - r * 0.56, r * 0.13, Color::from_rgba(210, 210, 216, a));
            }
        }
        5 => {
            // Армия: скрещенные винтовки / штыки и шеврон
            let g = Color::from_rgba(148, 224, 138, a);
            draw_line(cx - r * 0.55, cy + r * 0.48, cx + r * 0.55, cy - r * 0.48, (sz * 0.11).max(1.4), g);
            draw_line(cx + r * 0.55, cy + r * 0.48, cx - r * 0.55, cy - r * 0.48, (sz * 0.11).max(1.4), g);
            draw_circle(cx, cy + r * 0.04, r * 0.18, GOLD);
        }
        6 => {
            // Флот: броненосец на волнах
            let c = Color::from_rgba(98, 222, 240, a);
            draw_triangle(vec2(cx - r * 0.68, cy + r * 0.10), vec2(cx + r * 0.68, cy + r * 0.10), vec2(cx + r * 0.46, cy + r * 0.36), c);
            draw_rectangle(cx - r * 0.46, cy + r * 0.10, r * 0.92, r * 0.26, c);
            draw_rectangle(cx - r * 0.24, cy - r * 0.26, r * 0.48, r * 0.36, LIGHTGRAY);
            draw_rectangle(cx - r * 0.08, cy - r * 0.52, r * 0.16, r * 0.28, c);
        }
        _ => {
            // Авиация: биплан
            let s = Color::from_rgba(164, 212, 250, a);
            draw_rectangle(cx - r * 0.68, cy - r * 0.16, r * 1.36, r * 0.16, s);
            draw_rectangle(cx - r * 0.52, cy + r * 0.08, r * 1.04, r * 0.12, s);
            draw_rectangle(cx - r * 0.12, cy - r * 0.36, r * 0.24, r * 0.72, WHITE);
            draw_circle(cx, cy - r * 0.42, r * 0.10, GOLD);
        }
    }
}

pub enum FocusUiAction {
    None,
    Close,
    Start(usize),
}

fn f_txt(text: &str, x: f32, y: f32, size: f32, color: Color, font: Option<&Font>) {
    draw_text_ex(text, x, y, TextParams { font, font_size: size.round().max(8.0) as u16, color, ..Default::default() });
}

fn f_txt_c(text: &str, cx: f32, y: f32, size: f32, color: Color, font: Option<&Font>) {
    let fsz = size.round().max(8.0) as u16;
    let m = measure_text(text, font, fsz, 1.0);
    draw_text_ex(text, cx - m.width * 0.5, y, TextParams { font, font_size: fsz, color, ..Default::default() });
}

fn f_hit(tap: Option<Vec2>, x: f32, y: f32, w: f32, h: f32) -> bool {
    tap.map(|p| p.x >= x && p.x <= x + w && p.y >= y && p.y <= y + h).unwrap_or(false)
}

/// Полноценный 2D-холст национальных фокусов HoI4 (8 веток, перетаскивание мышью/пальцем, линии связей)
pub fn draw_focus_panel(
    cid: usize,
    country: &Country,
    scroll: &mut Vec2,
    selected_focus: &mut Option<usize>,
    s: f32,
    sw: f32,
    sh: f32,
    tap: Option<Vec2>,
    font: Option<&Font>,
) -> FocusUiAction {
    let mut act = FocusUiAction::None;
    let list = focuses_for_country(cid);

    let dx = 8.0 * s;
    let dy = 64.0 * s;
    let dw = (sw - 16.0 * s).max(320.0 * s);
    let dh = (sh - 74.0 * s).max(240.0 * s);

    draw_rectangle(dx + 3.0 * s, dy + 4.0 * s, dw, dh, Color::from_rgba(0, 0, 0, 145));
    draw_rectangle(dx, dy, dw, dh, Color::from_rgba(12, 16, 21, 252));
    draw_rectangle_lines(dx, dy, dw, dh, 1.8 * s, Color::from_rgba(168, 140, 78, 245));

    // Заголовок
    draw_rectangle(dx + 2.0 * s, dy + 2.0 * s, dw - 4.0 * s, 26.0 * s, Color::from_rgba(24, 30, 36, 252));
    draw_line(dx, dy + 28.0 * s, dx + dw, dy + 28.0 * s, 1.2 * s, Color::from_rgba(140, 118, 70, 235));
    let total_done = country.focus_done.count_ones();
    f_txt(
        &format!("НАЦ. ФОКУСЫ · {} ({}/{}) · тяните карту ↔↕", country.name, total_done, FOCUS_COUNT),
        dx + 12.0 * s,
        dy + 19.5 * s,
        11.8 * s,
        GOLD,
        font,
    );

    let cx_btn = dx + dw - 30.0 * s;
    draw_rectangle(cx_btn, dy + 4.0 * s, 24.0 * s, 20.0 * s, Color::from_rgba(44, 34, 34, 245));
    draw_rectangle_lines(cx_btn, dy + 4.0 * s, 24.0 * s, 20.0 * s, 1.0 * s, Color::from_rgba(168, 108, 92, 230));
    f_txt_c("X", cx_btn + 12.0 * s, dy + 18.0 * s, 11.5 * s, WHITE, font);
    if f_hit(tap, cx_btn, dy + 4.0 * s, 24.0 * s, 20.0 * s) {
        return FocusUiAction::Close;
    }

    // Геометрия 2D-холста
    let view_x = dx + 4.0 * s;
    let view_y = dy + 30.0 * s;
    let view_w = dw - 8.0 * s;
    let insp_h = 68.0 * s;
    let view_h = dh - 36.0 * s - insp_h;

    let card_w = 132.0 * s;
    let card_h = 48.0 * s;
    let col_step = 148.0 * s;
    let row_step = 68.0 * s;
    let pad_x = 16.0 * s;
    let pad_y = 32.0 * s;

    let content_w = pad_x * 2.0 + FOCUS_COLS as f32 * col_step;
    let content_h = pad_y + 12.0 * row_step + 24.0 * s;
    let max_sx = (content_w - view_w).max(0.0);
    let max_sy = (content_h - view_h).max(0.0);

    // Свободное перетаскивание мышью/пальцем + колёсико мыши
    let mp = Vec2::from(mouse_position());
    let in_view = mp.x >= view_x && mp.x <= view_x + view_w && mp.y >= view_y && mp.y <= view_y + view_h;
    if in_view {
        let wheel = mouse_wheel();
        if wheel.1.abs() > 0.01 {
            scroll.y = (scroll.y - wheel.1 * 34.0 * s).clamp(0.0, max_sy);
        }
        if wheel.0.abs() > 0.01 {
            scroll.x = (scroll.x - wheel.0 * 34.0 * s).clamp(0.0, max_sx);
        }
        if is_mouse_button_down(MouseButton::Left) {
            let md = mouse_delta_position();
            let dx_px = md.x * sw * 0.5;
            let dy_px = md.y * sh * 0.5;
            if dx_px.abs() > 0.4 || dy_px.abs() > 0.4 {
                scroll.x = (scroll.x + dx_px).clamp(0.0, max_sx);
                scroll.y = (scroll.y + dy_px).clamp(0.0, max_sy);
            }
        }
    }
    scroll.x = scroll.x.clamp(0.0, max_sx);
    scroll.y = scroll.y.clamp(0.0, max_sy);

    // Scissor-обрезка (top-left Y в macroquad 0.4)
    let dpi = screen_dpi_scale().max(1.0);
    {
        let mut gl = unsafe { get_internal_gl() };
        gl.flush();
        gl.quad_gl.scissor(Some((
            (view_x * dpi).round() as i32,
            (view_y * dpi).round() as i32,
            (view_w * dpi).round().max(1.0) as i32,
            (view_h * dpi).round().max(1.0) as i32,
        )));
    }

    // 1. Заголовки 8 колонок (привязаны к X, зафиксированы по Y вверху холста)
    let hdr_h = 22.0 * s;
    for c in 0..FOCUS_COLS as u8 {
        let hx = view_x + pad_x + c as f32 * col_step - scroll.x;
        let col_c = focus_col_color(c);
        draw_rectangle(hx, view_y + 3.0 * s, card_w, hdr_h, Color::from_rgba(20, 26, 34, 245));
        draw_rectangle(hx, view_y + 3.0 * s, card_w, 2.2 * s, col_c);
        draw_rectangle_lines(hx, view_y + 3.0 * s, card_w, hdr_h, 1.0 * s, Color::from_rgba(74, 82, 92, 220));
        let b_tot = list.iter().filter(|f| f.col == c).count();
        let b_done = list.iter().filter(|f| f.col == c && (country.focus_done & (1u128 << f.idx)) != 0).count();
        f_txt_c(&format!("{} {}/{}", focus_col_name(c), b_done, b_tot), hx + card_w * 0.5, view_y + 18.0 * s, 9.2 * s, col_c, font);
    }

    // 2. Ортогональные линии связей (HoI4)
    for f in list.iter() {
        let Some(p) = f.prereq else { continue; };
        let pf = &list[p];
        let x1 = view_x + pad_x + pf.col as f32 * col_step + card_w * 0.5 - scroll.x;
        let y1 = view_y + pad_y + pf.row as f32 * row_step + card_h - scroll.y;
        let x2 = view_x + pad_x + f.col as f32 * col_step + card_w * 0.5 - scroll.x;
        let y2 = view_y + pad_y + f.row as f32 * row_step - scroll.y;
        let p_done = (country.focus_done & (1u128 << p)) != 0;
        let lcol = if p_done { Color::from_rgba(116, 214, 128, 220) } else { Color::from_rgba(88, 96, 108, 175) };
        let mid_y = (y1 + y2) * 0.5;
        draw_line(x1, y1, x1, mid_y, 1.6 * s, lcol);
        draw_line(x1, mid_y, x2, mid_y, 1.6 * s, lcol);
        draw_line(x2, mid_y, x2, y2, 1.6 * s, lcol);
    }

    // 3. Карточки фокусов
    for f in list.iter() {
        let x = view_x + pad_x + f.col as f32 * col_step - scroll.x;
        let y = view_y + pad_y + f.row as f32 * row_step - scroll.y;
        if x + card_w < view_x || x > view_x + view_w || y + card_h < view_y + hdr_h || y > view_y + view_h {
            continue;
        }
        let done = (country.focus_done & (1u128 << f.idx)) != 0;
        let running = country.active_focus == Some(f.idx as u8);
        let pre_ok = f.prereq.map(|p| (country.focus_done & (1u128 << p)) != 0).unwrap_or(true);
        let excl_locked = focus_locked_by_excl(list, country.focus_done, country.active_focus, f);
        let can_start = !done && !running && !excl_locked && country.active_focus.is_none() && pre_ok;
        let is_sel = *selected_focus == Some(f.idx);
        let acc = focus_col_color(f.col);

        let (bg, brd) = if done {
            (Color::from_rgba(28, 48, 34, 248), Color::from_rgba(104, 206, 118, 240))
        } else if running {
            (Color::from_rgba(26, 46, 58, 250), GOLD)
        } else if excl_locked {
            (Color::from_rgba(26, 18, 20, 230), Color::from_rgba(110, 56, 56, 195))
        } else if can_start {
            (Color::from_rgba(30, 36, 46, 248), acc)
        } else {
            (Color::from_rgba(20, 23, 28, 235), Color::from_rgba(58, 64, 72, 205))
        };
        draw_rectangle(x, y, card_w, card_h, bg);
        draw_rectangle(x, y, card_w, 2.4 * s, if done { Color::from_rgba(104, 206, 118, 255) } else if excl_locked { Color::from_rgba(130, 58, 58, 220) } else { acc });
        draw_rectangle_lines(x, y, card_w, card_h, if running || is_sel { 2.0 * s } else { 1.0 * s }, if is_sel { WHITE } else { brd });

        // Картинка/эмблема фокуса слева на карточке
        draw_focus_icon(f.col, f.row, x + 15.0 * s, y + 24.0 * s, 22.0 * s, excl_locked);
        f_txt(f.title, x + 29.0 * s, y + 15.5 * s, 8.2 * s, if done || running || can_start { WHITE } else { GRAY }, font);
        f_txt(f.hint, x + 29.0 * s, y + 28.5 * s, 7.2 * s, if pre_ok { Color::from_rgba(182, 212, 230, 240) } else { Color::from_rgba(130, 136, 144, 200) }, font);

        if running {
            let pct = (country.focus_progress / f.days as f32).clamp(0.0, 1.0);
            let left = (f.days as f32 - country.focus_progress).max(0.0).ceil() as u32;
            draw_rectangle(x + 6.0 * s, y + 36.0 * s, card_w - 12.0 * s, 8.0 * s, Color::from_rgba(14, 20, 26, 255));
            draw_rectangle(x + 6.0 * s, y + 36.0 * s, (card_w - 12.0 * s) * pct, 8.0 * s, GOLD);
            f_txt_c(&format!("{} дн.", left), x + card_w * 0.5, y + 43.0 * s, 7.2 * s, BLACK, font);
        } else {
            let st_txt = if done {
                "ГОТОВО".to_string()
            } else if excl_locked {
                "БЛОК (ВЫБОР ПУТИ)".to_string()
            } else if can_start {
                format!("ДОСТУПЕН · {}д", f.days)
            } else {
                format!("{} дн.", f.days)
            };
            let st_col = if done { Color::from_rgba(116, 224, 130, 255) } else if excl_locked { Color::from_rgba(218, 108, 108, 240) } else if can_start { GOLD } else { DARKGRAY };
            f_txt_c(&st_txt, x + card_w * 0.5, y + 42.5 * s, 7.4 * s, st_col, font);
        }

        if y >= view_y + hdr_h * 0.5 && f_hit(tap, x, y, card_w, card_h) {
            *selected_focus = Some(f.idx);
        }
    }

    {
        let mut gl = unsafe { get_internal_gl() };
        gl.flush();
        gl.quad_gl.scissor(None);
    }

    // Полосы прокрутки (горизонтальная и вертикальная)
    if max_sx > 1.0 {
        let sb_y = view_y + view_h - 4.0 * s;
        draw_rectangle(view_x, sb_y, view_w, 3.5 * s, Color::from_rgba(28, 34, 42, 220));
        let tw = (view_w * (view_w / content_w)).clamp(28.0 * s, view_w);
        let tx = view_x + (scroll.x / max_sx) * (view_w - tw);
        draw_rectangle(tx, sb_y, tw, 3.5 * s, GOLD);
    }
    if max_sy > 1.0 {
        let sb_x = view_x + view_w - 4.0 * s;
        draw_rectangle(sb_x, view_y, 3.5 * s, view_h, Color::from_rgba(28, 34, 42, 220));
        let th = (view_h * (view_h / content_h)).clamp(24.0 * s, view_h);
        let ty = view_y + (scroll.y / max_sy) * (view_h - th);
        draw_rectangle(sb_x, ty, 3.5 * s, th, GOLD);
    }

    // Нижняя панель лора, контекста и запуска выбранного фокуса (HoI4)
    let iy = view_y + view_h + 4.0 * s;
    draw_rectangle(dx + 4.0 * s, iy, dw - 8.0 * s, insp_h - 4.0 * s, Color::from_rgba(18, 24, 32, 250));
    draw_rectangle_lines(dx + 4.0 * s, iy, dw - 8.0 * s, insp_h - 4.0 * s, 1.2 * s, Color::from_rgba(136, 114, 68, 225));
    let sel_idx = selected_focus.unwrap_or(0).min(FOCUS_COUNT - 1);
    let sf = &list[sel_idx];
    let s_done = (country.focus_done & (1u128 << sf.idx)) != 0;
    let s_run = country.active_focus == Some(sf.idx as u8);
    let s_excl = focus_locked_by_excl(list, country.focus_done, country.active_focus, sf);
    let s_pre = sf.prereq.map(|p| (country.focus_done & (1u128 << p)) != 0).unwrap_or(true);
    let s_can = !s_done && !s_run && !s_excl && country.active_focus.is_none() && s_pre;
    let s_col = focus_col_color(sf.col);
    // Увеличенная иллюстрация фокуса в инспекторе лора
    draw_focus_icon(sf.col, sf.row, dx + 34.0 * s, iy + 32.0 * s, 46.0 * s, s_excl);
    f_txt(&format!("{}  [{}]", sf.title, focus_col_name(sf.col)), dx + 64.0 * s, iy + 16.5 * s, 11.4 * s, s_col, font);
    let lore = focus_lore_text(sf.col, sf.row, country.name);
    f_txt(&lore, dx + 64.0 * s, iy + 33.5 * s, 9.0 * s, Color::from_rgba(208, 218, 228, 240), font);
    let rline = if s_excl {
        "Заблокировано: уже выбран другой идеологический путь!".to_string()
    } else if !s_pre {
        format!("Эффект: {}  ·  Сначала: {}", sf.hint, sf.prereq.map(|p| list[p].title).unwrap_or("—"))
    } else {
        format!("Эффект: {}", sf.hint)
    };
    f_txt(&rline, dx + 64.0 * s, iy + 50.5 * s, 9.0 * s, if s_excl { Color::from_rgba(232, 112, 108, 255) } else { GOLD }, font);

    let bbw = 118.0 * s;
    let bbh = 34.0 * s;
    let bbx = dx + dw - bbw - 14.0 * s;
    let bby = iy + (insp_h - 4.0 * s - bbh) * 0.5;
    let (blbl, bbg, bbrd) = if s_done {
        ("ГОТОВО".to_string(), Color::from_rgba(32, 54, 36, 240), Color::from_rgba(104, 206, 118, 230))
    } else if s_run {
        let left = (sf.days as f32 - country.focus_progress).max(0.0).ceil() as u32;
        (format!("ИДЁТ ({}д)", left), Color::from_rgba(36, 56, 70, 246), GOLD)
    } else if s_excl {
        ("ПУТЬ ЗАКРЫТ".to_string(), Color::from_rgba(48, 26, 28, 240), Color::from_rgba(182, 84, 84, 230))
    } else if s_can {
        (format!("НАЧАТЬ ({}д)", sf.days), Color::from_rgba(48, 88, 54, 250), GOLD)
    } else {
        ("ЗАКРЫТО".to_string(), Color::from_rgba(32, 36, 42, 235), DARKGRAY)
    };
    draw_rectangle(bbx, bby, bbw, bbh, bbg);
    draw_rectangle_lines(bbx, bby, bbw, bbh, 1.4 * s, bbrd);
    f_txt_c(&blbl, bbx + bbw * 0.5, bby + 21.0 * s, 9.8 * s, if s_can || s_run { WHITE } else { LIGHTGRAY }, font);
    if s_can && f_hit(tap, bbx, bby, bbw, bbh) {
        act = FocusUiAction::Start(sf.idx);
    }

    act
}
