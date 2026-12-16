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
        CountryDef { tag: "РУС", name: "Российская империя", color: [60, 128, 72], manpower: 1300.0, treasury: 360.0 }, // 0
        CountryDef { tag: "ГЕР", name: "Германская империя", color: [108, 114, 120], manpower: 780.0, treasury: 420.0 }, // 1
        CountryDef { tag: "АВВ", name: "Австро-Венгрия", color: [214, 198, 146], manpower: 580.0, treasury: 280.0 }, // 2
        CountryDef { tag: "ФРА", name: "Французская республика", color: [66, 112, 196], manpower: 600.0, treasury: 360.0 }, // 3
        CountryDef { tag: "БРИ", name: "Британская империя", color: [194, 68, 78], manpower: 850.0, treasury: 520.0 }, // 4
        CountryDef { tag: "ОСМ", name: "Османская империя", color: [134, 166, 102], manpower: 400.0, treasury: 200.0 }, // 5
        CountryDef { tag: "ИТА", name: "Королевство Италия", color: [86, 168, 92], manpower: 420.0, treasury: 240.0 }, // 6
        CountryDef { tag: "США", name: "США", color: [74, 134, 186], manpower: 940.0, treasury: 560.0 }, // 7
        CountryDef { tag: "ЯПО", name: "Японская империя", color: [208, 96, 84], manpower: 500.0, treasury: 290.0 }, // 8
        CountryDef { tag: "ЦИН", name: "Империя Цин", color: [218, 184, 62], manpower: 1350.0, treasury: 230.0 }, // 9
        CountryDef { tag: "ИСП", name: "Королевство Испания", color: [212, 168, 72], manpower: 230.0, treasury: 140.0 }, // 10
        CountryDef { tag: "ПОР", name: "Португалия", color: [56, 134, 114], manpower: 150.0, treasury: 120.0 }, // 11
        CountryDef { tag: "БЕЛ", name: "Бельгия", color: [188, 166, 78], manpower: 160.0, treasury: 170.0 }, // 12
        CountryDef { tag: "НИД", name: "Нидерланды", color: [222, 132, 54], manpower: 170.0, treasury: 185.0 }, // 13
        CountryDef { tag: "ШВЕ", name: "Швеция", color: [78, 146, 198], manpower: 160.0, treasury: 150.0 }, // 14
        CountryDef { tag: "СЕР", name: "Сербия и Балканы", color: [152, 92, 132], manpower: 210.0, treasury: 130.0 }, // 15
        CountryDef { tag: "ПЕР", name: "Персия", color: [104, 164, 162], manpower: 190.0, treasury: 115.0 }, // 16
        CountryDef { tag: "ЭФИ", name: "Абиссиния", color: [118, 138, 72], manpower: 170.0, treasury: 100.0 }, // 17
        CountryDef { tag: "МЕК", name: "Мексика", color: [68, 142, 92], manpower: 260.0, treasury: 140.0 }, // 18
        CountryDef { tag: "БРА", name: "Бразилия", color: [64, 164, 96], manpower: 360.0, treasury: 185.0 }, // 19
        CountryDef { tag: "АРГ", name: "Аргентина", color: [118, 178, 214], manpower: 230.0, treasury: 165.0 }, // 20
        CountryDef { tag: "КОЛ", name: "Колумбия", color: [218, 176, 66], manpower: 160.0, treasury: 115.0 }, // 21
        CountryDef { tag: "СИА", name: "Сиам", color: [118, 108, 178], manpower: 150.0, treasury: 110.0 }, // 22
        CountryDef { tag: "НОР", name: "Норвегия", color: [176, 84, 108], manpower: 130.0, treasury: 135.0 }, // 23
        CountryDef { tag: "ВЕН", name: "Венесуэла", color: [172, 92, 118], manpower: 145.0, treasury: 110.0 }, // 24
        CountryDef { tag: "ПРУ", name: "Перу", color: [196, 112, 76], manpower: 165.0, treasury: 115.0 }, // 25
        CountryDef { tag: "ЧИЛ", name: "Чили", color: [184, 76, 98], manpower: 155.0, treasury: 120.0 }, // 26
        CountryDef { tag: "БОЛ", name: "Боливия", color: [154, 168, 74], manpower: 135.0, treasury: 100.0 }, // 27
        CountryDef { tag: "ЭКВ", name: "Эквадор", color: [214, 148, 84], manpower: 115.0, treasury: 95.0 }, // 28
        CountryDef { tag: "ПАР", name: "Парагвай", color: [84, 152, 148], manpower: 110.0, treasury: 90.0 }, // 29
        CountryDef { tag: "УРУ", name: "Уругвай", color: [96, 148, 204], manpower: 110.0, treasury: 100.0 }, // 30
        CountryDef { tag: "КУБ", name: "Куба и Антилы", color: [72, 162, 176], manpower: 120.0, treasury: 100.0 }, // 31
        CountryDef { tag: "АФГ", name: "Афганистан", color: [136, 118, 92], manpower: 145.0, treasury: 95.0 }, // 32
        CountryDef { tag: "ЛИБ", name: "Либерия", color: [168, 124, 158], manpower: 100.0, treasury: 85.0 }, // 33
        CountryDef { tag: "ЦАМ", name: "Центральная Америка", color: [94, 174, 138], manpower: 130.0, treasury: 95.0 }, // 34
        CountryDef { tag: "ДАН", name: "Дания", color: [198, 88, 98], manpower: 120.0, treasury: 130.0 }, // 35
        CountryDef { tag: "ОМА", name: "Оман и Маскат", color: [164, 142, 106], manpower: 105.0, treasury: 85.0 }, // 36
        CountryDef { tag: "НЕП", name: "Непал и Бутан", color: [178, 116, 132], manpower: 110.0, treasury: 85.0 }, // 37
    ]
}

pub fn provinces_1910() -> Vec<ProvinceDef> {
    vec![
        ProvinceDef { name: "Южная Аляска и Анкоридж", owner: 7, lon: -148.0, lat: 61.5, region: 0, factories: 1, terrain: 2 }, // 0
        ProvinceDef { name: "Северная Аляска и Ном", owner: 7, lon: -158.0, lat: 66.5, region: 0, factories: 1, terrain: 2 }, // 1
        ProvinceDef { name: "Юкон", owner: 4, lon: -135.0, lat: 63.0, region: 0, factories: 1, terrain: 2 }, // 2
        ProvinceDef { name: "Северо-Западные территории", owner: 4, lon: -120.0, lat: 63.5, region: 0, factories: 1, terrain: 1 }, // 3
        ProvinceDef { name: "Британская Колумбия", owner: 4, lon: -123.0, lat: 54.0, region: 0, factories: 2, terrain: 2 }, // 4
        ProvinceDef { name: "Альберта", owner: 4, lon: -114.5, lat: 54.0, region: 0, factories: 2, terrain: 0 }, // 5
        ProvinceDef { name: "Саскачеван", owner: 4, lon: -106.0, lat: 53.5, region: 0, factories: 2, terrain: 0 }, // 6
        ProvinceDef { name: "Манитоба", owner: 4, lon: -97.5, lat: 54.0, region: 0, factories: 2, terrain: 0 }, // 7
        ProvinceDef { name: "Северное Онтарио", owner: 4, lon: -86.5, lat: 50.5, region: 0, factories: 2, terrain: 1 }, // 8
        ProvinceDef { name: "Южное Онтарио и Торонто", owner: 4, lon: -79.5, lat: 44.8, region: 0, factories: 4, terrain: 0 }, // 9
        ProvinceDef { name: "Западный Квебек и Монреаль", owner: 4, lon: -74.0, lat: 48.2, region: 0, factories: 4, terrain: 1 }, // 10
        ProvinceDef { name: "Восточный Квебек", owner: 4, lon: -68.0, lat: 51.5, region: 0, factories: 2, terrain: 1 }, // 11
        ProvinceDef { name: "Лабрадор", owner: 4, lon: -61.5, lat: 54.5, region: 0, factories: 1, terrain: 1 }, // 12
        ProvinceDef { name: "Ньюфаундленд и Приморье", owner: 4, lon: -61.0, lat: 47.5, region: 0, factories: 2, terrain: 1 }, // 13
        ProvinceDef { name: "Вашингтон", owner: 7, lon: -120.5, lat: 47.2, region: 0, factories: 3, terrain: 2 }, // 14
        ProvinceDef { name: "Орегон", owner: 7, lon: -120.5, lat: 43.8, region: 0, factories: 2, terrain: 2 }, // 15
        ProvinceDef { name: "Северная Калифорния", owner: 7, lon: -121.0, lat: 38.5, region: 0, factories: 4, terrain: 2 }, // 16
        ProvinceDef { name: "Южная Калифорния", owner: 7, lon: -117.5, lat: 34.2, region: 0, factories: 4, terrain: 0 }, // 17
        ProvinceDef { name: "Невада", owner: 7, lon: -116.5, lat: 39.5, region: 0, factories: 2, terrain: 3 }, // 18
        ProvinceDef { name: "Айдахо", owner: 7, lon: -114.5, lat: 44.5, region: 0, factories: 2, terrain: 2 }, // 19
        ProvinceDef { name: "Монтана", owner: 7, lon: -109.5, lat: 47.0, region: 0, factories: 2, terrain: 2 }, // 20
        ProvinceDef { name: "Вайоминг", owner: 7, lon: -107.5, lat: 43.0, region: 0, factories: 2, terrain: 2 }, // 21
        ProvinceDef { name: "Юта", owner: 7, lon: -111.5, lat: 39.2, region: 0, factories: 2, terrain: 3 }, // 22
        ProvinceDef { name: "Аризона", owner: 7, lon: -111.5, lat: 34.2, region: 0, factories: 2, terrain: 3 }, // 23
        ProvinceDef { name: "Нью-Мексико", owner: 7, lon: -106.0, lat: 34.5, region: 0, factories: 2, terrain: 3 }, // 24
        ProvinceDef { name: "Колорадо", owner: 7, lon: -105.5, lat: 39.0, region: 0, factories: 3, terrain: 2 }, // 25
        ProvinceDef { name: "Северная Дакота", owner: 7, lon: -100.2, lat: 47.2, region: 0, factories: 2, terrain: 0 }, // 26
        ProvinceDef { name: "Южная Дакота", owner: 7, lon: -100.2, lat: 44.2, region: 0, factories: 2, terrain: 0 }, // 27
        ProvinceDef { name: "Небраска", owner: 7, lon: -99.5, lat: 41.4, region: 0, factories: 2, terrain: 0 }, // 28
        ProvinceDef { name: "Канзас", owner: 7, lon: -98.0, lat: 38.4, region: 0, factories: 2, terrain: 0 }, // 29
        ProvinceDef { name: "Оклахома", owner: 7, lon: -97.5, lat: 35.4, region: 0, factories: 2, terrain: 0 }, // 30
        ProvinceDef { name: "Западный Техас и Эль-Пасо", owner: 7, lon: -102.5, lat: 31.5, region: 0, factories: 2, terrain: 3 }, // 31
        ProvinceDef { name: "Северный Техас и Даллас", owner: 7, lon: -97.5, lat: 32.5, region: 0, factories: 3, terrain: 0 }, // 32
        ProvinceDef { name: "Южный Техас и Хьюстон", owner: 7, lon: -97.8, lat: 29.0, region: 0, factories: 4, terrain: 0 }, // 33
        ProvinceDef { name: "Миннесота", owner: 7, lon: -94.2, lat: 46.0, region: 0, factories: 3, terrain: 1 }, // 34
        ProvinceDef { name: "Айова", owner: 7, lon: -93.5, lat: 41.8, region: 0, factories: 3, terrain: 0 }, // 35
        ProvinceDef { name: "Миссури", owner: 7, lon: -92.5, lat: 38.2, region: 0, factories: 4, terrain: 0 }, // 36
        ProvinceDef { name: "Арканзас", owner: 7, lon: -92.4, lat: 34.6, region: 0, factories: 2, terrain: 1 }, // 37
        ProvinceDef { name: "Луизиана и Новый Орлеан", owner: 7, lon: -91.8, lat: 30.8, region: 0, factories: 3, terrain: 1 }, // 38
        ProvinceDef { name: "Висконсин", owner: 7, lon: -89.5, lat: 44.5, region: 0, factories: 3, terrain: 1 }, // 39
        ProvinceDef { name: "Иллинойс и Чикаго", owner: 7, lon: -89.0, lat: 40.2, region: 0, factories: 6, terrain: 0 }, // 40
        ProvinceDef { name: "Мичиган", owner: 7, lon: -84.8, lat: 43.5, region: 0, factories: 4, terrain: 1 }, // 41
        ProvinceDef { name: "Индиана", owner: 7, lon: -86.0, lat: 39.8, region: 0, factories: 4, terrain: 0 }, // 42
        ProvinceDef { name: "Огайо", owner: 7, lon: -82.6, lat: 40.4, region: 0, factories: 5, terrain: 0 }, // 43
        ProvinceDef { name: "Кентукки", owner: 7, lon: -85.0, lat: 37.6, region: 0, factories: 3, terrain: 1 }, // 44
        ProvinceDef { name: "Теннесси", owner: 7, lon: -86.0, lat: 35.6, region: 0, factories: 3, terrain: 1 }, // 45
        ProvinceDef { name: "Миссисипи", owner: 7, lon: -89.5, lat: 32.6, region: 0, factories: 2, terrain: 1 }, // 46
        ProvinceDef { name: "Алабама", owner: 7, lon: -86.8, lat: 32.6, region: 0, factories: 3, terrain: 1 }, // 47
        ProvinceDef { name: "Флорида", owner: 7, lon: -81.6, lat: 28.2, region: 0, factories: 2, terrain: 4 }, // 48
        ProvinceDef { name: "Джорджия", owner: 7, lon: -83.4, lat: 32.6, region: 0, factories: 3, terrain: 1 }, // 49
        ProvinceDef { name: "Северная и Южная Каролина", owner: 7, lon: -80.2, lat: 34.8, region: 0, factories: 4, terrain: 1 }, // 50
        ProvinceDef { name: "Вирджиния и Мэриленд", owner: 7, lon: -78.2, lat: 37.8, region: 0, factories: 4, terrain: 1 }, // 51
        ProvinceDef { name: "Пенсильвания", owner: 7, lon: -77.6, lat: 40.8, region: 0, factories: 6, terrain: 1 }, // 52
        ProvinceDef { name: "Нью-Йорк и Нью-Джерси", owner: 7, lon: -75.2, lat: 42.4, region: 0, factories: 8, terrain: 0 }, // 53
        ProvinceDef { name: "Новая Англия и Бостон", owner: 7, lon: -71.4, lat: 42.6, region: 0, factories: 5, terrain: 1 }, // 54
        ProvinceDef { name: "Мэн", owner: 7, lon: -69.2, lat: 45.2, region: 0, factories: 2, terrain: 1 }, // 55
        ProvinceDef { name: "Нижняя Калифорния", owner: 18, lon: -113.5, lat: 28.0, region: 0, factories: 1, terrain: 3 }, // 56
        ProvinceDef { name: "Сонора", owner: 18, lon: -110.2, lat: 29.0, region: 0, factories: 2, terrain: 3 }, // 57
        ProvinceDef { name: "Чиуауа", owner: 18, lon: -106.0, lat: 28.2, region: 0, factories: 2, terrain: 3 }, // 58
        ProvinceDef { name: "Коауила и Нуэво-Леон", owner: 18, lon: -101.2, lat: 26.5, region: 0, factories: 2, terrain: 3 }, // 59
        ProvinceDef { name: "Синалоа и Дуранго", owner: 18, lon: -105.5, lat: 24.2, region: 0, factories: 2, terrain: 2 }, // 60
        ProvinceDef { name: "Тамаулипас", owner: 18, lon: -98.5, lat: 23.5, region: 0, factories: 2, terrain: 0 }, // 61
        ProvinceDef { name: "Халиско и Гвадалахара", owner: 18, lon: -102.5, lat: 20.5, region: 0, factories: 2, terrain: 2 }, // 62
        ProvinceDef { name: "Центральная Мексика и Мехико", owner: 18, lon: -98.8, lat: 19.5, region: 0, factories: 4, terrain: 2 }, // 63
        ProvinceDef { name: "Веракрус и Оахака", owner: 18, lon: -95.5, lat: 17.5, region: 0, factories: 2, terrain: 4 }, // 64
        ProvinceDef { name: "Юкатан и Чьяпас", owner: 18, lon: -90.0, lat: 19.2, region: 0, factories: 2, terrain: 4 }, // 65
        ProvinceDef { name: "Гватемала и Сальвадор", owner: 34, lon: -90.2, lat: 15.2, region: 0, factories: 2, terrain: 4 }, // 66
        ProvinceDef { name: "Гондурас и Никарагуа", owner: 34, lon: -85.5, lat: 13.5, region: 0, factories: 2, terrain: 4 }, // 67
        ProvinceDef { name: "Коста-Рика и Панама", owner: 34, lon: -83.5, lat: 9.6, region: 0, factories: 1, terrain: 4 }, // 68
        ProvinceDef { name: "Панамский канал", owner: 7, lon: -79.5, lat: 9.0, region: 0, factories: 2, terrain: 4 }, // 69
        ProvinceDef { name: "Западная Куба и Гавана", owner: 31, lon: -81.8, lat: 22.2, region: 0, factories: 2, terrain: 0 }, // 70
        ProvinceDef { name: "Восточная Куба и Сантьяго", owner: 31, lon: -76.5, lat: 20.4, region: 0, factories: 2, terrain: 2 }, // 71
        ProvinceDef { name: "Гаити и Санто-Доминго", owner: 31, lon: -71.5, lat: 19.0, region: 0, factories: 2, terrain: 2 }, // 72
        ProvinceDef { name: "Картахена и Карибский берег", owner: 21, lon: -74.5, lat: 9.5, region: 1, factories: 2, terrain: 4 }, // 73
        ProvinceDef { name: "Антиокия и Медельин", owner: 21, lon: -75.5, lat: 6.2, region: 1, factories: 2, terrain: 2 }, // 74
        ProvinceDef { name: "Богота и Кундинамарка", owner: 21, lon: -73.2, lat: 4.8, region: 1, factories: 3, terrain: 2 }, // 75
        ProvinceDef { name: "Колумбийские Льянос", owner: 21, lon: -70.2, lat: 4.5, region: 1, factories: 1, terrain: 0 }, // 76
        ProvinceDef { name: "Каука и Пасто", owner: 21, lon: -76.5, lat: 2.2, region: 1, factories: 1, terrain: 2 }, // 77
        ProvinceDef { name: "Колумбийская Амазония", owner: 21, lon: -72.5, lat: 0.2, region: 1, factories: 1, terrain: 4 }, // 78
        ProvinceDef { name: "Маракайбо и Сулия", owner: 24, lon: -70.5, lat: 9.5, region: 1, factories: 2, terrain: 0 }, // 79
        ProvinceDef { name: "Каракас и Миранда", owner: 24, lon: -66.2, lat: 9.5, region: 1, factories: 3, terrain: 2 }, // 80
        ProvinceDef { name: "Венесуэльские Льянос", owner: 24, lon: -67.5, lat: 6.8, region: 1, factories: 1, terrain: 0 }, // 81
        ProvinceDef { name: "Боливар и Ориноко", owner: 24, lon: -62.8, lat: 6.0, region: 1, factories: 1, terrain: 4 }, // 82
        ProvinceDef { name: "Британская Гвиана", owner: 4, lon: -59.2, lat: 5.0, region: 1, factories: 1, terrain: 4 }, // 83
        ProvinceDef { name: "Суринам", owner: 13, lon: -55.8, lat: 4.5, region: 1, factories: 1, terrain: 4 }, // 84
        ProvinceDef { name: "Французская Гвиана", owner: 3, lon: -52.8, lat: 4.0, region: 1, factories: 1, terrain: 4 }, // 85
        ProvinceDef { name: "Кито и Сьерра", owner: 28, lon: -77.8, lat: -0.6, region: 1, factories: 2, terrain: 2 }, // 86
        ProvinceDef { name: "Гуаякиль и Коста", owner: 28, lon: -79.8, lat: -2.2, region: 1, factories: 2, terrain: 4 }, // 87
        ProvinceDef { name: "Эквадорский Орьенте", owner: 28, lon: -76.2, lat: -2.2, region: 1, factories: 1, terrain: 4 }, // 88
        ProvinceDef { name: "Лорето и Икитос", owner: 25, lon: -74.5, lat: -4.8, region: 1, factories: 1, terrain: 4 }, // 89
        ProvinceDef { name: "Трухильо и Кахамарка", owner: 25, lon: -78.2, lat: -7.2, region: 1, factories: 2, terrain: 2 }, // 90
        ProvinceDef { name: "Лима и Центральное Перу", owner: 25, lon: -75.5, lat: -11.5, region: 1, factories: 3, terrain: 2 }, // 91
        ProvinceDef { name: "Куско и Апуримак", owner: 25, lon: -71.8, lat: -13.5, region: 1, factories: 2, terrain: 2 }, // 92
        ProvinceDef { name: "Арекипа и Южное Перу", owner: 25, lon: -72.2, lat: -16.2, region: 1, factories: 2, terrain: 2 }, // 93
        ProvinceDef { name: "Ла-Пас и Бени", owner: 27, lon: -67.2, lat: -14.2, region: 1, factories: 2, terrain: 2 }, // 94
        ProvinceDef { name: "Кочабамба и Оруро", owner: 27, lon: -66.5, lat: -18.0, region: 1, factories: 2, terrain: 2 }, // 95
        ProvinceDef { name: "Санта-Крус", owner: 27, lon: -61.5, lat: -17.5, region: 1, factories: 2, terrain: 1 }, // 96
        ProvinceDef { name: "Потоси и Тариха", owner: 27, lon: -64.5, lat: -21.0, region: 1, factories: 1, terrain: 2 }, // 97
        ProvinceDef { name: "Тарапака и Арика", owner: 26, lon: -69.8, lat: -19.8, region: 1, factories: 2, terrain: 3 }, // 98
        ProvinceDef { name: "Антофагаста и Атакама", owner: 26, lon: -70.0, lat: -25.5, region: 1, factories: 2, terrain: 3 }, // 99
        ProvinceDef { name: "Сантьяго и Вальпараисо", owner: 26, lon: -71.0, lat: -33.0, region: 1, factories: 3, terrain: 2 }, // 100
        ProvinceDef { name: "Консепсьон и Вальдивия", owner: 26, lon: -72.2, lat: -38.5, region: 1, factories: 2, terrain: 2 }, // 101
        ProvinceDef { name: "Патагонское Чили", owner: 26, lon: -73.0, lat: -45.5, region: 1, factories: 1, terrain: 2 }, // 102
        ProvinceDef { name: "Асунсьон и Восточный Парагвай", owner: 29, lon: -56.5, lat: -25.2, region: 1, factories: 2, terrain: 1 }, // 103
        ProvinceDef { name: "Парагвайский Чако", owner: 29, lon: -59.5, lat: -22.2, region: 1, factories: 1, terrain: 1 }, // 104
        ProvinceDef { name: "Монтевидео и Уругвай", owner: 30, lon: -55.8, lat: -33.0, region: 1, factories: 2, terrain: 0 }, // 105
        ProvinceDef { name: "Жужуй и Сальта", owner: 20, lon: -65.5, lat: -24.5, region: 1, factories: 2, terrain: 2 }, // 106
        ProvinceDef { name: "Тукуман и Сантьяго", owner: 20, lon: -63.5, lat: -27.5, region: 1, factories: 2, terrain: 0 }, // 107
        ProvinceDef { name: "Кордова", owner: 20, lon: -64.0, lat: -31.5, region: 1, factories: 3, terrain: 0 }, // 108
        ProvinceDef { name: "Междуречье и Санта-Фе", owner: 20, lon: -59.5, lat: -30.5, region: 1, factories: 3, terrain: 0 }, // 109
        ProvinceDef { name: "Мендоса и Куйо", owner: 20, lon: -67.8, lat: -33.5, region: 1, factories: 2, terrain: 2 }, // 110
        ProvinceDef { name: "Буэнос-Айрес", owner: 20, lon: -59.8, lat: -36.5, region: 1, factories: 5, terrain: 0 }, // 111
        ProvinceDef { name: "Ла-Пампа", owner: 20, lon: -64.5, lat: -37.2, region: 1, factories: 2, terrain: 0 }, // 112
        ProvinceDef { name: "Неукен и Рио-Негро", owner: 20, lon: -66.5, lat: -40.5, region: 1, factories: 1, terrain: 0 }, // 113
        ProvinceDef { name: "Чубут", owner: 20, lon: -67.5, lat: -44.5, region: 1, factories: 1, terrain: 0 }, // 114
        ProvinceDef { name: "Санта-Крус и Огненная Земля", owner: 20, lon: -69.5, lat: -50.2, region: 1, factories: 1, terrain: 2 }, // 115
        ProvinceDef { name: "Амазонас и Манаус", owner: 19, lon: -64.0, lat: -3.5, region: 1, factories: 2, terrain: 4 }, // 116
        ProvinceDef { name: "Риу-Бранку и Сев. Амазония", owner: 19, lon: -60.5, lat: 0.5, region: 1, factories: 1, terrain: 4 }, // 117
        ProvinceDef { name: "Акри и Рондония", owner: 19, lon: -64.5, lat: -9.8, region: 1, factories: 1, terrain: 4 }, // 118
        ProvinceDef { name: "Пара и Белен", owner: 19, lon: -51.5, lat: -4.5, region: 1, factories: 2, terrain: 4 }, // 119
        ProvinceDef { name: "Мараньян и Пиауи", owner: 19, lon: -44.0, lat: -6.5, region: 1, factories: 2, terrain: 1 }, // 120
        ProvinceDef { name: "Сеара и Риу-Гранди-ду-Норти", owner: 19, lon: -38.5, lat: -5.5, region: 1, factories: 2, terrain: 1 }, // 121
        ProvinceDef { name: "Пернамбуку и Алагоас", owner: 19, lon: -37.5, lat: -9.0, region: 1, factories: 2, terrain: 1 }, // 122
        ProvinceDef { name: "Баия и Салвадор", owner: 19, lon: -41.5, lat: -13.2, region: 1, factories: 3, terrain: 1 }, // 123
        ProvinceDef { name: "Мату-Гросу", owner: 19, lon: -55.5, lat: -14.5, region: 1, factories: 1, terrain: 1 }, // 124
        ProvinceDef { name: "Гояс и Токантинс", owner: 19, lon: -48.5, lat: -13.5, region: 1, factories: 2, terrain: 1 }, // 125
        ProvinceDef { name: "Минас-Жерайс", owner: 19, lon: -44.5, lat: -19.0, region: 1, factories: 3, terrain: 1 }, // 126
        ProvinceDef { name: "Рио-де-Жанейро и Сан-Паулу", owner: 19, lon: -46.5, lat: -23.0, region: 1, factories: 5, terrain: 1 }, // 127
        ProvinceDef { name: "Парана", owner: 19, lon: -51.5, lat: -25.0, region: 1, factories: 2, terrain: 0 }, // 128
        ProvinceDef { name: "Санта-Катарина и Риу-Гранди", owner: 19, lon: -52.5, lat: -29.0, region: 1, factories: 3, terrain: 0 }, // 129
        ProvinceDef { name: "Южная Англия и Лондон", owner: 4, lon: -0.6, lat: 51.3, region: 3, factories: 7, terrain: 0 }, // 130
        ProvinceDef { name: "Уэссекс и Корнуолл", owner: 4, lon: -3.4, lat: 50.9, region: 3, factories: 3, terrain: 0 }, // 131
        ProvinceDef { name: "Уэльс", owner: 4, lon: -3.8, lat: 52.4, region: 3, factories: 3, terrain: 2 }, // 132
        ProvinceDef { name: "Мидлендс и Йоркшир", owner: 4, lon: -1.6, lat: 53.6, region: 3, factories: 6, terrain: 0 }, // 133
        ProvinceDef { name: "Шотландия и Эдинбург", owner: 4, lon: -3.8, lat: 56.6, region: 3, factories: 4, terrain: 2 }, // 134
        ProvinceDef { name: "Ольстер и Белфаст", owner: 4, lon: -6.8, lat: 54.6, region: 3, factories: 3, terrain: 0 }, // 135
        ProvinceDef { name: "Южная Ирландия и Дублин", owner: 4, lon: -8.2, lat: 52.6, region: 3, factories: 2, terrain: 0 }, // 136
        ProvinceDef { name: "Северная Португалия и Порту", owner: 11, lon: -8.0, lat: 41.2, region: 2, factories: 2, terrain: 2 }, // 137
        ProvinceDef { name: "Южная Португалия и Лиссабон", owner: 11, lon: -8.3, lat: 38.2, region: 2, factories: 2, terrain: 0 }, // 138
        ProvinceDef { name: "Галисия и Леон", owner: 10, lon: -6.5, lat: 42.3, region: 2, factories: 2, terrain: 2 }, // 139
        ProvinceDef { name: "Кастилия и Мадрид", owner: 10, lon: -3.8, lat: 40.4, region: 2, factories: 4, terrain: 2 }, // 140
        ProvinceDef { name: "Страна Басков и Наварра", owner: 10, lon: -2.0, lat: 42.6, region: 2, factories: 3, terrain: 2 }, // 141
        ProvinceDef { name: "Каталония и Арагон", owner: 10, lon: 0.5, lat: 41.5, region: 2, factories: 4, terrain: 2 }, // 142
        ProvinceDef { name: "Валенсия и Мурсия", owner: 10, lon: -1.0, lat: 38.8, region: 2, factories: 2, terrain: 0 }, // 143
        ProvinceDef { name: "Андалусия и Севилья", owner: 10, lon: -4.8, lat: 37.4, region: 2, factories: 3, terrain: 0 }, // 144
        ProvinceDef { name: "Бретань", owner: 3, lon: -3.0, lat: 48.0, region: 2, factories: 2, terrain: 0 }, // 145
        ProvinceDef { name: "Нормандия", owner: 3, lon: -0.4, lat: 49.1, region: 2, factories: 3, terrain: 0 }, // 146
        ProvinceDef { name: "Пикардия и Лилль", owner: 3, lon: 2.6, lat: 50.1, region: 2, factories: 5, terrain: 0 }, // 147
        ProvinceDef { name: "Париж и Иль-де-Франс", owner: 3, lon: 2.3, lat: 48.6, region: 2, factories: 6, terrain: 0 }, // 148
        ProvinceDef { name: "Шампань и Арденны", owner: 3, lon: 4.4, lat: 49.1, region: 2, factories: 4, terrain: 0 }, // 149
        ProvinceDef { name: "Лотарингия и Верден", owner: 3, lon: 6.0, lat: 48.4, region: 2, factories: 5, terrain: 1 }, // 150
        ProvinceDef { name: "Луара и Пуату", owner: 3, lon: -0.5, lat: 46.8, region: 2, factories: 3, terrain: 0 }, // 151
        ProvinceDef { name: "Бургундия и Франш-Конте", owner: 3, lon: 5.0, lat: 46.8, region: 2, factories: 4, terrain: 1 }, // 152
        ProvinceDef { name: "Аквитания и Бордо", owner: 3, lon: -0.4, lat: 44.4, region: 2, factories: 3, terrain: 0 }, // 153
        ProvinceDef { name: "Овернь и Лангедок", owner: 3, lon: 2.6, lat: 44.2, region: 2, factories: 3, terrain: 2 }, // 154
        ProvinceDef { name: "Лион и Прованс", owner: 3, lon: 5.6, lat: 44.3, region: 2, factories: 4, terrain: 2 }, // 155
        ProvinceDef { name: "Фландрия и Брюссель", owner: 12, lon: 3.6, lat: 50.9, region: 2, factories: 4, terrain: 0 }, // 156
        ProvinceDef { name: "Валлония и Льеж", owner: 12, lon: 5.2, lat: 50.1, region: 2, factories: 4, terrain: 1 }, // 157
        ProvinceDef { name: "Голландия и Амстердам", owner: 13, lon: 4.6, lat: 52.0, region: 2, factories: 4, terrain: 0 }, // 158
        ProvinceDef { name: "Фрисландия и Гелдерланд", owner: 13, lon: 6.1, lat: 52.7, region: 2, factories: 3, terrain: 0 }, // 159
        ProvinceDef { name: "Ютландия и Копенгаген", owner: 35, lon: 9.5, lat: 56.2, region: 2, factories: 3, terrain: 0 }, // 160
        ProvinceDef { name: "Рейнланд и Кёльн", owner: 1, lon: 6.8, lat: 50.6, region: 2, factories: 7, terrain: 1 }, // 161
        ProvinceDef { name: "Вестфалия и Рур", owner: 1, lon: 7.8, lat: 51.8, region: 2, factories: 7, terrain: 0 }, // 162
        ProvinceDef { name: "Эльзас-Лотарингия", owner: 1, lon: 7.3, lat: 48.5, region: 2, factories: 5, terrain: 1 }, // 163
        ProvinceDef { name: "Гессен и Франкония", owner: 1, lon: 9.4, lat: 50.2, region: 2, factories: 5, terrain: 1 }, // 164
        ProvinceDef { name: "Баден и Вюртемберг", owner: 1, lon: 9.0, lat: 48.5, region: 2, factories: 5, terrain: 1 }, // 165
        ProvinceDef { name: "Бавария и Мюнхен", owner: 1, lon: 11.6, lat: 48.6, region: 2, factories: 6, terrain: 1 }, // 166
        ProvinceDef { name: "Ганновер и Шлезвиг", owner: 1, lon: 9.6, lat: 53.6, region: 2, factories: 5, terrain: 0 }, // 167
        ProvinceDef { name: "Тюрингия и Магдебург", owner: 1, lon: 11.4, lat: 51.7, region: 2, factories: 5, terrain: 0 }, // 168
        ProvinceDef { name: "Саксония и Дрезден", owner: 1, lon: 13.4, lat: 51.0, region: 2, factories: 6, terrain: 1 }, // 169
        ProvinceDef { name: "Берлин и Бранденбург", owner: 1, lon: 13.4, lat: 52.6, region: 2, factories: 7, terrain: 0 }, // 170
        ProvinceDef { name: "Померания и Штеттин", owner: 1, lon: 15.2, lat: 53.8, region: 2, factories: 4, terrain: 0 }, // 171
        ProvinceDef { name: "Силезия и Бреслау", owner: 1, lon: 17.0, lat: 51.1, region: 2, factories: 6, terrain: 0 }, // 172
        ProvinceDef { name: "Позен и Западная Пруссия", owner: 1, lon: 17.6, lat: 53.0, region: 2, factories: 4, terrain: 0 }, // 173
        ProvinceDef { name: "Восточная Пруссия", owner: 1, lon: 20.8, lat: 54.4, region: 2, factories: 4, terrain: 1 }, // 174
        ProvinceDef { name: "Пьемонт и Турин", owner: 6, lon: 7.8, lat: 45.0, region: 2, factories: 4, terrain: 2 }, // 175
        ProvinceDef { name: "Ломбардия и Милан", owner: 6, lon: 9.6, lat: 45.5, region: 2, factories: 6, terrain: 2 }, // 176
        ProvinceDef { name: "Венеция и Венето", owner: 6, lon: 11.8, lat: 45.5, region: 2, factories: 4, terrain: 0 }, // 177
        ProvinceDef { name: "Эмилия и Тоскана", owner: 6, lon: 11.2, lat: 43.8, region: 2, factories: 4, terrain: 0 }, // 178
        ProvinceDef { name: "Лацио и Рим", owner: 6, lon: 12.8, lat: 42.0, region: 2, factories: 4, terrain: 2 }, // 179
        ProvinceDef { name: "Кампания и Неаполь", owner: 6, lon: 14.6, lat: 40.8, region: 2, factories: 4, terrain: 2 }, // 180
        ProvinceDef { name: "Апулия и Калабрия", owner: 6, lon: 16.6, lat: 40.3, region: 2, factories: 3, terrain: 2 }, // 181
        ProvinceDef { name: "Сицилия и Сардиния", owner: 6, lon: 13.8, lat: 37.6, region: 2, factories: 3, terrain: 2 }, // 182
        ProvinceDef { name: "Богемия и Прага", owner: 2, lon: 14.2, lat: 50.0, region: 2, factories: 6, terrain: 2 }, // 183
        ProvinceDef { name: "Моравия и Брно", owner: 2, lon: 16.8, lat: 49.5, region: 2, factories: 5, terrain: 1 }, // 184
        ProvinceDef { name: "Нижняя Австрия и Вена", owner: 2, lon: 15.8, lat: 48.1, region: 2, factories: 6, terrain: 0 }, // 185
        ProvinceDef { name: "Тироль и Зальцбург", owner: 2, lon: 12.2, lat: 47.2, region: 2, factories: 3, terrain: 2 }, // 186
        ProvinceDef { name: "Штирия и Каринтия", owner: 2, lon: 14.8, lat: 46.8, region: 2, factories: 4, terrain: 2 }, // 187
        ProvinceDef { name: "Хорватия и Истрия", owner: 2, lon: 15.6, lat: 45.3, region: 2, factories: 3, terrain: 2 }, // 188
        ProvinceDef { name: "Босния и Герцеговина", owner: 2, lon: 17.8, lat: 44.1, region: 2, factories: 3, terrain: 2 }, // 189
        ProvinceDef { name: "Западная Галиция и Краков", owner: 2, lon: 20.2, lat: 49.8, region: 2, factories: 4, terrain: 1 }, // 190
        ProvinceDef { name: "Восточная Галиция и Львов", owner: 2, lon: 24.2, lat: 49.2, region: 2, factories: 4, terrain: 0 }, // 191
        ProvinceDef { name: "Словакия и Прешбург", owner: 2, lon: 19.2, lat: 48.6, region: 2, factories: 3, terrain: 2 }, // 192
        ProvinceDef { name: "Венгрия и Будапешт", owner: 2, lon: 19.2, lat: 47.0, region: 2, factories: 5, terrain: 0 }, // 193
        ProvinceDef { name: "Банат и Воеводина", owner: 2, lon: 20.6, lat: 45.6, region: 2, factories: 3, terrain: 0 }, // 194
        ProvinceDef { name: "Трансильвания", owner: 2, lon: 24.2, lat: 46.5, region: 2, factories: 4, terrain: 2 }, // 195
        ProvinceDef { name: "Южная Норвегия и Христиания", owner: 23, lon: 9.5, lat: 60.2, region: 2, factories: 2, terrain: 2 }, // 196
        ProvinceDef { name: "Западная Норвегия и Берген", owner: 23, lon: 6.8, lat: 61.5, region: 2, factories: 2, terrain: 2 }, // 197
        ProvinceDef { name: "Северная Норвегия", owner: 23, lon: 16.5, lat: 67.5, region: 2, factories: 1, terrain: 2 }, // 198
        ProvinceDef { name: "Южная Швеция и Гётеборг", owner: 14, lon: 13.8, lat: 57.2, region: 2, factories: 3, terrain: 1 }, // 199
        ProvinceDef { name: "Свеаланд и Стокгольм", owner: 14, lon: 16.5, lat: 60.2, region: 2, factories: 4, terrain: 1 }, // 200
        ProvinceDef { name: "Норрланд", owner: 14, lon: 19.0, lat: 64.8, region: 2, factories: 2, terrain: 1 }, // 201
        ProvinceDef { name: "Сербия и Белград", owner: 15, lon: 20.6, lat: 43.8, region: 2, factories: 3, terrain: 2 }, // 202
        ProvinceDef { name: "Черногория и Албания", owner: 15, lon: 19.8, lat: 41.6, region: 2, factories: 2, terrain: 2 }, // 203
        ProvinceDef { name: "Македония и Салоники", owner: 15, lon: 22.0, lat: 41.2, region: 2, factories: 2, terrain: 2 }, // 204
        ProvinceDef { name: "Южная Греция и Афины", owner: 15, lon: 22.6, lat: 38.2, region: 2, factories: 3, terrain: 2 }, // 205
        ProvinceDef { name: "Западная Болгария и София", owner: 15, lon: 23.6, lat: 42.6, region: 2, factories: 3, terrain: 2 }, // 206
        ProvinceDef { name: "Восточная Болгария и Варна", owner: 15, lon: 27.0, lat: 43.1, region: 2, factories: 2, terrain: 0 }, // 207
        ProvinceDef { name: "Румыния и Бухарест", owner: 15, lon: 26.2, lat: 44.6, region: 2, factories: 4, terrain: 0 }, // 208
        ProvinceDef { name: "Константинополь и Фракия", owner: 5, lon: 27.4, lat: 41.2, region: 2, factories: 4, terrain: 0 }, // 209
        ProvinceDef { name: "Южная Финляндия и Гельсингфорс", owner: 0, lon: 25.2, lat: 61.2, region: 2, factories: 3, terrain: 1 }, // 210
        ProvinceDef { name: "Северная Финляндия и Оулу", owner: 0, lon: 27.0, lat: 64.8, region: 2, factories: 2, terrain: 1 }, // 211
        ProvinceDef { name: "Карелия и Мурманск", owner: 0, lon: 33.0, lat: 64.5, region: 2, factories: 2, terrain: 1 }, // 212
        ProvinceDef { name: "Петроград и Ингерманландия", owner: 0, lon: 30.4, lat: 59.8, region: 2, factories: 7, terrain: 1 }, // 213
        ProvinceDef { name: "Новгород и Псков", owner: 0, lon: 30.8, lat: 57.8, region: 2, factories: 3, terrain: 1 }, // 214
        ProvinceDef { name: "Эстляндия и Лифляндия", owner: 0, lon: 25.2, lat: 58.2, region: 2, factories: 4, terrain: 0 }, // 215
        ProvinceDef { name: "Курляндия и Ковно", owner: 0, lon: 23.4, lat: 55.8, region: 2, factories: 3, terrain: 0 }, // 216
        ProvinceDef { name: "Варшава и Мазовия", owner: 0, lon: 21.0, lat: 52.4, region: 2, factories: 5, terrain: 0 }, // 217
        ProvinceDef { name: "Лодзь и Калиш", owner: 0, lon: 19.2, lat: 51.5, region: 2, factories: 5, terrain: 0 }, // 218
        ProvinceDef { name: "Вильно и Гродно", owner: 0, lon: 25.2, lat: 54.0, region: 2, factories: 3, terrain: 1 }, // 219
        ProvinceDef { name: "Минск и Полесье", owner: 0, lon: 27.6, lat: 52.8, region: 2, factories: 3, terrain: 1 }, // 220
        ProvinceDef { name: "Могилёв и Витебск", owner: 0, lon: 30.4, lat: 54.6, region: 2, factories: 3, terrain: 1 }, // 221
        ProvinceDef { name: "Смоленск", owner: 0, lon: 32.6, lat: 55.0, region: 2, factories: 3, terrain: 1 }, // 222
        ProvinceDef { name: "Тверь и Ярославль", owner: 0, lon: 36.8, lat: 57.6, region: 2, factories: 4, terrain: 1 }, // 223
        ProvinceDef { name: "Архангельск и Двина", owner: 0, lon: 42.5, lat: 64.2, region: 2, factories: 2, terrain: 1 }, // 224
        ProvinceDef { name: "Вологда и Коми", owner: 0, lon: 48.0, lat: 61.5, region: 2, factories: 2, terrain: 1 }, // 225
        ProvinceDef { name: "Москва и Подмосковье", owner: 0, lon: 37.6, lat: 55.8, region: 2, factories: 8, terrain: 1 }, // 226
        ProvinceDef { name: "Тула и Орёл", owner: 0, lon: 36.8, lat: 53.4, region: 2, factories: 4, terrain: 0 }, // 227
        ProvinceDef { name: "Воронеж и Курск", owner: 0, lon: 38.5, lat: 51.2, region: 2, factories: 4, terrain: 0 }, // 228
        ProvinceDef { name: "Нижний Новгород и Владимир", owner: 0, lon: 43.5, lat: 56.2, region: 2, factories: 5, terrain: 1 }, // 229
        ProvinceDef { name: "Казань и Средняя Волга", owner: 0, lon: 49.0, lat: 55.6, region: 2, factories: 4, terrain: 1 }, // 230
        ProvinceDef { name: "Вятка", owner: 0, lon: 50.5, lat: 58.5, region: 2, factories: 3, terrain: 1 }, // 231
        ProvinceDef { name: "Пермь и Северный Урал", owner: 0, lon: 56.5, lat: 59.5, region: 2, factories: 5, terrain: 2 }, // 232
        ProvinceDef { name: "Уфа и Южный Урал", owner: 0, lon: 56.5, lat: 54.5, region: 2, factories: 5, terrain: 2 }, // 233
        ProvinceDef { name: "Самара и Оренбург", owner: 0, lon: 52.5, lat: 52.2, region: 2, factories: 3, terrain: 0 }, // 234
        ProvinceDef { name: "Саратов и Пенза", owner: 0, lon: 45.5, lat: 52.2, region: 2, factories: 3, terrain: 0 }, // 235
        ProvinceDef { name: "Царицын и Астрахань", owner: 0, lon: 46.0, lat: 48.2, region: 2, factories: 3, terrain: 0 }, // 236
        ProvinceDef { name: "Волынь и Подолия", owner: 0, lon: 27.2, lat: 49.8, region: 2, factories: 3, terrain: 0 }, // 237
        ProvinceDef { name: "Киев", owner: 0, lon: 30.6, lat: 50.2, region: 2, factories: 5, terrain: 0 }, // 238
        ProvinceDef { name: "Чернигов и Полтава", owner: 0, lon: 33.4, lat: 50.6, region: 2, factories: 4, terrain: 0 }, // 239
        ProvinceDef { name: "Харьков", owner: 0, lon: 36.2, lat: 49.8, region: 2, factories: 5, terrain: 0 }, // 240
        ProvinceDef { name: "Екатеринослав и Донбасс", owner: 0, lon: 36.8, lat: 48.0, region: 2, factories: 6, terrain: 0 }, // 241
        ProvinceDef { name: "Одесса и Херсон", owner: 0, lon: 31.2, lat: 47.0, region: 2, factories: 4, terrain: 0 }, // 242
        ProvinceDef { name: "Крым и Таврия", owner: 0, lon: 34.2, lat: 45.6, region: 2, factories: 3, terrain: 0 }, // 243
        ProvinceDef { name: "Область Войска Донского", owner: 0, lon: 40.8, lat: 48.2, region: 2, factories: 4, terrain: 0 }, // 244
        ProvinceDef { name: "Кубань и Ставрополь", owner: 0, lon: 40.5, lat: 45.2, region: 2, factories: 3, terrain: 0 }, // 245
        ProvinceDef { name: "Терская область и Дагестан", owner: 0, lon: 45.5, lat: 43.4, region: 2, factories: 2, terrain: 2 }, // 246
        ProvinceDef { name: "Испанское Марокко и Риф", owner: 10, lon: -4.5, lat: 35.1, region: 4, factories: 1, terrain: 2 }, // 247
        ProvinceDef { name: "Фес и Центральное Марокко", owner: 3, lon: -5.5, lat: 32.5, region: 4, factories: 2, terrain: 2 }, // 248
        ProvinceDef { name: "Марракеш и Атлас", owner: 3, lon: -8.2, lat: 30.5, region: 4, factories: 2, terrain: 2 }, // 249
        ProvinceDef { name: "Западный Алжир и Оран", owner: 3, lon: 0.5, lat: 33.0, region: 4, factories: 2, terrain: 2 }, // 250
        ProvinceDef { name: "Восточный Алжир и Константина", owner: 3, lon: 6.0, lat: 34.5, region: 4, factories: 2, terrain: 2 }, // 251
        ProvinceDef { name: "Алжирская Сахара", owner: 3, lon: 3.5, lat: 26.5, region: 4, factories: 1, terrain: 3 }, // 252
        ProvinceDef { name: "Тунис", owner: 3, lon: 9.5, lat: 34.5, region: 4, factories: 2, terrain: 0 }, // 253
        ProvinceDef { name: "Триполитания", owner: 5, lon: 13.5, lat: 30.5, region: 4, factories: 1, terrain: 3 }, // 254
        ProvinceDef { name: "Феццан", owner: 5, lon: 15.5, lat: 24.5, region: 4, factories: 1, terrain: 3 }, // 255
        ProvinceDef { name: "Киренаика", owner: 5, lon: 21.5, lat: 29.0, region: 4, factories: 1, terrain: 3 }, // 256
        ProvinceDef { name: "Нижний Египет и Каир", owner: 4, lon: 30.5, lat: 29.5, region: 4, factories: 3, terrain: 3 }, // 257
        ProvinceDef { name: "Верхний Египет и Асуан", owner: 4, lon: 31.5, lat: 24.0, region: 4, factories: 2, terrain: 3 }, // 258
        ProvinceDef { name: "Северный Судан и Хартум", owner: 4, lon: 32.0, lat: 17.5, region: 4, factories: 2, terrain: 3 }, // 259
        ProvinceDef { name: "Дарфур и Кордофан", owner: 4, lon: 26.5, lat: 13.5, region: 4, factories: 1, terrain: 3 }, // 260
        ProvinceDef { name: "Южный Судан", owner: 4, lon: 30.0, lat: 8.0, region: 4, factories: 1, terrain: 4 }, // 261
        ProvinceDef { name: "Мавритания", owner: 3, lon: -12.5, lat: 19.5, region: 4, factories: 1, terrain: 3 }, // 262
        ProvinceDef { name: "Сенегал и Дакар", owner: 3, lon: -14.5, lat: 14.2, region: 4, factories: 2, terrain: 0 }, // 263
        ProvinceDef { name: "Французский Судан и Тимбукту", owner: 3, lon: -4.5, lat: 16.5, region: 4, factories: 2, terrain: 3 }, // 264
        ProvinceDef { name: "Гвинея и Конакри", owner: 3, lon: -11.5, lat: 10.5, region: 4, factories: 1, terrain: 4 }, // 265
        ProvinceDef { name: "Либерия", owner: 33, lon: -9.2, lat: 6.5, region: 4, factories: 2, terrain: 4 }, // 266
        ProvinceDef { name: "Берег Слоновой Кости", owner: 3, lon: -5.2, lat: 7.5, region: 4, factories: 2, terrain: 4 }, // 267
        ProvinceDef { name: "Верхняя Вольта", owner: 3, lon: -2.0, lat: 12.2, region: 4, factories: 1, terrain: 0 }, // 268
        ProvinceDef { name: "Тоголенд", owner: 1, lon: 0.8, lat: 8.2, region: 4, factories: 1, terrain: 4 }, // 269
        ProvinceDef { name: "Дагомея", owner: 3, lon: 2.2, lat: 9.5, region: 4, factories: 1, terrain: 4 }, // 270
        ProvinceDef { name: "Нигер", owner: 3, lon: 8.5, lat: 18.5, region: 4, factories: 1, terrain: 3 }, // 271
        ProvinceDef { name: "Чад", owner: 3, lon: 15.0, lat: 15.5, region: 4, factories: 1, terrain: 3 }, // 272
        ProvinceDef { name: "Западная Нигерия и Лагос", owner: 4, lon: 5.2, lat: 6.2, region: 4, factories: 2, terrain: 4 }, // 273
        ProvinceDef { name: "Северная Нигерия и Кано", owner: 4, lon: 7.8, lat: 11.4, region: 4, factories: 2, terrain: 0 }, // 274
        ProvinceDef { name: "Северный Камерун", owner: 1, lon: 13.5, lat: 9.5, region: 4, factories: 1, terrain: 0 }, // 275
        ProvinceDef { name: "Южный Камерун и Дуала", owner: 1, lon: 12.5, lat: 4.2, region: 4, factories: 2, terrain: 4 }, // 276
        ProvinceDef { name: "Габон и Среднее Конго", owner: 3, lon: 13.0, lat: -1.5, region: 4, factories: 1, terrain: 4 }, // 277
        ProvinceDef { name: "Убанги-Шари", owner: 3, lon: 16.0, lat: 6.5, region: 4, factories: 1, terrain: 4 }, // 278
        ProvinceDef { name: "Итальянская Эритрея", owner: 6, lon: 39.2, lat: 15.2, region: 4, factories: 1, terrain: 2 }, // 279
        ProvinceDef { name: "Тигре и Амхара", owner: 17, lon: 38.5, lat: 11.2, region: 4, factories: 2, terrain: 2 }, // 280
        ProvinceDef { name: "Аддис-Абеба и Шоа", owner: 17, lon: 39.2, lat: 7.8, region: 4, factories: 3, terrain: 2 }, // 281
        ProvinceDef { name: "Огаден", owner: 17, lon: 44.2, lat: 7.2, region: 4, factories: 1, terrain: 3 }, // 282
        ProvinceDef { name: "Итальянское Сомали", owner: 6, lon: 48.0, lat: 5.5, region: 4, factories: 1, terrain: 3 }, // 283
        ProvinceDef { name: "Нижнее Конго и Леопольдвиль", owner: 12, lon: 17.5, lat: -4.5, region: 4, factories: 2, terrain: 4 }, // 284
        ProvinceDef { name: "Экваториальное Конго", owner: 12, lon: 22.5, lat: 0.5, region: 4, factories: 1, terrain: 4 }, // 285
        ProvinceDef { name: "Катанга и Киву", owner: 12, lon: 26.5, lat: -7.5, region: 4, factories: 2, terrain: 4 }, // 286
        ProvinceDef { name: "Уганда", owner: 4, lon: 32.5, lat: 1.5, region: 4, factories: 1, terrain: 4 }, // 287
        ProvinceDef { name: "Британская Восточная Африка", owner: 4, lon: 37.5, lat: 0.0, region: 4, factories: 2, terrain: 1 }, // 288
        ProvinceDef { name: "Северная Герм. Вост. Африка", owner: 1, lon: 34.5, lat: -4.2, region: 4, factories: 2, terrain: 1 }, // 289
        ProvinceDef { name: "Южная Герм. Вост. Африка", owner: 1, lon: 35.5, lat: -8.8, region: 4, factories: 1, terrain: 1 }, // 290
        ProvinceDef { name: "Северная Ангола и Луанда", owner: 11, lon: 16.5, lat: -9.5, region: 4, factories: 1, terrain: 1 }, // 291
        ProvinceDef { name: "Южная Ангола", owner: 11, lon: 17.5, lat: -15.0, region: 4, factories: 1, terrain: 1 }, // 292
        ProvinceDef { name: "Северный Мозамбик", owner: 11, lon: 36.5, lat: -14.5, region: 4, factories: 1, terrain: 1 }, // 293
        ProvinceDef { name: "Южный Мозамбик", owner: 11, lon: 34.0, lat: -22.5, region: 4, factories: 1, terrain: 1 }, // 294
        ProvinceDef { name: "Северная и Южная Родезия", owner: 4, lon: 28.5, lat: -16.5, region: 4, factories: 2, terrain: 1 }, // 295
        ProvinceDef { name: "Герм. Юго-Зап. Африка", owner: 1, lon: 16.5, lat: -22.5, region: 4, factories: 1, terrain: 3 }, // 296
        ProvinceDef { name: "Бечуаналенд", owner: 4, lon: 24.0, lat: -22.5, region: 4, factories: 1, terrain: 3 }, // 297
        ProvinceDef { name: "Капская колония и Кейптаун", owner: 4, lon: 21.5, lat: -31.5, region: 4, factories: 3, terrain: 0 }, // 298
        ProvinceDef { name: "Трансвааль и Наталь", owner: 4, lon: 28.5, lat: -27.0, region: 4, factories: 4, terrain: 0 }, // 299
        ProvinceDef { name: "Северный Мадагаскар", owner: 3, lon: 47.8, lat: -16.5, region: 5, factories: 1, terrain: 4 }, // 300
        ProvinceDef { name: "Южный Мадагаскар", owner: 3, lon: 45.8, lat: -22.0, region: 5, factories: 1, terrain: 4 }, // 301
        ProvinceDef { name: "Западная Анатолия и Смирна", owner: 5, lon: 29.0, lat: 38.8, region: 6, factories: 3, terrain: 2 }, // 302
        ProvinceDef { name: "Центральная Анатолия и Анкара", owner: 5, lon: 33.5, lat: 39.5, region: 6, factories: 3, terrain: 2 }, // 303
        ProvinceDef { name: "Понт и Трапезунд", owner: 5, lon: 38.5, lat: 40.5, region: 6, factories: 2, terrain: 2 }, // 304
        ProvinceDef { name: "Западная Армения и Эрзурум", owner: 5, lon: 41.5, lat: 39.0, region: 6, factories: 2, terrain: 2 }, // 305
        ProvinceDef { name: "Киликия и Адана", owner: 5, lon: 35.5, lat: 37.2, region: 6, factories: 2, terrain: 2 }, // 306
        ProvinceDef { name: "Курдистан и Мосул", owner: 5, lon: 43.5, lat: 36.0, region: 6, factories: 2, terrain: 2 }, // 307
        ProvinceDef { name: "Месопотамия и Багдад", owner: 5, lon: 44.5, lat: 33.0, region: 6, factories: 2, terrain: 3 }, // 308
        ProvinceDef { name: "Басра и Кувейт", owner: 5, lon: 47.5, lat: 30.0, region: 6, factories: 2, terrain: 3 }, // 309
        ProvinceDef { name: "Сирия и Дамаск", owner: 5, lon: 37.5, lat: 34.5, region: 6, factories: 2, terrain: 3 }, // 310
        ProvinceDef { name: "Палестина и Иерусалим", owner: 5, lon: 35.5, lat: 31.5, region: 6, factories: 2, terrain: 3 }, // 311
        ProvinceDef { name: "Хиджаз и Мекка", owner: 5, lon: 39.5, lat: 24.0, region: 6, factories: 1, terrain: 3 }, // 312
        ProvinceDef { name: "Йемен и Асир", owner: 5, lon: 43.5, lat: 16.5, region: 6, factories: 1, terrain: 2 }, // 313
        ProvinceDef { name: "Неджд и Хаса", owner: 5, lon: 48.5, lat: 23.5, region: 6, factories: 1, terrain: 3 }, // 314
        ProvinceDef { name: "Оман и Маскат", owner: 36, lon: 56.5, lat: 21.5, region: 6, factories: 1, terrain: 3 }, // 315
        ProvinceDef { name: "Тебриз и Азербайджан", owner: 16, lon: 47.0, lat: 37.5, region: 6, factories: 2, terrain: 2 }, // 316
        ProvinceDef { name: "Гилян и Мазендеран", owner: 16, lon: 51.5, lat: 36.5, region: 6, factories: 2, terrain: 2 }, // 317
        ProvinceDef { name: "Тегеран и Центральная Персия", owner: 16, lon: 52.5, lat: 33.5, region: 6, factories: 3, terrain: 2 }, // 318
        ProvinceDef { name: "Хузестан и Исфахан", owner: 16, lon: 50.5, lat: 30.5, region: 6, factories: 2, terrain: 3 }, // 319
        ProvinceDef { name: "Фарс и Керман", owner: 16, lon: 56.0, lat: 28.5, region: 6, factories: 1, terrain: 3 }, // 320
        ProvinceDef { name: "Хорасан и Мешхед", owner: 16, lon: 59.0, lat: 34.5, region: 6, factories: 2, terrain: 3 }, // 321
        ProvinceDef { name: "Герат", owner: 32, lon: 62.8, lat: 34.5, region: 6, factories: 1, terrain: 2 }, // 322
        ProvinceDef { name: "Кабул и Бадахшан", owner: 32, lon: 68.5, lat: 35.5, region: 6, factories: 2, terrain: 2 }, // 323
        ProvinceDef { name: "Кандагар", owner: 32, lon: 65.5, lat: 31.2, region: 6, factories: 2, terrain: 2 }, // 324
        ProvinceDef { name: "Кутаис и Батум", owner: 0, lon: 42.5, lat: 42.2, region: 6, factories: 3, terrain: 2 }, // 325
        ProvinceDef { name: "Тифлис и Эривань", owner: 0, lon: 45.2, lat: 41.0, region: 6, factories: 3, terrain: 2 }, // 326
        ProvinceDef { name: "Баку и Елизаветполь", owner: 0, lon: 48.0, lat: 40.2, region: 6, factories: 4, terrain: 2 }, // 327
        ProvinceDef { name: "Уральск и Тургай", owner: 0, lon: 58.5, lat: 49.5, region: 6, factories: 2, terrain: 0 }, // 328
        ProvinceDef { name: "Акмолинск", owner: 0, lon: 69.5, lat: 51.5, region: 6, factories: 2, terrain: 0 }, // 329
        ProvinceDef { name: "Семипалатинск", owner: 0, lon: 78.5, lat: 49.5, region: 6, factories: 2, terrain: 0 }, // 330
        ProvinceDef { name: "Закаспийская область", owner: 0, lon: 58.0, lat: 39.5, region: 6, factories: 2, terrain: 3 }, // 331
        ProvinceDef { name: "Сырдарья и Арал", owner: 0, lon: 63.5, lat: 44.5, region: 6, factories: 2, terrain: 3 }, // 332
        ProvinceDef { name: "Самарканд и Бухара", owner: 0, lon: 66.5, lat: 39.5, region: 6, factories: 2, terrain: 3 }, // 333
        ProvinceDef { name: "Ташкент и Фергана", owner: 0, lon: 71.5, lat: 41.5, region: 6, factories: 3, terrain: 2 }, // 334
        ProvinceDef { name: "Семиречье и Верный", owner: 0, lon: 77.5, lat: 44.5, region: 6, factories: 2, terrain: 2 }, // 335
        ProvinceDef { name: "Обдорск и Север Тобольска", owner: 0, lon: 72.0, lat: 67.5, region: 6, factories: 1, terrain: 1 }, // 336
        ProvinceDef { name: "Тобольск и Сургут", owner: 0, lon: 68.5, lat: 61.0, region: 6, factories: 2, terrain: 1 }, // 337
        ProvinceDef { name: "Тюмень и Курган", owner: 0, lon: 66.5, lat: 56.0, region: 6, factories: 3, terrain: 0 }, // 338
        ProvinceDef { name: "Омск и Бараба", owner: 0, lon: 75.5, lat: 55.5, region: 6, factories: 3, terrain: 0 }, // 339
        ProvinceDef { name: "Барнаул и Алтай", owner: 0, lon: 82.5, lat: 53.5, region: 6, factories: 3, terrain: 2 }, // 340
        ProvinceDef { name: "Томск и Новониколаевск", owner: 0, lon: 84.5, lat: 58.5, region: 6, factories: 3, terrain: 1 }, // 341
        ProvinceDef { name: "Туруханск и Таймыр", owner: 0, lon: 92.0, lat: 69.0, region: 6, factories: 1, terrain: 1 }, // 342
        ProvinceDef { name: "Енисейск и Красноярск", owner: 0, lon: 93.5, lat: 60.0, region: 6, factories: 2, terrain: 1 }, // 343
        ProvinceDef { name: "Иркутск и Байкал", owner: 0, lon: 105.5, lat: 56.5, region: 6, factories: 3, terrain: 1 }, // 344
        ProvinceDef { name: "Забайкалье и Чита", owner: 0, lon: 116.0, lat: 53.0, region: 6, factories: 2, terrain: 2 }, // 345
        ProvinceDef { name: "Западная Якутия и Вилюй", owner: 0, lon: 118.0, lat: 65.0, region: 6, factories: 1, terrain: 1 }, // 346
        ProvinceDef { name: "Восточная Якутия и Алдан", owner: 0, lon: 133.0, lat: 63.0, region: 6, factories: 2, terrain: 1 }, // 347
        ProvinceDef { name: "Амурская область", owner: 0, lon: 130.5, lat: 53.5, region: 6, factories: 2, terrain: 1 }, // 348
        ProvinceDef { name: "Приморье и Владивосток", owner: 0, lon: 134.5, lat: 46.0, region: 6, factories: 3, terrain: 1 }, // 349
        ProvinceDef { name: "Охотск и Колыма", owner: 0, lon: 148.0, lat: 62.5, region: 6, factories: 1, terrain: 2 }, // 350
        ProvinceDef { name: "Камчатка и Чукотка", owner: 0, lon: 164.0, lat: 61.0, region: 6, factories: 1, terrain: 2 }, // 351
        ProvinceDef { name: "Белуджистан и Кветта", owner: 4, lon: 65.5, lat: 27.5, region: 6, factories: 1, terrain: 3 }, // 352
        ProvinceDef { name: "Синд и Карачи", owner: 4, lon: 69.5, lat: 26.0, region: 6, factories: 2, terrain: 3 }, // 353
        ProvinceDef { name: "Пенджаб и Лахор", owner: 4, lon: 74.0, lat: 31.0, region: 6, factories: 4, terrain: 0 }, // 354
        ProvinceDef { name: "Кашмир", owner: 4, lon: 76.5, lat: 34.2, region: 6, factories: 2, terrain: 2 }, // 355
        ProvinceDef { name: "Раджпутана", owner: 4, lon: 74.0, lat: 26.5, region: 6, factories: 3, terrain: 3 }, // 356
        ProvinceDef { name: "Гуджарат и Бомбей", owner: 4, lon: 73.0, lat: 20.5, region: 6, factories: 4, terrain: 0 }, // 357
        ProvinceDef { name: "Дели и Соединённые провинции", owner: 4, lon: 79.5, lat: 27.2, region: 6, factories: 5, terrain: 0 }, // 358
        ProvinceDef { name: "Непал и Бутан", owner: 37, lon: 86.0, lat: 27.8, region: 6, factories: 2, terrain: 2 }, // 359
        ProvinceDef { name: "Центральные провинции", owner: 4, lon: 79.5, lat: 22.0, region: 6, factories: 3, terrain: 1 }, // 360
        ProvinceDef { name: "Бихар и Орисса", owner: 4, lon: 85.0, lat: 22.5, region: 6, factories: 3, terrain: 0 }, // 361
        ProvinceDef { name: "Бенгалия и Калькутта", owner: 4, lon: 89.5, lat: 24.2, region: 6, factories: 5, terrain: 0 }, // 362
        ProvinceDef { name: "Ассам", owner: 4, lon: 93.5, lat: 26.2, region: 6, factories: 2, terrain: 4 }, // 363
        ProvinceDef { name: "Хайдарабад и Декан", owner: 4, lon: 77.5, lat: 17.0, region: 6, factories: 3, terrain: 0 }, // 364
        ProvinceDef { name: "Мадрас и Южная Индия", owner: 4, lon: 78.2, lat: 11.5, region: 6, factories: 3, terrain: 0 }, // 365
        ProvinceDef { name: "Цейлон", owner: 4, lon: 80.6, lat: 7.5, region: 6, factories: 2, terrain: 4 }, // 366
        ProvinceDef { name: "Бирма и Рангун", owner: 4, lon: 96.2, lat: 20.5, region: 6, factories: 3, terrain: 4 }, // 367
        ProvinceDef { name: "Британская Малайя и Сингапур", owner: 4, lon: 101.5, lat: 4.5, region: 6, factories: 3, terrain: 4 }, // 368
        ProvinceDef { name: "Кашгария и Илийский край", owner: 9, lon: 83.5, lat: 41.5, region: 6, factories: 1, terrain: 3 }, // 369
        ProvinceDef { name: "Западный Тибет", owner: 9, lon: 84.0, lat: 32.5, region: 6, factories: 1, terrain: 2 }, // 370
        ProvinceDef { name: "Лхаса и Восточный Тибет", owner: 9, lon: 93.5, lat: 31.0, region: 6, factories: 1, terrain: 2 }, // 371
        ProvinceDef { name: "Цинхай и Ганьсу", owner: 9, lon: 99.5, lat: 36.5, region: 6, factories: 2, terrain: 2 }, // 372
        ProvinceDef { name: "Внешняя Монголия и Урга", owner: 9, lon: 103.5, lat: 47.0, region: 6, factories: 1, terrain: 3 }, // 373
        ProvinceDef { name: "Внутренняя Монголия", owner: 9, lon: 112.0, lat: 42.5, region: 6, factories: 2, terrain: 3 }, // 374
        ProvinceDef { name: "Хэйлунцзян и Цицикар", owner: 9, lon: 125.5, lat: 48.5, region: 6, factories: 2, terrain: 1 }, // 375
        ProvinceDef { name: "Гирин и Харбин", owner: 9, lon: 128.0, lat: 44.5, region: 6, factories: 3, terrain: 1 }, // 376
        ProvinceDef { name: "Фэнтянь и Мукден", owner: 9, lon: 123.0, lat: 41.8, region: 6, factories: 4, terrain: 0 }, // 377
        ProvinceDef { name: "Чжили и Пекин", owner: 9, lon: 116.5, lat: 39.2, region: 6, factories: 5, terrain: 0 }, // 378
        ProvinceDef { name: "Шаньдун и Цзинань", owner: 9, lon: 118.5, lat: 36.2, region: 6, factories: 4, terrain: 0 }, // 379
        ProvinceDef { name: "Шаньси и Шэньси", owner: 9, lon: 110.0, lat: 36.0, region: 6, factories: 3, terrain: 2 }, // 380
        ProvinceDef { name: "Хэнань и Аньхой", owner: 9, lon: 115.5, lat: 33.0, region: 6, factories: 4, terrain: 0 }, // 381
        ProvinceDef { name: "Сычуань и Чэнду", owner: 9, lon: 104.5, lat: 30.5, region: 6, factories: 3, terrain: 2 }, // 382
        ProvinceDef { name: "Хубэй и Ухань", owner: 9, lon: 112.5, lat: 30.8, region: 6, factories: 4, terrain: 0 }, // 383
        ProvinceDef { name: "Цзянсу и Шанхай", owner: 9, lon: 119.5, lat: 31.8, region: 6, factories: 5, terrain: 0 }, // 384
        ProvinceDef { name: "Чжэцзян и Цзянси", owner: 9, lon: 117.5, lat: 28.0, region: 6, factories: 4, terrain: 2 }, // 385
        ProvinceDef { name: "Хунань и Гуйчжоу", owner: 9, lon: 109.5, lat: 27.0, region: 6, factories: 3, terrain: 2 }, // 386
        ProvinceDef { name: "Юньнань и Куньмин", owner: 9, lon: 102.5, lat: 24.5, region: 6, factories: 2, terrain: 2 }, // 387
        ProvinceDef { name: "Фуцзянь и Гуандун", owner: 9, lon: 115.5, lat: 24.2, region: 6, factories: 5, terrain: 0 }, // 388
        ProvinceDef { name: "Гуанси и Наньнин", owner: 9, lon: 109.0, lat: 23.2, region: 6, factories: 2, terrain: 2 }, // 389
        ProvinceDef { name: "Сиам и Бангкок", owner: 22, lon: 101.0, lat: 15.0, region: 6, factories: 2, terrain: 4 }, // 390
        ProvinceDef { name: "Тонкин и Лаос", owner: 3, lon: 104.5, lat: 20.5, region: 6, factories: 2, terrain: 4 }, // 391
        ProvinceDef { name: "Аннам и Сайгон", owner: 3, lon: 107.0, lat: 13.5, region: 6, factories: 2, terrain: 4 }, // 392
        ProvinceDef { name: "Северная Корея", owner: 8, lon: 126.5, lat: 39.5, region: 6, factories: 2, terrain: 2 }, // 393
        ProvinceDef { name: "Южная Корея и Сеул", owner: 8, lon: 128.0, lat: 36.0, region: 6, factories: 2, terrain: 2 }, // 394
        ProvinceDef { name: "Тайвань", owner: 8, lon: 121.0, lat: 23.6, region: 6, factories: 2, terrain: 2 }, // 395
        ProvinceDef { name: "Карафуто (Южный Сахалин)", owner: 8, lon: 142.6, lat: 49.0, region: 6, factories: 1, terrain: 1 }, // 396
        ProvinceDef { name: "Хоккайдо", owner: 8, lon: 142.5, lat: 43.3, region: 7, factories: 2, terrain: 2 }, // 397
        ProvinceDef { name: "Тохоку и Сев. Хонсю", owner: 8, lon: 140.8, lat: 39.5, region: 7, factories: 3, terrain: 2 }, // 398
        ProvinceDef { name: "Канто и Токио", owner: 8, lon: 139.6, lat: 36.0, region: 7, factories: 6, terrain: 0 }, // 399
        ProvinceDef { name: "Тюбу и Нагоя", owner: 8, lon: 137.0, lat: 35.5, region: 7, factories: 4, terrain: 2 }, // 400
        ProvinceDef { name: "Кансай и Осака", owner: 8, lon: 134.5, lat: 34.6, region: 7, factories: 5, terrain: 2 }, // 401
        ProvinceDef { name: "Кюсю и Сикоку", owner: 8, lon: 131.2, lat: 32.8, region: 7, factories: 3, terrain: 2 }, // 402
        ProvinceDef { name: "Лусон и Манила", owner: 7, lon: 121.2, lat: 15.5, region: 8, factories: 2, terrain: 4 }, // 403
        ProvinceDef { name: "Минданао и Висайи", owner: 7, lon: 124.2, lat: 7.5, region: 8, factories: 1, terrain: 4 }, // 404
        ProvinceDef { name: "Северная Суматра и Ачех", owner: 13, lon: 98.5, lat: 2.5, region: 8, factories: 2, terrain: 4 }, // 405
        ProvinceDef { name: "Южная Суматра", owner: 13, lon: 103.5, lat: -3.5, region: 8, factories: 2, terrain: 4 }, // 406
        ProvinceDef { name: "Западная Ява и Батавия", owner: 13, lon: 107.8, lat: -6.9, region: 8, factories: 3, terrain: 4 }, // 407
        ProvinceDef { name: "Восточная Ява и Сурабая", owner: 13, lon: 112.2, lat: -7.6, region: 8, factories: 2, terrain: 4 }, // 408
        ProvinceDef { name: "Британское Борнео", owner: 4, lon: 115.5, lat: 4.5, region: 8, factories: 2, terrain: 4 }, // 409
        ProvinceDef { name: "Западное Борнео", owner: 13, lon: 111.5, lat: -1.0, region: 8, factories: 1, terrain: 4 }, // 410
        ProvinceDef { name: "Восточное Борнео", owner: 13, lon: 116.2, lat: -1.2, region: 8, factories: 2, terrain: 4 }, // 411
        ProvinceDef { name: "Сулавеси (Целебес)", owner: 13, lon: 121.5, lat: -2.0, region: 8, factories: 1, terrain: 4 }, // 412
        ProvinceDef { name: "Западная Новая Гвинея", owner: 13, lon: 136.5, lat: -4.5, region: 8, factories: 1, terrain: 4 }, // 413
        ProvinceDef { name: "Германская Новая Гвинея", owner: 1, lon: 145.5, lat: -6.5, region: 8, factories: 1, terrain: 4 }, // 414
        ProvinceDef { name: "Архипелаг Бисмарка и Соломоновы", owner: 1, lon: 153.0, lat: -7.0, region: 8, factories: 1, terrain: 4 }, // 415
        ProvinceDef { name: "Каролинские и Марианские о-ва", owner: 1, lon: 148.0, lat: 10.5, region: 8, factories: 1, terrain: 4 }, // 416
        ProvinceDef { name: "Новая Каледония и Фиджи", owner: 3, lon: 171.0, lat: -19.5, region: 8, factories: 1, terrain: 4 }, // 417
        ProvinceDef { name: "Гавайские острова", owner: 7, lon: -157.5, lat: 20.5, region: 8, factories: 2, terrain: 2 }, // 418
        ProvinceDef { name: "Западная Австралия и Перт", owner: 4, lon: 118.5, lat: -29.5, region: 9, factories: 2, terrain: 3 }, // 419
        ProvinceDef { name: "Пилбара и Кимберли", owner: 4, lon: 123.5, lat: -19.5, region: 9, factories: 1, terrain: 3 }, // 420
        ProvinceDef { name: "Северная территория и Дарвин", owner: 4, lon: 133.5, lat: -16.5, region: 9, factories: 1, terrain: 3 }, // 421
        ProvinceDef { name: "Южная Австралия и Аделаида", owner: 4, lon: 136.5, lat: -31.0, region: 9, factories: 2, terrain: 3 }, // 422
        ProvinceDef { name: "Северный Квинсленд", owner: 4, lon: 144.5, lat: -18.5, region: 9, factories: 2, terrain: 4 }, // 423
        ProvinceDef { name: "Южный Квинсленд и Брисбен", owner: 4, lon: 148.5, lat: -26.0, region: 9, factories: 2, terrain: 0 }, // 424
        ProvinceDef { name: "Новый Южный Уэльс и Сидней", owner: 4, lon: 147.5, lat: -32.5, region: 9, factories: 4, terrain: 0 }, // 425
        ProvinceDef { name: "Виктория и Мельбурн", owner: 4, lon: 144.5, lat: -37.2, region: 9, factories: 3, terrain: 0 }, // 426
        ProvinceDef { name: "Тасмания", owner: 4, lon: 146.5, lat: -42.0, region: 9, factories: 1, terrain: 1 }, // 427
        ProvinceDef { name: "Северный остров (Окленд)", owner: 4, lon: 175.5, lat: -38.5, region: 10, factories: 2, terrain: 2 }, // 428
        ProvinceDef { name: "Южный остров (Крайстчерч)", owner: 4, lon: 170.5, lat: -43.5, region: 10, factories: 2, terrain: 2 }, // 429
    ]
}

pub fn province_links() -> Vec<(usize, usize)> {
    vec![
        (0, 1), (0, 2), (1, 351), (2, 3), (2, 4), (3, 4), (3, 5), (3, 6),
        (4, 5), (4, 14), (5, 6), (5, 14), (5, 19), (5, 20), (6, 7), (6, 20),
        (6, 26), (7, 8), (7, 26), (7, 34), (8, 9), (8, 10), (8, 11), (8, 34),
        (8, 39), (8, 41), (9, 10), (9, 41), (9, 52), (9, 53), (10, 11), (10, 53),
        (10, 54), (10, 55), (11, 12), (11, 13), (11, 55), (12, 13), (13, 55), (13, 134),
        (14, 15), (14, 19), (15, 16), (15, 18), (15, 19), (16, 17), (16, 18), (17, 18),
        (17, 23), (17, 56), (17, 418), (18, 19), (18, 22), (18, 23), (19, 20), (19, 21),
        (19, 22), (20, 21), (20, 26), (21, 22), (21, 25), (21, 26), (21, 27), (22, 23),
        (22, 24), (22, 25), (23, 24), (23, 56), (23, 57), (24, 25), (24, 29), (24, 30),
        (24, 31), (24, 57), (24, 58), (25, 27), (25, 28), (25, 29), (25, 30), (26, 27),
        (26, 34), (27, 28), (27, 34), (27, 35), (28, 29), (28, 35), (29, 30), (29, 35),
        (29, 36), (30, 31), (30, 32), (30, 36), (30, 37), (31, 32), (31, 33), (31, 58),
        (31, 59), (32, 33), (32, 37), (32, 38), (33, 38), (33, 59), (33, 61), (34, 35),
        (34, 39), (35, 36), (35, 39), (35, 40), (36, 37), (36, 40), (36, 45), (37, 38),
        (37, 45), (37, 46), (38, 46), (39, 40), (39, 41), (40, 41), (40, 42), (40, 44),
        (40, 45), (41, 42), (41, 43), (41, 52), (42, 43), (42, 44), (43, 44), (43, 50),
        (43, 51), (43, 52), (44, 45), (44, 50), (45, 46), (45, 47), (45, 49), (45, 50),
        (46, 47), (47, 49), (48, 49), (48, 70), (49, 50), (50, 51), (51, 52), (52, 53),
        (53, 54), (53, 130), (54, 55), (56, 57), (56, 60), (57, 58), (57, 60), (58, 59),
        (58, 60), (59, 60), (59, 61), (60, 61), (60, 62), (61, 62), (61, 63), (62, 63),
        (63, 64), (64, 65), (64, 66), (65, 66), (65, 70), (66, 67), (67, 68), (68, 69),
        (69, 73), (69, 77), (70, 71), (71, 72), (72, 79), (73, 74), (73, 75), (73, 79),
        (74, 75), (74, 77), (75, 76), (75, 77), (75, 78), (75, 79), (76, 78), (76, 79),
        (76, 81), (76, 116), (77, 78), (77, 86), (77, 88), (78, 88), (78, 116), (79, 80),
        (79, 81), (80, 81), (80, 82), (81, 82), (81, 116), (81, 117), (82, 83), (82, 116),
        (82, 117), (83, 84), (83, 117), (84, 85), (84, 117), (85, 117), (85, 119), (86, 87),
        (86, 88), (87, 88), (87, 90), (88, 89), (88, 90), (88, 116), (89, 90), (89, 91),
        (89, 92), (89, 116), (89, 118), (90, 91), (91, 92), (92, 93), (92, 94), (92, 118),
        (93, 94), (93, 95), (93, 98), (93, 118), (94, 95), (94, 96), (94, 118), (95, 96),
        (95, 97), (95, 98), (95, 118), (96, 97), (96, 104), (96, 118), (96, 124), (97, 98),
        (97, 99), (97, 104), (97, 106), (98, 99), (98, 106), (98, 118), (99, 100), (99, 106),
        (99, 107), (99, 110), (100, 101), (100, 110), (101, 102), (101, 110), (101, 112), (101, 113),
        (101, 114), (102, 113), (102, 114), (102, 115), (103, 104), (103, 107), (103, 109), (103, 128),
        (103, 129), (104, 106), (104, 107), (104, 124), (104, 128), (105, 109), (105, 111), (105, 129),
        (106, 107), (107, 108), (107, 109), (107, 110), (108, 109), (108, 110), (108, 111), (108, 112),
        (109, 111), (109, 128), (109, 129), (110, 112), (111, 112), (112, 113), (113, 114), (114, 115),
        (116, 117), (116, 118), (116, 119), (117, 119), (118, 119), (118, 124), (119, 120), (119, 124),
        (119, 125), (120, 121), (120, 122), (120, 123), (120, 125), (121, 122), (122, 123), (123, 125),
        (123, 126), (124, 125), (124, 126), (124, 127), (124, 128), (125, 126), (126, 127), (127, 128),
        (128, 129), (130, 131), (130, 132), (130, 133), (130, 146), (130, 147), (130, 158), (131, 132),
        (131, 145), (132, 133), (132, 134), (132, 135), (132, 136), (133, 134), (133, 135), (134, 135),
        (134, 197), (135, 136), (137, 138), (137, 139), (138, 139), (138, 144), (139, 140), (139, 141),
        (139, 144), (140, 141), (140, 143), (140, 144), (141, 142), (141, 143), (141, 153), (142, 143),
        (142, 153), (142, 154), (143, 144), (144, 247), (145, 146), (145, 151), (146, 147), (146, 148),
        (146, 151), (147, 148), (147, 149), (147, 156), (148, 149), (148, 151), (148, 152), (148, 154),
        (149, 150), (149, 152), (149, 156), (149, 157), (150, 152), (150, 157), (150, 161), (150, 163),
        (150, 175), (151, 153), (151, 154), (152, 154), (152, 155), (152, 163), (152, 175), (153, 154),
        (154, 155), (155, 175), (155, 251), (156, 157), (156, 158), (157, 158), (157, 159), (157, 161),
        (157, 163), (158, 159), (159, 161), (159, 162), (160, 167), (160, 196), (160, 199), (161, 162),
        (161, 163), (161, 164), (162, 164), (162, 167), (162, 168), (163, 164), (163, 165), (163, 175),
        (164, 165), (164, 166), (164, 168), (165, 166), (165, 175), (165, 176), (165, 186), (166, 168),
        (166, 169), (166, 183), (166, 185), (166, 186), (167, 168), (167, 170), (168, 169), (168, 170),
        (169, 170), (169, 172), (169, 183), (170, 171), (170, 172), (171, 172), (171, 173), (171, 199),
        (172, 173), (172, 183), (172, 184), (172, 190), (172, 218), (173, 174), (173, 217), (173, 218),
        (174, 200), (174, 216), (174, 217), (175, 176), (175, 178), (176, 177), (176, 178), (176, 186),
        (177, 178), (177, 186), (177, 187), (178, 179), (179, 180), (179, 182), (180, 181), (181, 182),
        (181, 203), (182, 205), (182, 253), (183, 184), (183, 185), (183, 186), (184, 185), (184, 190),
        (184, 192), (185, 186), (185, 187), (185, 188), (185, 192), (185, 193), (186, 187), (187, 188),
        (188, 189), (188, 193), (189, 193), (189, 194), (189, 202), (189, 203), (189, 218), (190, 191),
        (190, 192), (190, 193), (190, 195), (190, 217), (190, 218), (191, 193), (191, 195), (191, 217),
        (191, 237), (192, 193), (193, 194), (193, 195), (194, 195), (194, 202), (194, 206), (195, 202),
        (195, 206), (195, 208), (195, 237), (195, 242), (196, 197), (196, 198), (196, 199), (196, 200),
        (198, 200), (198, 201), (198, 211), (199, 200), (200, 201), (200, 210), (201, 210), (201, 211),
        (202, 203), (202, 204), (202, 206), (203, 204), (203, 205), (203, 218), (204, 205), (204, 206),
        (204, 209), (205, 209), (205, 302), (206, 207), (206, 208), (206, 209), (207, 208), (207, 209),
        (208, 237), (208, 242), (209, 302), (210, 211), (210, 213), (210, 215), (211, 212), (211, 213),
        (212, 213), (212, 223), (212, 224), (213, 214), (213, 215), (213, 223), (214, 215), (214, 221),
        (214, 222), (214, 223), (215, 216), (215, 219), (215, 221), (216, 217), (216, 219), (217, 218),
        (217, 219), (217, 237), (219, 220), (219, 221), (219, 237), (220, 221), (220, 237), (220, 238),
        (221, 222), (221, 238), (221, 239), (222, 223), (222, 226), (222, 227), (222, 239), (223, 224),
        (223, 226), (223, 229), (224, 225), (224, 229), (225, 229), (225, 230), (225, 231), (225, 232),
        (226, 227), (226, 228), (226, 229), (227, 228), (227, 239), (227, 240), (228, 229), (228, 235),
        (228, 240), (228, 241), (228, 244), (229, 230), (229, 231), (229, 235), (230, 231), (230, 233),
        (230, 234), (230, 235), (231, 232), (231, 233), (232, 233), (232, 336), (232, 337), (232, 338),
        (233, 234), (233, 328), (233, 338), (234, 235), (234, 236), (234, 328), (235, 236), (235, 244),
        (236, 244), (236, 245), (236, 246), (236, 327), (236, 328), (237, 238), (237, 242), (238, 239),
        (238, 242), (239, 240), (239, 241), (239, 242), (239, 243), (240, 241), (241, 243), (241, 244),
        (241, 245), (242, 243), (243, 245), (244, 245), (245, 246), (245, 304), (245, 325), (246, 325),
        (246, 326), (246, 327), (247, 248), (247, 250), (248, 249), (248, 250), (248, 252), (249, 252),
        (249, 262), (249, 264), (250, 251), (250, 252), (251, 252), (251, 253), (252, 253), (252, 254),
        (252, 255), (252, 264), (252, 271), (253, 254), (254, 255), (254, 256), (255, 256), (255, 258),
        (255, 259), (255, 260), (255, 271), (255, 272), (256, 257), (256, 258), (256, 259), (257, 258),
        (257, 311), (257, 365), (258, 259), (258, 312), (259, 260), (259, 261), (259, 279), (259, 280),
        (260, 261), (260, 272), (260, 275), (260, 278), (261, 278), (261, 280), (261, 281), (261, 285),
        (261, 287), (262, 263), (262, 264), (263, 264), (263, 265), (264, 265), (264, 268), (264, 271),
        (265, 266), (265, 267), (265, 268), (266, 267), (267, 268), (267, 270), (268, 269), (268, 270),
        (268, 271), (268, 274), (269, 270), (269, 273), (270, 271), (270, 273), (270, 274), (271, 272),
        (271, 274), (272, 274), (272, 275), (272, 278), (273, 274), (273, 276), (273, 277), (274, 275),
        (274, 276), (275, 276), (275, 278), (276, 277), (276, 278), (276, 285), (277, 284), (277, 285),
        (277, 291), (278, 285), (279, 280), (279, 282), (279, 283), (279, 313), (280, 281), (280, 282),
        (280, 313), (281, 282), (281, 287), (281, 288), (282, 283), (282, 288), (283, 288), (283, 289),
        (283, 313), (284, 285), (284, 286), (284, 291), (285, 286), (285, 287), (285, 289), (286, 289),
        (286, 290), (286, 291), (286, 292), (286, 295), (287, 288), (287, 289), (288, 289), (289, 290),
        (290, 293), (290, 295), (291, 292), (292, 295), (292, 296), (292, 297), (293, 294), (293, 295),
        (293, 300), (294, 295), (294, 299), (294, 301), (295, 297), (295, 299), (296, 297), (296, 298),
        (297, 298), (297, 299), (298, 299), (300, 301), (302, 303), (303, 304), (303, 306), (304, 305),
        (304, 306), (304, 325), (305, 306), (305, 307), (305, 310), (305, 316), (305, 325), (305, 326),
        (306, 310), (307, 308), (307, 310), (307, 316), (308, 309), (308, 310), (308, 311), (308, 312),
        (308, 316), (308, 319), (309, 312), (309, 314), (309, 319), (310, 311), (311, 312), (312, 313),
        (312, 314), (313, 314), (313, 315), (314, 315), (315, 320), (315, 352), (316, 317), (316, 318),
        (316, 319), (316, 326), (316, 327), (317, 318), (317, 321), (317, 327), (317, 331), (318, 319),
        (318, 320), (318, 321), (319, 320), (320, 321), (320, 324), (320, 352), (321, 322), (321, 324),
        (321, 331), (321, 352), (322, 323), (322, 324), (322, 331), (322, 333), (323, 324), (323, 333),
        (323, 334), (323, 354), (323, 355), (324, 352), (324, 353), (324, 354), (325, 326), (326, 327),
        (327, 328), (327, 331), (328, 329), (328, 331), (328, 332), (328, 338), (329, 330), (329, 332),
        (329, 334), (329, 335), (329, 338), (329, 339), (330, 335), (330, 339), (330, 340), (330, 369),
        (331, 332), (331, 333), (332, 333), (332, 334), (333, 334), (334, 335), (334, 355), (334, 369),
        (335, 369), (336, 337), (336, 339), (336, 341), (336, 342), (337, 338), (337, 339), (338, 339),
        (339, 340), (339, 341), (340, 341), (340, 343), (340, 369), (340, 373), (341, 342), (341, 343),
        (342, 343), (342, 344), (342, 346), (343, 344), (343, 373), (344, 345), (344, 346), (344, 373),
        (345, 346), (345, 348), (345, 373), (345, 374), (345, 375), (346, 347), (346, 348), (347, 348),
        (347, 350), (348, 349), (348, 375), (349, 375), (349, 376), (349, 393), (349, 396), (349, 397),
        (349, 398), (350, 351), (352, 353), (353, 354), (353, 356), (353, 357), (354, 355), (354, 356),
        (354, 358), (355, 358), (355, 369), (355, 370), (356, 357), (356, 358), (356, 360), (357, 360),
        (357, 364), (358, 359), (358, 360), (358, 361), (358, 370), (359, 361), (359, 362), (359, 363),
        (359, 370), (359, 371), (360, 361), (360, 364), (361, 362), (361, 364), (362, 363), (362, 367),
        (363, 367), (363, 371), (363, 387), (364, 365), (365, 366), (367, 368), (367, 387), (367, 390),
        (367, 391), (368, 390), (368, 405), (368, 409), (369, 370), (369, 371), (369, 372), (369, 373),
        (370, 371), (371, 372), (371, 382), (371, 387), (372, 373), (372, 374), (372, 380), (372, 382),
        (373, 374), (374, 375), (374, 377), (374, 378), (374, 380), (375, 376), (375, 377), (376, 377),
        (376, 393), (377, 378), (377, 393), (378, 379), (378, 380), (378, 381), (379, 381), (379, 384),
        (380, 381), (380, 382), (380, 383), (381, 383), (381, 384), (381, 385), (382, 383), (382, 386),
        (382, 387), (383, 385), (383, 386), (384, 385), (385, 386), (385, 388), (386, 387), (386, 388),
        (386, 389), (387, 389), (387, 391), (388, 389), (388, 395), (388, 403), (389, 391), (390, 391),
        (390, 392), (391, 392), (392, 403), (392, 409), (393, 394), (393, 402), (394, 402), (395, 402),
        (395, 403), (396, 397), (397, 398), (398, 399), (399, 400), (399, 418), (400, 401), (401, 402),
        (403, 409), (403, 418), (404, 409), (404, 411), (404, 412), (404, 416), (405, 406), (406, 407),
        (407, 408), (408, 411), (408, 412), (408, 419), (409, 410), (409, 411), (410, 411), (411, 412),
        (412, 413), (413, 414), (413, 423), (414, 415), (414, 416), (414, 423), (415, 416), (415, 417),
        (416, 418), (417, 428), (419, 420), (419, 422), (420, 421), (420, 422), (421, 422), (421, 423),
        (422, 423), (422, 424), (422, 425), (422, 426), (423, 424), (424, 425), (425, 426), (426, 427),
        (426, 428), (426, 429), (428, 429),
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
