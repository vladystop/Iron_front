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
        CountryDef { tag: "СЕР", name: "Королевство Сербия", color: [156, 94, 146], manpower: 125.0, treasury: 95.0 }, // 15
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
        CountryDef { tag: "ЧРН", name: "Королевство Черногория", color: [198, 92, 92], manpower: 55.0, treasury: 50.0 }, // 38
        CountryDef { tag: "ГРЕ", name: "Королевство Греция", color: [82, 152, 214], manpower: 120.0, treasury: 95.0 }, // 39
        CountryDef { tag: "БЛГ", name: "Царство Болгария", color: [88, 154, 114], manpower: 135.0, treasury: 105.0 }, // 40
        CountryDef { tag: "РУМ", name: "Королевство Румыния", color: [216, 174, 78], manpower: 150.0, treasury: 115.0 }, // 41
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
        ProvinceDef { name: "Белград и Шумадия", owner: 15, lon: 20.6, lat: 43.9, region: 2, factories: 3, terrain: 2 }, // 202
        ProvinceDef { name: "Южная Сербия и Ниш", owner: 15, lon: 21.7, lat: 42.9, region: 2, factories: 2, terrain: 2 }, // 203
        ProvinceDef { name: "Черногория и Цетине", owner: 38, lon: 19.2, lat: 42.7, region: 2, factories: 2, terrain: 2 }, // 204
        ProvinceDef { name: "Албания и Эпир", owner: 5, lon: 20.0, lat: 40.7, region: 2, factories: 2, terrain: 2 }, // 205
        ProvinceDef { name: "Македония и Салоники", owner: 5, lon: 22.4, lat: 41.0, region: 2, factories: 3, terrain: 2 }, // 206
        ProvinceDef { name: "Константинополь и Фракия", owner: 5, lon: 27.2, lat: 41.2, region: 2, factories: 4, terrain: 0 }, // 207
        ProvinceDef { name: "Фессалия и Лариса", owner: 39, lon: 22.0, lat: 39.4, region: 2, factories: 2, terrain: 2 }, // 208
        ProvinceDef { name: "Аттика и Афины", owner: 39, lon: 22.9, lat: 38.4, region: 2, factories: 3, terrain: 2 }, // 209
        ProvinceDef { name: "Пелопоннес и Морея", owner: 39, lon: 22.0, lat: 37.4, region: 2, factories: 2, terrain: 2 }, // 210
        ProvinceDef { name: "Западная Болгария и София", owner: 40, lon: 23.6, lat: 42.6, region: 2, factories: 3, terrain: 2 }, // 211
        ProvinceDef { name: "Восточная Болгария и Варна", owner: 40, lon: 26.6, lat: 42.9, region: 2, factories: 3, terrain: 0 }, // 212
        ProvinceDef { name: "Валахия и Бухарест", owner: 41, lon: 25.4, lat: 44.4, region: 2, factories: 3, terrain: 0 }, // 213
        ProvinceDef { name: "Молдова и Яссы", owner: 41, lon: 27.2, lat: 46.6, region: 2, factories: 2, terrain: 0 }, // 214
        ProvinceDef { name: "Южная Финляндия и Гельсингфорс", owner: 0, lon: 25.2, lat: 61.2, region: 2, factories: 3, terrain: 1 }, // 215
        ProvinceDef { name: "Северная Финляндия и Оулу", owner: 0, lon: 27.0, lat: 64.8, region: 2, factories: 2, terrain: 1 }, // 216
        ProvinceDef { name: "Карелия и Мурманск", owner: 0, lon: 33.0, lat: 64.5, region: 2, factories: 2, terrain: 1 }, // 217
        ProvinceDef { name: "Петроград и Ингерманландия", owner: 0, lon: 30.4, lat: 59.8, region: 2, factories: 7, terrain: 1 }, // 218
        ProvinceDef { name: "Новгород и Псков", owner: 0, lon: 30.8, lat: 57.8, region: 2, factories: 3, terrain: 1 }, // 219
        ProvinceDef { name: "Эстляндия и Лифляндия", owner: 0, lon: 25.2, lat: 58.2, region: 2, factories: 4, terrain: 0 }, // 220
        ProvinceDef { name: "Курляндия и Ковно", owner: 0, lon: 23.4, lat: 55.8, region: 2, factories: 3, terrain: 0 }, // 221
        ProvinceDef { name: "Варшава и Мазовия", owner: 0, lon: 21.0, lat: 52.4, region: 2, factories: 5, terrain: 0 }, // 222
        ProvinceDef { name: "Лодзь и Калиш", owner: 0, lon: 19.2, lat: 51.5, region: 2, factories: 5, terrain: 0 }, // 223
        ProvinceDef { name: "Вильно и Гродно", owner: 0, lon: 25.2, lat: 54.0, region: 2, factories: 3, terrain: 1 }, // 224
        ProvinceDef { name: "Минск и Полесье", owner: 0, lon: 27.6, lat: 52.8, region: 2, factories: 3, terrain: 1 }, // 225
        ProvinceDef { name: "Могилёв и Витебск", owner: 0, lon: 30.4, lat: 54.6, region: 2, factories: 3, terrain: 1 }, // 226
        ProvinceDef { name: "Смоленск", owner: 0, lon: 32.6, lat: 55.0, region: 2, factories: 3, terrain: 1 }, // 227
        ProvinceDef { name: "Тверь и Ярославль", owner: 0, lon: 36.8, lat: 57.6, region: 2, factories: 4, terrain: 1 }, // 228
        ProvinceDef { name: "Архангельск и Двина", owner: 0, lon: 42.5, lat: 64.2, region: 2, factories: 2, terrain: 1 }, // 229
        ProvinceDef { name: "Вологда и Коми", owner: 0, lon: 48.0, lat: 61.5, region: 2, factories: 2, terrain: 1 }, // 230
        ProvinceDef { name: "Москва и Подмосковье", owner: 0, lon: 37.6, lat: 55.8, region: 2, factories: 8, terrain: 1 }, // 231
        ProvinceDef { name: "Тула и Орёл", owner: 0, lon: 36.8, lat: 53.4, region: 2, factories: 4, terrain: 0 }, // 232
        ProvinceDef { name: "Воронеж и Курск", owner: 0, lon: 38.5, lat: 51.2, region: 2, factories: 4, terrain: 0 }, // 233
        ProvinceDef { name: "Нижний Новгород и Владимир", owner: 0, lon: 43.5, lat: 56.2, region: 2, factories: 5, terrain: 1 }, // 234
        ProvinceDef { name: "Казань и Средняя Волга", owner: 0, lon: 49.0, lat: 55.6, region: 2, factories: 4, terrain: 1 }, // 235
        ProvinceDef { name: "Вятка", owner: 0, lon: 50.5, lat: 58.5, region: 2, factories: 3, terrain: 1 }, // 236
        ProvinceDef { name: "Пермь и Северный Урал", owner: 0, lon: 56.5, lat: 59.5, region: 2, factories: 5, terrain: 2 }, // 237
        ProvinceDef { name: "Уфа и Южный Урал", owner: 0, lon: 56.5, lat: 54.5, region: 2, factories: 5, terrain: 2 }, // 238
        ProvinceDef { name: "Самара и Оренбург", owner: 0, lon: 52.5, lat: 52.2, region: 2, factories: 3, terrain: 0 }, // 239
        ProvinceDef { name: "Саратов и Пенза", owner: 0, lon: 45.5, lat: 52.2, region: 2, factories: 3, terrain: 0 }, // 240
        ProvinceDef { name: "Царицын и Астрахань", owner: 0, lon: 46.0, lat: 48.2, region: 2, factories: 3, terrain: 0 }, // 241
        ProvinceDef { name: "Волынь и Подолия", owner: 0, lon: 27.2, lat: 49.8, region: 2, factories: 3, terrain: 0 }, // 242
        ProvinceDef { name: "Киев", owner: 0, lon: 30.6, lat: 50.2, region: 2, factories: 5, terrain: 0 }, // 243
        ProvinceDef { name: "Чернигов и Полтава", owner: 0, lon: 33.4, lat: 50.6, region: 2, factories: 4, terrain: 0 }, // 244
        ProvinceDef { name: "Харьков", owner: 0, lon: 36.2, lat: 49.8, region: 2, factories: 5, terrain: 0 }, // 245
        ProvinceDef { name: "Екатеринослав и Донбасс", owner: 0, lon: 36.8, lat: 48.0, region: 2, factories: 6, terrain: 0 }, // 246
        ProvinceDef { name: "Одесса и Херсон", owner: 0, lon: 31.2, lat: 47.0, region: 2, factories: 4, terrain: 0 }, // 247
        ProvinceDef { name: "Крым и Таврия", owner: 0, lon: 34.2, lat: 45.6, region: 2, factories: 3, terrain: 0 }, // 248
        ProvinceDef { name: "Область Войска Донского", owner: 0, lon: 40.8, lat: 48.2, region: 2, factories: 4, terrain: 0 }, // 249
        ProvinceDef { name: "Кубань и Ставрополь", owner: 0, lon: 40.5, lat: 45.2, region: 2, factories: 3, terrain: 0 }, // 250
        ProvinceDef { name: "Терская область и Дагестан", owner: 0, lon: 45.5, lat: 43.4, region: 2, factories: 2, terrain: 2 }, // 251
        ProvinceDef { name: "Испанское Марокко и Риф", owner: 10, lon: -4.5, lat: 35.1, region: 4, factories: 1, terrain: 2 }, // 252
        ProvinceDef { name: "Фес и Центральное Марокко", owner: 3, lon: -5.5, lat: 32.5, region: 4, factories: 2, terrain: 2 }, // 253
        ProvinceDef { name: "Марракеш и Атлас", owner: 3, lon: -8.2, lat: 30.5, region: 4, factories: 2, terrain: 2 }, // 254
        ProvinceDef { name: "Западный Алжир и Оран", owner: 3, lon: 0.5, lat: 33.0, region: 4, factories: 2, terrain: 2 }, // 255
        ProvinceDef { name: "Восточный Алжир и Константина", owner: 3, lon: 6.0, lat: 34.5, region: 4, factories: 2, terrain: 2 }, // 256
        ProvinceDef { name: "Алжирская Сахара", owner: 3, lon: 3.5, lat: 26.5, region: 4, factories: 1, terrain: 3 }, // 257
        ProvinceDef { name: "Тунис", owner: 3, lon: 9.5, lat: 34.5, region: 4, factories: 2, terrain: 0 }, // 258
        ProvinceDef { name: "Триполитания", owner: 5, lon: 13.5, lat: 30.5, region: 4, factories: 1, terrain: 3 }, // 259
        ProvinceDef { name: "Феццан", owner: 5, lon: 15.5, lat: 24.5, region: 4, factories: 1, terrain: 3 }, // 260
        ProvinceDef { name: "Киренаика", owner: 5, lon: 21.5, lat: 29.0, region: 4, factories: 1, terrain: 3 }, // 261
        ProvinceDef { name: "Нижний Египет и Каир", owner: 4, lon: 30.5, lat: 29.5, region: 4, factories: 3, terrain: 3 }, // 262
        ProvinceDef { name: "Верхний Египет и Асуан", owner: 4, lon: 31.5, lat: 24.0, region: 4, factories: 2, terrain: 3 }, // 263
        ProvinceDef { name: "Северный Судан и Хартум", owner: 4, lon: 32.0, lat: 17.5, region: 4, factories: 2, terrain: 3 }, // 264
        ProvinceDef { name: "Дарфур и Кордофан", owner: 4, lon: 26.5, lat: 13.5, region: 4, factories: 1, terrain: 3 }, // 265
        ProvinceDef { name: "Южный Судан", owner: 4, lon: 30.0, lat: 8.0, region: 4, factories: 1, terrain: 4 }, // 266
        ProvinceDef { name: "Мавритания", owner: 3, lon: -12.5, lat: 19.5, region: 4, factories: 1, terrain: 3 }, // 267
        ProvinceDef { name: "Сенегал и Дакар", owner: 3, lon: -14.5, lat: 14.2, region: 4, factories: 2, terrain: 0 }, // 268
        ProvinceDef { name: "Французский Судан и Тимбукту", owner: 3, lon: -4.5, lat: 16.5, region: 4, factories: 2, terrain: 3 }, // 269
        ProvinceDef { name: "Гвинея и Конакри", owner: 3, lon: -11.5, lat: 10.5, region: 4, factories: 1, terrain: 4 }, // 270
        ProvinceDef { name: "Либерия", owner: 33, lon: -9.2, lat: 6.5, region: 4, factories: 2, terrain: 4 }, // 271
        ProvinceDef { name: "Берег Слоновой Кости", owner: 3, lon: -5.2, lat: 7.5, region: 4, factories: 2, terrain: 4 }, // 272
        ProvinceDef { name: "Верхняя Вольта", owner: 3, lon: -2.0, lat: 12.2, region: 4, factories: 1, terrain: 0 }, // 273
        ProvinceDef { name: "Тоголенд", owner: 1, lon: 0.8, lat: 8.2, region: 4, factories: 1, terrain: 4 }, // 274
        ProvinceDef { name: "Дагомея", owner: 3, lon: 2.2, lat: 9.5, region: 4, factories: 1, terrain: 4 }, // 275
        ProvinceDef { name: "Нигер", owner: 3, lon: 8.5, lat: 18.5, region: 4, factories: 1, terrain: 3 }, // 276
        ProvinceDef { name: "Чад", owner: 3, lon: 15.0, lat: 15.5, region: 4, factories: 1, terrain: 3 }, // 277
        ProvinceDef { name: "Западная Нигерия и Лагос", owner: 4, lon: 5.2, lat: 6.2, region: 4, factories: 2, terrain: 4 }, // 278
        ProvinceDef { name: "Северная Нигерия и Кано", owner: 4, lon: 7.8, lat: 11.4, region: 4, factories: 2, terrain: 0 }, // 279
        ProvinceDef { name: "Северный Камерун", owner: 1, lon: 13.5, lat: 9.5, region: 4, factories: 1, terrain: 0 }, // 280
        ProvinceDef { name: "Южный Камерун и Дуала", owner: 1, lon: 12.5, lat: 4.2, region: 4, factories: 2, terrain: 4 }, // 281
        ProvinceDef { name: "Габон и Среднее Конго", owner: 3, lon: 13.0, lat: -1.5, region: 4, factories: 1, terrain: 4 }, // 282
        ProvinceDef { name: "Убанги-Шари", owner: 3, lon: 16.0, lat: 6.5, region: 4, factories: 1, terrain: 4 }, // 283
        ProvinceDef { name: "Итальянская Эритрея", owner: 6, lon: 39.2, lat: 15.2, region: 4, factories: 1, terrain: 2 }, // 284
        ProvinceDef { name: "Тигре и Амхара", owner: 17, lon: 38.5, lat: 11.2, region: 4, factories: 2, terrain: 2 }, // 285
        ProvinceDef { name: "Аддис-Абеба и Шоа", owner: 17, lon: 39.2, lat: 7.8, region: 4, factories: 3, terrain: 2 }, // 286
        ProvinceDef { name: "Огаден", owner: 17, lon: 44.2, lat: 7.2, region: 4, factories: 1, terrain: 3 }, // 287
        ProvinceDef { name: "Итальянское Сомали", owner: 6, lon: 48.0, lat: 5.5, region: 4, factories: 1, terrain: 3 }, // 288
        ProvinceDef { name: "Нижнее Конго и Леопольдвиль", owner: 12, lon: 17.5, lat: -4.5, region: 4, factories: 2, terrain: 4 }, // 289
        ProvinceDef { name: "Экваториальное Конго", owner: 12, lon: 22.5, lat: 0.5, region: 4, factories: 1, terrain: 4 }, // 290
        ProvinceDef { name: "Катанга и Киву", owner: 12, lon: 26.5, lat: -7.5, region: 4, factories: 2, terrain: 4 }, // 291
        ProvinceDef { name: "Уганда", owner: 4, lon: 32.5, lat: 1.5, region: 4, factories: 1, terrain: 4 }, // 292
        ProvinceDef { name: "Британская Восточная Африка", owner: 4, lon: 37.5, lat: 0.0, region: 4, factories: 2, terrain: 1 }, // 293
        ProvinceDef { name: "Северная Герм. Вост. Африка", owner: 1, lon: 34.5, lat: -4.2, region: 4, factories: 2, terrain: 1 }, // 294
        ProvinceDef { name: "Южная Герм. Вост. Африка", owner: 1, lon: 35.5, lat: -8.8, region: 4, factories: 1, terrain: 1 }, // 295
        ProvinceDef { name: "Северная Ангола и Луанда", owner: 11, lon: 16.5, lat: -9.5, region: 4, factories: 1, terrain: 1 }, // 296
        ProvinceDef { name: "Южная Ангола", owner: 11, lon: 17.5, lat: -15.0, region: 4, factories: 1, terrain: 1 }, // 297
        ProvinceDef { name: "Северный Мозамбик", owner: 11, lon: 36.5, lat: -14.5, region: 4, factories: 1, terrain: 1 }, // 298
        ProvinceDef { name: "Южный Мозамбик", owner: 11, lon: 34.0, lat: -22.5, region: 4, factories: 1, terrain: 1 }, // 299
        ProvinceDef { name: "Северная и Южная Родезия", owner: 4, lon: 28.5, lat: -16.5, region: 4, factories: 2, terrain: 1 }, // 300
        ProvinceDef { name: "Герм. Юго-Зап. Африка", owner: 1, lon: 16.5, lat: -22.5, region: 4, factories: 1, terrain: 3 }, // 301
        ProvinceDef { name: "Бечуаналенд", owner: 4, lon: 24.0, lat: -22.5, region: 4, factories: 1, terrain: 3 }, // 302
        ProvinceDef { name: "Капская колония и Кейптаун", owner: 4, lon: 21.5, lat: -31.5, region: 4, factories: 3, terrain: 0 }, // 303
        ProvinceDef { name: "Трансвааль и Наталь", owner: 4, lon: 28.5, lat: -27.0, region: 4, factories: 4, terrain: 0 }, // 304
        ProvinceDef { name: "Северный Мадагаскар", owner: 3, lon: 47.8, lat: -16.5, region: 5, factories: 1, terrain: 4 }, // 305
        ProvinceDef { name: "Южный Мадагаскар", owner: 3, lon: 45.8, lat: -22.0, region: 5, factories: 1, terrain: 4 }, // 306
        ProvinceDef { name: "Западная Анатолия и Смирна", owner: 5, lon: 29.0, lat: 38.8, region: 6, factories: 3, terrain: 2 }, // 307
        ProvinceDef { name: "Центральная Анатолия и Анкара", owner: 5, lon: 33.5, lat: 39.5, region: 6, factories: 3, terrain: 2 }, // 308
        ProvinceDef { name: "Понт и Трапезунд", owner: 5, lon: 38.5, lat: 40.5, region: 6, factories: 2, terrain: 2 }, // 309
        ProvinceDef { name: "Западная Армения и Эрзурум", owner: 5, lon: 41.5, lat: 39.0, region: 6, factories: 2, terrain: 2 }, // 310
        ProvinceDef { name: "Киликия и Адана", owner: 5, lon: 35.5, lat: 37.2, region: 6, factories: 2, terrain: 2 }, // 311
        ProvinceDef { name: "Курдистан и Мосул", owner: 5, lon: 43.5, lat: 36.0, region: 6, factories: 2, terrain: 2 }, // 312
        ProvinceDef { name: "Месопотамия и Багдад", owner: 5, lon: 44.5, lat: 33.0, region: 6, factories: 2, terrain: 3 }, // 313
        ProvinceDef { name: "Басра и Кувейт", owner: 5, lon: 47.5, lat: 30.0, region: 6, factories: 2, terrain: 3 }, // 314
        ProvinceDef { name: "Сирия и Дамаск", owner: 5, lon: 37.5, lat: 34.5, region: 6, factories: 2, terrain: 3 }, // 315
        ProvinceDef { name: "Палестина и Иерусалим", owner: 5, lon: 35.5, lat: 31.5, region: 6, factories: 2, terrain: 3 }, // 316
        ProvinceDef { name: "Хиджаз и Мекка", owner: 5, lon: 39.5, lat: 24.0, region: 6, factories: 1, terrain: 3 }, // 317
        ProvinceDef { name: "Йемен и Асир", owner: 5, lon: 43.5, lat: 16.5, region: 6, factories: 1, terrain: 2 }, // 318
        ProvinceDef { name: "Неджд и Хаса", owner: 5, lon: 48.5, lat: 23.5, region: 6, factories: 1, terrain: 3 }, // 319
        ProvinceDef { name: "Оман и Маскат", owner: 36, lon: 56.5, lat: 21.5, region: 6, factories: 1, terrain: 3 }, // 320
        ProvinceDef { name: "Тебриз и Азербайджан", owner: 16, lon: 47.0, lat: 37.5, region: 6, factories: 2, terrain: 2 }, // 321
        ProvinceDef { name: "Гилян и Мазендеран", owner: 16, lon: 51.5, lat: 36.5, region: 6, factories: 2, terrain: 2 }, // 322
        ProvinceDef { name: "Тегеран и Центральная Персия", owner: 16, lon: 52.5, lat: 33.5, region: 6, factories: 3, terrain: 2 }, // 323
        ProvinceDef { name: "Хузестан и Исфахан", owner: 16, lon: 50.5, lat: 30.5, region: 6, factories: 2, terrain: 3 }, // 324
        ProvinceDef { name: "Фарс и Керман", owner: 16, lon: 56.0, lat: 28.5, region: 6, factories: 1, terrain: 3 }, // 325
        ProvinceDef { name: "Хорасан и Мешхед", owner: 16, lon: 59.0, lat: 34.5, region: 6, factories: 2, terrain: 3 }, // 326
        ProvinceDef { name: "Герат и Западный Афганистан", owner: 32, lon: 62.2, lat: 34.3, region: 6, factories: 1, terrain: 2 }, // 327
        ProvinceDef { name: "Кабул и Гиндукуш", owner: 32, lon: 69.2, lat: 35.8, region: 6, factories: 2, terrain: 2 }, // 328
        ProvinceDef { name: "Кандагар и Южный Афганистан", owner: 32, lon: 65.8, lat: 31.2, region: 6, factories: 2, terrain: 2 }, // 329
        ProvinceDef { name: "Кутаис и Батум", owner: 0, lon: 42.5, lat: 42.2, region: 6, factories: 3, terrain: 2 }, // 330
        ProvinceDef { name: "Тифлис и Эривань", owner: 0, lon: 45.2, lat: 41.0, region: 6, factories: 3, terrain: 2 }, // 331
        ProvinceDef { name: "Баку и Елизаветполь", owner: 0, lon: 48.0, lat: 40.2, region: 6, factories: 4, terrain: 2 }, // 332
        ProvinceDef { name: "Уральск и Тургай", owner: 0, lon: 58.5, lat: 49.5, region: 6, factories: 2, terrain: 0 }, // 333
        ProvinceDef { name: "Акмолинск", owner: 0, lon: 69.5, lat: 51.5, region: 6, factories: 2, terrain: 0 }, // 334
        ProvinceDef { name: "Семипалатинск", owner: 0, lon: 78.5, lat: 49.5, region: 6, factories: 2, terrain: 0 }, // 335
        ProvinceDef { name: "Закаспийская область", owner: 0, lon: 58.0, lat: 39.5, region: 6, factories: 2, terrain: 3 }, // 336
        ProvinceDef { name: "Сырдарья и Арал", owner: 0, lon: 63.5, lat: 44.5, region: 6, factories: 2, terrain: 3 }, // 337
        ProvinceDef { name: "Самарканд и Бухара", owner: 0, lon: 66.5, lat: 39.5, region: 6, factories: 2, terrain: 3 }, // 338
        ProvinceDef { name: "Ташкент и Фергана", owner: 0, lon: 71.5, lat: 41.5, region: 6, factories: 3, terrain: 2 }, // 339
        ProvinceDef { name: "Семиречье и Верный", owner: 0, lon: 77.5, lat: 44.5, region: 6, factories: 2, terrain: 2 }, // 340
        ProvinceDef { name: "Обдорск и Север Тобольска", owner: 0, lon: 72.0, lat: 67.5, region: 6, factories: 1, terrain: 1 }, // 341
        ProvinceDef { name: "Тобольск и Сургут", owner: 0, lon: 68.5, lat: 61.0, region: 6, factories: 2, terrain: 1 }, // 342
        ProvinceDef { name: "Тюмень и Курган", owner: 0, lon: 66.5, lat: 56.0, region: 6, factories: 3, terrain: 0 }, // 343
        ProvinceDef { name: "Омск и Бараба", owner: 0, lon: 75.5, lat: 55.5, region: 6, factories: 3, terrain: 0 }, // 344
        ProvinceDef { name: "Барнаул и Алтай", owner: 0, lon: 82.5, lat: 53.5, region: 6, factories: 3, terrain: 2 }, // 345
        ProvinceDef { name: "Томск и Новониколаевск", owner: 0, lon: 84.5, lat: 58.5, region: 6, factories: 3, terrain: 1 }, // 346
        ProvinceDef { name: "Туруханск и Таймыр", owner: 0, lon: 92.0, lat: 69.0, region: 6, factories: 1, terrain: 1 }, // 347
        ProvinceDef { name: "Енисейск и Красноярск", owner: 0, lon: 93.5, lat: 60.0, region: 6, factories: 2, terrain: 1 }, // 348
        ProvinceDef { name: "Иркутск и Байкал", owner: 0, lon: 105.5, lat: 56.5, region: 6, factories: 3, terrain: 1 }, // 349
        ProvinceDef { name: "Забайкалье и Чита", owner: 0, lon: 116.0, lat: 53.0, region: 6, factories: 2, terrain: 2 }, // 350
        ProvinceDef { name: "Западная Якутия и Вилюй", owner: 0, lon: 118.0, lat: 65.0, region: 6, factories: 1, terrain: 1 }, // 351
        ProvinceDef { name: "Восточная Якутия и Алдан", owner: 0, lon: 133.0, lat: 63.0, region: 6, factories: 2, terrain: 1 }, // 352
        ProvinceDef { name: "Амурская область", owner: 0, lon: 130.5, lat: 53.5, region: 6, factories: 2, terrain: 1 }, // 353
        ProvinceDef { name: "Приморье и Владивосток", owner: 0, lon: 134.5, lat: 46.0, region: 6, factories: 3, terrain: 1 }, // 354
        ProvinceDef { name: "Охотск и Колыма", owner: 0, lon: 148.0, lat: 62.5, region: 6, factories: 1, terrain: 2 }, // 355
        ProvinceDef { name: "Камчатка и Чукотка", owner: 0, lon: 164.0, lat: 61.0, region: 6, factories: 1, terrain: 2 }, // 356
        ProvinceDef { name: "Белуджистан и Кветта", owner: 4, lon: 65.5, lat: 27.5, region: 6, factories: 1, terrain: 3 }, // 357
        ProvinceDef { name: "Синд и Карачи", owner: 4, lon: 69.5, lat: 26.0, region: 6, factories: 2, terrain: 3 }, // 358
        ProvinceDef { name: "Пенджаб и Лахор", owner: 4, lon: 74.0, lat: 31.0, region: 6, factories: 4, terrain: 0 }, // 359
        ProvinceDef { name: "Кашмир", owner: 4, lon: 76.5, lat: 34.2, region: 6, factories: 2, terrain: 2 }, // 360
        ProvinceDef { name: "Раджпутана", owner: 4, lon: 74.0, lat: 26.5, region: 6, factories: 3, terrain: 3 }, // 361
        ProvinceDef { name: "Гуджарат и Бомбей", owner: 4, lon: 73.0, lat: 20.5, region: 6, factories: 4, terrain: 0 }, // 362
        ProvinceDef { name: "Дели и Соединённые провинции", owner: 4, lon: 79.5, lat: 27.2, region: 6, factories: 5, terrain: 0 }, // 363
        ProvinceDef { name: "Непал и Бутан", owner: 37, lon: 86.0, lat: 27.8, region: 6, factories: 2, terrain: 2 }, // 364
        ProvinceDef { name: "Центральные провинции", owner: 4, lon: 79.5, lat: 22.0, region: 6, factories: 3, terrain: 1 }, // 365
        ProvinceDef { name: "Бихар и Орисса", owner: 4, lon: 85.0, lat: 22.5, region: 6, factories: 3, terrain: 0 }, // 366
        ProvinceDef { name: "Бенгалия и Калькутта", owner: 4, lon: 89.5, lat: 24.2, region: 6, factories: 5, terrain: 0 }, // 367
        ProvinceDef { name: "Ассам", owner: 4, lon: 93.5, lat: 26.2, region: 6, factories: 2, terrain: 4 }, // 368
        ProvinceDef { name: "Хайдарабад и Декан", owner: 4, lon: 77.5, lat: 17.0, region: 6, factories: 3, terrain: 0 }, // 369
        ProvinceDef { name: "Мадрас и Южная Индия", owner: 4, lon: 78.2, lat: 11.5, region: 6, factories: 3, terrain: 0 }, // 370
        ProvinceDef { name: "Цейлон", owner: 4, lon: 80.6, lat: 7.5, region: 6, factories: 2, terrain: 4 }, // 371
        ProvinceDef { name: "Бирма и Рангун", owner: 4, lon: 96.2, lat: 20.5, region: 6, factories: 3, terrain: 4 }, // 372
        ProvinceDef { name: "Британская Малайя и Сингапур", owner: 4, lon: 101.5, lat: 4.5, region: 6, factories: 3, terrain: 4 }, // 373
        ProvinceDef { name: "Кашгария и Илийский край", owner: 9, lon: 83.5, lat: 41.5, region: 6, factories: 1, terrain: 3 }, // 374
        ProvinceDef { name: "Западный Тибет", owner: 9, lon: 84.0, lat: 32.5, region: 6, factories: 1, terrain: 2 }, // 375
        ProvinceDef { name: "Лхаса и Восточный Тибет", owner: 9, lon: 93.5, lat: 31.0, region: 6, factories: 1, terrain: 2 }, // 376
        ProvinceDef { name: "Цинхай и Ганьсу", owner: 9, lon: 99.5, lat: 36.5, region: 6, factories: 2, terrain: 2 }, // 377
        ProvinceDef { name: "Внешняя Монголия и Урга", owner: 9, lon: 103.5, lat: 47.0, region: 6, factories: 1, terrain: 3 }, // 378
        ProvinceDef { name: "Внутренняя Монголия", owner: 9, lon: 112.0, lat: 42.5, region: 6, factories: 2, terrain: 3 }, // 379
        ProvinceDef { name: "Хэйлунцзян и Цицикар", owner: 9, lon: 125.5, lat: 48.5, region: 6, factories: 2, terrain: 1 }, // 380
        ProvinceDef { name: "Гирин и Харбин", owner: 9, lon: 128.0, lat: 44.5, region: 6, factories: 3, terrain: 1 }, // 381
        ProvinceDef { name: "Фэнтянь и Мукден", owner: 9, lon: 123.0, lat: 41.8, region: 6, factories: 4, terrain: 0 }, // 382
        ProvinceDef { name: "Чжили и Пекин", owner: 9, lon: 116.5, lat: 39.2, region: 6, factories: 5, terrain: 0 }, // 383
        ProvinceDef { name: "Шаньдун и Цзинань", owner: 9, lon: 118.5, lat: 36.2, region: 6, factories: 4, terrain: 0 }, // 384
        ProvinceDef { name: "Шаньси и Шэньси", owner: 9, lon: 110.0, lat: 36.0, region: 6, factories: 3, terrain: 2 }, // 385
        ProvinceDef { name: "Хэнань и Аньхой", owner: 9, lon: 115.5, lat: 33.0, region: 6, factories: 4, terrain: 0 }, // 386
        ProvinceDef { name: "Сычуань и Чэнду", owner: 9, lon: 104.5, lat: 30.5, region: 6, factories: 3, terrain: 2 }, // 387
        ProvinceDef { name: "Хубэй и Ухань", owner: 9, lon: 112.5, lat: 30.8, region: 6, factories: 4, terrain: 0 }, // 388
        ProvinceDef { name: "Цзянсу и Шанхай", owner: 9, lon: 119.5, lat: 31.8, region: 6, factories: 5, terrain: 0 }, // 389
        ProvinceDef { name: "Чжэцзян и Цзянси", owner: 9, lon: 117.5, lat: 28.0, region: 6, factories: 4, terrain: 2 }, // 390
        ProvinceDef { name: "Хунань и Гуйчжоу", owner: 9, lon: 109.5, lat: 27.0, region: 6, factories: 3, terrain: 2 }, // 391
        ProvinceDef { name: "Юньнань и Куньмин", owner: 9, lon: 102.5, lat: 24.5, region: 6, factories: 2, terrain: 2 }, // 392
        ProvinceDef { name: "Фуцзянь и Гуандун", owner: 9, lon: 115.5, lat: 24.2, region: 6, factories: 5, terrain: 0 }, // 393
        ProvinceDef { name: "Гуанси и Наньнин", owner: 9, lon: 109.0, lat: 23.2, region: 6, factories: 2, terrain: 2 }, // 394
        ProvinceDef { name: "Сиам и Бангкок", owner: 22, lon: 101.0, lat: 15.0, region: 6, factories: 2, terrain: 4 }, // 395
        ProvinceDef { name: "Тонкин и Лаос", owner: 3, lon: 104.5, lat: 20.5, region: 6, factories: 2, terrain: 4 }, // 396
        ProvinceDef { name: "Аннам и Сайгон", owner: 3, lon: 107.0, lat: 13.5, region: 6, factories: 2, terrain: 4 }, // 397
        ProvinceDef { name: "Северная Корея", owner: 8, lon: 126.5, lat: 39.5, region: 6, factories: 2, terrain: 2 }, // 398
        ProvinceDef { name: "Южная Корея и Сеул", owner: 8, lon: 128.0, lat: 36.0, region: 6, factories: 2, terrain: 2 }, // 399
        ProvinceDef { name: "Тайвань", owner: 8, lon: 121.0, lat: 23.6, region: 6, factories: 2, terrain: 2 }, // 400
        ProvinceDef { name: "Карафуто (Южный Сахалин)", owner: 8, lon: 142.6, lat: 49.0, region: 6, factories: 1, terrain: 1 }, // 401
        ProvinceDef { name: "Хоккайдо", owner: 8, lon: 142.5, lat: 43.3, region: 7, factories: 2, terrain: 2 }, // 402
        ProvinceDef { name: "Тохоку и Сев. Хонсю", owner: 8, lon: 140.8, lat: 39.5, region: 7, factories: 3, terrain: 2 }, // 403
        ProvinceDef { name: "Канто и Токио", owner: 8, lon: 139.6, lat: 36.0, region: 7, factories: 6, terrain: 0 }, // 404
        ProvinceDef { name: "Тюбу и Нагоя", owner: 8, lon: 137.0, lat: 35.5, region: 7, factories: 4, terrain: 2 }, // 405
        ProvinceDef { name: "Кансай и Осака", owner: 8, lon: 134.5, lat: 34.6, region: 7, factories: 5, terrain: 2 }, // 406
        ProvinceDef { name: "Кюсю и Сикоку", owner: 8, lon: 131.2, lat: 32.8, region: 7, factories: 3, terrain: 2 }, // 407
        ProvinceDef { name: "Лусон и Манила", owner: 7, lon: 121.2, lat: 15.5, region: 8, factories: 2, terrain: 4 }, // 408
        ProvinceDef { name: "Минданао и Висайи", owner: 7, lon: 124.2, lat: 7.5, region: 8, factories: 1, terrain: 4 }, // 409
        ProvinceDef { name: "Северная Суматра и Ачех", owner: 13, lon: 98.5, lat: 2.5, region: 8, factories: 2, terrain: 4 }, // 410
        ProvinceDef { name: "Южная Суматра", owner: 13, lon: 103.5, lat: -3.5, region: 8, factories: 2, terrain: 4 }, // 411
        ProvinceDef { name: "Западная Ява и Батавия", owner: 13, lon: 107.8, lat: -6.9, region: 8, factories: 3, terrain: 4 }, // 412
        ProvinceDef { name: "Восточная Ява и Сурабая", owner: 13, lon: 112.2, lat: -7.6, region: 8, factories: 2, terrain: 4 }, // 413
        ProvinceDef { name: "Британское Борнео", owner: 4, lon: 115.5, lat: 4.5, region: 8, factories: 2, terrain: 4 }, // 414
        ProvinceDef { name: "Западное Борнео", owner: 13, lon: 111.5, lat: -1.0, region: 8, factories: 1, terrain: 4 }, // 415
        ProvinceDef { name: "Восточное Борнео", owner: 13, lon: 116.2, lat: -1.2, region: 8, factories: 2, terrain: 4 }, // 416
        ProvinceDef { name: "Сулавеси (Целебес)", owner: 13, lon: 121.5, lat: -2.0, region: 8, factories: 1, terrain: 4 }, // 417
        ProvinceDef { name: "Западная Новая Гвинея", owner: 13, lon: 136.5, lat: -4.5, region: 8, factories: 1, terrain: 4 }, // 418
        ProvinceDef { name: "Германская Новая Гвинея", owner: 1, lon: 145.5, lat: -6.5, region: 8, factories: 1, terrain: 4 }, // 419
        ProvinceDef { name: "Архипелаг Бисмарка и Соломоновы", owner: 1, lon: 153.0, lat: -7.0, region: 8, factories: 1, terrain: 4 }, // 420
        ProvinceDef { name: "Каролинские и Марианские о-ва", owner: 1, lon: 148.0, lat: 10.5, region: 8, factories: 1, terrain: 4 }, // 421
        ProvinceDef { name: "Новая Каледония и Фиджи", owner: 3, lon: 171.0, lat: -19.5, region: 8, factories: 1, terrain: 4 }, // 422
        ProvinceDef { name: "Гавайские острова", owner: 7, lon: -157.5, lat: 20.5, region: 8, factories: 2, terrain: 2 }, // 423
        ProvinceDef { name: "Западная Австралия и Перт", owner: 4, lon: 118.5, lat: -29.5, region: 9, factories: 2, terrain: 3 }, // 424
        ProvinceDef { name: "Пилбара и Кимберли", owner: 4, lon: 123.5, lat: -19.5, region: 9, factories: 1, terrain: 3 }, // 425
        ProvinceDef { name: "Северная территория и Дарвин", owner: 4, lon: 133.5, lat: -16.5, region: 9, factories: 1, terrain: 3 }, // 426
        ProvinceDef { name: "Южная Австралия и Аделаида", owner: 4, lon: 136.5, lat: -31.0, region: 9, factories: 2, terrain: 3 }, // 427
        ProvinceDef { name: "Северный Квинсленд", owner: 4, lon: 144.5, lat: -18.5, region: 9, factories: 2, terrain: 4 }, // 428
        ProvinceDef { name: "Южный Квинсленд и Брисбен", owner: 4, lon: 148.5, lat: -26.0, region: 9, factories: 2, terrain: 0 }, // 429
        ProvinceDef { name: "Новый Южный Уэльс и Сидней", owner: 4, lon: 147.5, lat: -32.5, region: 9, factories: 4, terrain: 0 }, // 430
        ProvinceDef { name: "Виктория и Мельбурн", owner: 4, lon: 144.5, lat: -37.2, region: 9, factories: 3, terrain: 0 }, // 431
        ProvinceDef { name: "Тасмания", owner: 4, lon: 146.5, lat: -42.0, region: 9, factories: 1, terrain: 1 }, // 432
        ProvinceDef { name: "Северный остров (Окленд)", owner: 4, lon: 175.5, lat: -38.5, region: 10, factories: 2, terrain: 2 }, // 433
        ProvinceDef { name: "Южный остров (Крайстчерч)", owner: 4, lon: 170.5, lat: -43.5, region: 10, factories: 2, terrain: 2 }, // 434
    ]
}

pub fn province_links() -> Vec<(usize, usize)> {
    vec![
        (0, 1), (0, 2), (1, 356), (2, 3), (2, 4), (3, 4), (3, 5), (3, 6),
        (4, 5), (4, 14), (5, 6), (5, 14), (5, 19), (5, 20), (6, 7), (6, 20),
        (6, 26), (7, 8), (7, 26), (7, 34), (8, 9), (8, 10), (8, 11), (8, 34),
        (8, 39), (8, 41), (9, 10), (9, 41), (9, 43), (9, 52), (9, 53), (10, 11),
        (10, 53), (10, 54), (10, 55), (11, 12), (11, 13), (11, 55), (12, 13), (13, 55),
        (13, 134), (14, 15), (14, 19), (15, 16), (15, 18), (15, 19), (16, 17), (16, 18),
        (17, 18), (17, 23), (17, 56), (17, 423), (18, 19), (18, 22), (18, 23), (19, 20),
        (19, 21), (19, 22), (20, 21), (20, 26), (21, 22), (21, 25), (21, 26), (21, 27),
        (21, 28), (22, 23), (22, 24), (22, 25), (23, 24), (23, 56), (23, 57), (24, 25),
        (24, 29), (24, 30), (24, 31), (24, 57), (24, 58), (25, 27), (25, 28), (25, 29),
        (26, 27), (26, 34), (27, 28), (27, 34), (27, 35), (28, 29), (28, 35), (29, 30),
        (29, 35), (29, 36), (30, 31), (30, 32), (30, 36), (30, 37), (31, 32), (31, 33),
        (31, 58), (31, 59), (32, 33), (32, 37), (32, 38), (33, 38), (33, 59), (33, 61),
        (34, 35), (34, 39), (35, 36), (35, 39), (35, 40), (36, 37), (36, 40), (36, 45),
        (37, 38), (37, 45), (37, 46), (38, 46), (39, 40), (39, 41), (40, 41), (40, 42),
        (40, 44), (40, 45), (41, 42), (41, 43), (42, 43), (42, 44), (43, 44), (43, 50),
        (43, 51), (43, 52), (44, 45), (44, 50), (44, 51), (45, 46), (45, 47), (45, 49),
        (45, 50), (46, 47), (47, 49), (48, 49), (48, 70), (49, 50), (50, 51), (51, 52),
        (52, 53), (53, 54), (53, 130), (54, 55), (56, 57), (56, 60), (57, 58), (57, 60),
        (58, 59), (58, 60), (59, 60), (59, 61), (59, 62), (60, 62), (61, 62), (61, 63),
        (62, 63), (63, 64), (64, 65), (64, 66), (65, 66), (65, 70), (66, 67), (67, 68),
        (68, 69), (69, 73), (69, 77), (70, 71), (71, 72), (72, 79), (73, 74), (73, 75),
        (73, 76), (73, 79), (74, 75), (74, 77), (75, 76), (75, 77), (75, 78), (75, 79),
        (76, 78), (76, 79), (76, 81), (76, 116), (76, 117), (77, 78), (77, 86), (77, 116),
        (78, 116), (79, 80), (79, 81), (80, 81), (80, 82), (81, 82), (81, 117), (82, 83),
        (82, 117), (83, 84), (83, 117), (84, 85), (84, 117), (84, 119), (85, 117), (85, 119),
        (86, 87), (86, 88), (86, 116), (87, 88), (87, 90), (88, 89), (88, 90), (88, 116),
        (89, 90), (89, 91), (89, 92), (89, 116), (89, 118), (90, 91), (91, 92), (92, 93),
        (92, 94), (92, 118), (93, 118), (94, 95), (94, 96), (94, 118), (95, 96), (95, 97),
        (95, 98), (95, 118), (96, 97), (96, 104), (96, 118), (96, 124), (97, 98), (97, 104),
        (97, 106), (97, 118), (97, 124), (97, 128), (98, 99), (98, 106), (98, 118), (99, 100),
        (99, 106), (99, 107), (99, 110), (100, 101), (100, 110), (101, 102), (101, 110), (101, 113),
        (102, 113), (102, 114), (102, 115), (103, 104), (103, 107), (103, 109), (103, 128), (103, 129),
        (104, 106), (104, 107), (104, 124), (104, 128), (105, 109), (105, 129), (106, 107), (106, 118),
        (106, 124), (106, 128), (107, 108), (107, 109), (107, 110), (108, 109), (108, 110), (108, 111),
        (108, 112), (109, 111), (109, 129), (110, 112), (110, 113), (111, 112), (112, 113), (113, 114),
        (114, 115), (116, 117), (116, 118), (116, 119), (117, 119), (118, 119), (118, 124), (119, 120),
        (119, 124), (119, 125), (120, 121), (120, 122), (120, 123), (120, 125), (121, 122), (122, 123),
        (123, 125), (123, 126), (124, 125), (124, 126), (124, 127), (124, 128), (125, 126), (126, 127),
        (127, 128), (128, 129), (130, 131), (130, 132), (130, 133), (130, 146), (130, 147), (130, 158),
        (131, 132), (131, 133), (131, 145), (132, 133), (132, 134), (132, 135), (132, 136), (133, 134),
        (133, 135), (134, 135), (134, 197), (135, 136), (137, 138), (137, 139), (137, 144), (138, 139),
        (138, 144), (139, 140), (139, 141), (139, 144), (140, 141), (140, 143), (140, 144), (141, 142),
        (141, 143), (141, 153), (142, 143), (142, 153), (142, 154), (143, 144), (144, 252), (145, 146),
        (145, 151), (146, 147), (146, 148), (146, 151), (147, 148), (147, 149), (147, 156), (148, 149),
        (148, 151), (148, 152), (148, 154), (149, 150), (149, 152), (149, 156), (149, 157), (150, 152),
        (150, 157), (150, 161), (150, 163), (150, 175), (151, 153), (151, 154), (152, 154), (152, 155),
        (152, 163), (152, 175), (153, 154), (154, 155), (155, 175), (155, 256), (156, 157), (156, 158),
        (157, 158), (157, 161), (158, 159), (158, 161), (159, 161), (159, 162), (160, 167), (160, 199),
        (161, 162), (161, 163), (161, 164), (162, 164), (162, 167), (162, 168), (163, 164), (163, 165),
        (163, 175), (163, 176), (164, 165), (164, 166), (164, 168), (165, 166), (165, 176), (165, 186),
        (166, 168), (166, 169), (166, 176), (166, 183), (166, 186), (167, 168), (167, 170), (168, 169),
        (168, 170), (168, 183), (169, 170), (169, 172), (169, 183), (170, 171), (170, 172), (171, 172),
        (171, 173), (171, 199), (172, 173), (172, 183), (172, 184), (172, 223), (173, 174), (173, 222),
        (173, 223), (174, 200), (174, 221), (174, 222), (174, 223), (174, 224), (175, 176), (175, 178),
        (176, 177), (176, 178), (176, 186), (177, 178), (177, 186), (177, 187), (178, 179), (179, 180),
        (180, 181), (180, 182), (181, 182), (181, 205), (182, 210), (182, 258), (183, 184), (183, 185),
        (183, 186), (183, 187), (184, 185), (184, 190), (184, 192), (184, 223), (185, 187), (185, 188),
        (185, 192), (185, 193), (186, 187), (187, 188), (188, 189), (188, 193), (189, 193), (189, 194),
        (189, 202), (189, 204), (190, 191), (190, 192), (190, 193), (190, 222), (190, 223), (191, 192),
        (191, 193), (191, 194), (191, 195), (191, 214), (191, 222), (191, 242), (192, 193), (193, 194),
        (193, 195), (194, 195), (194, 202), (194, 203), (195, 203), (195, 213), (195, 214), (196, 197),
        (196, 198), (196, 199), (196, 200), (198, 200), (198, 201), (198, 216), (199, 200), (200, 201),
        (200, 215), (201, 215), (201, 216), (202, 203), (202, 204), (203, 204), (203, 205), (203, 206),
        (203, 211), (203, 213), (204, 205), (205, 206), (205, 208), (206, 207), (206, 208), (206, 211),
        (207, 211), (207, 212), (207, 307), (208, 209), (208, 210), (209, 210), (209, 307), (210, 307),
        (211, 212), (211, 213), (212, 213), (212, 214), (213, 214), (214, 242), (214, 247), (215, 216),
        (215, 218), (215, 220), (216, 217), (216, 218), (217, 218), (217, 228), (217, 229), (218, 219),
        (218, 220), (218, 228), (219, 220), (219, 226), (219, 227), (219, 228), (220, 221), (220, 224),
        (220, 226), (221, 222), (221, 224), (222, 223), (222, 224), (222, 242), (224, 225), (224, 226),
        (224, 242), (225, 226), (225, 242), (225, 243), (226, 227), (226, 243), (226, 244), (227, 228),
        (227, 231), (227, 232), (227, 244), (228, 229), (228, 231), (228, 234), (229, 230), (229, 234),
        (230, 234), (230, 235), (230, 236), (230, 237), (231, 232), (231, 233), (231, 234), (232, 233),
        (232, 244), (232, 245), (233, 234), (233, 240), (233, 245), (233, 246), (233, 249), (234, 235),
        (234, 236), (234, 240), (235, 236), (235, 238), (235, 239), (235, 240), (236, 237), (236, 238),
        (237, 238), (237, 341), (237, 342), (237, 343), (238, 239), (238, 333), (238, 343), (239, 240),
        (239, 241), (239, 333), (240, 241), (240, 249), (241, 249), (241, 250), (241, 251), (241, 333),
        (242, 243), (242, 247), (243, 244), (243, 247), (244, 245), (244, 246), (244, 247), (244, 248),
        (245, 246), (246, 248), (246, 249), (246, 250), (247, 248), (249, 250), (250, 251), (251, 310),
        (251, 330), (251, 331), (251, 332), (252, 253), (252, 255), (253, 254), (253, 255), (253, 257),
        (254, 257), (254, 267), (254, 269), (255, 256), (255, 257), (256, 257), (256, 258), (257, 258),
        (257, 259), (257, 260), (257, 269), (257, 276), (258, 259), (259, 260), (259, 261), (260, 261),
        (260, 263), (260, 265), (260, 276), (260, 277), (261, 262), (261, 263), (262, 263), (262, 316),
        (262, 370), (263, 264), (263, 265), (263, 317), (264, 265), (264, 266), (264, 284), (264, 285),
        (265, 266), (265, 277), (265, 280), (265, 283), (266, 283), (266, 285), (266, 286), (266, 290),
        (266, 292), (267, 268), (267, 269), (268, 269), (268, 270), (269, 270), (269, 273), (269, 276),
        (270, 271), (270, 272), (270, 273), (271, 272), (272, 273), (272, 274), (272, 275), (273, 274),
        (273, 275), (273, 276), (273, 279), (274, 275), (274, 278), (275, 278), (275, 279), (276, 277),
        (276, 279), (277, 279), (277, 280), (278, 279), (278, 280), (278, 281), (278, 282), (279, 280),
        (280, 281), (280, 283), (281, 282), (281, 283), (281, 290), (282, 289), (282, 290), (282, 296),
        (283, 290), (284, 285), (284, 318), (285, 286), (285, 287), (285, 318), (286, 287), (286, 292),
        (286, 293), (287, 288), (287, 293), (288, 293), (288, 294), (288, 318), (289, 290), (289, 291),
        (289, 296), (290, 291), (290, 292), (290, 294), (291, 294), (291, 295), (291, 296), (291, 297),
        (291, 300), (292, 293), (292, 294), (293, 294), (294, 295), (295, 298), (295, 300), (296, 297),
        (297, 300), (297, 301), (297, 302), (298, 299), (298, 300), (298, 305), (299, 300), (299, 304),
        (299, 306), (300, 302), (300, 304), (301, 302), (301, 303), (302, 303), (302, 304), (303, 304),
        (305, 306), (307, 308), (307, 311), (308, 309), (308, 311), (309, 310), (309, 311), (310, 311),
        (310, 312), (310, 315), (310, 321), (310, 330), (310, 331), (311, 315), (312, 313), (312, 315),
        (312, 321), (313, 314), (313, 315), (313, 316), (313, 317), (313, 321), (313, 324), (314, 317),
        (314, 319), (314, 324), (315, 316), (316, 317), (317, 318), (317, 319), (318, 319), (319, 320),
        (319, 325), (320, 325), (320, 357), (321, 322), (321, 323), (321, 324), (321, 331), (321, 332),
        (322, 323), (322, 326), (322, 332), (322, 336), (323, 324), (323, 325), (323, 326), (324, 325),
        (325, 326), (325, 357), (326, 327), (326, 336), (326, 357), (327, 328), (327, 329), (327, 336),
        (327, 338), (327, 357), (328, 329), (328, 338), (328, 339), (328, 359), (328, 360), (329, 357),
        (329, 359), (330, 331), (331, 332), (333, 334), (333, 336), (333, 337), (333, 343), (334, 335),
        (334, 337), (334, 339), (334, 340), (334, 343), (334, 344), (335, 340), (335, 344), (335, 345),
        (335, 374), (336, 337), (336, 338), (337, 338), (337, 339), (338, 339), (339, 340), (339, 360),
        (339, 374), (339, 375), (340, 374), (341, 342), (341, 344), (341, 346), (341, 347), (342, 343),
        (342, 344), (343, 344), (344, 345), (344, 346), (345, 346), (345, 348), (345, 374), (345, 378),
        (346, 347), (346, 348), (347, 348), (347, 349), (347, 351), (348, 349), (348, 378), (349, 350),
        (349, 351), (349, 378), (350, 351), (350, 353), (350, 378), (350, 379), (350, 380), (351, 352),
        (351, 353), (352, 353), (352, 355), (353, 354), (353, 380), (354, 380), (354, 381), (354, 398),
        (354, 401), (354, 402), (354, 403), (355, 356), (357, 358), (357, 359), (358, 359), (358, 361),
        (358, 362), (359, 360), (359, 361), (359, 363), (360, 363), (360, 375), (361, 362), (361, 363),
        (361, 365), (362, 365), (362, 369), (363, 364), (363, 365), (363, 366), (363, 375), (364, 366),
        (364, 367), (364, 368), (364, 375), (364, 376), (365, 366), (365, 369), (366, 367), (366, 369),
        (367, 368), (367, 372), (368, 372), (368, 376), (368, 392), (369, 370), (370, 371), (372, 373),
        (372, 392), (372, 395), (372, 396), (373, 395), (373, 410), (373, 414), (374, 375), (374, 376),
        (374, 377), (374, 378), (375, 376), (376, 377), (376, 387), (376, 392), (377, 378), (377, 379),
        (377, 385), (377, 387), (378, 379), (379, 380), (379, 382), (379, 383), (379, 385), (380, 381),
        (380, 382), (381, 382), (381, 398), (382, 383), (382, 398), (383, 384), (383, 385), (383, 386),
        (384, 386), (384, 389), (385, 386), (385, 387), (385, 388), (386, 388), (386, 389), (386, 390),
        (387, 388), (387, 391), (387, 392), (388, 390), (388, 391), (389, 390), (390, 391), (390, 393),
        (391, 392), (391, 393), (391, 394), (392, 394), (392, 396), (393, 394), (393, 400), (393, 408),
        (394, 396), (395, 396), (395, 397), (396, 397), (397, 408), (397, 414), (398, 399), (398, 407),
        (399, 407), (400, 407), (400, 408), (401, 402), (402, 403), (403, 404), (404, 405), (404, 423),
        (405, 406), (406, 407), (408, 414), (408, 423), (409, 414), (409, 416), (409, 417), (409, 421),
        (410, 411), (411, 412), (412, 413), (413, 415), (413, 416), (413, 417), (413, 424), (414, 415),
        (414, 416), (415, 416), (416, 417), (417, 418), (418, 419), (418, 428), (419, 420), (419, 421),
        (419, 428), (420, 421), (420, 422), (421, 423), (422, 433), (424, 425), (424, 427), (425, 426),
        (425, 427), (426, 427), (426, 428), (427, 428), (427, 429), (427, 430), (427, 431), (428, 429),
        (429, 430), (430, 431), (431, 432), (431, 433), (431, 434),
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
        HistEventDef { year: 1912, month: 10, day: 8,  title: "Первая Балканская война: Черногория против Османов!", war: Some((38, 5)) },
        HistEventDef { year: 1912, month: 10, day: 17, title: "Сербия и Болгария вступили в Балканскую войну!",      war: Some((15, 5)) },
        HistEventDef { year: 1912, month: 10, day: 18, title: "Болгария и Греция атакуют Османскую империю!",        war: Some((40, 5)) },
        HistEventDef { year: 1912, month: 10, day: 19, title: "Греция вступила в войну против Османов!",             war: Some((39, 5)) },
        HistEventDef { year: 1914, month: 6,  day: 28, title: "Сараевское убийство! Европа на грани войны",          war: None },
        HistEventDef { year: 1914, month: 7,  day: 28, title: "ВЕЛИКАЯ ВОЙНА: Австро-Венгрия против Сербии!",        war: Some((2, 15)) },
        HistEventDef { year: 1914, month: 8,  day: 1,  title: "Германия объявила войну Российской империи!",         war: Some((1, 0)) },
        HistEventDef { year: 1914, month: 8,  day: 3,  title: "Германия объявила войну Франции!",                    war: Some((1, 3)) },
    ]
}
