use crate::sim::Country;
use macroquad::prelude::*;

pub const FOCUS_COUNT: usize = 100;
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
        FocusDef { idx:  0, days: 17, prereq: None    , col: 0, row:  0, title: "Реформа Столыпина", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  1, days: 24, prereq: Some(0) , col: 0, row:  1, title: "Третьеиюньский блок", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx:  2, days: 38, prereq: Some(1) , col: 0, row:  2, title: "Охранное отделение", hint: "+10% МОН · +30 ПВ", rewards: &[PartyPop { ideo: 0, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx:  3, days: 34, prereq: Some(2) , col: 0, row:  3, title: "Славянский комитет", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  4, days: 47, prereq: Some(3) , col: 0, row:  4, title: "Союз с Францией", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx:  5, days: 66, prereq: Some(4) , col: 0, row:  5, title: "Антанта с Британией", hint: "+12% МОН · +35 ПВ · -3% ВП", rewards: &[PartyPop { ideo: 0, delta: 12.0 }, Pp(35.0), WarSup(-3.0)] },
        FocusDef { idx:  6, days: 36, prereq: Some(5) , col: 0, row:  6, title: "Имперский кабинет", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  7, days: 44, prereq: Some(6) , col: 0, row:  7, title: "Придворная гвардия", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx:  8, days: 71, prereq: Some(7) , col: 0, row:  8, title: "Опора на духовенство", hint: "+200 винт. · +50 арт.", rewards: &[Rifles(200.0), Artillery(50.0)] },
        FocusDef { idx:  9, days: 38, prereq: Some(8) , col: 0, row:  9, title: "Укрепление цензуры", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 10, days: 49, prereq: Some(9) , col: 0, row: 10, title: "Трон и отечество", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 11, days: 61, prereq: Some(10), col: 0, row: 11, title: "Династич. браки", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 12, days: 52, prereq: Some(11), col: 0, row: 12, title: "Слово монарха", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 13, days: 71, prereq: Some(12), col: 0, row: 13, title: "Орденская элита", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 14, days: 78, prereq: Some(13), col: 0, row: 14, title: "Торжество короны", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 15, days: 22, prereq: None    , col: 1, row:  0, title: "Голос Гос. Думы", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 16, days: 32, prereq: Some(15), col: 1, row:  1, title: "Союз кадетов", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 17, days: 43, prereq: Some(16), col: 1, row:  2, title: "Ответств. министер.", hint: "+10% ДЕМ · +30 ПВ", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx: 18, days: 36, prereq: Some(17), col: 1, row:  3, title: "Земская республика", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 19, days: 44, prereq: Some(18), col: 1, row:  4, title: "Конституц. хартия", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 20, days: 62, prereq: Some(19), col: 1, row:  5, title: "Выборное собрание", hint: "+10% ДЕМ · +30 ПВ", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx: 21, days: 33, prereq: Some(20), col: 1, row:  6, title: "Парламентск. комитет", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 22, days: 47, prereq: Some(21), col: 1, row:  7, title: "Свободная пресса", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 23, days: 69, prereq: Some(22), col: 1, row:  8, title: "Независимые суды", hint: "+200 винт. · +50 арт.", rewards: &[Rifles(200.0), Artillery(50.0)] },
        FocusDef { idx: 24, days: 38, prereq: Some(23), col: 1, row:  9, title: "Закон о выборах", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 25, days: 52, prereq: Some(24), col: 1, row: 10, title: "Совет министров", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 26, days: 64, prereq: Some(25), col: 1, row: 11, title: "Социальные реформы", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 27, days: 48, prereq: Some(26), col: 1, row: 12, title: "Права автономий", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 28, days: 72, prereq: Some(27), col: 1, row: 13, title: "Международн. лига", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 29, days: 79, prereq: Some(28), col: 1, row: 14, title: "Расцвет демократии", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 30, days: 21, prereq: None    , col: 2, row:  0, title: "Съезд большевиков", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 31, days: 26, prereq: Some(30), col: 2, row:  1, title: "Рабочие стачки", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 32, days: 42, prereq: Some(31), col: 2, row:  2, title: "Советы рабочих", hint: "+14% КОМ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 2, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 33, days: 34, prereq: Some(32), col: 2, row:  3, title: "Штурм самодержавия", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 34, days: 47, prereq: Some(33), col: 2, row:  4, title: "Декрет о земле", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 35, days: 66, prereq: Some(34), col: 2, row:  5, title: "Красный Петроград", hint: "+14% КОМ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 2, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 36, days: 33, prereq: Some(35), col: 2, row:  6, title: "Совет народных ком.", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 37, days: 41, prereq: Some(36), col: 2, row:  7, title: "Красная печать", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 38, days: 71, prereq: Some(37), col: 2, row:  8, title: "Очищение аппарата", hint: "+14% КОМ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 2, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 39, days: 42, prereq: Some(38), col: 2, row:  9, title: "Профсоюзн. контроль", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 40, days: 52, prereq: Some(39), col: 2, row: 10, title: "Коллект. хозяйства", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 41, days: 63, prereq: Some(40), col: 2, row: 11, title: "Ликбез и школы", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 42, days: 49, prereq: Some(41), col: 2, row: 12, title: "Дворец труда", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 43, days: 73, prereq: Some(42), col: 2, row: 13, title: "Интернационал", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 44, days: 79, prereq: Some(43), col: 2, row: 14, title: "Победа пролетариата", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 45, days: 22, prereq: None    , col: 3, row:  0, title: "Союз рус. народа", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 46, days: 27, prereq: Some(45), col: 3, row:  1, title: "Нац. манифест", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 47, days: 41, prereq: Some(46), col: 3, row:  2, title: "Воинский дух", hint: "+14% НАЦ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 3, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 48, days: 37, prereq: Some(47), col: 3, row:  3, title: "Мобилизация страны", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 49, days: 46, prereq: Some(48), col: 3, row:  4, title: "Имперская диктатура", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 50, days: 66, prereq: Some(49), col: 3, row:  5, title: "Единая и Неделимая", hint: "+14% НАЦ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 3, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 51, days: 33, prereq: Some(50), col: 3, row:  6, title: "Молодёжн. корпуса", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 52, days: 44, prereq: Some(51), col: 3, row:  7, title: "Культ дисциплины", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 53, days: 68, prereq: Some(52), col: 3, row:  8, title: "Пропаганда воли", hint: "+14% НАЦ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 3, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 54, days: 42, prereq: Some(53), col: 3, row:  9, title: "Единый синдикат", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 55, days: 51, prereq: Some(54), col: 3, row: 10, title: "Оборона нации", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 56, days: 59, prereq: Some(55), col: 3, row: 11, title: "Границы предков", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 57, days: 47, prereq: Some(56), col: 3, row: 12, title: "Стальная партия", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 58, days: 76, prereq: Some(57), col: 3, row: 13, title: "Железный порядок", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 59, days: 77, prereq: Some(58), col: 3, row: 14, title: "Триумф нации", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 60, days: 29, prereq: None    , col: 4, row:  0, title: "Шахты Донбасса", hint: "+18 УГ · +12 ЖЛ", rewards: &[Resource { kind: 0, amount: 18 }, Resource { kind: 2, amount: 12 }] },
        FocusDef { idx: 61, days: 32, prereq: Some(60), col: 4, row:  1, title: "Индустрия Урала", hint: "+16 ЖЛ · +14 УГ", rewards: &[Resource { kind: 2, amount: 16 }, Resource { kind: 0, amount: 14 }] },
        FocusDef { idx: 62, days: 46, prereq: Some(61), col: 4, row:  2, title: "Бакинская нефть", hint: "+18 НФ · +20 ПВ", rewards: &[Resource { kind: 1, amount: 18 }, Pp(20.0)] },
        FocusDef { idx: 63, days: 68, prereq: Some(62), col: 4, row:  3, title: "Индустр. рывок", hint: "Улучш. дух экономики", rewards: &[ImproveEconSpirit, Pp(20.0)] },
        FocusDef { idx: 64, days: 76, prereq: Some(63), col: 4, row:  4, title: "Академия наук", hint: "+1 научная ячейка", rewards: &[ResearchSlot, Pp(15.0)] },
        FocusDef { idx: 65, days: 34, prereq: Some(64), col: 4, row:  5, title: "Бокситы Тихвина", hint: "+16 АЛ · +20 ПВ", rewards: &[Resource { kind: 5, amount: 16 }, Pp(20.0)] },
        FocusDef { idx: 66, days: 32, prereq: Some(65), col: 4, row:  6, title: "Транссиб. ветка", hint: "+30 ПВ · +5% стаб.", rewards: &[Pp(30.0), Stab(5.0)] },
        FocusDef { idx: 67, days: 47, prereq: Some(66), col: 4, row:  7, title: "Вольфрам Забайкалья", hint: "+16 КЧ · +12 ВЛ", rewards: &[Resource { kind: 3, amount: 16 }, Resource { kind: 4, amount: 12 }] },
        FocusDef { idx: 68, days: 57, prereq: Some(67), col: 4, row:  8, title: "Путиловский завод", hint: "+220 винт. · +50 арт.", rewards: &[Rifles(220.0), Artillery(50.0)] },
        FocusDef { idx: 69, days: 72, prereq: Some(68), col: 4, row:  9, title: "Волга-Балт канал", hint: "Улучш. дух экономики", rewards: &[ImproveEconSpirit, Stab(6.0)] },
        FocusDef { idx: 70, days: 49, prereq: Some(69), col: 4, row: 10, title: "Электрификация", hint: "+35 ПВ · +6% стаб.", rewards: &[Pp(35.0), Stab(6.0)] },
        FocusDef { idx: 71, days: 79, prereq: Some(70), col: 4, row: 11, title: "Импер. технопарк", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ImproveEconSpirit, ArmyXp(15.0)] },
        FocusDef { idx: 72, days: 24, prereq: None    , col: 5, row:  0, title: "Большая программа", hint: "+220 винт. · +15 опыт", rewards: &[Rifles(220.0), ArmyXp(15.0)] },
        FocusDef { idx: 73, days: 31, prereq: Some(72), col: 5, row:  1, title: "Винтовка Мосина", hint: "+260 винт. · +10 опыт", rewards: &[Rifles(260.0), ArmyXp(10.0)] },
        FocusDef { idx: 74, days: 39, prereq: Some(73), col: 5, row:  2, title: "Путиловск. орудия", hint: "+75 арт. · +15 опыт", rewards: &[Artillery(75.0), ArmyXp(15.0)] },
        FocusDef { idx: 75, days: 66, prereq: Some(74), col: 5, row:  3, title: "Реформа штаба", hint: "Реформа духа армии", rewards: &[ImproveArmySpirit, ArmyXp(20.0)] },
        FocusDef { idx: 76, days: 42, prereq: Some(75), col: 5, row:  4, title: "Казачьи корпуса", hint: "+20 опыт · +5% ВП", rewards: &[ArmyXp(20.0), WarSup(5.0)] },
        FocusDef { idx: 77, days: 49, prereq: Some(76), col: 5, row:  5, title: "Осадная артилл.", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 78, days: 53, prereq: Some(77), col: 5, row:  6, title: "Осовецкие форты", hint: "+90 арт. · +15 опыт", rewards: &[Artillery(90.0), ArmyXp(15.0)] },
        FocusDef { idx: 79, days: 68, prereq: Some(78), col: 5, row:  7, title: "Единая уставом", hint: "Реформа духа армии", rewards: &[ImproveArmySpirit, Rifles(200.0)] },
        FocusDef { idx: 80, days: 47, prereq: Some(79), col: 5, row:  8, title: "Офицерск. академия", hint: "+240 винт. · +15 опыт", rewards: &[Rifles(240.0), ArmyXp(15.0)] },
        FocusDef { idx: 81, days: 42, prereq: Some(80), col: 5, row:  9, title: "Автобронедивизион", hint: "+25 опыт · +6% стаб.", rewards: &[ArmyXp(25.0), Stab(6.0)] },
        FocusDef { idx: 82, days: 54, prereq: Some(81), col: 5, row: 10, title: "Брусиловск. курс", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 83, days: 54, prereq: Some(82), col: 5, row: 11, title: "Ударные армии", hint: "+30 опыт · +60 арт.", rewards: &[ArmyXp(30.0), Artillery(60.0)] },
        FocusDef { idx: 84, days: 62, prereq: Some(83), col: 5, row: 12, title: "Резервы империи", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 85, days: 81, prereq: Some(84), col: 5, row: 13, title: "Победный прорыв", hint: "Элитный дух армии · +40", rewards: &[ImproveArmySpirit, ArmyXp(40.0), WarSup(8.0)] },
        FocusDef { idx: 86, days: 24, prereq: None    , col: 6, row:  0, title: "Программа 1912", hint: "+20 опыт · +25 ПВ", rewards: &[ArmyXp(20.0), Pp(25.0)] },
        FocusDef { idx: 87, days: 42, prereq: Some(86), col: 6, row:  1, title: "Балтийские верфи", hint: "+14 ЖЛ · +20 опыт", rewards: &[Resource { kind: 2, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 88, days: 47, prereq: Some(87), col: 6, row:  2, title: "Черноморск. эскадра", hint: "+25 опыт · +5% ВП", rewards: &[ArmyXp(25.0), WarSup(5.0)] },
        FocusDef { idx: 89, days: 54, prereq: Some(88), col: 6, row:  3, title: "База Севастополь", hint: "+25 опыт · +25 ПВ", rewards: &[ArmyXp(25.0), Pp(25.0)] },
        FocusDef { idx: 90, days: 61, prereq: Some(89), col: 6, row:  4, title: "Линкоры Гангут", hint: "+30 опыт · +25 ПВ", rewards: &[ArmyXp(30.0), Pp(25.0)] },
        FocusDef { idx: 91, days: 51, prereq: Some(90), col: 6, row:  5, title: "Минные заграждения", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 92, days: 67, prereq: Some(91), col: 6, row:  6, title: "Подлодки Барс", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 93, days: 74, prereq: Some(92), col: 6, row:  7, title: "Владыка Балтики", hint: "+35 опыт · +35 ПВ", rewards: &[ArmyXp(35.0), Pp(35.0)] },
        FocusDef { idx: 94, days: 18, prereq: None    , col: 7, row:  0, title: "Офицерск. возд. шк.", hint: "+15 опыт · +20 ПВ", rewards: &[ArmyXp(15.0), Pp(20.0)] },
        FocusDef { idx: 95, days: 37, prereq: Some(94), col: 7, row:  1, title: "Заводы РБВЗ", hint: "+14 АЛ · +20 опыт", rewards: &[Resource { kind: 5, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 96, days: 44, prereq: Some(95), col: 7, row:  2, title: "Гидроавиация", hint: "+20 опыт · +25 ПВ", rewards: &[ArmyXp(20.0), Pp(25.0)] },
        FocusDef { idx: 97, days: 54, prereq: Some(96), col: 7, row:  3, title: "«Илья Муромец»", hint: "+25 опыт · +6% ВП", rewards: &[ArmyXp(25.0), WarSup(6.0)] },
        FocusDef { idx: 98, days: 47, prereq: Some(97), col: 7, row:  4, title: "Воздушн. эскадры", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 99, days: 72, prereq: Some(98), col: 7, row:  5, title: "Импер. возд. флот", hint: "+35 опыт · +30 ПВ", rewards: &[ArmyXp(35.0), Pp(30.0)] },
    ];
    static GER: [FocusDef; FOCUS_COUNT] = [
        FocusDef { idx:  0, days: 17, prereq: None    , col: 0, row:  0, title: "Блок Бетмана", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  1, days: 29, prereq: Some(0) , col: 0, row:  1, title: "Единство рейхстага", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx:  2, days: 42, prereq: Some(1) , col: 0, row:  2, title: "Место под солнцем", hint: "+10% МОН · +30 ПВ", rewards: &[PartyPop { ideo: 0, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx:  3, days: 31, prereq: Some(2) , col: 0, row:  3, title: "Тройственный союз", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  4, days: 47, prereq: Some(3) , col: 0, row:  4, title: "Военная конвенция", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx:  5, days: 63, prereq: Some(4) , col: 0, row:  5, title: "Гражданск. мир 1914", hint: "+12% МОН · +35 ПВ · -3% ВП", rewards: &[PartyPop { ideo: 0, delta: 12.0 }, Pp(35.0), WarSup(-3.0)] },
        FocusDef { idx:  6, days: 36, prereq: Some(5) , col: 0, row:  6, title: "Имперский кабинет", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  7, days: 44, prereq: Some(6) , col: 0, row:  7, title: "Придворная гвардия", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx:  8, days: 71, prereq: Some(7) , col: 0, row:  8, title: "Опора на духовенство", hint: "+200 винт. · +50 арт.", rewards: &[Rifles(200.0), Artillery(50.0)] },
        FocusDef { idx:  9, days: 38, prereq: Some(8) , col: 0, row:  9, title: "Укрепление цензуры", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 10, days: 49, prereq: Some(9) , col: 0, row: 10, title: "Трон и отечество", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 11, days: 61, prereq: Some(10), col: 0, row: 11, title: "Династич. браки", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 12, days: 52, prereq: Some(11), col: 0, row: 12, title: "Слово монарха", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 13, days: 71, prereq: Some(12), col: 0, row: 13, title: "Орденская элита", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 14, days: 78, prereq: Some(13), col: 0, row: 14, title: "Торжество короны", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 15, days: 22, prereq: None    , col: 1, row:  0, title: "Прогрессивн. блок", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 16, days: 29, prereq: Some(15), col: 1, row:  1, title: "Власть рейхстага", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 17, days: 42, prereq: Some(16), col: 1, row:  2, title: "Права рабочих", hint: "+10% ДЕМ · +30 ПВ", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx: 18, days: 34, prereq: Some(17), col: 1, row:  3, title: "Парламент. реформа", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 19, days: 52, prereq: Some(18), col: 1, row:  4, title: "Федерация земель", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 20, days: 62, prereq: Some(19), col: 1, row:  5, title: "Веймарская хартия", hint: "+10% ДЕМ · +30 ПВ", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx: 21, days: 33, prereq: Some(20), col: 1, row:  6, title: "Парламентск. комитет", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 22, days: 47, prereq: Some(21), col: 1, row:  7, title: "Свободная пресса", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 23, days: 69, prereq: Some(22), col: 1, row:  8, title: "Независимые суды", hint: "+200 винт. · +50 арт.", rewards: &[Rifles(200.0), Artillery(50.0)] },
        FocusDef { idx: 24, days: 38, prereq: Some(23), col: 1, row:  9, title: "Закон о выборах", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 25, days: 52, prereq: Some(24), col: 1, row: 10, title: "Совет министров", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 26, days: 64, prereq: Some(25), col: 1, row: 11, title: "Социальные реформы", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 27, days: 48, prereq: Some(26), col: 1, row: 12, title: "Права автономий", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 28, days: 72, prereq: Some(27), col: 1, row: 13, title: "Международн. лига", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 29, days: 79, prereq: Some(28), col: 1, row: 14, title: "Расцвет демократии", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 30, days: 16, prereq: None    , col: 2, row:  0, title: "Кружок Спартака", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 31, days: 24, prereq: Some(30), col: 2, row:  1, title: "Стачки Рура", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 32, days: 42, prereq: Some(31), col: 2, row:  2, title: "Красная гвардия", hint: "+14% КОМ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 2, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 33, days: 37, prereq: Some(32), col: 2, row:  3, title: "Всеобщий Совет", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 34, days: 44, prereq: Some(33), col: 2, row:  4, title: "Советск. заводы", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 35, days: 61, prereq: Some(34), col: 2, row:  5, title: "Красный Берлин", hint: "+14% КОМ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 2, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 36, days: 33, prereq: Some(35), col: 2, row:  6, title: "Совет народных ком.", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 37, days: 41, prereq: Some(36), col: 2, row:  7, title: "Красная печать", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 38, days: 71, prereq: Some(37), col: 2, row:  8, title: "Очищение аппарата", hint: "+14% КОМ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 2, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 39, days: 42, prereq: Some(38), col: 2, row:  9, title: "Профсоюзн. контроль", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 40, days: 52, prereq: Some(39), col: 2, row: 10, title: "Коллект. хозяйства", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 41, days: 63, prereq: Some(40), col: 2, row: 11, title: "Ликбез и школы", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 42, days: 49, prereq: Some(41), col: 2, row: 12, title: "Дворец труда", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 43, days: 73, prereq: Some(42), col: 2, row: 13, title: "Интернационал", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 44, days: 79, prereq: Some(43), col: 2, row: 14, title: "Победа пролетариата", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 45, days: 18, prereq: None    , col: 3, row:  0, title: "Пангерманск. союз", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 46, days: 24, prereq: Some(45), col: 3, row:  1, title: "Железная воля", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 47, days: 44, prereq: Some(46), col: 3, row:  2, title: "Молодой Фронт", hint: "+14% НАЦ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 3, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 48, days: 37, prereq: Some(47), col: 3, row:  3, title: "Милитаризм Кайзера", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 49, days: 48, prereq: Some(48), col: 3, row:  4, title: "Диктатура штаба", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 50, days: 62, prereq: Some(49), col: 3, row:  5, title: "Величие Рейха", hint: "+14% НАЦ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 3, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 51, days: 33, prereq: Some(50), col: 3, row:  6, title: "Молодёжн. корпуса", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 52, days: 44, prereq: Some(51), col: 3, row:  7, title: "Культ дисциплины", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 53, days: 68, prereq: Some(52), col: 3, row:  8, title: "Пропаганда воли", hint: "+14% НАЦ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 3, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 54, days: 42, prereq: Some(53), col: 3, row:  9, title: "Единый синдикат", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 55, days: 51, prereq: Some(54), col: 3, row: 10, title: "Оборона нации", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 56, days: 59, prereq: Some(55), col: 3, row: 11, title: "Границы предков", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 57, days: 47, prereq: Some(56), col: 3, row: 12, title: "Стальная партия", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 58, days: 76, prereq: Some(57), col: 3, row: 13, title: "Железный порядок", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 59, days: 77, prereq: Some(58), col: 3, row: 14, title: "Триумф нации", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 60, days: 29, prereq: None    , col: 4, row:  0, title: "Рурский бум", hint: "+18 УГ · +12 ЖЛ", rewards: &[Resource { kind: 0, amount: 18 }, Resource { kind: 2, amount: 12 }] },
        FocusDef { idx: 61, days: 33, prereq: Some(60), col: 4, row:  1, title: "Сталь Круппа", hint: "+16 ЖЛ · +14 УГ", rewards: &[Resource { kind: 2, amount: 16 }, Resource { kind: 0, amount: 14 }] },
        FocusDef { idx: 62, days: 42, prereq: Some(61), col: 4, row:  2, title: "Уголь Силезии", hint: "+18 НФ · +20 ПВ", rewards: &[Resource { kind: 1, amount: 18 }, Pp(20.0)] },
        FocusDef { idx: 63, days: 68, prereq: Some(62), col: 4, row:  3, title: "План промышл.", hint: "Улучш. дух экономики", rewards: &[ImproveEconSpirit, Pp(20.0)] },
        FocusDef { idx: 64, days: 74, prereq: Some(63), col: 4, row:  4, title: "Институт Вильгельма", hint: "+1 научная ячейка", rewards: &[ResearchSlot, Pp(15.0)] },
        FocusDef { idx: 65, days: 39, prereq: Some(64), col: 4, row:  5, title: "Алюминий Баварии", hint: "+16 АЛ · +20 ПВ", rewards: &[Resource { kind: 5, amount: 16 }, Pp(20.0)] },
        FocusDef { idx: 66, days: 33, prereq: Some(65), col: 4, row:  6, title: "Железные дороги", hint: "+30 ПВ · +5% стаб.", rewards: &[Pp(30.0), Stab(5.0)] },
        FocusDef { idx: 67, days: 44, prereq: Some(66), col: 4, row:  7, title: "Синтетич. аммиак", hint: "+16 КЧ · +12 ВЛ", rewards: &[Resource { kind: 3, amount: 16 }, Resource { kind: 4, amount: 12 }] },
        FocusDef { idx: 68, days: 53, prereq: Some(67), col: 4, row:  8, title: "Берлинск. верфи", hint: "+220 винт. · +50 арт.", rewards: &[Rifles(220.0), Artillery(50.0)] },
        FocusDef { idx: 69, days: 72, prereq: Some(68), col: 4, row:  9, title: "Вольфрам. сплавы", hint: "Улучш. дух экономики", rewards: &[ImproveEconSpirit, Stab(6.0)] },
        FocusDef { idx: 70, days: 52, prereq: Some(69), col: 4, row: 10, title: "Концерны Рейна", hint: "+35 ПВ · +6% стаб.", rewards: &[Pp(35.0), Stab(6.0)] },
        FocusDef { idx: 71, days: 79, prereq: Some(70), col: 4, row: 11, title: "Хим. картель IG", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ImproveEconSpirit, ArmyXp(15.0)] },
        FocusDef { idx: 72, days: 22, prereq: None    , col: 5, row:  0, title: "План Шлиффена", hint: "+220 винт. · +15 опыт", rewards: &[Rifles(220.0), ArmyXp(15.0)] },
        FocusDef { idx: 73, days: 33, prereq: Some(72), col: 5, row:  1, title: "Маузер 98", hint: "+260 винт. · +10 опыт", rewards: &[Rifles(260.0), ArmyXp(10.0)] },
        FocusDef { idx: 74, days: 41, prereq: Some(73), col: 5, row:  2, title: "Гаубицы Круппа", hint: "+75 арт. · +15 опыт", rewards: &[Artillery(75.0), ArmyXp(15.0)] },
        FocusDef { idx: 75, days: 62, prereq: Some(74), col: 5, row:  3, title: "Прусская школа", hint: "Реформа духа армии", rewards: &[ImproveArmySpirit, ArmyXp(20.0)] },
        FocusDef { idx: 76, days: 37, prereq: Some(75), col: 5, row:  4, title: "Большая Берта", hint: "+20 опыт · +5% ВП", rewards: &[ArmyXp(20.0), WarSup(5.0)] },
        FocusDef { idx: 77, days: 43, prereq: Some(76), col: 5, row:  5, title: "Резервные корпуса", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 78, days: 51, prereq: Some(77), col: 5, row:  6, title: "Штурмбатальоны", hint: "+90 арт. · +15 опыт", rewards: &[Artillery(90.0), ArmyXp(15.0)] },
        FocusDef { idx: 79, days: 66, prereq: Some(78), col: 5, row:  7, title: "Единый штаб", hint: "Реформа духа армии", rewards: &[ImproveArmySpirit, Rifles(200.0)] },
        FocusDef { idx: 80, days: 41, prereq: Some(79), col: 5, row:  8, title: "Инженеры Эльзаса", hint: "+240 винт. · +15 опыт", rewards: &[Rifles(240.0), ArmyXp(15.0)] },
        FocusDef { idx: 81, days: 42, prereq: Some(80), col: 5, row:  9, title: "Комитет A7V", hint: "+25 опыт · +6% стаб.", rewards: &[ArmyXp(25.0), Stab(6.0)] },
        FocusDef { idx: 82, days: 53, prereq: Some(81), col: 5, row: 10, title: "Доктрина Хутьера", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 83, days: 59, prereq: Some(82), col: 5, row: 11, title: "Элитн. гренадеры", hint: "+30 опыт · +60 арт.", rewards: &[ArmyXp(30.0), Artillery(60.0)] },
        FocusDef { idx: 84, days: 64, prereq: Some(83), col: 5, row: 12, title: "Артилл. вал", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 85, days: 83, prereq: Some(84), col: 5, row: 13, title: "Кампфгруппы", hint: "Элитный дух армии · +40", rewards: &[ImproveArmySpirit, ArmyXp(40.0), WarSup(8.0)] },
        FocusDef { idx: 86, days: 26, prereq: None    , col: 6, row:  0, title: "Флот Тирпица", hint: "+20 опыт · +25 ПВ", rewards: &[ArmyXp(20.0), Pp(25.0)] },
        FocusDef { idx: 87, days: 38, prereq: Some(86), col: 6, row:  1, title: "Верфи Киля", hint: "+14 ЖЛ · +20 опыт", rewards: &[Resource { kind: 2, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 88, days: 42, prereq: Some(87), col: 6, row:  2, title: "Кильский канал", hint: "+25 опыт · +5% ВП", rewards: &[ArmyXp(25.0), WarSup(5.0)] },
        FocusDef { idx: 89, days: 52, prereq: Some(88), col: 6, row:  3, title: "База Вильгельмсх.", hint: "+25 опыт · +25 ПВ", rewards: &[ArmyXp(25.0), Pp(25.0)] },
        FocusDef { idx: 90, days: 62, prereq: Some(89), col: 6, row:  4, title: "Дредноуты Кайзера", hint: "+30 опыт · +25 ПВ", rewards: &[ArmyXp(30.0), Pp(25.0)] },
        FocusDef { idx: 91, days: 47, prereq: Some(90), col: 6, row:  5, title: "Подводная война", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 92, days: 66, prereq: Some(91), col: 6, row:  6, title: "Крейсерск. рейды", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 93, days: 73, prereq: Some(92), col: 6, row:  7, title: "Флот Откр. моря", hint: "+35 опыт · +35 ПВ", rewards: &[ArmyXp(35.0), Pp(35.0)] },
        FocusDef { idx: 94, days: 18, prereq: None    , col: 7, row:  0, title: "Цеппелины", hint: "+15 опыт · +20 ПВ", rewards: &[ArmyXp(15.0), Pp(20.0)] },
        FocusDef { idx: 95, days: 38, prereq: Some(94), col: 7, row:  1, title: "Заводы Фоккера", hint: "+14 АЛ · +20 опыт", rewards: &[Resource { kind: 5, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 96, days: 44, prereq: Some(95), col: 7, row:  2, title: "Альбатросы", hint: "+20 опыт · +25 ПВ", rewards: &[ArmyXp(20.0), Pp(25.0)] },
        FocusDef { idx: 97, days: 54, prereq: Some(96), col: 7, row:  3, title: "Воздушные цирки", hint: "+25 опыт · +6% ВП", rewards: &[ArmyXp(25.0), WarSup(6.0)] },
        FocusDef { idx: 98, days: 51, prereq: Some(97), col: 7, row:  4, title: "Дальние бомберы", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 99, days: 74, prereq: Some(98), col: 7, row:  5, title: "Luftstreitkräfte", hint: "+35 опыт · +30 ПВ", rewards: &[ArmyXp(35.0), Pp(30.0)] },
    ];
    static AUH: [FocusDef; FOCUS_COUNT] = [
        FocusDef { idx:  0, days: 16, prereq: None    , col: 0, row:  0, title: "Единство империи", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  1, days: 32, prereq: Some(0) , col: 0, row:  1, title: "Австро-венг. диалог", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx:  2, days: 43, prereq: Some(1) , col: 0, row:  2, title: "Балканск. политика", hint: "+10% МОН · +30 ПВ", rewards: &[PartyPop { ideo: 0, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx:  3, days: 37, prereq: Some(2) , col: 0, row:  3, title: "Пакт с Берлином", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  4, days: 44, prereq: Some(3) , col: 0, row:  4, title: "Совет короны", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx:  5, days: 63, prereq: Some(4) , col: 0, row:  5, title: "Держава Габсбургов", hint: "+12% МОН · +35 ПВ · -3% ВП", rewards: &[PartyPop { ideo: 0, delta: 12.0 }, Pp(35.0), WarSup(-3.0)] },
        FocusDef { idx:  6, days: 36, prereq: Some(5) , col: 0, row:  6, title: "Имперский кабинет", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  7, days: 44, prereq: Some(6) , col: 0, row:  7, title: "Придворная гвардия", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx:  8, days: 71, prereq: Some(7) , col: 0, row:  8, title: "Опора на духовенство", hint: "+200 винт. · +50 арт.", rewards: &[Rifles(200.0), Artillery(50.0)] },
        FocusDef { idx:  9, days: 38, prereq: Some(8) , col: 0, row:  9, title: "Укрепление цензуры", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 10, days: 49, prereq: Some(9) , col: 0, row: 10, title: "Трон и отечество", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 11, days: 61, prereq: Some(10), col: 0, row: 11, title: "Династич. браки", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 12, days: 52, prereq: Some(11), col: 0, row: 12, title: "Слово монарха", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 13, days: 71, prereq: Some(12), col: 0, row: 13, title: "Орденская элита", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 14, days: 78, prereq: Some(13), col: 0, row: 14, title: "Торжество короны", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 15, days: 22, prereq: None    , col: 1, row:  0, title: "Парламент Вены", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 16, days: 27, prereq: Some(15), col: 1, row:  1, title: "Права народов", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 17, days: 42, prereq: Some(16), col: 1, row:  2, title: "Дунайская хартия", hint: "+10% ДЕМ · +30 ПВ", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx: 18, days: 32, prereq: Some(17), col: 1, row:  3, title: "Союз республик", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 19, days: 47, prereq: Some(18), col: 1, row:  4, title: "Свободн. собрания", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 20, days: 64, prereq: Some(19), col: 1, row:  5, title: "Соединён. Штаты", hint: "+10% ДЕМ · +30 ПВ", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx: 21, days: 33, prereq: Some(20), col: 1, row:  6, title: "Парламентск. комитет", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 22, days: 47, prereq: Some(21), col: 1, row:  7, title: "Свободная пресса", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 23, days: 69, prereq: Some(22), col: 1, row:  8, title: "Независимые суды", hint: "+200 винт. · +50 арт.", rewards: &[Rifles(200.0), Artillery(50.0)] },
        FocusDef { idx: 24, days: 38, prereq: Some(23), col: 1, row:  9, title: "Закон о выборах", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 25, days: 52, prereq: Some(24), col: 1, row: 10, title: "Совет министров", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 26, days: 64, prereq: Some(25), col: 1, row: 11, title: "Социальные реформы", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 27, days: 48, prereq: Some(26), col: 1, row: 12, title: "Права автономий", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 28, days: 72, prereq: Some(27), col: 1, row: 13, title: "Международн. лига", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 29, days: 79, prereq: Some(28), col: 1, row: 14, title: "Расцвет демократии", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 30, days: 18, prereq: None    , col: 2, row:  0, title: "Венский съезд", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 31, days: 27, prereq: Some(30), col: 2, row:  1, title: "Стачки в Богемии", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 32, days: 43, prereq: Some(31), col: 2, row:  2, title: "Советы Будапешта", hint: "+14% КОМ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 2, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 33, days: 37, prereq: Some(32), col: 2, row:  3, title: "Красная Дунайская", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 34, days: 51, prereq: Some(33), col: 2, row:  4, title: "Народн. контроль", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 35, days: 64, prereq: Some(34), col: 2, row:  5, title: "Дунайск. Коммуна", hint: "+14% КОМ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 2, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 36, days: 33, prereq: Some(35), col: 2, row:  6, title: "Совет народных ком.", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 37, days: 41, prereq: Some(36), col: 2, row:  7, title: "Красная печать", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 38, days: 71, prereq: Some(37), col: 2, row:  8, title: "Очищение аппарата", hint: "+14% КОМ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 2, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 39, days: 42, prereq: Some(38), col: 2, row:  9, title: "Профсоюзн. контроль", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 40, days: 52, prereq: Some(39), col: 2, row: 10, title: "Коллект. хозяйства", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 41, days: 63, prereq: Some(40), col: 2, row: 11, title: "Ликбез и школы", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 42, days: 49, prereq: Some(41), col: 2, row: 12, title: "Дворец труда", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 43, days: 73, prereq: Some(42), col: 2, row: 13, title: "Интернационал", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 44, days: 79, prereq: Some(43), col: 2, row: 14, title: "Победа пролетариата", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 45, days: 16, prereq: None    , col: 3, row:  0, title: "Национал. лига", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 46, days: 28, prereq: Some(45), col: 3, row:  1, title: "Имперская стража", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 47, days: 41, prereq: Some(46), col: 3, row:  2, title: "Поход на Балканы", hint: "+14% НАЦ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 3, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 48, days: 34, prereq: Some(47), col: 3, row:  3, title: "Воля Вены", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 49, days: 51, prereq: Some(48), col: 3, row:  4, title: "Сильный штаб", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 50, days: 61, prereq: Some(49), col: 3, row:  5, title: "Великая Австрия", hint: "+14% НАЦ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 3, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 51, days: 33, prereq: Some(50), col: 3, row:  6, title: "Молодёжн. корпуса", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 52, days: 44, prereq: Some(51), col: 3, row:  7, title: "Культ дисциплины", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 53, days: 68, prereq: Some(52), col: 3, row:  8, title: "Пропаганда воли", hint: "+14% НАЦ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 3, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 54, days: 42, prereq: Some(53), col: 3, row:  9, title: "Единый синдикат", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 55, days: 51, prereq: Some(54), col: 3, row: 10, title: "Оборона нации", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 56, days: 59, prereq: Some(55), col: 3, row: 11, title: "Границы предков", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 57, days: 47, prereq: Some(56), col: 3, row: 12, title: "Стальная партия", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 58, days: 76, prereq: Some(57), col: 3, row: 13, title: "Железный порядок", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 59, days: 77, prereq: Some(58), col: 3, row: 14, title: "Триумф нации", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 60, days: 26, prereq: None    , col: 4, row:  0, title: "Галицийск. нефть", hint: "+18 УГ · +12 ЖЛ", rewards: &[Resource { kind: 0, amount: 18 }, Resource { kind: 2, amount: 12 }] },
        FocusDef { idx: 61, days: 33, prereq: Some(60), col: 4, row:  1, title: "Шахты Богемии", hint: "+16 ЖЛ · +14 УГ", rewards: &[Resource { kind: 2, amount: 16 }, Resource { kind: 0, amount: 14 }] },
        FocusDef { idx: 62, days: 46, prereq: Some(61), col: 4, row:  2, title: "Штирийская сталь", hint: "+18 НФ · +20 ПВ", rewards: &[Resource { kind: 1, amount: 18 }, Pp(20.0)] },
        FocusDef { idx: 63, days: 68, prereq: Some(62), col: 4, row:  3, title: "Модерниз. Вены", hint: "Улучш. дух экономики", rewards: &[ImproveEconSpirit, Pp(20.0)] },
        FocusDef { idx: 64, days: 73, prereq: Some(63), col: 4, row:  4, title: "Венская академия", hint: "+1 научная ячейка", rewards: &[ResearchSlot, Pp(15.0)] },
        FocusDef { idx: 65, days: 41, prereq: Some(64), col: 4, row:  5, title: "Бокситы Венгрии", hint: "+16 АЛ · +20 ПВ", rewards: &[Resource { kind: 5, amount: 16 }, Pp(20.0)] },
        FocusDef { idx: 66, days: 32, prereq: Some(65), col: 4, row:  6, title: "Дунайск. торговля", hint: "+30 ПВ · +5% стаб.", rewards: &[Pp(30.0), Stab(5.0)] },
        FocusDef { idx: 67, days: 48, prereq: Some(66), col: 4, row:  7, title: "Карпат. вольфрам", hint: "+16 КЧ · +12 ВЛ", rewards: &[Resource { kind: 3, amount: 16 }, Resource { kind: 4, amount: 12 }] },
        FocusDef { idx: 68, days: 52, prereq: Some(67), col: 4, row:  8, title: "Заводы Шкода", hint: "+220 винт. · +50 арт.", rewards: &[Rifles(220.0), Artillery(50.0)] },
        FocusDef { idx: 69, days: 71, prereq: Some(68), col: 4, row:  9, title: "Железн. узел Праги", hint: "Улучш. дух экономики", rewards: &[ImproveEconSpirit, Stab(6.0)] },
        FocusDef { idx: 70, days: 51, prereq: Some(69), col: 4, row: 10, title: "Венгер. хлеб", hint: "+35 ПВ · +6% стаб.", rewards: &[Pp(35.0), Stab(6.0)] },
        FocusDef { idx: 71, days: 81, prereq: Some(70), col: 4, row: 11, title: "Пражский политех", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ImproveEconSpirit, ArmyXp(15.0)] },
        FocusDef { idx: 72, days: 24, prereq: None    , col: 5, row:  0, title: "Реформа Конрада", hint: "+220 винт. · +15 опыт", rewards: &[Rifles(220.0), ArmyXp(15.0)] },
        FocusDef { idx: 73, days: 31, prereq: Some(72), col: 5, row:  1, title: "Манлихер M95", hint: "+260 винт. · +10 опыт", rewards: &[Rifles(260.0), ArmyXp(10.0)] },
        FocusDef { idx: 74, days: 42, prereq: Some(73), col: 5, row:  2, title: "Мортиры 305мм", hint: "+75 арт. · +15 опыт", rewards: &[Artillery(75.0), ArmyXp(15.0)] },
        FocusDef { idx: 75, days: 67, prereq: Some(74), col: 5, row:  3, title: "Единое команд.", hint: "Реформа духа армии", rewards: &[ImproveArmySpirit, ArmyXp(20.0)] },
        FocusDef { idx: 76, days: 42, prereq: Some(75), col: 5, row:  4, title: "Альпийск. стрелки", hint: "+20 опыт · +5% ВП", rewards: &[ArmyXp(20.0), WarSup(5.0)] },
        FocusDef { idx: 77, days: 44, prereq: Some(76), col: 5, row:  5, title: "Гонвед и Ландвер", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 78, days: 56, prereq: Some(77), col: 5, row:  6, title: "Крепость Перемышль", hint: "+90 арт. · +15 опыт", rewards: &[Artillery(90.0), ArmyXp(15.0)] },
        FocusDef { idx: 79, days: 71, prereq: Some(78), col: 5, row:  7, title: "Штаб k.u.k.", hint: "Реформа духа армии", rewards: &[ImproveArmySpirit, Rifles(200.0)] },
        FocusDef { idx: 80, days: 44, prereq: Some(79), col: 5, row:  8, title: "Тирольск. оборона", hint: "+240 винт. · +15 опыт", rewards: &[Rifles(240.0), ArmyXp(15.0)] },
        FocusDef { idx: 81, days: 39, prereq: Some(80), col: 5, row:  9, title: "Бронепоезда", hint: "+25 опыт · +6% стаб.", rewards: &[ArmyXp(25.0), Stab(6.0)] },
        FocusDef { idx: 82, days: 51, prereq: Some(81), col: 5, row: 10, title: "Ударный кулак", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 83, days: 57, prereq: Some(82), col: 5, row: 11, title: "Карпатск. егеря", hint: "+30 опыт · +60 арт.", rewards: &[ArmyXp(30.0), Artillery(60.0)] },
        FocusDef { idx: 84, days: 62, prereq: Some(83), col: 5, row: 12, title: "Тяжёлые гаубицы", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 85, days: 82, prereq: Some(84), col: 5, row: 13, title: "Железная стена", hint: "Элитный дух армии · +40", rewards: &[ImproveArmySpirit, ArmyXp(40.0), WarSup(8.0)] },
        FocusDef { idx: 86, days: 26, prereq: None    , col: 6, row:  0, title: "База Пола", hint: "+20 опыт · +25 ПВ", rewards: &[ArmyXp(20.0), Pp(25.0)] },
        FocusDef { idx: 87, days: 34, prereq: Some(86), col: 6, row:  1, title: "Верфи Триеста", hint: "+14 ЖЛ · +20 опыт", rewards: &[Resource { kind: 2, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 88, days: 42, prereq: Some(87), col: 6, row:  2, title: "Тегеттхофф", hint: "+25 опыт · +5% ВП", rewards: &[ArmyXp(25.0), WarSup(5.0)] },
        FocusDef { idx: 89, days: 54, prereq: Some(88), col: 6, row:  3, title: "Порт Фиуме", hint: "+25 опыт · +25 ПВ", rewards: &[ArmyXp(25.0), Pp(25.0)] },
        FocusDef { idx: 90, days: 62, prereq: Some(89), col: 6, row:  4, title: "Оборона Адриатики", hint: "+30 опыт · +25 ПВ", rewards: &[ArmyXp(30.0), Pp(25.0)] },
        FocusDef { idx: 91, days: 46, prereq: Some(90), col: 6, row:  5, title: "Подлодки SM U", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 92, days: 66, prereq: Some(91), col: 6, row:  6, title: "Дунайск. флотилия", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 93, days: 77, prereq: Some(92), col: 6, row:  7, title: "Владыка залива", hint: "+35 опыт · +35 ПВ", rewards: &[ArmyXp(35.0), Pp(35.0)] },
        FocusDef { idx: 94, days: 23, prereq: None    , col: 7, row:  0, title: "Импер. авиапарк", hint: "+15 опыт · +20 ПВ", rewards: &[ArmyXp(15.0), Pp(20.0)] },
        FocusDef { idx: 95, days: 34, prereq: Some(94), col: 7, row:  1, title: "Заводы Лонер", hint: "+14 АЛ · +20 опыт", rewards: &[Resource { kind: 5, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 96, days: 44, prereq: Some(95), col: 7, row:  2, title: "Альпийск. лётчики", hint: "+20 опыт · +25 ПВ", rewards: &[ArmyXp(20.0), Pp(25.0)] },
        FocusDef { idx: 97, days: 53, prereq: Some(96), col: 7, row:  3, title: "Горная разведка", hint: "+25 опыт · +6% ВП", rewards: &[ArmyXp(25.0), WarSup(6.0)] },
        FocusDef { idx: 98, days: 52, prereq: Some(97), col: 7, row:  4, title: "Бомб. эскадры", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 99, days: 69, prereq: Some(98), col: 7, row:  5, title: "Luftfahrtruppen", hint: "+35 опыт · +30 ПВ", rewards: &[ArmyXp(35.0), Pp(30.0)] },
    ];
    static FRA: [FocusDef; FOCUS_COUNT] = [
        FocusDef { idx:  0, days: 17, prereq: None    , col: 0, row:  0, title: "Аксьон Франсез", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  1, days: 26, prereq: Some(0) , col: 0, row:  1, title: "Союз роялистов", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx:  2, days: 41, prereq: Some(1) , col: 0, row:  2, title: "Слово маршалов", hint: "+10% МОН · +30 ПВ", rewards: &[PartyPop { ideo: 0, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx:  3, days: 32, prereq: Some(2) , col: 0, row:  3, title: "Реставрация короны", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  4, days: 48, prereq: Some(3) , col: 0, row:  4, title: "Католический пакт", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx:  5, days: 62, prereq: Some(4) , col: 0, row:  5, title: "Королевство Франция", hint: "+12% МОН · +35 ПВ · -3% ВП", rewards: &[PartyPop { ideo: 0, delta: 12.0 }, Pp(35.0), WarSup(-3.0)] },
        FocusDef { idx:  6, days: 36, prereq: Some(5) , col: 0, row:  6, title: "Имперский кабинет", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  7, days: 44, prereq: Some(6) , col: 0, row:  7, title: "Придворная гвардия", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx:  8, days: 71, prereq: Some(7) , col: 0, row:  8, title: "Опора на духовенство", hint: "+200 винт. · +50 арт.", rewards: &[Rifles(200.0), Artillery(50.0)] },
        FocusDef { idx:  9, days: 38, prereq: Some(8) , col: 0, row:  9, title: "Укрепление цензуры", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 10, days: 49, prereq: Some(9) , col: 0, row: 10, title: "Трон и отечество", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 11, days: 61, prereq: Some(10), col: 0, row: 11, title: "Династич. браки", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 12, days: 52, prereq: Some(11), col: 0, row: 12, title: "Слово монарха", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 13, days: 71, prereq: Some(12), col: 0, row: 13, title: "Орденская элита", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 14, days: 78, prereq: Some(13), col: 0, row: 14, title: "Торжество короны", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 15, days: 22, prereq: None    , col: 1, row:  0, title: "Священный союз", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 16, days: 27, prereq: Some(15), col: 1, row:  1, title: "Третья республика", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 17, days: 43, prereq: Some(16), col: 1, row:  2, title: "Единство палат", hint: "+10% ДЕМ · +30 ПВ", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx: 18, days: 32, prereq: Some(17), col: 1, row:  3, title: "Укрепить Антанту", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 19, days: 46, prereq: Some(18), col: 1, row:  4, title: "Колониальн. совет", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 20, days: 63, prereq: Some(19), col: 1, row:  5, title: "Воля Республики", hint: "+10% ДЕМ · +30 ПВ", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx: 21, days: 33, prereq: Some(20), col: 1, row:  6, title: "Парламентск. комитет", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 22, days: 47, prereq: Some(21), col: 1, row:  7, title: "Свободная пресса", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 23, days: 69, prereq: Some(22), col: 1, row:  8, title: "Независимые суды", hint: "+200 винт. · +50 арт.", rewards: &[Rifles(200.0), Artillery(50.0)] },
        FocusDef { idx: 24, days: 38, prereq: Some(23), col: 1, row:  9, title: "Закон о выборах", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 25, days: 52, prereq: Some(24), col: 1, row: 10, title: "Совет министров", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 26, days: 64, prereq: Some(25), col: 1, row: 11, title: "Социальные реформы", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 27, days: 48, prereq: Some(26), col: 1, row: 12, title: "Права автономий", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 28, days: 72, prereq: Some(27), col: 1, row: 13, title: "Международн. лига", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 29, days: 79, prereq: Some(28), col: 1, row: 14, title: "Расцвет демократии", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 30, days: 22, prereq: None    , col: 2, row:  0, title: "Наследие Коммуны", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 31, days: 27, prereq: Some(30), col: 2, row:  1, title: "Стачки Лиона", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 32, days: 42, prereq: Some(31), col: 2, row:  2, title: "Красная гвардия", hint: "+14% КОМ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 2, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 33, days: 32, prereq: Some(32), col: 2, row:  3, title: "Фронт рабочих", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 34, days: 51, prereq: Some(33), col: 2, row:  4, title: "Национализация", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 35, days: 62, prereq: Some(34), col: 2, row:  5, title: "Соц. Республика", hint: "+14% КОМ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 2, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 36, days: 33, prereq: Some(35), col: 2, row:  6, title: "Совет народных ком.", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 37, days: 41, prereq: Some(36), col: 2, row:  7, title: "Красная печать", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 38, days: 71, prereq: Some(37), col: 2, row:  8, title: "Очищение аппарата", hint: "+14% КОМ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 2, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 39, days: 42, prereq: Some(38), col: 2, row:  9, title: "Профсоюзн. контроль", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 40, days: 52, prereq: Some(39), col: 2, row: 10, title: "Коллект. хозяйства", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 41, days: 63, prereq: Some(40), col: 2, row: 11, title: "Ликбез и школы", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 42, days: 49, prereq: Some(41), col: 2, row: 12, title: "Дворец труда", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 43, days: 73, prereq: Some(42), col: 2, row: 13, title: "Интернационал", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 44, days: 79, prereq: Some(43), col: 2, row: 14, title: "Победа пролетариата", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 45, days: 16, prereq: None    , col: 3, row:  0, title: "Лига патриотов", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 46, days: 24, prereq: Some(45), col: 3, row:  1, title: "Реваншизм", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 47, days: 38, prereq: Some(46), col: 3, row:  2, title: "Память об Эльзасе", hint: "+14% НАЦ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 3, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 48, days: 32, prereq: Some(47), col: 3, row:  3, title: "Стальная Франция", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 49, days: 49, prereq: Some(48), col: 3, row:  4, title: "Нац. диктатура", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 50, days: 62, prereq: Some(49), col: 3, row:  5, title: "Великая Нация", hint: "+14% НАЦ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 3, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 51, days: 33, prereq: Some(50), col: 3, row:  6, title: "Молодёжн. корпуса", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 52, days: 44, prereq: Some(51), col: 3, row:  7, title: "Культ дисциплины", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 53, days: 68, prereq: Some(52), col: 3, row:  8, title: "Пропаганда воли", hint: "+14% НАЦ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 3, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 54, days: 42, prereq: Some(53), col: 3, row:  9, title: "Единый синдикат", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 55, days: 51, prereq: Some(54), col: 3, row: 10, title: "Оборона нации", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 56, days: 59, prereq: Some(55), col: 3, row: 11, title: "Границы предков", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 57, days: 47, prereq: Some(56), col: 3, row: 12, title: "Стальная партия", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 58, days: 76, prereq: Some(57), col: 3, row: 13, title: "Железный порядок", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 59, days: 77, prereq: Some(58), col: 3, row: 14, title: "Триумф нации", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 60, days: 26, prereq: None    , col: 4, row:  0, title: "Бокситы Прованса", hint: "+18 УГ · +12 ЖЛ", rewards: &[Resource { kind: 0, amount: 18 }, Resource { kind: 2, amount: 12 }] },
        FocusDef { idx: 61, days: 36, prereq: Some(60), col: 4, row:  1, title: "Железо Лотарингии", hint: "+16 ЖЛ · +14 УГ", rewards: &[Resource { kind: 2, amount: 16 }, Resource { kind: 0, amount: 14 }] },
        FocusDef { idx: 62, days: 43, prereq: Some(61), col: 4, row:  2, title: "Уголь Па-де-Кале", hint: "+18 НФ · +20 ПВ", rewards: &[Resource { kind: 1, amount: 18 }, Pp(20.0)] },
        FocusDef { idx: 63, days: 68, prereq: Some(62), col: 4, row:  3, title: "План промышл.", hint: "Улучш. дух экономики", rewards: &[ImproveEconSpirit, Pp(20.0)] },
        FocusDef { idx: 64, days: 73, prereq: Some(63), col: 4, row:  4, title: "Сорбонна и наука", hint: "+1 научная ячейка", rewards: &[ResearchSlot, Pp(15.0)] },
        FocusDef { idx: 65, days: 38, prereq: Some(64), col: 4, row:  5, title: "Заводы Рено", hint: "+16 АЛ · +20 ПВ", rewards: &[Resource { kind: 5, amount: 16 }, Pp(20.0)] },
        FocusDef { idx: 66, days: 33, prereq: Some(65), col: 4, row:  6, title: "Парижск. арсеналы", hint: "+30 ПВ · +5% стаб.", rewards: &[Pp(30.0), Stab(5.0)] },
        FocusDef { idx: 67, days: 44, prereq: Some(66), col: 4, row:  7, title: "Каучук Индокитая", hint: "+16 КЧ · +12 ВЛ", rewards: &[Resource { kind: 3, amount: 16 }, Resource { kind: 4, amount: 12 }] },
        FocusDef { idx: 68, days: 57, prereq: Some(67), col: 4, row:  8, title: "Заводы Шнейдер", hint: "+220 винт. · +50 арт.", rewards: &[Rifles(220.0), Artillery(50.0)] },
        FocusDef { idx: 69, days: 73, prereq: Some(68), col: 4, row:  9, title: "Лионский шёлк", hint: "Улучш. дух экономики", rewards: &[ImproveEconSpirit, Stab(6.0)] },
        FocusDef { idx: 70, days: 49, prereq: Some(69), col: 4, row: 10, title: "Сеть каналов", hint: "+35 ПВ · +6% стаб.", rewards: &[Pp(35.0), Stab(6.0)] },
        FocusDef { idx: 71, days: 76, prereq: Some(70), col: 4, row: 11, title: "Политехникум", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ImproveEconSpirit, ArmyXp(15.0)] },
        FocusDef { idx: 72, days: 23, prereq: None    , col: 5, row:  0, title: "Закон о 3 годах", hint: "+220 винт. · +15 опыт", rewards: &[Rifles(220.0), ArmyXp(15.0)] },
        FocusDef { idx: 73, days: 34, prereq: Some(72), col: 5, row:  1, title: "Пушки 75мм", hint: "+260 винт. · +10 опыт", rewards: &[Rifles(260.0), ArmyXp(10.0)] },
        FocusDef { idx: 74, days: 39, prereq: Some(73), col: 5, row:  2, title: "Винтовка Лебеля", hint: "+75 арт. · +15 опыт", rewards: &[Artillery(75.0), ArmyXp(15.0)] },
        FocusDef { idx: 75, days: 64, prereq: Some(74), col: 5, row:  3, title: "Стандарты армии", hint: "Реформа духа армии", rewards: &[ImproveArmySpirit, ArmyXp(20.0)] },
        FocusDef { idx: 76, days: 42, prereq: Some(75), col: 5, row:  4, title: "План XVII", hint: "+20 опыт · +5% ВП", rewards: &[ArmyXp(20.0), WarSup(5.0)] },
        FocusDef { idx: 77, days: 44, prereq: Some(76), col: 5, row:  5, title: "Форты Вердена", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 78, days: 53, prereq: Some(77), col: 5, row:  6, title: "Иностран. легион", hint: "+90 арт. · +15 опыт", rewards: &[Artillery(90.0), ArmyXp(15.0)] },
        FocusDef { idx: 79, days: 69, prereq: Some(78), col: 5, row:  7, title: "Тактика Фоша", hint: "Реформа духа армии", rewards: &[ImproveArmySpirit, Rifles(200.0)] },
        FocusDef { idx: 80, days: 42, prereq: Some(79), col: 5, row:  8, title: "Танки Рено FT", hint: "+240 винт. · +15 опыт", rewards: &[Rifles(240.0), ArmyXp(15.0)] },
        FocusDef { idx: 81, days: 36, prereq: Some(80), col: 5, row:  9, title: "Тяж. артиллерия", hint: "+25 опыт · +6% стаб.", rewards: &[ArmyXp(25.0), Stab(6.0)] },
        FocusDef { idx: 82, days: 54, prereq: Some(81), col: 5, row: 10, title: "Огневой вал", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 83, days: 54, prereq: Some(82), col: 5, row: 11, title: "Бронекулак", hint: "+30 опыт · +60 арт.", rewards: &[ArmyXp(30.0), Artillery(60.0)] },
        FocusDef { idx: 84, days: 64, prereq: Some(83), col: 5, row: 12, title: "Штаб маршала", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 85, days: 84, prereq: Some(84), col: 5, row: 13, title: "Победа на Марне", hint: "Элитный дух армии · +40", rewards: &[ImproveArmySpirit, ArmyXp(40.0), WarSup(8.0)] },
        FocusDef { idx: 86, days: 24, prereq: None    , col: 6, row:  0, title: "Флот Средиземн.", hint: "+20 опыт · +25 ПВ", rewards: &[ArmyXp(20.0), Pp(25.0)] },
        FocusDef { idx: 87, days: 38, prereq: Some(86), col: 6, row:  1, title: "База Тулон", hint: "+14 ЖЛ · +20 опыт", rewards: &[Resource { kind: 2, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 88, days: 41, prereq: Some(87), col: 6, row:  2, title: "Линкоры Курбэ", hint: "+25 опыт · +5% ВП", rewards: &[ArmyXp(25.0), WarSup(5.0)] },
        FocusDef { idx: 89, days: 54, prereq: Some(88), col: 6, row:  3, title: "Порт Брест", hint: "+25 опыт · +25 ПВ", rewards: &[ArmyXp(25.0), Pp(25.0)] },
        FocusDef { idx: 90, days: 62, prereq: Some(89), col: 6, row:  4, title: "Конвои Атлантики", hint: "+30 опыт · +25 ПВ", rewards: &[ArmyXp(30.0), Pp(25.0)] },
        FocusDef { idx: 91, days: 51, prereq: Some(90), col: 6, row:  5, title: "Атлантич. мины", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 92, days: 68, prereq: Some(91), col: 6, row:  6, title: "Эскорт. эсминцы", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 93, days: 74, prereq: Some(92), col: 6, row:  7, title: "Флот Империи", hint: "+35 опыт · +35 ПВ", rewards: &[ArmyXp(35.0), Pp(35.0)] },
        FocusDef { idx: 94, days: 22, prereq: None    , col: 7, row:  0, title: "Школа Блерио", hint: "+15 опыт · +20 ПВ", rewards: &[ArmyXp(15.0), Pp(20.0)] },
        FocusDef { idx: 95, days: 33, prereq: Some(94), col: 7, row:  1, title: "Заводы СПАД", hint: "+14 АЛ · +20 опыт", rewards: &[Resource { kind: 5, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 96, days: 44, prereq: Some(95), col: 7, row:  2, title: "Истреб. Ньюпор", hint: "+20 опыт · +25 ПВ", rewards: &[ArmyXp(20.0), Pp(25.0)] },
        FocusDef { idx: 97, days: 57, prereq: Some(96), col: 7, row:  3, title: "Разведка фронта", hint: "+25 опыт · +6% ВП", rewards: &[ArmyXp(25.0), WarSup(6.0)] },
        FocusDef { idx: 98, days: 48, prereq: Some(97), col: 7, row:  4, title: "Бомб. эскадрильи", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 99, days: 74, prereq: Some(98), col: 7, row:  5, title: "Aéronautique", hint: "+35 опыт · +30 ПВ", rewards: &[ArmyXp(35.0), Pp(30.0)] },
    ];
    static BRI: [FocusDef; FOCUS_COUNT] = [
        FocusDef { idx:  0, days: 21, prereq: None    , col: 0, row:  0, title: "Закон о парламенте", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  1, days: 24, prereq: Some(0) , col: 0, row:  1, title: "Имперск. конфер.", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx:  2, days: 43, prereq: Some(1) , col: 0, row:  2, title: "Связь с доминионами", hint: "+10% МОН · +30 ПВ", rewards: &[PartyPop { ideo: 0, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx:  3, days: 31, prereq: Some(2) , col: 0, row:  3, title: "Колониальн. служба", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  4, days: 47, prereq: Some(3) , col: 0, row:  4, title: "Индийский совет", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx:  5, days: 66, prereq: Some(4) , col: 0, row:  5, title: "Владычица морей", hint: "+12% МОН · +35 ПВ · -3% ВП", rewards: &[PartyPop { ideo: 0, delta: 12.0 }, Pp(35.0), WarSup(-3.0)] },
        FocusDef { idx:  6, days: 36, prereq: Some(5) , col: 0, row:  6, title: "Имперский кабинет", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  7, days: 44, prereq: Some(6) , col: 0, row:  7, title: "Придворная гвардия", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx:  8, days: 71, prereq: Some(7) , col: 0, row:  8, title: "Опора на духовенство", hint: "+200 винт. · +50 арт.", rewards: &[Rifles(200.0), Artillery(50.0)] },
        FocusDef { idx:  9, days: 38, prereq: Some(8) , col: 0, row:  9, title: "Укрепление цензуры", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 10, days: 49, prereq: Some(9) , col: 0, row: 10, title: "Трон и отечество", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 11, days: 61, prereq: Some(10), col: 0, row: 11, title: "Династич. браки", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 12, days: 52, prereq: Some(11), col: 0, row: 12, title: "Слово монарха", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 13, days: 71, prereq: Some(12), col: 0, row: 13, title: "Орденская элита", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 14, days: 78, prereq: Some(13), col: 0, row: 14, title: "Торжество короны", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 15, days: 16, prereq: None    , col: 1, row:  0, title: "Либеральн. реформа", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 16, days: 26, prereq: Some(15), col: 1, row:  1, title: "Союз лейбористов", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 17, days: 38, prereq: Some(16), col: 1, row:  2, title: "Гомруль Ирландии", hint: "+10% ДЕМ · +30 ПВ", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx: 18, days: 36, prereq: Some(17), col: 1, row:  3, title: "Открытые рынки", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 19, days: 46, prereq: Some(18), col: 1, row:  4, title: "Всеобщее право", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 20, days: 61, prereq: Some(19), col: 1, row:  5, title: "Народная Империя", hint: "+10% ДЕМ · +30 ПВ", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx: 21, days: 33, prereq: Some(20), col: 1, row:  6, title: "Парламентск. комитет", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 22, days: 47, prereq: Some(21), col: 1, row:  7, title: "Свободная пресса", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 23, days: 69, prereq: Some(22), col: 1, row:  8, title: "Независимые суды", hint: "+200 винт. · +50 арт.", rewards: &[Rifles(200.0), Artillery(50.0)] },
        FocusDef { idx: 24, days: 38, prereq: Some(23), col: 1, row:  9, title: "Закон о выборах", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 25, days: 52, prereq: Some(24), col: 1, row: 10, title: "Совет министров", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 26, days: 64, prereq: Some(25), col: 1, row: 11, title: "Социальные реформы", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 27, days: 48, prereq: Some(26), col: 1, row: 12, title: "Права автономий", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 28, days: 72, prereq: Some(27), col: 1, row: 13, title: "Международн. лига", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 29, days: 79, prereq: Some(28), col: 1, row: 14, title: "Расцвет демократии", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 30, days: 21, prereq: None    , col: 2, row:  0, title: "Брит. соцпартия", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 31, days: 24, prereq: Some(30), col: 2, row:  1, title: "Стачки шахтёров", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 32, days: 44, prereq: Some(31), col: 2, row:  2, title: "Советы Уэльса", hint: "+14% КОМ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 2, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 33, days: 34, prereq: Some(32), col: 2, row:  3, title: "Красная Британия", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 34, days: 51, prereq: Some(33), col: 2, row:  4, title: "Общие заводы", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 35, days: 62, prereq: Some(34), col: 2, row:  5, title: "Союз Коммун", hint: "+14% КОМ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 2, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 36, days: 33, prereq: Some(35), col: 2, row:  6, title: "Совет народных ком.", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 37, days: 41, prereq: Some(36), col: 2, row:  7, title: "Красная печать", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 38, days: 71, prereq: Some(37), col: 2, row:  8, title: "Очищение аппарата", hint: "+14% КОМ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 2, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 39, days: 42, prereq: Some(38), col: 2, row:  9, title: "Профсоюзн. контроль", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 40, days: 52, prereq: Some(39), col: 2, row: 10, title: "Коллект. хозяйства", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 41, days: 63, prereq: Some(40), col: 2, row: 11, title: "Ликбез и школы", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 42, days: 49, prereq: Some(41), col: 2, row: 12, title: "Дворец труда", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 43, days: 73, prereq: Some(42), col: 2, row: 13, title: "Интернационал", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 44, days: 79, prereq: Some(43), col: 2, row: 14, title: "Победа пролетариата", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 45, days: 18, prereq: None    , col: 3, row:  0, title: "Имперская лига", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 46, days: 28, prereq: Some(45), col: 3, row:  1, title: "Железный флот", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 47, days: 44, prereq: Some(46), col: 3, row:  2, title: "Английская воля", hint: "+14% НАЦ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 3, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 48, days: 34, prereq: Some(47), col: 3, row:  3, title: "Защита колоний", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 49, days: 47, prereq: Some(48), col: 3, row:  4, title: "Жёсткий кабинет", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 50, days: 63, prereq: Some(49), col: 3, row:  5, title: "Правит Британия", hint: "+14% НАЦ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 3, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 51, days: 33, prereq: Some(50), col: 3, row:  6, title: "Молодёжн. корпуса", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 52, days: 44, prereq: Some(51), col: 3, row:  7, title: "Культ дисциплины", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 53, days: 68, prereq: Some(52), col: 3, row:  8, title: "Пропаганда воли", hint: "+14% НАЦ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 3, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 54, days: 42, prereq: Some(53), col: 3, row:  9, title: "Единый синдикат", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 55, days: 51, prereq: Some(54), col: 3, row: 10, title: "Оборона нации", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 56, days: 59, prereq: Some(55), col: 3, row: 11, title: "Границы предков", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 57, days: 47, prereq: Some(56), col: 3, row: 12, title: "Стальная партия", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 58, days: 76, prereq: Some(57), col: 3, row: 13, title: "Железный порядок", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 59, days: 77, prereq: Some(58), col: 3, row: 14, title: "Триумф нации", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 60, days: 29, prereq: None    , col: 4, row:  0, title: "Уголь Уэльса", hint: "+18 УГ · +12 ЖЛ", rewards: &[Resource { kind: 0, amount: 18 }, Resource { kind: 2, amount: 12 }] },
        FocusDef { idx: 61, days: 31, prereq: Some(60), col: 4, row:  1, title: "Сталь Шеффилда", hint: "+16 ЖЛ · +14 УГ", rewards: &[Resource { kind: 2, amount: 16 }, Resource { kind: 0, amount: 14 }] },
        FocusDef { idx: 62, days: 46, prereq: Some(61), col: 4, row:  2, title: "Нефть Персии", hint: "+18 НФ · +20 ПВ", rewards: &[Resource { kind: 1, amount: 18 }, Pp(20.0)] },
        FocusDef { idx: 63, days: 69, prereq: Some(62), col: 4, row:  3, title: "Финанс. центр", hint: "Улучш. дух экономики", rewards: &[ImproveEconSpirit, Pp(20.0)] },
        FocusDef { idx: 64, days: 71, prereq: Some(63), col: 4, row:  4, title: "Оксфордск. совет", hint: "+1 научная ячейка", rewards: &[ResearchSlot, Pp(15.0)] },
        FocusDef { idx: 65, days: 36, prereq: Some(64), col: 4, row:  5, title: "Алюминий Шотланд.", hint: "+16 АЛ · +20 ПВ", rewards: &[Resource { kind: 5, amount: 16 }, Pp(20.0)] },
        FocusDef { idx: 66, days: 34, prereq: Some(65), col: 4, row:  6, title: "Лондонский Сити", hint: "+30 ПВ · +5% стаб.", rewards: &[Pp(30.0), Stab(5.0)] },
        FocusDef { idx: 67, days: 46, prereq: Some(66), col: 4, row:  7, title: "Каучук Малайи", hint: "+16 КЧ · +12 ВЛ", rewards: &[Resource { kind: 3, amount: 16 }, Resource { kind: 4, amount: 12 }] },
        FocusDef { idx: 68, days: 56, prereq: Some(67), col: 4, row:  8, title: "Заводы Виккерс", hint: "+220 винт. · +50 арт.", rewards: &[Rifles(220.0), Artillery(50.0)] },
        FocusDef { idx: 69, days: 69, prereq: Some(68), col: 4, row:  9, title: "Вольфрам Бирмы", hint: "Улучш. дух экономики", rewards: &[ImproveEconSpirit, Stab(6.0)] },
        FocusDef { idx: 70, days: 52, prereq: Some(69), col: 4, row: 10, title: "Торговые линии", hint: "+35 ПВ · +6% стаб.", rewards: &[Pp(35.0), Stab(6.0)] },
        FocusDef { idx: 71, days: 79, prereq: Some(70), col: 4, row: 11, title: "Кембридж и наука", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ImproveEconSpirit, ArmyXp(15.0)] },
        FocusDef { idx: 72, days: 27, prereq: None    , col: 5, row:  0, title: "Силы BEF", hint: "+220 винт. · +15 опыт", rewards: &[Rifles(220.0), ArmyXp(15.0)] },
        FocusDef { idx: 73, days: 32, prereq: Some(72), col: 5, row:  1, title: "Ли-Энфилд", hint: "+260 винт. · +10 опыт", rewards: &[Rifles(260.0), ArmyXp(10.0)] },
        FocusDef { idx: 74, days: 42, prereq: Some(73), col: 5, row:  2, title: "Пулемёты Виккерс", hint: "+75 арт. · +15 опыт", rewards: &[Artillery(75.0), ArmyXp(15.0)] },
        FocusDef { idx: 75, days: 63, prereq: Some(74), col: 5, row:  3, title: "Реформы Холдейна", hint: "Реформа духа армии", rewards: &[ImproveArmySpirit, ArmyXp(20.0)] },
        FocusDef { idx: 76, days: 42, prereq: Some(75), col: 5, row:  4, title: "Территор. армия", hint: "+20 опыт · +5% ВП", rewards: &[ArmyXp(20.0), WarSup(5.0)] },
        FocusDef { idx: 77, days: 44, prereq: Some(76), col: 5, row:  5, title: "Корпуса ANZAC", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 78, days: 54, prereq: Some(77), col: 5, row:  6, title: "Комитет кораблей", hint: "+90 арт. · +15 опыт", rewards: &[Artillery(90.0), ArmyXp(15.0)] },
        FocusDef { idx: 79, days: 72, prereq: Some(78), col: 5, row:  7, title: "Единое снабжение", hint: "Реформа духа армии", rewards: &[ImproveArmySpirit, Rifles(200.0)] },
        FocusDef { idx: 80, days: 42, prereq: Some(79), col: 5, row:  8, title: "Танки Mark I", hint: "+240 винт. · +15 опыт", rewards: &[Rifles(240.0), ArmyXp(15.0)] },
        FocusDef { idx: 81, days: 36, prereq: Some(80), col: 5, row:  9, title: "Артиллерия Соммы", hint: "+25 опыт · +6% стаб.", rewards: &[ArmyXp(25.0), Stab(6.0)] },
        FocusDef { idx: 82, days: 49, prereq: Some(81), col: 5, row: 10, title: "Закон о призыве", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 83, days: 57, prereq: Some(82), col: 5, row: 11, title: "Канадский корпус", hint: "+30 опыт · +60 арт.", rewards: &[ArmyXp(30.0), Artillery(60.0)] },
        FocusDef { idx: 84, days: 63, prereq: Some(83), col: 5, row: 12, title: "Штурмтанк Mark IV", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 85, days: 79, prereq: Some(84), col: 5, row: 13, title: "Наступл. 100 дней", hint: "Элитный дух армии · +40", rewards: &[ImproveArmySpirit, ArmyXp(40.0), WarSup(8.0)] },
        FocusDef { idx: 86, days: 28, prereq: None    , col: 6, row:  0, title: "Морск. закон 1910", hint: "+20 опыт · +25 ПВ", rewards: &[ArmyXp(20.0), Pp(25.0)] },
        FocusDef { idx: 87, days: 42, prereq: Some(86), col: 6, row:  1, title: "Гранд-Флит", hint: "+14 ЖЛ · +20 опыт", rewards: &[Resource { kind: 2, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 88, days: 42, prereq: Some(87), col: 6, row:  2, title: "Верфи Клайда", hint: "+25 опыт · +5% ВП", rewards: &[ArmyXp(25.0), WarSup(5.0)] },
        FocusDef { idx: 89, days: 52, prereq: Some(88), col: 6, row:  3, title: "База Скапа-Флоу", hint: "+25 опыт · +25 ПВ", rewards: &[ArmyXp(25.0), Pp(25.0)] },
        FocusDef { idx: 90, days: 64, prereq: Some(89), col: 6, row:  4, title: "Супердредноуты", hint: "+30 опыт · +25 ПВ", rewards: &[ArmyXp(30.0), Pp(25.0)] },
        FocusDef { idx: 91, days: 46, prereq: Some(90), col: 6, row:  5, title: "Блокада Сев. моря", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 92, days: 68, prereq: Some(91), col: 6, row:  6, title: "Система конвоев", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 93, days: 77, prereq: Some(92), col: 6, row:  7, title: "Океан. господство", hint: "+35 опыт · +35 ПВ", rewards: &[ArmyXp(35.0), Pp(35.0)] },
        FocusDef { idx: 94, days: 19, prereq: None    , col: 7, row:  0, title: "Корпус RFC", hint: "+15 опыт · +20 ПВ", rewards: &[ArmyXp(15.0), Pp(20.0)] },
        FocusDef { idx: 95, days: 34, prereq: Some(94), col: 7, row:  1, title: "Заводы Сопвич", hint: "+14 АЛ · +20 опыт", rewards: &[Resource { kind: 5, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 96, days: 42, prereq: Some(95), col: 7, row:  2, title: "Морская RNAS", hint: "+20 опыт · +25 ПВ", rewards: &[ArmyXp(20.0), Pp(25.0)] },
        FocusDef { idx: 97, days: 51, prereq: Some(96), col: 7, row:  3, title: "Ночн. перехват", hint: "+25 опыт · +6% ВП", rewards: &[ArmyXp(25.0), WarSup(6.0)] },
        FocusDef { idx: 98, days: 49, prereq: Some(97), col: 7, row:  4, title: "Стратег. бомберы", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 99, days: 74, prereq: Some(98), col: 7, row:  5, title: "Создание RAF", hint: "+35 опыт · +30 ПВ", rewards: &[ArmyXp(35.0), Pp(30.0)] },
    ];
    static OTT: [FocusDef; FOCUS_COUNT] = [
        FocusDef { idx:  0, days: 18, prereq: None    , col: 0, row:  0, title: "Власть Султана", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  1, days: 29, prereq: Some(0) , col: 0, row:  1, title: "Халифат и единство", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx:  2, days: 42, prereq: Some(1) , col: 0, row:  2, title: "Двор Топкапы", hint: "+10% МОН · +30 ПВ", rewards: &[PartyPop { ideo: 0, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx:  3, days: 36, prereq: Some(2) , col: 0, row:  3, title: "Поддержка улемов", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  4, days: 48, prereq: Some(3) , col: 0, row:  4, title: "Традиции империи", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx:  5, days: 61, prereq: Some(4) , col: 0, row:  5, title: "Великий Халифат", hint: "+12% МОН · +35 ПВ · -3% ВП", rewards: &[PartyPop { ideo: 0, delta: 12.0 }, Pp(35.0), WarSup(-3.0)] },
        FocusDef { idx:  6, days: 36, prereq: Some(5) , col: 0, row:  6, title: "Имперский кабинет", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  7, days: 44, prereq: Some(6) , col: 0, row:  7, title: "Придворная гвардия", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx:  8, days: 71, prereq: Some(7) , col: 0, row:  8, title: "Опора на духовенство", hint: "+200 винт. · +50 арт.", rewards: &[Rifles(200.0), Artillery(50.0)] },
        FocusDef { idx:  9, days: 38, prereq: Some(8) , col: 0, row:  9, title: "Укрепление цензуры", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 10, days: 49, prereq: Some(9) , col: 0, row: 10, title: "Трон и отечество", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 11, days: 61, prereq: Some(10), col: 0, row: 11, title: "Династич. браки", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 12, days: 52, prereq: Some(11), col: 0, row: 12, title: "Слово монарха", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 13, days: 71, prereq: Some(12), col: 0, row: 13, title: "Орденская элита", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 14, days: 78, prereq: Some(13), col: 0, row: 14, title: "Торжество короны", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 15, days: 17, prereq: None    , col: 1, row:  0, title: "Парламент Порты", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 16, days: 27, prereq: Some(15), col: 1, row:  1, title: "Либеральн. союз", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 17, days: 43, prereq: Some(16), col: 1, row:  2, title: "Равенство народов", hint: "+10% ДЕМ · +30 ПВ", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx: 18, days: 31, prereq: Some(17), col: 1, row:  3, title: "Реформа вилайетов", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 19, days: 48, prereq: Some(18), col: 1, row:  4, title: "Торгов. свобода", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 20, days: 66, prereq: Some(19), col: 1, row:  5, title: "Конституц. Порта", hint: "+10% ДЕМ · +30 ПВ", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx: 21, days: 33, prereq: Some(20), col: 1, row:  6, title: "Парламентск. комитет", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 22, days: 47, prereq: Some(21), col: 1, row:  7, title: "Свободная пресса", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 23, days: 69, prereq: Some(22), col: 1, row:  8, title: "Независимые суды", hint: "+200 винт. · +50 арт.", rewards: &[Rifles(200.0), Artillery(50.0)] },
        FocusDef { idx: 24, days: 38, prereq: Some(23), col: 1, row:  9, title: "Закон о выборах", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 25, days: 52, prereq: Some(24), col: 1, row: 10, title: "Совет министров", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 26, days: 64, prereq: Some(25), col: 1, row: 11, title: "Социальные реформы", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 27, days: 48, prereq: Some(26), col: 1, row: 12, title: "Права автономий", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 28, days: 72, prereq: Some(27), col: 1, row: 13, title: "Международн. лига", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 29, days: 79, prereq: Some(28), col: 1, row: 14, title: "Расцвет демократии", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 30, days: 19, prereq: None    , col: 2, row:  0, title: "Кружок рабочих", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 31, days: 26, prereq: Some(30), col: 2, row:  1, title: "Стачки Измира", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 32, days: 42, prereq: Some(31), col: 2, row:  2, title: "Советы Анатолии", hint: "+14% КОМ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 2, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 33, days: 32, prereq: Some(32), col: 2, row:  3, title: "Народный фронт", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 34, days: 44, prereq: Some(33), col: 2, row:  4, title: "Земля крестьянам", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 35, days: 64, prereq: Some(34), col: 2, row:  5, title: "Соц. Анатолия", hint: "+14% КОМ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 2, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 36, days: 33, prereq: Some(35), col: 2, row:  6, title: "Совет народных ком.", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 37, days: 41, prereq: Some(36), col: 2, row:  7, title: "Красная печать", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 38, days: 71, prereq: Some(37), col: 2, row:  8, title: "Очищение аппарата", hint: "+14% КОМ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 2, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 39, days: 42, prereq: Some(38), col: 2, row:  9, title: "Профсоюзн. контроль", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 40, days: 52, prereq: Some(39), col: 2, row: 10, title: "Коллект. хозяйства", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 41, days: 63, prereq: Some(40), col: 2, row: 11, title: "Ликбез и школы", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 42, days: 49, prereq: Some(41), col: 2, row: 12, title: "Дворец труда", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 43, days: 73, prereq: Some(42), col: 2, row: 13, title: "Интернационал", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 44, days: 79, prereq: Some(43), col: 2, row: 14, title: "Победа пролетариата", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 45, days: 22, prereq: None    , col: 3, row:  0, title: "Младотурки", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 46, days: 28, prereq: Some(45), col: 3, row:  1, title: "Курс Энвер-паши", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 47, days: 41, prereq: Some(46), col: 3, row:  2, title: "Османизм", hint: "+14% НАЦ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 3, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 48, days: 33, prereq: Some(47), col: 3, row:  3, title: "Союз с Германией", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 49, days: 46, prereq: Some(48), col: 3, row:  4, title: "Призыв к единству", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 50, days: 61, prereq: Some(49), col: 3, row:  5, title: "Великий Туран", hint: "+14% НАЦ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 3, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 51, days: 33, prereq: Some(50), col: 3, row:  6, title: "Молодёжн. корпуса", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 52, days: 44, prereq: Some(51), col: 3, row:  7, title: "Культ дисциплины", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 53, days: 68, prereq: Some(52), col: 3, row:  8, title: "Пропаганда воли", hint: "+14% НАЦ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 3, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 54, days: 42, prereq: Some(53), col: 3, row:  9, title: "Единый синдикат", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 55, days: 51, prereq: Some(54), col: 3, row: 10, title: "Оборона нации", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 56, days: 59, prereq: Some(55), col: 3, row: 11, title: "Границы предков", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 57, days: 47, prereq: Some(56), col: 3, row: 12, title: "Стальная партия", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 58, days: 76, prereq: Some(57), col: 3, row: 13, title: "Железный порядок", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 59, days: 77, prereq: Some(58), col: 3, row: 14, title: "Триумф нации", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 60, days: 31, prereq: None    , col: 4, row:  0, title: "Уголь Зонгулдака", hint: "+18 УГ · +12 ЖЛ", rewards: &[Resource { kind: 0, amount: 18 }, Resource { kind: 2, amount: 12 }] },
        FocusDef { idx: 61, days: 34, prereq: Some(60), col: 4, row:  1, title: "Железо Анатолии", hint: "+16 ЖЛ · +14 УГ", rewards: &[Resource { kind: 2, amount: 16 }, Resource { kind: 0, amount: 14 }] },
        FocusDef { idx: 62, days: 43, prereq: Some(61), col: 4, row:  2, title: "Нефть Мосула", hint: "+18 НФ · +20 ПВ", rewards: &[Resource { kind: 1, amount: 18 }, Pp(20.0)] },
        FocusDef { idx: 63, days: 64, prereq: Some(62), col: 4, row:  3, title: "Подъём промышл.", hint: "Улучш. дух экономики", rewards: &[ImproveEconSpirit, Pp(20.0)] },
        FocusDef { idx: 64, days: 72, prereq: Some(63), col: 4, row:  4, title: "Универ. Стамбула", hint: "+1 научная ячейка", rewards: &[ResearchSlot, Pp(15.0)] },
        FocusDef { idx: 65, days: 41, prereq: Some(64), col: 4, row:  5, title: "Багдадская ж/д", hint: "+16 АЛ · +20 ПВ", rewards: &[Resource { kind: 5, amount: 16 }, Pp(20.0)] },
        FocusDef { idx: 66, days: 28, prereq: Some(65), col: 4, row:  6, title: "Порты Леванта", hint: "+30 ПВ · +5% стаб.", rewards: &[Pp(30.0), Stab(5.0)] },
        FocusDef { idx: 67, days: 49, prereq: Some(66), col: 4, row:  7, title: "Бокситы Тавра", hint: "+16 КЧ · +12 ВЛ", rewards: &[Resource { kind: 3, amount: 16 }, Resource { kind: 4, amount: 12 }] },
        FocusDef { idx: 68, days: 54, prereq: Some(67), col: 4, row:  8, title: "Арсенал Топхане", hint: "+220 винт. · +50 арт.", rewards: &[Rifles(220.0), Artillery(50.0)] },
        FocusDef { idx: 69, days: 72, prereq: Some(68), col: 4, row:  9, title: "Вольфрам М. Азии", hint: "Улучш. дух экономики", rewards: &[ImproveEconSpirit, Stab(6.0)] },
        FocusDef { idx: 70, days: 51, prereq: Some(69), col: 4, row: 10, title: "Хиджазская ж/д", hint: "+35 ПВ · +6% стаб.", rewards: &[Pp(35.0), Stab(6.0)] },
        FocusDef { idx: 71, days: 76, prereq: Some(70), col: 4, row: 11, title: "Инженерн. школа", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ImproveEconSpirit, ArmyXp(15.0)] },
        FocusDef { idx: 72, days: 22, prereq: None    , col: 5, row:  0, title: "Воен. миссия", hint: "+220 винт. · +15 опыт", rewards: &[Rifles(220.0), ArmyXp(15.0)] },
        FocusDef { idx: 73, days: 34, prereq: Some(72), col: 5, row:  1, title: "Винтовки Маузер", hint: "+260 винт. · +10 опыт", rewards: &[Rifles(260.0), ArmyXp(10.0)] },
        FocusDef { idx: 74, days: 43, prereq: Some(73), col: 5, row:  2, title: "Батареи Дарданелл", hint: "+75 арт. · +15 опыт", rewards: &[Artillery(75.0), ArmyXp(15.0)] },
        FocusDef { idx: 75, days: 67, prereq: Some(74), col: 5, row:  3, title: "Реформа армии", hint: "Реформа духа армии", rewards: &[ImproveArmySpirit, ArmyXp(20.0)] },
        FocusDef { idx: 76, days: 36, prereq: Some(75), col: 5, row:  4, title: "Низам-корпуса", hint: "+20 опыт · +5% ВП", rewards: &[ArmyXp(20.0), WarSup(5.0)] },
        FocusDef { idx: 77, days: 46, prereq: Some(76), col: 5, row:  5, title: "Пустын. конница", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 78, days: 54, prereq: Some(77), col: 5, row:  6, title: "Реформа Сандерса", hint: "+90 арт. · +15 опыт", rewards: &[Artillery(90.0), ArmyXp(15.0)] },
        FocusDef { idx: 79, days: 72, prereq: Some(78), col: 5, row:  7, title: "Оборона Галлиполи", hint: "Реформа духа армии", rewards: &[ImproveArmySpirit, Rifles(200.0)] },
        FocusDef { idx: 80, days: 41, prereq: Some(79), col: 5, row:  8, title: "Кавказск. фронт", hint: "+240 винт. · +15 опыт", rewards: &[Rifles(240.0), ArmyXp(15.0)] },
        FocusDef { idx: 81, days: 37, prereq: Some(80), col: 5, row:  9, title: "Полев. артиллерия", hint: "+25 опыт · +6% стаб.", rewards: &[ArmyXp(25.0), Stab(6.0)] },
        FocusDef { idx: 82, days: 51, prereq: Some(81), col: 5, row: 10, title: "Корпуса Леванта", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 83, days: 54, prereq: Some(82), col: 5, row: 11, title: "Щит империи", hint: "+30 опыт · +60 арт.", rewards: &[ArmyXp(30.0), Artillery(60.0)] },
        FocusDef { idx: 84, days: 62, prereq: Some(83), col: 5, row: 12, title: "Ударная пехота", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 85, days: 81, prereq: Some(84), col: 5, row: 13, title: "Гвардия Проливов", hint: "Элитный дух армии · +40", rewards: &[ImproveArmySpirit, ArmyXp(40.0), WarSup(8.0)] },
        FocusDef { idx: 86, days: 29, prereq: None    , col: 6, row:  0, title: "Доки Золот. Рога", hint: "+20 опыт · +25 ПВ", rewards: &[ArmyXp(20.0), Pp(25.0)] },
        FocusDef { idx: 87, days: 37, prereq: Some(86), col: 6, row:  1, title: "Крейсеры Проливов", hint: "+14 ЖЛ · +20 опыт", rewards: &[Resource { kind: 2, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 88, days: 46, prereq: Some(87), col: 6, row:  2, title: "Закупка дредноутов", hint: "+25 опыт · +5% ВП", rewards: &[ArmyXp(25.0), WarSup(5.0)] },
        FocusDef { idx: 89, days: 49, prereq: Some(88), col: 6, row:  3, title: "Порт Измир", hint: "+25 опыт · +25 ПВ", rewards: &[ArmyXp(25.0), Pp(25.0)] },
        FocusDef { idx: 90, days: 62, prereq: Some(89), col: 6, row:  4, title: "Мины Босфора", hint: "+30 опыт · +25 ПВ", rewards: &[ArmyXp(30.0), Pp(25.0)] },
        FocusDef { idx: 91, days: 49, prereq: Some(90), col: 6, row:  5, title: "Защита Эгеи", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 92, days: 67, prereq: Some(91), col: 6, row:  6, title: "Чёрномор. дозор", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 93, days: 74, prereq: Some(92), col: 6, row:  7, title: "Османский флот", hint: "+35 опыт · +35 ПВ", rewards: &[ArmyXp(35.0), Pp(35.0)] },
        FocusDef { idx: 94, days: 18, prereq: None    , col: 7, row:  0, title: "Школа Ешилькёй", hint: "+15 опыт · +20 ПВ", rewards: &[ArmyXp(15.0), Pp(20.0)] },
        FocusDef { idx: 95, days: 34, prereq: Some(94), col: 7, row:  1, title: "Немец. инструкторы", hint: "+14 АЛ · +20 опыт", rewards: &[Resource { kind: 5, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 96, days: 44, prereq: Some(95), col: 7, row:  2, title: "Гидропланы", hint: "+20 опыт · +25 ПВ", rewards: &[ArmyXp(20.0), Pp(25.0)] },
        FocusDef { idx: 97, days: 54, prereq: Some(96), col: 7, row:  3, title: "Разведка Синая", hint: "+25 опыт · +6% ВП", rewards: &[ArmyXp(25.0), WarSup(6.0)] },
        FocusDef { idx: 98, days: 52, prereq: Some(97), col: 7, row:  4, title: "Бомб. эскадры", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 99, days: 73, prereq: Some(98), col: 7, row:  5, title: "Османск. авиация", hint: "+35 опыт · +30 ПВ", rewards: &[ArmyXp(35.0), Pp(30.0)] },
    ];
    static ITA: [FocusDef; FOCUS_COUNT] = [
        FocusDef { idx:  0, days: 22, prereq: None    , col: 0, row:  0, title: "Реформа Джолитти", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  1, days: 29, prereq: Some(0) , col: 0, row:  1, title: "Савойский престиж", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx:  2, days: 38, prereq: Some(1) , col: 0, row:  2, title: "Единство короны", hint: "+10% МОН · +30 ПВ", rewards: &[PartyPop { ideo: 0, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx:  3, days: 33, prereq: Some(2) , col: 0, row:  3, title: "Кампания в Ливии", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  4, days: 52, prereq: Some(3) , col: 0, row:  4, title: "Средиземном. курс", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx:  5, days: 62, prereq: Some(4) , col: 0, row:  5, title: "Империя Савойи", hint: "+12% МОН · +35 ПВ · -3% ВП", rewards: &[PartyPop { ideo: 0, delta: 12.0 }, Pp(35.0), WarSup(-3.0)] },
        FocusDef { idx:  6, days: 36, prereq: Some(5) , col: 0, row:  6, title: "Имперский кабинет", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  7, days: 44, prereq: Some(6) , col: 0, row:  7, title: "Придворная гвардия", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx:  8, days: 71, prereq: Some(7) , col: 0, row:  8, title: "Опора на духовенство", hint: "+200 винт. · +50 арт.", rewards: &[Rifles(200.0), Artillery(50.0)] },
        FocusDef { idx:  9, days: 38, prereq: Some(8) , col: 0, row:  9, title: "Укрепление цензуры", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 10, days: 49, prereq: Some(9) , col: 0, row: 10, title: "Трон и отечество", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 11, days: 61, prereq: Some(10), col: 0, row: 11, title: "Династич. браки", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 12, days: 52, prereq: Some(11), col: 0, row: 12, title: "Слово монарха", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 13, days: 71, prereq: Some(12), col: 0, row: 13, title: "Орденская элита", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 14, days: 78, prereq: Some(13), col: 0, row: 14, title: "Торжество короны", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 15, days: 17, prereq: None    , col: 1, row:  0, title: "Всеобщее право", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 16, days: 26, prereq: Some(15), col: 1, row:  1, title: "Блок радикалов", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 17, days: 41, prereq: Some(16), col: 1, row:  2, title: "Реформа Юга", hint: "+10% ДЕМ · +30 ПВ", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx: 18, days: 34, prereq: Some(17), col: 1, row:  3, title: "Мирный договор", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 19, days: 46, prereq: Some(18), col: 1, row:  4, title: "Союз с Антантой", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 20, days: 66, prereq: Some(19), col: 1, row:  5, title: "Республика Италии", hint: "+10% ДЕМ · +30 ПВ", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx: 21, days: 33, prereq: Some(20), col: 1, row:  6, title: "Парламентск. комитет", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 22, days: 47, prereq: Some(21), col: 1, row:  7, title: "Свободная пресса", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 23, days: 69, prereq: Some(22), col: 1, row:  8, title: "Независимые суды", hint: "+200 винт. · +50 арт.", rewards: &[Rifles(200.0), Artillery(50.0)] },
        FocusDef { idx: 24, days: 38, prereq: Some(23), col: 1, row:  9, title: "Закон о выборах", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 25, days: 52, prereq: Some(24), col: 1, row: 10, title: "Совет министров", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 26, days: 64, prereq: Some(25), col: 1, row: 11, title: "Социальные реформы", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 27, days: 48, prereq: Some(26), col: 1, row: 12, title: "Права автономий", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 28, days: 72, prereq: Some(27), col: 1, row: 13, title: "Международн. лига", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 29, days: 79, prereq: Some(28), col: 1, row: 14, title: "Расцвет демократии", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 30, days: 22, prereq: None    , col: 2, row:  0, title: "Рабочий Турин", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 31, days: 26, prereq: Some(30), col: 2, row:  1, title: "Красное двухлетие", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 32, days: 42, prereq: Some(31), col: 2, row:  2, title: "Советы Милана", hint: "+14% КОМ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 2, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 33, days: 33, prereq: Some(32), col: 2, row:  3, title: "Поход рабочих", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 34, days: 48, prereq: Some(33), col: 2, row:  4, title: "Коллект. заводы", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 35, days: 64, prereq: Some(34), col: 2, row:  5, title: "Советская Италия", hint: "+14% КОМ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 2, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 36, days: 33, prereq: Some(35), col: 2, row:  6, title: "Совет народных ком.", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 37, days: 41, prereq: Some(36), col: 2, row:  7, title: "Красная печать", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 38, days: 71, prereq: Some(37), col: 2, row:  8, title: "Очищение аппарата", hint: "+14% КОМ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 2, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 39, days: 42, prereq: Some(38), col: 2, row:  9, title: "Профсоюзн. контроль", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 40, days: 52, prereq: Some(39), col: 2, row: 10, title: "Коллект. хозяйства", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 41, days: 63, prereq: Some(40), col: 2, row: 11, title: "Ликбез и школы", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 42, days: 49, prereq: Some(41), col: 2, row: 12, title: "Дворец труда", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 43, days: 73, prereq: Some(42), col: 2, row: 13, title: "Интернационал", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 44, days: 79, prereq: Some(43), col: 2, row: 14, title: "Победа пролетариата", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 45, days: 22, prereq: None    , col: 3, row:  0, title: "Национал. союз", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 46, days: 24, prereq: Some(45), col: 3, row:  1, title: "Ирредентизм", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 47, days: 44, prereq: Some(46), col: 3, row:  2, title: "Футуризм и воля", hint: "+14% НАЦ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 3, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 48, days: 36, prereq: Some(47), col: 3, row:  3, title: "Марш на Рим", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 49, days: 46, prereq: Some(48), col: 3, row:  4, title: "Корпоративн. путь", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 50, days: 64, prereq: Some(49), col: 3, row:  5, title: "Mare Nostrum", hint: "+14% НАЦ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 3, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 51, days: 33, prereq: Some(50), col: 3, row:  6, title: "Молодёжн. корпуса", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 52, days: 44, prereq: Some(51), col: 3, row:  7, title: "Культ дисциплины", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 53, days: 68, prereq: Some(52), col: 3, row:  8, title: "Пропаганда воли", hint: "+14% НАЦ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 3, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 54, days: 42, prereq: Some(53), col: 3, row:  9, title: "Единый синдикат", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 55, days: 51, prereq: Some(54), col: 3, row: 10, title: "Оборона нации", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 56, days: 59, prereq: Some(55), col: 3, row: 11, title: "Границы предков", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 57, days: 47, prereq: Some(56), col: 3, row: 12, title: "Стальная партия", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 58, days: 76, prereq: Some(57), col: 3, row: 13, title: "Железный порядок", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 59, days: 77, prereq: Some(58), col: 3, row: 14, title: "Триумф нации", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 60, days: 26, prereq: None    , col: 4, row:  0, title: "Индустрия Севера", hint: "+18 УГ · +12 ЖЛ", rewards: &[Resource { kind: 0, amount: 18 }, Resource { kind: 2, amount: 12 }] },
        FocusDef { idx: 61, days: 31, prereq: Some(60), col: 4, row:  1, title: "Сталь Терни", hint: "+16 ЖЛ · +14 УГ", rewards: &[Resource { kind: 2, amount: 16 }, Resource { kind: 0, amount: 14 }] },
        FocusDef { idx: 62, days: 44, prereq: Some(61), col: 4, row:  2, title: "Ливийская нефть", hint: "+18 НФ · +20 ПВ", rewards: &[Resource { kind: 1, amount: 18 }, Pp(20.0)] },
        FocusDef { idx: 63, days: 68, prereq: Some(62), col: 4, row:  3, title: "Индустр. рывок", hint: "Улучш. дух экономики", rewards: &[ImproveEconSpirit, Pp(20.0)] },
        FocusDef { idx: 64, days: 74, prereq: Some(63), col: 4, row:  4, title: "Римская академия", hint: "+1 научная ячейка", rewards: &[ResearchSlot, Pp(15.0)] },
        FocusDef { idx: 65, days: 41, prereq: Some(64), col: 4, row:  5, title: "Альпийск. гидро", hint: "+16 АЛ · +20 ПВ", rewards: &[Resource { kind: 5, amount: 16 }, Pp(20.0)] },
        FocusDef { idx: 66, days: 32, prereq: Some(65), col: 4, row:  6, title: "Железн. дороги Юга", hint: "+30 ПВ · +5% стаб.", rewards: &[Pp(30.0), Stab(5.0)] },
        FocusDef { idx: 67, days: 43, prereq: Some(66), col: 4, row:  7, title: "Сардинск. рудники", hint: "+16 КЧ · +12 ВЛ", rewards: &[Resource { kind: 3, amount: 16 }, Resource { kind: 4, amount: 12 }] },
        FocusDef { idx: 68, days: 53, prereq: Some(67), col: 4, row:  8, title: "Заводы FIAT", hint: "+220 винт. · +50 арт.", rewards: &[Rifles(220.0), Artillery(50.0)] },
        FocusDef { idx: 69, days: 69, prereq: Some(68), col: 4, row:  9, title: "Вольфрам Калабрии", hint: "Улучш. дух экономики", rewards: &[ImproveEconSpirit, Stab(6.0)] },
        FocusDef { idx: 70, days: 52, prereq: Some(69), col: 4, row: 10, title: "Порты Генуи", hint: "+35 ПВ · +6% стаб.", rewards: &[Pp(35.0), Stab(6.0)] },
        FocusDef { idx: 71, days: 82, prereq: Some(70), col: 4, row: 11, title: "Политех Милана", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ImproveEconSpirit, ArmyXp(15.0)] },
        FocusDef { idx: 72, days: 27, prereq: None    , col: 5, row:  0, title: "Берсальеры", hint: "+220 винт. · +15 опыт", rewards: &[Rifles(220.0), ArmyXp(15.0)] },
        FocusDef { idx: 73, days: 31, prereq: Some(72), col: 5, row:  1, title: "Винтовка Каркано", hint: "+260 винт. · +10 опыт", rewards: &[Rifles(260.0), ArmyXp(10.0)] },
        FocusDef { idx: 74, days: 38, prereq: Some(73), col: 5, row:  2, title: "Горная артиллерия", hint: "+75 арт. · +15 опыт", rewards: &[Artillery(75.0), ArmyXp(15.0)] },
        FocusDef { idx: 75, days: 66, prereq: Some(74), col: 5, row:  3, title: "Реформа штаба", hint: "Реформа духа армии", rewards: &[ImproveArmySpirit, ArmyXp(20.0)] },
        FocusDef { idx: 76, days: 36, prereq: Some(75), col: 5, row:  4, title: "Альпини", hint: "+20 опыт · +5% ВП", rewards: &[ArmyXp(20.0), WarSup(5.0)] },
        FocusDef { idx: 77, days: 44, prereq: Some(76), col: 5, row:  5, title: "Ливийский опыт", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 78, days: 51, prereq: Some(77), col: 5, row:  6, title: "Штаб Кадорны", hint: "+90 арт. · +15 опыт", rewards: &[Artillery(90.0), ArmyXp(15.0)] },
        FocusDef { idx: 79, days: 72, prereq: Some(78), col: 5, row:  7, title: "Отряды Ардити", hint: "Реформа духа армии", rewards: &[ImproveArmySpirit, Rifles(200.0)] },
        FocusDef { idx: 80, days: 47, prereq: Some(79), col: 5, row:  8, title: "Изонцские позиции", hint: "+240 винт. · +15 опыт", rewards: &[Rifles(240.0), ArmyXp(15.0)] },
        FocusDef { idx: 81, days: 37, prereq: Some(80), col: 5, row:  9, title: "Тяжёлые гаубицы", hint: "+25 опыт · +6% стаб.", rewards: &[ArmyXp(25.0), Stab(6.0)] },
        FocusDef { idx: 82, days: 49, prereq: Some(81), col: 5, row: 10, title: "Реформа Диаса", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 83, days: 54, prereq: Some(82), col: 5, row: 11, title: "Бронемашины Lancia", hint: "+30 опыт · +60 арт.", rewards: &[ArmyXp(30.0), Artillery(60.0)] },
        FocusDef { idx: 84, days: 62, prereq: Some(83), col: 5, row: 12, title: "Единый резерв", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 85, days: 82, prereq: Some(84), col: 5, row: 13, title: "Прорыв Витторио", hint: "Элитный дух армии · +40", rewards: &[ImproveArmySpirit, ArmyXp(40.0), WarSup(8.0)] },
        FocusDef { idx: 86, days: 24, prereq: None    , col: 6, row:  0, title: "Адриатич. флот", hint: "+20 опыт · +25 ПВ", rewards: &[ArmyXp(20.0), Pp(25.0)] },
        FocusDef { idx: 87, days: 34, prereq: Some(86), col: 6, row:  1, title: "Верфи Генуи", hint: "+14 ЖЛ · +20 опыт", rewards: &[Resource { kind: 2, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 88, days: 43, prereq: Some(87), col: 6, row:  2, title: "Данте Алигьери", hint: "+25 опыт · +5% ВП", rewards: &[ArmyXp(25.0), WarSup(5.0)] },
        FocusDef { idx: 89, days: 52, prereq: Some(88), col: 6, row:  3, title: "База Таранто", hint: "+25 опыт · +25 ПВ", rewards: &[ArmyXp(25.0), Pp(25.0)] },
        FocusDef { idx: 90, days: 58, prereq: Some(89), col: 6, row:  4, title: "Катера MAS", hint: "+30 опыт · +25 ПВ", rewards: &[ArmyXp(30.0), Pp(25.0)] },
        FocusDef { idx: 91, days: 47, prereq: Some(90), col: 6, row:  5, title: "Порт Неаполь", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 92, days: 67, prereq: Some(91), col: 6, row:  6, title: "Эсминцы Сицилии", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 93, days: 76, prereq: Some(92), col: 6, row:  7, title: "Хозяева Адриатики", hint: "+35 опыт · +35 ПВ", rewards: &[ArmyXp(35.0), Pp(35.0)] },
        FocusDef { idx: 94, days: 22, prereq: None    , col: 7, row:  0, title: "Дирижабли Форланини", hint: "+15 опыт · +20 ПВ", rewards: &[ArmyXp(15.0), Pp(20.0)] },
        FocusDef { idx: 95, days: 39, prereq: Some(94), col: 7, row:  1, title: "Заводы Капрони", hint: "+14 АЛ · +20 опыт", rewards: &[Resource { kind: 5, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 96, days: 44, prereq: Some(95), col: 7, row:  2, title: "Морская разведка", hint: "+20 опыт · +25 ПВ", rewards: &[ArmyXp(20.0), Pp(25.0)] },
        FocusDef { idx: 97, days: 54, prereq: Some(96), col: 7, row:  3, title: "Альпийск. эскадра", hint: "+25 опыт · +6% ВП", rewards: &[ArmyXp(25.0), WarSup(6.0)] },
        FocusDef { idx: 98, days: 51, prereq: Some(97), col: 7, row:  4, title: "Дальние бомберы", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 99, days: 69, prereq: Some(98), col: 7, row:  5, title: "Корпус ВВС Италии", hint: "+35 опыт · +30 ПВ", rewards: &[ArmyXp(35.0), Pp(30.0)] },
    ];
    static USA: [FocusDef; FOCUS_COUNT] = [
        FocusDef { idx:  0, days: 19, prereq: None    , col: 0, row:  0, title: "Сильный президент", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  1, days: 26, prereq: Some(0) , col: 0, row:  1, title: "Династия капитала", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx:  2, days: 42, prereq: Some(1) , col: 0, row:  2, title: "Федеральн. гвардия", hint: "+10% МОН · +30 ПВ", rewards: &[PartyPop { ideo: 0, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx:  3, days: 31, prereq: Some(2) , col: 0, row:  3, title: "Доктрина Монро", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  4, days: 52, prereq: Some(3) , col: 0, row:  4, title: "Гегемония Запада", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx:  5, days: 63, prereq: Some(4) , col: 0, row:  5, title: "Американск. корона", hint: "+12% МОН · +35 ПВ · -3% ВП", rewards: &[PartyPop { ideo: 0, delta: 12.0 }, Pp(35.0), WarSup(-3.0)] },
        FocusDef { idx:  6, days: 36, prereq: Some(5) , col: 0, row:  6, title: "Имперский кабинет", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  7, days: 44, prereq: Some(6) , col: 0, row:  7, title: "Придворная гвардия", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx:  8, days: 71, prereq: Some(7) , col: 0, row:  8, title: "Опора на духовенство", hint: "+200 винт. · +50 арт.", rewards: &[Rifles(200.0), Artillery(50.0)] },
        FocusDef { idx:  9, days: 38, prereq: Some(8) , col: 0, row:  9, title: "Укрепление цензуры", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 10, days: 49, prereq: Some(9) , col: 0, row: 10, title: "Трон и отечество", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 11, days: 61, prereq: Some(10), col: 0, row: 11, title: "Династич. браки", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 12, days: 52, prereq: Some(11), col: 0, row: 12, title: "Слово монарха", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 13, days: 71, prereq: Some(12), col: 0, row: 13, title: "Орденская элита", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 14, days: 78, prereq: Some(13), col: 0, row: 14, title: "Торжество короны", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 15, days: 16, prereq: None    , col: 1, row:  0, title: "Прогрессивн. эра", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 16, days: 28, prereq: Some(15), col: 1, row:  1, title: "Федеральн. резерв", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 17, days: 43, prereq: Some(16), col: 1, row:  2, title: "Антитрестов. меры", hint: "+10% ДЕМ · +30 ПВ", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx: 18, days: 37, prereq: Some(17), col: 1, row:  3, title: "Панамский канал", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 19, days: 46, prereq: Some(18), col: 1, row:  4, title: "Лига свободных", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 20, days: 62, prereq: Some(19), col: 1, row:  5, title: "Американский век", hint: "+10% ДЕМ · +30 ПВ", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx: 21, days: 33, prereq: Some(20), col: 1, row:  6, title: "Парламентск. комитет", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 22, days: 47, prereq: Some(21), col: 1, row:  7, title: "Свободная пресса", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 23, days: 69, prereq: Some(22), col: 1, row:  8, title: "Независимые суды", hint: "+200 винт. · +50 арт.", rewards: &[Rifles(200.0), Artillery(50.0)] },
        FocusDef { idx: 24, days: 38, prereq: Some(23), col: 1, row:  9, title: "Закон о выборах", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 25, days: 52, prereq: Some(24), col: 1, row: 10, title: "Совет министров", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 26, days: 64, prereq: Some(25), col: 1, row: 11, title: "Социальные реформы", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 27, days: 48, prereq: Some(26), col: 1, row: 12, title: "Права автономий", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 28, days: 72, prereq: Some(27), col: 1, row: 13, title: "Международн. лига", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 29, days: 79, prereq: Some(28), col: 1, row: 14, title: "Расцвет демократии", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 30, days: 22, prereq: None    , col: 2, row:  0, title: "Союз IWW", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 31, days: 24, prereq: Some(30), col: 2, row:  1, title: "Стачки шахтёров", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 32, days: 43, prereq: Some(31), col: 2, row:  2, title: "Рабочий Чикаго", hint: "+14% КОМ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 2, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 33, days: 32, prereq: Some(32), col: 2, row:  3, title: "Красная Америка", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 34, days: 51, prereq: Some(33), col: 2, row:  4, title: "Заводы народу", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 35, days: 62, prereq: Some(34), col: 2, row:  5, title: "Союз Штатов Труда", hint: "+14% КОМ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 2, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 36, days: 33, prereq: Some(35), col: 2, row:  6, title: "Совет народных ком.", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 37, days: 41, prereq: Some(36), col: 2, row:  7, title: "Красная печать", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 38, days: 71, prereq: Some(37), col: 2, row:  8, title: "Очищение аппарата", hint: "+14% КОМ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 2, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 39, days: 42, prereq: Some(38), col: 2, row:  9, title: "Профсоюзн. контроль", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 40, days: 52, prereq: Some(39), col: 2, row: 10, title: "Коллект. хозяйства", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 41, days: 63, prereq: Some(40), col: 2, row: 11, title: "Ликбез и школы", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 42, days: 49, prereq: Some(41), col: 2, row: 12, title: "Дворец труда", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 43, days: 73, prereq: Some(42), col: 2, row: 13, title: "Интернационал", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 44, days: 79, prereq: Some(43), col: 2, row: 14, title: "Победа пролетариата", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 45, days: 21, prereq: None    , col: 3, row:  0, title: "Америка превыше", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 46, days: 28, prereq: Some(45), col: 3, row:  1, title: "Милитаризация", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 47, days: 38, prereq: Some(46), col: 3, row:  2, title: "Стальной орёл", hint: "+14% НАЦ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 3, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 48, days: 32, prereq: Some(47), col: 3, row:  3, title: "Поход на Мексику", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 49, days: 52, prereq: Some(48), col: 3, row:  4, title: "Тихоок. бастион", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 50, days: 62, prereq: Some(49), col: 3, row:  5, title: "Новая Империя", hint: "+14% НАЦ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 3, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 51, days: 33, prereq: Some(50), col: 3, row:  6, title: "Молодёжн. корпуса", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 52, days: 44, prereq: Some(51), col: 3, row:  7, title: "Культ дисциплины", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 53, days: 68, prereq: Some(52), col: 3, row:  8, title: "Пропаганда воли", hint: "+14% НАЦ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 3, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 54, days: 42, prereq: Some(53), col: 3, row:  9, title: "Единый синдикат", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 55, days: 51, prereq: Some(54), col: 3, row: 10, title: "Оборона нации", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 56, days: 59, prereq: Some(55), col: 3, row: 11, title: "Границы предков", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 57, days: 47, prereq: Some(56), col: 3, row: 12, title: "Стальная партия", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 58, days: 76, prereq: Some(57), col: 3, row: 13, title: "Железный порядок", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 59, days: 77, prereq: Some(58), col: 3, row: 14, title: "Триумф нации", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 60, days: 28, prereq: None    , col: 4, row:  0, title: "Пенсильван. уголь", hint: "+18 УГ · +12 ЖЛ", rewards: &[Resource { kind: 0, amount: 18 }, Resource { kind: 2, amount: 12 }] },
        FocusDef { idx: 61, days: 34, prereq: Some(60), col: 4, row:  1, title: "Трест US Steel", hint: "+16 ЖЛ · +14 УГ", rewards: &[Resource { kind: 2, amount: 16 }, Resource { kind: 0, amount: 14 }] },
        FocusDef { idx: 62, days: 44, prereq: Some(61), col: 4, row:  2, title: "Нефть Техаса", hint: "+18 НФ · +20 ПВ", rewards: &[Resource { kind: 1, amount: 18 }, Pp(20.0)] },
        FocusDef { idx: 63, days: 64, prereq: Some(62), col: 4, row:  3, title: "Рост конвейеров", hint: "Улучш. дух экономики", rewards: &[ImproveEconSpirit, Pp(20.0)] },
        FocusDef { idx: 64, days: 74, prereq: Some(63), col: 4, row:  4, title: "Институт MIT", hint: "+1 научная ячейка", rewards: &[ResearchSlot, Pp(15.0)] },
        FocusDef { idx: 65, days: 41, prereq: Some(64), col: 4, row:  5, title: "Алюминий Арканзаса", hint: "+16 АЛ · +20 ПВ", rewards: &[Resource { kind: 5, amount: 16 }, Pp(20.0)] },
        FocusDef { idx: 66, days: 33, prereq: Some(65), col: 4, row:  6, title: "Панамский транзит", hint: "+30 ПВ · +5% стаб.", rewards: &[Pp(30.0), Stab(5.0)] },
        FocusDef { idx: 67, days: 44, prereq: Some(66), col: 4, row:  7, title: "Вольфрам Колорадо", hint: "+16 КЧ · +12 ВЛ", rewards: &[Resource { kind: 3, amount: 16 }, Resource { kind: 4, amount: 12 }] },
        FocusDef { idx: 68, days: 54, prereq: Some(67), col: 4, row:  8, title: "Конвейер Форда", hint: "+220 винт. · +50 арт.", rewards: &[Rifles(220.0), Artillery(50.0)] },
        FocusDef { idx: 69, days: 71, prereq: Some(68), col: 4, row:  9, title: "Заводы Бессемера", hint: "Улучш. дух экономики", rewards: &[ImproveEconSpirit, Stab(6.0)] },
        FocusDef { idx: 70, days: 51, prereq: Some(69), col: 4, row: 10, title: "План промышл.", hint: "+35 ПВ · +6% стаб.", rewards: &[Pp(35.0), Stab(6.0)] },
        FocusDef { idx: 71, days: 81, prereq: Some(70), col: 4, row: 11, title: "Лабор. Эдисона", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ImproveEconSpirit, ArmyXp(15.0)] },
        FocusDef { idx: 72, days: 26, prereq: None    , col: 5, row:  0, title: "Федеральн. армия", hint: "+220 винт. · +15 опыт", rewards: &[Rifles(220.0), ArmyXp(15.0)] },
        FocusDef { idx: 73, days: 31, prereq: Some(72), col: 5, row:  1, title: "Спрингфилд M1903", hint: "+260 винт. · +10 опыт", rewards: &[Rifles(260.0), ArmyXp(10.0)] },
        FocusDef { idx: 74, days: 43, prereq: Some(73), col: 5, row:  2, title: "Артиллерия США", hint: "+75 арт. · +15 опыт", rewards: &[Artillery(75.0), ArmyXp(15.0)] },
        FocusDef { idx: 75, days: 66, prereq: Some(74), col: 5, row:  3, title: "Реформа штаба", hint: "Реформа духа армии", rewards: &[ImproveArmySpirit, ArmyXp(20.0)] },
        FocusDef { idx: 76, days: 34, prereq: Some(75), col: 5, row:  4, title: "Нац. гвардия", hint: "+20 опыт · +5% ВП", rewards: &[ArmyXp(20.0), WarSup(5.0)] },
        FocusDef { idx: 77, days: 47, prereq: Some(76), col: 5, row:  5, title: "Акад. Вест-Пойнт", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 78, days: 52, prereq: Some(77), col: 5, row:  6, title: "Пулемёты Браунинга", hint: "+90 арт. · +15 опыт", rewards: &[Artillery(90.0), ArmyXp(15.0)] },
        FocusDef { idx: 79, days: 72, prereq: Some(78), col: 5, row:  7, title: "Морская пехота", hint: "Реформа духа армии", rewards: &[ImproveArmySpirit, Rifles(200.0)] },
        FocusDef { idx: 80, days: 46, prereq: Some(79), col: 5, row:  8, title: "Мексиканск. опыт", hint: "+240 винт. · +15 опыт", rewards: &[Rifles(240.0), ArmyXp(15.0)] },
        FocusDef { idx: 81, days: 39, prereq: Some(80), col: 5, row:  9, title: "Экспед. корпус AEF", hint: "+25 опыт · +6% стаб.", rewards: &[ArmyXp(25.0), Stab(6.0)] },
        FocusDef { idx: 82, days: 51, prereq: Some(81), col: 5, row: 10, title: "Логистика Атлант.", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 83, days: 57, prereq: Some(82), col: 5, row: 11, title: "Танковый корпус", hint: "+30 опыт · +60 арт.", rewards: &[ArmyXp(30.0), Artillery(60.0)] },
        FocusDef { idx: 84, days: 64, prereq: Some(83), col: 5, row: 12, title: "Авиакорпус армии", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 85, days: 84, prereq: Some(84), col: 5, row: 13, title: "Ударный фронт", hint: "Элитный дух армии · +40", rewards: &[ImproveArmySpirit, ArmyXp(40.0), WarSup(8.0)] },
        FocusDef { idx: 86, days: 29, prereq: None    , col: 6, row:  0, title: "Белый флот", hint: "+20 опыт · +25 ПВ", rewards: &[ArmyXp(20.0), Pp(25.0)] },
        FocusDef { idx: 87, days: 38, prereq: Some(86), col: 6, row:  1, title: "Ньюпорт-Ньюс", hint: "+14 ЖЛ · +20 опыт", rewards: &[Resource { kind: 2, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 88, days: 44, prereq: Some(87), col: 6, row:  2, title: "Линкоры Нью-Йорк", hint: "+25 опыт · +5% ВП", rewards: &[ArmyXp(25.0), WarSup(5.0)] },
        FocusDef { idx: 89, days: 52, prereq: Some(88), col: 6, row:  3, title: "База Норфолк", hint: "+25 опыт · +25 ПВ", rewards: &[ArmyXp(25.0), Pp(25.0)] },
        FocusDef { idx: 90, days: 59, prereq: Some(89), col: 6, row:  4, title: "Тихоокеан. флот", hint: "+30 опыт · +25 ПВ", rewards: &[ArmyXp(30.0), Pp(25.0)] },
        FocusDef { idx: 91, days: 49, prereq: Some(90), col: 6, row:  5, title: "Закон о флоте 1916", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 92, days: 64, prereq: Some(91), col: 6, row:  6, title: "Эсминцы конвоя", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 93, days: 74, prereq: Some(92), col: 6, row:  7, title: "Паритет морей", hint: "+35 опыт · +35 ПВ", rewards: &[ArmyXp(35.0), Pp(35.0)] },
        FocusDef { idx: 94, days: 22, prereq: None    , col: 7, row:  0, title: "Заводы бр. Райт", hint: "+15 опыт · +20 ПВ", rewards: &[ArmyXp(15.0), Pp(20.0)] },
        FocusDef { idx: 95, days: 33, prereq: Some(94), col: 7, row:  1, title: "Авиазавод Кёртисс", hint: "+14 АЛ · +20 опыт", rewards: &[Resource { kind: 5, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 96, days: 44, prereq: Some(95), col: 7, row:  2, title: "Почтовые линии", hint: "+20 опыт · +25 ПВ", rewards: &[ArmyXp(20.0), Pp(25.0)] },
        FocusDef { idx: 97, days: 53, prereq: Some(96), col: 7, row:  3, title: "Разведка ВВС США", hint: "+25 опыт · +6% ВП", rewards: &[ArmyXp(25.0), WarSup(6.0)] },
        FocusDef { idx: 98, days: 46, prereq: Some(97), col: 7, row:  4, title: "Бомб. программа", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 99, days: 72, prereq: Some(98), col: 7, row:  5, title: "Воздушная служба", hint: "+35 опыт · +30 ПВ", rewards: &[ArmyXp(35.0), Pp(30.0)] },
    ];
    static JPN: [FocusDef; FOCUS_COUNT] = [
        FocusDef { idx:  0, days: 16, prereq: None    , col: 0, row:  0, title: "Реставрация Мэйдзи", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  1, days: 28, prereq: Some(0) , col: 0, row:  1, title: "Совет Гэнро", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx:  2, days: 43, prereq: Some(1) , col: 0, row:  2, title: "Кодекс Бусидо", hint: "+10% МОН · +30 ПВ", rewards: &[PartyPop { ideo: 0, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx:  3, days: 33, prereq: Some(2) , col: 0, row:  3, title: "Союз с Британией", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  4, days: 49, prereq: Some(3) , col: 0, row:  4, title: "Контроль Кореи", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx:  5, days: 62, prereq: Some(4) , col: 0, row:  5, title: "Двор в Токио", hint: "+12% МОН · +35 ПВ · -3% ВП", rewards: &[PartyPop { ideo: 0, delta: 12.0 }, Pp(35.0), WarSup(-3.0)] },
        FocusDef { idx:  6, days: 36, prereq: Some(5) , col: 0, row:  6, title: "Традиции Сёгуната", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  7, days: 47, prereq: Some(6) , col: 0, row:  7, title: "Порядок префектур", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx:  8, days: 69, prereq: Some(7) , col: 0, row:  8, title: "Опора на синто", hint: "+10% МОН · +30 ПВ", rewards: &[PartyPop { ideo: 0, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx:  9, days: 39, prereq: Some(8) , col: 0, row:  9, title: "Закон о печати", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 10, days: 51, prereq: Some(9) , col: 0, row: 10, title: "Династия Хризантемы", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 11, days: 62, prereq: Some(10), col: 0, row: 11, title: "Элита флота и армии", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 12, days: 52, prereq: Some(11), col: 0, row: 12, title: "Священный трон", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 13, days: 71, prereq: Some(12), col: 0, row: 13, title: "Авторитет Императора", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 14, days: 82, prereq: Some(13), col: 0, row: 14, title: "Величие Японии", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 15, days: 22, prereq: None    , col: 1, row:  0, title: "Движение Тайсё", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 16, days: 27, prereq: Some(15), col: 1, row:  1, title: "Сила Парламента", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 17, days: 39, prereq: Some(16), col: 1, row:  2, title: "Права прессы", hint: "+10% ДЕМ · +30 ПВ", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx: 18, days: 36, prereq: Some(17), col: 1, row:  3, title: "Всеобщее голосование", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 19, days: 49, prereq: Some(18), col: 1, row:  4, title: "Кабинет министров", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 20, days: 63, prereq: Some(19), col: 1, row:  5, title: "Мирный курс", hint: "+10% ДЕМ · +30 ПВ", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx: 21, days: 33, prereq: Some(20), col: 1, row:  6, title: "Реформа налогов", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 22, days: 44, prereq: Some(21), col: 1, row:  7, title: "Городское самоуправ.", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 23, days: 69, prereq: Some(22), col: 1, row:  8, title: "Независимые суды", hint: "+10% ДЕМ · +30 ПВ", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx: 24, days: 37, prereq: Some(23), col: 1, row:  9, title: "Закон о профсоюзах", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 25, days: 53, prereq: Some(24), col: 1, row: 10, title: "Образование народа", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 26, days: 63, prereq: Some(25), col: 1, row: 11, title: "Свободная торговля", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 27, days: 49, prereq: Some(26), col: 1, row: 12, title: "Баланс властей", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 28, days: 74, prereq: Some(27), col: 1, row: 13, title: "Демократия Островов", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 29, days: 81, prereq: Some(28), col: 1, row: 14, title: "Новая Конституция", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 30, days: 21, prereq: None    , col: 2, row:  0, title: "Рабочие Осаки", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 31, days: 28, prereq: Some(30), col: 2, row:  1, title: "Рисовые бунты", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 32, days: 41, prereq: Some(31), col: 2, row:  2, title: "Забастовки верфей", hint: "+14% КОМ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 2, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 33, days: 37, prereq: Some(32), col: 2, row:  3, title: "Красный Кобэ", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 34, days: 46, prereq: Some(33), col: 2, row:  4, title: "Советы матросов", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 35, days: 64, prereq: Some(34), col: 2, row:  5, title: "Экспропр. дзайбацу", hint: "+14% КОМ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 2, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 36, days: 33, prereq: Some(35), col: 2, row:  6, title: "Земля крестьянам", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 37, days: 43, prereq: Some(36), col: 2, row:  7, title: "Народный трибунал", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 38, days: 67, prereq: Some(37), col: 2, row:  8, title: "Фабкомы Токио", hint: "+14% КОМ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 2, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 39, days: 42, prereq: Some(38), col: 2, row:  9, title: "Красная гвардия", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 40, days: 53, prereq: Some(39), col: 2, row: 10, title: "Ликбез архипелага", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 41, days: 62, prereq: Some(40), col: 2, row: 11, title: "Плановый комитет", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 42, days: 49, prereq: Some(41), col: 2, row: 12, title: "Братство Азии", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 43, days: 72, prereq: Some(42), col: 2, row: 13, title: "Власть советов", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 44, days: 82, prereq: Some(43), col: 2, row: 14, title: "Социалист. Япония", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 45, days: 17, prereq: None    , col: 3, row:  0, title: "Чёрный дракон", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 46, days: 27, prereq: Some(45), col: 3, row:  1, title: "Курс на континент", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 47, days: 41, prereq: Some(46), col: 3, row:  2, title: "Молодые офицеры", hint: "+14% НАЦ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 3, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 48, days: 32, prereq: Some(47), col: 3, row:  3, title: "Квантунский авангард", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 49, days: 49, prereq: Some(48), col: 3, row:  4, title: "Стальной сёгунат", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 50, days: 66, prereq: Some(49), col: 3, row:  5, title: "Подчинить капитал", hint: "+14% НАЦ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 3, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 51, days: 34, prereq: Some(50), col: 3, row:  6, title: "Миф о величии", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 52, days: 46, prereq: Some(51), col: 3, row:  7, title: "Контроль проливов", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 53, days: 64, prereq: Some(52), col: 3, row:  8, title: "Мобилизация островов", hint: "+14% НАЦ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 3, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 54, days: 39, prereq: Some(53), col: 3, row:  9, title: "Культ дисциплины", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 55, days: 49, prereq: Some(54), col: 3, row: 10, title: "Южный вектор", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 56, days: 59, prereq: Some(55), col: 3, row: 11, title: "Сфера процветания", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 57, days: 44, prereq: Some(56), col: 3, row: 12, title: "Имперская диктатура", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 58, days: 76, prereq: Some(57), col: 3, row: 13, title: "Железная Азия", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 59, days: 81, prereq: Some(58), col: 3, row: 14, title: "Восходящее солнце", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 60, days: 24, prereq: None    , col: 4, row:  0, title: "Шахты Кюсю", hint: "+18 УГ · +12 ЖЛ", rewards: &[Resource { kind: 0, amount: 18 }, Resource { kind: 2, amount: 12 }] },
        FocusDef { idx: 61, days: 36, prereq: Some(60), col: 4, row:  1, title: "Уголь Хоккайдо", hint: "+16 ЖЛ · +14 УГ", rewards: &[Resource { kind: 2, amount: 16 }, Resource { kind: 0, amount: 14 }] },
        FocusDef { idx: 62, days: 42, prereq: Some(61), col: 4, row:  2, title: "Нефть Сахалина", hint: "+18 НФ · +20 ПВ", rewards: &[Resource { kind: 1, amount: 18 }, Pp(20.0)] },
        FocusDef { idx: 63, days: 63, prereq: Some(62), col: 4, row:  3, title: "Стимул дзайбацу", hint: "Улучш. дух экономики", rewards: &[ImproveEconSpirit, Pp(20.0)] },
        FocusDef { idx: 64, days: 71, prereq: Some(63), col: 4, row:  4, title: "Токийский универс.", hint: "+1 научная ячейка", rewards: &[ResearchSlot, Pp(15.0)] },
        FocusDef { idx: 65, days: 42, prereq: Some(64), col: 4, row:  5, title: "Заводы Мицубиси", hint: "+16 АЛ · +20 ПВ", rewards: &[Resource { kind: 5, amount: 16 }, Pp(20.0)] },
        FocusDef { idx: 66, days: 33, prereq: Some(65), col: 4, row:  6, title: "Порты Иокогамы", hint: "+30 ПВ · +5% стаб.", rewards: &[Pp(30.0), Stab(5.0)] },
        FocusDef { idx: 67, days: 44, prereq: Some(66), col: 4, row:  7, title: "Каучук Тайваня", hint: "+16 КЧ · +12 ВЛ", rewards: &[Resource { kind: 3, amount: 16 }, Resource { kind: 4, amount: 12 }] },
        FocusDef { idx: 68, days: 54, prereq: Some(67), col: 4, row:  8, title: "Арсенал Койсикава", hint: "+220 винт. · +50 арт.", rewards: &[Rifles(220.0), Artillery(50.0)] },
        FocusDef { idx: 69, days: 71, prereq: Some(68), col: 4, row:  9, title: "Электрификация", hint: "Улучш. дух экономики", rewards: &[ImproveEconSpirit, Stab(6.0)] },
        FocusDef { idx: 70, days: 46, prereq: Some(69), col: 4, row: 10, title: "Ж/д сеть Хонсю", hint: "+35 ПВ · +6% стаб.", rewards: &[Pp(35.0), Stab(6.0)] },
        FocusDef { idx: 71, days: 82, prereq: Some(70), col: 4, row: 11, title: "Институт Рикен", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ImproveEconSpirit, ArmyXp(15.0)] },
        FocusDef { idx: 72, days: 27, prereq: None    , col: 5, row:  0, title: "Арисака Тип 38", hint: "+220 винт. · +15 опыт", rewards: &[Rifles(220.0), ArmyXp(15.0)] },
        FocusDef { idx: 73, days: 34, prereq: Some(72), col: 5, row:  1, title: "Корейская армия", hint: "+260 винт. · +10 опыт", rewards: &[Rifles(260.0), ArmyXp(10.0)] },
        FocusDef { idx: 74, days: 38, prereq: Some(73), col: 5, row:  2, title: "Горные орудия", hint: "+75 арт. · +15 опыт", rewards: &[Artillery(75.0), ArmyXp(15.0)] },
        FocusDef { idx: 75, days: 66, prereq: Some(74), col: 5, row:  3, title: "Реформа штаба", hint: "Реформа духа армии", rewards: &[ImproveArmySpirit, ArmyXp(20.0)] },
        FocusDef { idx: 76, days: 42, prereq: Some(75), col: 5, row:  4, title: "Гвардия Императора", hint: "+20 опыт · +5% ВП", rewards: &[ArmyXp(20.0), WarSup(5.0)] },
        FocusDef { idx: 77, days: 44, prereq: Some(76), col: 5, row:  5, title: "Квантунск. корпус", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 78, days: 54, prereq: Some(77), col: 5, row:  6, title: "Школа офицеров", hint: "+90 арт. · +15 опыт", rewards: &[Artillery(90.0), ArmyXp(15.0)] },
        FocusDef { idx: 79, days: 66, prereq: Some(78), col: 5, row:  7, title: "Единый устав", hint: "Реформа духа армии", rewards: &[ImproveArmySpirit, Rifles(200.0)] },
        FocusDef { idx: 80, days: 41, prereq: Some(79), col: 5, row:  8, title: "Ночной бой", hint: "+240 винт. · +15 опыт", rewards: &[Rifles(240.0), ArmyXp(15.0)] },
        FocusDef { idx: 81, days: 42, prereq: Some(80), col: 5, row:  9, title: "Осадные гаубицы", hint: "+25 опыт · +6% стаб.", rewards: &[ArmyXp(25.0), Stab(6.0)] },
        FocusDef { idx: 82, days: 49, prereq: Some(81), col: 5, row: 10, title: "Штурмпехота", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 83, days: 54, prereq: Some(82), col: 5, row: 11, title: "Логистика островов", hint: "+30 опыт · +60 арт.", rewards: &[ArmyXp(30.0), Artillery(60.0)] },
        FocusDef { idx: 84, days: 62, prereq: Some(83), col: 5, row: 12, title: "Резервный призыв", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 85, days: 79, prereq: Some(84), col: 5, row: 13, title: "Стальной клинок", hint: "Элитный дух · +40 опыт", rewards: &[ImproveArmySpirit, ArmyXp(40.0), WarSup(8.0)] },
        FocusDef { idx: 86, days: 23, prereq: None    , col: 6, row:  0, title: "Доктрина 8–8", hint: "+20 опыт · +25 ПВ", rewards: &[ArmyXp(20.0), Pp(25.0)] },
        FocusDef { idx: 87, days: 38, prereq: Some(86), col: 6, row:  1, title: "Верфи Курэ", hint: "+14 ЖЛ · +20 опыт", rewards: &[Resource { kind: 2, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 88, days: 42, prereq: Some(87), col: 6, row:  2, title: "Линкор «Конго»", hint: "+25 опыт · +5% ВП", rewards: &[ArmyXp(25.0), WarSup(5.0)] },
        FocusDef { idx: 89, days: 52, prereq: Some(88), col: 6, row:  3, title: "База Сасэбо", hint: "+25 опыт · +25 ПВ", rewards: &[ArmyXp(25.0), Pp(25.0)] },
        FocusDef { idx: 90, days: 63, prereq: Some(89), col: 6, row:  4, title: "Эсминцы архипел.", hint: "+30 опыт · +25 ПВ", rewards: &[ArmyXp(30.0), Pp(25.0)] },
        FocusDef { idx: 91, days: 47, prereq: Some(90), col: 6, row:  5, title: "Подлодки Империи", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 92, days: 67, prereq: Some(91), col: 6, row:  6, title: "Крейсер. рейдеры", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 93, days: 79, prereq: Some(92), col: 6, row:  7, title: "Хозяева Тихого", hint: "+35 опыт · +35 ПВ", rewards: &[ArmyXp(35.0), Pp(35.0)] },
        FocusDef { idx: 94, days: 19, prereq: None    , col: 7, row:  0, title: "Баллонная рота", hint: "+15 опыт · +20 ПВ", rewards: &[ArmyXp(15.0), Pp(20.0)] },
        FocusDef { idx: 95, days: 33, prereq: Some(94), col: 7, row:  1, title: "Завод Накадзима", hint: "+14 АЛ · +20 опыт", rewards: &[Resource { kind: 5, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 96, days: 43, prereq: Some(95), col: 7, row:  2, title: "Морская авиация", hint: "+20 опыт · +25 ПВ", rewards: &[ArmyXp(20.0), Pp(25.0)] },
        FocusDef { idx: 97, days: 52, prereq: Some(96), col: 7, row:  3, title: "Разведка морей", hint: "+25 опыт · +6% ВП", rewards: &[ArmyXp(25.0), WarSup(6.0)] },
        FocusDef { idx: 98, days: 47, prereq: Some(97), col: 7, row:  4, title: "Палубная авиация", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 99, days: 74, prereq: Some(98), col: 7, row:  5, title: "Имперские ВВС", hint: "+35 опыт · +30 ПВ", rewards: &[ArmyXp(35.0), Pp(30.0)] },
    ];
    static QNG: [FocusDef; FOCUS_COUNT] = [
        FocusDef { idx:  0, days: 21, prereq: None    , col: 0, row:  0, title: "Реформа двора", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  1, days: 24, prereq: Some(0) , col: 0, row:  1, title: "Новая политика Цин", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx:  2, days: 42, prereq: Some(1) , col: 0, row:  2, title: "Имперский совет", hint: "+10% МОН · +30 ПВ", rewards: &[PartyPop { ideo: 0, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx:  3, days: 31, prereq: Some(2) , col: 0, row:  3, title: "Защита Маньчжурии", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  4, days: 46, prereq: Some(3) , col: 0, row:  4, title: "Почтовая и ж/д", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx:  5, days: 62, prereq: Some(4) , col: 0, row:  5, title: "Возрождение Цин", hint: "+12% МОН · +35 ПВ · -3% ВП", rewards: &[PartyPop { ideo: 0, delta: 12.0 }, Pp(35.0), WarSup(-3.0)] },
        FocusDef { idx:  6, days: 36, prereq: Some(5) , col: 0, row:  6, title: "Имперский кабинет", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  7, days: 44, prereq: Some(6) , col: 0, row:  7, title: "Придворная гвардия", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx:  8, days: 71, prereq: Some(7) , col: 0, row:  8, title: "Опора на духовенство", hint: "+200 винт. · +50 арт.", rewards: &[Rifles(200.0), Artillery(50.0)] },
        FocusDef { idx:  9, days: 38, prereq: Some(8) , col: 0, row:  9, title: "Укрепление цензуры", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 10, days: 49, prereq: Some(9) , col: 0, row: 10, title: "Трон и отечество", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 11, days: 61, prereq: Some(10), col: 0, row: 11, title: "Династич. браки", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 12, days: 52, prereq: Some(11), col: 0, row: 12, title: "Слово монарха", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 13, days: 71, prereq: Some(12), col: 0, row: 13, title: "Орденская элита", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 14, days: 78, prereq: Some(13), col: 0, row: 14, title: "Торжество короны", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 15, days: 22, prereq: None    , col: 1, row:  0, title: "Тунмэнхой", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 16, days: 26, prereq: Some(15), col: 1, row:  1, title: "Собрание провинций", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 17, days: 41, prereq: Some(16), col: 1, row:  2, title: "Три принципа", hint: "+10% ДЕМ · +30 ПВ", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx: 18, days: 33, prereq: Some(17), col: 1, row:  3, title: "Конституц. Китай", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 19, days: 47, prereq: Some(18), col: 1, row:  4, title: "Мирная республика", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 20, days: 64, prereq: Some(19), col: 1, row:  5, title: "Республика Китай", hint: "+10% ДЕМ · +30 ПВ", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx: 21, days: 33, prereq: Some(20), col: 1, row:  6, title: "Парламентск. комитет", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 22, days: 47, prereq: Some(21), col: 1, row:  7, title: "Свободная пресса", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 23, days: 69, prereq: Some(22), col: 1, row:  8, title: "Независимые суды", hint: "+200 винт. · +50 арт.", rewards: &[Rifles(200.0), Artillery(50.0)] },
        FocusDef { idx: 24, days: 38, prereq: Some(23), col: 1, row:  9, title: "Закон о выборах", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 25, days: 52, prereq: Some(24), col: 1, row: 10, title: "Совет министров", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 26, days: 64, prereq: Some(25), col: 1, row: 11, title: "Социальные реформы", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 27, days: 48, prereq: Some(26), col: 1, row: 12, title: "Права автономий", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 28, days: 72, prereq: Some(27), col: 1, row: 13, title: "Международн. лига", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 29, days: 79, prereq: Some(28), col: 1, row: 14, title: "Расцвет демократии", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 30, days: 19, prereq: None    , col: 2, row:  0, title: "Кружок рабочих", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 31, days: 24, prereq: Some(30), col: 2, row:  1, title: "Восстание шахтёров", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 32, days: 43, prereq: Some(31), col: 2, row:  2, title: "Советы Шанхая", hint: "+14% КОМ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 2, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 33, days: 34, prereq: Some(32), col: 2, row:  3, title: "Красная гвардия", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 34, days: 44, prereq: Some(33), col: 2, row:  4, title: "Земля крестьянам", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 35, days: 63, prereq: Some(34), col: 2, row:  5, title: "Народный Китай", hint: "+14% КОМ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 2, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 36, days: 33, prereq: Some(35), col: 2, row:  6, title: "Совет народных ком.", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 37, days: 41, prereq: Some(36), col: 2, row:  7, title: "Красная печать", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 38, days: 71, prereq: Some(37), col: 2, row:  8, title: "Очищение аппарата", hint: "+14% КОМ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 2, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 39, days: 42, prereq: Some(38), col: 2, row:  9, title: "Профсоюзн. контроль", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 40, days: 52, prereq: Some(39), col: 2, row: 10, title: "Коллект. хозяйства", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 41, days: 63, prereq: Some(40), col: 2, row: 11, title: "Ликбез и школы", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 42, days: 49, prereq: Some(41), col: 2, row: 12, title: "Дворец труда", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 43, days: 73, prereq: Some(42), col: 2, row: 13, title: "Интернационал", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 44, days: 79, prereq: Some(43), col: 2, row: 14, title: "Победа пролетариата", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 45, days: 17, prereq: None    , col: 3, row:  0, title: "Бэйянский блок", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 46, days: 32, prereq: Some(45), col: 3, row:  1, title: "Железный маршал", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 47, days: 41, prereq: Some(46), col: 3, row:  2, title: "Отмена концессий", hint: "+14% НАЦ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 3, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 48, days: 32, prereq: Some(47), col: 3, row:  3, title: "Народный порыв", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 49, days: 51, prereq: Some(48), col: 3, row:  4, title: "Единый Китай", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 50, days: 62, prereq: Some(49), col: 3, row:  5, title: "Великий Дракон", hint: "+14% НАЦ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 3, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 51, days: 33, prereq: Some(50), col: 3, row:  6, title: "Молодёжн. корпуса", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 52, days: 44, prereq: Some(51), col: 3, row:  7, title: "Культ дисциплины", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 53, days: 68, prereq: Some(52), col: 3, row:  8, title: "Пропаганда воли", hint: "+14% НАЦ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 3, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 54, days: 42, prereq: Some(53), col: 3, row:  9, title: "Единый синдикат", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 55, days: 51, prereq: Some(54), col: 3, row: 10, title: "Оборона нации", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 56, days: 59, prereq: Some(55), col: 3, row: 11, title: "Границы предков", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 57, days: 47, prereq: Some(56), col: 3, row: 12, title: "Стальная партия", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 58, days: 76, prereq: Some(57), col: 3, row: 13, title: "Железный порядок", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 59, days: 77, prereq: Some(58), col: 3, row: 14, title: "Триумф нации", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 60, days: 29, prereq: None    , col: 4, row:  0, title: "Уголь Шаньси", hint: "+18 УГ · +12 ЖЛ", rewards: &[Resource { kind: 0, amount: 18 }, Resource { kind: 2, amount: 12 }] },
        FocusDef { idx: 61, days: 31, prereq: Some(60), col: 4, row:  1, title: "Шахты Юньнани", hint: "+16 ЖЛ · +14 УГ", rewards: &[Resource { kind: 2, amount: 16 }, Resource { kind: 0, amount: 14 }] },
        FocusDef { idx: 62, days: 44, prereq: Some(61), col: 4, row:  2, title: "Сычуаньск. нефть", hint: "+18 НФ · +20 ПВ", rewards: &[Resource { kind: 1, amount: 18 }, Pp(20.0)] },
        FocusDef { idx: 63, days: 69, prereq: Some(62), col: 4, row:  3, title: "Индустр. подъём", hint: "Улучш. дух экономики", rewards: &[ImproveEconSpirit, Pp(20.0)] },
        FocusDef { idx: 64, days: 74, prereq: Some(63), col: 4, row:  4, title: "Имперск. академия", hint: "+1 научная ячейка", rewards: &[ResearchSlot, Pp(15.0)] },
        FocusDef { idx: 65, days: 39, prereq: Some(64), col: 4, row:  5, title: "Фуцзяньск. вольфрам", hint: "+16 АЛ · +20 ПВ", rewards: &[Resource { kind: 5, amount: 16 }, Pp(20.0)] },
        FocusDef { idx: 66, days: 33, prereq: Some(65), col: 4, row:  6, title: "Канал и дороги", hint: "+30 ПВ · +5% стаб.", rewards: &[Pp(30.0), Stab(5.0)] },
        FocusDef { idx: 67, days: 44, prereq: Some(66), col: 4, row:  7, title: "Каучук Хайнаня", hint: "+16 КЧ · +12 ВЛ", rewards: &[Resource { kind: 3, amount: 16 }, Resource { kind: 4, amount: 12 }] },
        FocusDef { idx: 68, days: 53, prereq: Some(67), col: 4, row:  8, title: "Ханьянск. заводы", hint: "+220 винт. · +50 арт.", rewards: &[Rifles(220.0), Artillery(50.0)] },
        FocusDef { idx: 69, days: 68, prereq: Some(68), col: 4, row:  9, title: "Алюминий Гуанси", hint: "Улучш. дух экономики", rewards: &[ImproveEconSpirit, Stab(6.0)] },
        FocusDef { idx: 70, days: 52, prereq: Some(69), col: 4, row: 10, title: "Порты Шанхая", hint: "+35 ПВ · +6% стаб.", rewards: &[Pp(35.0), Stab(6.0)] },
        FocusDef { idx: 71, days: 82, prereq: Some(70), col: 4, row: 11, title: "Пекинск. универс.", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ImproveEconSpirit, ArmyXp(15.0)] },
        FocusDef { idx: 72, days: 24, prereq: None    , col: 5, row:  0, title: "Бэйянск. армия", hint: "+220 винт. · +15 опыт", rewards: &[Rifles(220.0), ArmyXp(15.0)] },
        FocusDef { idx: 73, days: 34, prereq: Some(72), col: 5, row:  1, title: "Арсенал Цзяннань", hint: "+260 винт. · +10 опыт", rewards: &[Rifles(260.0), ArmyXp(10.0)] },
        FocusDef { idx: 74, days: 38, prereq: Some(73), col: 5, row:  2, title: "Орудия Круппа", hint: "+75 арт. · +15 опыт", rewards: &[Artillery(75.0), ArmyXp(15.0)] },
        FocusDef { idx: 75, days: 66, prereq: Some(74), col: 5, row:  3, title: "Реформа штаба", hint: "Реформа духа армии", rewards: &[ImproveArmySpirit, ArmyXp(20.0)] },
        FocusDef { idx: 76, days: 42, prereq: Some(75), col: 5, row:  4, title: "Офицерск. школа", hint: "+20 опыт · +5% ВП", rewards: &[ArmyXp(20.0), WarSup(5.0)] },
        FocusDef { idx: 77, days: 49, prereq: Some(76), col: 5, row:  5, title: "Оборона Пекина", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 78, days: 56, prereq: Some(77), col: 5, row:  6, title: "Конница Монголии", hint: "+90 арт. · +15 опыт", rewards: &[Artillery(90.0), ArmyXp(15.0)] },
        FocusDef { idx: 79, days: 66, prereq: Some(78), col: 5, row:  7, title: "Новые дивизии Юга", hint: "Реформа духа армии", rewards: &[ImproveArmySpirit, Rifles(200.0)] },
        FocusDef { idx: 80, days: 43, prereq: Some(79), col: 5, row:  8, title: "Крепости Янцзы", hint: "+240 винт. · +15 опыт", rewards: &[Rifles(240.0), ArmyXp(15.0)] },
        FocusDef { idx: 81, days: 41, prereq: Some(80), col: 5, row:  9, title: "Совр. Генштаб", hint: "+25 опыт · +6% стаб.", rewards: &[ArmyXp(25.0), Stab(6.0)] },
        FocusDef { idx: 82, days: 48, prereq: Some(81), col: 5, row: 10, title: "Сталь Поднебесной", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 83, days: 59, prereq: Some(82), col: 5, row: 11, title: "Отборные корпуса", hint: "+30 опыт · +60 арт.", rewards: &[ArmyXp(30.0), Artillery(60.0)] },
        FocusDef { idx: 84, days: 62, prereq: Some(83), col: 5, row: 12, title: "Резерв империи", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 85, days: 82, prereq: Some(84), col: 5, row: 13, title: "Великий марш", hint: "Элитный дух армии · +40", rewards: &[ImproveArmySpirit, ArmyXp(40.0), WarSup(8.0)] },
        FocusDef { idx: 86, days: 23, prereq: None    , col: 6, row:  0, title: "Фучжоуск. верфи", hint: "+20 опыт · +25 ПВ", rewards: &[ArmyXp(20.0), Pp(25.0)] },
        FocusDef { idx: 87, days: 39, prereq: Some(86), col: 6, row:  1, title: "Крейсеры Хай-Ци", hint: "+14 ЖЛ · +20 опыт", rewards: &[Resource { kind: 2, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 88, days: 42, prereq: Some(87), col: 6, row:  2, title: "База Вэйхайвэй", hint: "+25 опыт · +5% ВП", rewards: &[ArmyXp(25.0), WarSup(5.0)] },
        FocusDef { idx: 89, days: 51, prereq: Some(88), col: 6, row:  3, title: "Порт Тяньцзинь", hint: "+25 опыт · +25 ПВ", rewards: &[ArmyXp(25.0), Pp(25.0)] },
        FocusDef { idx: 90, days: 64, prereq: Some(89), col: 6, row:  4, title: "Флотилия Янцзы", hint: "+30 опыт · +25 ПВ", rewards: &[ArmyXp(30.0), Pp(25.0)] },
        FocusDef { idx: 91, days: 51, prereq: Some(90), col: 6, row:  5, title: "Берег. оборона", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 92, days: 66, prereq: Some(91), col: 6, row:  6, title: "Конвои морей", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 93, days: 73, prereq: Some(92), col: 6, row:  7, title: "Новый Бэйян", hint: "+35 опыт · +35 ПВ", rewards: &[ArmyXp(35.0), Pp(35.0)] },
        FocusDef { idx: 94, days: 22, prereq: None    , col: 7, row:  0, title: "Школа Наньюань", hint: "+15 опыт · +20 ПВ", rewards: &[ArmyXp(15.0), Pp(20.0)] },
        FocusDef { idx: 95, days: 33, prereq: Some(94), col: 7, row:  1, title: "Закупка бипланов", hint: "+14 АЛ · +20 опыт", rewards: &[Resource { kind: 5, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 96, days: 44, prereq: Some(95), col: 7, row:  2, title: "Возд. почта", hint: "+20 опыт · +25 ПВ", rewards: &[ArmyXp(20.0), Pp(25.0)] },
        FocusDef { idx: 97, days: 54, prereq: Some(96), col: 7, row:  3, title: "Возд. разведка", hint: "+25 опыт · +6% ВП", rewards: &[ArmyXp(25.0), WarSup(6.0)] },
        FocusDef { idx: 98, days: 46, prereq: Some(97), col: 7, row:  4, title: "Бомб. эскадра", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 99, days: 74, prereq: Some(98), col: 7, row:  5, title: "Авиакорпус Цин", hint: "+35 опыт · +30 ПВ", rewards: &[ArmyXp(35.0), Pp(30.0)] },
    ];
    static GENERIC: [FocusDef; FOCUS_COUNT] = [
        FocusDef { idx:  0, days: 16, prereq: None    , col: 0, row:  0, title: "Власть короны", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  1, days: 28, prereq: Some(0) , col: 0, row:  1, title: "Укрепление двора", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx:  2, days: 42, prereq: Some(1) , col: 0, row:  2, title: "Союз знати", hint: "+10% МОН · +30 ПВ", rewards: &[PartyPop { ideo: 0, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx:  3, days: 31, prereq: Some(2) , col: 0, row:  3, title: "Традицион. курс", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  4, days: 48, prereq: Some(3) , col: 0, row:  4, title: "Порядок и честь", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx:  5, days: 62, prereq: Some(4) , col: 0, row:  5, title: "Слава династии", hint: "+12% МОН · +35 ПВ · -3% ВП", rewards: &[PartyPop { ideo: 0, delta: 12.0 }, Pp(35.0), WarSup(-3.0)] },
        FocusDef { idx:  6, days: 36, prereq: Some(5) , col: 0, row:  6, title: "Имперский кабинет", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx:  7, days: 44, prereq: Some(6) , col: 0, row:  7, title: "Придворная гвардия", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx:  8, days: 71, prereq: Some(7) , col: 0, row:  8, title: "Опора на духовенство", hint: "+200 винт. · +50 арт.", rewards: &[Rifles(200.0), Artillery(50.0)] },
        FocusDef { idx:  9, days: 38, prereq: Some(8) , col: 0, row:  9, title: "Укрепление цензуры", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 10, days: 49, prereq: Some(9) , col: 0, row: 10, title: "Трон и отечество", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 11, days: 61, prereq: Some(10), col: 0, row: 11, title: "Династич. браки", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 12, days: 52, prereq: Some(11), col: 0, row: 12, title: "Слово монарха", hint: "+8% МОН · +20 ПВ", rewards: &[PartyPop { ideo: 0, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 13, days: 71, prereq: Some(12), col: 0, row: 13, title: "Орденская элита", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 14, days: 78, prereq: Some(13), col: 0, row: 14, title: "Торжество короны", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 15, days: 19, prereq: None    , col: 1, row:  0, title: "Голос парламента", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 16, days: 24, prereq: Some(15), col: 1, row:  1, title: "Свободн. выборы", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 17, days: 39, prereq: Some(16), col: 1, row:  2, title: "Гражданск. права", hint: "+10% ДЕМ · +30 ПВ", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx: 18, days: 31, prereq: Some(17), col: 1, row:  3, title: "Мирные договоры", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 19, days: 44, prereq: Some(18), col: 1, row:  4, title: "Открытая торговля", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 20, days: 64, prereq: Some(19), col: 1, row:  5, title: "Демократ. подъём", hint: "+10% ДЕМ · +30 ПВ", rewards: &[PartyPop { ideo: 1, delta: 10.0 }, Pp(30.0)] },
        FocusDef { idx: 21, days: 33, prereq: Some(20), col: 1, row:  6, title: "Парламентск. комитет", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 22, days: 47, prereq: Some(21), col: 1, row:  7, title: "Свободная пресса", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 23, days: 69, prereq: Some(22), col: 1, row:  8, title: "Независимые суды", hint: "+200 винт. · +50 арт.", rewards: &[Rifles(200.0), Artillery(50.0)] },
        FocusDef { idx: 24, days: 38, prereq: Some(23), col: 1, row:  9, title: "Закон о выборах", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 25, days: 52, prereq: Some(24), col: 1, row: 10, title: "Совет министров", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 26, days: 64, prereq: Some(25), col: 1, row: 11, title: "Социальные реформы", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 27, days: 48, prereq: Some(26), col: 1, row: 12, title: "Права автономий", hint: "+8% ДЕМ · +20 ПВ", rewards: &[PartyPop { ideo: 1, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 28, days: 72, prereq: Some(27), col: 1, row: 13, title: "Международн. лига", hint: "+25 ПВ · +5% стаб.", rewards: &[Pp(25.0), Stab(5.0)] },
        FocusDef { idx: 29, days: 79, prereq: Some(28), col: 1, row: 14, title: "Расцвет демократии", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 30, days: 17, prereq: None    , col: 2, row:  0, title: "Союз рабочих", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 31, days: 32, prereq: Some(30), col: 2, row:  1, title: "Всеобщие стачки", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 32, days: 38, prereq: Some(31), col: 2, row:  2, title: "Народные советы", hint: "+14% КОМ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 2, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 33, days: 34, prereq: Some(32), col: 2, row:  3, title: "Красная стража", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 34, days: 46, prereq: Some(33), col: 2, row:  4, title: "Общее хозяйство", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 35, days: 62, prereq: Some(34), col: 2, row:  5, title: "Власть трудящихся", hint: "+14% КОМ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 2, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 36, days: 33, prereq: Some(35), col: 2, row:  6, title: "Совет народных ком.", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 37, days: 41, prereq: Some(36), col: 2, row:  7, title: "Красная печать", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 38, days: 71, prereq: Some(37), col: 2, row:  8, title: "Очищение аппарата", hint: "+14% КОМ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 2, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 39, days: 42, prereq: Some(38), col: 2, row:  9, title: "Профсоюзн. контроль", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 40, days: 52, prereq: Some(39), col: 2, row: 10, title: "Коллект. хозяйства", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 41, days: 63, prereq: Some(40), col: 2, row: 11, title: "Ликбез и школы", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 42, days: 49, prereq: Some(41), col: 2, row: 12, title: "Дворец труда", hint: "+8% КОМ · +20 ПВ", rewards: &[PartyPop { ideo: 2, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 43, days: 73, prereq: Some(42), col: 2, row: 13, title: "Интернационал", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 44, days: 79, prereq: Some(43), col: 2, row: 14, title: "Победа пролетариата", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 45, days: 22, prereq: None    , col: 3, row:  0, title: "Национал. фронт", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 46, days: 27, prereq: Some(45), col: 3, row:  1, title: "Воля народа", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 47, days: 44, prereq: Some(46), col: 3, row:  2, title: "Твёрдая рука", hint: "+14% НАЦ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 3, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 48, days: 33, prereq: Some(47), col: 3, row:  3, title: "Сильная граница", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 49, days: 49, prereq: Some(48), col: 3, row:  4, title: "Время действий", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 50, days: 62, prereq: Some(49), col: 3, row:  5, title: "Великая держава", hint: "+14% НАЦ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 3, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 51, days: 33, prereq: Some(50), col: 3, row:  6, title: "Молодёжн. корпуса", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 52, days: 44, prereq: Some(51), col: 3, row:  7, title: "Культ дисциплины", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 53, days: 68, prereq: Some(52), col: 3, row:  8, title: "Пропаганда воли", hint: "+14% НАЦ · +35 ПВ · -4% стаб.", rewards: &[PartyPop { ideo: 3, delta: 14.0 }, Pp(35.0), Stab(-4.0)] },
        FocusDef { idx: 54, days: 42, prereq: Some(53), col: 3, row:  9, title: "Единый синдикат", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 55, days: 51, prereq: Some(54), col: 3, row: 10, title: "Оборона нации", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 56, days: 59, prereq: Some(55), col: 3, row: 11, title: "Границы предков", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 57, days: 47, prereq: Some(56), col: 3, row: 12, title: "Стальная партия", hint: "+8% НАЦ · +20 ПВ", rewards: &[PartyPop { ideo: 3, delta: 8.0 }, Pp(20.0)] },
        FocusDef { idx: 58, days: 76, prereq: Some(57), col: 3, row: 13, title: "Железный порядок", hint: "+25 ПВ · +6% ВП", rewards: &[Pp(25.0), WarSup(6.0)] },
        FocusDef { idx: 59, days: 77, prereq: Some(58), col: 3, row: 14, title: "Триумф нации", hint: "+12% стаб. · +10% ВП · +50 ПВ", rewards: &[Stab(12.0), WarSup(10.0), Pp(50.0)] },
        FocusDef { idx: 60, days: 31, prereq: None    , col: 4, row:  0, title: "Развитие шахт", hint: "+18 УГ · +12 ЖЛ", rewards: &[Resource { kind: 0, amount: 18 }, Resource { kind: 2, amount: 12 }] },
        FocusDef { idx: 61, days: 32, prereq: Some(60), col: 4, row:  1, title: "Металлургия", hint: "+16 ЖЛ · +14 УГ", rewards: &[Resource { kind: 2, amount: 16 }, Resource { kind: 0, amount: 14 }] },
        FocusDef { idx: 62, days: 44, prereq: Some(61), col: 4, row:  2, title: "Поиск нефти", hint: "+18 НФ · +20 ПВ", rewards: &[Resource { kind: 1, amount: 18 }, Pp(20.0)] },
        FocusDef { idx: 63, days: 64, prereq: Some(62), col: 4, row:  3, title: "Промышл. рывок", hint: "Улучш. дух экономики", rewards: &[ImproveEconSpirit, Pp(20.0)] },
        FocusDef { idx: 64, days: 71, prereq: Some(63), col: 4, row:  4, title: "Научный институт", hint: "+1 научная ячейка", rewards: &[ResearchSlot, Pp(15.0)] },
        FocusDef { idx: 65, days: 42, prereq: Some(64), col: 4, row:  5, title: "Железные дороги", hint: "+16 АЛ · +20 ПВ", rewards: &[Resource { kind: 5, amount: 16 }, Pp(20.0)] },
        FocusDef { idx: 66, days: 34, prereq: Some(65), col: 4, row:  6, title: "Торговые порты", hint: "+30 ПВ · +5% стаб.", rewards: &[Pp(30.0), Stab(5.0)] },
        FocusDef { idx: 67, days: 48, prereq: Some(66), col: 4, row:  7, title: "Редкие металлы", hint: "+16 КЧ · +12 ВЛ", rewards: &[Resource { kind: 3, amount: 16 }, Resource { kind: 4, amount: 12 }] },
        FocusDef { idx: 68, days: 56, prereq: Some(67), col: 4, row:  8, title: "Гос. арсеналы", hint: "+220 винт. · +50 арт.", rewards: &[Rifles(220.0), Artillery(50.0)] },
        FocusDef { idx: 69, days: 72, prereq: Some(68), col: 4, row:  9, title: "Обновление цехов", hint: "Улучш. дух экономики", rewards: &[ImproveEconSpirit, Stab(6.0)] },
        FocusDef { idx: 70, days: 46, prereq: Some(69), col: 4, row: 10, title: "Энергосеть", hint: "+35 ПВ · +6% стаб.", rewards: &[Pp(35.0), Stab(6.0)] },
        FocusDef { idx: 71, days: 76, prereq: Some(70), col: 4, row: 11, title: "Высшая техшкола", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ImproveEconSpirit, ArmyXp(15.0)] },
        FocusDef { idx: 72, days: 26, prereq: None    , col: 5, row:  0, title: "Модернизация армии", hint: "+220 винт. · +15 опыт", rewards: &[Rifles(220.0), ArmyXp(15.0)] },
        FocusDef { idx: 73, days: 32, prereq: Some(72), col: 5, row:  1, title: "Новые винтовки", hint: "+260 винт. · +10 опыт", rewards: &[Rifles(260.0), ArmyXp(10.0)] },
        FocusDef { idx: 74, days: 39, prereq: Some(73), col: 5, row:  2, title: "Полев. артиллерия", hint: "+75 арт. · +15 опыт", rewards: &[Artillery(75.0), ArmyXp(15.0)] },
        FocusDef { idx: 75, days: 66, prereq: Some(74), col: 5, row:  3, title: "Реформа штаба", hint: "Реформа духа армии", rewards: &[ImproveArmySpirit, ArmyXp(20.0)] },
        FocusDef { idx: 76, days: 38, prereq: Some(75), col: 5, row:  4, title: "Военное училище", hint: "+20 опыт · +5% ВП", rewards: &[ArmyXp(20.0), WarSup(5.0)] },
        FocusDef { idx: 77, days: 47, prereq: Some(76), col: 5, row:  5, title: "Оборонные линии", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 78, days: 53, prereq: Some(77), col: 5, row:  6, title: "Резервная служба", hint: "+90 арт. · +15 опыт", rewards: &[Artillery(90.0), ArmyXp(15.0)] },
        FocusDef { idx: 79, days: 67, prereq: Some(78), col: 5, row:  7, title: "Ударные части", hint: "Реформа духа армии", rewards: &[ImproveArmySpirit, Rifles(200.0)] },
        FocusDef { idx: 80, days: 43, prereq: Some(79), col: 5, row:  8, title: "Инженерн. войска", hint: "+240 винт. · +15 опыт", rewards: &[Rifles(240.0), ArmyXp(15.0)] },
        FocusDef { idx: 81, days: 36, prereq: Some(80), col: 5, row:  9, title: "Генеральн. штаб", hint: "+25 опыт · +6% стаб.", rewards: &[ArmyXp(25.0), Stab(6.0)] },
        FocusDef { idx: 82, days: 53, prereq: Some(81), col: 5, row: 10, title: "Оборон. доктрина", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 83, days: 61, prereq: Some(82), col: 5, row: 11, title: "Элитная гвардия", hint: "+30 опыт · +60 арт.", rewards: &[ArmyXp(30.0), Artillery(60.0)] },
        FocusDef { idx: 84, days: 62, prereq: Some(83), col: 5, row: 12, title: "Боевой резерв", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 85, days: 78, prereq: Some(84), col: 5, row: 13, title: "Решающий удар", hint: "Элитный дух армии · +40", rewards: &[ImproveArmySpirit, ArmyXp(40.0), WarSup(8.0)] },
        FocusDef { idx: 86, days: 28, prereq: None    , col: 6, row:  0, title: "Портовая программа", hint: "+20 опыт · +25 ПВ", rewards: &[ArmyXp(20.0), Pp(25.0)] },
        FocusDef { idx: 87, days: 37, prereq: Some(86), col: 6, row:  1, title: "Береговые верфи", hint: "+14 ЖЛ · +20 опыт", rewards: &[Resource { kind: 2, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 88, days: 44, prereq: Some(87), col: 6, row:  2, title: "Патрульн. корабли", hint: "+25 опыт · +5% ВП", rewards: &[ArmyXp(25.0), WarSup(5.0)] },
        FocusDef { idx: 89, days: 54, prereq: Some(88), col: 6, row:  3, title: "Учебная база", hint: "+25 опыт · +25 ПВ", rewards: &[ArmyXp(25.0), Pp(25.0)] },
        FocusDef { idx: 90, days: 61, prereq: Some(89), col: 6, row:  4, title: "Морская академия", hint: "+30 опыт · +25 ПВ", rewards: &[ArmyXp(30.0), Pp(25.0)] },
        FocusDef { idx: 91, days: 46, prereq: Some(90), col: 6, row:  5, title: "Минная оборона", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 92, days: 69, prereq: Some(91), col: 6, row:  6, title: "Конвойный флот", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 93, days: 77, prereq: Some(92), col: 6, row:  7, title: "Флот защиты", hint: "+35 опыт · +35 ПВ", rewards: &[ArmyXp(35.0), Pp(35.0)] },
        FocusDef { idx: 94, days: 22, prereq: None    , col: 7, row:  0, title: "Лётный отряд", hint: "+15 опыт · +20 ПВ", rewards: &[ArmyXp(15.0), Pp(20.0)] },
        FocusDef { idx: 95, days: 33, prereq: Some(94), col: 7, row:  1, title: "Учебные бипланы", hint: "+14 АЛ · +20 опыт", rewards: &[Resource { kind: 5, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 96, days: 41, prereq: Some(95), col: 7, row:  2, title: "Полевой аэродром", hint: "+20 опыт · +25 ПВ", rewards: &[ArmyXp(20.0), Pp(25.0)] },
        FocusDef { idx: 97, days: 54, prereq: Some(96), col: 7, row:  3, title: "Развед. авиация", hint: "+25 опыт · +6% ВП", rewards: &[ArmyXp(25.0), WarSup(6.0)] },
        FocusDef { idx: 98, days: 47, prereq: Some(97), col: 7, row:  4, title: "Ударн. эскадрилья", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 99, days: 72, prereq: Some(98), col: 7, row:  5, title: "Национальные ВВС", hint: "+35 опыт · +30 ПВ", rewards: &[ArmyXp(35.0), Pp(30.0)] },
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
        8 => &JPN,
        9 => &QNG,
        _ => &GENERIC,
    }
}

pub fn focus_lore_text(col: u8, row: u8, title: &str, cname: &str) -> String {
    match col {
        0 => match row {
            0 => format!("«{}»: двор {} опирается на трон и ищет выход из кризиса без потрясений.", title, cname),
            1 => format!("«{}»: знать и сановники {} объединяются ради порядка и преемственности.", title, cname),
            2 => format!("«{}»: государственная машина {} ограничивает радикальную оппозицию.", title, cname),
            3 => format!("«{}»: {} защищает традиционный престиж и исторические союзы.", title, cname),
            4 => format!("«{}»: внешняя политика {} строится на союзе консервативных держав.", title, cname),
            5 => format!("«{}»: жёсткие меры короны укрепляют трон {}, но охлаждают часть общества (-ВП).", title, cname),
            6 => format!("«{}»: министры {} перестраивают управление под контроль монарха.", title, cname),
            7 => format!("«{}»: двор {} усиливает гвардию и опирается на верные гарнизоны.", title, cname),
            8 => format!("«{}»: традиционные институты {} получают государственную поддержку.", title, cname),
            9 => format!("«{}»: цензура и полиция {} сдерживают подпольные кружки.", title, cname),
            10 => format!("«{}»: союз короны и элит делает власть {} практически нерушимой.", title, cname),
            11 => format!("«{}»: высшие офицеры {} присягают на личную верность престолу.", title, cname),
            12 => format!("«{}»: {} формирует прочный имперский блок на международной арене.", title, cname),
            13 => format!("«{}»: слово правителя {} становится высшим законом державы.", title, cname),
            _ => format!("«{}»: монархический триумф {} закрепляет выбранный исторический курс.", title, cname),
        },
        1 => match row {
            0 => format!("«{}»: в {} набирает силу движение за парламент и реформы.", title, cname),
            1 => format!("«{}»: либералы и умеренные {} требуют ответственного кабинета.", title, cname),
            2 => format!("«{}»: пресса и общество {} выходят из-под прежних ограничений.", title, cname),
            3 => format!("«{}»: {} расширяет избирательные права и укрепляет доверие граждан.", title, cname),
            4 => format!("«{}»: реформа правительства делает власть {} более предсказуемой.", title, cname),
            5 => format!("«{}»: дипломатия {} ориентируется на мир и торговые договоры.", title, cname),
            6 => format!("«{}»: новые законы {} модернизируют налоги и бюджет.", title, cname),
            7 => format!("«{}»: местное самоуправление {} получает больше полномочий.", title, cname),
            8 => format!("«{}»: судебная реформа укрепляет законность в {}.", title, cname),
            9 => format!("«{}»: компромисс с рабочими снижает напряжение в {}.", title, cname),
            10 => format!("«{}»: школы и университеты {} готовят новое поколение граждан.", title, cname),
            11 => format!("«{}»: {} открывает рынки и привлекает международный капитал.", title, cname),
            12 => format!("«{}»: разделение властей защищает {} от диктатуры.", title, cname),
            13 => format!("«{}»: демократическая коалиция становится опорой {} в мире.", title, cname),
            _ => format!("«{}»: {} завершает переход к зрелой конституционной республике.", title, cname),
        },
        2 => match row {
            0 => format!("«{}»: среди рабочих {} зарождается революционное подполье.", title, cname),
            1 => format!("«{}»: массовые стачки парализуют прежнюю систему управления {}.", title, cname),
            2 => format!("«{}»: радикальные меры и стачки дают толчок революции в {}, но бьют по стабильности (-4%).", title, cname),
            3 => format!("«{}»: советы рабочих {} перехватывают инициативу у старой власти.", title, cname),
            4 => format!("«{}»: отряды красной гвардии {} готовы к решающему выступлению.", title, cname),
            5 => format!("«{}»: экспроприация ускоряет передел в {}, вызывая сопротивление (-4% стаб.).", title, cname),
            6 => format!("«{}»: земля и ключевые предприятия {} переходят в руки советов.", title, cname),
            7 => format!("«{}»: новый аппарат {} ломает прежнюю сословную иерархию.", title, cname),
            8 => format!("«{}»: жёсткая централизация усиливает партию {}, но временно снижает стабильность (-4%).", title, cname),
            9 => format!("«{}»: рабочие батальоны {} вливаются в народную армию.", title, cname),
            10 => format!("«{}»: массовые школы {} готовят кадры для нового общества.", title, cname),
            11 => format!("«{}»: плановое хозяйство {} концентрирует силы на тяжёлой индустрии.", title, cname),
            12 => format!("«{}»: {} протягивает руку солидарности рабочим других стран.", title, cname),
            13 => format!("«{}»: новая власть окончательно закрепляется по всей {}.", title, cname),
            _ => format!("«{}»: социалистический строй {} становится фактом мировой истории.", title, cname),
        },
        3 => match row {
            0 => format!("«{}»: в {} растёт запрос на жёсткую руку и величие нации.", title, cname),
            1 => format!("«{}»: национальные союзы {} требуют пересмотра старых границ.", title, cname),
            2 => format!("«{}»: радикальная мобилизация сплачивает фронт {}, но раскалывает общество (-4% стаб.).", title, cname),
            3 => format!("«{}»: военная элита {} всё громче диктует условия правительству.", title, cname),
            4 => format!("«{}»: {} подчиняет промышленность задачам грядущей большой войны.", title, cname),
            5 => format!("«{}»: подавление инакомыслия укрепляет режим {}, ценой напряжённости (-4% стаб.).", title, cname),
            6 => format!("«{}»: пропаганда воспитывает в {} готовность к жертвам ради цели.", title, cname),
            7 => format!("«{}»: {} берёт под жёсткий контроль стратегические рубежи.", title, cname),
            8 => format!("«{}»: тотальная мобилизация усиливает волю {}, но снижает стабильность (-4%).", title, cname),
            9 => format!("«{}»: дисциплина и армейский дух становятся основой жизни {}.", title, cname),
            10 => format!("«{}»: {} готовит решительный натиск на соперников в регионе.", title, cname),
            11 => format!("«{}»: корпоративный союз объединяет генералитет и капитал {}.", title, cname),
            12 => format!("«{}»: диктатура штаба сосредоточивает всю власть {} в одном кулаке.", title, cname),
            13 => format!("«{}»: страна {} полностью готова отстаивать свои притязания силой.", title, cname),
            _ => format!("«{}»: {} вступает в эпоху бескомпромиссного национального подъёма.", title, cname),
        },
        4 => match row {
            0 | 1 | 2 => format!("«{}»: освоение угля, руды и нефти даёт сырьевую базу промышленности {}.", title, cname),
            3 | 9 => format!("«{}»: структурная реформа снимает индустриальный дебафф экономики {}.", title, cname),
            4 | 11 => format!("«{}»: новые научные центры открывают {} дополнительную ячейку исследований.", title, cname),
            _ => format!("«{}»: модернизация заводов и путей ускоряет рост экономики {}.", title, cname),
        },
        5 => match row {
            0 | 1 | 2 => format!("«{}»: обновление винтовок и артиллерии повышает боеспособность {}.", title, cname),
            3 | 7 | 13 => format!("«{}»: реформа штаба снимает децентрализацию и усиливает дух армии {}.", title, cname),
            _ => format!("«{}»: новые уставы и опыт превращают войска {} в ударную силу.", title, cname),
        },
        6 => format!("«{}»: развитие верфей, броненосцев и конвоев укрепляет морскую мощь {}.", title, cname),
        _ => format!("«{}»: создание самолётов и дирижаблей открывает {} контроль над небом.", title, cname),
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

/// Выбирает уникальный номер эмблемы (0..18) по ветке, шагу и названию фокуса — соседние иконки не повторяются!
fn pick_medallion_kind(col: u8, row: u8, title: &str) -> u8 {
    let tl = title.to_lowercase();
    if tl.contains("нефт") { return 9; }                               // Вышка нефти
    if tl.contains("академ") || tl.contains("институт") || tl.contains("универ") || tl.contains("политех") || tl.contains("mit") || tl.contains("лабор") { return 10; } // Колба науки
    if tl.contains("ж/д") || tl.contains("дорог") || tl.contains("транссиб") || tl.contains("канал") || tl.contains("транзит") { return 11; } // Паровоз/рельсы
    if tl.contains("танк") || tl.contains("броне") || tl.contains("a7v") || tl.contains("mark") || tl.contains("lancia") { return 12; } // Танк
    if tl.contains("форт") || tl.contains("крепост") || tl.contains("оборон") || tl.contains("перемышль") || tl.contains("верден") || tl.contains("стен") { return 13; } // Крепость
    if tl.contains("артилл") || tl.contains("пушк") || tl.contains("гаубиц") || tl.contains("мортир") || tl.contains("оруд") || tl.contains("берта") { return 6; } // Пушка
    if tl.contains("подлод") || tl.contains("sm u") || tl.contains("барс") { return 15; } // Подлодка
    if tl.contains("цеппелин") || tl.contains("дирижабл") { return 17; } // Дирижабль
    if tl.contains("линкор") || tl.contains("дредноут") || tl.contains("флот") || tl.contains("эскадр") || tl.contains("конвой") { return 14; } // Броненосец
    if tl.contains("союз") || tl.contains("пакт") || tl.contains("договор") || tl.contains("антан") || tl.contains("конвенц") { return 18; } // Рукопожатие/союз
    if tl.contains("суд") || tl.contains("закон") || tl.contains("харти") || tl.contains("конституц") || tl.contains("правов") || tl.contains("пресс") || tl.contains("печа") { return 8; } // Весы/свиток
    if tl.contains("парламент") || tl.contains("дум") || tl.contains("рейхстаг") || tl.contains("собрани") || tl.contains("выбор") { return 1; } // Парламент
    if tl.contains("штурм") || tl.contains("восста") || tl.contains("бунт") || tl.contains("стачк") || tl.contains("забаст") || tl.contains("экспропр") { return 2; } // Пламя революции
    if tl.contains("совет") || tl.contains("коммун") || tl.contains("красн") || tl.contains("рабоч") || tl.contains("пролет") { return 7; } // Красная звезда/молот
    if tl.contains("завод") || tl.contains("арсенал") || tl.contains("шахт") || tl.contains("угол") || tl.contains("стал") || tl.contains("руд") || tl.contains("индустр") { return 4; } // Завод

    match col {
        0 => [0, 18, 8, 13, 0, 3][row as usize % 6],      // Монархия: корона / союз / закон / крепость / щит
        1 => [1, 8, 18, 10, 4, 1][row as usize % 6],      // Демократия: парламент / закон / союз / наука / завод
        2 => [7, 2, 7, 4, 2, 18][row as usize % 6],       // Коммунизм: звезда / пламя / завод / союз
        3 => [3, 5, 13, 3, 6, 3][row as usize % 6],       // Национализм: орёл-щит / винтовки / крепость / пушка
        4 => [4, 9, 11, 10, 4, 9][row as usize % 6],      // Экономика
        5 => [5, 6, 13, 12, 5, 6][row as usize % 6],      // Армия
        6 => [14, 15, 14, 13, 14, 15][row as usize % 6],  // Флот
        _ => [16, 17, 16, 10, 16, 17][row as usize % 6],  // Авиация
    }
}

/// Медальон фокуса в стиле Hearts of Iron 4 (золотой лавровый венок + уникальный щит/эмблема).
fn draw_focus_medallion(col: u8, row: u8, title: &str, cx: f32, cy: f32, sz: f32, dimmed: bool, done: bool, running: bool) {
    let kind = pick_medallion_kind(col, row, title);
    let r = sz * 0.44;
    let a = if dimmed { 125 } else { 255 };

    // Внешнее свечение для активного / выполненного фокуса
    if running {
        draw_circle(cx, cy, r * 1.24, Color::from_rgba(248, 206, 86, 80));
    } else if done {
        draw_circle(cx, cy, r * 1.18, Color::from_rgba(112, 224, 126, 65));
    }

    // Золотой лавровый венок слева и справа (культовый силуэт HoI4!)
    let laurel = if dimmed {
        Color::from_rgba(102, 86, 52, 165)
    } else if done {
        Color::from_rgba(186, 208, 102, 255)
    } else {
        Color::from_rgba(218, 178, 86, 255)
    };
    for side in [-1.0f32, 1.0f32] {
        for li in 0..4 {
            let ang = (-0.85 + li as f32 * 0.56) * side;
            let lx = cx + side * (r * 1.02 - (li as f32 - 1.5).abs() * r * 0.08);
            let ly = cy + r * 0.56 - li as f32 * r * 0.36;
            draw_circle(lx, ly, r * 0.16, laurel);
            let _ = ang;
        }
    }

    // Основной щит/медальон с цветным фоном ветки
    let bg = match col {
        0 => Color::from_rgba(54, 42, 22, a),
        1 => Color::from_rgba(24, 44, 68, a),
        2 => Color::from_rgba(68, 24, 24, a),
        3 => Color::from_rgba(62, 38, 18, a),
        4 => Color::from_rgba(52, 46, 24, a),
        5 => Color::from_rgba(30, 48, 30, a),
        6 => Color::from_rgba(20, 48, 62, a),
        _ => Color::from_rgba(26, 42, 66, a),
    };
    let rim = if running {
        GOLD
    } else if done {
        Color::from_rgba(128, 232, 138, 255)
    } else if dimmed {
        Color::from_rgba(102, 92, 74, 210)
    } else {
        Color::from_rgba(222, 192, 118, 255)
    };
    draw_circle(cx, cy, r * 0.94, bg);
    draw_circle_lines(cx, cy, r * 0.94, (sz * 0.055).max(1.2), rim);

    let wht = Color::from_rgba(244, 242, 234, a);
    let gld = Color::from_rgba(238, 198, 92, a);
    let red = Color::from_rgba(228, 56, 48, a);
    let blu = Color::from_rgba(116, 190, 248, a);
    let grn = Color::from_rgba(148, 226, 138, a);
    let cyn = Color::from_rgba(102, 226, 244, a);

    match kind {
        0 => {
            // Императорская корона
            draw_triangle(vec2(cx - r * 0.56, cy + r * 0.28), vec2(cx - r * 0.48, cy - r * 0.26), vec2(cx - r * 0.14, cy + r * 0.06), gld);
            draw_triangle(vec2(cx - r * 0.22, cy + r * 0.28), vec2(cx, cy - r * 0.46), vec2(cx + r * 0.22, cy + r * 0.28), gld);
            draw_triangle(vec2(cx + r * 0.56, cy + r * 0.28), vec2(cx + r * 0.48, cy - r * 0.26), vec2(cx + r * 0.14, cy + r * 0.06), gld);
            draw_rectangle(cx - r * 0.56, cy + r * 0.16, r * 1.12, r * 0.22, gld);
            draw_circle(cx, cy - r * 0.50, r * 0.11, red);
        }
        1 => {
            // Парламентский купол и колонны
            draw_circle(cx, cy - r * 0.14, r * 0.38, blu);
            draw_rectangle(cx - r * 0.52, cy - r * 0.10, r * 1.04, r * 0.20, blu);
            for ci in [-0.36f32, -0.12, 0.12, 0.36] {
                draw_rectangle(cx + ci * r - r * 0.05, cy + r * 0.08, r * 0.10, r * 0.38, wht);
            }
            draw_rectangle(cx - r * 0.58, cy + r * 0.42, r * 1.16, r * 0.12, blu);
        }
        2 => {
            // Пламя революции + красные флаги
            draw_rectangle(cx - r * 0.48, cy + r * 0.06, r * 0.96, r * 0.46, Color::from_rgba(88, 72, 66, a));
            draw_triangle(vec2(cx - r * 0.36, cy + r * 0.08), vec2(cx - r * 0.10, cy - r * 0.52), vec2(cx + r * 0.18, cy + r * 0.08), Color::from_rgba(246, 122, 38, a));
            draw_triangle(vec2(cx - r * 0.06, cy + r * 0.08), vec2(cx + r * 0.18, cy - r * 0.40), vec2(cx + r * 0.40, cy + r * 0.08), gld);
            draw_line(cx - r * 0.44, cy + r * 0.52, cx - r * 0.44, cy - r * 0.36, (sz * 0.045).max(1.0), wht);
            draw_triangle(vec2(cx - r * 0.44, cy - r * 0.36), vec2(cx + r * 0.02, cy - r * 0.20), vec2(cx - r * 0.44, cy - r * 0.02), red);
        }
        3 => {
            // Железный орёл и щит (национализм)
            let orn = Color::from_rgba(242, 154, 62, a);
            draw_triangle(vec2(cx - r * 0.64, cy - r * 0.22), vec2(cx, cy - r * 0.04), vec2(cx - r * 0.16, cy + r * 0.22), orn);
            draw_triangle(vec2(cx + r * 0.64, cy - r * 0.22), vec2(cx, cy - r * 0.04), vec2(cx + r * 0.16, cy + r * 0.22), orn);
            draw_triangle(vec2(cx - r * 0.30, cy - r * 0.36), vec2(cx + r * 0.30, cy - r * 0.36), vec2(cx, cy + r * 0.52), gld);
        }
        4 => {
            // Завод с трубами и дымом
            draw_rectangle(cx - r * 0.52, cy + r * 0.04, r * 1.04, r * 0.46, gld);
            draw_rectangle(cx - r * 0.38, cy - r * 0.40, r * 0.20, r * 0.46, wht);
            draw_rectangle(cx + r * 0.10, cy - r * 0.30, r * 0.20, r * 0.36, wht);
            draw_circle(cx - r * 0.22, cy - r * 0.50, r * 0.12, wht);
        }
        5 => {
            // Скрещённые винтовки
            draw_line(cx - r * 0.48, cy + r * 0.44, cx + r * 0.48, cy - r * 0.44, (sz * 0.08).max(1.5), grn);
            draw_line(cx + r * 0.48, cy + r * 0.44, cx - r * 0.48, cy - r * 0.44, (sz * 0.08).max(1.5), grn);
            draw_circle(cx, cy, r * 0.14, gld);
        }
        6 => {
            // Полевая пушка
            draw_line(cx - r * 0.46, cy + r * 0.24, cx + r * 0.06, cy + r * 0.06, (sz * 0.07).max(1.3), gld);
            draw_line(cx - r * 0.06, cy, cx + r * 0.48, cy - r * 0.26, (sz * 0.10).max(1.8), grn);
            draw_circle_lines(cx + r * 0.04, cy + r * 0.20, r * 0.20, (sz * 0.05).max(1.1), gld);
        }
        7 => {
            // Красная звезда (советы/коммунизм)
            draw_triangle(vec2(cx, cy - r * 0.54), vec2(cx - r * 0.18, cy + r * 0.08), vec2(cx + r * 0.18, cy + r * 0.08), red);
            draw_triangle(vec2(cx - r * 0.52, cy - r * 0.10), vec2(cx + r * 0.52, cy - r * 0.10), vec2(cx, cy + r * 0.28), red);
            draw_triangle(vec2(cx - r * 0.36, cy + r * 0.48), vec2(cx, cy + r * 0.04), vec2(cx + r * 0.36, cy + r * 0.48), red);
            draw_circle(cx, cy + r * 0.04, r * 0.14, gld);
        }
        8 => {
            // Весы / свиток закона
            draw_rectangle(cx - r * 0.40, cy - r * 0.46, r * 0.80, r * 0.92, Color::from_rgba(232, 222, 192, a));
            draw_line(cx - r * 0.24, cy - r * 0.20, cx + r * 0.24, cy - r * 0.20, (sz * 0.04).max(0.9), Color::from_rgba(62, 54, 42, a));
            draw_line(cx - r * 0.24, cy + r * 0.02, cx + r * 0.24, cy + r * 0.02, (sz * 0.04).max(0.9), Color::from_rgba(62, 54, 42, a));
            draw_line(cx - r * 0.24, cy + r * 0.24, cx + r * 0.10, cy + r * 0.24, (sz * 0.04).max(0.9), Color::from_rgba(62, 54, 42, a));
        }
        9 => {
            // Нефтяная вышка
            draw_line(cx - r * 0.34, cy + r * 0.46, cx, cy - r * 0.48, (sz * 0.06).max(1.2), gld);
            draw_line(cx + r * 0.34, cy + r * 0.46, cx, cy - r * 0.48, (sz * 0.06).max(1.2), gld);
            draw_line(cx - r * 0.22, cy + r * 0.10, cx + r * 0.22, cy + r * 0.10, (sz * 0.05).max(1.0), gld);
            draw_circle(cx, cy - r * 0.50, r * 0.14, Color::from_rgba(32, 32, 36, a));
        }
        10 => {
            // Колба науки
            draw_rectangle(cx - r * 0.14, cy - r * 0.48, r * 0.28, r * 0.32, wht);
            draw_triangle(vec2(cx - r * 0.48, cy + r * 0.46), vec2(cx + r * 0.48, cy + r * 0.46), vec2(cx, cy - r * 0.18), Color::from_rgba(116, 238, 192, a));
        }
        11 => {
            // Паровоз / ж/д
            draw_rectangle(cx - r * 0.46, cy - r * 0.08, r * 0.92, r * 0.38, wht);
            draw_rectangle(cx - r * 0.42, cy - r * 0.36, r * 0.34, r * 0.30, gld);
            draw_rectangle(cx + r * 0.16, cy - r * 0.42, r * 0.18, r * 0.36, gld);
            draw_circle(cx - r * 0.28, cy + r * 0.34, r * 0.14, gld);
            draw_circle(cx + r * 0.24, cy + r * 0.34, r * 0.14, gld);
        }
        12 => {
            // Танк / бронемашина
            draw_rectangle(cx - r * 0.50, cy + r * 0.06, r * 1.00, r * 0.32, grn);
            draw_rectangle(cx - r * 0.26, cy - r * 0.22, r * 0.52, r * 0.30, grn);
            draw_line(cx + r * 0.22, cy - r * 0.08, cx + r * 0.58, cy - r * 0.08, (sz * 0.07).max(1.4), wht);
        }
        13 => {
            // Крепость / форт
            draw_rectangle(cx - r * 0.46, cy - r * 0.06, r * 0.92, r * 0.52, wht);
            for mi in [-0.46f32, -0.10, 0.26] {
                draw_rectangle(cx + mi * r, cy - r * 0.34, r * 0.20, r * 0.30, wht);
            }
        }
        14 => {
            // Броненосец / дредноут
            draw_triangle(vec2(cx - r * 0.62, cy + r * 0.10), vec2(cx + r * 0.62, cy + r * 0.10), vec2(cx + r * 0.42, cy + r * 0.36), cyn);
            draw_rectangle(cx - r * 0.42, cy + r * 0.10, r * 0.84, r * 0.26, cyn);
            draw_rectangle(cx - r * 0.20, cy - r * 0.24, r * 0.40, r * 0.34, wht);
            draw_rectangle(cx - r * 0.07, cy - r * 0.48, r * 0.14, r * 0.24, cyn);
        }
        15 => {
            // Подлодка
            draw_circle(cx - r * 0.32, cy + r * 0.14, r * 0.20, cyn);
            draw_circle(cx + r * 0.32, cy + r * 0.14, r * 0.20, cyn);
            draw_rectangle(cx - r * 0.32, cy - r * 0.06, r * 0.64, r * 0.40, cyn);
            draw_rectangle(cx - r * 0.10, cy - r * 0.36, r * 0.20, r * 0.32, wht);
        }
        16 => {
            // Биплан / самолёт
            draw_rectangle(cx - r * 0.58, cy - r * 0.12, r * 1.16, r * 0.16, blu);
            draw_rectangle(cx - r * 0.28, cy + r * 0.26, r * 0.56, r * 0.10, blu);
            draw_triangle(vec2(cx - r * 0.10, cy + r * 0.32), vec2(cx + r * 0.10, cy + r * 0.32), vec2(cx, cy - r * 0.46), wht);
        }
        17 => {
            // Дирижабль
            draw_circle(cx - r * 0.26, cy - r * 0.04, r * 0.26, wht);
            draw_circle(cx + r * 0.26, cy - r * 0.04, r * 0.26, wht);
            draw_rectangle(cx - r * 0.26, cy - r * 0.30, r * 0.52, r * 0.52, wht);
            draw_rectangle(cx - r * 0.14, cy + r * 0.26, r * 0.28, r * 0.14, gld);
        }
        _ => {
            // Союз / дипломатия (два золотых кольца)
            draw_circle_lines(cx - r * 0.18, cy, r * 0.28, (sz * 0.06).max(1.2), gld);
            draw_circle_lines(cx + r * 0.18, cy, r * 0.28, (sz * 0.06).max(1.2), wht);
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

/// Древо национальных фокусов в точном визуальном стиле Hearts of Iron 4:
/// круглые/щитовые лавровые медальоны над компактными бронзовыми плашками,
/// разные иконки у каждого фокуса, взаимоисключаемость ◄!► и карточка лора при клике!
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

    draw_rectangle(dx + 3.0 * s, dy + 4.0 * s, dw, dh, Color::from_rgba(0, 0, 0, 155));
    draw_rectangle(dx, dy, dw, dh, Color::from_rgba(14, 15, 13, 252));
    draw_rectangle_lines(dx, dy, dw, dh, 1.8 * s, Color::from_rgba(168, 140, 78, 245));

    // Заголовок
    draw_rectangle(dx + 2.0 * s, dy + 2.0 * s, dw - 4.0 * s, 26.0 * s, Color::from_rgba(26, 26, 22, 252));
    draw_line(dx, dy + 28.0 * s, dx + dw, dy + 28.0 * s, 1.2 * s, Color::from_rgba(148, 122, 70, 235));
    let total_done = country.focus_done.count_ones();
    f_txt(
        &format!("НАЦ. ФОКУСЫ · {} ({}/{}) · клик по медальону раскрывает лор", country.name, total_done, FOCUS_COUNT),
        dx + 12.0 * s,
        dy + 19.5 * s,
        11.2 * s,
        GOLD,
        font,
    );

    let cx_btn = dx + dw - 30.0 * s;
    draw_rectangle(cx_btn, dy + 4.0 * s, 24.0 * s, 20.0 * s, Color::from_rgba(48, 34, 34, 245));
    draw_rectangle_lines(cx_btn, dy + 4.0 * s, 24.0 * s, 20.0 * s, 1.0 * s, Color::from_rgba(178, 108, 92, 230));
    f_txt_c("X", cx_btn + 12.0 * s, dy + 18.0 * s, 11.5 * s, WHITE, font);
    if f_hit(tap, cx_btn, dy + 4.0 * s, 24.0 * s, 20.0 * s) {
        return FocusUiAction::Close;
    }

    // Геометрия 2D-холста HoI4 (больше воздуха между узлами!)
    let view_x = dx + 4.0 * s;
    let view_y = dy + 30.0 * s;
    let view_w = dw - 8.0 * s;
    let insp_h = 0.0;
    let view_h = dh - 34.0 * s - insp_h;
    let modal_w = 372.0 * s;
    let modal_h = 316.0 * s;
    let modal_x = (sw - modal_w) * 0.5;
    let modal_y = dy + (dh - modal_h) * 0.5;
    let tap_in_modal = selected_focus.is_some()
        && tap.map(|p| p.x >= modal_x && p.x <= modal_x + modal_w && p.y >= modal_y && p.y <= modal_y + modal_h).unwrap_or(false);
    let node_tap = if tap_in_modal { None } else { tap };

    let node_w = 128.0 * s;
    let med_sz = 44.0 * s;
    let pill_h = 24.0 * s;
    let col_step = 152.0 * s;
    let row_step = 94.0 * s;
    let pad_x = 18.0 * s;
    let pad_y = 38.0 * s;

    let content_w = pad_x * 2.0 + FOCUS_COLS as f32 * col_step;
    let content_h = pad_y + 15.0 * row_step + 40.0 * s;
    let max_sx = (content_w - view_w).max(0.0);
    let max_sy = (content_h - view_h).max(0.0);

    let mp = Vec2::from(mouse_position());
    let in_view = mp.x >= view_x && mp.x <= view_x + view_w && mp.y >= view_y && mp.y <= view_y + view_h;
    if in_view {
        let wheel = mouse_wheel();
        if wheel.1.abs() > 0.01 {
            scroll.y = (scroll.y - wheel.1 * 38.0 * s).clamp(0.0, max_sy);
        }
        if wheel.0.abs() > 0.01 {
            scroll.x = (scroll.x - wheel.0 * 38.0 * s).clamp(0.0, max_sx);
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

    // 1. Заголовки 8 веток
    let hdr_h = 22.0 * s;
    for c in 0..FOCUS_COLS as u8 {
        let hx = view_x + pad_x + c as f32 * col_step - scroll.x;
        let col_c = focus_col_color(c);
        draw_rectangle(hx, view_y + 3.0 * s, node_w, hdr_h, Color::from_rgba(24, 24, 20, 248));
        draw_rectangle(hx, view_y + 3.0 * s, node_w, 2.2 * s, col_c);
        draw_rectangle_lines(hx, view_y + 3.0 * s, node_w, hdr_h, 1.0 * s, Color::from_rgba(88, 82, 64, 220));
        let b_tot = list.iter().filter(|f| f.col == c).count();
        let b_done = list.iter().filter(|f| f.col == c && (country.focus_done & (1u128 << f.idx)) != 0).count();
        f_txt_c(&format!("{} {}/{}", focus_col_name(c), b_done, b_tot), hx + node_w * 0.5, view_y + 18.0 * s, 9.2 * s, col_c, font);
    }

    // 2. Линии связей (строгие стальные/зелёные линии как в HoI4!)
    for f in list.iter() {
        let Some(p) = f.prereq else { continue; };
        let pf = &list[p];
        let x1 = view_x + pad_x + pf.col as f32 * col_step + node_w * 0.5 - scroll.x;
        let y1 = view_y + pad_y + pf.row as f32 * row_step + med_sz + pill_h - 4.0 * s - scroll.y;
        let x2 = view_x + pad_x + f.col as f32 * col_step + node_w * 0.5 - scroll.x;
        let y2 = view_y + pad_y + f.row as f32 * row_step + 4.0 * s - scroll.y;
        let p_done = (country.focus_done & (1u128 << p)) != 0;
        let lcol = if p_done { Color::from_rgba(116, 222, 132, 230) } else { Color::from_rgba(112, 128, 146, 175) };
        let mid_y = (y1 + y2) * 0.5;
        draw_line(x1, y1, x1, mid_y, 2.0 * s, lcol);
        draw_line(x1, mid_y, x2, mid_y, 2.0 * s, lcol);
        draw_line(x2, mid_y, x2, y2, 2.0 * s, lcol);
    }

    // Индикаторы взаимоисключаемости ◄!► между головами идеологических путей
    for c in 0..3u8 {
        let ax = view_x + pad_x + c as f32 * col_step + node_w - scroll.x;
        let bx = view_x + pad_x + (c + 1) as f32 * col_step - scroll.x;
        let my = view_y + pad_y + med_sz * 0.55 - scroll.y;
        let mx = (ax + bx) * 0.5;
        draw_line(ax, my, bx, my, 1.4 * s, Color::from_rgba(156, 84, 72, 200));
        draw_circle(mx, my, 6.5 * s, Color::from_rgba(32, 20, 20, 245));
        draw_circle_lines(mx, my, 6.5 * s, 1.0 * s, Color::from_rgba(228, 92, 78, 235));
        f_txt_c("!", mx, my + 3.4 * s, 8.2 * s, Color::from_rgba(255, 198, 92, 255), font);
    }

    // 3. Культовые узлы HoI4: крупный лавровый медальон НАД компактной плашкой названия (БЕЗ перегруза текста!)
    for f in list.iter() {
        let x = view_x + pad_x + f.col as f32 * col_step - scroll.x;
        let y = view_y + pad_y + f.row as f32 * row_step - scroll.y;
        let total_h = med_sz + pill_h;
        if x + node_w < view_x || x > view_x + view_w || y + total_h < view_y + hdr_h || y > view_y + view_h {
            continue;
        }
        let done = (country.focus_done & (1u128 << f.idx)) != 0;
        let running = country.active_focus == Some(f.idx as u8);
        let pre_ok = f.prereq.map(|p| (country.focus_done & (1u128 << p)) != 0).unwrap_or(true);
        let excl_locked = focus_locked_by_excl(list, country.focus_done, country.active_focus, f);
        let can_start = !done && !running && !excl_locked && country.active_focus.is_none() && pre_ok;
        let is_sel = *selected_focus == Some(f.idx);

        // Лавровый медальон по центру над плашкой
        let mcx = x + node_w * 0.5;
        let mcy = y + med_sz * 0.50;
        draw_focus_medallion(f.col, f.row, f.title, mcx, mcy, med_sz, excl_locked, done, running);

        // Компактная бронзовая плашка названия под медальоном (как в HoI4!)
        let py = y + med_sz - 6.0 * s;
        let (pbg, pbrd, tcol) = if done {
            (Color::from_rgba(34, 58, 36, 250), Color::from_rgba(116, 224, 130, 245), WHITE)
        } else if running {
            (Color::from_rgba(30, 48, 62, 252), GOLD, GOLD)
        } else if excl_locked {
            (Color::from_rgba(34, 22, 22, 238), Color::from_rgba(130, 68, 68, 210), Color::from_rgba(164, 128, 128, 210))
        } else if can_start {
            (Color::from_rgba(40, 36, 28, 250), Color::from_rgba(218, 186, 108, 240), WHITE)
        } else {
            (Color::from_rgba(26, 24, 22, 242), Color::from_rgba(84, 78, 68, 215), LIGHTGRAY)
        };
        draw_rectangle(x, py, node_w, pill_h, pbg);
        draw_rectangle_lines(x, py, node_w, pill_h, if running || is_sel { 2.0 * s } else { 1.1 * s }, if is_sel { WHITE } else { pbrd });
        f_txt_c(f.title, mcx, py + 15.5 * s, 8.2 * s, tcol, font);

        if running {
            let pct = (country.focus_progress / f.days as f32).clamp(0.0, 1.0);
            draw_rectangle(x + 2.0 * s, py + pill_h - 3.5 * s, (node_w - 4.0 * s) * pct, 3.0 * s, GOLD);
        }

        if y >= view_y + hdr_h * 0.4 && f_hit(node_tap, x, y, node_w, total_h) {
            *selected_focus = Some(f.idx);
        }
    }

    {
        let mut gl = unsafe { get_internal_gl() };
        gl.flush();
        gl.quad_gl.scissor(None);
    }

    // Полосы прокрутки
    if max_sx > 1.0 {
        let sb_y = view_y + view_h - 4.0 * s;
        draw_rectangle(view_x, sb_y, view_w, 3.5 * s, Color::from_rgba(28, 28, 24, 220));
        let tw = (view_w * (view_w / content_w)).clamp(28.0 * s, view_w);
        let tx = view_x + (scroll.x / max_sx) * (view_w - tw);
        draw_rectangle(tx, sb_y, tw, 3.5 * s, GOLD);
    }
    if max_sy > 1.0 {
        let sb_x = view_x + view_w - 4.0 * s;
        draw_rectangle(sb_x, view_y, 3.5 * s, view_h, Color::from_rgba(28, 28, 24, 220));
        let th = (view_h * (view_h / content_h)).clamp(24.0 * s, view_h);
        let ty = view_y + (scroll.y / max_sy) * (view_h - th);
        draw_rectangle(sb_x, ty, 3.5 * s, th, GOLD);
    }

    // ===== ЦЕНТРАЛЬНОЕ МОДАЛЬНОЕ ОКНО ФОКУСА (ТОЧНО КАК В HoI4!) =====
    if let Some(sel_idx) = *selected_focus {
        let sf = &list[sel_idx.min(FOCUS_COUNT - 1)];
        let s_done = (country.focus_done & (1u128 << sf.idx)) != 0;
        let s_run = country.active_focus == Some(sf.idx as u8);
        let s_excl = focus_locked_by_excl(list, country.focus_done, country.active_focus, sf);
        let s_pre = sf.prereq.map(|p| (country.focus_done & (1u128 << p)) != 0).unwrap_or(true);
        let s_can = !s_done && !s_run && !s_excl && country.active_focus.is_none() && s_pre;
        let s_col = focus_col_color(sf.col);

        // Тёмная подложка и корпус окна HoI4
        draw_rectangle(modal_x + 5.0 * s, modal_y + 6.0 * s, modal_w, modal_h, Color::from_rgba(0, 0, 0, 175));
        draw_rectangle(modal_x, modal_y, modal_w, modal_h, Color::from_rgba(16, 17, 15, 253));
        draw_rectangle(modal_x, modal_y, modal_w, 28.0 * s, Color::from_rgba(26, 26, 22, 253));
        draw_rectangle_lines(modal_x, modal_y, modal_w, modal_h, 1.8 * s, Color::from_rgba(138, 120, 74, 240));
        draw_line(modal_x, modal_y + 28.0 * s, modal_x + modal_w, modal_y + 28.0 * s, 1.2 * s, Color::from_rgba(128, 108, 66, 235));

        f_txt_c(&sf.title.to_uppercase(), modal_x + modal_w * 0.5 - 10.0 * s, modal_y + 19.0 * s, 12.2 * s, WHITE, font);
        let mx_close = modal_x + modal_w - 28.0 * s;
        draw_rectangle(mx_close, modal_y + 4.0 * s, 22.0 * s, 20.0 * s, Color::from_rgba(48, 30, 30, 248));
        draw_rectangle_lines(mx_close, modal_y + 4.0 * s, 22.0 * s, 20.0 * s, 1.0 * s, Color::from_rgba(182, 92, 86, 235));
        f_txt_c("X", mx_close + 11.0 * s, modal_y + 18.0 * s, 10.6 * s, WHITE, font);
        if f_hit(tap, mx_close, modal_y + 4.0 * s, 22.0 * s, 20.0 * s) {
            *selected_focus = None;
            return act;
        }

        // Верхняя сдвоенная строка: статус (Выполнено / Прогресс) + кнопка Старт (как на скриншоте Эфиопии!)
        let bar_y = modal_y + 34.0 * s;
        let half_w = (modal_w - 28.0 * s) * 0.5;
        let st_bg = if s_done {
            Color::from_rgba(48, 118, 48, 248)
        } else if s_run {
            Color::from_rgba(38, 68, 86, 248)
        } else {
            Color::from_rgba(34, 34, 30, 248)
        };
        draw_rectangle(modal_x + 12.0 * s, bar_y, half_w, 24.0 * s, st_bg);
        draw_rectangle_lines(modal_x + 12.0 * s, bar_y, half_w, 24.0 * s, 1.0 * s, Color::from_rgba(116, 112, 88, 235));
        let st_lbl = if s_done {
            "Выполнено ✓".to_string()
        } else if s_run {
            let left = (sf.days as f32 - country.focus_progress).max(0.0).ceil() as u32;
            format!("Идёт: {} дн.", left)
        } else if s_excl {
            "Путь закрыт".to_string()
        } else if !s_pre {
            "Нет условия".to_string()
        } else {
            "Доступен".to_string()
        };
        f_txt_c(&st_lbl, modal_x + 12.0 * s + half_w * 0.5, bar_y + 16.0 * s, 10.0 * s, WHITE, font);

        let sb_x = modal_x + 16.0 * s + half_w;
        let sb_bg = if s_can { Color::from_rgba(52, 98, 52, 252) } else { Color::from_rgba(36, 36, 32, 238) };
        let sb_brd = if s_can { GOLD } else { Color::from_rgba(92, 88, 72, 220) };
        draw_rectangle(sb_x, bar_y, half_w, 24.0 * s, sb_bg);
        draw_rectangle_lines(sb_x, bar_y, half_w, 24.0 * s, if s_can { 1.5 * s } else { 1.0 * s }, sb_brd);
        f_txt_c(&format!("Начать ({} дн.)", sf.days), sb_x + half_w * 0.5, bar_y + 16.0 * s, 10.0 * s, if s_can { WHITE } else { GRAY }, font);
        if s_can && f_hit(tap, sb_x, bar_y, half_w, 24.0 * s) {
            act = FocusUiAction::Start(sf.idx);
        }

        // Крупный медальон + карточка ветки и условий
        let row_y = modal_y + 66.0 * s;
        draw_focus_medallion(sf.col, sf.row, sf.title, modal_x + 48.0 * s, row_y + 34.0 * s, 62.0 * s, s_excl, s_done, s_run);
        draw_rectangle(modal_x + 92.0 * s, row_y + 4.0 * s, modal_w - 104.0 * s, 58.0 * s, Color::from_rgba(24, 26, 22, 248));
        draw_rectangle_lines(modal_x + 92.0 * s, row_y + 4.0 * s, modal_w - 104.0 * s, 58.0 * s, 1.0 * s, Color::from_rgba(96, 88, 66, 225));
        f_txt(&format!("Ветка: {}", focus_col_name(sf.col)), modal_x + 102.0 * s, row_y + 22.0 * s, 10.2 * s, s_col, font);
        f_txt(&format!("Длительность: {} дней", sf.days), modal_x + 102.0 * s, row_y + 38.0 * s, 9.6 * s, LIGHTGRAY, font);
        let pre_txt = if s_excl {
            "Взаимоисключение: выбран другой путь".to_string()
        } else if let Some(p) = sf.prereq {
            format!("Требуется: {}", list[p].title)
        } else {
            "Требуется: нет (начальный фокус)".to_string()
        };
        f_txt(&pre_txt, modal_x + 102.0 * s, row_y + 54.0 * s, 9.0 * s, if s_excl { Color::from_rgba(238, 108, 102, 255) } else { GOLD }, font);

        // Многострочный лор (автоперенос слов — ровно как на скриншоте Эфиопии!)
        let lore_y = row_y + 72.0 * s;
        let lore_full = focus_lore_text(sf.col, sf.row, sf.title, country.name);
        let mut lines_out: Vec<String> = Vec::new();
        let mut cur = String::new();
        for word in lore_full.split_whitespace() {
            let cand = if cur.is_empty() { word.to_string() } else { format!("{} {}", cur, word) };
            if cand.chars().count() > 48 && !cur.is_empty() {
                lines_out.push(cur);
                cur = word.to_string();
            } else {
                cur = cand;
            }
        }
        if !cur.is_empty() {
            lines_out.push(cur);
        }
        for (li, lstr) in lines_out.iter().take(4).enumerate() {
            f_txt_c(lstr, modal_x + modal_w * 0.5, lore_y + 12.0 * s + li as f32 * 13.5 * s, 9.6 * s, Color::from_rgba(234, 232, 222, 250), font);
        }

        // Отдельный блок «Эффект» со списком каждой награды на своей строке!
        let eff_hdr_y = modal_y + 202.0 * s;
        draw_rectangle(modal_x + 16.0 * s, eff_hdr_y, modal_w - 32.0 * s, 18.0 * s, Color::from_rgba(32, 32, 26, 250));
        draw_rectangle_lines(modal_x + 16.0 * s, eff_hdr_y, modal_w - 32.0 * s, 18.0 * s, 1.0 * s, Color::from_rgba(128, 114, 72, 230));
        f_txt_c("Эффект", modal_x + modal_w * 0.5, eff_hdr_y + 13.0 * s, 10.0 * s, GOLD, font);

        let mut ey = eff_hdr_y + 32.0 * s;
        for &rw in sf.rewards.iter().take(4) {
            let (rlbl, rcol) = match rw {
                FocusReward::Pp(v) => (format!("Политическая власть: {:+.0}", v), if v >= 0.0 { Color::from_rgba(116, 228, 130, 255) } else { Color::from_rgba(238, 108, 102, 255) }),
                FocusReward::Stab(v) => (format!("Стабильность: {:+.0}%", v), if v >= 0.0 { Color::from_rgba(116, 228, 130, 255) } else { Color::from_rgba(238, 108, 102, 255) }),
                FocusReward::WarSup(v) => (format!("Поддержка войны: {:+.0}%", v), if v >= 0.0 { Color::from_rgba(116, 228, 130, 255) } else { Color::from_rgba(238, 108, 102, 255) }),
                FocusReward::ArmyXp(v) => (format!("Опыт армии: {:+.0}", v), Color::from_rgba(138, 224, 152, 255)),
                FocusReward::Rifles(v) => (format!("Винтовки на склад: {:+.0}", v), Color::from_rgba(218, 212, 168, 255)),
                FocusReward::Artillery(v) => (format!("Артиллерия на склад: {:+.0}", v), Color::from_rgba(218, 212, 168, 255)),
                FocusReward::ResearchSlot => ("+1 научная ячейка".to_string(), Color::from_rgba(116, 238, 214, 255)),
                FocusReward::ImproveEconSpirit => ("Улучшает нац. дух экономики".to_string(), GOLD),
                FocusReward::ImproveArmySpirit => ("Улучшает нац. дух армии".to_string(), GOLD),
                FocusReward::PartyPop { ideo, delta } => {
                    let inm = match ideo { 0 => "Монархисты", 1 => "Демократы", 2 => "Коммунисты", _ => "Националисты" };
                    (format!("Популярность партии ({}): {:+.0}%", inm, delta), Color::from_rgba(148, 208, 248, 255))
                }
                FocusReward::Resource { kind, amount } => {
                    let rnm = match kind { 0 => "Уголь", 1 => "Нефть", 2 => "Железо", 3 => "Каучук", 4 => "Вольфрам", _ => "Алюминий" };
                    (format!("Добыча ресурса «{}»: +{}", rnm, amount), Color::from_rgba(176, 228, 162, 255))
                }
            };
            f_txt(&format!("• {}", rlbl), modal_x + 22.0 * s, ey, 9.6 * s, rcol, font);
            ey += 18.0 * s;
        }
    }

    act
}
