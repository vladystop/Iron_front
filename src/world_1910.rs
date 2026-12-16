pub struct CountryDef {
    pub tag: &'static str,
    pub name: &'static str,
    pub color: [u8; 3],
    pub manpower: f32,
    pub treasury: f32,
}

pub struct ProvinceDef {
    pub name: &'static str,
    pub owner: usize,
    pub lon: f32,
    pub lat: f32,
    pub region: u8,
    pub factories: u32,
    pub terrain: u8,
}

pub struct HistEventDef {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub title: &'static str,
    pub war: Option<(usize, usize)>,
}

pub fn countries_1910() -> Vec<CountryDef> {
    vec![
        CountryDef { tag: "РУС", name: "Российская империя", color: [60, 128, 72], manpower: 1200.0, treasury: 320.0 }, // 0
        CountryDef { tag: "ГЕР", name: "Германская империя", color: [108, 114, 120], manpower: 720.0, treasury: 400.0 }, // 1
        CountryDef { tag: "АВВ", name: "Австро-Венгрия", color: [214, 198, 146], manpower: 540.0, treasury: 260.0 }, // 2
        CountryDef { tag: "ФРА", name: "Французская республика", color: [66, 112, 196], manpower: 560.0, treasury: 340.0 }, // 3
        CountryDef { tag: "БРИ", name: "Британская империя", color: [194, 68, 78], manpower: 780.0, treasury: 480.0 }, // 4
        CountryDef { tag: "ОСМ", name: "Османская империя", color: [134, 166, 102], manpower: 360.0, treasury: 180.0 }, // 5
        CountryDef { tag: "ИТА", name: "Королевство Италия", color: [86, 168, 92], manpower: 380.0, treasury: 220.0 }, // 6
        CountryDef { tag: "США", name: "США", color: [74, 134, 186], manpower: 850.0, treasury: 520.0 }, // 7
        CountryDef { tag: "ЯПО", name: "Японская империя", color: [208, 96, 84], manpower: 460.0, treasury: 270.0 }, // 8
        CountryDef { tag: "ЦИН", name: "Империя Цин", color: [218, 184, 62], manpower: 1250.0, treasury: 210.0 }, // 9
        CountryDef { tag: "ИСП", name: "Королевство Испания", color: [212, 168, 72], manpower: 210.0, treasury: 130.0 }, // 10
        CountryDef { tag: "ПОР", name: "Португалия", color: [56, 134, 114], manpower: 140.0, treasury: 110.0 }, // 11
        CountryDef { tag: "БЕЛ", name: "Бельгия", color: [188, 166, 78], manpower: 150.0, treasury: 160.0 }, // 12
        CountryDef { tag: "НИД", name: "Нидерланды", color: [222, 132, 54], manpower: 160.0, treasury: 175.0 }, // 13
        CountryDef { tag: "ШВЕ", name: "Швеция", color: [78, 146, 198], manpower: 150.0, treasury: 140.0 }, // 14
        CountryDef { tag: "СЕР", name: "Сербия и Балканы", color: [152, 92, 132], manpower: 190.0, treasury: 120.0 }, // 15
        CountryDef { tag: "ПЕР", name: "Персия", color: [104, 164, 162], manpower: 180.0, treasury: 105.0 }, // 16
        CountryDef { tag: "ЭФИ", name: "Абиссиния", color: [118, 138, 72], manpower: 160.0, treasury: 90.0 }, // 17
        CountryDef { tag: "МЕК", name: "Мексика", color: [68, 142, 92], manpower: 240.0, treasury: 130.0 }, // 18
        CountryDef { tag: "БРА", name: "Бразилия", color: [64, 164, 96], manpower: 320.0, treasury: 165.0 }, // 19
        CountryDef { tag: "АРГ", name: "Аргентина", color: [118, 178, 214], manpower: 210.0, treasury: 155.0 }, // 20
        CountryDef { tag: "АНД", name: "Андские штаты", color: [186, 146, 86], manpower: 190.0, treasury: 120.0 }, // 21
        CountryDef { tag: "СИА", name: "Сиам", color: [118, 108, 178], manpower: 140.0, treasury: 100.0 }, // 22
        CountryDef { tag: "НОР", name: "Норвегия", color: [176, 84, 108], manpower: 120.0, treasury: 125.0 }, // 23
    ]
}

pub fn provinces_1910() -> Vec<ProvinceDef> {
    vec![
        ProvinceDef { name: "Аляска", owner: 7, lon: -152.0, lat: 64.5, region: 0, factories: 1, terrain: 2 }, // 0
        ProvinceDef { name: "Юкон и Северо-Запад", owner: 4, lon: -128.0, lat: 62.0, region: 0, factories: 1, terrain: 2 }, // 1
        ProvinceDef { name: "Британская Колумбия", owner: 4, lon: -122.0, lat: 54.0, region: 0, factories: 2, terrain: 2 }, // 2
        ProvinceDef { name: "Альберта и Саскачеван", owner: 4, lon: -110.0, lat: 53.5, region: 0, factories: 2, terrain: 0 }, // 3
        ProvinceDef { name: "Манитоба", owner: 4, lon: -97.5, lat: 54.0, region: 0, factories: 2, terrain: 0 }, // 4
        ProvinceDef { name: "Северное Онтарио", owner: 4, lon: -86.0, lat: 50.5, region: 0, factories: 2, terrain: 1 }, // 5
        ProvinceDef { name: "Южное Онтарио и Торонто", owner: 4, lon: -79.5, lat: 44.8, region: 0, factories: 4, terrain: 0 }, // 6
        ProvinceDef { name: "Квебек и Монреаль", owner: 4, lon: -71.5, lat: 49.5, region: 0, factories: 3, terrain: 1 }, // 7
        ProvinceDef { name: "Приморские провинции", owner: 4, lon: -63.5, lat: 46.5, region: 0, factories: 2, terrain: 1 }, // 8
        ProvinceDef { name: "Вашингтон и Орегон", owner: 7, lon: -120.5, lat: 45.5, region: 0, factories: 3, terrain: 2 }, // 9
        ProvinceDef { name: "Калифорния", owner: 7, lon: -119.5, lat: 36.8, region: 0, factories: 4, terrain: 2 }, // 10
        ProvinceDef { name: "Невада и Юта", owner: 7, lon: -114.0, lat: 40.0, region: 0, factories: 2, terrain: 3 }, // 11
        ProvinceDef { name: "Аризона и Нью-Мексико", owner: 7, lon: -109.0, lat: 34.0, region: 0, factories: 2, terrain: 3 }, // 12
        ProvinceDef { name: "Монтана и Айдахо", owner: 7, lon: -111.0, lat: 46.5, region: 0, factories: 2, terrain: 2 }, // 13
        ProvinceDef { name: "Колорадо и Вайоминг", owner: 7, lon: -105.5, lat: 41.0, region: 0, factories: 2, terrain: 2 }, // 14
        ProvinceDef { name: "Дакота и Небраска", owner: 7, lon: -99.5, lat: 44.0, region: 0, factories: 2, terrain: 0 }, // 15
        ProvinceDef { name: "Канзас и Оклахома", owner: 7, lon: -97.5, lat: 37.0, region: 0, factories: 3, terrain: 0 }, // 16
        ProvinceDef { name: "Техас", owner: 7, lon: -99.0, lat: 31.0, region: 0, factories: 4, terrain: 0 }, // 17
        ProvinceDef { name: "Миннесота и Висконсин", owner: 7, lon: -92.0, lat: 45.5, region: 0, factories: 3, terrain: 1 }, // 18
        ProvinceDef { name: "Иллинойс и Чикаго", owner: 7, lon: -89.0, lat: 40.5, region: 0, factories: 6, terrain: 0 }, // 19
        ProvinceDef { name: "Мичиган и Огайо", owner: 7, lon: -83.5, lat: 41.5, region: 0, factories: 5, terrain: 0 }, // 20
        ProvinceDef { name: "Луизиана и Арканзас", owner: 7, lon: -92.0, lat: 32.5, region: 0, factories: 3, terrain: 1 }, // 21
        ProvinceDef { name: "Теннесси и Кентукки", owner: 7, lon: -85.5, lat: 36.8, region: 0, factories: 3, terrain: 1 }, // 22
        ProvinceDef { name: "Джорджия и Флорида", owner: 7, lon: -82.5, lat: 30.5, region: 0, factories: 3, terrain: 1 }, // 23
        ProvinceDef { name: "Вирджиния и Каролина", owner: 7, lon: -79.0, lat: 36.0, region: 0, factories: 4, terrain: 1 }, // 24
        ProvinceDef { name: "Пенсильвания и Нью-Йорк", owner: 7, lon: -76.0, lat: 41.5, region: 0, factories: 8, terrain: 0 }, // 25
        ProvinceDef { name: "Новая Англия и Бостон", owner: 7, lon: -71.0, lat: 43.5, region: 0, factories: 5, terrain: 1 }, // 26
        ProvinceDef { name: "Сонора и Чиуауа", owner: 18, lon: -107.0, lat: 28.0, region: 0, factories: 2, terrain: 3 }, // 27
        ProvinceDef { name: "Центральная Мексика и Мехико", owner: 18, lon: -100.0, lat: 21.0, region: 0, factories: 3, terrain: 2 }, // 28
        ProvinceDef { name: "Веракрус и Юкатан", owner: 18, lon: -91.5, lat: 19.0, region: 0, factories: 2, terrain: 4 }, // 29
        ProvinceDef { name: "Гватемала и Гондурас", owner: 18, lon: -87.5, lat: 14.5, region: 0, factories: 1, terrain: 4 }, // 30
        ProvinceDef { name: "Никарагуа и Панама", owner: 18, lon: -82.5, lat: 10.0, region: 0, factories: 1, terrain: 4 }, // 31
        ProvinceDef { name: "Колумбия", owner: 21, lon: -74.0, lat: 5.0, region: 1, factories: 2, terrain: 4 }, // 32
        ProvinceDef { name: "Венесуэла", owner: 21, lon: -65.5, lat: 7.0, region: 1, factories: 2, terrain: 4 }, // 33
        ProvinceDef { name: "Эквадор и Северное Перу", owner: 21, lon: -77.5, lat: -4.5, region: 1, factories: 2, terrain: 2 }, // 34
        ProvinceDef { name: "Южное Перу и Лима", owner: 21, lon: -74.0, lat: -13.0, region: 1, factories: 2, terrain: 2 }, // 35
        ProvinceDef { name: "Боливия", owner: 21, lon: -64.5, lat: -17.0, region: 1, factories: 2, terrain: 2 }, // 36
        ProvinceDef { name: "Чили", owner: 21, lon: -71.2, lat: -30.0, region: 1, factories: 2, terrain: 2 }, // 37
        ProvinceDef { name: "Западная Амазония", owner: 19, lon: -64.0, lat: -5.0, region: 1, factories: 1, terrain: 4 }, // 38
        ProvinceDef { name: "Пара и Мараньян", owner: 19, lon: -50.0, lat: -4.0, region: 1, factories: 2, terrain: 4 }, // 39
        ProvinceDef { name: "Пернамбуку и Баия", owner: 19, lon: -40.0, lat: -11.0, region: 1, factories: 2, terrain: 1 }, // 40
        ProvinceDef { name: "Минас-Жерайс и Гояс", owner: 19, lon: -48.5, lat: -16.5, region: 1, factories: 3, terrain: 1 }, // 41
        ProvinceDef { name: "Рио-де-Жанейро и Сан-Паулу", owner: 19, lon: -46.5, lat: -23.0, region: 1, factories: 5, terrain: 1 }, // 42
        ProvinceDef { name: "Южная Бразилия", owner: 19, lon: -52.5, lat: -28.5, region: 1, factories: 2, terrain: 0 }, // 43
        ProvinceDef { name: "Северная Аргентина и Кордова", owner: 20, lon: -63.0, lat: -28.5, region: 1, factories: 2, terrain: 0 }, // 44
        ProvinceDef { name: "Пампасы и Буэнос-Айрес", owner: 20, lon: -60.5, lat: -36.5, region: 1, factories: 4, terrain: 0 }, // 45
        ProvinceDef { name: "Патагония", owner: 20, lon: -67.5, lat: -46.5, region: 1, factories: 1, terrain: 0 }, // 46
        ProvinceDef { name: "Южная Англия и Лондон", owner: 4, lon: -0.6, lat: 51.3, region: 3, factories: 7, terrain: 0 }, // 47
        ProvinceDef { name: "Уэссекс и Корнуолл", owner: 4, lon: -3.4, lat: 50.9, region: 3, factories: 3, terrain: 0 }, // 48
        ProvinceDef { name: "Уэльс", owner: 4, lon: -3.8, lat: 52.4, region: 3, factories: 3, terrain: 2 }, // 49
        ProvinceDef { name: "Мидлендс и Йоркшир", owner: 4, lon: -1.6, lat: 53.6, region: 3, factories: 6, terrain: 0 }, // 50
        ProvinceDef { name: "Шотландия и Эдинбург", owner: 4, lon: -3.8, lat: 56.6, region: 3, factories: 4, terrain: 2 }, // 51
        ProvinceDef { name: "Ольстер и Белфаст", owner: 4, lon: -6.8, lat: 54.6, region: 3, factories: 3, terrain: 0 }, // 52
        ProvinceDef { name: "Южная Ирландия и Дублин", owner: 4, lon: -8.2, lat: 52.6, region: 3, factories: 2, terrain: 0 }, // 53
        ProvinceDef { name: "Северная Португалия и Порту", owner: 11, lon: -8.0, lat: 41.2, region: 2, factories: 2, terrain: 2 }, // 54
        ProvinceDef { name: "Южная Португалия и Лиссабон", owner: 11, lon: -8.3, lat: 38.2, region: 2, factories: 2, terrain: 0 }, // 55
        ProvinceDef { name: "Галисия и Леон", owner: 10, lon: -6.5, lat: 42.3, region: 2, factories: 2, terrain: 2 }, // 56
        ProvinceDef { name: "Кастилия и Мадрид", owner: 10, lon: -3.8, lat: 40.4, region: 2, factories: 4, terrain: 2 }, // 57
        ProvinceDef { name: "Страна Басков и Наварра", owner: 10, lon: -2.0, lat: 42.6, region: 2, factories: 3, terrain: 2 }, // 58
        ProvinceDef { name: "Каталония и Арагон", owner: 10, lon: 0.5, lat: 41.5, region: 2, factories: 4, terrain: 2 }, // 59
        ProvinceDef { name: "Валенсия и Мурсия", owner: 10, lon: -1.0, lat: 38.8, region: 2, factories: 2, terrain: 0 }, // 60
        ProvinceDef { name: "Андалусия и Севилья", owner: 10, lon: -4.8, lat: 37.4, region: 2, factories: 3, terrain: 0 }, // 61
        ProvinceDef { name: "Бретань", owner: 3, lon: -3.0, lat: 48.0, region: 2, factories: 2, terrain: 0 }, // 62
        ProvinceDef { name: "Нормандия", owner: 3, lon: -0.4, lat: 49.1, region: 2, factories: 3, terrain: 0 }, // 63
        ProvinceDef { name: "Пикардия и Лилль", owner: 3, lon: 2.6, lat: 50.1, region: 2, factories: 5, terrain: 0 }, // 64
        ProvinceDef { name: "Париж и Иль-де-Франс", owner: 3, lon: 2.3, lat: 48.6, region: 2, factories: 6, terrain: 0 }, // 65
        ProvinceDef { name: "Шампань и Арденны", owner: 3, lon: 4.4, lat: 49.1, region: 2, factories: 4, terrain: 0 }, // 66
        ProvinceDef { name: "Лотарингия и Верден", owner: 3, lon: 6.0, lat: 48.4, region: 2, factories: 5, terrain: 1 }, // 67
        ProvinceDef { name: "Луара и Пуату", owner: 3, lon: -0.5, lat: 46.8, region: 2, factories: 3, terrain: 0 }, // 68
        ProvinceDef { name: "Бургундия и Франш-Конте", owner: 3, lon: 5.0, lat: 46.8, region: 2, factories: 4, terrain: 1 }, // 69
        ProvinceDef { name: "Аквитания и Бордо", owner: 3, lon: -0.4, lat: 44.4, region: 2, factories: 3, terrain: 0 }, // 70
        ProvinceDef { name: "Овернь и Лангедок", owner: 3, lon: 2.6, lat: 44.2, region: 2, factories: 3, terrain: 2 }, // 71
        ProvinceDef { name: "Лион и Прованс", owner: 3, lon: 5.6, lat: 44.3, region: 2, factories: 4, terrain: 2 }, // 72
        ProvinceDef { name: "Фландрия и Брюссель", owner: 12, lon: 3.6, lat: 50.9, region: 2, factories: 4, terrain: 0 }, // 73
        ProvinceDef { name: "Валлония и Льеж", owner: 12, lon: 5.2, lat: 50.1, region: 2, factories: 4, terrain: 1 }, // 74
        ProvinceDef { name: "Голландия и Амстердам", owner: 13, lon: 4.6, lat: 52.0, region: 2, factories: 4, terrain: 0 }, // 75
        ProvinceDef { name: "Фрисландия и Гелдерланд", owner: 13, lon: 6.1, lat: 52.7, region: 2, factories: 3, terrain: 0 }, // 76
        ProvinceDef { name: "Рейнланд и Кёльн", owner: 1, lon: 6.8, lat: 50.6, region: 2, factories: 7, terrain: 1 }, // 77
        ProvinceDef { name: "Вестфалия и Рур", owner: 1, lon: 7.8, lat: 51.8, region: 2, factories: 7, terrain: 0 }, // 78
        ProvinceDef { name: "Эльзас-Лотарингия", owner: 1, lon: 7.3, lat: 48.5, region: 2, factories: 5, terrain: 1 }, // 79
        ProvinceDef { name: "Гессен и Франкония", owner: 1, lon: 9.4, lat: 50.2, region: 2, factories: 5, terrain: 1 }, // 80
        ProvinceDef { name: "Баден и Вюртемберг", owner: 1, lon: 9.0, lat: 48.5, region: 2, factories: 5, terrain: 1 }, // 81
        ProvinceDef { name: "Бавария и Мюнхен", owner: 1, lon: 11.6, lat: 48.6, region: 2, factories: 6, terrain: 1 }, // 82
        ProvinceDef { name: "Ганновер и Шлезвиг", owner: 1, lon: 9.6, lat: 53.6, region: 2, factories: 5, terrain: 0 }, // 83
        ProvinceDef { name: "Тюрингия и Магдебург", owner: 1, lon: 11.4, lat: 51.7, region: 2, factories: 5, terrain: 0 }, // 84
        ProvinceDef { name: "Саксония и Дрезден", owner: 1, lon: 13.4, lat: 51.0, region: 2, factories: 6, terrain: 1 }, // 85
        ProvinceDef { name: "Берлин и Бранденбург", owner: 1, lon: 13.4, lat: 52.6, region: 2, factories: 7, terrain: 0 }, // 86
        ProvinceDef { name: "Померания и Штеттин", owner: 1, lon: 15.2, lat: 53.8, region: 2, factories: 4, terrain: 0 }, // 87
        ProvinceDef { name: "Силезия и Бреслау", owner: 1, lon: 17.0, lat: 51.1, region: 2, factories: 6, terrain: 0 }, // 88
        ProvinceDef { name: "Позен и Западная Пруссия", owner: 1, lon: 17.6, lat: 53.0, region: 2, factories: 4, terrain: 0 }, // 89
        ProvinceDef { name: "Восточная Пруссия", owner: 1, lon: 20.8, lat: 54.4, region: 2, factories: 4, terrain: 1 }, // 90
        ProvinceDef { name: "Пьемонт и Турин", owner: 6, lon: 7.8, lat: 45.0, region: 2, factories: 4, terrain: 2 }, // 91
        ProvinceDef { name: "Ломбардия и Милан", owner: 6, lon: 9.6, lat: 45.5, region: 2, factories: 6, terrain: 2 }, // 92
        ProvinceDef { name: "Венеция и Венето", owner: 6, lon: 11.8, lat: 45.5, region: 2, factories: 4, terrain: 0 }, // 93
        ProvinceDef { name: "Эмилия и Тоскана", owner: 6, lon: 11.2, lat: 43.8, region: 2, factories: 4, terrain: 0 }, // 94
        ProvinceDef { name: "Лацио и Рим", owner: 6, lon: 12.8, lat: 42.0, region: 2, factories: 4, terrain: 2 }, // 95
        ProvinceDef { name: "Кампания и Неаполь", owner: 6, lon: 14.6, lat: 40.8, region: 2, factories: 4, terrain: 2 }, // 96
        ProvinceDef { name: "Апулия и Калабрия", owner: 6, lon: 16.6, lat: 40.3, region: 2, factories: 3, terrain: 2 }, // 97
        ProvinceDef { name: "Сицилия и Сардиния", owner: 6, lon: 13.8, lat: 37.6, region: 2, factories: 3, terrain: 2 }, // 98
        ProvinceDef { name: "Богемия и Прага", owner: 2, lon: 14.2, lat: 50.0, region: 2, factories: 6, terrain: 2 }, // 99
        ProvinceDef { name: "Моравия и Брно", owner: 2, lon: 16.8, lat: 49.5, region: 2, factories: 5, terrain: 1 }, // 100
        ProvinceDef { name: "Нижняя Австрия и Вена", owner: 2, lon: 15.8, lat: 48.1, region: 2, factories: 6, terrain: 0 }, // 101
        ProvinceDef { name: "Тироль и Зальцбург", owner: 2, lon: 12.2, lat: 47.2, region: 2, factories: 3, terrain: 2 }, // 102
        ProvinceDef { name: "Штирия и Каринтия", owner: 2, lon: 14.8, lat: 46.8, region: 2, factories: 4, terrain: 2 }, // 103
        ProvinceDef { name: "Хорватия и Истрия", owner: 2, lon: 15.6, lat: 45.3, region: 2, factories: 3, terrain: 2 }, // 104
        ProvinceDef { name: "Босния и Герцеговина", owner: 2, lon: 17.8, lat: 44.1, region: 2, factories: 3, terrain: 2 }, // 105
        ProvinceDef { name: "Западная Галиция и Краков", owner: 2, lon: 20.2, lat: 49.8, region: 2, factories: 4, terrain: 1 }, // 106
        ProvinceDef { name: "Восточная Галиция и Львов", owner: 2, lon: 24.2, lat: 49.2, region: 2, factories: 4, terrain: 0 }, // 107
        ProvinceDef { name: "Словакия и Прешбург", owner: 2, lon: 19.2, lat: 48.6, region: 2, factories: 3, terrain: 2 }, // 108
        ProvinceDef { name: "Венгрия и Будапешт", owner: 2, lon: 19.2, lat: 47.0, region: 2, factories: 5, terrain: 0 }, // 109
        ProvinceDef { name: "Банат и Воеводина", owner: 2, lon: 20.6, lat: 45.6, region: 2, factories: 3, terrain: 0 }, // 110
        ProvinceDef { name: "Трансильвания", owner: 2, lon: 24.2, lat: 46.5, region: 2, factories: 4, terrain: 2 }, // 111
        ProvinceDef { name: "Южная Норвегия и Христиания", owner: 23, lon: 9.5, lat: 60.2, region: 2, factories: 2, terrain: 2 }, // 112
        ProvinceDef { name: "Западная Норвегия и Берген", owner: 23, lon: 6.8, lat: 61.5, region: 2, factories: 2, terrain: 2 }, // 113
        ProvinceDef { name: "Северная Норвегия", owner: 23, lon: 16.5, lat: 67.5, region: 2, factories: 1, terrain: 2 }, // 114
        ProvinceDef { name: "Южная Швеция и Гётеборг", owner: 14, lon: 13.8, lat: 57.2, region: 2, factories: 3, terrain: 1 }, // 115
        ProvinceDef { name: "Свеаланд и Стокгольм", owner: 14, lon: 16.5, lat: 60.2, region: 2, factories: 4, terrain: 1 }, // 116
        ProvinceDef { name: "Норрланд", owner: 14, lon: 19.0, lat: 64.8, region: 2, factories: 2, terrain: 1 }, // 117
        ProvinceDef { name: "Сербия и Белград", owner: 15, lon: 20.6, lat: 43.8, region: 2, factories: 3, terrain: 2 }, // 118
        ProvinceDef { name: "Черногория и Албания", owner: 15, lon: 19.8, lat: 41.6, region: 2, factories: 2, terrain: 2 }, // 119
        ProvinceDef { name: "Македония и Салоники", owner: 15, lon: 22.0, lat: 41.2, region: 2, factories: 2, terrain: 2 }, // 120
        ProvinceDef { name: "Южная Греция и Афины", owner: 15, lon: 22.6, lat: 38.2, region: 2, factories: 3, terrain: 2 }, // 121
        ProvinceDef { name: "Западная Болгария и София", owner: 15, lon: 23.6, lat: 42.6, region: 2, factories: 3, terrain: 2 }, // 122
        ProvinceDef { name: "Восточная Болгария и Варна", owner: 15, lon: 27.0, lat: 43.1, region: 2, factories: 2, terrain: 0 }, // 123
        ProvinceDef { name: "Румыния и Бухарест", owner: 15, lon: 26.2, lat: 44.6, region: 2, factories: 4, terrain: 0 }, // 124
        ProvinceDef { name: "Константинополь и Фракия", owner: 5, lon: 27.4, lat: 41.2, region: 2, factories: 4, terrain: 0 }, // 125
        ProvinceDef { name: "Южная Финляндия и Гельсингфорс", owner: 0, lon: 25.2, lat: 61.2, region: 2, factories: 3, terrain: 1 }, // 126
        ProvinceDef { name: "Северная Финляндия и Оулу", owner: 0, lon: 27.0, lat: 64.8, region: 2, factories: 2, terrain: 1 }, // 127
        ProvinceDef { name: "Карелия и Мурманск", owner: 0, lon: 33.0, lat: 64.5, region: 2, factories: 2, terrain: 1 }, // 128
        ProvinceDef { name: "Петроград и Ингерманландия", owner: 0, lon: 30.4, lat: 59.8, region: 2, factories: 7, terrain: 1 }, // 129
        ProvinceDef { name: "Новгород и Псков", owner: 0, lon: 30.8, lat: 57.8, region: 2, factories: 3, terrain: 1 }, // 130
        ProvinceDef { name: "Эстляндия и Лифляндия", owner: 0, lon: 25.2, lat: 58.2, region: 2, factories: 4, terrain: 0 }, // 131
        ProvinceDef { name: "Курляндия и Ковно", owner: 0, lon: 23.4, lat: 55.8, region: 2, factories: 3, terrain: 0 }, // 132
        ProvinceDef { name: "Варшава и Мазовия", owner: 0, lon: 21.0, lat: 52.4, region: 2, factories: 5, terrain: 0 }, // 133
        ProvinceDef { name: "Лодзь и Калиш", owner: 0, lon: 19.2, lat: 51.5, region: 2, factories: 5, terrain: 0 }, // 134
        ProvinceDef { name: "Вильно и Гродно", owner: 0, lon: 25.2, lat: 54.0, region: 2, factories: 3, terrain: 1 }, // 135
        ProvinceDef { name: "Минск и Полесье", owner: 0, lon: 27.6, lat: 52.8, region: 2, factories: 3, terrain: 1 }, // 136
        ProvinceDef { name: "Могилёв и Витебск", owner: 0, lon: 30.4, lat: 54.6, region: 2, factories: 3, terrain: 1 }, // 137
        ProvinceDef { name: "Смоленск", owner: 0, lon: 32.6, lat: 55.0, region: 2, factories: 3, terrain: 1 }, // 138
        ProvinceDef { name: "Тверь и Ярославль", owner: 0, lon: 36.8, lat: 57.6, region: 2, factories: 4, terrain: 1 }, // 139
        ProvinceDef { name: "Архангельск и Двина", owner: 0, lon: 42.5, lat: 64.2, region: 2, factories: 2, terrain: 1 }, // 140
        ProvinceDef { name: "Вологда и Коми", owner: 0, lon: 48.0, lat: 61.5, region: 2, factories: 2, terrain: 1 }, // 141
        ProvinceDef { name: "Москва и Подмосковье", owner: 0, lon: 37.6, lat: 55.8, region: 2, factories: 8, terrain: 1 }, // 142
        ProvinceDef { name: "Тула и Орёл", owner: 0, lon: 36.8, lat: 53.4, region: 2, factories: 4, terrain: 0 }, // 143
        ProvinceDef { name: "Воронеж и Курск", owner: 0, lon: 38.5, lat: 51.2, region: 2, factories: 4, terrain: 0 }, // 144
        ProvinceDef { name: "Нижний Новгород и Владимир", owner: 0, lon: 43.5, lat: 56.2, region: 2, factories: 5, terrain: 1 }, // 145
        ProvinceDef { name: "Казань и Средняя Волга", owner: 0, lon: 49.0, lat: 55.6, region: 2, factories: 4, terrain: 1 }, // 146
        ProvinceDef { name: "Вятка", owner: 0, lon: 50.5, lat: 58.5, region: 2, factories: 3, terrain: 1 }, // 147
        ProvinceDef { name: "Пермь и Северный Урал", owner: 0, lon: 56.5, lat: 59.5, region: 2, factories: 5, terrain: 2 }, // 148
        ProvinceDef { name: "Уфа и Южный Урал", owner: 0, lon: 56.5, lat: 54.5, region: 2, factories: 5, terrain: 2 }, // 149
        ProvinceDef { name: "Самара и Оренбург", owner: 0, lon: 52.5, lat: 52.2, region: 2, factories: 3, terrain: 0 }, // 150
        ProvinceDef { name: "Саратов и Пенза", owner: 0, lon: 45.5, lat: 52.2, region: 2, factories: 3, terrain: 0 }, // 151
        ProvinceDef { name: "Царицын и Астрахань", owner: 0, lon: 46.0, lat: 48.2, region: 2, factories: 3, terrain: 0 }, // 152
        ProvinceDef { name: "Волынь и Подолия", owner: 0, lon: 27.2, lat: 49.8, region: 2, factories: 3, terrain: 0 }, // 153
        ProvinceDef { name: "Киев", owner: 0, lon: 30.6, lat: 50.2, region: 2, factories: 5, terrain: 0 }, // 154
        ProvinceDef { name: "Чернигов и Полтава", owner: 0, lon: 33.4, lat: 50.6, region: 2, factories: 4, terrain: 0 }, // 155
        ProvinceDef { name: "Харьков", owner: 0, lon: 36.2, lat: 49.8, region: 2, factories: 5, terrain: 0 }, // 156
        ProvinceDef { name: "Екатеринослав и Донбасс", owner: 0, lon: 36.8, lat: 48.0, region: 2, factories: 6, terrain: 0 }, // 157
        ProvinceDef { name: "Одесса и Херсон", owner: 0, lon: 31.2, lat: 47.0, region: 2, factories: 4, terrain: 0 }, // 158
        ProvinceDef { name: "Крым и Таврия", owner: 0, lon: 34.2, lat: 45.6, region: 2, factories: 3, terrain: 0 }, // 159
        ProvinceDef { name: "Область Войска Донского", owner: 0, lon: 40.8, lat: 48.2, region: 2, factories: 4, terrain: 0 }, // 160
        ProvinceDef { name: "Кубань и Ставрополь", owner: 0, lon: 40.5, lat: 45.2, region: 2, factories: 3, terrain: 0 }, // 161
        ProvinceDef { name: "Терская область и Дагестан", owner: 0, lon: 45.5, lat: 43.4, region: 2, factories: 2, terrain: 2 }, // 162
        ProvinceDef { name: "Марокко", owner: 3, lon: -6.2, lat: 32.0, region: 4, factories: 2, terrain: 2 }, // 163
        ProvinceDef { name: "Западный Алжир и Оран", owner: 3, lon: 0.5, lat: 33.0, region: 4, factories: 2, terrain: 2 }, // 164
        ProvinceDef { name: "Восточный Алжир и Тунис", owner: 3, lon: 7.5, lat: 33.5, region: 4, factories: 2, terrain: 3 }, // 165
        ProvinceDef { name: "Триполитания", owner: 5, lon: 13.5, lat: 29.5, region: 4, factories: 1, terrain: 3 }, // 166
        ProvinceDef { name: "Киренаика", owner: 5, lon: 21.5, lat: 28.5, region: 4, factories: 1, terrain: 3 }, // 167
        ProvinceDef { name: "Нижний Египет и Каир", owner: 4, lon: 30.5, lat: 29.5, region: 4, factories: 3, terrain: 3 }, // 168
        ProvinceDef { name: "Верхний Египет и Асуан", owner: 4, lon: 31.5, lat: 24.0, region: 4, factories: 2, terrain: 3 }, // 169
        ProvinceDef { name: "Северный Судан и Хартум", owner: 4, lon: 30.5, lat: 16.5, region: 4, factories: 2, terrain: 3 }, // 170
        ProvinceDef { name: "Южный Судан", owner: 4, lon: 30.0, lat: 8.5, region: 4, factories: 1, terrain: 4 }, // 171
        ProvinceDef { name: "Мавритания и Сенегал", owner: 3, lon: -12.5, lat: 17.0, region: 4, factories: 1, terrain: 3 }, // 172
        ProvinceDef { name: "Французский Судан", owner: 3, lon: -4.5, lat: 15.0, region: 4, factories: 2, terrain: 3 }, // 173
        ProvinceDef { name: "Гвинея и Берег Слоновой Кости", owner: 3, lon: -5.5, lat: 8.0, region: 4, factories: 2, terrain: 4 }, // 174
        ProvinceDef { name: "Нигер и Чад", owner: 3, lon: 10.5, lat: 17.5, region: 4, factories: 1, terrain: 3 }, // 175
        ProvinceDef { name: "Нигерия и Лагос", owner: 4, lon: 7.2, lat: 8.5, region: 4, factories: 3, terrain: 4 }, // 176
        ProvinceDef { name: "Германский Камерун", owner: 1, lon: 12.5, lat: 5.5, region: 4, factories: 1, terrain: 4 }, // 177
        ProvinceDef { name: "Габон и Франц. Конго", owner: 3, lon: 14.5, lat: -1.0, region: 4, factories: 1, terrain: 4 }, // 178
        ProvinceDef { name: "Эфиопия и Аддис-Абеба", owner: 17, lon: 39.5, lat: 9.0, region: 4, factories: 2, terrain: 2 }, // 179
        ProvinceDef { name: "Сомали и Огаден", owner: 17, lon: 46.5, lat: 7.5, region: 4, factories: 1, terrain: 3 }, // 180
        ProvinceDef { name: "Западное Бельгийское Конго", owner: 12, lon: 18.5, lat: -3.5, region: 4, factories: 2, terrain: 4 }, // 181
        ProvinceDef { name: "Катанга и Вост. Конго", owner: 12, lon: 26.0, lat: -6.5, region: 4, factories: 2, terrain: 4 }, // 182
        ProvinceDef { name: "Британская Восточная Африка", owner: 4, lon: 36.0, lat: 0.5, region: 4, factories: 2, terrain: 1 }, // 183
        ProvinceDef { name: "Герм. Восточная Африка", owner: 1, lon: 35.0, lat: -6.5, region: 4, factories: 2, terrain: 1 }, // 184
        ProvinceDef { name: "Северная Ангола", owner: 11, lon: 16.5, lat: -9.5, region: 4, factories: 1, terrain: 1 }, // 185
        ProvinceDef { name: "Южная Ангола", owner: 11, lon: 17.5, lat: -15.0, region: 4, factories: 1, terrain: 1 }, // 186
        ProvinceDef { name: "Северный Мозамбик", owner: 11, lon: 36.5, lat: -14.5, region: 4, factories: 1, terrain: 1 }, // 187
        ProvinceDef { name: "Южный Мозамбик", owner: 11, lon: 34.0, lat: -22.5, region: 4, factories: 1, terrain: 1 }, // 188
        ProvinceDef { name: "Родезия", owner: 4, lon: 28.5, lat: -16.5, region: 4, factories: 2, terrain: 1 }, // 189
        ProvinceDef { name: "Герм. Юго-Зап. Африка", owner: 1, lon: 16.5, lat: -22.5, region: 4, factories: 1, terrain: 3 }, // 190
        ProvinceDef { name: "Капская колония и Кейптаун", owner: 4, lon: 21.5, lat: -31.5, region: 4, factories: 3, terrain: 0 }, // 191
        ProvinceDef { name: "Трансвааль и Претория", owner: 4, lon: 27.5, lat: -26.5, region: 4, factories: 3, terrain: 0 }, // 192
        ProvinceDef { name: "Мадагаскар", owner: 3, lon: 46.8, lat: -19.0, region: 5, factories: 1, terrain: 4 }, // 193
        ProvinceDef { name: "Западная Анатолия и Смирна", owner: 5, lon: 29.0, lat: 38.8, region: 6, factories: 3, terrain: 2 }, // 194
        ProvinceDef { name: "Центральная Анатолия и Анкара", owner: 5, lon: 33.5, lat: 39.5, region: 6, factories: 3, terrain: 2 }, // 195
        ProvinceDef { name: "Понт и Трапезунд", owner: 5, lon: 38.5, lat: 40.5, region: 6, factories: 2, terrain: 2 }, // 196
        ProvinceDef { name: "Западная Армения и Эрзурум", owner: 5, lon: 41.5, lat: 39.0, region: 6, factories: 2, terrain: 2 }, // 197
        ProvinceDef { name: "Киликия и Адана", owner: 5, lon: 35.5, lat: 37.2, region: 6, factories: 2, terrain: 2 }, // 198
        ProvinceDef { name: "Курдистан и Мосул", owner: 5, lon: 43.5, lat: 36.0, region: 6, factories: 2, terrain: 2 }, // 199
        ProvinceDef { name: "Месопотамия и Багдад", owner: 5, lon: 45.5, lat: 32.0, region: 6, factories: 2, terrain: 3 }, // 200
        ProvinceDef { name: "Сирия и Дамаск", owner: 5, lon: 37.5, lat: 34.5, region: 6, factories: 2, terrain: 3 }, // 201
        ProvinceDef { name: "Палестина и Иерусалим", owner: 5, lon: 35.5, lat: 31.5, region: 6, factories: 2, terrain: 3 }, // 202
        ProvinceDef { name: "Хиджаз и Мекка", owner: 5, lon: 40.5, lat: 23.0, region: 6, factories: 1, terrain: 3 }, // 203
        ProvinceDef { name: "Неджд и Аравия", owner: 5, lon: 47.5, lat: 23.0, region: 6, factories: 1, terrain: 3 }, // 204
        ProvinceDef { name: "Персидский Азербайджан", owner: 16, lon: 47.5, lat: 37.2, region: 6, factories: 2, terrain: 2 }, // 205
        ProvinceDef { name: "Тегеран и Гилян", owner: 16, lon: 52.5, lat: 35.5, region: 6, factories: 3, terrain: 2 }, // 206
        ProvinceDef { name: "Исфахан и Фарс", owner: 16, lon: 53.5, lat: 30.5, region: 6, factories: 2, terrain: 3 }, // 207
        ProvinceDef { name: "Хорасан и Белуджистан", owner: 16, lon: 59.0, lat: 32.0, region: 6, factories: 1, terrain: 3 }, // 208
        ProvinceDef { name: "Кутаис и Тифлис", owner: 0, lon: 44.2, lat: 41.6, region: 6, factories: 3, terrain: 2 }, // 209
        ProvinceDef { name: "Баку и Эривань", owner: 0, lon: 47.5, lat: 40.2, region: 6, factories: 4, terrain: 2 }, // 210
        ProvinceDef { name: "Уральск и Тургай", owner: 0, lon: 58.5, lat: 49.5, region: 6, factories: 2, terrain: 0 }, // 211
        ProvinceDef { name: "Акмолинск и Семипалатинск", owner: 0, lon: 72.5, lat: 50.5, region: 6, factories: 2, terrain: 0 }, // 212
        ProvinceDef { name: "Закаспийская область", owner: 0, lon: 58.0, lat: 39.5, region: 6, factories: 2, terrain: 3 }, // 213
        ProvinceDef { name: "Сырдарья и Арал", owner: 0, lon: 64.0, lat: 44.5, region: 6, factories: 2, terrain: 3 }, // 214
        ProvinceDef { name: "Ташкент и Фергана", owner: 0, lon: 70.5, lat: 41.5, region: 6, factories: 3, terrain: 2 }, // 215
        ProvinceDef { name: "Тобольск и Тюмень", owner: 0, lon: 68.5, lat: 60.5, region: 6, factories: 3, terrain: 1 }, // 216
        ProvinceDef { name: "Омск и Алтай", owner: 0, lon: 78.5, lat: 55.5, region: 6, factories: 3, terrain: 0 }, // 217
        ProvinceDef { name: "Томск и Енисейск", owner: 0, lon: 88.5, lat: 61.5, region: 6, factories: 3, terrain: 1 }, // 218
        ProvinceDef { name: "Иркутск и Байкал", owner: 0, lon: 104.5, lat: 56.5, region: 6, factories: 3, terrain: 1 }, // 219
        ProvinceDef { name: "Забайкалье и Чита", owner: 0, lon: 115.5, lat: 53.0, region: 6, factories: 2, terrain: 2 }, // 220
        ProvinceDef { name: "Якутия", owner: 0, lon: 126.0, lat: 64.0, region: 6, factories: 2, terrain: 1 }, // 221
        ProvinceDef { name: "Амурская область", owner: 0, lon: 130.5, lat: 53.5, region: 6, factories: 2, terrain: 1 }, // 222
        ProvinceDef { name: "Приморье и Владивосток", owner: 0, lon: 134.5, lat: 46.0, region: 6, factories: 3, terrain: 1 }, // 223
        ProvinceDef { name: "Камчатка и Охотск", owner: 0, lon: 156.0, lat: 59.5, region: 6, factories: 1, terrain: 2 }, // 224
        ProvinceDef { name: "Белуджистан и Синд", owner: 4, lon: 67.5, lat: 26.5, region: 6, factories: 2, terrain: 3 }, // 225
        ProvinceDef { name: "Пенджаб и Кашмир", owner: 4, lon: 74.5, lat: 32.5, region: 6, factories: 4, terrain: 2 }, // 226
        ProvinceDef { name: "Дели и Соединённые провинции", owner: 4, lon: 79.5, lat: 27.0, region: 6, factories: 4, terrain: 0 }, // 227
        ProvinceDef { name: "Раджпутана и Гуджарат", owner: 4, lon: 73.0, lat: 23.5, region: 6, factories: 3, terrain: 3 }, // 228
        ProvinceDef { name: "Бенгалия и Калькутта", owner: 4, lon: 87.5, lat: 23.5, region: 6, factories: 5, terrain: 0 }, // 229
        ProvinceDef { name: "Бомбей и Декан", owner: 4, lon: 76.5, lat: 18.0, region: 6, factories: 4, terrain: 0 }, // 230
        ProvinceDef { name: "Мадрас и Южная Индия", owner: 4, lon: 78.5, lat: 11.5, region: 6, factories: 3, terrain: 0 }, // 231
        ProvinceDef { name: "Бирма и Малайя", owner: 4, lon: 97.5, lat: 16.5, region: 6, factories: 3, terrain: 4 }, // 232
        ProvinceDef { name: "Синьцзян", owner: 9, lon: 84.0, lat: 41.5, region: 6, factories: 1, terrain: 3 }, // 233
        ProvinceDef { name: "Тибет", owner: 9, lon: 88.0, lat: 31.5, region: 6, factories: 1, terrain: 2 }, // 234
        ProvinceDef { name: "Цинхай и Ганьсу", owner: 9, lon: 99.0, lat: 36.5, region: 6, factories: 2, terrain: 2 }, // 235
        ProvinceDef { name: "Внешняя Монголия и Урга", owner: 9, lon: 104.0, lat: 47.0, region: 6, factories: 1, terrain: 3 }, // 236
        ProvinceDef { name: "Внутренняя Монголия", owner: 9, lon: 112.0, lat: 42.5, region: 6, factories: 2, terrain: 3 }, // 237
        ProvinceDef { name: "Северная Маньчжурия и Харбин", owner: 9, lon: 127.0, lat: 47.5, region: 6, factories: 2, terrain: 1 }, // 238
        ProvinceDef { name: "Южная Маньчжурия и Мукден", owner: 9, lon: 123.5, lat: 42.5, region: 6, factories: 4, terrain: 0 }, // 239
        ProvinceDef { name: "Пекин и Чжили", owner: 9, lon: 116.5, lat: 39.0, region: 6, factories: 5, terrain: 0 }, // 240
        ProvinceDef { name: "Шаньдун и Хэнань", owner: 9, lon: 116.5, lat: 35.0, region: 6, factories: 4, terrain: 0 }, // 241
        ProvinceDef { name: "Шаньси и Шэньси", owner: 9, lon: 110.0, lat: 35.5, region: 6, factories: 3, terrain: 2 }, // 242
        ProvinceDef { name: "Сычуань и Чунцин", owner: 9, lon: 104.5, lat: 30.0, region: 6, factories: 3, terrain: 2 }, // 243
        ProvinceDef { name: "Хубэй и Ухань", owner: 9, lon: 113.0, lat: 30.5, region: 6, factories: 4, terrain: 0 }, // 244
        ProvinceDef { name: "Цзянсу и Шанхай", owner: 9, lon: 119.5, lat: 31.5, region: 6, factories: 5, terrain: 0 }, // 245
        ProvinceDef { name: "Южный Китай и Кантон", owner: 9, lon: 114.0, lat: 24.5, region: 6, factories: 5, terrain: 0 }, // 246
        ProvinceDef { name: "Юньнань и Гуйчжоу", owner: 9, lon: 104.5, lat: 25.0, region: 6, factories: 2, terrain: 2 }, // 247
        ProvinceDef { name: "Сиам и Бангкок", owner: 22, lon: 101.0, lat: 15.0, region: 6, factories: 2, terrain: 4 }, // 248
        ProvinceDef { name: "Тонкин и Ханой", owner: 3, lon: 105.5, lat: 21.0, region: 6, factories: 2, terrain: 4 }, // 249
        ProvinceDef { name: "Аннам и Сайгон", owner: 3, lon: 107.0, lat: 13.5, region: 6, factories: 2, terrain: 4 }, // 250
        ProvinceDef { name: "Северная Корея", owner: 8, lon: 126.5, lat: 39.5, region: 6, factories: 2, terrain: 2 }, // 251
        ProvinceDef { name: "Южная Корея и Сеул", owner: 8, lon: 128.0, lat: 36.0, region: 6, factories: 2, terrain: 2 }, // 252
        ProvinceDef { name: "Хоккайдо", owner: 8, lon: 142.5, lat: 43.3, region: 7, factories: 2, terrain: 2 }, // 253
        ProvinceDef { name: "Северный Хонсю", owner: 8, lon: 140.5, lat: 39.2, region: 7, factories: 3, terrain: 2 }, // 254
        ProvinceDef { name: "Канто и Токио", owner: 8, lon: 139.2, lat: 35.8, region: 7, factories: 6, terrain: 0 }, // 255
        ProvinceDef { name: "Кансай и Кюсю", owner: 8, lon: 133.5, lat: 34.2, region: 7, factories: 4, terrain: 2 }, // 256
        ProvinceDef { name: "Филиппины", owner: 7, lon: 122.0, lat: 13.5, region: 8, factories: 2, terrain: 4 }, // 257
        ProvinceDef { name: "Суматра", owner: 13, lon: 101.0, lat: -0.5, region: 8, factories: 2, terrain: 4 }, // 258
        ProvinceDef { name: "Ява", owner: 13, lon: 110.0, lat: -7.5, region: 8, factories: 3, terrain: 4 }, // 259
        ProvinceDef { name: "Борнео и Сулавеси", owner: 13, lon: 116.5, lat: 0.5, region: 8, factories: 2, terrain: 4 }, // 260
        ProvinceDef { name: "Новая Гвинея", owner: 13, lon: 140.0, lat: -5.5, region: 8, factories: 1, terrain: 4 }, // 261
        ProvinceDef { name: "Западная Австралия", owner: 4, lon: 121.5, lat: -25.0, region: 9, factories: 2, terrain: 3 }, // 262
        ProvinceDef { name: "Северная и Южная Австралия", owner: 4, lon: 135.0, lat: -23.0, region: 9, factories: 2, terrain: 3 }, // 263
        ProvinceDef { name: "Квинсленд", owner: 4, lon: 145.5, lat: -21.0, region: 9, factories: 2, terrain: 0 }, // 264
        ProvinceDef { name: "Новый Южный Уэльс и Виктория", owner: 4, lon: 146.5, lat: -34.5, region: 9, factories: 4, terrain: 0 }, // 265
        ProvinceDef { name: "Новая Зеландия", owner: 4, lon: 172.5, lat: -41.5, region: 10, factories: 2, terrain: 2 }, // 266
    ]
}

pub fn province_links() -> Vec<(usize, usize)> {
    vec![
        (0, 1), (0, 224), (1, 2), (1, 3), (2, 3), (2, 9), (2, 13), (3, 4),
        (3, 9), (3, 13), (3, 15), (4, 5), (4, 15), (4, 18), (5, 6), (5, 7),
        (5, 18), (5, 20), (6, 7), (6, 20), (6, 25), (6, 26), (7, 8), (7, 26),
        (8, 26), (8, 51), (9, 10), (9, 11), (9, 13), (10, 11), (10, 12), (10, 27),
        (10, 255), (10, 257), (11, 12), (11, 13), (11, 14), (12, 14), (12, 16), (12, 17),
        (12, 27), (13, 14), (13, 15), (14, 15), (14, 16), (15, 16), (15, 18), (16, 17),
        (16, 18), (16, 19), (16, 21), (17, 21), (17, 27), (17, 28), (18, 19), (18, 20),
        (19, 20), (19, 21), (19, 22), (20, 22), (20, 24), (20, 25), (21, 22), (21, 23),
        (22, 23), (22, 24), (23, 24), (24, 25), (25, 26), (25, 47), (27, 28), (28, 29),
        (29, 30), (30, 31), (31, 32), (32, 33), (32, 34), (32, 38), (33, 38), (33, 39),
        (34, 35), (34, 38), (35, 36), (35, 38), (36, 37), (36, 38), (36, 41), (36, 43),
        (36, 44), (37, 44), (37, 45), (37, 46), (38, 39), (38, 41), (39, 40), (39, 41),
        (40, 41), (40, 42), (41, 42), (41, 43), (42, 43), (43, 44), (43, 45), (44, 45),
        (45, 46), (47, 48), (47, 49), (47, 50), (47, 63), (47, 64), (47, 75), (48, 49),
        (48, 50), (48, 62), (49, 50), (49, 51), (49, 52), (49, 53), (50, 51), (50, 52),
        (51, 52), (51, 113), (52, 53), (54, 55), (54, 56), (55, 56), (55, 61), (56, 57),
        (56, 58), (56, 61), (57, 58), (57, 60), (57, 61), (58, 59), (58, 60), (58, 70),
        (59, 60), (59, 70), (59, 71), (60, 61), (61, 163), (62, 63), (62, 68), (63, 64),
        (63, 65), (63, 68), (64, 65), (64, 66), (64, 73), (65, 66), (65, 68), (65, 69),
        (65, 71), (66, 67), (66, 69), (66, 73), (66, 74), (67, 69), (67, 74), (67, 77),
        (67, 79), (67, 91), (68, 70), (68, 71), (69, 71), (69, 72), (69, 91), (70, 71),
        (71, 72), (72, 91), (72, 165), (73, 74), (73, 75), (74, 75), (74, 76), (74, 77),
        (74, 79), (75, 76), (76, 77), (76, 78), (77, 78), (77, 79), (77, 80), (78, 80),
        (78, 83), (78, 84), (79, 80), (79, 81), (79, 91), (80, 81), (80, 82), (80, 84),
        (81, 82), (81, 91), (81, 92), (81, 102), (82, 84), (82, 85), (82, 92), (82, 99),
        (82, 101), (82, 102), (82, 103), (83, 84), (83, 86), (83, 115), (84, 85), (84, 86),
        (85, 86), (85, 88), (85, 99), (86, 87), (86, 88), (87, 88), (87, 89), (87, 115),
        (88, 89), (88, 99), (88, 100), (88, 106), (88, 134), (89, 90), (89, 133), (89, 134),
        (90, 116), (90, 132), (90, 133), (90, 134), (91, 92), (91, 94), (92, 93), (92, 94),
        (92, 102), (93, 94), (93, 102), (93, 103), (94, 95), (95, 96), (95, 98), (96, 97),
        (97, 98), (97, 119), (98, 121), (98, 165), (99, 100), (99, 101), (99, 102), (99, 103),
        (100, 101), (100, 106), (100, 108), (101, 103), (101, 104), (101, 108), (101, 109), (102, 103),
        (103, 104), (104, 105), (104, 109), (105, 109), (105, 110), (105, 118), (105, 119), (105, 134),
        (106, 107), (106, 108), (106, 109), (106, 111), (106, 133), (106, 134), (107, 109), (107, 111),
        (107, 133), (107, 153), (108, 109), (108, 110), (109, 110), (109, 111), (110, 111), (110, 118),
        (110, 122), (111, 122), (111, 124), (111, 153), (111, 158), (112, 113), (112, 114), (112, 115),
        (112, 116), (114, 116), (114, 117), (114, 127), (115, 116), (116, 117), (116, 126), (117, 126),
        (117, 127), (118, 119), (118, 120), (118, 122), (119, 120), (119, 121), (119, 134), (120, 121),
        (120, 122), (120, 125), (121, 125), (121, 194), (122, 123), (122, 124), (122, 125), (123, 124),
        (123, 125), (124, 153), (124, 158), (125, 194), (126, 127), (126, 129), (126, 131), (127, 128),
        (127, 129), (128, 129), (128, 139), (128, 140), (129, 130), (129, 131), (129, 139), (130, 131),
        (130, 137), (130, 138), (130, 139), (131, 132), (131, 135), (131, 137), (132, 133), (132, 135),
        (133, 134), (133, 135), (133, 153), (135, 136), (135, 137), (135, 153), (136, 137), (136, 153),
        (136, 154), (137, 138), (137, 154), (137, 155), (138, 139), (138, 142), (138, 143), (138, 155),
        (139, 140), (139, 142), (139, 145), (140, 141), (140, 145), (141, 145), (141, 146), (141, 147),
        (141, 148), (142, 143), (142, 144), (142, 145), (143, 144), (143, 155), (143, 156), (144, 145),
        (144, 151), (144, 156), (144, 157), (144, 160), (145, 146), (145, 147), (145, 151), (146, 147),
        (146, 149), (146, 150), (146, 151), (147, 148), (147, 149), (148, 149), (148, 211), (148, 216),
        (149, 150), (149, 211), (150, 151), (150, 152), (150, 211), (151, 152), (151, 160), (152, 160),
        (152, 161), (152, 162), (152, 210), (152, 211), (153, 154), (153, 158), (154, 155), (154, 158),
        (155, 156), (155, 157), (155, 158), (155, 159), (156, 157), (157, 158), (157, 159), (157, 160),
        (157, 161), (158, 159), (159, 161), (160, 161), (161, 162), (161, 196), (161, 197), (161, 209),
        (162, 197), (162, 209), (162, 210), (163, 164), (163, 172), (163, 173), (164, 165), (164, 173),
        (164, 175), (165, 166), (165, 175), (166, 167), (166, 175), (167, 168), (167, 169), (167, 170),
        (167, 175), (168, 169), (168, 202), (168, 231), (169, 170), (169, 203), (170, 171), (170, 175),
        (170, 179), (171, 175), (171, 177), (171, 179), (171, 181), (171, 182), (171, 183), (172, 173),
        (172, 174), (173, 174), (173, 175), (174, 175), (174, 176), (174, 178), (175, 177), (175, 178),
        (177, 178), (177, 181), (178, 181), (178, 185), (179, 180), (179, 183), (179, 203), (180, 183),
        (180, 203), (181, 182), (181, 185), (182, 183), (182, 184), (182, 185), (182, 186), (182, 189),
        (183, 184), (184, 187), (184, 189), (185, 186), (186, 189), (186, 190), (187, 188), (187, 189),
        (187, 193), (188, 189), (188, 192), (188, 193), (189, 190), (189, 192), (190, 191), (190, 192),
        (191, 192), (194, 195), (195, 196), (195, 198), (196, 197), (196, 198), (197, 198), (197, 199),
        (197, 201), (197, 205), (197, 209), (198, 201), (199, 200), (199, 201), (199, 205), (200, 201),
        (200, 202), (200, 203), (200, 204), (200, 205), (200, 207), (201, 202), (202, 203), (203, 204),
        (204, 225), (205, 206), (205, 207), (205, 209), (205, 210), (206, 207), (206, 208), (206, 213),
        (207, 208), (208, 213), (208, 225), (209, 210), (210, 211), (210, 213), (211, 212), (211, 213),
        (211, 214), (211, 216), (212, 214), (212, 215), (212, 216), (212, 217), (212, 233), (213, 214),
        (213, 215), (213, 225), (213, 226), (214, 215), (215, 226), (215, 233), (216, 217), (216, 218),
        (217, 218), (217, 233), (218, 219), (218, 233), (218, 236), (219, 220), (219, 221), (219, 236),
        (220, 221), (220, 222), (220, 236), (220, 237), (220, 238), (221, 222), (221, 224), (222, 223),
        (222, 224), (222, 238), (223, 238), (223, 239), (223, 251), (223, 253), (223, 254), (225, 226),
        (225, 228), (226, 227), (226, 228), (226, 233), (226, 234), (227, 228), (227, 229), (227, 230),
        (227, 234), (228, 230), (229, 230), (229, 232), (229, 234), (229, 243), (229, 247), (230, 231),
        (232, 247), (232, 248), (232, 249), (232, 258), (233, 234), (233, 235), (233, 236), (234, 235),
        (234, 243), (235, 236), (235, 237), (235, 242), (235, 243), (236, 237), (237, 238), (237, 239),
        (237, 240), (237, 242), (238, 239), (239, 240), (239, 251), (240, 241), (240, 242), (241, 242),
        (241, 244), (241, 245), (242, 243), (242, 244), (243, 244), (243, 247), (244, 245), (244, 246),
        (244, 247), (245, 246), (246, 247), (246, 249), (246, 257), (247, 249), (248, 249), (248, 250),
        (249, 250), (250, 257), (250, 260), (251, 252), (251, 256), (252, 256), (253, 254), (254, 255),
        (255, 256), (256, 257), (257, 260), (258, 259), (259, 260), (259, 262), (260, 261), (261, 264),
        (262, 263), (263, 264), (263, 265), (264, 265), (265, 266),
    ]
}

pub fn historical_events() -> Vec<HistEventDef> {
    vec![
        HistEventDef { year: 1910, month: 5,  day: 31, title: "Образован Южно-Африканский Союз",              war: None },
        HistEventDef { year: 1910, month: 8,  day: 22, title: "Япония официально аннексировала Корею",        war: None },
        HistEventDef { year: 1910, month: 10, day: 5,  title: "Португальская революция: свержение монархии",  war: None },
        HistEventDef { year: 1910, month: 11, day: 20, title: "Началась Мексиканская революция",              war: None },
        HistEventDef { year: 1911, month: 9,  day: 29, title: "Итало-турецкая война за Ливию!",               war: Some((6, 5)) },
        HistEventDef { year: 1911, month: 10, day: 10, title: "Синьхайская революция в Империи Цин",          war: None },
        HistEventDef { year: 1912, month: 10, day: 8,  title: "Балканская война: Балканы против Османов!",    war: Some((15, 5)) },
        HistEventDef { year: 1914, month: 6,  day: 28, title: "Сараевское убийство! Европа на грани войны",   war: None },
        HistEventDef { year: 1914, month: 7,  day: 28, title: "ВЕЛИКАЯ ВОЙНА: Австро-Венгрия против Сербии!", war: Some((2, 15)) },
        HistEventDef { year: 1914, month: 8,  day: 1,  title: "Германия объявила войну Российской империи!",  war: Some((1, 0)) },
        HistEventDef { year: 1914, month: 8,  day: 3,  title: "Германия объявила войну Франции!",             war: Some((1, 3)) },
    ]
}
