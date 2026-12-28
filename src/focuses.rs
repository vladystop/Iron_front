use crate::sim::Country;
use macroquad::prelude::*;

pub const FOCUS_COUNT: usize = 36;
pub const FOCUS_BRANCH_COUNT: usize = 5;

pub fn focus_branch_name(br: u8) -> &'static str {
    match br {
        0 => "ПОЛИТ",
        1 => "ЭКОН",
        2 => "АРМИЯ",
        3 => "ФЛОТ",
        _ => "АВИА",
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FocusReward {
    Pp(f32),
    Stab(f32),
    WarSup(f32),
    ArmyXp(f32),
    Rifles(f32),
    Artillery(f32),
    ResearchSlot,
    Resource { kind: u8, amount: u16 }, // 0=coal,1=oil,2=iron,3=rubber,4=tung,5=alum
}

#[derive(Clone, Copy)]
pub struct FocusDef {
    pub idx: usize,
    pub days: u16,
    pub prereq: Option<usize>,
    pub branch: u8, // 0=Politics,1=Industry,2=Army,3=Navy,4=Air
    pub title: &'static str,
    pub hint: &'static str,
    pub rewards: &'static [FocusReward],
}

pub fn focuses_for_country(cid: usize) -> &'static [FocusDef; FOCUS_COUNT] {
    use FocusReward::*;
    static RUS: [FocusDef; FOCUS_COUNT] = [
        FocusDef { idx:  0, days: 40, prereq: None    , branch: 0, title: "Реформа Столыпина", hint: "+30 ПВ · +6% стаб.", rewards: &[Pp(30.0), Stab(6.0)] },
        FocusDef { idx:  1, days: 45, prereq: Some(0) , branch: 0, title: "Третьеиюньская система", hint: "+25 ПВ · +4% стаб.", rewards: &[Pp(25.0), Stab(4.0)] },
        FocusDef { idx:  2, days: 50, prereq: Some(0) , branch: 0, title: "Охранное отделение", hint: "+35 ПВ · +3% стаб.", rewards: &[Pp(35.0), Stab(3.0)] },
        FocusDef { idx:  3, days: 50, prereq: Some(1) , branch: 0, title: "Земские съезды", hint: "+25 ПВ · +6% стаб.", rewards: &[Pp(25.0), Stab(6.0)] },
        FocusDef { idx:  4, days: 45, prereq: Some(2) , branch: 0, title: "Славянский комитет", hint: "+30 ПВ · +6% подд. войны", rewards: &[Pp(30.0), WarSup(6.0)] },
        FocusDef { idx:  5, days: 50, prereq: Some(4) , branch: 0, title: "Союз с Францией", hint: "+40 ПВ · +8% подд. войны", rewards: &[Pp(40.0), WarSup(8.0)] },
        FocusDef { idx:  6, days: 55, prereq: Some(5) , branch: 0, title: "Антанта с Британией", hint: "+45 ПВ · +5% стаб.", rewards: &[Pp(45.0), Stab(5.0)] },
        FocusDef { idx:  7, days: 60, prereq: Some(3) , branch: 0, title: "Манифест единства", hint: "+10% стаб. · +8% ВП", rewards: &[Stab(10.0), WarSup(8.0)] },
        FocusDef { idx:  8, days: 45, prereq: None    , branch: 1, title: "Шахты Донбасса", hint: "+18 УГ · +10 ЖЛ", rewards: &[Resource { kind: 0, amount: 18 }, Resource { kind: 2, amount: 10 }] },
        FocusDef { idx:  9, days: 50, prereq: Some(8) , branch: 1, title: "Индустрия Урала", hint: "+18 ЖЛ · +12 УГ", rewards: &[Resource { kind: 2, amount: 18 }, Resource { kind: 0, amount: 12 }] },
        FocusDef { idx: 10, days: 50, prereq: Some(8) , branch: 1, title: "Бакинская нефть", hint: "+20 НФ · +20 ПВ", rewards: &[Resource { kind: 1, amount: 20 }, Pp(20.0)] },
        FocusDef { idx: 11, days: 55, prereq: Some(9) , branch: 1, title: "Путиловский завод", hint: "+220 винт. · +60 арт.", rewards: &[Rifles(220.0), Artillery(60.0)] },
        FocusDef { idx: 12, days: 60, prereq: Some(9) , branch: 1, title: "Академия наук", hint: "+1 научная ячейка", rewards: &[ResearchSlot, Pp(15.0)] },
        FocusDef { idx: 13, days: 50, prereq: Some(10), branch: 1, title: "Транссибирская ветка", hint: "+35 ПВ · +6% стаб.", rewards: &[Pp(35.0), Stab(6.0)] },
        FocusDef { idx: 14, days: 55, prereq: Some(11), branch: 1, title: "Вольфрам Забайкалья", hint: "+14 ВЛ · +10 АЛ", rewards: &[Resource { kind: 4, amount: 14 }, Resource { kind: 5, amount: 10 }] },
        FocusDef { idx: 15, days: 60, prereq: Some(12), branch: 1, title: "Импер. технопарк", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ArmyXp(15.0)] },
        FocusDef { idx: 16, days: 40, prereq: None    , branch: 2, title: "Большая программа", hint: "+250 винт. · +20 опыт", rewards: &[Rifles(250.0), ArmyXp(20.0)] },
        FocusDef { idx: 17, days: 45, prereq: Some(16), branch: 2, title: "Винтовка Мосина", hint: "+300 винт. · +10 опыт", rewards: &[Rifles(300.0), ArmyXp(10.0)] },
        FocusDef { idx: 18, days: 50, prereq: Some(16), branch: 2, title: "Путиловские орудия", hint: "+80 арт. · +15 опыт", rewards: &[Artillery(80.0), ArmyXp(15.0)] },
        FocusDef { idx: 19, days: 50, prereq: Some(17), branch: 2, title: "Казачьи корпуса", hint: "+20 опыт · +5% ВП", rewards: &[ArmyXp(20.0), WarSup(5.0)] },
        FocusDef { idx: 20, days: 55, prereq: Some(18), branch: 2, title: "Осадная артиллерия", hint: "+110 арт. · +15 опыт", rewards: &[Artillery(110.0), ArmyXp(15.0)] },
        FocusDef { idx: 21, days: 50, prereq: Some(19), branch: 2, title: "Реформа Генштаба", hint: "+35 опыт · +5% стаб.", rewards: &[ArmyXp(35.0), Stab(5.0)] },
        FocusDef { idx: 22, days: 55, prereq: Some(20), branch: 2, title: "Осовецкие форты", hint: "+6% стаб. · +25 ПВ", rewards: &[Stab(6.0), Pp(25.0)] },
        FocusDef { idx: 23, days: 55, prereq: Some(21), branch: 2, title: "Офицерская академия", hint: "+30 опыт · +5% ВП", rewards: &[ArmyXp(30.0), WarSup(5.0)] },
        FocusDef { idx: 24, days: 55, prereq: Some(22), branch: 2, title: "Автоброневой дивизион", hint: "+25 опыт · +60 арт.", rewards: &[ArmyXp(25.0), Artillery(60.0)] },
        FocusDef { idx: 25, days: 60, prereq: Some(23), branch: 2, title: "Брусиловская доктрина", hint: "+40 опыт · +8% ВП", rewards: &[ArmyXp(40.0), WarSup(8.0)] },
        FocusDef { idx: 26, days: 45, prereq: None    , branch: 3, title: "Программа 1912 года", hint: "+20 опыт · +25 ПВ", rewards: &[ArmyXp(20.0), Pp(25.0)] },
        FocusDef { idx: 27, days: 50, prereq: Some(26), branch: 3, title: "Балтийские верфи", hint: "+14 ЖЛ · +20 опыт", rewards: &[Resource { kind: 2, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 28, days: 50, prereq: Some(26), branch: 3, title: "Черноморская эскадра", hint: "+25 опыт · +5% ВП", rewards: &[ArmyXp(25.0), WarSup(5.0)] },
        FocusDef { idx: 29, days: 55, prereq: Some(27), branch: 3, title: "Линкоры Севастополь", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 30, days: 55, prereq: Some(28), branch: 3, title: "Минные заграждения", hint: "+20 опыт · +4% стаб.", rewards: &[ArmyXp(20.0), Stab(4.0)] },
        FocusDef { idx: 31, days: 60, prereq: Some(29), branch: 3, title: "Подводные лодки Барс", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 32, days: 45, prereq: None    , branch: 4, title: "Офицерская возд. школа", hint: "+15 опыт · +20 ПВ", rewards: &[ArmyXp(15.0), Pp(20.0)] },
        FocusDef { idx: 33, days: 50, prereq: Some(32), branch: 4, title: "Заводы РБВЗ Сикорского", hint: "+12 АЛ · +20 опыт", rewards: &[Resource { kind: 5, amount: 12 }, ArmyXp(20.0)] },
        FocusDef { idx: 34, days: 55, prereq: Some(33), branch: 4, title: "Бомбардир. «Илья Муромец»", hint: "+25 опыт · +6% ВП", rewards: &[ArmyXp(25.0), WarSup(6.0)] },
        FocusDef { idx: 35, days: 55, prereq: Some(34), branch: 4, title: "Императорский возд. флот", hint: "+30 опыт · +35 ПВ", rewards: &[ArmyXp(30.0), Pp(35.0)] },
    ];
    static GER: [FocusDef; FOCUS_COUNT] = [
        FocusDef { idx:  0, days: 40, prereq: None    , branch: 0, title: "Блок канцлера Бетмана", hint: "+30 ПВ · +6% стаб.", rewards: &[Pp(30.0), Stab(6.0)] },
        FocusDef { idx:  1, days: 45, prereq: Some(0) , branch: 0, title: "Единство рейхстага", hint: "+25 ПВ · +6% стаб.", rewards: &[Pp(25.0), Stab(6.0)] },
        FocusDef { idx:  2, days: 50, prereq: Some(0) , branch: 0, title: "Место под солнцем", hint: "+35 ПВ · +7% ВП", rewards: &[Pp(35.0), WarSup(7.0)] },
        FocusDef { idx:  3, days: 50, prereq: Some(1) , branch: 0, title: "Закон о прессе", hint: "+30 ПВ · +5% стаб.", rewards: &[Pp(30.0), Stab(5.0)] },
        FocusDef { idx:  4, days: 50, prereq: Some(2) , branch: 0, title: "Тройственный союз", hint: "+40 ПВ · +6% стаб.", rewards: &[Pp(40.0), Stab(6.0)] },
        FocusDef { idx:  5, days: 50, prereq: Some(4) , branch: 0, title: "Военная конвенция", hint: "+30 ПВ · +8% ВП", rewards: &[Pp(30.0), WarSup(8.0)] },
        FocusDef { idx:  6, days: 55, prereq: Some(5) , branch: 0, title: "Багдадский курс", hint: "+40 ПВ · +6% ВП", rewards: &[Pp(40.0), WarSup(6.0)] },
        FocusDef { idx:  7, days: 60, prereq: Some(3) , branch: 0, title: "Гражданский мир 1914", hint: "+10% стаб. · +8% ВП", rewards: &[Stab(10.0), WarSup(8.0)] },
        FocusDef { idx:  8, days: 45, prereq: None    , branch: 1, title: "Рурский бум", hint: "+20 УГ · +16 ЖЛ", rewards: &[Resource { kind: 0, amount: 20 }, Resource { kind: 2, amount: 16 }] },
        FocusDef { idx:  9, days: 50, prereq: Some(8) , branch: 1, title: "Сталь Круппа", hint: "+16 ЖЛ · +12 АЛ", rewards: &[Resource { kind: 2, amount: 16 }, Resource { kind: 5, amount: 12 }] },
        FocusDef { idx: 10, days: 50, prereq: Some(8) , branch: 1, title: "Уголь Силезии", hint: "+18 УГ · +20 ПВ", rewards: &[Resource { kind: 0, amount: 18 }, Pp(20.0)] },
        FocusDef { idx: 11, days: 55, prereq: Some(9) , branch: 1, title: "Синтетич. аммиак", hint: "+14 КЧ · +25 ПВ", rewards: &[Resource { kind: 3, amount: 14 }, Pp(25.0)] },
        FocusDef { idx: 12, days: 60, prereq: Some(9) , branch: 1, title: "Институты Вильгельма", hint: "+1 научная ячейка", rewards: &[ResearchSlot, Pp(15.0)] },
        FocusDef { idx: 13, days: 50, prereq: Some(10), branch: 1, title: "Железные дороги", hint: "+35 ПВ · +6% стаб.", rewards: &[Pp(35.0), Stab(6.0)] },
        FocusDef { idx: 14, days: 55, prereq: Some(11), branch: 1, title: "Вольфрамовые сплавы", hint: "+16 ВЛ · +12 ЖЛ", rewards: &[Resource { kind: 4, amount: 16 }, Resource { kind: 2, amount: 12 }] },
        FocusDef { idx: 15, days: 60, prereq: Some(12), branch: 1, title: "Хим. картель IG", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ArmyXp(15.0)] },
        FocusDef { idx: 16, days: 40, prereq: None    , branch: 2, title: "План Шлиффена", hint: "+280 винт. · +8% ВП", rewards: &[Rifles(280.0), WarSup(8.0)] },
        FocusDef { idx: 17, days: 45, prereq: Some(16), branch: 2, title: "Винтовка Маузера 98", hint: "+320 винт. · +10 опыт", rewards: &[Rifles(320.0), ArmyXp(10.0)] },
        FocusDef { idx: 18, days: 50, prereq: Some(16), branch: 2, title: "Гаубицы Круппа", hint: "+90 арт. · +15 опыт", rewards: &[Artillery(90.0), ArmyXp(15.0)] },
        FocusDef { idx: 19, days: 50, prereq: Some(17), branch: 2, title: "Прусский Генштаб", hint: "+30 опыт · +5% стаб.", rewards: &[ArmyXp(30.0), Stab(5.0)] },
        FocusDef { idx: 20, days: 55, prereq: Some(18), branch: 2, title: "Большая Берта", hint: "+120 арт. · +15 опыт", rewards: &[Artillery(120.0), ArmyXp(15.0)] },
        FocusDef { idx: 21, days: 50, prereq: Some(19), branch: 2, title: "Резервные корпуса", hint: "+240 винт. · +20 опыт", rewards: &[Rifles(240.0), ArmyXp(20.0)] },
        FocusDef { idx: 22, days: 55, prereq: Some(20), branch: 2, title: "Штурмовые батальоны", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 23, days: 55, prereq: Some(21), branch: 2, title: "Инженеры Эльзаса", hint: "+25 опыт · +6% стаб.", rewards: &[ArmyXp(25.0), Stab(6.0)] },
        FocusDef { idx: 24, days: 55, prereq: Some(22), branch: 2, title: "Танковый комитет A7V", hint: "+25 опыт · +60 арт.", rewards: &[ArmyXp(25.0), Artillery(60.0)] },
        FocusDef { idx: 25, days: 60, prereq: Some(23), branch: 2, title: "Доктрина Хутьера", hint: "+40 опыт · +8% ВП", rewards: &[ArmyXp(40.0), WarSup(8.0)] },
        FocusDef { idx: 26, days: 45, prereq: None    , branch: 3, title: "Флот Тирпица", hint: "+25 опыт · +35 ПВ", rewards: &[ArmyXp(25.0), Pp(35.0)] },
        FocusDef { idx: 27, days: 50, prereq: Some(26), branch: 3, title: "Верфи Киля", hint: "+16 ЖЛ · +20 опыт", rewards: &[Resource { kind: 2, amount: 16 }, ArmyXp(20.0)] },
        FocusDef { idx: 28, days: 50, prereq: Some(26), branch: 3, title: "Кильский канал", hint: "+35 ПВ · +5% стаб.", rewards: &[Pp(35.0), Stab(5.0)] },
        FocusDef { idx: 29, days: 55, prereq: Some(27), branch: 3, title: "Дредноуты Кайзера", hint: "+35 опыт · +30 ПВ", rewards: &[ArmyXp(35.0), Pp(30.0)] },
        FocusDef { idx: 30, days: 55, prereq: Some(28), branch: 3, title: "Неогранич. подв. война", hint: "+30 опыт · +7% ВП", rewards: &[ArmyXp(30.0), WarSup(7.0)] },
        FocusDef { idx: 31, days: 60, prereq: Some(29), branch: 3, title: "Флот Открытого моря", hint: "+35 опыт · +6% ВП", rewards: &[ArmyXp(35.0), WarSup(6.0)] },
        FocusDef { idx: 32, days: 45, prereq: None    , branch: 4, title: "Дирижабли Цеппелин", hint: "+15 опыт · +25 ПВ", rewards: &[ArmyXp(15.0), Pp(25.0)] },
        FocusDef { idx: 33, days: 50, prereq: Some(32), branch: 4, title: "Заводы Фоккера", hint: "+14 АЛ · +20 опыт", rewards: &[Resource { kind: 5, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 34, days: 55, prereq: Some(33), branch: 4, title: "Воздушные цирки", hint: "+25 опыт · +7% ВП", rewards: &[ArmyXp(25.0), WarSup(7.0)] },
        FocusDef { idx: 35, days: 55, prereq: Some(34), branch: 4, title: "Luftstreitkräfte", hint: "+35 опыт · +30 ПВ", rewards: &[ArmyXp(35.0), Pp(30.0)] },
    ];
    static AUH: [FocusDef; FOCUS_COUNT] = [
        FocusDef { idx:  0, days: 40, prereq: None    , branch: 0, title: "Единство империи", hint: "+10% стаб. · +25 ПВ", rewards: &[Stab(10.0), Pp(25.0)] },
        FocusDef { idx:  1, days: 45, prereq: Some(0) , branch: 0, title: "Австро-венг. диалог", hint: "+25 ПВ · +6% стаб.", rewards: &[Pp(25.0), Stab(6.0)] },
        FocusDef { idx:  2, days: 50, prereq: Some(0) , branch: 0, title: "Балканская политика", hint: "+35 ПВ · +7% ВП", rewards: &[Pp(35.0), WarSup(7.0)] },
        FocusDef { idx:  3, days: 50, prereq: Some(1) , branch: 0, title: "Совет короны", hint: "+30 ПВ · +5% стаб.", rewards: &[Pp(30.0), Stab(5.0)] },
        FocusDef { idx:  4, days: 50, prereq: Some(2) , branch: 0, title: "Пакт с Берлином", hint: "+35 ПВ · +6% ВП", rewards: &[Pp(35.0), WarSup(6.0)] },
        FocusDef { idx:  5, days: 50, prereq: Some(4) , branch: 0, title: "Аннексионный курс", hint: "+35 ПВ · +8% ВП", rewards: &[Pp(35.0), WarSup(8.0)] },
        FocusDef { idx:  6, days: 55, prereq: Some(5) , branch: 0, title: "Укрепление авторитета", hint: "+8% стаб. · +30 ПВ", rewards: &[Stab(8.0), Pp(30.0)] },
        FocusDef { idx:  7, days: 60, prereq: Some(3) , branch: 0, title: "Держава Габсбургов", hint: "+10% стаб. · +6% ВП", rewards: &[Stab(10.0), WarSup(6.0)] },
        FocusDef { idx:  8, days: 45, prereq: None    , branch: 1, title: "Галицийская нефть", hint: "+18 НФ · +10 УГ", rewards: &[Resource { kind: 1, amount: 18 }, Resource { kind: 0, amount: 10 }] },
        FocusDef { idx:  9, days: 50, prereq: Some(8) , branch: 1, title: "Шахты Богемии", hint: "+16 УГ · +14 ЖЛ", rewards: &[Resource { kind: 0, amount: 16 }, Resource { kind: 2, amount: 14 }] },
        FocusDef { idx: 10, days: 50, prereq: Some(8) , branch: 1, title: "Заводы Шкода", hint: "+90 арт. · +200 винт.", rewards: &[Artillery(90.0), Rifles(200.0)] },
        FocusDef { idx: 11, days: 55, prereq: Some(9) , branch: 1, title: "Дунайская торговля", hint: "+35 ПВ · +5% стаб.", rewards: &[Pp(35.0), Stab(5.0)] },
        FocusDef { idx: 12, days: 60, prereq: Some(9) , branch: 1, title: "Венская академия", hint: "+1 научная ячейка", rewards: &[ResearchSlot, Pp(15.0)] },
        FocusDef { idx: 13, days: 50, prereq: Some(10), branch: 1, title: "Штирийская сталь", hint: "+14 ЖЛ · +12 АЛ", rewards: &[Resource { kind: 2, amount: 14 }, Resource { kind: 5, amount: 12 }] },
        FocusDef { idx: 14, days: 55, prereq: Some(11), branch: 1, title: "Карпатский вольфрам", hint: "+14 ВЛ · +10 УГ", rewards: &[Resource { kind: 4, amount: 14 }, Resource { kind: 0, amount: 10 }] },
        FocusDef { idx: 15, days: 60, prereq: Some(12), branch: 1, title: "Пражский политех", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ArmyXp(15.0)] },
        FocusDef { idx: 16, days: 40, prereq: None    , branch: 2, title: "Реформа Конрада", hint: "+25 опыт · +6% ВП", rewards: &[ArmyXp(25.0), WarSup(6.0)] },
        FocusDef { idx: 17, days: 45, prereq: Some(16), branch: 2, title: "Винтовки Манлихера", hint: "+280 винт. · +10 опыт", rewards: &[Rifles(280.0), ArmyXp(10.0)] },
        FocusDef { idx: 18, days: 50, prereq: Some(16), branch: 2, title: "Мортиры Шкода 305мм", hint: "+100 арт. · +15 опыт", rewards: &[Artillery(100.0), ArmyXp(15.0)] },
        FocusDef { idx: 19, days: 50, prereq: Some(17), branch: 2, title: "Альпийские стрелки", hint: "+20 опыт · +5% ВП", rewards: &[ArmyXp(20.0), WarSup(5.0)] },
        FocusDef { idx: 20, days: 55, prereq: Some(18), branch: 2, title: "Гонвед и Ландвер", hint: "+240 винт. · +15 опыт", rewards: &[Rifles(240.0), ArmyXp(15.0)] },
        FocusDef { idx: 21, days: 50, prereq: Some(19), branch: 2, title: "Крепость Перемышль", hint: "+6% стаб. · +25 ПВ", rewards: &[Stab(6.0), Pp(25.0)] },
        FocusDef { idx: 22, days: 55, prereq: Some(20), branch: 2, title: "Тирольская оборона", hint: "+25 опыт · +6% стаб.", rewards: &[ArmyXp(25.0), Stab(6.0)] },
        FocusDef { idx: 23, days: 55, prereq: Some(21), branch: 2, title: "Единый штаб k.u.k.", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 24, days: 55, prereq: Some(22), branch: 2, title: "Бронепоезда Галиции", hint: "+25 опыт · +60 арт.", rewards: &[ArmyXp(25.0), Artillery(60.0)] },
        FocusDef { idx: 25, days: 60, prereq: Some(23), branch: 2, title: "Ударный кулак", hint: "+35 опыт · +8% ВП", rewards: &[ArmyXp(35.0), WarSup(8.0)] },
        FocusDef { idx: 26, days: 45, prereq: None    , branch: 3, title: "База Пола", hint: "+20 опыт · +25 ПВ", rewards: &[ArmyXp(20.0), Pp(25.0)] },
        FocusDef { idx: 27, days: 50, prereq: Some(26), branch: 3, title: "Верфи Триеста", hint: "+14 ЖЛ · +20 опыт", rewards: &[Resource { kind: 2, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 28, days: 50, prereq: Some(26), branch: 3, title: "Класс Тегеттхофф", hint: "+30 опыт · +25 ПВ", rewards: &[ArmyXp(30.0), Pp(25.0)] },
        FocusDef { idx: 29, days: 55, prereq: Some(27), branch: 3, title: "Оборона Адриатики", hint: "+25 опыт · +5% ВП", rewards: &[ArmyXp(25.0), WarSup(5.0)] },
        FocusDef { idx: 30, days: 55, prereq: Some(28), branch: 3, title: "Подлодки SM U", hint: "+25 опыт · +5% ВП", rewards: &[ArmyXp(25.0), WarSup(5.0)] },
        FocusDef { idx: 31, days: 60, prereq: Some(29), branch: 3, title: "Дунайская флотилия", hint: "+25 опыт · +30 ПВ", rewards: &[ArmyXp(25.0), Pp(30.0)] },
        FocusDef { idx: 32, days: 45, prereq: None    , branch: 4, title: "Импер. авиапарк", hint: "+15 опыт · +20 ПВ", rewards: &[ArmyXp(15.0), Pp(20.0)] },
        FocusDef { idx: 33, days: 50, prereq: Some(32), branch: 4, title: "Заводы Лонер", hint: "+12 АЛ · +20 опыт", rewards: &[Resource { kind: 5, amount: 12 }, ArmyXp(20.0)] },
        FocusDef { idx: 34, days: 55, prereq: Some(33), branch: 4, title: "Горная разведка", hint: "+25 опыт · +6% ВП", rewards: &[ArmyXp(25.0), WarSup(6.0)] },
        FocusDef { idx: 35, days: 55, prereq: Some(34), branch: 4, title: "k.u.k. Luftfahrtruppen", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
    ];
    static FRA: [FocusDef; FOCUS_COUNT] = [
        FocusDef { idx:  0, days: 40, prereq: None    , branch: 0, title: "Священный союз", hint: "+30 ПВ · +7% стаб.", rewards: &[Pp(30.0), Stab(7.0)] },
        FocusDef { idx:  1, days: 45, prereq: Some(0) , branch: 0, title: "Реформа Третьей респ.", hint: "+25 ПВ · +6% стаб.", rewards: &[Pp(25.0), Stab(6.0)] },
        FocusDef { idx:  2, days: 50, prereq: Some(0) , branch: 0, title: "Реваншизм", hint: "+30 ПВ · +8% ВП", rewards: &[Pp(30.0), WarSup(8.0)] },
        FocusDef { idx:  3, days: 50, prereq: Some(1) , branch: 0, title: "Парламентское единство", hint: "+30 ПВ · +6% стаб.", rewards: &[Pp(30.0), Stab(6.0)] },
        FocusDef { idx:  4, days: 50, prereq: Some(2) , branch: 0, title: "Укрепить Антанту", hint: "+40 ПВ · +6% стаб.", rewards: &[Pp(40.0), Stab(6.0)] },
        FocusDef { idx:  5, days: 50, prereq: Some(4) , branch: 0, title: "Колониальный совет", hint: "+35 ПВ · +5% стаб.", rewards: &[Pp(35.0), Stab(5.0)] },
        FocusDef { idx:  6, days: 55, prereq: Some(5) , branch: 0, title: "Память об Эльзасе", hint: "+30 ПВ · +8% ВП", rewards: &[Pp(30.0), WarSup(8.0)] },
        FocusDef { idx:  7, days: 60, prereq: Some(3) , branch: 0, title: "Воля Республики", hint: "+10% стаб. · +7% ВП", rewards: &[Stab(10.0), WarSup(7.0)] },
        FocusDef { idx:  8, days: 45, prereq: None    , branch: 1, title: "Бокситы Прованса", hint: "+18 АЛ · +10 ЖЛ", rewards: &[Resource { kind: 5, amount: 18 }, Resource { kind: 2, amount: 10 }] },
        FocusDef { idx:  9, days: 50, prereq: Some(8) , branch: 1, title: "Железо Лотарингии", hint: "+18 ЖЛ · +12 УГ", rewards: &[Resource { kind: 2, amount: 18 }, Resource { kind: 0, amount: 12 }] },
        FocusDef { idx: 10, days: 50, prereq: Some(8) , branch: 1, title: "Заводы Шнейдер", hint: "+85 арт. · +180 винт.", rewards: &[Artillery(85.0), Rifles(180.0)] },
        FocusDef { idx: 11, days: 55, prereq: Some(9) , branch: 1, title: "Каучук Индокитая", hint: "+16 КЧ · +25 ПВ", rewards: &[Resource { kind: 3, amount: 16 }, Pp(25.0)] },
        FocusDef { idx: 12, days: 60, prereq: Some(9) , branch: 1, title: "Сорбонна и наука", hint: "+1 научная ячейка", rewards: &[ResearchSlot, Pp(15.0)] },
        FocusDef { idx: 13, days: 50, prereq: Some(10), branch: 1, title: "Парижские арсеналы", hint: "+30 ПВ · +6% стаб.", rewards: &[Pp(30.0), Stab(6.0)] },
        FocusDef { idx: 14, days: 55, prereq: Some(11), branch: 1, title: "Уголь Па-де-Кале", hint: "+18 УГ · +10 ВЛ", rewards: &[Resource { kind: 0, amount: 18 }, Resource { kind: 4, amount: 10 }] },
        FocusDef { idx: 15, days: 60, prereq: Some(12), branch: 1, title: "Политехникум", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ArmyXp(15.0)] },
        FocusDef { idx: 16, days: 40, prereq: None    , branch: 2, title: "Закон о 3 годах", hint: "+240 винт. · +8% ВП", rewards: &[Rifles(240.0), WarSup(8.0)] },
        FocusDef { idx: 17, days: 45, prereq: Some(16), branch: 2, title: "Пушки Soixante-Quinze", hint: "+90 арт. · +15 опыт", rewards: &[Artillery(90.0), ArmyXp(15.0)] },
        FocusDef { idx: 18, days: 50, prereq: Some(16), branch: 2, title: "Винтовка Лебеля", hint: "+280 винт. · +10 опыт", rewards: &[Rifles(280.0), ArmyXp(10.0)] },
        FocusDef { idx: 19, days: 50, prereq: Some(17), branch: 2, title: "План XVII", hint: "+25 опыт · +60 арт.", rewards: &[ArmyXp(25.0), Artillery(60.0)] },
        FocusDef { idx: 20, days: 55, prereq: Some(18), branch: 2, title: "Укрепления Вердена", hint: "+7% стаб. · +25 ПВ", rewards: &[Stab(7.0), Pp(25.0)] },
        FocusDef { idx: 21, days: 50, prereq: Some(19), branch: 2, title: "Иностранный легион", hint: "+20 опыт · +6% ВП", rewards: &[ArmyXp(20.0), WarSup(6.0)] },
        FocusDef { idx: 22, days: 55, prereq: Some(20), branch: 2, title: "Тактика маршала Фоша", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 23, days: 55, prereq: Some(21), branch: 2, title: "Танки Рено FT", hint: "+30 опыт · +60 арт.", rewards: &[ArmyXp(30.0), Artillery(60.0)] },
        FocusDef { idx: 24, days: 55, prereq: Some(22), branch: 2, title: "Тяжёлая артиллерия", hint: "+110 арт. · +15 опыт", rewards: &[Artillery(110.0), ArmyXp(15.0)] },
        FocusDef { idx: 25, days: 60, prereq: Some(23), branch: 2, title: "Огневой вал", hint: "+40 опыт · +8% ВП", rewards: &[ArmyXp(40.0), WarSup(8.0)] },
        FocusDef { idx: 26, days: 45, prereq: None    , branch: 3, title: "Флот Средиземноморья", hint: "+20 опыт · +25 ПВ", rewards: &[ArmyXp(20.0), Pp(25.0)] },
        FocusDef { idx: 27, days: 50, prereq: Some(26), branch: 3, title: "База Тулон", hint: "+14 ЖЛ · +20 опыт", rewards: &[Resource { kind: 2, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 28, days: 50, prereq: Some(26), branch: 3, title: "Линкоры Курбэ", hint: "+30 опыт · +25 ПВ", rewards: &[ArmyXp(30.0), Pp(25.0)] },
        FocusDef { idx: 29, days: 55, prereq: Some(27), branch: 3, title: "Конвои Атлантики", hint: "+25 опыт · +5% ВП", rewards: &[ArmyXp(25.0), WarSup(5.0)] },
        FocusDef { idx: 30, days: 55, prereq: Some(28), branch: 3, title: "Атлантические мины", hint: "+20 опыт · +4% стаб.", rewards: &[ArmyXp(20.0), Stab(4.0)] },
        FocusDef { idx: 31, days: 60, prereq: Some(29), branch: 3, title: "Эскортные эсминцы", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 32, days: 45, prereq: None    , branch: 4, title: "Школа Блерио", hint: "+15 опыт · +20 ПВ", rewards: &[ArmyXp(15.0), Pp(20.0)] },
        FocusDef { idx: 33, days: 50, prereq: Some(32), branch: 4, title: "Заводы СПАД", hint: "+14 АЛ · +20 опыт", rewards: &[Resource { kind: 5, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 34, days: 55, prereq: Some(33), branch: 4, title: "Истребит. Ньюпор", hint: "+25 опыт · +6% ВП", rewards: &[ArmyXp(25.0), WarSup(6.0)] },
        FocusDef { idx: 35, days: 55, prereq: Some(34), branch: 4, title: "Aéronautique Militaire", hint: "+35 опыт · +30 ПВ", rewards: &[ArmyXp(35.0), Pp(30.0)] },
    ];
    static BRI: [FocusDef; FOCUS_COUNT] = [
        FocusDef { idx:  0, days: 40, prereq: None    , branch: 0, title: "Закон о парламенте", hint: "+30 ПВ · +7% стаб.", rewards: &[Pp(30.0), Stab(7.0)] },
        FocusDef { idx:  1, days: 45, prereq: Some(0) , branch: 0, title: "Имперская конфер.", hint: "+8% стаб. · +6% ВП", rewards: &[Stab(8.0), WarSup(6.0)] },
        FocusDef { idx:  2, days: 50, prereq: Some(0) , branch: 0, title: "Гарантии Бельгии", hint: "+35 ПВ · +8% ВП", rewards: &[Pp(35.0), WarSup(8.0)] },
        FocusDef { idx:  3, days: 50, prereq: Some(1) , branch: 0, title: "Связь с доминионами", hint: "+35 ПВ · +6% стаб.", rewards: &[Pp(35.0), Stab(6.0)] },
        FocusDef { idx:  4, days: 50, prereq: Some(2) , branch: 0, title: "Договор с Францией", hint: "+40 ПВ · +6% ВП", rewards: &[Pp(40.0), WarSup(6.0)] },
        FocusDef { idx:  5, days: 50, prereq: Some(4) , branch: 0, title: "Колониальная служба", hint: "+35 ПВ · +5% стаб.", rewards: &[Pp(35.0), Stab(5.0)] },
        FocusDef { idx:  6, days: 55, prereq: Some(5) , branch: 0, title: "Индийский совет", hint: "+40 ПВ · +5% стаб.", rewards: &[Pp(40.0), Stab(5.0)] },
        FocusDef { idx:  7, days: 60, prereq: Some(3) , branch: 0, title: "Владычица морей", hint: "+10% стаб. · +8% ВП", rewards: &[Stab(10.0), WarSup(8.0)] },
        FocusDef { idx:  8, days: 45, prereq: None    , branch: 1, title: "Уголь Уэльса", hint: "+20 УГ · +10 ЖЛ", rewards: &[Resource { kind: 0, amount: 20 }, Resource { kind: 2, amount: 10 }] },
        FocusDef { idx:  9, days: 50, prereq: Some(8) , branch: 1, title: "Нефть Персии", hint: "+20 НФ · +10 КЧ", rewards: &[Resource { kind: 1, amount: 20 }, Resource { kind: 3, amount: 10 }] },
        FocusDef { idx: 10, days: 50, prereq: Some(8) , branch: 1, title: "Заводы Виккерс", hint: "+80 арт. · +200 винт.", rewards: &[Artillery(80.0), Rifles(200.0)] },
        FocusDef { idx: 11, days: 55, prereq: Some(9) , branch: 1, title: "Каучук Малайи", hint: "+18 КЧ · +20 ПВ", rewards: &[Resource { kind: 3, amount: 18 }, Pp(20.0)] },
        FocusDef { idx: 12, days: 60, prereq: Some(9) , branch: 1, title: "Оксфордский совет", hint: "+1 научная ячейка", rewards: &[ResearchSlot, Pp(15.0)] },
        FocusDef { idx: 13, days: 50, prereq: Some(10), branch: 1, title: "Сталь Шеффилда", hint: "+16 ЖЛ · +12 АЛ", rewards: &[Resource { kind: 2, amount: 16 }, Resource { kind: 5, amount: 12 }] },
        FocusDef { idx: 14, days: 55, prereq: Some(11), branch: 1, title: "Вольфрам Бирмы", hint: "+16 ВЛ · +10 УГ", rewards: &[Resource { kind: 4, amount: 16 }, Resource { kind: 0, amount: 10 }] },
        FocusDef { idx: 15, days: 60, prereq: Some(12), branch: 1, title: "Кембридж и наука", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ArmyXp(15.0)] },
        FocusDef { idx: 16, days: 40, prereq: None    , branch: 2, title: "Экспед. силы (BEF)", hint: "+260 винт. · +50 арт.", rewards: &[Rifles(260.0), Artillery(50.0)] },
        FocusDef { idx: 17, days: 45, prereq: Some(16), branch: 2, title: "Винтовки Ли-Энфилд", hint: "+300 винт. · +10 опыт", rewards: &[Rifles(300.0), ArmyXp(10.0)] },
        FocusDef { idx: 18, days: 50, prereq: Some(16), branch: 2, title: "Пулемёты Виккерс", hint: "+20 опыт · +60 арт.", rewards: &[ArmyXp(20.0), Artillery(60.0)] },
        FocusDef { idx: 19, days: 50, prereq: Some(17), branch: 2, title: "Территор. армия", hint: "+220 винт. · +15 опыт", rewards: &[Rifles(220.0), ArmyXp(15.0)] },
        FocusDef { idx: 20, days: 55, prereq: Some(18), branch: 2, title: "Корпуса ANZAC", hint: "+25 опыт · +6% ВП", rewards: &[ArmyXp(25.0), WarSup(6.0)] },
        FocusDef { idx: 21, days: 50, prereq: Some(19), branch: 2, title: "Реформы Холдейна", hint: "+30 опыт · +5% стаб.", rewards: &[ArmyXp(30.0), Stab(5.0)] },
        FocusDef { idx: 22, days: 55, prereq: Some(20), branch: 2, title: "Комитет сухоп. кораблей", hint: "+25 опыт · +50 арт.", rewards: &[ArmyXp(25.0), Artillery(50.0)] },
        FocusDef { idx: 23, days: 55, prereq: Some(21), branch: 2, title: "Танки Mark I", hint: "+35 опыт · +70 арт.", rewards: &[ArmyXp(35.0), Artillery(70.0)] },
        FocusDef { idx: 24, days: 55, prereq: Some(22), branch: 2, title: "Артиллерия Соммы", hint: "+100 арт. · +20 опыт", rewards: &[Artillery(100.0), ArmyXp(20.0)] },
        FocusDef { idx: 25, days: 60, prereq: Some(23), branch: 2, title: "Закон о призыве", hint: "+40 опыт · +8% ВП", rewards: &[ArmyXp(40.0), WarSup(8.0)] },
        FocusDef { idx: 26, days: 45, prereq: None    , branch: 3, title: "Морской закон 1910", hint: "+25 опыт · +40 ПВ", rewards: &[ArmyXp(25.0), Pp(40.0)] },
        FocusDef { idx: 27, days: 50, prereq: Some(26), branch: 3, title: "Гранд-Флит", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 28, days: 50, prereq: Some(26), branch: 3, title: "Верфи Клайда", hint: "+16 ЖЛ · +20 опыт", rewards: &[Resource { kind: 2, amount: 16 }, ArmyXp(20.0)] },
        FocusDef { idx: 29, days: 55, prereq: Some(27), branch: 3, title: "Супердредноуты", hint: "+35 опыт · +30 ПВ", rewards: &[ArmyXp(35.0), Pp(30.0)] },
        FocusDef { idx: 30, days: 55, prereq: Some(28), branch: 3, title: "Блокада Северн. моря", hint: "+30 опыт · +7% ВП", rewards: &[ArmyXp(30.0), WarSup(7.0)] },
        FocusDef { idx: 31, days: 60, prereq: Some(29), branch: 3, title: "Система конвоев", hint: "+30 опыт · +5% стаб.", rewards: &[ArmyXp(30.0), Stab(5.0)] },
        FocusDef { idx: 32, days: 45, prereq: None    , branch: 4, title: "Королевск. лётный корпус", hint: "+15 опыт · +25 ПВ", rewards: &[ArmyXp(15.0), Pp(25.0)] },
        FocusDef { idx: 33, days: 50, prereq: Some(32), branch: 4, title: "Заводы Сопвич", hint: "+14 АЛ · +20 опыт", rewards: &[Resource { kind: 5, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 34, days: 55, prereq: Some(33), branch: 4, title: "Морская авиация RNAS", hint: "+25 опыт · +6% ВП", rewards: &[ArmyXp(25.0), WarSup(6.0)] },
        FocusDef { idx: 35, days: 55, prereq: Some(34), branch: 4, title: "Создание RAF", hint: "+35 опыт · +30 ПВ", rewards: &[ArmyXp(35.0), Pp(30.0)] },
    ];
    static OTT: [FocusDef; FOCUS_COUNT] = [
        FocusDef { idx:  0, days: 40, prereq: None    , branch: 0, title: "Реформы младотурок", hint: "+8% стаб. · +25 ПВ", rewards: &[Stab(8.0), Pp(25.0)] },
        FocusDef { idx:  1, days: 45, prereq: Some(0) , branch: 0, title: "Османизм", hint: "+25 ПВ · +6% стаб.", rewards: &[Pp(25.0), Stab(6.0)] },
        FocusDef { idx:  2, days: 50, prereq: Some(0) , branch: 0, title: "Курс Энвер-паши", hint: "+30 ПВ · +8% ВП", rewards: &[Pp(30.0), WarSup(8.0)] },
        FocusDef { idx:  3, days: 50, prereq: Some(1) , branch: 0, title: "Укрепление проливов", hint: "+30 ПВ · +6% стаб.", rewards: &[Pp(30.0), Stab(6.0)] },
        FocusDef { idx:  4, days: 50, prereq: Some(2) , branch: 0, title: "Союз с Германией", hint: "+40 ПВ · +7% ВП", rewards: &[Pp(40.0), WarSup(7.0)] },
        FocusDef { idx:  5, days: 50, prereq: Some(4) , branch: 0, title: "Призыв к джихаду", hint: "+30 ПВ · +8% ВП", rewards: &[Pp(30.0), WarSup(8.0)] },
        FocusDef { idx:  6, days: 55, prereq: Some(5) , branch: 0, title: "Реформа вилайетов", hint: "+8% стаб. · +30 ПВ", rewards: &[Stab(8.0), Pp(30.0)] },
        FocusDef { idx:  7, days: 60, prereq: Some(3) , branch: 0, title: "Высокая Порта", hint: "+10% стаб. · +6% ВП", rewards: &[Stab(10.0), WarSup(6.0)] },
        FocusDef { idx:  8, days: 45, prereq: None    , branch: 1, title: "Багдадская ж/д", hint: "+16 НФ · +10 УГ", rewards: &[Resource { kind: 1, amount: 16 }, Resource { kind: 0, amount: 10 }] },
        FocusDef { idx:  9, days: 50, prereq: Some(8) , branch: 1, title: "Уголь Зонгулдака", hint: "+16 УГ · +12 ЖЛ", rewards: &[Resource { kind: 0, amount: 16 }, Resource { kind: 2, amount: 12 }] },
        FocusDef { idx: 10, days: 50, prereq: Some(8) , branch: 1, title: "Нефть Мосула", hint: "+18 НФ · +20 ПВ", rewards: &[Resource { kind: 1, amount: 18 }, Pp(20.0)] },
        FocusDef { idx: 11, days: 55, prereq: Some(9) , branch: 1, title: "Арсенал Топхане", hint: "+180 винт. · +50 арт.", rewards: &[Rifles(180.0), Artillery(50.0)] },
        FocusDef { idx: 12, days: 60, prereq: Some(9) , branch: 1, title: "Универс. Стамбула", hint: "+1 научная ячейка", rewards: &[ResearchSlot, Pp(15.0)] },
        FocusDef { idx: 13, days: 50, prereq: Some(10), branch: 1, title: "Железо Анатолии", hint: "+14 ЖЛ · +10 АЛ", rewards: &[Resource { kind: 2, amount: 14 }, Resource { kind: 5, amount: 10 }] },
        FocusDef { idx: 14, days: 55, prereq: Some(11), branch: 1, title: "Вольфрам Малой Азии", hint: "+14 ВЛ · +10 УГ", rewards: &[Resource { kind: 4, amount: 14 }, Resource { kind: 0, amount: 10 }] },
        FocusDef { idx: 15, days: 60, prereq: Some(12), branch: 1, title: "Инженерная школа", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ArmyXp(15.0)] },
        FocusDef { idx: 16, days: 40, prereq: None    , branch: 2, title: "Воен. миссия Германии", hint: "+220 винт. · +20 опыт", rewards: &[Rifles(220.0), ArmyXp(20.0)] },
        FocusDef { idx: 17, days: 45, prereq: Some(16), branch: 2, title: "Винтовки Маузер", hint: "+260 винт. · +10 опыт", rewards: &[Rifles(260.0), ArmyXp(10.0)] },
        FocusDef { idx: 18, days: 50, prereq: Some(16), branch: 2, title: "Батареи Дарданелл", hint: "+80 арт. · +15 опыт", rewards: &[Artillery(80.0), ArmyXp(15.0)] },
        FocusDef { idx: 19, days: 50, prereq: Some(17), branch: 2, title: "Низам-корпуса", hint: "+20 опыт · +5% ВП", rewards: &[ArmyXp(20.0), WarSup(5.0)] },
        FocusDef { idx: 20, days: 55, prereq: Some(18), branch: 2, title: "Пустынная конница", hint: "+20 опыт · +6% ВП", rewards: &[ArmyXp(20.0), WarSup(6.0)] },
        FocusDef { idx: 21, days: 50, prereq: Some(19), branch: 2, title: "Реформа Сандерса", hint: "+30 опыт · +5% стаб.", rewards: &[ArmyXp(30.0), Stab(5.0)] },
        FocusDef { idx: 22, days: 55, prereq: Some(20), branch: 2, title: "Оборона Галлиполи", hint: "+30 опыт · +7% стаб.", rewards: &[ArmyXp(30.0), Stab(7.0)] },
        FocusDef { idx: 23, days: 55, prereq: Some(21), branch: 2, title: "Кавказский фронт", hint: "+25 опыт · +6% ВП", rewards: &[ArmyXp(25.0), WarSup(6.0)] },
        FocusDef { idx: 24, days: 55, prereq: Some(22), branch: 2, title: "Полевая артиллерия", hint: "+90 арт. · +15 опыт", rewards: &[Artillery(90.0), ArmyXp(15.0)] },
        FocusDef { idx: 25, days: 60, prereq: Some(23), branch: 2, title: "Щит империи", hint: "+35 опыт · +8% ВП", rewards: &[ArmyXp(35.0), WarSup(8.0)] },
        FocusDef { idx: 26, days: 45, prereq: None    , branch: 3, title: "Доки Золотого Рога", hint: "+20 опыт · +25 ПВ", rewards: &[ArmyXp(20.0), Pp(25.0)] },
        FocusDef { idx: 27, days: 50, prereq: Some(26), branch: 3, title: "Крейсеры Проливов", hint: "+25 опыт · +5% ВП", rewards: &[ArmyXp(25.0), WarSup(5.0)] },
        FocusDef { idx: 28, days: 50, prereq: Some(26), branch: 3, title: "Закупка дредноутов", hint: "+30 опыт · +25 ПВ", rewards: &[ArmyXp(30.0), Pp(25.0)] },
        FocusDef { idx: 29, days: 55, prereq: Some(27), branch: 3, title: "Мины Босфора", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 30, days: 55, prereq: Some(28), branch: 3, title: "Защита Эгейского моря", hint: "+25 опыт · +5% ВП", rewards: &[ArmyXp(25.0), WarSup(5.0)] },
        FocusDef { idx: 31, days: 60, prereq: Some(29), branch: 3, title: "Османский флот", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 32, days: 45, prereq: None    , branch: 4, title: "Лётная школа Ешилькёй", hint: "+15 опыт · +20 ПВ", rewards: &[ArmyXp(15.0), Pp(20.0)] },
        FocusDef { idx: 33, days: 50, prereq: Some(32), branch: 4, title: "Немецкие инструкторы", hint: "+20 опыт · +10 АЛ", rewards: &[ArmyXp(20.0), Resource { kind: 5, amount: 10 }] },
        FocusDef { idx: 34, days: 55, prereq: Some(33), branch: 4, title: "Разведка Синая", hint: "+25 опыт · +6% ВП", rewards: &[ArmyXp(25.0), WarSup(6.0)] },
        FocusDef { idx: 35, days: 55, prereq: Some(34), branch: 4, title: "Османская авиация", hint: "+30 опыт · +25 ПВ", rewards: &[ArmyXp(30.0), Pp(25.0)] },
    ];
    static ITA: [FocusDef; FOCUS_COUNT] = [
        FocusDef { idx:  0, days: 40, prereq: None    , branch: 0, title: "Реформа Джолитти", hint: "+30 ПВ · +8% стаб.", rewards: &[Pp(30.0), Stab(8.0)] },
        FocusDef { idx:  1, days: 45, prereq: Some(0) , branch: 0, title: "Всеобщее право", hint: "+25 ПВ · +6% стаб.", rewards: &[Pp(25.0), Stab(6.0)] },
        FocusDef { idx:  2, days: 50, prereq: Some(0) , branch: 0, title: "Ирредентизм", hint: "+30 ПВ · +8% ВП", rewards: &[Pp(30.0), WarSup(8.0)] },
        FocusDef { idx:  3, days: 50, prereq: Some(1) , branch: 0, title: "Савойский престиж", hint: "+30 ПВ · +5% стаб.", rewards: &[Pp(30.0), Stab(5.0)] },
        FocusDef { idx:  4, days: 50, prereq: Some(2) , branch: 0, title: "Кампания в Ливии", hint: "+16 НФ · +8% ВП", rewards: &[Resource { kind: 1, amount: 16 }, WarSup(8.0)] },
        FocusDef { idx:  5, days: 50, prereq: Some(4) , branch: 0, title: "Пересмотр союзов", hint: "+35 ПВ · +6% ВП", rewards: &[Pp(35.0), WarSup(6.0)] },
        FocusDef { idx:  6, days: 55, prereq: Some(5) , branch: 0, title: "Средиземномор. курс", hint: "+35 ПВ · +6% стаб.", rewards: &[Pp(35.0), Stab(6.0)] },
        FocusDef { idx:  7, days: 60, prereq: Some(3) , branch: 0, title: "Великая Италия", hint: "+10% стаб. · +7% ВП", rewards: &[Stab(10.0), WarSup(7.0)] },
        FocusDef { idx:  8, days: 45, prereq: None    , branch: 1, title: "Индустрия Севера", hint: "+16 ЖЛ · +12 УГ", rewards: &[Resource { kind: 2, amount: 16 }, Resource { kind: 0, amount: 12 }] },
        FocusDef { idx:  9, days: 50, prereq: Some(8) , branch: 1, title: "Заводы FIAT Турин", hint: "+200 винт. · +50 арт.", rewards: &[Rifles(200.0), Artillery(50.0)] },
        FocusDef { idx: 10, days: 50, prereq: Some(8) , branch: 1, title: "Альпийская энергетика", hint: "+30 ПВ · +12 АЛ", rewards: &[Pp(30.0), Resource { kind: 5, amount: 12 }] },
        FocusDef { idx: 11, days: 55, prereq: Some(9) , branch: 1, title: "Сталь Терни", hint: "+16 ЖЛ · +12 УГ", rewards: &[Resource { kind: 2, amount: 16 }, Resource { kind: 0, amount: 12 }] },
        FocusDef { idx: 12, days: 60, prereq: Some(9) , branch: 1, title: "Римская академия", hint: "+1 научная ячейка", rewards: &[ResearchSlot, Pp(15.0)] },
        FocusDef { idx: 13, days: 50, prereq: Some(10), branch: 1, title: "Железн. дороги Юга", hint: "+30 ПВ · +6% стаб.", rewards: &[Pp(30.0), Stab(6.0)] },
        FocusDef { idx: 14, days: 55, prereq: Some(11), branch: 1, title: "Сардинские рудники", hint: "+14 ВЛ · +12 ЖЛ", rewards: &[Resource { kind: 4, amount: 14 }, Resource { kind: 2, amount: 12 }] },
        FocusDef { idx: 15, days: 60, prereq: Some(12), branch: 1, title: "Политех Милана", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ArmyXp(15.0)] },
        FocusDef { idx: 16, days: 40, prereq: None    , branch: 2, title: "Берсальеры", hint: "+220 винт. · +20 опыт", rewards: &[Rifles(220.0), ArmyXp(20.0)] },
        FocusDef { idx: 17, days: 45, prereq: Some(16), branch: 2, title: "Винтовка Каркано", hint: "+260 винт. · +10 опыт", rewards: &[Rifles(260.0), ArmyXp(10.0)] },
        FocusDef { idx: 18, days: 50, prereq: Some(16), branch: 2, title: "Горная артиллерия", hint: "+80 арт. · +15 опыт", rewards: &[Artillery(80.0), ArmyXp(15.0)] },
        FocusDef { idx: 19, days: 50, prereq: Some(17), branch: 2, title: "Альпини", hint: "+25 опыт · +6% ВП", rewards: &[ArmyXp(25.0), WarSup(6.0)] },
        FocusDef { idx: 20, days: 55, prereq: Some(18), branch: 2, title: "Ливийский опыт", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 21, days: 50, prereq: Some(19), branch: 2, title: "Штаб Кадорны", hint: "+25 опыт · +5% ВП", rewards: &[ArmyXp(25.0), WarSup(5.0)] },
        FocusDef { idx: 22, days: 55, prereq: Some(20), branch: 2, title: "Отряды Ардити", hint: "+30 опыт · +7% ВП", rewards: &[ArmyXp(30.0), WarSup(7.0)] },
        FocusDef { idx: 23, days: 55, prereq: Some(21), branch: 2, title: "Изонцские позиции", hint: "+6% стаб. · +25 ПВ", rewards: &[Stab(6.0), Pp(25.0)] },
        FocusDef { idx: 24, days: 55, prereq: Some(22), branch: 2, title: "Тяжёлые гаубицы", hint: "+90 арт. · +15 опыт", rewards: &[Artillery(90.0), ArmyXp(15.0)] },
        FocusDef { idx: 25, days: 60, prereq: Some(23), branch: 2, title: "Реформа Диаса", hint: "+35 опыт · +8% стаб.", rewards: &[ArmyXp(35.0), Stab(8.0)] },
        FocusDef { idx: 26, days: 45, prereq: None    , branch: 3, title: "Адриатический флот", hint: "+25 опыт · +30 ПВ", rewards: &[ArmyXp(25.0), Pp(30.0)] },
        FocusDef { idx: 27, days: 50, prereq: Some(26), branch: 3, title: "Верфи Генуи", hint: "+14 ЖЛ · +20 опыт", rewards: &[Resource { kind: 2, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 28, days: 50, prereq: Some(26), branch: 3, title: "Линкор Данте Алигьери", hint: "+30 опыт · +25 ПВ", rewards: &[ArmyXp(30.0), Pp(25.0)] },
        FocusDef { idx: 29, days: 55, prereq: Some(27), branch: 3, title: "База Таранто", hint: "+25 опыт · +5% ВП", rewards: &[ArmyXp(25.0), WarSup(5.0)] },
        FocusDef { idx: 30, days: 55, prereq: Some(28), branch: 3, title: "Катера MAS", hint: "+25 опыт · +6% ВП", rewards: &[ArmyXp(25.0), WarSup(6.0)] },
        FocusDef { idx: 31, days: 60, prereq: Some(29), branch: 3, title: "Владычество в Адриатике", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 32, days: 45, prereq: None    , branch: 4, title: "Дирижабли Форланини", hint: "+15 опыт · +20 ПВ", rewards: &[ArmyXp(15.0), Pp(20.0)] },
        FocusDef { idx: 33, days: 50, prereq: Some(32), branch: 4, title: "Заводы Капрони", hint: "+14 АЛ · +20 опыт", rewards: &[Resource { kind: 5, amount: 14 }, ArmyXp(20.0)] },
        FocusDef { idx: 34, days: 55, prereq: Some(33), branch: 4, title: "Альпийская разведка", hint: "+25 опыт · +6% ВП", rewards: &[ArmyXp(25.0), WarSup(6.0)] },
        FocusDef { idx: 35, days: 55, prereq: Some(34), branch: 4, title: "Корпус ВВС Италии", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
    ];
    static USA: [FocusDef; FOCUS_COUNT] = [
        FocusDef { idx:  0, days: 40, prereq: None    , branch: 0, title: "Прогрессивная эра", hint: "+35 ПВ · +7% стаб.", rewards: &[Pp(35.0), Stab(7.0)] },
        FocusDef { idx:  1, days: 45, prereq: Some(0) , branch: 0, title: "Федеральный резерв", hint: "+35 ПВ · +6% стаб.", rewards: &[Pp(35.0), Stab(6.0)] },
        FocusDef { idx:  2, days: 50, prereq: Some(0) , branch: 0, title: "Доктрина Монро", hint: "+35 ПВ · +6% ВП", rewards: &[Pp(35.0), WarSup(6.0)] },
        FocusDef { idx:  3, days: 50, prereq: Some(1) , branch: 0, title: "Панамский канал", hint: "+40 ПВ · +8% стаб.", rewards: &[Pp(40.0), Stab(8.0)] },
        FocusDef { idx:  4, days: 50, prereq: Some(2) , branch: 0, title: "Антитрестовские меры", hint: "+30 ПВ · +6% стаб.", rewards: &[Pp(30.0), Stab(6.0)] },
        FocusDef { idx:  5, days: 50, prereq: Some(4) , branch: 0, title: "Дипломатия доллара", hint: "+40 ПВ · +5% стаб.", rewards: &[Pp(40.0), Stab(5.0)] },
        FocusDef { idx:  6, days: 55, prereq: Some(5) , branch: 0, title: "Закон о нейтралитете", hint: "+30 ПВ · +5% ВП", rewards: &[Pp(30.0), WarSup(5.0)] },
        FocusDef { idx:  7, days: 60, prereq: Some(3) , branch: 0, title: "Американский век", hint: "+10% стаб. · +8% ВП", rewards: &[Stab(10.0), WarSup(8.0)] },
        FocusDef { idx:  8, days: 45, prereq: None    , branch: 1, title: "Пенсильванский уголь", hint: "+20 УГ · +16 ЖЛ", rewards: &[Resource { kind: 0, amount: 20 }, Resource { kind: 2, amount: 16 }] },
        FocusDef { idx:  9, days: 50, prereq: Some(8) , branch: 1, title: "Нефтяной бум Техаса", hint: "+22 НФ · +10 АЛ", rewards: &[Resource { kind: 1, amount: 22 }, Resource { kind: 5, amount: 10 }] },
        FocusDef { idx: 10, days: 50, prereq: Some(8) , branch: 1, title: "Стальной трест US Steel", hint: "+18 ЖЛ · +14 УГ", rewards: &[Resource { kind: 2, amount: 18 }, Resource { kind: 0, amount: 14 }] },
        FocusDef { idx: 11, days: 55, prereq: Some(9) , branch: 1, title: "Конвейер Форда", hint: "+260 винт. · +50 арт.", rewards: &[Rifles(260.0), Artillery(50.0)] },
        FocusDef { idx: 12, days: 60, prereq: Some(9) , branch: 1, title: "Институт MIT", hint: "+1 научная ячейка", rewards: &[ResearchSlot, Pp(15.0)] },
        FocusDef { idx: 13, days: 50, prereq: Some(10), branch: 1, title: "Алюминий Арканзаса", hint: "+18 АЛ · +20 ПВ", rewards: &[Resource { kind: 5, amount: 18 }, Pp(20.0)] },
        FocusDef { idx: 14, days: 55, prereq: Some(11), branch: 1, title: "Вольфрам Колорадо", hint: "+16 ВЛ · +12 КЧ", rewards: &[Resource { kind: 4, amount: 16 }, Resource { kind: 3, amount: 12 }] },
        FocusDef { idx: 15, days: 60, prereq: Some(12), branch: 1, title: "Лаборатории Эдисона", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ArmyXp(15.0)] },
        FocusDef { idx: 16, days: 40, prereq: None    , branch: 2, title: "Федеральная армия", hint: "+260 винт. · +20 опыт", rewards: &[Rifles(260.0), ArmyXp(20.0)] },
        FocusDef { idx: 17, days: 45, prereq: Some(16), branch: 2, title: "Винтовка Спрингфилд", hint: "+300 винт. · +10 опыт", rewards: &[Rifles(300.0), ArmyXp(10.0)] },
        FocusDef { idx: 18, days: 50, prereq: Some(16), branch: 2, title: "Артиллерия США", hint: "+80 арт. · +15 опыт", rewards: &[Artillery(80.0), ArmyXp(15.0)] },
        FocusDef { idx: 19, days: 50, prereq: Some(17), branch: 2, title: "Национальная гвардия", hint: "+220 винт. · +15 опыт", rewards: &[Rifles(220.0), ArmyXp(15.0)] },
        FocusDef { idx: 20, days: 55, prereq: Some(18), branch: 2, title: "Академия Вест-Пойнт", hint: "+30 опыт · +5% стаб.", rewards: &[ArmyXp(30.0), Stab(5.0)] },
        FocusDef { idx: 21, days: 50, prereq: Some(19), branch: 2, title: "Пулемёты Браунинга", hint: "+25 опыт · +60 арт.", rewards: &[ArmyXp(25.0), Artillery(60.0)] },
        FocusDef { idx: 22, days: 55, prereq: Some(20), branch: 2, title: "Корпус морской пехоты", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 23, days: 55, prereq: Some(21), branch: 2, title: "Мексиканский опыт", hint: "+25 опыт · +6% ВП", rewards: &[ArmyXp(25.0), WarSup(6.0)] },
        FocusDef { idx: 24, days: 55, prereq: Some(22), branch: 2, title: "Экспед. корпус AEF", hint: "+35 опыт · +80 арт.", rewards: &[ArmyXp(35.0), Artillery(80.0)] },
        FocusDef { idx: 25, days: 60, prereq: Some(23), branch: 2, title: "Логистика Атлантики", hint: "+35 опыт · +8% ВП", rewards: &[ArmyXp(35.0), WarSup(8.0)] },
        FocusDef { idx: 26, days: 45, prereq: None    , branch: 3, title: "Великий белый флот", hint: "+25 опыт · +8% ВП", rewards: &[ArmyXp(25.0), WarSup(8.0)] },
        FocusDef { idx: 27, days: 50, prereq: Some(26), branch: 3, title: "Верфи Ньюпорт-Ньюс", hint: "+16 ЖЛ · +20 опыт", rewards: &[Resource { kind: 2, amount: 16 }, ArmyXp(20.0)] },
        FocusDef { idx: 28, days: 50, prereq: Some(26), branch: 3, title: "Линкоры Нью-Йорк", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 29, days: 55, prereq: Some(27), branch: 3, title: "Тихоокеанский флот", hint: "+30 опыт · +5% ВП", rewards: &[ArmyXp(30.0), WarSup(5.0)] },
        FocusDef { idx: 30, days: 55, prereq: Some(28), branch: 3, title: "Закон о флоте 1916", hint: "+35 опыт · +30 ПВ", rewards: &[ArmyXp(35.0), Pp(30.0)] },
        FocusDef { idx: 31, days: 60, prereq: Some(29), branch: 3, title: "Паритет с Британией", hint: "+35 опыт · +6% ВП", rewards: &[ArmyXp(35.0), WarSup(6.0)] },
        FocusDef { idx: 32, days: 45, prereq: None    , branch: 4, title: "Заводы братьев Райт", hint: "+18 АЛ · +20 опыт", rewards: &[Resource { kind: 5, amount: 18 }, ArmyXp(20.0)] },
        FocusDef { idx: 33, days: 50, prereq: Some(32), branch: 4, title: "Авиазавод Кёртисс", hint: "+20 опыт · +25 ПВ", rewards: &[ArmyXp(20.0), Pp(25.0)] },
        FocusDef { idx: 34, days: 55, prereq: Some(33), branch: 4, title: "Разведка ВВС США", hint: "+25 опыт · +6% ВП", rewards: &[ArmyXp(25.0), WarSup(6.0)] },
        FocusDef { idx: 35, days: 55, prereq: Some(34), branch: 4, title: "Воздушная служба", hint: "+35 опыт · +30 ПВ", rewards: &[ArmyXp(35.0), Pp(30.0)] },
    ];
    static QNG: [FocusDef; FOCUS_COUNT] = [
        FocusDef { idx:  0, days: 40, prereq: None    , branch: 0, title: "Реформа двора", hint: "+8% стаб. · +30 ПВ", rewards: &[Stab(8.0), Pp(30.0)] },
        FocusDef { idx:  1, days: 45, prereq: Some(0) , branch: 0, title: "Новая политика Цин", hint: "+25 ПВ · +6% стаб.", rewards: &[Pp(25.0), Stab(6.0)] },
        FocusDef { idx:  2, days: 50, prereq: Some(0) , branch: 0, title: "Собрание провинций", hint: "+30 ПВ · +5% стаб.", rewards: &[Pp(30.0), Stab(5.0)] },
        FocusDef { idx:  3, days: 50, prereq: Some(1) , branch: 0, title: "Единство Поднебесной", hint: "+8% стаб. · +25 ПВ", rewards: &[Stab(8.0), Pp(25.0)] },
        FocusDef { idx:  4, days: 50, prereq: Some(2) , branch: 0, title: "Пересмотр концессий", hint: "+35 ПВ · +6% ВП", rewards: &[Pp(35.0), WarSup(6.0)] },
        FocusDef { idx:  5, days: 50, prereq: Some(4) , branch: 0, title: "Защита Маньчжурии", hint: "+25 опыт · +8% ВП", rewards: &[ArmyXp(25.0), WarSup(8.0)] },
        FocusDef { idx:  6, days: 55, prereq: Some(5) , branch: 0, title: "Почтовая и ж/д связь", hint: "+35 ПВ · +5% стаб.", rewards: &[Pp(35.0), Stab(5.0)] },
        FocusDef { idx:  7, days: 60, prereq: Some(3) , branch: 0, title: "Возрождение империи", hint: "+10% стаб. · +8% ВП", rewards: &[Stab(10.0), WarSup(8.0)] },
        FocusDef { idx:  8, days: 45, prereq: None    , branch: 1, title: "Уголь Шаньси", hint: "+18 УГ · +14 ЖЛ", rewards: &[Resource { kind: 0, amount: 18 }, Resource { kind: 2, amount: 14 }] },
        FocusDef { idx:  9, days: 50, prereq: Some(8) , branch: 1, title: "Фуцзяньский вольфрам", hint: "+18 ВЛ · +20 ПВ", rewards: &[Resource { kind: 4, amount: 18 }, Pp(20.0)] },
        FocusDef { idx: 10, days: 50, prereq: Some(8) , branch: 1, title: "Ханьянские заводы", hint: "+200 винт. · +50 арт.", rewards: &[Rifles(200.0), Artillery(50.0)] },
        FocusDef { idx: 11, days: 55, prereq: Some(9) , branch: 1, title: "Шахты Юньнани", hint: "+14 ЖЛ · +12 АЛ", rewards: &[Resource { kind: 2, amount: 14 }, Resource { kind: 5, amount: 12 }] },
        FocusDef { idx: 12, days: 60, prereq: Some(9) , branch: 1, title: "Императорск. академия", hint: "+1 научная ячейка", rewards: &[ResearchSlot, Pp(15.0)] },
        FocusDef { idx: 13, days: 50, prereq: Some(10), branch: 1, title: "Канал и дороги", hint: "+35 ПВ · +5% стаб.", rewards: &[Pp(35.0), Stab(5.0)] },
        FocusDef { idx: 14, days: 55, prereq: Some(11), branch: 1, title: "Каучук Хайнаня", hint: "+14 КЧ · +10 НФ", rewards: &[Resource { kind: 3, amount: 14 }, Resource { kind: 1, amount: 10 }] },
        FocusDef { idx: 15, days: 60, prereq: Some(12), branch: 1, title: "Пекинский университет", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ArmyXp(15.0)] },
        FocusDef { idx: 16, days: 40, prereq: None    , branch: 2, title: "Бэйянская армия", hint: "+240 винт. · +20 опыт", rewards: &[Rifles(240.0), ArmyXp(20.0)] },
        FocusDef { idx: 17, days: 45, prereq: Some(16), branch: 2, title: "Арсенал Цзяннань", hint: "+280 винт. · +10 опыт", rewards: &[Rifles(280.0), ArmyXp(10.0)] },
        FocusDef { idx: 18, days: 50, prereq: Some(16), branch: 2, title: "Полевые орудия Круппа", hint: "+75 арт. · +15 опыт", rewards: &[Artillery(75.0), ArmyXp(15.0)] },
        FocusDef { idx: 19, days: 50, prereq: Some(17), branch: 2, title: "Офицерская школа", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 20, days: 55, prereq: Some(18), branch: 2, title: "Оборона Пекина", hint: "+6% стаб. · +25 ПВ", rewards: &[Stab(6.0), Pp(25.0)] },
        FocusDef { idx: 21, days: 50, prereq: Some(19), branch: 2, title: "Конница Монголии", hint: "+20 опыт · +6% ВП", rewards: &[ArmyXp(20.0), WarSup(6.0)] },
        FocusDef { idx: 22, days: 55, prereq: Some(20), branch: 2, title: "Новые дивизии Юга", hint: "+220 винт. · +15 опыт", rewards: &[Rifles(220.0), ArmyXp(15.0)] },
        FocusDef { idx: 23, days: 55, prereq: Some(21), branch: 2, title: "Крепости на Янцзы", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 24, days: 55, prereq: Some(22), branch: 2, title: "Современный Генштаб", hint: "+30 опыт · +6% ВП", rewards: &[ArmyXp(30.0), WarSup(6.0)] },
        FocusDef { idx: 25, days: 60, prereq: Some(23), branch: 2, title: "Сталь Поднебесной", hint: "+35 опыт · +8% ВП", rewards: &[ArmyXp(35.0), WarSup(8.0)] },
        FocusDef { idx: 26, days: 45, prereq: None    , branch: 3, title: "Фучжоуские верфи", hint: "+20 опыт · +25 ПВ", rewards: &[ArmyXp(20.0), Pp(25.0)] },
        FocusDef { idx: 27, days: 50, prereq: Some(26), branch: 3, title: "Крейсеры Хай-Ци", hint: "+25 опыт · +5% ВП", rewards: &[ArmyXp(25.0), WarSup(5.0)] },
        FocusDef { idx: 28, days: 50, prereq: Some(26), branch: 3, title: "База Вэйхайвэй", hint: "+25 опыт · +25 ПВ", rewards: &[ArmyXp(25.0), Pp(25.0)] },
        FocusDef { idx: 29, days: 55, prereq: Some(27), branch: 3, title: "Речная флотилия Янцзы", hint: "+20 опыт · +4% стаб.", rewards: &[ArmyXp(20.0), Stab(4.0)] },
        FocusDef { idx: 30, days: 55, prereq: Some(28), branch: 3, title: "Береговая оборона", hint: "+25 опыт · +5% ВП", rewards: &[ArmyXp(25.0), WarSup(5.0)] },
        FocusDef { idx: 31, days: 60, prereq: Some(29), branch: 3, title: "Возрождённый Бэйян", hint: "+30 опыт · +30 ПВ", rewards: &[ArmyXp(30.0), Pp(30.0)] },
        FocusDef { idx: 32, days: 45, prereq: None    , branch: 4, title: "Школа Наньюань", hint: "+15 опыт · +20 ПВ", rewards: &[ArmyXp(15.0), Pp(20.0)] },
        FocusDef { idx: 33, days: 50, prereq: Some(32), branch: 4, title: "Закупка бипланов", hint: "+12 АЛ · +20 опыт", rewards: &[Resource { kind: 5, amount: 12 }, ArmyXp(20.0)] },
        FocusDef { idx: 34, days: 55, prereq: Some(33), branch: 4, title: "Воздушная разведка", hint: "+25 опыт · +6% ВП", rewards: &[ArmyXp(25.0), WarSup(6.0)] },
        FocusDef { idx: 35, days: 55, prereq: Some(34), branch: 4, title: "Авиакорпус Цин", hint: "+30 опыт · +25 ПВ", rewards: &[ArmyXp(30.0), Pp(25.0)] },
    ];
    static GENERIC: [FocusDef; FOCUS_COUNT] = [
        FocusDef { idx:  0, days: 40, prereq: None    , branch: 0, title: "Внутренняя реформа", hint: "+30 ПВ · +6% стаб.", rewards: &[Pp(30.0), Stab(6.0)] },
        FocusDef { idx:  1, days: 45, prereq: Some(0) , branch: 0, title: "Укрепление власти", hint: "+25 ПВ · +6% стаб.", rewards: &[Pp(25.0), Stab(6.0)] },
        FocusDef { idx:  2, days: 50, prereq: Some(0) , branch: 0, title: "Дипломатич. курс", hint: "+30 ПВ · +5% ВП", rewards: &[Pp(30.0), WarSup(5.0)] },
        FocusDef { idx:  3, days: 50, prereq: Some(1) , branch: 0, title: "Администр. реформа", hint: "+30 ПВ · +5% стаб.", rewards: &[Pp(30.0), Stab(5.0)] },
        FocusDef { idx:  4, days: 50, prereq: Some(2) , branch: 0, title: "Национальное единство", hint: "+35 ПВ · +7% ВП", rewards: &[Pp(35.0), WarSup(7.0)] },
        FocusDef { idx:  5, days: 50, prereq: Some(4) , branch: 0, title: "Торговые договоры", hint: "+35 ПВ · +5% стаб.", rewards: &[Pp(35.0), Stab(5.0)] },
        FocusDef { idx:  6, days: 55, prereq: Some(5) , branch: 0, title: "Внешний престиж", hint: "+35 ПВ · +6% ВП", rewards: &[Pp(35.0), WarSup(6.0)] },
        FocusDef { idx:  7, days: 60, prereq: Some(3) , branch: 0, title: "Государственный подъём", hint: "+10% стаб. · +7% ВП", rewards: &[Stab(10.0), WarSup(7.0)] },
        FocusDef { idx:  8, days: 45, prereq: None    , branch: 1, title: "Развитие шахт", hint: "+14 УГ · +12 ЖЛ", rewards: &[Resource { kind: 0, amount: 14 }, Resource { kind: 2, amount: 12 }] },
        FocusDef { idx:  9, days: 50, prereq: Some(8) , branch: 1, title: "Поиск нефти", hint: "+14 НФ · +15 ПВ", rewards: &[Resource { kind: 1, amount: 14 }, Pp(15.0)] },
        FocusDef { idx: 10, days: 50, prereq: Some(8) , branch: 1, title: "Государств. арсеналы", hint: "+180 винт. · +40 арт.", rewards: &[Rifles(180.0), Artillery(40.0)] },
        FocusDef { idx: 11, days: 55, prereq: Some(9) , branch: 1, title: "Промышл. инвестиции", hint: "+30 ПВ · +12 АЛ", rewards: &[Pp(30.0), Resource { kind: 5, amount: 12 }] },
        FocusDef { idx: 12, days: 60, prereq: Some(9) , branch: 1, title: "Научный институт", hint: "+1 научная ячейка", rewards: &[ResearchSlot, Pp(15.0)] },
        FocusDef { idx: 13, days: 50, prereq: Some(10), branch: 1, title: "Железнодорожная сеть", hint: "+30 ПВ · +5% стаб.", rewards: &[Pp(30.0), Stab(5.0)] },
        FocusDef { idx: 14, days: 55, prereq: Some(11), branch: 1, title: "Редкие металлы", hint: "+12 ВЛ · +10 КЧ", rewards: &[Resource { kind: 4, amount: 12 }, Resource { kind: 3, amount: 10 }] },
        FocusDef { idx: 15, days: 60, prereq: Some(12), branch: 1, title: "Высшая техшкола", hint: "+1 научная ячейка", rewards: &[ResearchSlot, ArmyXp(15.0)] },
        FocusDef { idx: 16, days: 40, prereq: None    , branch: 2, title: "Модернизация армии", hint: "+200 винт. · +15 опыт", rewards: &[Rifles(200.0), ArmyXp(15.0)] },
        FocusDef { idx: 17, days: 45, prereq: Some(16), branch: 2, title: "Новые винтовки", hint: "+240 винт. · +10 опыт", rewards: &[Rifles(240.0), ArmyXp(10.0)] },
        FocusDef { idx: 18, days: 50, prereq: Some(16), branch: 2, title: "Полевая артиллерия", hint: "+70 арт. · +15 опыт", rewards: &[Artillery(70.0), ArmyXp(15.0)] },
        FocusDef { idx: 19, days: 50, prereq: Some(17), branch: 2, title: "Военное училище", hint: "+25 опыт · +5% стаб.", rewards: &[ArmyXp(25.0), Stab(5.0)] },
        FocusDef { idx: 20, days: 55, prereq: Some(18), branch: 2, title: "Оборонительные линии", hint: "+6% стаб. · +20 ПВ", rewards: &[Stab(6.0), Pp(20.0)] },
        FocusDef { idx: 21, days: 50, prereq: Some(19), branch: 2, title: "Резервная служба", hint: "+200 винт. · +15 опыт", rewards: &[Rifles(200.0), ArmyXp(15.0)] },
        FocusDef { idx: 22, days: 55, prereq: Some(20), branch: 2, title: "Ударные части", hint: "+25 опыт · +6% ВП", rewards: &[ArmyXp(25.0), WarSup(6.0)] },
        FocusDef { idx: 23, days: 55, prereq: Some(21), branch: 2, title: "Инженерные войска", hint: "+20 опыт · +5% стаб.", rewards: &[ArmyXp(20.0), Stab(5.0)] },
        FocusDef { idx: 24, days: 55, prereq: Some(22), branch: 2, title: "Генеральный штаб", hint: "+30 опыт · +5% ВП", rewards: &[ArmyXp(30.0), WarSup(5.0)] },
        FocusDef { idx: 25, days: 60, prereq: Some(23), branch: 2, title: "Оборонная доктрина", hint: "+35 опыт · +8% ВП", rewards: &[ArmyXp(35.0), WarSup(8.0)] },
        FocusDef { idx: 26, days: 45, prereq: None    , branch: 3, title: "Портовая программа", hint: "+15 опыт · +20 ПВ", rewards: &[ArmyXp(15.0), Pp(20.0)] },
        FocusDef { idx: 27, days: 50, prereq: Some(26), branch: 3, title: "Береговые верфи", hint: "+12 ЖЛ · +15 опыт", rewards: &[Resource { kind: 2, amount: 12 }, ArmyXp(15.0)] },
        FocusDef { idx: 28, days: 50, prereq: Some(26), branch: 3, title: "Патрульные корабли", hint: "+20 опыт · +5% ВП", rewards: &[ArmyXp(20.0), WarSup(5.0)] },
        FocusDef { idx: 29, days: 55, prereq: Some(27), branch: 3, title: "Морская академия", hint: "+25 опыт · +20 ПВ", rewards: &[ArmyXp(25.0), Pp(20.0)] },
        FocusDef { idx: 30, days: 55, prereq: Some(28), branch: 3, title: "Минная оборона", hint: "+20 опыт · +4% стаб.", rewards: &[ArmyXp(20.0), Stab(4.0)] },
        FocusDef { idx: 31, days: 60, prereq: Some(29), branch: 3, title: "Флот защиты", hint: "+25 опыт · +25 ПВ", rewards: &[ArmyXp(25.0), Pp(25.0)] },
        FocusDef { idx: 32, days: 45, prereq: None    , branch: 4, title: "Лётный отряд", hint: "+15 опыт · +15 ПВ", rewards: &[ArmyXp(15.0), Pp(15.0)] },
        FocusDef { idx: 33, days: 50, prereq: Some(32), branch: 4, title: "Учебные бипланы", hint: "+10 АЛ · +15 опыт", rewards: &[Resource { kind: 5, amount: 10 }, ArmyXp(15.0)] },
        FocusDef { idx: 34, days: 55, prereq: Some(33), branch: 4, title: "Разведыв. авиация", hint: "+20 опыт · +5% ВП", rewards: &[ArmyXp(20.0), WarSup(5.0)] },
        FocusDef { idx: 35, days: 55, prereq: Some(34), branch: 4, title: "Национальные ВВС", hint: "+25 опыт · +25 ПВ", rewards: &[ArmyXp(25.0), Pp(25.0)] },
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

pub enum FocusUiAction {
    None,
    Close,
    SelectBranch(u8),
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

pub fn draw_focus_panel(
    cid: usize,
    country: &Country,
    active_branch: u8,
    scroll_y: &mut f32,
    s: f32,
    tap: Option<Vec2>,
    font: Option<&Font>,
) -> FocusUiAction {
    let mut act = FocusUiAction::None;
    let list = focuses_for_country(cid);

    let dx = 10.0 * s;
    let dy = 64.0 * s;
    let dw = 486.0 * s;
    let dh = 362.0 * s;

    draw_rectangle(dx + 3.0 * s, dy + 4.0 * s, dw, dh, Color::from_rgba(0, 0, 0, 128));
    draw_rectangle(dx, dy, dw, dh, Color::from_rgba(14, 18, 22, 248));
    draw_rectangle_lines(dx, dy, dw, dh, 1.8 * s, Color::from_rgba(168, 140, 78, 242));

    // Заголовок + счётчик прогресса
    draw_rectangle(dx + 2.0 * s, dy + 2.0 * s, dw - 4.0 * s, 26.0 * s, Color::from_rgba(24, 30, 34, 250));
    draw_line(dx, dy + 28.0 * s, dx + dw, dy + 28.0 * s, 1.2 * s, Color::from_rgba(140, 118, 70, 230));
    let total_done = country.focus_done.count_ones();
    f_txt(&format!("НАЦ. ФОКУСЫ · {} ({}/{})", country.name, total_done, FOCUS_COUNT), dx + 12.0 * s, dy + 19.5 * s, 12.4 * s, GOLD, font);

    let cx_btn = dx + dw - 30.0 * s;
    draw_rectangle(cx_btn, dy + 4.0 * s, 24.0 * s, 20.0 * s, Color::from_rgba(44, 34, 34, 245));
    draw_rectangle_lines(cx_btn, dy + 4.0 * s, 24.0 * s, 20.0 * s, 1.0 * s, Color::from_rgba(168, 108, 92, 230));
    f_txt_c("X", cx_btn + 12.0 * s, dy + 18.0 * s, 11.5 * s, WHITE, font);
    if f_hit(tap, cx_btn, dy + 4.0 * s, 24.0 * s, 20.0 * s) {
        return FocusUiAction::Close;
    }

    // 5 вкладок направлений (как в HoI4)
    let tab_y = dy + 33.0 * s;
    let tab_h = 24.0 * s;
    let tab_gap = 4.0 * s;
    let tab_w = (dw - 16.0 * s - tab_gap * (FOCUS_BRANCH_COUNT as f32 - 1.0)) / FOCUS_BRANCH_COUNT as f32;
    for b in 0..FOCUS_BRANCH_COUNT as u8 {
        let tx = dx + 8.0 * s + b as f32 * (tab_w + tab_gap);
        let sel = b == active_branch;
        let b_total = list.iter().filter(|f| f.branch == b).count();
        let b_done = list.iter().filter(|f| f.branch == b && (country.focus_done & (1u64 << f.idx)) != 0).count();
        draw_rectangle(
            tx,
            tab_y,
            tab_w,
            tab_h,
            if sel { Color::from_rgba(52, 46, 30, 250) } else { Color::from_rgba(22, 26, 32, 240) },
        );
        draw_rectangle_lines(
            tx,
            tab_y,
            tab_w,
            tab_h,
            if sel { 1.4 * s } else { 1.0 * s },
            if sel { GOLD } else { Color::from_rgba(88, 98, 110, 210) },
        );
        let lbl = format!("{} {}/{}", focus_branch_name(b), b_done, b_total);
        f_txt_c(&lbl, tx + tab_w * 0.5, tab_y + 15.8 * s, 9.2 * s, if sel { GOLD } else { LIGHTGRAY }, font);
        if f_hit(tap, tx, tab_y, tab_w, tab_h) && !sel {
            return FocusUiAction::SelectBranch(b);
        }
    }

    // Область прокрутки списка фокусов
    let list_top = tab_y + tab_h + 6.0 * s;
    let list_h = (dy + dh - 8.0 * s) - list_top;
    let list_x = dx + 8.0 * s;
    let cw = dw - 24.0 * s;
    let ch = 48.0 * s;
    let cgap = 5.0 * s;

    let branch_items: Vec<&FocusDef> = list.iter().filter(|f| f.branch == active_branch).collect();
    let content_h = branch_items.len() as f32 * (ch + cgap) - cgap;
    let max_scroll = (content_h - list_h).max(0.0);

    // Колёсико мыши и перетаскивание пальцем/мышью
    let mp = Vec2::from(mouse_position());
    let in_list = mp.x >= list_x && mp.x <= list_x + cw + 12.0 * s && mp.y >= list_top && mp.y <= list_top + list_h;
    if in_list {
        let wy = mouse_wheel().1;
        if wy.abs() > 0.01 {
            *scroll_y = (*scroll_y - wy * 26.0 * s).clamp(0.0, max_scroll);
        }
        if is_mouse_button_down(MouseButton::Left) {
            let md = mouse_delta_position();
            // macroquad mouse_delta_position is inverted screen-normalized (-1..1); use sign carefully
            let dy_px = md.y * screen_height() * 0.5;
            if dy_px.abs() > 0.5 {
                *scroll_y = (*scroll_y + dy_px).clamp(0.0, max_scroll);
            }
        }
    }
    *scroll_y = scroll_y.clamp(0.0, max_scroll);

    // Scissor-обрезка (top-left Y в macroquad 0.4)
    let dpi = screen_dpi_scale().max(1.0);
    {
        let mut gl = unsafe { get_internal_gl() };
        gl.flush();
        gl.quad_gl.scissor(Some((
            (list_x * dpi).round() as i32,
            (list_top * dpi).round() as i32,
            ((cw + 4.0 * s) * dpi).round().max(1.0) as i32,
            (list_h * dpi).round().max(1.0) as i32,
        )));
    }

    for (ri, f) in branch_items.iter().enumerate() {
        let cy = list_top + ri as f32 * (ch + cgap) - *scroll_y;
        if cy + ch < list_top - 4.0 * s || cy > list_top + list_h + 4.0 * s {
            continue;
        }
        let done = (country.focus_done & (1u64 << f.idx)) != 0;
        let running = country.active_focus == Some(f.idx as u8);
        let pre_ok = f.prereq.map(|p| (country.focus_done & (1u64 << p)) != 0).unwrap_or(true);
        let can_start = !done && !running && country.active_focus.is_none() && pre_ok;

        let (bg, brd) = if done {
            (Color::from_rgba(30, 48, 34, 246), Color::from_rgba(104, 206, 118, 235))
        } else if running {
            (Color::from_rgba(24, 46, 56, 248), GOLD)
        } else if can_start {
            (Color::from_rgba(28, 34, 42, 246), Color::from_rgba(148, 162, 178, 225))
        } else {
            (Color::from_rgba(19, 22, 26, 230), Color::from_rgba(58, 64, 72, 200))
        };
        draw_rectangle(list_x, cy, cw, ch, bg);
        draw_rectangle_lines(list_x, cy, cw, ch, if running { 1.4 * s } else { 1.0 * s }, brd);

        f_txt(f.title, list_x + 10.0 * s, cy + 16.5 * s, 11.4 * s, if done || running || can_start { GOLD } else { GRAY }, font);
        let sub = if !pre_ok {
            if let Some(p) = f.prereq {
                format!("{} · После: {}", f.hint, list[p].title)
            } else {
                f.hint.to_string()
            }
        } else {
            f.hint.to_string()
        };
        f_txt(&sub, list_x + 10.0 * s, cy + 33.0 * s, 9.1 * s, if pre_ok { Color::from_rgba(182, 208, 224, 240) } else { Color::from_rgba(140, 146, 154, 210) }, font);

        if running {
            let pct = (country.focus_progress / f.days as f32).clamp(0.0, 1.0);
            draw_rectangle(list_x + 10.0 * s, cy + ch - 5.0 * s, cw - 122.0 * s, 3.0 * s, Color::from_rgba(14, 22, 28, 255));
            draw_rectangle(list_x + 10.0 * s, cy + ch - 5.0 * s, (cw - 122.0 * s) * pct, 3.0 * s, GOLD);
        }

        let bw = 96.0 * s;
        let bh = 28.0 * s;
        let bx = list_x + cw - 8.0 * s - bw;
        let by = cy + (ch - bh) * 0.5;
        let (blbl, bbg, bbrd) = if done {
            ("ГОТОВО".to_string(), Color::from_rgba(32, 54, 36, 235), Color::from_rgba(104, 206, 118, 220))
        } else if running {
            let left = (f.days as f32 - country.focus_progress).max(0.0).ceil() as u32;
            (format!("{} дн.", left), Color::from_rgba(44, 62, 74, 246), GOLD)
        } else if can_start {
            (format!("НАЧАТЬ ({}д)", f.days), Color::from_rgba(48, 86, 54, 248), GOLD)
        } else {
            ("ЗАКРЫТО".to_string(), Color::from_rgba(34, 36, 40, 225), DARKGRAY)
        };
        draw_rectangle(bx, by, bw, bh, bbg);
        draw_rectangle_lines(bx, by, bw, bh, 1.2 * s, bbrd);
        f_txt_c(&blbl, bx + bw * 0.5, by + 18.0 * s, 9.4 * s, if can_start || running { WHITE } else { LIGHTGRAY }, font);
        let btn_vis = by + bh >= list_top && by <= list_top + list_h;
        if btn_vis && can_start && f_hit(tap, bx, by, bw, bh) {
            act = FocusUiAction::Start(f.idx);
        }
    }

    {
        let mut gl = unsafe { get_internal_gl() };
        gl.flush();
        gl.quad_gl.scissor(None);
    }

    // Полоса прокрутки справа
    if max_scroll > 1.0 {
        let sb_x = dx + dw - 10.0 * s;
        let sb_w = 4.0 * s;
        draw_rectangle(sb_x, list_top, sb_w, list_h, Color::from_rgba(28, 34, 42, 220));
        let thumb_h = (list_h * (list_h / content_h)).clamp(20.0 * s, list_h);
        let thumb_y = list_top + (*scroll_y / max_scroll) * (list_h - thumb_h);
        draw_rectangle(sb_x, thumb_y, sb_w, thumb_h, GOLD);
    }

    act
}
