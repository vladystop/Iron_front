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
        CountryDef { tag: "КУБ", name: "Куба", color: [64, 178, 172], manpower: 95.0, treasury: 90.0 }, // 31
        CountryDef { tag: "АФГ", name: "Афганистан", color: [136, 118, 92], manpower: 145.0, treasury: 95.0 }, // 32
        CountryDef { tag: "ЛИБ", name: "Либерия", color: [168, 124, 158], manpower: 100.0, treasury: 85.0 }, // 33
        CountryDef { tag: "ГВА", name: "Гватемала", color: [196, 166, 78], manpower: 65.0, treasury: 70.0 }, // 34
        CountryDef { tag: "ДАН", name: "Дания", color: [198, 88, 98], manpower: 120.0, treasury: 130.0 }, // 35
        CountryDef { tag: "ОМА", name: "Оман и Маскат", color: [164, 142, 106], manpower: 105.0, treasury: 85.0 }, // 36
        CountryDef { tag: "НЕП", name: "Королевство Непал", color: [178, 116, 132], manpower: 75.0, treasury: 55.0 }, // 37
        CountryDef { tag: "ЧРН", name: "Королевство Черногория", color: [198, 92, 92], manpower: 55.0, treasury: 50.0 }, // 38
        CountryDef { tag: "ГРЕ", name: "Королевство Греция", color: [82, 152, 214], manpower: 120.0, treasury: 95.0 }, // 39
        CountryDef { tag: "БЛГ", name: "Царство Болгария", color: [88, 154, 114], manpower: 135.0, treasury: 105.0 }, // 40
        CountryDef { tag: "РУМ", name: "Королевство Румыния", color: [216, 174, 78], manpower: 150.0, treasury: 115.0 }, // 41
        CountryDef { tag: "САЛ", name: "Сальвадор", color: [92, 134, 206], manpower: 40.0, treasury: 48.0 }, // 42
        CountryDef { tag: "ГОН", name: "Гондурас", color: [184, 108, 76], manpower: 48.0, treasury: 52.0 }, // 43
        CountryDef { tag: "НИК", name: "Никарагуа", color: [138, 104, 186], manpower: 52.0, treasury: 56.0 }, // 44
        CountryDef { tag: "КОС", name: "Коста-Рика", color: [86, 176, 144], manpower: 42.0, treasury: 55.0 }, // 45
        CountryDef { tag: "ПАН", name: "Панама", color: [198, 112, 128], manpower: 38.0, treasury: 55.0 }, // 46
        CountryDef { tag: "ГАИ", name: "Гаити", color: [168, 92, 146], manpower: 55.0, treasury: 52.0 }, // 47
        CountryDef { tag: "ДОМ", name: "Доминиканская Республика", color: [218, 152, 74], manpower: 50.0, treasury: 55.0 }, // 48
        CountryDef { tag: "ИНД", name: "Британская Индия", color: [186, 98, 72], manpower: 1200.0, treasury: 240.0 }, // 49
        CountryDef { tag: "КАН", name: "Доминион Канада", color: [184, 82, 86], manpower: 210.0, treasury: 200.0 }, // 50
        CountryDef { tag: "АВС", name: "Австралийский Союз", color: [172, 114, 108], manpower: 145.0, treasury: 155.0 }, // 51
        CountryDef { tag: "ЮАС", name: "Южно-Африканский Союз", color: [178, 128, 92], manpower: 120.0, treasury: 130.0 }, // 52
        CountryDef { tag: "НЗЛ", name: "Новая Зеландия", color: [158, 96, 106], manpower: 65.0, treasury: 95.0 }, // 53
        CountryDef { tag: "ЕГИ", name: "Египетский хедиват", color: [208, 162, 112], manpower: 160.0, treasury: 110.0 }, // 54
        CountryDef { tag: "ФИН", name: "Великое княжество Финляндское", color: [114, 158, 124], manpower: 85.0, treasury: 105.0 }, // 55
        CountryDef { tag: "БУХ", name: "Бухарский эмират", color: [96, 152, 108], manpower: 70.0, treasury: 65.0 }, // 56
        CountryDef { tag: "ХИВ", name: "Хивинское ханство", color: [118, 166, 106], manpower: 45.0, treasury: 55.0 }, // 57
        CountryDef { tag: "ИНК", name: "Французский Индокитай", color: [92, 136, 184], manpower: 190.0, treasury: 100.0 }, // 58
        CountryDef { tag: "ОИД", name: "Голландская Ост-Индия", color: [208, 152, 88], manpower: 260.0, treasury: 145.0 }, // 59
        CountryDef { tag: "КОР", name: "Корейская империя", color: [188, 122, 116], manpower: 180.0, treasury: 90.0 }, // 60
        CountryDef { tag: "ФИЛ", name: "Филиппины", color: [112, 158, 198], manpower: 135.0, treasury: 95.0 }, // 61
        CountryDef { tag: "КОН", name: "Бельгийское Конго", color: [174, 156, 108], manpower: 140.0, treasury: 95.0 }, // 62
        CountryDef { tag: "БУТ", name: "Королевство Бутан", color: [204, 152, 82], manpower: 35.0, treasury: 35.0 }, // 63
    ]
}

pub fn provinces_1910() -> Vec<ProvinceDef> {
    vec![
        ProvinceDef { name: "Южная Аляска и Анкоридж", owner: 7, lon: -148.00, lat: 61.50, region: 0, factories: 0, terrain: 2 }, // 0
        ProvinceDef { name: "Северная Аляска и Ном", owner: 7, lon: -158.00, lat: 66.50, region: 0, factories: 0, terrain: 2 }, // 1
        ProvinceDef { name: "Юкон", owner: 50, lon: -135.00, lat: 63.00, region: 0, factories: 0, terrain: 2 }, // 2
        ProvinceDef { name: "Северо-Западные территории", owner: 50, lon: -120.00, lat: 63.50, region: 0, factories: 0, terrain: 1 }, // 3
        ProvinceDef { name: "Британская Колумбия", owner: 50, lon: -123.00, lat: 54.00, region: 0, factories: 2, terrain: 2 }, // 4
        ProvinceDef { name: "Альберта", owner: 50, lon: -114.50, lat: 54.00, region: 0, factories: 2, terrain: 0 }, // 5
        ProvinceDef { name: "Саскачеван", owner: 50, lon: -106.00, lat: 53.50, region: 0, factories: 0, terrain: 0 }, // 6
        ProvinceDef { name: "Манитоба", owner: 50, lon: -97.50, lat: 54.00, region: 0, factories: 1, terrain: 0 }, // 7
        ProvinceDef { name: "Северное Онтарио", owner: 50, lon: -86.50, lat: 50.50, region: 0, factories: 0, terrain: 1 }, // 8
        ProvinceDef { name: "Торонто", owner: 50, lon: -79.50, lat: 44.80, region: 0, factories: 5, terrain: 0 }, // 9
        ProvinceDef { name: "Монреаль", owner: 50, lon: -74.00, lat: 48.20, region: 0, factories: 4, terrain: 1 }, // 10
        ProvinceDef { name: "Восточный Квебек", owner: 50, lon: -68.00, lat: 51.50, region: 0, factories: 1, terrain: 1 }, // 11
        ProvinceDef { name: "Лабрадор", owner: 50, lon: -61.50, lat: 54.50, region: 0, factories: 0, terrain: 1 }, // 12
        ProvinceDef { name: "Кейп-Бретон и Акадия", owner: 50, lon: -61.00, lat: 47.50, region: 0, factories: 1, terrain: 1 }, // 13
        ProvinceDef { name: "Спокан и Вашингтон", owner: 7, lon: -120.50, lat: 47.20, region: 0, factories: 4, terrain: 2 }, // 14
        ProvinceDef { name: "Орегон", owner: 7, lon: -120.50, lat: 43.80, region: 0, factories: 1, terrain: 2 }, // 15
        ProvinceDef { name: "Сан-Франциско", owner: 7, lon: -121.00, lat: 38.50, region: 0, factories: 5, terrain: 2 }, // 16
        ProvinceDef { name: "Лос-Анджелес", owner: 7, lon: -117.50, lat: 34.20, region: 0, factories: 5, terrain: 0 }, // 17
        ProvinceDef { name: "Невада", owner: 7, lon: -116.50, lat: 39.50, region: 0, factories: 1, terrain: 3 }, // 18
        ProvinceDef { name: "Айдахо", owner: 7, lon: -114.50, lat: 44.50, region: 0, factories: 1, terrain: 2 }, // 19
        ProvinceDef { name: "Монтана", owner: 7, lon: -109.50, lat: 47.00, region: 0, factories: 1, terrain: 2 }, // 20
        ProvinceDef { name: "Вайоминг", owner: 7, lon: -107.50, lat: 43.00, region: 0, factories: 1, terrain: 2 }, // 21
        ProvinceDef { name: "Юта", owner: 7, lon: -111.50, lat: 39.20, region: 0, factories: 1, terrain: 3 }, // 22
        ProvinceDef { name: "Аризона", owner: 7, lon: -111.50, lat: 34.20, region: 0, factories: 1, terrain: 3 }, // 23
        ProvinceDef { name: "Нью-Мексико", owner: 7, lon: -106.00, lat: 34.50, region: 0, factories: 1, terrain: 3 }, // 24
        ProvinceDef { name: "Колорадо", owner: 7, lon: -105.50, lat: 39.00, region: 0, factories: 2, terrain: 2 }, // 25
        ProvinceDef { name: "Северная Дакота", owner: 7, lon: -100.20, lat: 47.20, region: 0, factories: 1, terrain: 0 }, // 26
        ProvinceDef { name: "Южная Дакота", owner: 7, lon: -100.20, lat: 44.20, region: 0, factories: 1, terrain: 0 }, // 27
        ProvinceDef { name: "Небраска", owner: 7, lon: -99.50, lat: 41.40, region: 0, factories: 1, terrain: 0 }, // 28
        ProvinceDef { name: "Канзас", owner: 7, lon: -98.00, lat: 38.40, region: 0, factories: 2, terrain: 0 }, // 29
        ProvinceDef { name: "Оклахома", owner: 7, lon: -97.50, lat: 35.40, region: 0, factories: 1, terrain: 0 }, // 30
        ProvinceDef { name: "Западный Техас и Эль-Пасо", owner: 7, lon: -102.50, lat: 31.50, region: 0, factories: 1, terrain: 3 }, // 31
        ProvinceDef { name: "Даллас и Сев. Техас", owner: 7, lon: -97.50, lat: 32.50, region: 0, factories: 3, terrain: 0 }, // 32
        ProvinceDef { name: "Хьюстон", owner: 7, lon: -97.80, lat: 29.00, region: 0, factories: 5, terrain: 0 }, // 33
        ProvinceDef { name: "Миннесота", owner: 7, lon: -94.20, lat: 46.00, region: 0, factories: 2, terrain: 1 }, // 34
        ProvinceDef { name: "Айова", owner: 7, lon: -93.50, lat: 41.80, region: 0, factories: 2, terrain: 0 }, // 35
        ProvinceDef { name: "Сент-Луис и Миссури", owner: 7, lon: -92.50, lat: 38.20, region: 0, factories: 5, terrain: 0 }, // 36
        ProvinceDef { name: "Арканзас", owner: 7, lon: -92.40, lat: 34.60, region: 0, factories: 1, terrain: 1 }, // 37
        ProvinceDef { name: "Новый Орлеан", owner: 7, lon: -91.80, lat: 30.80, region: 0, factories: 4, terrain: 1 }, // 38
        ProvinceDef { name: "Висконсин", owner: 7, lon: -89.50, lat: 44.50, region: 0, factories: 5, terrain: 1 }, // 39
        ProvinceDef { name: "Чикаго", owner: 7, lon: -89.00, lat: 40.20, region: 0, factories: 9, terrain: 0 }, // 40
        ProvinceDef { name: "Детройт и Мичиган", owner: 7, lon: -84.80, lat: 43.50, region: 0, factories: 6, terrain: 1 }, // 41
        ProvinceDef { name: "Индиана", owner: 7, lon: -86.00, lat: 39.80, region: 0, factories: 4, terrain: 0 }, // 42
        ProvinceDef { name: "Огайо", owner: 7, lon: -82.60, lat: 40.40, region: 0, factories: 8, terrain: 0 }, // 43
        ProvinceDef { name: "Кентукки", owner: 7, lon: -85.00, lat: 37.60, region: 0, factories: 2, terrain: 1 }, // 44
        ProvinceDef { name: "Теннесси", owner: 7, lon: -86.00, lat: 35.60, region: 0, factories: 2, terrain: 1 }, // 45
        ProvinceDef { name: "Миссисипи", owner: 7, lon: -89.50, lat: 32.60, region: 0, factories: 1, terrain: 1 }, // 46
        ProvinceDef { name: "Алабама", owner: 7, lon: -86.80, lat: 32.60, region: 0, factories: 4, terrain: 1 }, // 47
        ProvinceDef { name: "Флорида", owner: 7, lon: -81.60, lat: 28.20, region: 0, factories: 2, terrain: 4 }, // 48
        ProvinceDef { name: "Джорджия", owner: 7, lon: -83.40, lat: 32.60, region: 0, factories: 4, terrain: 1 }, // 49
        ProvinceDef { name: "Северная и Южная Каролина", owner: 7, lon: -80.20, lat: 34.80, region: 0, factories: 3, terrain: 1 }, // 50
        ProvinceDef { name: "Вашингтон", owner: 7, lon: -78.20, lat: 37.80, region: 0, factories: 4, terrain: 1 }, // 51
        ProvinceDef { name: "Филадельфия", owner: 7, lon: -77.60, lat: 40.80, region: 0, factories: 11, terrain: 1 }, // 52
        ProvinceDef { name: "Нью-Йорк", owner: 7, lon: -75.20, lat: 42.40, region: 0, factories: 13, terrain: 0 }, // 53
        ProvinceDef { name: "Бостон", owner: 7, lon: -71.40, lat: 42.60, region: 0, factories: 8, terrain: 1 }, // 54
        ProvinceDef { name: "Мэн", owner: 7, lon: -69.20, lat: 45.20, region: 0, factories: 1, terrain: 1 }, // 55
        ProvinceDef { name: "Нижняя Калифорния", owner: 18, lon: -113.50, lat: 28.00, region: 0, factories: 1, terrain: 3 }, // 56
        ProvinceDef { name: "Сонора", owner: 18, lon: -110.20, lat: 29.00, region: 0, factories: 1, terrain: 3 }, // 57
        ProvinceDef { name: "Чиуауа", owner: 18, lon: -106.00, lat: 28.20, region: 0, factories: 1, terrain: 3 }, // 58
        ProvinceDef { name: "Коауила и Нуэво-Леон", owner: 18, lon: -101.20, lat: 26.50, region: 0, factories: 1, terrain: 3 }, // 59
        ProvinceDef { name: "Синалоа и Дуранго", owner: 18, lon: -105.50, lat: 24.20, region: 0, factories: 1, terrain: 2 }, // 60
        ProvinceDef { name: "Тамаулипас", owner: 18, lon: -98.50, lat: 23.50, region: 0, factories: 1, terrain: 0 }, // 61
        ProvinceDef { name: "Халиско и Гвадалахара", owner: 18, lon: -102.50, lat: 20.50, region: 0, factories: 1, terrain: 2 }, // 62
        ProvinceDef { name: "Мехико", owner: 18, lon: -98.80, lat: 19.50, region: 0, factories: 3, terrain: 2 }, // 63
        ProvinceDef { name: "Веракрус и Оахака", owner: 18, lon: -95.50, lat: 17.50, region: 0, factories: 1, terrain: 4 }, // 64
        ProvinceDef { name: "Юкатан и Чьяпас", owner: 18, lon: -90.00, lat: 19.20, region: 0, factories: 1, terrain: 4 }, // 65
        ProvinceDef { name: "Гватемала", owner: 34, lon: -90.40, lat: 15.30, region: 0, factories: 2, terrain: 4 }, // 66
        ProvinceDef { name: "Западный Гондурас", owner: 43, lon: -87.40, lat: 14.70, region: 0, factories: 1, terrain: 4 }, // 67
        ProvinceDef { name: "Коста-Рика", owner: 45, lon: -84.23, lat: 9.97, region: 0, factories: 1, terrain: 4 }, // 68
        ProvinceDef { name: "Панамский канал", owner: 7, lon: -79.74, lat: 9.10, region: 0, factories: 0, terrain: 4 }, // 69
        ProvinceDef { name: "Гавана", owner: 31, lon: -81.80, lat: 22.20, region: 0, factories: 3, terrain: 0 }, // 70
        ProvinceDef { name: "Восточная Куба", owner: 31, lon: -76.50, lat: 20.40, region: 0, factories: 1, terrain: 2 }, // 71
        ProvinceDef { name: "Порт-о-Пренс", owner: 47, lon: -72.74, lat: 18.92, region: 0, factories: 1, terrain: 2 }, // 72
        ProvinceDef { name: "Картахена и Карибский берег", owner: 21, lon: -74.50, lat: 9.50, region: 1, factories: 1, terrain: 4 }, // 73
        ProvinceDef { name: "Антиокия и Медельин", owner: 21, lon: -75.50, lat: 6.20, region: 1, factories: 1, terrain: 2 }, // 74
        ProvinceDef { name: "Богота", owner: 21, lon: -73.20, lat: 4.80, region: 1, factories: 1, terrain: 2 }, // 75
        ProvinceDef { name: "Колумбийские Льянос", owner: 21, lon: -70.20, lat: 4.50, region: 1, factories: 1, terrain: 0 }, // 76
        ProvinceDef { name: "Каука и Пасто", owner: 21, lon: -76.50, lat: 2.20, region: 1, factories: 1, terrain: 2 }, // 77
        ProvinceDef { name: "Колумбийская Амазония", owner: 21, lon: -72.50, lat: 0.20, region: 1, factories: 0, terrain: 4 }, // 78
        ProvinceDef { name: "Маракайбо и Сулия", owner: 24, lon: -70.50, lat: 9.50, region: 1, factories: 1, terrain: 0 }, // 79
        ProvinceDef { name: "Каракас", owner: 24, lon: -66.20, lat: 9.50, region: 1, factories: 2, terrain: 2 }, // 80
        ProvinceDef { name: "Венесуэльские Льянос", owner: 24, lon: -67.50, lat: 6.80, region: 1, factories: 1, terrain: 0 }, // 81
        ProvinceDef { name: "Боливар и Ориноко", owner: 24, lon: -62.80, lat: 6.00, region: 1, factories: 0, terrain: 4 }, // 82
        ProvinceDef { name: "Британская Гвиана", owner: 4, lon: -59.20, lat: 5.00, region: 1, factories: 0, terrain: 4 }, // 83
        ProvinceDef { name: "Суринам", owner: 13, lon: -55.80, lat: 4.50, region: 1, factories: 0, terrain: 4 }, // 84
        ProvinceDef { name: "Французская Гвиана", owner: 3, lon: -52.80, lat: 4.00, region: 1, factories: 0, terrain: 4 }, // 85
        ProvinceDef { name: "Кито", owner: 28, lon: -77.80, lat: -0.60, region: 1, factories: 1, terrain: 2 }, // 86
        ProvinceDef { name: "Гуаякиль и Коста", owner: 28, lon: -79.80, lat: -2.20, region: 1, factories: 1, terrain: 4 }, // 87
        ProvinceDef { name: "Эквадорский Орьенте", owner: 28, lon: -76.20, lat: -2.20, region: 1, factories: 1, terrain: 4 }, // 88
        ProvinceDef { name: "Лорето и Икитос", owner: 25, lon: -74.50, lat: -4.80, region: 1, factories: 1, terrain: 4 }, // 89
        ProvinceDef { name: "Трухильо и Кахамарка", owner: 25, lon: -78.20, lat: -7.20, region: 1, factories: 1, terrain: 2 }, // 90
        ProvinceDef { name: "Лима", owner: 25, lon: -75.50, lat: -11.50, region: 1, factories: 1, terrain: 2 }, // 91
        ProvinceDef { name: "Куско и Апуримак", owner: 25, lon: -71.80, lat: -13.50, region: 1, factories: 1, terrain: 2 }, // 92
        ProvinceDef { name: "Арекипа и Южное Перу", owner: 25, lon: -72.20, lat: -16.20, region: 1, factories: 1, terrain: 2 }, // 93
        ProvinceDef { name: "Ла-Пас", owner: 27, lon: -67.20, lat: -14.20, region: 1, factories: 1, terrain: 2 }, // 94
        ProvinceDef { name: "Кочабамба и Оруро", owner: 27, lon: -66.50, lat: -18.00, region: 1, factories: 1, terrain: 2 }, // 95
        ProvinceDef { name: "Санта-Крус", owner: 27, lon: -61.50, lat: -17.50, region: 1, factories: 1, terrain: 1 }, // 96
        ProvinceDef { name: "Потоси и Тариха", owner: 27, lon: -64.50, lat: -21.00, region: 1, factories: 1, terrain: 2 }, // 97
        ProvinceDef { name: "Тарапака и Арика", owner: 26, lon: -69.80, lat: -19.80, region: 1, factories: 2, terrain: 3 }, // 98
        ProvinceDef { name: "Антофагаста и Атакама", owner: 26, lon: -70.00, lat: -25.50, region: 1, factories: 1, terrain: 3 }, // 99
        ProvinceDef { name: "Сантьяго", owner: 26, lon: -71.00, lat: -33.00, region: 1, factories: 2, terrain: 2 }, // 100
        ProvinceDef { name: "Консепсьон и Вальдивия", owner: 26, lon: -72.20, lat: -38.50, region: 1, factories: 1, terrain: 2 }, // 101
        ProvinceDef { name: "Патагонское Чили", owner: 26, lon: -73.00, lat: -45.50, region: 1, factories: 1, terrain: 2 }, // 102
        ProvinceDef { name: "Асунсьон", owner: 29, lon: -56.50, lat: -25.20, region: 1, factories: 2, terrain: 1 }, // 103
        ProvinceDef { name: "Парагвайский Чако", owner: 29, lon: -59.50, lat: -22.20, region: 1, factories: 1, terrain: 1 }, // 104
        ProvinceDef { name: "Монтевидео", owner: 30, lon: -55.80, lat: -33.00, region: 1, factories: 3, terrain: 0 }, // 105
        ProvinceDef { name: "Жужуй и Сальта", owner: 20, lon: -65.50, lat: -24.50, region: 1, factories: 1, terrain: 2 }, // 106
        ProvinceDef { name: "Тукуман и Сантьяго", owner: 20, lon: -63.50, lat: -27.50, region: 1, factories: 1, terrain: 0 }, // 107
        ProvinceDef { name: "Кордова", owner: 20, lon: -64.00, lat: -31.50, region: 1, factories: 2, terrain: 0 }, // 108
        ProvinceDef { name: "Междуречье и Санта-Фе", owner: 20, lon: -59.50, lat: -30.50, region: 1, factories: 1, terrain: 0 }, // 109
        ProvinceDef { name: "Мендоса и Куйо", owner: 20, lon: -67.80, lat: -33.50, region: 1, factories: 1, terrain: 2 }, // 110
        ProvinceDef { name: "Буэнос-Айрес", owner: 20, lon: -59.80, lat: -36.50, region: 1, factories: 2, terrain: 0 }, // 111
        ProvinceDef { name: "Ла-Пампа", owner: 20, lon: -64.50, lat: -37.20, region: 1, factories: 1, terrain: 0 }, // 112
        ProvinceDef { name: "Неукен и Рио-Негро", owner: 20, lon: -66.50, lat: -40.50, region: 1, factories: 1, terrain: 0 }, // 113
        ProvinceDef { name: "Чубут", owner: 20, lon: -67.50, lat: -44.50, region: 1, factories: 1, terrain: 0 }, // 114
        ProvinceDef { name: "Санта-Крус и Огненная Земля", owner: 20, lon: -69.50, lat: -50.20, region: 1, factories: 1, terrain: 2 }, // 115
        ProvinceDef { name: "Амазонас и Манаус", owner: 19, lon: -64.00, lat: -3.50, region: 1, factories: 1, terrain: 4 }, // 116
        ProvinceDef { name: "Риу-Бранку и Сев. Амазония", owner: 19, lon: -60.50, lat: 0.50, region: 1, factories: 0, terrain: 4 }, // 117
        ProvinceDef { name: "Акри и Рондония", owner: 19, lon: -64.50, lat: -9.80, region: 1, factories: 0, terrain: 4 }, // 118
        ProvinceDef { name: "Пара и Белен", owner: 19, lon: -51.50, lat: -4.50, region: 1, factories: 1, terrain: 4 }, // 119
        ProvinceDef { name: "Мараньян и Пиауи", owner: 19, lon: -44.00, lat: -6.50, region: 1, factories: 1, terrain: 1 }, // 120
        ProvinceDef { name: "Сеара и Риу-Гранди-ду-Норти", owner: 19, lon: -38.50, lat: -5.50, region: 1, factories: 1, terrain: 1 }, // 121
        ProvinceDef { name: "Пернамбуку и Алагоас", owner: 19, lon: -37.50, lat: -9.00, region: 1, factories: 1, terrain: 1 }, // 122
        ProvinceDef { name: "Баия и Салвадор", owner: 19, lon: -41.50, lat: -13.20, region: 1, factories: 1, terrain: 1 }, // 123
        ProvinceDef { name: "Мату-Гросу", owner: 19, lon: -55.50, lat: -14.50, region: 1, factories: 0, terrain: 1 }, // 124
        ProvinceDef { name: "Гояс и Токантинс", owner: 19, lon: -48.50, lat: -13.50, region: 1, factories: 1, terrain: 1 }, // 125
        ProvinceDef { name: "Минас-Жерайс", owner: 19, lon: -44.50, lat: -19.00, region: 1, factories: 1, terrain: 1 }, // 126
        ProvinceDef { name: "Сан-Паулу", owner: 19, lon: -46.50, lat: -23.00, region: 1, factories: 1, terrain: 1 }, // 127
        ProvinceDef { name: "Парана", owner: 19, lon: -51.50, lat: -25.00, region: 1, factories: 1, terrain: 0 }, // 128
        ProvinceDef { name: "Санта-Катарина и Риу-Гранди", owner: 19, lon: -52.50, lat: -29.00, region: 1, factories: 1, terrain: 0 }, // 129
        ProvinceDef { name: "Лондон", owner: 4, lon: -0.60, lat: 51.30, region: 3, factories: 14, terrain: 0 }, // 130
        ProvinceDef { name: "Плимут и Корнуолл", owner: 4, lon: -3.40, lat: 50.90, region: 3, factories: 5, terrain: 0 }, // 131
        ProvinceDef { name: "Кардифф и Уэльс", owner: 4, lon: -3.80, lat: 52.40, region: 3, factories: 7, terrain: 2 }, // 132
        ProvinceDef { name: "Манчестер и Йоркшир", owner: 4, lon: -1.60, lat: 53.60, region: 3, factories: 10, terrain: 0 }, // 133
        ProvinceDef { name: "Эдинбург", owner: 4, lon: -3.80, lat: 56.60, region: 3, factories: 6, terrain: 2 }, // 134
        ProvinceDef { name: "Белфаст и Ольстер", owner: 4, lon: -6.80, lat: 54.60, region: 3, factories: 5, terrain: 0 }, // 135
        ProvinceDef { name: "Дублин", owner: 4, lon: -8.20, lat: 52.60, region: 3, factories: 3, terrain: 0 }, // 136
        ProvinceDef { name: "Порту", owner: 11, lon: -8.00, lat: 41.20, region: 2, factories: 1, terrain: 2 }, // 137
        ProvinceDef { name: "Лиссабон", owner: 11, lon: -8.30, lat: 38.20, region: 2, factories: 1, terrain: 0 }, // 138
        ProvinceDef { name: "Галисия и Леон", owner: 10, lon: -6.50, lat: 42.30, region: 2, factories: 2, terrain: 2 }, // 139
        ProvinceDef { name: "Мадрид", owner: 10, lon: -3.80, lat: 40.40, region: 2, factories: 3, terrain: 2 }, // 140
        ProvinceDef { name: "Страна Басков и Наварра", owner: 10, lon: -2.00, lat: 42.60, region: 2, factories: 3, terrain: 2 }, // 141
        ProvinceDef { name: "Сарагоса и Арагон", owner: 10, lon: 0.50, lat: 41.50, region: 2, factories: 3, terrain: 2 }, // 142
        ProvinceDef { name: "Валенсия", owner: 10, lon: -1.00, lat: 38.80, region: 2, factories: 2, terrain: 0 }, // 143
        ProvinceDef { name: "Севилья", owner: 10, lon: -4.80, lat: 37.40, region: 2, factories: 2, terrain: 0 }, // 144
        ProvinceDef { name: "Брест и Бретань", owner: 3, lon: -3.00, lat: 48.00, region: 2, factories: 2, terrain: 0 }, // 145
        ProvinceDef { name: "Гавр и Нормандия", owner: 3, lon: -0.40, lat: 49.10, region: 2, factories: 4, terrain: 0 }, // 146
        ProvinceDef { name: "Лилль и Пикардия", owner: 3, lon: 2.60, lat: 50.10, region: 2, factories: 8, terrain: 0 }, // 147
        ProvinceDef { name: "Париж", owner: 3, lon: 2.30, lat: 48.60, region: 2, factories: 11, terrain: 0 }, // 148
        ProvinceDef { name: "Шампань и Арденны", owner: 3, lon: 4.40, lat: 49.10, region: 2, factories: 5, terrain: 0 }, // 149
        ProvinceDef { name: "Верден и Лотарингия", owner: 3, lon: 6.00, lat: 48.40, region: 2, factories: 7, terrain: 1 }, // 150
        ProvinceDef { name: "Луара и Пуату", owner: 3, lon: -0.50, lat: 46.80, region: 2, factories: 3, terrain: 0 }, // 151
        ProvinceDef { name: "Бургундия и Франш-Конте", owner: 3, lon: 5.00, lat: 46.80, region: 2, factories: 5, terrain: 1 }, // 152
        ProvinceDef { name: "Бордо", owner: 3, lon: -0.40, lat: 44.40, region: 2, factories: 4, terrain: 0 }, // 153
        ProvinceDef { name: "Овернь и Лангедок", owner: 3, lon: 2.60, lat: 44.20, region: 2, factories: 3, terrain: 2 }, // 154
        ProvinceDef { name: "Марсель и Прованс", owner: 3, lon: 5.60, lat: 44.30, region: 2, factories: 6, terrain: 2 }, // 155
        ProvinceDef { name: "Брюссель", owner: 12, lon: 3.60, lat: 50.90, region: 2, factories: 9, terrain: 0 }, // 156
        ProvinceDef { name: "Льеж и Валлония", owner: 12, lon: 5.20, lat: 50.10, region: 2, factories: 8, terrain: 1 }, // 157
        ProvinceDef { name: "Амстердам", owner: 13, lon: 4.60, lat: 52.00, region: 2, factories: 7, terrain: 0 }, // 158
        ProvinceDef { name: "Фрисландия и Гелдерланд", owner: 13, lon: 6.10, lat: 52.70, region: 2, factories: 5, terrain: 0 }, // 159
        ProvinceDef { name: "Орхус и Ютландия", owner: 35, lon: 9.50, lat: 56.20, region: 2, factories: 4, terrain: 0 }, // 160
        ProvinceDef { name: "Кёльн и Рейнланд", owner: 1, lon: 6.80, lat: 50.60, region: 2, factories: 12, terrain: 1 }, // 161
        ProvinceDef { name: "Эссен и Рур", owner: 1, lon: 7.80, lat: 51.80, region: 2, factories: 13, terrain: 0 }, // 162
        ProvinceDef { name: "Страсбург и Эльзас", owner: 1, lon: 7.30, lat: 48.50, region: 2, factories: 8, terrain: 1 }, // 163
        ProvinceDef { name: "Кассель и Гессен", owner: 1, lon: 9.40, lat: 50.20, region: 2, factories: 7, terrain: 1 }, // 164
        ProvinceDef { name: "Карлсруэ и Баден", owner: 1, lon: 9.00, lat: 48.50, region: 2, factories: 7, terrain: 1 }, // 165
        ProvinceDef { name: "Мюнхен", owner: 1, lon: 11.60, lat: 48.60, region: 2, factories: 9, terrain: 1 }, // 166
        ProvinceDef { name: "Гамбург и Ганновер", owner: 1, lon: 9.60, lat: 53.60, region: 2, factories: 7, terrain: 0 }, // 167
        ProvinceDef { name: "Магдебург", owner: 1, lon: 11.40, lat: 51.70, region: 2, factories: 6, terrain: 0 }, // 168
        ProvinceDef { name: "Дрезден и Саксония", owner: 1, lon: 13.40, lat: 51.00, region: 2, factories: 10, terrain: 1 }, // 169
        ProvinceDef { name: "Берлин", owner: 1, lon: 13.40, lat: 52.60, region: 2, factories: 11, terrain: 0 }, // 170
        ProvinceDef { name: "Штеттин и Померания", owner: 1, lon: 15.20, lat: 53.80, region: 2, factories: 4, terrain: 0 }, // 171
        ProvinceDef { name: "Бреслау и Силезия", owner: 1, lon: 17.00, lat: 51.10, region: 2, factories: 9, terrain: 0 }, // 172
        ProvinceDef { name: "Позен", owner: 1, lon: 17.60, lat: 53.00, region: 2, factories: 3, terrain: 0 }, // 173
        ProvinceDef { name: "Кёнигсберг", owner: 1, lon: 20.80, lat: 54.40, region: 2, factories: 4, terrain: 1 }, // 174
        ProvinceDef { name: "Турин", owner: 6, lon: 7.80, lat: 45.00, region: 2, factories: 6, terrain: 2 }, // 175
        ProvinceDef { name: "Милан", owner: 6, lon: 9.60, lat: 45.50, region: 2, factories: 7, terrain: 2 }, // 176
        ProvinceDef { name: "Венеция", owner: 6, lon: 11.80, lat: 45.50, region: 2, factories: 4, terrain: 0 }, // 177
        ProvinceDef { name: "Парма и Модена", owner: 6, lon: 11.20, lat: 43.80, region: 2, factories: 4, terrain: 0 }, // 178
        ProvinceDef { name: "Рим", owner: 6, lon: 12.80, lat: 42.00, region: 2, factories: 4, terrain: 2 }, // 179
        ProvinceDef { name: "Неаполь", owner: 6, lon: 14.60, lat: 40.80, region: 2, factories: 3, terrain: 2 }, // 180
        ProvinceDef { name: "Таранто", owner: 6, lon: 16.60, lat: 40.30, region: 2, factories: 2, terrain: 2 }, // 181
        ProvinceDef { name: "Палермо и Сицилия", owner: 6, lon: 13.80, lat: 37.60, region: 2, factories: 2, terrain: 2 }, // 182
        ProvinceDef { name: "Прага", owner: 2, lon: 14.20, lat: 50.00, region: 2, factories: 8, terrain: 2 }, // 183
        ProvinceDef { name: "Брно и Моравия", owner: 2, lon: 16.80, lat: 49.50, region: 2, factories: 5, terrain: 1 }, // 184
        ProvinceDef { name: "Вена", owner: 2, lon: 15.80, lat: 48.10, region: 2, factories: 8, terrain: 0 }, // 185
        ProvinceDef { name: "Инсбрук и Тироль", owner: 2, lon: 12.20, lat: 47.20, region: 2, factories: 2, terrain: 2 }, // 186
        ProvinceDef { name: "Грац и Штирия", owner: 2, lon: 14.80, lat: 46.80, region: 2, factories: 4, terrain: 2 }, // 187
        ProvinceDef { name: "Триест и Загреб", owner: 2, lon: 15.60, lat: 45.30, region: 2, factories: 2, terrain: 2 }, // 188
        ProvinceDef { name: "Сараево и Босния", owner: 2, lon: 17.80, lat: 44.10, region: 2, factories: 0, terrain: 2 }, // 189
        ProvinceDef { name: "Краков", owner: 2, lon: 20.20, lat: 49.80, region: 2, factories: 3, terrain: 1 }, // 190
        ProvinceDef { name: "Львов и Галиция", owner: 2, lon: 24.20, lat: 49.20, region: 2, factories: 3, terrain: 0 }, // 191
        ProvinceDef { name: "Прешбург и Словакия", owner: 2, lon: 19.20, lat: 48.60, region: 2, factories: 2, terrain: 2 }, // 192
        ProvinceDef { name: "Будапешт", owner: 2, lon: 19.20, lat: 47.00, region: 2, factories: 5, terrain: 0 }, // 193
        ProvinceDef { name: "Банат и Воеводина", owner: 2, lon: 20.60, lat: 45.60, region: 2, factories: 0, terrain: 0 }, // 194
        ProvinceDef { name: "Клуж и Трансильвания", owner: 2, lon: 24.20, lat: 46.50, region: 2, factories: 2, terrain: 2 }, // 195
        ProvinceDef { name: "Христиания", owner: 23, lon: 9.50, lat: 60.20, region: 2, factories: 2, terrain: 2 }, // 196
        ProvinceDef { name: "Берген", owner: 23, lon: 6.80, lat: 61.50, region: 2, factories: 2, terrain: 2 }, // 197
        ProvinceDef { name: "Северная Норвегия", owner: 23, lon: 16.50, lat: 67.50, region: 2, factories: 1, terrain: 2 }, // 198
        ProvinceDef { name: "Гётеборг", owner: 14, lon: 13.80, lat: 57.20, region: 2, factories: 4, terrain: 1 }, // 199
        ProvinceDef { name: "Стокгольм", owner: 14, lon: 16.50, lat: 60.20, region: 2, factories: 5, terrain: 1 }, // 200
        ProvinceDef { name: "Норрланд", owner: 14, lon: 19.00, lat: 64.80, region: 2, factories: 3, terrain: 1 }, // 201
        ProvinceDef { name: "Белград", owner: 15, lon: 20.60, lat: 43.90, region: 2, factories: 3, terrain: 2 }, // 202
        ProvinceDef { name: "Южная Сербия и Ниш", owner: 15, lon: 21.70, lat: 42.90, region: 2, factories: 2, terrain: 2 }, // 203
        ProvinceDef { name: "Цетине и Черногория", owner: 38, lon: 19.20, lat: 42.70, region: 2, factories: 2, terrain: 2 }, // 204
        ProvinceDef { name: "Албания и Эпир", owner: 5, lon: 20.00, lat: 40.70, region: 2, factories: 2, terrain: 2 }, // 205
        ProvinceDef { name: "Салоники", owner: 5, lon: 22.40, lat: 41.00, region: 2, factories: 2, terrain: 2 }, // 206
        ProvinceDef { name: "Константинополь", owner: 5, lon: 27.20, lat: 41.20, region: 2, factories: 3, terrain: 0 }, // 207
        ProvinceDef { name: "Фессалия и Лариса", owner: 39, lon: 22.00, lat: 39.40, region: 2, factories: 2, terrain: 2 }, // 208
        ProvinceDef { name: "Афины", owner: 39, lon: 22.90, lat: 38.40, region: 2, factories: 2, terrain: 2 }, // 209
        ProvinceDef { name: "Пелопоннес и Морея", owner: 39, lon: 22.00, lat: 37.40, region: 2, factories: 2, terrain: 2 }, // 210
        ProvinceDef { name: "София", owner: 40, lon: 23.60, lat: 42.60, region: 2, factories: 3, terrain: 2 }, // 211
        ProvinceDef { name: "Варна", owner: 40, lon: 26.60, lat: 42.90, region: 2, factories: 2, terrain: 0 }, // 212
        ProvinceDef { name: "Бухарест", owner: 41, lon: 25.40, lat: 44.40, region: 2, factories: 3, terrain: 0 }, // 213
        ProvinceDef { name: "Яссы и Молдова", owner: 41, lon: 27.20, lat: 46.60, region: 2, factories: 2, terrain: 0 }, // 214
        ProvinceDef { name: "Гельсингфорс", owner: 55, lon: 25.20, lat: 61.20, region: 2, factories: 3, terrain: 1 }, // 215
        ProvinceDef { name: "Улеаборг и Сев. Финляндия", owner: 55, lon: 27.00, lat: 64.80, region: 2, factories: 2, terrain: 1 }, // 216
        ProvinceDef { name: "Александровск и Карелия", owner: 0, lon: 33.00, lat: 64.50, region: 2, factories: 0, terrain: 1 }, // 217
        ProvinceDef { name: "Санкт-Петербург", owner: 0, lon: 30.40, lat: 59.80, region: 2, factories: 8, terrain: 1 }, // 218
        ProvinceDef { name: "Новгород и Псков", owner: 0, lon: 30.80, lat: 57.80, region: 2, factories: 0, terrain: 1 }, // 219
        ProvinceDef { name: "Дерпт и Лифляндия", owner: 0, lon: 25.20, lat: 58.20, region: 2, factories: 2, terrain: 0 }, // 220
        ProvinceDef { name: "Митава и Курляндия", owner: 0, lon: 23.40, lat: 55.80, region: 2, factories: 1, terrain: 0 }, // 221
        ProvinceDef { name: "Варшава", owner: 0, lon: 21.00, lat: 52.40, region: 2, factories: 4, terrain: 0 }, // 222
        ProvinceDef { name: "Лодзь и Калиш", owner: 0, lon: 19.20, lat: 51.50, region: 2, factories: 3, terrain: 0 }, // 223
        ProvinceDef { name: "Вильно и Гродно", owner: 0, lon: 25.20, lat: 54.00, region: 2, factories: 1, terrain: 1 }, // 224
        ProvinceDef { name: "Минск и Полесье", owner: 0, lon: 27.60, lat: 52.80, region: 2, factories: 0, terrain: 1 }, // 225
        ProvinceDef { name: "Могилёв и Витебск", owner: 0, lon: 30.40, lat: 54.60, region: 2, factories: 0, terrain: 1 }, // 226
        ProvinceDef { name: "Смоленск", owner: 0, lon: 32.60, lat: 55.00, region: 2, factories: 0, terrain: 1 }, // 227
        ProvinceDef { name: "Тверь и Ярославль", owner: 0, lon: 36.80, lat: 57.60, region: 2, factories: 2, terrain: 1 }, // 228
        ProvinceDef { name: "Архангельск и Двина", owner: 0, lon: 42.50, lat: 64.20, region: 2, factories: 0, terrain: 1 }, // 229
        ProvinceDef { name: "Вологда и Коми", owner: 0, lon: 48.00, lat: 61.50, region: 2, factories: 0, terrain: 1 }, // 230
        ProvinceDef { name: "Москва", owner: 0, lon: 37.60, lat: 55.80, region: 2, factories: 9, terrain: 1 }, // 231
        ProvinceDef { name: "Тула и Орёл", owner: 0, lon: 36.80, lat: 53.40, region: 2, factories: 2, terrain: 0 }, // 232
        ProvinceDef { name: "Воронеж и Курск", owner: 0, lon: 38.50, lat: 51.20, region: 2, factories: 2, terrain: 0 }, // 233
        ProvinceDef { name: "Нижний Новгород и Владимир", owner: 0, lon: 43.50, lat: 56.20, region: 2, factories: 3, terrain: 1 }, // 234
        ProvinceDef { name: "Казань и Средняя Волга", owner: 0, lon: 49.00, lat: 55.60, region: 2, factories: 2, terrain: 1 }, // 235
        ProvinceDef { name: "Вятка", owner: 0, lon: 50.50, lat: 58.50, region: 2, factories: 0, terrain: 1 }, // 236
        ProvinceDef { name: "Пермь и Северный Урал", owner: 0, lon: 56.50, lat: 59.50, region: 2, factories: 3, terrain: 2 }, // 237
        ProvinceDef { name: "Уфа и Южный Урал", owner: 0, lon: 56.50, lat: 54.50, region: 2, factories: 3, terrain: 2 }, // 238
        ProvinceDef { name: "Самара и Оренбург", owner: 0, lon: 52.50, lat: 52.20, region: 2, factories: 1, terrain: 0 }, // 239
        ProvinceDef { name: "Саратов и Пенза", owner: 0, lon: 45.50, lat: 52.20, region: 2, factories: 1, terrain: 0 }, // 240
        ProvinceDef { name: "Царицын", owner: 0, lon: 46.00, lat: 48.20, region: 2, factories: 0, terrain: 0 }, // 241
        ProvinceDef { name: "Волынь и Подолия", owner: 0, lon: 27.20, lat: 49.80, region: 2, factories: 0, terrain: 0 }, // 242
        ProvinceDef { name: "Киев", owner: 0, lon: 30.60, lat: 50.20, region: 2, factories: 3, terrain: 0 }, // 243
        ProvinceDef { name: "Чернигов и Полтава", owner: 0, lon: 33.40, lat: 50.60, region: 2, factories: 0, terrain: 0 }, // 244
        ProvinceDef { name: "Харьков", owner: 0, lon: 36.20, lat: 49.80, region: 2, factories: 3, terrain: 0 }, // 245
        ProvinceDef { name: "Екатеринослав и Донбасс", owner: 0, lon: 36.80, lat: 48.00, region: 2, factories: 5, terrain: 0 }, // 246
        ProvinceDef { name: "Одесса", owner: 0, lon: 31.20, lat: 47.00, region: 2, factories: 3, terrain: 0 }, // 247
        ProvinceDef { name: "Севастополь и Крым", owner: 0, lon: 34.20, lat: 45.60, region: 2, factories: 0, terrain: 0 }, // 248
        ProvinceDef { name: "Новочеркасск и Дон", owner: 0, lon: 40.80, lat: 48.20, region: 2, factories: 2, terrain: 0 }, // 249
        ProvinceDef { name: "Кубань и Ставрополь", owner: 0, lon: 40.50, lat: 45.20, region: 2, factories: 0, terrain: 0 }, // 250
        ProvinceDef { name: "Терская область и Дагестан", owner: 0, lon: 45.50, lat: 43.40, region: 2, factories: 0, terrain: 2 }, // 251
        ProvinceDef { name: "Риф и Сеута", owner: 10, lon: -4.40, lat: 35.25, region: 4, factories: 1, terrain: 2 }, // 252
        ProvinceDef { name: "Фес и Центральное Марокко", owner: 3, lon: -5.50, lat: 32.50, region: 4, factories: 0, terrain: 2 }, // 253
        ProvinceDef { name: "Марракеш и Атлас", owner: 3, lon: -8.20, lat: 30.50, region: 4, factories: 0, terrain: 2 }, // 254
        ProvinceDef { name: "Западный Алжир и Оран", owner: 3, lon: 0.50, lat: 33.00, region: 4, factories: 1, terrain: 2 }, // 255
        ProvinceDef { name: "Восточный Алжир и Константина", owner: 3, lon: 6.00, lat: 34.50, region: 4, factories: 1, terrain: 2 }, // 256
        ProvinceDef { name: "Алжирская Сахара", owner: 3, lon: 3.50, lat: 26.50, region: 4, factories: 0, terrain: 3 }, // 257
        ProvinceDef { name: "Тунис", owner: 3, lon: 9.50, lat: 34.50, region: 4, factories: 0, terrain: 0 }, // 258
        ProvinceDef { name: "Триполи и Триполитания", owner: 5, lon: 13.50, lat: 30.50, region: 4, factories: 0, terrain: 3 }, // 259
        ProvinceDef { name: "Феццан", owner: 5, lon: 15.50, lat: 24.50, region: 4, factories: 0, terrain: 3 }, // 260
        ProvinceDef { name: "Киренаика", owner: 5, lon: 21.50, lat: 29.00, region: 4, factories: 0, terrain: 3 }, // 261
        ProvinceDef { name: "Каир", owner: 54, lon: 30.50, lat: 29.50, region: 4, factories: 3, terrain: 3 }, // 262
        ProvinceDef { name: "Верхний Египет и Асуан", owner: 54, lon: 31.50, lat: 24.00, region: 4, factories: 2, terrain: 3 }, // 263
        ProvinceDef { name: "Хартум", owner: 4, lon: 32.00, lat: 17.50, region: 4, factories: 0, terrain: 3 }, // 264
        ProvinceDef { name: "Дарфур и Кордофан", owner: 4, lon: 26.50, lat: 13.50, region: 4, factories: 0, terrain: 3 }, // 265
        ProvinceDef { name: "Южный Судан", owner: 4, lon: 30.00, lat: 8.00, region: 4, factories: 0, terrain: 4 }, // 266
        ProvinceDef { name: "Мавритания", owner: 3, lon: -12.50, lat: 19.50, region: 4, factories: 0, terrain: 3 }, // 267
        ProvinceDef { name: "Дакар и Сенегал", owner: 3, lon: -14.50, lat: 14.20, region: 4, factories: 0, terrain: 0 }, // 268
        ProvinceDef { name: "Французский Судан и Тимбукту", owner: 3, lon: -4.50, lat: 16.50, region: 4, factories: 0, terrain: 3 }, // 269
        ProvinceDef { name: "Гвинея и Конакри", owner: 3, lon: -11.50, lat: 10.50, region: 4, factories: 0, terrain: 4 }, // 270
        ProvinceDef { name: "Либерия", owner: 33, lon: -9.20, lat: 6.50, region: 4, factories: 2, terrain: 4 }, // 271
        ProvinceDef { name: "Берег Слоновой Кости", owner: 3, lon: -5.20, lat: 7.50, region: 4, factories: 0, terrain: 4 }, // 272
        ProvinceDef { name: "Верхняя Вольта", owner: 3, lon: -2.00, lat: 12.20, region: 4, factories: 0, terrain: 0 }, // 273
        ProvinceDef { name: "Тоголенд", owner: 1, lon: 0.80, lat: 8.20, region: 4, factories: 0, terrain: 4 }, // 274
        ProvinceDef { name: "Дагомея", owner: 3, lon: 2.20, lat: 9.50, region: 4, factories: 0, terrain: 4 }, // 275
        ProvinceDef { name: "Нигер", owner: 3, lon: 8.50, lat: 18.50, region: 4, factories: 0, terrain: 3 }, // 276
        ProvinceDef { name: "Чад", owner: 3, lon: 15.00, lat: 15.50, region: 4, factories: 0, terrain: 3 }, // 277
        ProvinceDef { name: "Лагос и Зап. Нигерия", owner: 4, lon: 5.20, lat: 6.20, region: 4, factories: 0, terrain: 4 }, // 278
        ProvinceDef { name: "Северная Нигерия и Кано", owner: 4, lon: 7.80, lat: 11.40, region: 4, factories: 0, terrain: 0 }, // 279
        ProvinceDef { name: "Северный Камерун", owner: 1, lon: 13.50, lat: 9.50, region: 4, factories: 0, terrain: 0 }, // 280
        ProvinceDef { name: "Южный Камерун и Дуала", owner: 1, lon: 12.50, lat: 4.20, region: 4, factories: 0, terrain: 4 }, // 281
        ProvinceDef { name: "Габон и Среднее Конго", owner: 3, lon: 13.00, lat: -1.50, region: 4, factories: 0, terrain: 4 }, // 282
        ProvinceDef { name: "Убанги-Шари", owner: 3, lon: 16.00, lat: 6.50, region: 4, factories: 0, terrain: 4 }, // 283
        ProvinceDef { name: "Массауа и Эритрея", owner: 6, lon: 39.20, lat: 15.20, region: 4, factories: 0, terrain: 2 }, // 284
        ProvinceDef { name: "Тигре и Амхара", owner: 17, lon: 38.50, lat: 11.20, region: 4, factories: 1, terrain: 2 }, // 285
        ProvinceDef { name: "Аддис-Абеба", owner: 17, lon: 39.20, lat: 7.80, region: 4, factories: 2, terrain: 2 }, // 286
        ProvinceDef { name: "Огаден", owner: 17, lon: 44.20, lat: 7.20, region: 4, factories: 1, terrain: 3 }, // 287
        ProvinceDef { name: "Итальянское Сомали", owner: 6, lon: 48.00, lat: 5.50, region: 4, factories: 0, terrain: 3 }, // 288
        ProvinceDef { name: "Нижнее Конго и Леопольдвиль", owner: 62, lon: 17.50, lat: -4.50, region: 4, factories: 2, terrain: 4 }, // 289
        ProvinceDef { name: "Экваториальное Конго", owner: 62, lon: 22.50, lat: 0.50, region: 4, factories: 1, terrain: 4 }, // 290
        ProvinceDef { name: "Катанга и Киву", owner: 62, lon: 26.50, lat: -7.50, region: 4, factories: 1, terrain: 4 }, // 291
        ProvinceDef { name: "Уганда", owner: 4, lon: 32.50, lat: 1.50, region: 4, factories: 0, terrain: 4 }, // 292
        ProvinceDef { name: "Британская Восточная Африка", owner: 4, lon: 37.50, lat: 0.00, region: 4, factories: 0, terrain: 1 }, // 293
        ProvinceDef { name: "Северная Герм. Вост. Африка", owner: 1, lon: 34.50, lat: -4.20, region: 4, factories: 0, terrain: 1 }, // 294
        ProvinceDef { name: "Южная Герм. Вост. Африка", owner: 1, lon: 35.50, lat: -8.80, region: 4, factories: 0, terrain: 1 }, // 295
        ProvinceDef { name: "Северная Ангола и Луанда", owner: 11, lon: 16.50, lat: -9.50, region: 4, factories: 1, terrain: 1 }, // 296
        ProvinceDef { name: "Южная Ангола", owner: 11, lon: 17.50, lat: -15.00, region: 4, factories: 1, terrain: 1 }, // 297
        ProvinceDef { name: "Северный Мозамбик", owner: 11, lon: 36.50, lat: -14.50, region: 4, factories: 1, terrain: 1 }, // 298
        ProvinceDef { name: "Южный Мозамбик", owner: 11, lon: 34.00, lat: -22.50, region: 4, factories: 1, terrain: 1 }, // 299
        ProvinceDef { name: "Северная и Южная Родезия", owner: 4, lon: 28.50, lat: -16.50, region: 4, factories: 0, terrain: 1 }, // 300
        ProvinceDef { name: "Герм. Юго-Зап. Африка", owner: 1, lon: 16.50, lat: -22.50, region: 4, factories: 0, terrain: 3 }, // 301
        ProvinceDef { name: "Бечуаналенд", owner: 52, lon: 24.00, lat: -22.50, region: 4, factories: 0, terrain: 3 }, // 302
        ProvinceDef { name: "Кейптаун", owner: 52, lon: 21.50, lat: -31.50, region: 4, factories: 4, terrain: 0 }, // 303
        ProvinceDef { name: "Трансвааль и Наталь", owner: 52, lon: 28.50, lat: -27.00, region: 4, factories: 4, terrain: 0 }, // 304
        ProvinceDef { name: "Северный Мадагаскар", owner: 3, lon: 47.80, lat: -16.50, region: 5, factories: 0, terrain: 4 }, // 305
        ProvinceDef { name: "Южный Мадагаскар", owner: 3, lon: 45.80, lat: -22.00, region: 5, factories: 0, terrain: 4 }, // 306
        ProvinceDef { name: "Смирна", owner: 5, lon: 29.00, lat: 38.80, region: 6, factories: 2, terrain: 2 }, // 307
        ProvinceDef { name: "Ангора и Анатолия", owner: 5, lon: 33.50, lat: 39.50, region: 6, factories: 2, terrain: 2 }, // 308
        ProvinceDef { name: "Трапезунд", owner: 5, lon: 38.50, lat: 40.50, region: 6, factories: 2, terrain: 2 }, // 309
        ProvinceDef { name: "Эрзурум", owner: 5, lon: 41.50, lat: 39.00, region: 6, factories: 2, terrain: 2 }, // 310
        ProvinceDef { name: "Киликия и Адана", owner: 5, lon: 35.50, lat: 37.20, region: 6, factories: 2, terrain: 2 }, // 311
        ProvinceDef { name: "Мосул", owner: 5, lon: 43.50, lat: 36.00, region: 6, factories: 1, terrain: 2 }, // 312
        ProvinceDef { name: "Багдад", owner: 5, lon: 44.50, lat: 33.00, region: 6, factories: 0, terrain: 3 }, // 313
        ProvinceDef { name: "Басра", owner: 5, lon: 47.50, lat: 30.00, region: 6, factories: 0, terrain: 3 }, // 314
        ProvinceDef { name: "Дамаск", owner: 5, lon: 37.50, lat: 34.50, region: 6, factories: 1, terrain: 3 }, // 315
        ProvinceDef { name: "Иерусалим", owner: 5, lon: 35.50, lat: 31.50, region: 6, factories: 0, terrain: 3 }, // 316
        ProvinceDef { name: "Мекка и Хиджаз", owner: 5, lon: 39.50, lat: 24.00, region: 6, factories: 0, terrain: 3 }, // 317
        ProvinceDef { name: "Йемен и Асир", owner: 5, lon: 43.50, lat: 16.50, region: 6, factories: 0, terrain: 2 }, // 318
        ProvinceDef { name: "Неджд и Хаса", owner: 5, lon: 48.50, lat: 23.50, region: 6, factories: 0, terrain: 3 }, // 319
        ProvinceDef { name: "Маскат и Оман", owner: 36, lon: 56.50, lat: 21.50, region: 6, factories: 1, terrain: 3 }, // 320
        ProvinceDef { name: "Тебриз и Азербайджан", owner: 16, lon: 47.00, lat: 37.50, region: 6, factories: 1, terrain: 2 }, // 321
        ProvinceDef { name: "Гилян и Мазендеран", owner: 16, lon: 51.50, lat: 36.50, region: 6, factories: 1, terrain: 2 }, // 322
        ProvinceDef { name: "Тегеран", owner: 16, lon: 52.50, lat: 33.50, region: 6, factories: 1, terrain: 2 }, // 323
        ProvinceDef { name: "Хузестан и Исфахан", owner: 16, lon: 50.50, lat: 30.50, region: 6, factories: 1, terrain: 3 }, // 324
        ProvinceDef { name: "Фарс и Керман", owner: 16, lon: 56.00, lat: 28.50, region: 6, factories: 1, terrain: 3 }, // 325
        ProvinceDef { name: "Хорасан и Мешхед", owner: 16, lon: 59.00, lat: 34.50, region: 6, factories: 1, terrain: 3 }, // 326
        ProvinceDef { name: "Герат и Западный Афганистан", owner: 32, lon: 62.20, lat: 34.30, region: 6, factories: 1, terrain: 2 }, // 327
        ProvinceDef { name: "Кабул", owner: 32, lon: 69.20, lat: 35.80, region: 6, factories: 1, terrain: 2 }, // 328
        ProvinceDef { name: "Кандагар и Южный Афганистан", owner: 32, lon: 65.80, lat: 31.20, region: 6, factories: 1, terrain: 2 }, // 329
        ProvinceDef { name: "Кутаис и Батум", owner: 0, lon: 42.50, lat: 42.20, region: 6, factories: 0, terrain: 2 }, // 330
        ProvinceDef { name: "Тифлис", owner: 0, lon: 45.20, lat: 41.00, region: 6, factories: 0, terrain: 2 }, // 331
        ProvinceDef { name: "Баку", owner: 0, lon: 48.00, lat: 40.20, region: 6, factories: 2, terrain: 2 }, // 332
        ProvinceDef { name: "Уральск и Тургай", owner: 0, lon: 58.50, lat: 49.50, region: 6, factories: 0, terrain: 0 }, // 333
        ProvinceDef { name: "Акмолинск", owner: 0, lon: 69.50, lat: 51.50, region: 6, factories: 0, terrain: 0 }, // 334
        ProvinceDef { name: "Семипалатинск", owner: 0, lon: 78.50, lat: 49.50, region: 6, factories: 0, terrain: 0 }, // 335
        ProvinceDef { name: "Закаспийская область", owner: 0, lon: 58.00, lat: 39.50, region: 6, factories: 0, terrain: 3 }, // 336
        ProvinceDef { name: "Сырдарья и Арал", owner: 0, lon: 63.50, lat: 44.50, region: 6, factories: 0, terrain: 3 }, // 337
        ProvinceDef { name: "Самарканд и Бухара", owner: 56, lon: 66.50, lat: 39.50, region: 6, factories: 2, terrain: 3 }, // 338
        ProvinceDef { name: "Ташкент и Фергана", owner: 0, lon: 71.50, lat: 41.50, region: 6, factories: 0, terrain: 2 }, // 339
        ProvinceDef { name: "Семиречье и Верный", owner: 0, lon: 77.50, lat: 44.50, region: 6, factories: 0, terrain: 2 }, // 340
        ProvinceDef { name: "Обдорск и Север Тобольска", owner: 0, lon: 72.00, lat: 67.50, region: 6, factories: 0, terrain: 1 }, // 341
        ProvinceDef { name: "Тобольск и Сургут", owner: 0, lon: 68.50, lat: 61.00, region: 6, factories: 0, terrain: 1 }, // 342
        ProvinceDef { name: "Тюмень и Курган", owner: 0, lon: 66.50, lat: 56.00, region: 6, factories: 0, terrain: 0 }, // 343
        ProvinceDef { name: "Омск и Бараба", owner: 0, lon: 75.50, lat: 55.50, region: 6, factories: 0, terrain: 0 }, // 344
        ProvinceDef { name: "Барнаул и Алтай", owner: 0, lon: 82.50, lat: 53.50, region: 6, factories: 0, terrain: 2 }, // 345
        ProvinceDef { name: "Томск и Новониколаевск", owner: 0, lon: 84.50, lat: 58.50, region: 6, factories: 0, terrain: 1 }, // 346
        ProvinceDef { name: "Туруханск и Таймыр", owner: 0, lon: 92.00, lat: 69.00, region: 6, factories: 0, terrain: 1 }, // 347
        ProvinceDef { name: "Енисейск и Красноярск", owner: 0, lon: 93.50, lat: 60.00, region: 6, factories: 0, terrain: 1 }, // 348
        ProvinceDef { name: "Иркутск и Байкал", owner: 0, lon: 105.50, lat: 56.50, region: 6, factories: 0, terrain: 1 }, // 349
        ProvinceDef { name: "Забайкалье и Чита", owner: 0, lon: 116.00, lat: 53.00, region: 6, factories: 0, terrain: 2 }, // 350
        ProvinceDef { name: "Западная Якутия и Вилюй", owner: 0, lon: 118.00, lat: 65.00, region: 6, factories: 0, terrain: 1 }, // 351
        ProvinceDef { name: "Восточная Якутия и Алдан", owner: 0, lon: 133.00, lat: 63.00, region: 6, factories: 0, terrain: 1 }, // 352
        ProvinceDef { name: "Амурская область", owner: 0, lon: 130.50, lat: 53.50, region: 6, factories: 0, terrain: 1 }, // 353
        ProvinceDef { name: "Владивосток", owner: 0, lon: 134.50, lat: 46.00, region: 6, factories: 1, terrain: 1 }, // 354
        ProvinceDef { name: "Охотск и Колыма", owner: 0, lon: 148.00, lat: 62.50, region: 6, factories: 0, terrain: 2 }, // 355
        ProvinceDef { name: "Камчатка и Чукотка", owner: 0, lon: 164.00, lat: 61.00, region: 6, factories: 0, terrain: 2 }, // 356
        ProvinceDef { name: "Белуджистан и Кветта", owner: 49, lon: 65.50, lat: 27.50, region: 6, factories: 0, terrain: 3 }, // 357
        ProvinceDef { name: "Карачи и Синд", owner: 49, lon: 69.50, lat: 26.00, region: 6, factories: 0, terrain: 3 }, // 358
        ProvinceDef { name: "Лахор и Пенджаб", owner: 49, lon: 74.00, lat: 31.00, region: 6, factories: 2, terrain: 0 }, // 359
        ProvinceDef { name: "Кашмир", owner: 49, lon: 76.50, lat: 34.20, region: 6, factories: 0, terrain: 2 }, // 360
        ProvinceDef { name: "Раджпутана", owner: 49, lon: 74.00, lat: 26.50, region: 6, factories: 0, terrain: 3 }, // 361
        ProvinceDef { name: "Бомбей", owner: 49, lon: 73.00, lat: 20.50, region: 6, factories: 3, terrain: 0 }, // 362
        ProvinceDef { name: "Дели", owner: 49, lon: 79.50, lat: 27.20, region: 6, factories: 3, terrain: 0 }, // 363
        ProvinceDef { name: "Катманду и Непал", owner: 37, lon: 85.30, lat: 27.80, region: 6, factories: 1, terrain: 2 }, // 364
        ProvinceDef { name: "Центральные провинции", owner: 49, lon: 79.50, lat: 22.00, region: 6, factories: 0, terrain: 1 }, // 365
        ProvinceDef { name: "Бихар и Орисса", owner: 49, lon: 85.00, lat: 22.50, region: 6, factories: 2, terrain: 0 }, // 366
        ProvinceDef { name: "Калькутта", owner: 49, lon: 89.50, lat: 24.20, region: 6, factories: 3, terrain: 0 }, // 367
        ProvinceDef { name: "Ассам", owner: 49, lon: 93.50, lat: 26.20, region: 6, factories: 0, terrain: 4 }, // 368
        ProvinceDef { name: "Хайдарабад и Декан", owner: 49, lon: 77.50, lat: 17.00, region: 6, factories: 1, terrain: 0 }, // 369
        ProvinceDef { name: "Мадрас", owner: 49, lon: 78.20, lat: 11.50, region: 6, factories: 2, terrain: 0 }, // 370
        ProvinceDef { name: "Цейлон", owner: 4, lon: 80.60, lat: 7.50, region: 6, factories: 1, terrain: 4 }, // 371
        ProvinceDef { name: "Рангун и Бирма", owner: 49, lon: 96.20, lat: 20.50, region: 6, factories: 2, terrain: 4 }, // 372
        ProvinceDef { name: "Куала-Лумпур и Малайя", owner: 4, lon: 101.50, lat: 4.50, region: 6, factories: 0, terrain: 4 }, // 373
        ProvinceDef { name: "Кашгария и Илийский край", owner: 9, lon: 83.50, lat: 41.50, region: 6, factories: 0, terrain: 3 }, // 374
        ProvinceDef { name: "Западный Тибет", owner: 9, lon: 84.00, lat: 32.50, region: 6, factories: 0, terrain: 2 }, // 375
        ProvinceDef { name: "Лхаса", owner: 9, lon: 93.50, lat: 31.00, region: 6, factories: 0, terrain: 2 }, // 376
        ProvinceDef { name: "Цинхай и Ганьсу", owner: 9, lon: 99.50, lat: 36.50, region: 6, factories: 1, terrain: 2 }, // 377
        ProvinceDef { name: "Урга и Монголия", owner: 9, lon: 103.50, lat: 47.00, region: 6, factories: 0, terrain: 3 }, // 378
        ProvinceDef { name: "Внутренняя Монголия", owner: 9, lon: 112.00, lat: 42.50, region: 6, factories: 1, terrain: 3 }, // 379
        ProvinceDef { name: "Хэйлунцзян и Цицикар", owner: 9, lon: 125.50, lat: 48.50, region: 6, factories: 1, terrain: 1 }, // 380
        ProvinceDef { name: "Харбин", owner: 9, lon: 128.00, lat: 44.50, region: 6, factories: 1, terrain: 1 }, // 381
        ProvinceDef { name: "Мукден", owner: 9, lon: 123.00, lat: 41.80, region: 6, factories: 1, terrain: 0 }, // 382
        ProvinceDef { name: "Пекин", owner: 9, lon: 116.50, lat: 39.20, region: 6, factories: 2, terrain: 0 }, // 383
        ProvinceDef { name: "Цзинань и Шаньдун", owner: 9, lon: 118.50, lat: 36.20, region: 6, factories: 1, terrain: 0 }, // 384
        ProvinceDef { name: "Шаньси и Шэньси", owner: 9, lon: 110.00, lat: 36.00, region: 6, factories: 1, terrain: 2 }, // 385
        ProvinceDef { name: "Хэнань и Аньхой", owner: 9, lon: 115.50, lat: 33.00, region: 6, factories: 1, terrain: 0 }, // 386
        ProvinceDef { name: "Чэнду и Сычуань", owner: 9, lon: 104.50, lat: 30.50, region: 6, factories: 1, terrain: 2 }, // 387
        ProvinceDef { name: "Ухань", owner: 9, lon: 112.50, lat: 30.80, region: 6, factories: 1, terrain: 0 }, // 388
        ProvinceDef { name: "Шанхай", owner: 9, lon: 119.50, lat: 31.80, region: 6, factories: 2, terrain: 0 }, // 389
        ProvinceDef { name: "Чжэцзян и Цзянси", owner: 9, lon: 117.50, lat: 28.00, region: 6, factories: 1, terrain: 2 }, // 390
        ProvinceDef { name: "Хунань и Гуйчжоу", owner: 9, lon: 109.50, lat: 27.00, region: 6, factories: 1, terrain: 2 }, // 391
        ProvinceDef { name: "Юньнань и Куньмин", owner: 9, lon: 102.50, lat: 24.50, region: 6, factories: 1, terrain: 2 }, // 392
        ProvinceDef { name: "Фучжоу и Амой", owner: 9, lon: 115.50, lat: 24.20, region: 6, factories: 2, terrain: 0 }, // 393
        ProvinceDef { name: "Гуанси и Наньнин", owner: 9, lon: 109.00, lat: 23.20, region: 6, factories: 1, terrain: 2 }, // 394
        ProvinceDef { name: "Бангкок", owner: 22, lon: 101.00, lat: 15.00, region: 6, factories: 3, terrain: 4 }, // 395
        ProvinceDef { name: "Тонкин и Лаос", owner: 58, lon: 104.50, lat: 20.50, region: 6, factories: 3, terrain: 4 }, // 396
        ProvinceDef { name: "Сайгон и Юж. Аннам", owner: 58, lon: 107.00, lat: 13.50, region: 6, factories: 2, terrain: 4 }, // 397
        ProvinceDef { name: "Северная Корея", owner: 60, lon: 126.50, lat: 39.50, region: 6, factories: 2, terrain: 2 }, // 398
        ProvinceDef { name: "Сеул", owner: 60, lon: 128.00, lat: 36.00, region: 6, factories: 1, terrain: 2 }, // 399
        ProvinceDef { name: "Тайвань", owner: 8, lon: 121.00, lat: 23.60, region: 6, factories: 1, terrain: 2 }, // 400
        ProvinceDef { name: "Карафуто (Южный Сахалин)", owner: 8, lon: 142.60, lat: 49.00, region: 6, factories: 1, terrain: 1 }, // 401
        ProvinceDef { name: "Хоккайдо", owner: 8, lon: 142.50, lat: 43.30, region: 7, factories: 2, terrain: 2 }, // 402
        ProvinceDef { name: "Тохоку и Сев. Хонсю", owner: 8, lon: 140.80, lat: 39.50, region: 7, factories: 3, terrain: 2 }, // 403
        ProvinceDef { name: "Токио", owner: 8, lon: 139.60, lat: 36.00, region: 7, factories: 8, terrain: 0 }, // 404
        ProvinceDef { name: "Нагоя", owner: 8, lon: 137.00, lat: 35.50, region: 7, factories: 4, terrain: 2 }, // 405
        ProvinceDef { name: "Осака и Киото", owner: 8, lon: 134.50, lat: 34.60, region: 7, factories: 7, terrain: 2 }, // 406
        ProvinceDef { name: "Фукуока", owner: 8, lon: 131.20, lat: 32.80, region: 7, factories: 4, terrain: 2 }, // 407
        ProvinceDef { name: "Манила", owner: 61, lon: 121.20, lat: 15.50, region: 8, factories: 3, terrain: 4 }, // 408
        ProvinceDef { name: "Минданао и Висайи", owner: 61, lon: 124.20, lat: 7.50, region: 8, factories: 1, terrain: 4 }, // 409
        ProvinceDef { name: "Северная Суматра и Ачех", owner: 59, lon: 98.50, lat: 2.50, region: 8, factories: 1, terrain: 4 }, // 410
        ProvinceDef { name: "Южная Суматра", owner: 59, lon: 103.50, lat: -3.50, region: 8, factories: 1, terrain: 4 }, // 411
        ProvinceDef { name: "Батавия", owner: 59, lon: 107.80, lat: -6.90, region: 8, factories: 2, terrain: 4 }, // 412
        ProvinceDef { name: "Сурабая", owner: 59, lon: 112.20, lat: -7.60, region: 8, factories: 2, terrain: 4 }, // 413
        ProvinceDef { name: "Британское Борнео", owner: 4, lon: 115.50, lat: 4.50, region: 8, factories: 0, terrain: 4 }, // 414
        ProvinceDef { name: "Западное Борнео", owner: 59, lon: 111.50, lat: -1.00, region: 8, factories: 0, terrain: 4 }, // 415
        ProvinceDef { name: "Восточное Борнео", owner: 59, lon: 116.20, lat: -1.20, region: 8, factories: 1, terrain: 4 }, // 416
        ProvinceDef { name: "Сулавеси (Целебес)", owner: 59, lon: 121.50, lat: -2.00, region: 8, factories: 0, terrain: 4 }, // 417
        ProvinceDef { name: "Западная Новая Гвинея", owner: 59, lon: 136.50, lat: -4.50, region: 8, factories: 0, terrain: 4 }, // 418
        ProvinceDef { name: "Германская Новая Гвинея", owner: 1, lon: 145.50, lat: -6.50, region: 8, factories: 0, terrain: 4 }, // 419
        ProvinceDef { name: "Новая Ирландия и Бугенвиль", owner: 1, lon: 153.00, lat: -7.00, region: 8, factories: 0, terrain: 4 }, // 420
        ProvinceDef { name: "Восточные Каролины и Марианны", owner: 1, lon: 148.00, lat: 10.50, region: 8, factories: 0, terrain: 4 }, // 421
        ProvinceDef { name: "Новая Каледония и Фиджи", owner: 3, lon: 171.00, lat: -19.50, region: 8, factories: 0, terrain: 4 }, // 422
        ProvinceDef { name: "Гавайские острова", owner: 7, lon: -157.50, lat: 20.50, region: 8, factories: 0, terrain: 2 }, // 423
        ProvinceDef { name: "Перт", owner: 51, lon: 118.50, lat: -29.50, region: 9, factories: 1, terrain: 3 }, // 424
        ProvinceDef { name: "Пилбара и Кимберли", owner: 51, lon: 123.50, lat: -19.50, region: 9, factories: 0, terrain: 3 }, // 425
        ProvinceDef { name: "Северная территория и Дарвин", owner: 51, lon: 133.50, lat: -16.50, region: 9, factories: 0, terrain: 3 }, // 426
        ProvinceDef { name: "Аделаида", owner: 51, lon: 136.50, lat: -31.00, region: 9, factories: 1, terrain: 3 }, // 427
        ProvinceDef { name: "Северный Квинсленд", owner: 51, lon: 144.50, lat: -18.50, region: 9, factories: 0, terrain: 4 }, // 428
        ProvinceDef { name: "Брисбен", owner: 51, lon: 148.50, lat: -26.00, region: 9, factories: 1, terrain: 0 }, // 429
        ProvinceDef { name: "Сидней", owner: 51, lon: 147.50, lat: -32.50, region: 9, factories: 4, terrain: 0 }, // 430
        ProvinceDef { name: "Мельбурн", owner: 51, lon: 144.50, lat: -37.20, region: 9, factories: 3, terrain: 0 }, // 431
        ProvinceDef { name: "Тасмания", owner: 51, lon: 146.50, lat: -42.00, region: 9, factories: 1, terrain: 1 }, // 432
        ProvinceDef { name: "Северный остров (Окленд)", owner: 53, lon: 175.50, lat: -38.50, region: 10, factories: 2, terrain: 2 }, // 433
        ProvinceDef { name: "Южный остров (Крайстчерч)", owner: 53, lon: 170.50, lat: -43.50, region: 10, factories: 2, terrain: 2 }, // 434
        ProvinceDef { name: "Выборг и Карельский перешеек", owner: 55, lon: 28.80, lat: 60.80, region: 2, factories: 0, terrain: 1 }, // 435
        ProvinceDef { name: "Або-Бьёрнеборг", owner: 55, lon: 22.40, lat: 61.30, region: 2, factories: 0, terrain: 1 }, // 436
        ProvinceDef { name: "Ваза и Остроботния", owner: 55, lon: 22.80, lat: 63.10, region: 2, factories: 0, terrain: 1 }, // 437
        ProvinceDef { name: "Куопио и Саволакс", owner: 55, lon: 27.90, lat: 62.90, region: 2, factories: 0, terrain: 1 }, // 438
        ProvinceDef { name: "Лапландия и Рованиеми", owner: 55, lon: 25.50, lat: 67.20, region: 2, factories: 0, terrain: 1 }, // 439
        ProvinceDef { name: "Кольский полуостров", owner: 0, lon: 35.80, lat: 67.60, region: 2, factories: 0, terrain: 1 }, // 440
        ProvinceDef { name: "Олонец и Петрозаводск", owner: 0, lon: 33.80, lat: 61.90, region: 2, factories: 0, terrain: 1 }, // 441
        ProvinceDef { name: "Кемь и Поморье", owner: 0, lon: 34.40, lat: 65.10, region: 2, factories: 0, terrain: 1 }, // 442
        ProvinceDef { name: "Мезень и Печора", owner: 0, lon: 48.00, lat: 66.20, region: 2, factories: 0, terrain: 1 }, // 443
        ProvinceDef { name: "Большеземельская тундра", owner: 0, lon: 56.00, lat: 67.20, region: 2, factories: 0, terrain: 1 }, // 444
        ProvinceDef { name: "Усть-Сысольск", owner: 0, lon: 51.20, lat: 62.20, region: 2, factories: 0, terrain: 1 }, // 445
        ProvinceDef { name: "Котлас и Великий Устюг", owner: 0, lon: 46.20, lat: 60.60, region: 2, factories: 0, terrain: 1 }, // 446
        ProvinceDef { name: "Каргополь и Онега", owner: 0, lon: 38.60, lat: 62.20, region: 2, factories: 0, terrain: 1 }, // 447
        ProvinceDef { name: "Пинега и Лешуконское", owner: 0, lon: 44.80, lat: 64.90, region: 2, factories: 0, terrain: 1 }, // 448
        ProvinceDef { name: "Ухта и Печорский край", owner: 0, lon: 55.20, lat: 64.20, region: 2, factories: 0, terrain: 1 }, // 449
        ProvinceDef { name: "Луга и Гдов", owner: 0, lon: 29.20, lat: 58.60, region: 2, factories: 0, terrain: 1 }, // 450
        ProvinceDef { name: "Великие Луки", owner: 0, lon: 30.80, lat: 56.40, region: 2, factories: 0, terrain: 1 }, // 451
        ProvinceDef { name: "Тихвин и Череповец", owner: 0, lon: 35.60, lat: 59.50, region: 2, factories: 0, terrain: 1 }, // 452
        ProvinceDef { name: "Ревель (Эстляндия)", owner: 0, lon: 24.80, lat: 59.20, region: 2, factories: 0, terrain: 0 }, // 453
        ProvinceDef { name: "Юрьев и Псковское озеро", owner: 0, lon: 26.80, lat: 58.20, region: 2, factories: 0, terrain: 0 }, // 454
        ProvinceDef { name: "Рига", owner: 0, lon: 24.80, lat: 57.10, region: 2, factories: 0, terrain: 0 }, // 455
        ProvinceDef { name: "Виндава и Либава", owner: 0, lon: 21.80, lat: 56.80, region: 2, factories: 0, terrain: 0 }, // 456
        ProvinceDef { name: "Ковно и Жемайтия", owner: 0, lon: 22.80, lat: 55.20, region: 2, factories: 0, terrain: 0 }, // 457
        ProvinceDef { name: "Люблин и Холм", owner: 0, lon: 22.80, lat: 51.30, region: 2, factories: 0, terrain: 0 }, // 458
        ProvinceDef { name: "Радом и Кельце", owner: 0, lon: 20.80, lat: 50.90, region: 2, factories: 0, terrain: 1 }, // 459
        ProvinceDef { name: "Седлец и Подляшье", owner: 0, lon: 22.60, lat: 52.30, region: 2, factories: 0, terrain: 0 }, // 460
        ProvinceDef { name: "Гродно и Белосток", owner: 0, lon: 23.70, lat: 53.30, region: 2, factories: 0, terrain: 1 }, // 461
        ProvinceDef { name: "Брест-Литовск", owner: 0, lon: 24.20, lat: 52.10, region: 2, factories: 0, terrain: 1 }, // 462
        ProvinceDef { name: "Пинск и Припять", owner: 0, lon: 26.40, lat: 52.00, region: 2, factories: 0, terrain: 1 }, // 463
        ProvinceDef { name: "Гомель и Мозырь", owner: 0, lon: 29.80, lat: 52.30, region: 2, factories: 0, terrain: 1 }, // 464
        ProvinceDef { name: "Полоцк и Двинск", owner: 0, lon: 27.60, lat: 55.60, region: 2, factories: 0, terrain: 1 }, // 465
        ProvinceDef { name: "Орша и Борисов", owner: 0, lon: 29.30, lat: 54.40, region: 2, factories: 0, terrain: 1 }, // 466
        ProvinceDef { name: "Бобруйск и Слуцк", owner: 0, lon: 28.60, lat: 53.20, region: 2, factories: 0, terrain: 1 }, // 467
        ProvinceDef { name: "Ржев и Вязьма", owner: 0, lon: 34.40, lat: 55.80, region: 2, factories: 0, terrain: 1 }, // 468
        ProvinceDef { name: "Ярославль и Рыбинск", owner: 0, lon: 39.20, lat: 57.80, region: 2, factories: 0, terrain: 1 }, // 469
        ProvinceDef { name: "Кострома", owner: 0, lon: 41.80, lat: 58.00, region: 2, factories: 0, terrain: 1 }, // 470
        ProvinceDef { name: "Вологда", owner: 0, lon: 40.40, lat: 59.60, region: 2, factories: 0, terrain: 1 }, // 471
        ProvinceDef { name: "Галич и Шарья", owner: 0, lon: 44.20, lat: 58.60, region: 2, factories: 0, terrain: 1 }, // 472
        ProvinceDef { name: "Владимир и Иваново-Вознесенск", owner: 0, lon: 40.80, lat: 56.40, region: 2, factories: 0, terrain: 1 }, // 473
        ProvinceDef { name: "Калуга", owner: 0, lon: 35.80, lat: 54.50, region: 2, factories: 0, terrain: 1 }, // 474
        ProvinceDef { name: "Рязань", owner: 0, lon: 39.80, lat: 54.60, region: 2, factories: 0, terrain: 0 }, // 475
        ProvinceDef { name: "Брянск и Трубчевск", owner: 0, lon: 34.20, lat: 53.20, region: 2, factories: 0, terrain: 1 }, // 476
        ProvinceDef { name: "Тамбов", owner: 0, lon: 41.40, lat: 52.80, region: 2, factories: 0, terrain: 0 }, // 477
        ProvinceDef { name: "Липецк и Елец", owner: 0, lon: 39.00, lat: 52.60, region: 2, factories: 0, terrain: 0 }, // 478
        ProvinceDef { name: "Курск", owner: 0, lon: 36.20, lat: 51.70, region: 2, factories: 0, terrain: 0 }, // 479
        ProvinceDef { name: "Белгород", owner: 0, lon: 36.80, lat: 50.80, region: 2, factories: 0, terrain: 0 }, // 480
        ProvinceDef { name: "Пенза", owner: 0, lon: 44.80, lat: 53.20, region: 2, factories: 0, terrain: 0 }, // 481
        ProvinceDef { name: "Симбирск", owner: 0, lon: 48.20, lat: 54.20, region: 2, factories: 0, terrain: 0 }, // 482
        ProvinceDef { name: "Ветлуга и Урень", owner: 0, lon: 46.20, lat: 57.40, region: 2, factories: 0, terrain: 1 }, // 483
        ProvinceDef { name: "Глазов и Ижевск", owner: 0, lon: 52.80, lat: 57.60, region: 2, factories: 0, terrain: 1 }, // 484
        ProvinceDef { name: "Чердынь и Соликамск", owner: 0, lon: 56.60, lat: 60.80, region: 2, factories: 0, terrain: 2 }, // 485
        ProvinceDef { name: "Кунгур и Красноуфимск", owner: 0, lon: 57.40, lat: 57.20, region: 2, factories: 0, terrain: 2 }, // 486
        ProvinceDef { name: "Оренбург", owner: 0, lon: 55.20, lat: 51.80, region: 2, factories: 0, terrain: 0 }, // 487
        ProvinceDef { name: "Николаевск", owner: 0, lon: 48.60, lat: 51.80, region: 2, factories: 0, terrain: 0 }, // 488
        ProvinceDef { name: "Балашов и Камышин", owner: 0, lon: 44.40, lat: 50.80, region: 2, factories: 0, terrain: 0 }, // 489
        ProvinceDef { name: "Астрахань", owner: 0, lon: 47.80, lat: 46.40, region: 2, factories: 0, terrain: 0 }, // 490
        ProvinceDef { name: "Калмыцкая степь", owner: 0, lon: 44.60, lat: 46.60, region: 2, factories: 0, terrain: 0 }, // 491
        ProvinceDef { name: "Сызрань и Вольск", owner: 0, lon: 47.80, lat: 52.80, region: 2, factories: 0, terrain: 0 }, // 492
        ProvinceDef { name: "Стерлитамак", owner: 0, lon: 56.20, lat: 53.60, region: 2, factories: 0, terrain: 2 }, // 493
        ProvinceDef { name: "Самара", owner: 0, lon: 50.40, lat: 53.20, region: 2, factories: 0, terrain: 0 }, // 494
        ProvinceDef { name: "Житомир и Волынь", owner: 0, lon: 28.60, lat: 50.60, region: 2, factories: 0, terrain: 1 }, // 495
        ProvinceDef { name: "Каменец-Подольск", owner: 0, lon: 26.80, lat: 48.80, region: 2, factories: 0, terrain: 0 }, // 496
        ProvinceDef { name: "Бессарабия и Кишинёв", owner: 0, lon: 28.80, lat: 47.00, region: 2, factories: 0, terrain: 0 }, // 497
        ProvinceDef { name: "Винница и Умань", owner: 0, lon: 29.40, lat: 49.00, region: 2, factories: 0, terrain: 0 }, // 498
        ProvinceDef { name: "Черкассы и Кременчуг", owner: 0, lon: 32.60, lat: 49.20, region: 2, factories: 0, terrain: 0 }, // 499
        ProvinceDef { name: "Полтава", owner: 0, lon: 34.40, lat: 49.60, region: 2, factories: 0, terrain: 0 }, // 500
        ProvinceDef { name: "Сумы и Конотоп", owner: 0, lon: 34.20, lat: 51.20, region: 2, factories: 0, terrain: 0 }, // 501
        ProvinceDef { name: "Николаев и Елисаветград", owner: 0, lon: 32.00, lat: 47.80, region: 2, factories: 0, terrain: 0 }, // 502
        ProvinceDef { name: "Измаил и Буджак", owner: 0, lon: 29.20, lat: 45.80, region: 2, factories: 0, terrain: 0 }, // 503
        ProvinceDef { name: "Таврия и Мелитополь", owner: 0, lon: 34.80, lat: 46.60, region: 2, factories: 0, terrain: 0 }, // 504
        ProvinceDef { name: "Мариуполь и Приазовье", owner: 0, lon: 37.60, lat: 47.10, region: 2, factories: 0, terrain: 0 }, // 505
        ProvinceDef { name: "Луганск и Бахмут", owner: 0, lon: 39.00, lat: 48.60, region: 2, factories: 0, terrain: 0 }, // 506
        ProvinceDef { name: "Ростов-на-Дону", owner: 0, lon: 39.80, lat: 47.40, region: 2, factories: 0, terrain: 0 }, // 507
        ProvinceDef { name: "Хопёр и Богучар", owner: 0, lon: 41.20, lat: 50.20, region: 2, factories: 0, terrain: 0 }, // 508
        ProvinceDef { name: "Морозовск и Цимла", owner: 0, lon: 42.40, lat: 48.20, region: 2, factories: 0, terrain: 0 }, // 509
        ProvinceDef { name: "Екатеринодар", owner: 0, lon: 39.00, lat: 45.20, region: 2, factories: 0, terrain: 0 }, // 510
        ProvinceDef { name: "Ставрополь", owner: 0, lon: 42.20, lat: 45.20, region: 2, factories: 0, terrain: 0 }, // 511
        ProvinceDef { name: "Новороссийск и Сочи", owner: 0, lon: 38.62, lat: 44.38, region: 2, factories: 0, terrain: 2 }, // 512
        ProvinceDef { name: "Владикавказ и Терек", owner: 0, lon: 44.60, lat: 43.20, region: 2, factories: 0, terrain: 2 }, // 513
        ProvinceDef { name: "Грозный и Чечня", owner: 0, lon: 45.80, lat: 43.30, region: 2, factories: 0, terrain: 2 }, // 514
        ProvinceDef { name: "Петровск и Дербент", owner: 0, lon: 47.60, lat: 42.40, region: 2, factories: 0, terrain: 2 }, // 515
        ProvinceDef { name: "Пятигорск и Кабарда", owner: 0, lon: 43.20, lat: 43.80, region: 2, factories: 0, terrain: 2 }, // 516
        ProvinceDef { name: "Восточная Фризия и Ольденбург", owner: 1, lon: 7.90, lat: 53.30, region: 2, factories: 0, terrain: 0 }, // 517
        ProvinceDef { name: "Росток и Мекленбург", owner: 1, lon: 12.10, lat: 53.80, region: 2, factories: 0, terrain: 0 }, // 518
        ProvinceDef { name: "Брауншвейг и Гарц", owner: 1, lon: 10.60, lat: 52.10, region: 2, factories: 0, terrain: 1 }, // 519
        ProvinceDef { name: "Штутгарт", owner: 1, lon: 9.40, lat: 48.70, region: 2, factories: 0, terrain: 1 }, // 520
        ProvinceDef { name: "Нижняя Бавария и Регенсбург", owner: 1, lon: 12.60, lat: 48.80, region: 2, factories: 0, terrain: 1 }, // 521
        ProvinceDef { name: "Верхняя Франкония и Байройт", owner: 1, lon: 11.20, lat: 50.00, region: 2, factories: 0, terrain: 1 }, // 522
        ProvinceDef { name: "Тюрингия и Эрфурт", owner: 1, lon: 11.00, lat: 50.90, region: 2, factories: 0, terrain: 1 }, // 523
        ProvinceDef { name: "Франкфурт", owner: 1, lon: 8.60, lat: 50.20, region: 2, factories: 0, terrain: 1 }, // 524
        ProvinceDef { name: "Нижняя Силезия и Гёрлиц", owner: 1, lon: 15.60, lat: 51.30, region: 2, factories: 0, terrain: 0 }, // 525
        ProvinceDef { name: "Данциг", owner: 1, lon: 18.40, lat: 54.00, region: 2, factories: 0, terrain: 0 }, // 526
        ProvinceDef { name: "Мазурия и Алленштейн", owner: 1, lon: 20.80, lat: 53.80, region: 2, factories: 0, terrain: 1 }, // 527
        ProvinceDef { name: "Восточный Бранденбург и Франкфурт-О.", owner: 1, lon: 14.80, lat: 52.40, region: 2, factories: 0, terrain: 0 }, // 528
        ProvinceDef { name: "Дальняя Померания и Кёслин", owner: 1, lon: 16.50, lat: 54.10, region: 2, factories: 0, terrain: 0 }, // 529
        ProvinceDef { name: "Пльзень и Западная Богемия", owner: 2, lon: 13.30, lat: 49.70, region: 2, factories: 0, terrain: 2 }, // 530
        ProvinceDef { name: "Рейхенберг и Сев. Богемия", owner: 2, lon: 14.80, lat: 50.70, region: 2, factories: 0, terrain: 2 }, // 531
        ProvinceDef { name: "Южная Богемия", owner: 2, lon: 14.40, lat: 49.00, region: 2, factories: 0, terrain: 1 }, // 532
        ProvinceDef { name: "Линц и Верхняя Австрия", owner: 2, lon: 14.10, lat: 48.20, region: 2, factories: 0, terrain: 1 }, // 533
        ProvinceDef { name: "Тренто и Южный Тироль", owner: 2, lon: 11.40, lat: 46.60, region: 2, factories: 0, terrain: 2 }, // 534
        ProvinceDef { name: "Зальцбург и Форарльберг", owner: 2, lon: 12.80, lat: 47.40, region: 2, factories: 0, terrain: 2 }, // 535
        ProvinceDef { name: "Славония и Осиек", owner: 2, lon: 17.60, lat: 45.50, region: 2, factories: 0, terrain: 0 }, // 536
        ProvinceDef { name: "Герцеговина и Мостар", owner: 2, lon: 17.80, lat: 43.40, region: 2, factories: 0, terrain: 2 }, // 537
        ProvinceDef { name: "Дебрецен", owner: 2, lon: 21.40, lat: 47.40, region: 2, factories: 0, terrain: 0 }, // 538
        ProvinceDef { name: "Сегед", owner: 2, lon: 19.60, lat: 46.20, region: 2, factories: 0, terrain: 0 }, // 539
        ProvinceDef { name: "Северная Трансильвания и Клуж", owner: 2, lon: 23.60, lat: 47.00, region: 2, factories: 0, terrain: 2 }, // 540
        ProvinceDef { name: "Кронштадт и Брашов", owner: 2, lon: 25.00, lat: 45.90, region: 2, factories: 0, terrain: 2 }, // 541
        ProvinceDef { name: "Темешвар и Банат", owner: 2, lon: 21.40, lat: 45.60, region: 2, factories: 0, terrain: 0 }, // 542
        ProvinceDef { name: "Черновцы и Буковина", owner: 2, lon: 25.60, lat: 48.20, region: 2, factories: 0, terrain: 2 }, // 543
        ProvinceDef { name: "Тарнополь и Станиславов", owner: 2, lon: 25.10, lat: 49.00, region: 2, factories: 0, terrain: 0 }, // 544
        ProvinceDef { name: "Перемышль и Карпаты", owner: 2, lon: 22.60, lat: 49.60, region: 2, factories: 0, terrain: 2 }, // 545
        ProvinceDef { name: "Нант", owner: 3, lon: -1.30, lat: 47.40, region: 2, factories: 1, terrain: 0 }, // 546
        ProvinceDef { name: "Кале и Па-де-Кале", owner: 3, lon: 2.00, lat: 50.60, region: 2, factories: 2, terrain: 0 }, // 547
        ProvinceDef { name: "Орлеан и Бурж", owner: 3, lon: 1.80, lat: 47.40, region: 2, factories: 0, terrain: 0 }, // 548
        ProvinceDef { name: "Реймс и Арденны", owner: 3, lon: 4.40, lat: 49.50, region: 2, factories: 0, terrain: 0 }, // 549
        ProvinceDef { name: "Труа и Шампань", owner: 3, lon: 4.20, lat: 48.20, region: 2, factories: 0, terrain: 0 }, // 550
        ProvinceDef { name: "Франш-Конте и Безансон", owner: 3, lon: 6.00, lat: 47.20, region: 2, factories: 0, terrain: 2 }, // 551
        ProvinceDef { name: "Пуату и Ла-Рошель", owner: 3, lon: -0.60, lat: 46.20, region: 2, factories: 0, terrain: 0 }, // 552
        ProvinceDef { name: "Лимузен и Перигор", owner: 3, lon: 1.30, lat: 45.60, region: 2, factories: 0, terrain: 1 }, // 553
        ProvinceDef { name: "Гасконь и Байонна", owner: 3, lon: -0.60, lat: 43.40, region: 2, factories: 0, terrain: 2 }, // 554
        ProvinceDef { name: "Тулуза и Верхняя Гаронна", owner: 3, lon: 1.40, lat: 43.50, region: 2, factories: 0, terrain: 0 }, // 555
        ProvinceDef { name: "Руссильон и Монпелье", owner: 3, lon: 3.20, lat: 43.30, region: 2, factories: 0, terrain: 2 }, // 556
        ProvinceDef { name: "Овернь и Клермон-Ферран", owner: 3, lon: 3.10, lat: 45.50, region: 2, factories: 0, terrain: 2 }, // 557
        ProvinceDef { name: "Лион", owner: 3, lon: 5.20, lat: 45.40, region: 2, factories: 3, terrain: 1 }, // 558
        ProvinceDef { name: "Савойя и Альпы", owner: 3, lon: 6.50, lat: 45.50, region: 2, factories: 0, terrain: 2 }, // 559
        ProvinceDef { name: "Ницца и Приморские Альпы", owner: 3, lon: 7.00, lat: 44.00, region: 2, factories: 0, terrain: 2 }, // 560
        ProvinceDef { name: "Норвич и Вост. Англия", owner: 4, lon: 1.10, lat: 52.50, region: 3, factories: 4, terrain: 0 }, // 561
        ProvinceDef { name: "Бирмингем", owner: 4, lon: -2.10, lat: 52.60, region: 3, factories: 9, terrain: 0 }, // 562
        ProvinceDef { name: "Ливерпуль", owner: 4, lon: -2.80, lat: 53.70, region: 3, factories: 9, terrain: 0 }, // 563
        ProvinceDef { name: "Ньюкасл", owner: 4, lon: -1.90, lat: 55.10, region: 3, factories: 7, terrain: 1 }, // 564
        ProvinceDef { name: "Глазго", owner: 4, lon: -4.20, lat: 55.50, region: 3, factories: 8, terrain: 2 }, // 565
        ProvinceDef { name: "Хайлендс и Инвернесс", owner: 4, lon: -4.80, lat: 57.50, region: 3, factories: 1, terrain: 2 }, // 566
        ProvinceDef { name: "Абердин и Вост. Шотландия", owner: 4, lon: -2.50, lat: 57.20, region: 3, factories: 2, terrain: 2 }, // 567
        ProvinceDef { name: "Коннахт и Голуэй", owner: 4, lon: -9.00, lat: 53.70, region: 3, factories: 0, terrain: 1 }, // 568
        ProvinceDef { name: "Болонья", owner: 6, lon: 11.10, lat: 44.60, region: 2, factories: 0, terrain: 0 }, // 569
        ProvinceDef { name: "Флоренция", owner: 6, lon: 11.30, lat: 43.40, region: 2, factories: 0, terrain: 1 }, // 570
        ProvinceDef { name: "Бари", owner: 6, lon: 16.60, lat: 41.10, region: 2, factories: 0, terrain: 0 }, // 571
        ProvinceDef { name: "Реджо-ди-Калабрия", owner: 6, lon: 16.30, lat: 39.20, region: 2, factories: 0, terrain: 2 }, // 572
        ProvinceDef { name: "Кальяри и Сардиния", owner: 6, lon: 9.00, lat: 40.10, region: 2, factories: 0, terrain: 2 }, // 573
        ProvinceDef { name: "Старая Кастилия и Бургос", owner: 10, lon: -4.00, lat: 41.80, region: 2, factories: 0, terrain: 2 }, // 574
        ProvinceDef { name: "Эстремадура", owner: 10, lon: -6.10, lat: 39.20, region: 2, factories: 0, terrain: 2 }, // 575
        ProvinceDef { name: "Ла-Манча", owner: 10, lon: -3.20, lat: 39.20, region: 2, factories: 0, terrain: 0 }, // 576
        ProvinceDef { name: "Арагон и Сарагоса", owner: 10, lon: -0.90, lat: 41.30, region: 2, factories: 0, terrain: 2 }, // 577
        ProvinceDef { name: "Барселона", owner: 10, lon: 1.80, lat: 41.80, region: 2, factories: 0, terrain: 2 }, // 578
        ProvinceDef { name: "Мурсия и Аликанте", owner: 10, lon: -1.40, lat: 38.00, region: 2, factories: 0, terrain: 0 }, // 579
        ProvinceDef { name: "Гранада и Вост. Андалусия", owner: 10, lon: -3.20, lat: 37.20, region: 2, factories: 0, terrain: 2 }, // 580
        ProvinceDef { name: "Зап. Андалусия и Кадис", owner: 10, lon: -5.80, lat: 36.80, region: 2, factories: 0, terrain: 0 }, // 581
        ProvinceDef { name: "Траз-уш-Монтиш и Бейра", owner: 11, lon: -7.20, lat: 40.60, region: 2, factories: 0, terrain: 2 }, // 582
        ProvinceDef { name: "Алентежу и Алгарви", owner: 11, lon: -8.00, lat: 37.60, region: 2, factories: 0, terrain: 0 }, // 583
        ProvinceDef { name: "Копенгаген", owner: 35, lon: 11.80, lat: 55.60, region: 2, factories: 1, terrain: 0 }, // 584
        ProvinceDef { name: "Западная Исландия и Рейкьявик", owner: 35, lon: -21.00, lat: 64.60, region: 2, factories: 0, terrain: 2 }, // 585
        ProvinceDef { name: "Восточная Исландия", owner: 35, lon: -15.80, lat: 65.20, region: 2, factories: 0, terrain: 2 }, // 586
        ProvinceDef { name: "Смоланд и Кальмар", owner: 14, lon: 15.60, lat: 57.10, region: 2, factories: 0, terrain: 1 }, // 587
        ProvinceDef { name: "Вестергётланд", owner: 14, lon: 13.10, lat: 58.20, region: 2, factories: 0, terrain: 1 }, // 588
        ProvinceDef { name: "Вермланд и Даларна", owner: 14, lon: 14.00, lat: 60.80, region: 2, factories: 0, terrain: 1 }, // 589
        ProvinceDef { name: "Емтланд и Херьедален", owner: 14, lon: 14.38, lat: 63.62, region: 2, factories: 0, terrain: 2 }, // 590
        ProvinceDef { name: "Вестерботтен и Умео", owner: 14, lon: 19.20, lat: 64.60, region: 2, factories: 0, terrain: 1 }, // 591
        ProvinceDef { name: "Норрботтен и Кируна", owner: 14, lon: 20.60, lat: 67.20, region: 2, factories: 0, terrain: 2 }, // 592
        ProvinceDef { name: "Евлеборг и Вестерноррланд", owner: 14, lon: 16.80, lat: 62.60, region: 2, factories: 0, terrain: 1 }, // 593
        ProvinceDef { name: "Телемарк и Ставангер", owner: 23, lon: 6.90, lat: 59.10, region: 2, factories: 1, terrain: 2 }, // 594
        ProvinceDef { name: "Трёнделаг и Тронхейм", owner: 23, lon: 10.60, lat: 63.60, region: 2, factories: 0, terrain: 2 }, // 595
        ProvinceDef { name: "Нурланн и Будё", owner: 23, lon: 14.60, lat: 66.40, region: 2, factories: 0, terrain: 2 }, // 596
        ProvinceDef { name: "Тромс", owner: 23, lon: 18.80, lat: 69.10, region: 2, factories: 0, terrain: 2 }, // 597
        ProvinceDef { name: "Финнмарк и Киркенес", owner: 23, lon: 25.50, lat: 69.90, region: 2, factories: 0, terrain: 2 }, // 598
        ProvinceDef { name: "Эстланн и Лиллехаммер", owner: 23, lon: 10.40, lat: 61.50, region: 2, factories: 0, terrain: 2 }, // 599
        ProvinceDef { name: "Хедмарк", owner: 23, lon: 11.40, lat: 61.20, region: 2, factories: 0, terrain: 1 }, // 600
        ProvinceDef { name: "Косово и Ускюб", owner: 5, lon: 21.10, lat: 42.40, region: 2, factories: 0, terrain: 2 }, // 601
        ProvinceDef { name: "Западная Фракия и Адрианополь", owner: 5, lon: 26.20, lat: 41.40, region: 2, factories: 0, terrain: 0 }, // 602
        ProvinceDef { name: "Эпир и Янина", owner: 5, lon: 20.80, lat: 39.70, region: 2, factories: 0, terrain: 2 }, // 603
        ProvinceDef { name: "Центральная Греция", owner: 39, lon: 21.60, lat: 38.60, region: 2, factories: 0, terrain: 2 }, // 604
        ProvinceDef { name: "Восточная Сербия и Заечар", owner: 15, lon: 22.10, lat: 43.80, region: 2, factories: 0, terrain: 2 }, // 605
        ProvinceDef { name: "Восточная Румелия и Пловдив", owner: 40, lon: 24.80, lat: 42.10, region: 2, factories: 0, terrain: 0 }, // 606
        ProvinceDef { name: "Добруджа и Рущук", owner: 40, lon: 26.60, lat: 43.60, region: 2, factories: 0, terrain: 0 }, // 607
        ProvinceDef { name: "Олтения и Крайова", owner: 41, lon: 23.60, lat: 44.30, region: 2, factories: 1, terrain: 0 }, // 608
        ProvinceDef { name: "Мунтения и Плоешти", owner: 41, lon: 26.20, lat: 44.90, region: 2, factories: 0, terrain: 0 }, // 609
        ProvinceDef { name: "Северная Добруджа и Констанца", owner: 41, lon: 28.40, lat: 44.50, region: 2, factories: 0, terrain: 0 }, // 610
        ProvinceDef { name: "Южная Молдова и Галац", owner: 41, lon: 27.60, lat: 45.70, region: 2, factories: 0, terrain: 0 }, // 611
        ProvinceDef { name: "Карс и Ардаган", owner: 0, lon: 42.80, lat: 40.70, region: 6, factories: 0, terrain: 2 }, // 612
        ProvinceDef { name: "Эривань и Нахичевань", owner: 0, lon: 44.80, lat: 40.10, region: 6, factories: 0, terrain: 2 }, // 613
        ProvinceDef { name: "Елизаветполь и Карабах", owner: 0, lon: 46.60, lat: 40.30, region: 6, factories: 0, terrain: 2 }, // 614
        ProvinceDef { name: "Шемаха и Ленкорань", owner: 0, lon: 48.60, lat: 39.20, region: 6, factories: 0, terrain: 2 }, // 615
        ProvinceDef { name: "Гурьев и Мангышлак", owner: 0, lon: 52.80, lat: 45.20, region: 6, factories: 0, terrain: 3 }, // 616
        ProvinceDef { name: "Актюбинск", owner: 0, lon: 57.60, lat: 49.80, region: 6, factories: 0, terrain: 0 }, // 617
        ProvinceDef { name: "Кустанай", owner: 0, lon: 63.60, lat: 52.20, region: 6, factories: 0, terrain: 0 }, // 618
        ProvinceDef { name: "Тургай", owner: 0, lon: 63.20, lat: 48.80, region: 6, factories: 0, terrain: 0 }, // 619
        ProvinceDef { name: "Атбасар", owner: 0, lon: 68.40, lat: 51.40, region: 6, factories: 0, terrain: 0 }, // 620
        ProvinceDef { name: "Петропавловск", owner: 0, lon: 69.20, lat: 54.40, region: 6, factories: 0, terrain: 0 }, // 621
        ProvinceDef { name: "Павлодар", owner: 0, lon: 77.20, lat: 52.40, region: 6, factories: 0, terrain: 0 }, // 622
        ProvinceDef { name: "Каркаралинск и Балхаш", owner: 0, lon: 74.60, lat: 48.20, region: 6, factories: 0, terrain: 3 }, // 623
        ProvinceDef { name: "Зайсан и Усть-Каменогорск", owner: 0, lon: 83.20, lat: 48.80, region: 6, factories: 0, terrain: 2 }, // 624
        ProvinceDef { name: "Верный и Копал", owner: 0, lon: 78.80, lat: 44.80, region: 6, factories: 0, terrain: 2 }, // 625
        ProvinceDef { name: "Пишпек и Иссык-Куль", owner: 0, lon: 74.80, lat: 42.40, region: 6, factories: 0, terrain: 2 }, // 626
        ProvinceDef { name: "Перовск", owner: 0, lon: 65.80, lat: 44.80, region: 6, factories: 0, terrain: 3 }, // 627
        ProvinceDef { name: "Чимкент и Аулие-Ата", owner: 0, lon: 70.20, lat: 42.80, region: 6, factories: 0, terrain: 0 }, // 628
        ProvinceDef { name: "Казалинск", owner: 0, lon: 62.20, lat: 46.40, region: 6, factories: 0, terrain: 3 }, // 629
        ProvinceDef { name: "Каракумы и Асхабад", owner: 0, lon: 58.60, lat: 38.20, region: 6, factories: 0, terrain: 3 }, // 630
        ProvinceDef { name: "Мерв и Кушка", owner: 0, lon: 62.40, lat: 37.20, region: 6, factories: 0, terrain: 3 }, // 631
        ProvinceDef { name: "Красноводск", owner: 0, lon: 54.60, lat: 40.40, region: 6, factories: 0, terrain: 3 }, // 632
        ProvinceDef { name: "Хива и Амударья", owner: 57, lon: 60.20, lat: 41.60, region: 6, factories: 1, terrain: 3 }, // 633
        ProvinceDef { name: "Памир и Хорог", owner: 0, lon: 73.20, lat: 38.20, region: 6, factories: 0, terrain: 2 }, // 634
        ProvinceDef { name: "Фергана и Андижан", owner: 0, lon: 72.40, lat: 40.60, region: 6, factories: 0, terrain: 2 }, // 635
        ProvinceDef { name: "Чарджоу и Керки", owner: 56, lon: 64.20, lat: 39.20, region: 6, factories: 0, terrain: 3 }, // 636
        ProvinceDef { name: "Екатеринбург", owner: 0, lon: 60.80, lat: 56.80, region: 6, factories: 0, terrain: 2 }, // 637
        ProvinceDef { name: "Челябинск и Троицк", owner: 0, lon: 61.50, lat: 54.60, region: 6, factories: 0, terrain: 0 }, // 638
        ProvinceDef { name: "Верхотурье и Надеждинск", owner: 0, lon: 61.40, lat: 59.80, region: 6, factories: 0, terrain: 2 }, // 639
        ProvinceDef { name: "Ямал и Обская губа", owner: 0, lon: 70.00, lat: 70.00, region: 6, factories: 0, terrain: 1 }, // 640
        ProvinceDef { name: "Гыданский полуостров", owner: 0, lon: 78.00, lat: 70.20, region: 6, factories: 0, terrain: 1 }, // 641
        ProvinceDef { name: "Берёзов и Нижняя Обь", owner: 0, lon: 64.80, lat: 64.00, region: 6, factories: 0, terrain: 1 }, // 642
        ProvinceDef { name: "Тазовская губа", owner: 0, lon: 78.50, lat: 65.80, region: 6, factories: 0, terrain: 1 }, // 643
        ProvinceDef { name: "Конда и Демьянка", owner: 0, lon: 67.50, lat: 59.80, region: 6, factories: 0, terrain: 1 }, // 644
        ProvinceDef { name: "Вах и Среднее Приобье", owner: 0, lon: 76.50, lat: 61.50, region: 6, factories: 0, terrain: 1 }, // 645
        ProvinceDef { name: "Тара и Иртыш", owner: 0, lon: 74.20, lat: 57.20, region: 6, factories: 0, terrain: 1 }, // 646
        ProvinceDef { name: "Нарым и Колпашево", owner: 0, lon: 82.80, lat: 58.60, region: 6, factories: 0, terrain: 1 }, // 647
        ProvinceDef { name: "Бийск и Горный Алтай", owner: 0, lon: 86.20, lat: 51.60, region: 6, factories: 0, terrain: 2 }, // 648
        ProvinceDef { name: "Кузнецк и Мариинск", owner: 0, lon: 87.20, lat: 54.60, region: 6, factories: 0, terrain: 1 }, // 649
        ProvinceDef { name: "Каинск и Барабинск", owner: 0, lon: 78.80, lat: 55.20, region: 6, factories: 0, terrain: 0 }, // 650
        ProvinceDef { name: "Тобольск", owner: 0, lon: 68.40, lat: 58.20, region: 6, factories: 0, terrain: 1 }, // 651
        ProvinceDef { name: "Курган и Ишим", owner: 0, lon: 67.40, lat: 55.40, region: 6, factories: 0, terrain: 0 }, // 652
        ProvinceDef { name: "Таймыр и Хатанга", owner: 0, lon: 99.00, lat: 72.20, region: 6, factories: 0, terrain: 1 }, // 653
        ProvinceDef { name: "Дудинка и Таймыр", owner: 0, lon: 87.50, lat: 69.20, region: 6, factories: 0, terrain: 2 }, // 654
        ProvinceDef { name: "Туруханск", owner: 0, lon: 87.80, lat: 65.20, region: 6, factories: 0, terrain: 1 }, // 655
        ProvinceDef { name: "Нижняя Тунгуска", owner: 0, lon: 98.50, lat: 64.80, region: 6, factories: 0, terrain: 1 }, // 656
        ProvinceDef { name: "Подкаменная Тунгуска", owner: 0, lon: 97.50, lat: 61.20, region: 6, factories: 0, terrain: 1 }, // 657
        ProvinceDef { name: "Анабар и Оленёк", owner: 0, lon: 113.00, lat: 71.20, region: 6, factories: 0, terrain: 1 }, // 658
        ProvinceDef { name: "Ачинск и Минусинск", owner: 0, lon: 91.50, lat: 54.00, region: 6, factories: 0, terrain: 2 }, // 659
        ProvinceDef { name: "Канск и Нижнеудинск", owner: 0, lon: 97.60, lat: 55.60, region: 6, factories: 0, terrain: 1 }, // 660
        ProvinceDef { name: "Братск и Ангара", owner: 0, lon: 102.20, lat: 57.20, region: 6, factories: 0, terrain: 1 }, // 661
        ProvinceDef { name: "Киренск и Бодайбо", owner: 0, lon: 111.00, lat: 58.40, region: 6, factories: 0, terrain: 2 }, // 662
        ProvinceDef { name: "Тува (Урянхайский край)", owner: 0, lon: 94.50, lat: 51.50, region: 6, factories: 0, terrain: 2 }, // 663
        ProvinceDef { name: "Баргузин и Северный Байкал", owner: 0, lon: 110.20, lat: 54.50, region: 6, factories: 0, terrain: 2 }, // 664
        ProvinceDef { name: "Верхнеудинск и Бурятия", owner: 0, lon: 108.50, lat: 51.60, region: 6, factories: 0, terrain: 2 }, // 665
        ProvinceDef { name: "Сретенск и Нерчинск", owner: 0, lon: 118.40, lat: 52.60, region: 6, factories: 0, terrain: 2 }, // 666
        ProvinceDef { name: "Кяхта и Борзя", owner: 0, lon: 115.60, lat: 50.40, region: 6, factories: 0, terrain: 2 }, // 667
        ProvinceDef { name: "Вилюйск и Верхний Вилюй", owner: 0, lon: 113.50, lat: 63.00, region: 6, factories: 0, terrain: 1 }, // 668
        ProvinceDef { name: "Ленск и Олёкминск", owner: 0, lon: 117.50, lat: 60.40, region: 6, factories: 0, terrain: 1 }, // 669
        ProvinceDef { name: "Якутск", owner: 0, lon: 129.60, lat: 62.20, region: 6, factories: 0, terrain: 1 }, // 670
        ProvinceDef { name: "Алдан и Становой хребет", owner: 0, lon: 126.50, lat: 57.80, region: 6, factories: 0, terrain: 2 }, // 671
        ProvinceDef { name: "Булун и Дельта Лены", owner: 0, lon: 126.50, lat: 71.40, region: 6, factories: 0, terrain: 1 }, // 672
        ProvinceDef { name: "Верхоянск и Яна", owner: 0, lon: 134.50, lat: 67.80, region: 6, factories: 0, terrain: 2 }, // 673
        ProvinceDef { name: "Индигирка и Оймякон", owner: 0, lon: 144.50, lat: 65.50, region: 6, factories: 0, terrain: 2 }, // 674
        ProvinceDef { name: "Усть-Индигирка", owner: 0, lon: 147.00, lat: 70.50, region: 6, factories: 0, terrain: 1 }, // 675
        ProvinceDef { name: "Среднеколымск", owner: 0, lon: 155.00, lat: 67.20, region: 6, factories: 0, terrain: 1 }, // 676
        ProvinceDef { name: "Охотск", owner: 0, lon: 142.80, lat: 59.80, region: 6, factories: 0, terrain: 2 }, // 677
        ProvinceDef { name: "Гижига и Охотский берег", owner: 0, lon: 153.50, lat: 61.20, region: 6, factories: 0, terrain: 2 }, // 678
        ProvinceDef { name: "Усть-Мая и Джугджур", owner: 0, lon: 135.80, lat: 58.60, region: 6, factories: 0, terrain: 2 }, // 679
        ProvinceDef { name: "Благовещенск и Зея", owner: 0, lon: 127.60, lat: 52.60, region: 6, factories: 0, terrain: 1 }, // 680
        ProvinceDef { name: "Хабаровск и Нижний Амур", owner: 0, lon: 136.50, lat: 50.20, region: 6, factories: 0, terrain: 1 }, // 681
        ProvinceDef { name: "Николаевск-на-Амуре", owner: 0, lon: 140.00, lat: 53.20, region: 6, factories: 0, terrain: 1 }, // 682
        ProvinceDef { name: "Северный Сахалин", owner: 0, lon: 142.80, lat: 52.20, region: 6, factories: 0, terrain: 1 }, // 683
        ProvinceDef { name: "Никольск-Уссурийский", owner: 0, lon: 132.40, lat: 44.20, region: 6, factories: 0, terrain: 1 }, // 684
        ProvinceDef { name: "Сихотэ-Алинь и Ольга", owner: 0, lon: 136.80, lat: 46.20, region: 6, factories: 0, terrain: 2 }, // 685
        ProvinceDef { name: "Чукотский Нос", owner: 0, lon: 171.00, lat: 68.00, region: 6, factories: 0, terrain: 2 }, // 686
        ProvinceDef { name: "Анадырь", owner: 0, lon: 169.50, lat: 64.80, region: 6, factories: 0, terrain: 2 }, // 687
        ProvinceDef { name: "Корякия и Пенжина", owner: 0, lon: 165.00, lat: 61.80, region: 6, factories: 0, terrain: 2 }, // 688
        ProvinceDef { name: "Петропавловский Порт", owner: 0, lon: 158.80, lat: 54.00, region: 6, factories: 0, terrain: 2 }, // 689
        ProvinceDef { name: "Усть-Камчатск", owner: 0, lon: 160.80, lat: 57.50, region: 6, factories: 0, terrain: 2 }, // 690
        ProvinceDef { name: "Тында и Албазин", owner: 0, lon: 124.20, lat: 54.60, region: 6, factories: 0, terrain: 2 }, // 691
        ProvinceDef { name: "Жиганск и Северный Вилюй", owner: 0, lon: 122.00, lat: 67.20, region: 6, factories: 0, terrain: 1 }, // 692
        ProvinceDef { name: "Нюрба и Сунтар", owner: 0, lon: 118.60, lat: 63.60, region: 6, factories: 0, terrain: 1 }, // 693
        ProvinceDef { name: "Эвенкия и Тура", owner: 0, lon: 102.50, lat: 64.20, region: 6, factories: 0, terrain: 1 }, // 694
        ProvinceDef { name: "Тунгусо-Чунский край", owner: 0, lon: 103.50, lat: 60.80, region: 6, factories: 0, terrain: 1 }, // 695
        ProvinceDef { name: "Кульджа и Джунгария", owner: 9, lon: 83.20, lat: 45.20, region: 6, factories: 0, terrain: 2 }, // 696
        ProvinceDef { name: "Урумчи и Турфан", owner: 9, lon: 89.20, lat: 43.40, region: 6, factories: 0, terrain: 3 }, // 697
        ProvinceDef { name: "Хами и Такла-Макан", owner: 9, lon: 93.40, lat: 41.20, region: 6, factories: 0, terrain: 3 }, // 698
        ProvinceDef { name: "Хотан и Яркенд", owner: 9, lon: 79.80, lat: 37.80, region: 6, factories: 0, terrain: 3 }, // 699
        ProvinceDef { name: "Кашгар", owner: 9, lon: 76.40, lat: 39.60, region: 6, factories: 0, terrain: 2 }, // 700
        ProvinceDef { name: "Черчен и Лобнор", owner: 9, lon: 87.20, lat: 38.60, region: 6, factories: 0, terrain: 3 }, // 701
        ProvinceDef { name: "Аксай и Цайдам", owner: 9, lon: 94.80, lat: 37.60, region: 6, factories: 0, terrain: 3 }, // 702
        ProvinceDef { name: "Голмуд и Куньлунь", owner: 9, lon: 94.20, lat: 35.20, region: 6, factories: 0, terrain: 2 }, // 703
        ProvinceDef { name: "Синин и Кукунор", owner: 9, lon: 101.60, lat: 36.20, region: 6, factories: 0, terrain: 2 }, // 704
        ProvinceDef { name: "Ланьчжоу и Восточный Ганьсу", owner: 9, lon: 104.20, lat: 35.40, region: 6, factories: 0, terrain: 2 }, // 705
        ProvinceDef { name: "Дуньхуан и Хэси", owner: 9, lon: 97.60, lat: 40.20, region: 6, factories: 0, terrain: 3 }, // 706
        ProvinceDef { name: "Нгари и Кайлас", owner: 9, lon: 81.40, lat: 32.00, region: 6, factories: 0, terrain: 2 }, // 707
        ProvinceDef { name: "Шигадзе и Цанг", owner: 9, lon: 88.20, lat: 29.80, region: 6, factories: 0, terrain: 2 }, // 708
        ProvinceDef { name: "Чамдо и Кам", owner: 9, lon: 97.20, lat: 31.20, region: 6, factories: 0, terrain: 2 }, // 709
        ProvinceDef { name: "Нагчу и Северный Тибет", owner: 9, lon: 91.60, lat: 33.40, region: 6, factories: 0, terrain: 2 }, // 710
        ProvinceDef { name: "Улясутай", owner: 9, lon: 96.40, lat: 47.40, region: 6, factories: 0, terrain: 3 }, // 711
        ProvinceDef { name: "Кобдо и Монгольский Алтай", owner: 9, lon: 91.80, lat: 48.00, region: 6, factories: 0, terrain: 2 }, // 712
        ProvinceDef { name: "Гоби и Даланзадгад", owner: 9, lon: 104.20, lat: 43.20, region: 6, factories: 0, terrain: 3 }, // 713
        ProvinceDef { name: "Сан-Бэйс и Вост. Монголия", owner: 9, lon: 113.80, lat: 47.60, region: 6, factories: 0, terrain: 3 }, // 714
        ProvinceDef { name: "Хулэн-Буир", owner: 9, lon: 118.40, lat: 49.00, region: 6, factories: 0, terrain: 0 }, // 715
        ProvinceDef { name: "Ордос и Нинся", owner: 9, lon: 107.60, lat: 38.80, region: 6, factories: 0, terrain: 3 }, // 716
        ProvinceDef { name: "Хух-Хото и Суйюань", owner: 9, lon: 111.20, lat: 41.00, region: 6, factories: 0, terrain: 3 }, // 717
        ProvinceDef { name: "Жэхэ и Чахар", owner: 9, lon: 117.60, lat: 42.60, region: 6, factories: 0, terrain: 2 }, // 718
        ProvinceDef { name: "Хайлар и Большой Хинган", owner: 9, lon: 122.20, lat: 48.80, region: 6, factories: 0, terrain: 1 }, // 719
        ProvinceDef { name: "Хэйхэ и Сунгари", owner: 9, lon: 127.80, lat: 49.40, region: 6, factories: 0, terrain: 1 }, // 720
        ProvinceDef { name: "Цзямусы и Уссури", owner: 9, lon: 131.60, lat: 47.20, region: 6, factories: 0, terrain: 1 }, // 721
        ProvinceDef { name: "Муданьцзян", owner: 9, lon: 129.60, lat: 44.20, region: 6, factories: 0, terrain: 1 }, // 722
        ProvinceDef { name: "Цзилинь и Чанчунь", owner: 9, lon: 125.60, lat: 43.60, region: 6, factories: 0, terrain: 0 }, // 723
        ProvinceDef { name: "Аньдун и Ляодун", owner: 9, lon: 124.20, lat: 40.80, region: 6, factories: 0, terrain: 1 }, // 724
        ProvinceDef { name: "Цзиньчжоу", owner: 9, lon: 121.00, lat: 41.20, region: 6, factories: 0, terrain: 0 }, // 725
        ProvinceDef { name: "Тяньцзинь и Баодин", owner: 9, lon: 116.80, lat: 38.60, region: 6, factories: 0, terrain: 0 }, // 726
        ProvinceDef { name: "Циндао и Вэйхай", owner: 9, lon: 120.60, lat: 36.60, region: 6, factories: 0, terrain: 0 }, // 727
        ProvinceDef { name: "Тайюань и Шаньси", owner: 9, lon: 112.40, lat: 37.60, region: 6, factories: 0, terrain: 2 }, // 728
        ProvinceDef { name: "Сиань и Гуаньчжун", owner: 9, lon: 108.80, lat: 34.40, region: 6, factories: 0, terrain: 2 }, // 729
        ProvinceDef { name: "Кайфэн и Чжэнчжоу", owner: 9, lon: 113.80, lat: 34.20, region: 6, factories: 0, terrain: 0 }, // 730
        ProvinceDef { name: "Аньхой и Хэфэй", owner: 9, lon: 117.20, lat: 32.20, region: 6, factories: 0, terrain: 0 }, // 731
        ProvinceDef { name: "Нанкин", owner: 9, lon: 119.00, lat: 32.00, region: 6, factories: 0, terrain: 0 }, // 732
        ProvinceDef { name: "Ханьчжун и Дабашань", owner: 9, lon: 107.00, lat: 32.60, region: 6, factories: 0, terrain: 2 }, // 733
        ProvinceDef { name: "Ичан и Западный Хубэй", owner: 9, lon: 110.80, lat: 30.80, region: 6, factories: 0, terrain: 2 }, // 734
        ProvinceDef { name: "Ханчжоу и Чжэцзян", owner: 9, lon: 120.20, lat: 29.60, region: 6, factories: 0, terrain: 2 }, // 735
        ProvinceDef { name: "Наньчан и Цзянси", owner: 9, lon: 115.80, lat: 28.00, region: 6, factories: 0, terrain: 2 }, // 736
        ProvinceDef { name: "Чанша и Хунань", owner: 9, lon: 112.20, lat: 27.60, region: 6, factories: 0, terrain: 2 }, // 737
        ProvinceDef { name: "Гуйян и Гуйчжоу", owner: 9, lon: 106.80, lat: 26.80, region: 6, factories: 0, terrain: 2 }, // 738
        ProvinceDef { name: "Чунцин", owner: 9, lon: 106.60, lat: 29.80, region: 6, factories: 0, terrain: 2 }, // 739
        ProvinceDef { name: "Западная Сычуань и Гардзе", owner: 9, lon: 101.20, lat: 30.60, region: 6, factories: 0, terrain: 2 }, // 740
        ProvinceDef { name: "Дали и Западная Юньнань", owner: 9, lon: 99.80, lat: 25.40, region: 6, factories: 0, terrain: 2 }, // 741
        ProvinceDef { name: "Фучжоу и Фуцзянь", owner: 9, lon: 118.20, lat: 25.80, region: 6, factories: 0, terrain: 2 }, // 742
        ProvinceDef { name: "Кантон", owner: 9, lon: 113.20, lat: 23.00, region: 6, factories: 0, terrain: 0 }, // 743
        ProvinceDef { name: "Хайнань", owner: 9, lon: 109.80, lat: 19.20, region: 6, factories: 0, terrain: 4 }, // 744
        ProvinceDef { name: "Лючжоу и Гуйлинь", owner: 9, lon: 110.20, lat: 24.40, region: 6, factories: 0, terrain: 2 }, // 745
        ProvinceDef { name: "Мекран и Гвадар", owner: 49, lon: 63.60, lat: 26.20, region: 6, factories: 0, terrain: 3 }, // 746
        ProvinceDef { name: "Калат и Северный Белуджистан", owner: 49, lon: 66.80, lat: 29.40, region: 6, factories: 0, terrain: 3 }, // 747
        ProvinceDef { name: "Хайдарабад (Синд)", owner: 49, lon: 69.20, lat: 25.00, region: 6, factories: 0, terrain: 3 }, // 748
        ProvinceDef { name: "Мултан и Южный Пенджаб", owner: 49, lon: 71.80, lat: 30.00, region: 6, factories: 0, terrain: 0 }, // 749
        ProvinceDef { name: "Пешавар и Сев.-Зап. граница", owner: 49, lon: 71.60, lat: 33.80, region: 6, factories: 0, terrain: 2 }, // 750
        ProvinceDef { name: "Ладакх", owner: 49, lon: 78.00, lat: 34.40, region: 6, factories: 0, terrain: 2 }, // 751
        ProvinceDef { name: "Джодхпур и Марвар", owner: 49, lon: 72.20, lat: 26.60, region: 6, factories: 0, terrain: 3 }, // 752
        ProvinceDef { name: "Джайпур и Удайпур", owner: 49, lon: 75.40, lat: 25.40, region: 6, factories: 0, terrain: 3 }, // 753
        ProvinceDef { name: "Ахмадабад и Катхиявар", owner: 49, lon: 71.60, lat: 22.60, region: 6, factories: 0, terrain: 0 }, // 754
        ProvinceDef { name: "Лакхнау и Ауд", owner: 49, lon: 81.20, lat: 26.80, region: 6, factories: 0, terrain: 0 }, // 755
        ProvinceDef { name: "Аллахабад и Бенарес", owner: 49, lon: 82.80, lat: 25.20, region: 6, factories: 0, terrain: 0 }, // 756
        ProvinceDef { name: "Индаур и Мальва", owner: 49, lon: 75.80, lat: 23.00, region: 6, factories: 0, terrain: 1 }, // 757
        ProvinceDef { name: "Нагпур и Берар", owner: 49, lon: 79.40, lat: 21.20, region: 6, factories: 0, terrain: 1 }, // 758
        ProvinceDef { name: "Патна и Бихар", owner: 49, lon: 85.40, lat: 25.40, region: 6, factories: 0, terrain: 0 }, // 759
        ProvinceDef { name: "Каттак и Орисса", owner: 49, lon: 85.20, lat: 20.60, region: 6, factories: 0, terrain: 1 }, // 760
        ProvinceDef { name: "Дакка и Восточная Бенгалия", owner: 49, lon: 90.80, lat: 23.60, region: 6, factories: 0, terrain: 4 }, // 761
        ProvinceDef { name: "Пуна и Конкан", owner: 49, lon: 74.20, lat: 18.20, region: 6, factories: 0, terrain: 2 }, // 762
        ProvinceDef { name: "Майсур и Бангалор", owner: 49, lon: 76.60, lat: 13.00, region: 6, factories: 0, terrain: 2 }, // 763
        ProvinceDef { name: "Северные Сиркары и Визагапатам", owner: 49, lon: 82.20, lat: 17.60, region: 6, factories: 0, terrain: 0 }, // 764
        ProvinceDef { name: "Мадурай и Тамилнад", owner: 49, lon: 78.20, lat: 9.80, region: 6, factories: 0, terrain: 0 }, // 765
        ProvinceDef { name: "Мандалай и Верхняя Бирма", owner: 49, lon: 95.80, lat: 22.40, region: 6, factories: 0, terrain: 4 }, // 766
        ProvinceDef { name: "Аракан и Чин", owner: 49, lon: 93.40, lat: 20.40, region: 6, factories: 0, terrain: 4 }, // 767
        ProvinceDef { name: "Шанские княжества", owner: 49, lon: 98.20, lat: 21.40, region: 6, factories: 0, terrain: 2 }, // 768
        ProvinceDef { name: "Тенассерим и Пегу", owner: 49, lon: 97.62, lat: 16.12, region: 6, factories: 0, terrain: 4 }, // 769
        ProvinceDef { name: "Пенанг и Северная Малайя", owner: 4, lon: 101.20, lat: 5.20, region: 6, factories: 1, terrain: 4 }, // 770
        ProvinceDef { name: "Сингапур", owner: 4, lon: 103.60, lat: 1.80, region: 6, factories: 0, terrain: 4 }, // 771
        ProvinceDef { name: "Бурса и Худавендигяр", owner: 5, lon: 29.00, lat: 40.20, region: 6, factories: 0, terrain: 2 }, // 772
        ProvinceDef { name: "Анталья и Ликия", owner: 5, lon: 30.80, lat: 37.20, region: 6, factories: 0, terrain: 2 }, // 773
        ProvinceDef { name: "Конья и Караман", owner: 5, lon: 32.80, lat: 37.80, region: 6, factories: 0, terrain: 2 }, // 774
        ProvinceDef { name: "Кастамону и Синоп", owner: 5, lon: 34.40, lat: 41.40, region: 6, factories: 0, terrain: 2 }, // 775
        ProvinceDef { name: "Сивас", owner: 5, lon: 37.00, lat: 39.60, region: 6, factories: 0, terrain: 2 }, // 776
        ProvinceDef { name: "Диярбакыр и Харпут", owner: 5, lon: 40.20, lat: 38.00, region: 6, factories: 0, terrain: 2 }, // 777
        ProvinceDef { name: "Ван и Хаккяри", owner: 5, lon: 43.20, lat: 38.00, region: 6, factories: 0, terrain: 2 }, // 778
        ProvinceDef { name: "Алеппо и Антиохия", owner: 5, lon: 37.20, lat: 36.20, region: 6, factories: 0, terrain: 2 }, // 779
        ProvinceDef { name: "Дейр-эз-Зор", owner: 5, lon: 40.20, lat: 35.20, region: 6, factories: 0, terrain: 3 }, // 780
        ProvinceDef { name: "Бейрут и Ливан", owner: 5, lon: 35.80, lat: 33.80, region: 6, factories: 0, terrain: 2 }, // 781
        ProvinceDef { name: "Трансиордания и Акаба", owner: 5, lon: 36.60, lat: 30.80, region: 6, factories: 0, terrain: 3 }, // 782
        ProvinceDef { name: "Медина и Янбу", owner: 5, lon: 39.60, lat: 24.80, region: 6, factories: 0, terrain: 3 }, // 783
        ProvinceDef { name: "Табук и Северный Хиджаз", owner: 5, lon: 37.40, lat: 28.00, region: 6, factories: 0, terrain: 3 }, // 784
        ProvinceDef { name: "Джидда и Асир", owner: 5, lon: 41.20, lat: 19.60, region: 6, factories: 0, terrain: 2 }, // 785
        ProvinceDef { name: "Эр-Рияд и Центральный Неджд", owner: 5, lon: 46.60, lat: 24.40, region: 6, factories: 0, terrain: 3 }, // 786
        ProvinceDef { name: "Джауф и Нефуд", owner: 5, lon: 40.60, lat: 29.80, region: 6, factories: 0, terrain: 3 }, // 787
        ProvinceDef { name: "Руб-эль-Хали", owner: 5, lon: 49.80, lat: 20.60, region: 6, factories: 0, terrain: 3 }, // 788
        ProvinceDef { name: "Сана и Южный Йемен", owner: 5, lon: 44.60, lat: 15.20, region: 6, factories: 0, terrain: 2 }, // 789
        ProvinceDef { name: "Урмия и Курдистан (Перс.)", owner: 16, lon: 46.40, lat: 35.60, region: 6, factories: 0, terrain: 2 }, // 790
        ProvinceDef { name: "Луристан и Керманшах", owner: 16, lon: 47.80, lat: 33.60, region: 6, factories: 0, terrain: 2 }, // 791
        ProvinceDef { name: "Мазендеран и Астрабад", owner: 16, lon: 54.00, lat: 36.80, region: 6, factories: 0, terrain: 2 }, // 792
        ProvinceDef { name: "Исфахан", owner: 16, lon: 51.80, lat: 32.20, region: 6, factories: 0, terrain: 2 }, // 793
        ProvinceDef { name: "Йезд и Дешт-э-Лут", owner: 16, lon: 56.20, lat: 31.80, region: 6, factories: 0, terrain: 3 }, // 794
        ProvinceDef { name: "Шираз и Бушер", owner: 16, lon: 52.80, lat: 29.00, region: 6, factories: 0, terrain: 2 }, // 795
        ProvinceDef { name: "Бендер-Аббас и Ормуз", owner: 16, lon: 57.00, lat: 27.20, region: 6, factories: 0, terrain: 3 }, // 796
        ProvinceDef { name: "Систан и Белуджистан (Перс.)", owner: 16, lon: 60.40, lat: 29.40, region: 6, factories: 0, terrain: 3 }, // 797
        ProvinceDef { name: "Хорасан Северный", owner: 16, lon: 58.60, lat: 36.60, region: 6, factories: 0, terrain: 2 }, // 798
        ProvinceDef { name: "Керман", owner: 16, lon: 57.40, lat: 29.80, region: 6, factories: 0, terrain: 3 }, // 799
        ProvinceDef { name: "Меймене и Мазари-Шариф", owner: 32, lon: 66.20, lat: 36.40, region: 6, factories: 0, terrain: 2 }, // 800
        ProvinceDef { name: "Бадахшан и Вахан", owner: 32, lon: 70.60, lat: 36.80, region: 6, factories: 0, terrain: 2 }, // 801
        ProvinceDef { name: "Фарах и Гильменд", owner: 32, lon: 62.60, lat: 32.20, region: 6, factories: 0, terrain: 3 }, // 802
        ProvinceDef { name: "Газни и Пактия", owner: 32, lon: 68.40, lat: 33.40, region: 6, factories: 0, terrain: 2 }, // 803
        ProvinceDef { name: "Бамиан и Хазараджат", owner: 32, lon: 66.40, lat: 34.40, region: 6, factories: 0, terrain: 2 }, // 804
        ProvinceDef { name: "Маскат и Хаджар", owner: 36, lon: 57.80, lat: 23.20, region: 6, factories: 0, terrain: 2 }, // 805
        ProvinceDef { name: "Дофар", owner: 36, lon: 54.20, lat: 17.60, region: 6, factories: 0, terrain: 3 }, // 806
        ProvinceDef { name: "Договорный Оман", owner: 36, lon: 55.20, lat: 24.40, region: 6, factories: 0, terrain: 3 }, // 807
        ProvinceDef { name: "Тхимпху и Бутан", owner: 63, lon: 90.40, lat: 27.40, region: 6, factories: 1, terrain: 2 }, // 808
        ProvinceDef { name: "Чиангмай и Северный Сиам", owner: 22, lon: 99.60, lat: 18.60, region: 6, factories: 0, terrain: 4 }, // 809
        ProvinceDef { name: "Исан и Корат", owner: 22, lon: 103.20, lat: 15.60, region: 6, factories: 0, terrain: 4 }, // 810
        ProvinceDef { name: "Южный Сиам и Малайский перешеек", owner: 22, lon: 99.38, lat: 10.62, region: 6, factories: 0, terrain: 4 }, // 811
        ProvinceDef { name: "Восточный Сиам", owner: 22, lon: 101.80, lat: 13.40, region: 6, factories: 0, terrain: 4 }, // 812
        ProvinceDef { name: "Ханой", owner: 58, lon: 105.80, lat: 21.00, region: 6, factories: 0, terrain: 4 }, // 813
        ProvinceDef { name: "Северный Лаос и Луангпхабанг", owner: 58, lon: 102.60, lat: 20.00, region: 6, factories: 0, terrain: 2 }, // 814
        ProvinceDef { name: "Южный Лаос и Вьентьян", owner: 58, lon: 104.62, lat: 17.62, region: 6, factories: 0, terrain: 4 }, // 815
        ProvinceDef { name: "Хюэ и Центральный Аннам", owner: 58, lon: 107.60, lat: 16.00, region: 6, factories: 0, terrain: 4 }, // 816
        ProvinceDef { name: "Камбоджа и Пномпень", owner: 58, lon: 104.80, lat: 12.60, region: 6, factories: 0, terrain: 4 }, // 817
        ProvinceDef { name: "Кохинхина и Сайгон", owner: 58, lon: 106.20, lat: 10.40, region: 6, factories: 0, terrain: 4 }, // 818
        ProvinceDef { name: "Восточный Хоккайдо и Кусиро", owner: 8, lon: 144.20, lat: 43.20, region: 7, factories: 0, terrain: 2 }, // 819
        ProvinceDef { name: "Северный Тохоку и Аомори", owner: 8, lon: 141.00, lat: 40.60, region: 7, factories: 0, terrain: 2 }, // 820
        ProvinceDef { name: "Южный Тохоку и Сендай", owner: 8, lon: 140.40, lat: 38.20, region: 7, factories: 0, terrain: 2 }, // 821
        ProvinceDef { name: "Ниигата и Хокурику", owner: 8, lon: 138.40, lat: 37.20, region: 7, factories: 0, terrain: 2 }, // 822
        ProvinceDef { name: "Тюгоку и Хиросима", owner: 8, lon: 132.80, lat: 34.80, region: 7, factories: 0, terrain: 2 }, // 823
        ProvinceDef { name: "Сикоку", owner: 8, lon: 133.60, lat: 33.60, region: 7, factories: 0, terrain: 2 }, // 824
        ProvinceDef { name: "Нагасаки и Южный Кюсю", owner: 8, lon: 130.80, lat: 31.80, region: 7, factories: 0, terrain: 2 }, // 825
        ProvinceDef { name: "Хамгён и Чхонджин", owner: 60, lon: 129.00, lat: 41.20, region: 6, factories: 0, terrain: 2 }, // 826
        ProvinceDef { name: "Пхеньян и Пхёнан", owner: 60, lon: 126.20, lat: 39.20, region: 6, factories: 0, terrain: 2 }, // 827
        ProvinceDef { name: "Канвондо", owner: 60, lon: 128.40, lat: 37.60, region: 6, factories: 0, terrain: 2 }, // 828
        ProvinceDef { name: "Кванджу и Чолла", owner: 60, lon: 127.00, lat: 35.20, region: 6, factories: 0, terrain: 0 }, // 829
        ProvinceDef { name: "Медан и Северная Суматра", owner: 59, lon: 99.60, lat: 2.20, region: 8, factories: 0, terrain: 4 }, // 830
        ProvinceDef { name: "Паданг и Центральная Суматра", owner: 59, lon: 101.20, lat: -0.80, region: 8, factories: 0, terrain: 4 }, // 831
        ProvinceDef { name: "Палембанг и Лампунг", owner: 59, lon: 104.20, lat: -3.80, region: 8, factories: 0, terrain: 4 }, // 832
        ProvinceDef { name: "Центральная Ява и Семаранг", owner: 59, lon: 110.20, lat: -7.20, region: 8, factories: 0, terrain: 4 }, // 833
        ProvinceDef { name: "Бали и Малые Зондские о-ва", owner: 59, lon: 115.62, lat: -8.37, region: 8, factories: 0, terrain: 4 }, // 834
        ProvinceDef { name: "Тимор и Флорес", owner: 59, lon: 124.12, lat: -9.38, region: 8, factories: 0, terrain: 4 }, // 835
        ProvinceDef { name: "Понтианак", owner: 59, lon: 110.00, lat: 0.00, region: 8, factories: 0, terrain: 4 }, // 836
        ProvinceDef { name: "Банджермасин", owner: 59, lon: 115.20, lat: -2.80, region: 8, factories: 0, terrain: 4 }, // 837
        ProvinceDef { name: "Кутай и Восточный Калимантан", owner: 59, lon: 116.80, lat: 0.60, region: 8, factories: 0, terrain: 4 }, // 838
        ProvinceDef { name: "Северный Сулавеси и Манадо", owner: 59, lon: 123.00, lat: 0.60, region: 8, factories: 0, terrain: 4 }, // 839
        ProvinceDef { name: "Южный Сулавеси и Макассар", owner: 59, lon: 120.20, lat: -4.40, region: 8, factories: 0, terrain: 4 }, // 840
        ProvinceDef { name: "Молуккские острова и Серам", owner: 59, lon: 128.80, lat: -3.20, region: 8, factories: 0, terrain: 4 }, // 841
        ProvinceDef { name: "Восточная Новая Гвинея (Нид.)", owner: 59, lon: 139.20, lat: -5.80, region: 8, factories: 0, terrain: 4 }, // 842
        ProvinceDef { name: "Чендравасих и Биак", owner: 59, lon: 133.38, lat: -2.12, region: 8, factories: 0, terrain: 4 }, // 843
        ProvinceDef { name: "Саравак и Кучинг", owner: 4, lon: 112.40, lat: 1.80, region: 8, factories: 0, terrain: 4 }, // 844
        ProvinceDef { name: "Северное Борнео (Сабах)", owner: 4, lon: 117.20, lat: 5.60, region: 8, factories: 0, terrain: 4 }, // 845
        ProvinceDef { name: "Северный Лусон", owner: 61, lon: 121.20, lat: 17.60, region: 8, factories: 0, terrain: 4 }, // 846
        ProvinceDef { name: "Южный Лусон и Бикол", owner: 61, lon: 123.20, lat: 13.60, region: 8, factories: 0, terrain: 4 }, // 847
        ProvinceDef { name: "Висайские острова и Себу", owner: 61, lon: 123.60, lat: 10.60, region: 8, factories: 0, terrain: 4 }, // 848
        ProvinceDef { name: "Папуа (Юго-Вост. Н. Гвинея)", owner: 1, lon: 146.80, lat: -8.80, region: 8, factories: 0, terrain: 4 }, // 849
        ProvinceDef { name: "Новая Британия", owner: 1, lon: 150.20, lat: -5.60, region: 8, factories: 0, terrain: 4 }, // 850
        ProvinceDef { name: "Соломоновы острова", owner: 1, lon: 159.38, lat: -8.12, region: 8, factories: 0, terrain: 4 }, // 851
        ProvinceDef { name: "Юго-Западная Гренландия и Готхоб", owner: 4, lon: -47.00, lat: 65.50, region: 0, factories: 0, terrain: 2 }, // 852
        ProvinceDef { name: "Восточная Гренландия", owner: 4, lon: -28.00, lat: 71.00, region: 0, factories: 0, terrain: 2 }, // 853
        ProvinceDef { name: "Северо-Западная Гренландия и Туле", owner: 4, lon: -56.00, lat: 75.50, region: 0, factories: 0, terrain: 2 }, // 854
        ProvinceDef { name: "Северная Гренландия", owner: 4, lon: -36.00, lat: 79.50, region: 0, factories: 0, terrain: 2 }, // 855
        ProvinceDef { name: "Земля Баффина", owner: 50, lon: -71.50, lat: 67.80, region: 0, factories: 0, terrain: 2 }, // 856
        ProvinceDef { name: "Земля Элсмир", owner: 4, lon: -78.00, lat: 78.50, region: 0, factories: 0, terrain: 2 }, // 857
        ProvinceDef { name: "Остров Виктория", owner: 50, lon: -110.50, lat: 70.50, region: 0, factories: 0, terrain: 1 }, // 858
        ProvinceDef { name: "Остров Банкс", owner: 50, lon: -121.50, lat: 72.50, region: 0, factories: 0, terrain: 1 }, // 859
        ProvinceDef { name: "Девон и Королева Елизавета", owner: 4, lon: -88.88, lat: 75.38, region: 0, factories: 0, terrain: 1 }, // 860
        ProvinceDef { name: "Саутгемптон и Киватин", owner: 50, lon: -91.00, lat: 63.50, region: 0, factories: 0, terrain: 1 }, // 861
        ProvinceDef { name: "Большое Медвежье озеро", owner: 50, lon: -122.00, lat: 67.50, region: 0, factories: 0, terrain: 1 }, // 862
        ProvinceDef { name: "Большое Невольничье озеро", owner: 50, lon: -113.38, lat: 62.62, region: 0, factories: 0, terrain: 1 }, // 863
        ProvinceDef { name: "Атабаска и Маккензи", owner: 50, lon: -126.50, lat: 62.50, region: 0, factories: 0, terrain: 2 }, // 864
        ProvinceDef { name: "Северный Юкон", owner: 50, lon: -137.00, lat: 66.80, region: 0, factories: 0, terrain: 2 }, // 865
        ProvinceDef { name: "Северная Британская Колумбия", owner: 50, lon: -127.00, lat: 57.60, region: 0, factories: 0, terrain: 2 }, // 866
        ProvinceDef { name: "Ванкувер и Южная Брит. Колумбия", owner: 50, lon: -119.50, lat: 50.60, region: 0, factories: 0, terrain: 2 }, // 867
        ProvinceDef { name: "Северная Альберта и Эдмонтон", owner: 50, lon: -114.50, lat: 57.20, region: 0, factories: 0, terrain: 1 }, // 868
        ProvinceDef { name: "Южная Альберта и Калгари", owner: 50, lon: -112.50, lat: 50.80, region: 0, factories: 0, terrain: 0 }, // 869
        ProvinceDef { name: "Северный Саскачеван", owner: 50, lon: -106.50, lat: 57.20, region: 0, factories: 0, terrain: 1 }, // 870
        ProvinceDef { name: "Южный Саскачеван и Реджайна", owner: 50, lon: -105.50, lat: 50.40, region: 0, factories: 0, terrain: 0 }, // 871
        ProvinceDef { name: "Северная Манитоба и Черчилл", owner: 50, lon: -97.00, lat: 57.80, region: 0, factories: 0, terrain: 1 }, // 872
        ProvinceDef { name: "Южная Манитоба и Виннипег", owner: 50, lon: -98.50, lat: 50.40, region: 0, factories: 0, terrain: 0 }, // 873
        ProvinceDef { name: "Северо-Западное Онтарио и Кенора", owner: 50, lon: -92.00, lat: 51.40, region: 0, factories: 0, terrain: 1 }, // 874
        ProvinceDef { name: "Залив Джеймса и Кокран", owner: 50, lon: -82.50, lat: 52.80, region: 0, factories: 0, terrain: 1 }, // 875
        ProvinceDef { name: "Оттава", owner: 50, lon: -76.50, lat: 45.80, region: 0, factories: 0, terrain: 1 }, // 876
        ProvinceDef { name: "Западное Онтарио и Виндзор", owner: 50, lon: -81.63, lat: 43.12, region: 0, factories: 0, terrain: 0 }, // 877
        ProvinceDef { name: "Унгава и Северный Квебек", owner: 50, lon: -72.00, lat: 58.20, region: 0, factories: 0, terrain: 1 }, // 878
        ProvinceDef { name: "Абитиби и Труа-Ривьер", owner: 50, lon: -75.50, lat: 50.40, region: 0, factories: 0, terrain: 1 }, // 879
        ProvinceDef { name: "Гаспе и Кот-Нор", owner: 50, lon: -65.50, lat: 50.80, region: 0, factories: 0, terrain: 1 }, // 880
        ProvinceDef { name: "Нью-Брансуик", owner: 50, lon: -66.20, lat: 46.50, region: 0, factories: 0, terrain: 1 }, // 881
        ProvinceDef { name: "Новая Шотландия и Галифакс", owner: 50, lon: -63.40, lat: 44.80, region: 0, factories: 0, terrain: 1 }, // 882
        ProvinceDef { name: "Ньюфаундленд", owner: 50, lon: -56.00, lat: 48.60, region: 0, factories: 0, terrain: 1 }, // 883
        ProvinceDef { name: "Северный Лабрадор и Нейн", owner: 50, lon: -62.50, lat: 56.80, region: 0, factories: 0, terrain: 1 }, // 884
        ProvinceDef { name: "Аляска: Юкон и Фэрбанкс", owner: 7, lon: -149.50, lat: 64.80, region: 0, factories: 0, terrain: 2 }, // 885
        ProvinceDef { name: "Аляска: Барроу и Арктика", owner: 7, lon: -155.50, lat: 69.20, region: 0, factories: 0, terrain: 1 }, // 886
        ProvinceDef { name: "Аляска: Берингов берег", owner: 7, lon: -162.50, lat: 61.80, region: 0, factories: 0, terrain: 2 }, // 887
        ProvinceDef { name: "Юго-Восточная Аляска и Джуно", owner: 7, lon: -134.88, lat: 58.38, region: 0, factories: 0, terrain: 2 }, // 888
        ProvinceDef { name: "Сиэтл", owner: 7, lon: -122.38, lat: 47.62, region: 0, factories: 0, terrain: 2 }, // 889
        ProvinceDef { name: "Восточный Орегон", owner: 7, lon: -118.40, lat: 43.80, region: 0, factories: 0, terrain: 3 }, // 890
        ProvinceDef { name: "Портленд и Западный Орегон", owner: 7, lon: -123.00, lat: 44.40, region: 0, factories: 0, terrain: 1 }, // 891
        ProvinceDef { name: "Северная Сьерра и Сакраменто", owner: 7, lon: -121.60, lat: 40.80, region: 0, factories: 0, terrain: 2 }, // 892
        ProvinceDef { name: "Сан-Франциско и Центр. Калифорния", owner: 7, lon: -120.20, lat: 36.80, region: 0, factories: 0, terrain: 2 }, // 893
        ProvinceDef { name: "Сан-Диего и Мохаве", owner: 7, lon: -115.60, lat: 33.80, region: 0, factories: 0, terrain: 3 }, // 894
        ProvinceDef { name: "Северная Невада и Рино", owner: 7, lon: -117.20, lat: 41.00, region: 0, factories: 0, terrain: 3 }, // 895
        ProvinceDef { name: "Южная Невада", owner: 7, lon: -115.80, lat: 37.20, region: 0, factories: 0, terrain: 3 }, // 896
        ProvinceDef { name: "Северный Айдахо", owner: 7, lon: -115.80, lat: 46.80, region: 0, factories: 0, terrain: 2 }, // 897
        ProvinceDef { name: "Западная Монтана и Миссула", owner: 7, lon: -113.20, lat: 46.80, region: 0, factories: 0, terrain: 2 }, // 898
        ProvinceDef { name: "Восточная Монтана", owner: 7, lon: -106.20, lat: 47.20, region: 0, factories: 0, terrain: 0 }, // 899
        ProvinceDef { name: "Западный Вайоминг и Йеллоустон", owner: 7, lon: -109.60, lat: 43.80, region: 0, factories: 0, terrain: 2 }, // 900
        ProvinceDef { name: "Восточный Вайоминг", owner: 7, lon: -105.60, lat: 42.60, region: 0, factories: 0, terrain: 0 }, // 901
        ProvinceDef { name: "Южная Юта", owner: 7, lon: -111.50, lat: 38.00, region: 0, factories: 0, terrain: 3 }, // 902
        ProvinceDef { name: "Северная Аризона", owner: 7, lon: -111.80, lat: 35.80, region: 0, factories: 0, terrain: 3 }, // 903
        ProvinceDef { name: "Южная Аризона и Тусон", owner: 7, lon: -111.20, lat: 32.40, region: 0, factories: 0, terrain: 3 }, // 904
        ProvinceDef { name: "Северный Нью-Мексико и Санта-Фе", owner: 7, lon: -106.20, lat: 35.80, region: 0, factories: 0, terrain: 2 }, // 905
        ProvinceDef { name: "Южный Нью-Мексико", owner: 7, lon: -105.80, lat: 32.80, region: 0, factories: 0, terrain: 3 }, // 906
        ProvinceDef { name: "Западный Колорадо", owner: 7, lon: -107.60, lat: 38.80, region: 0, factories: 0, terrain: 2 }, // 907
        ProvinceDef { name: "Восточный Колорадо и Денвер", owner: 7, lon: -103.60, lat: 39.20, region: 0, factories: 0, terrain: 0 }, // 908
        ProvinceDef { name: "Западная Северная Дакота", owner: 7, lon: -102.60, lat: 47.40, region: 0, factories: 0, terrain: 0 }, // 909
        ProvinceDef { name: "Западная Южная Дакота", owner: 7, lon: -102.80, lat: 44.20, region: 0, factories: 0, terrain: 0 }, // 910
        ProvinceDef { name: "Западная Небраска", owner: 7, lon: -102.20, lat: 41.60, region: 0, factories: 0, terrain: 0 }, // 911
        ProvinceDef { name: "Западный Канзас", owner: 7, lon: -100.40, lat: 38.40, region: 0, factories: 0, terrain: 0 }, // 912
        ProvinceDef { name: "Западная Оклахома", owner: 7, lon: -99.40, lat: 35.60, region: 0, factories: 0, terrain: 0 }, // 913
        ProvinceDef { name: "Техасский выступ и Амарилло", owner: 7, lon: -101.60, lat: 34.40, region: 0, factories: 0, terrain: 0 }, // 914
        ProvinceDef { name: "Сан-Антонио и Рио-Гранде", owner: 7, lon: -99.20, lat: 28.40, region: 0, factories: 0, terrain: 3 }, // 915
        ProvinceDef { name: "Восточный Техас и Галвестон", owner: 7, lon: -95.20, lat: 30.80, region: 0, factories: 0, terrain: 1 }, // 916
        ProvinceDef { name: "Одесса и Пекос", owner: 7, lon: -103.40, lat: 30.40, region: 0, factories: 0, terrain: 3 }, // 917
        ProvinceDef { name: "Северная Миннесота и Дулут", owner: 7, lon: -93.60, lat: 47.60, region: 0, factories: 0, terrain: 1 }, // 918
        ProvinceDef { name: "Южная Миссури и Озарк", owner: 7, lon: -92.60, lat: 36.80, region: 0, factories: 0, terrain: 1 }, // 919
        ProvinceDef { name: "Северная Луизиана и Шривпорт", owner: 7, lon: -92.40, lat: 32.40, region: 0, factories: 0, terrain: 1 }, // 920
        ProvinceDef { name: "Северный Мичиган", owner: 7, lon: -86.60, lat: 46.20, region: 0, factories: 0, terrain: 1 }, // 921
        ProvinceDef { name: "Южный Иллинойс", owner: 7, lon: -89.20, lat: 38.00, region: 0, factories: 0, terrain: 0 }, // 922
        ProvinceDef { name: "Северная Флорида и Джексонвилл", owner: 7, lon: -83.40, lat: 30.20, region: 0, factories: 0, terrain: 4 }, // 923
        ProvinceDef { name: "Южная Флорида и Майами", owner: 7, lon: -80.80, lat: 26.20, region: 0, factories: 0, terrain: 4 }, // 924
        ProvinceDef { name: "Южная Джорджия и Саванна", owner: 7, lon: -82.40, lat: 31.80, region: 0, factories: 0, terrain: 1 }, // 925
        ProvinceDef { name: "Южная Каролина и Чарлстон", owner: 7, lon: -80.60, lat: 33.40, region: 0, factories: 0, terrain: 1 }, // 926
        ProvinceDef { name: "Западная Вирджиния", owner: 7, lon: -80.60, lat: 38.60, region: 0, factories: 0, terrain: 2 }, // 927
        ProvinceDef { name: "Западная Пенсильвания и Питтсбург", owner: 7, lon: -79.40, lat: 40.60, region: 0, factories: 0, terrain: 1 }, // 928
        ProvinceDef { name: "Северный Нью-Йорк и Адирондак", owner: 7, lon: -74.80, lat: 44.00, region: 0, factories: 0, terrain: 1 }, // 929
        ProvinceDef { name: "Вермонт и Нью-Гэмпшир", owner: 7, lon: -72.20, lat: 43.80, region: 0, factories: 0, terrain: 1 }, // 930
        ProvinceDef { name: "Северная Нижняя Калифорния", owner: 18, lon: -115.60, lat: 30.60, region: 0, factories: 0, terrain: 3 }, // 931
        ProvinceDef { name: "Южная Нижняя Калифорния", owner: 18, lon: -111.20, lat: 24.80, region: 0, factories: 0, terrain: 3 }, // 932
        ProvinceDef { name: "Северная Сонора и Эрмосильо", owner: 18, lon: -111.40, lat: 30.40, region: 0, factories: 0, terrain: 3 }, // 933
        ProvinceDef { name: "Западная Чиуауа", owner: 18, lon: -107.60, lat: 28.80, region: 0, factories: 0, terrain: 2 }, // 934
        ProvinceDef { name: "Монтеррей и Нуэво-Леон", owner: 18, lon: -99.80, lat: 25.80, region: 0, factories: 0, terrain: 2 }, // 935
        ProvinceDef { name: "Коауила и Торреон", owner: 18, lon: -102.60, lat: 27.60, region: 0, factories: 0, terrain: 3 }, // 936
        ProvinceDef { name: "Сан-Луис-Потоси", owner: 18, lon: -100.60, lat: 22.40, region: 0, factories: 0, terrain: 2 }, // 937
        ProvinceDef { name: "Дуранго", owner: 18, lon: -104.80, lat: 24.40, region: 0, factories: 0, terrain: 2 }, // 938
        ProvinceDef { name: "Наярит и Мичоакан", owner: 18, lon: -102.80, lat: 19.40, region: 0, factories: 0, terrain: 2 }, // 939
        ProvinceDef { name: "Герреро и Акапулько", owner: 18, lon: -99.60, lat: 17.40, region: 0, factories: 0, terrain: 2 }, // 940
        ProvinceDef { name: "Чьяпас и Табаско", owner: 18, lon: -92.60, lat: 16.80, region: 0, factories: 0, terrain: 4 }, // 941
        ProvinceDef { name: "Юкатан и Мерида", owner: 18, lon: -88.80, lat: 20.40, region: 0, factories: 0, terrain: 4 }, // 942
        ProvinceDef { name: "Петен", owner: 34, lon: -89.90, lat: 16.90, region: 0, factories: 0, terrain: 4 }, // 943
        ProvinceDef { name: "Восточный Гондурас", owner: 43, lon: -85.10, lat: 15.10, region: 0, factories: 0, terrain: 4 }, // 944
        ProvinceDef { name: "Южная Никарагуа и Манагуа", owner: 44, lon: -85.60, lat: 12.10, region: 0, factories: 1, terrain: 4 }, // 945
        ProvinceDef { name: "Западная Панама", owner: 46, lon: -81.38, lat: 8.43, region: 0, factories: 1, terrain: 4 }, // 946
        ProvinceDef { name: "Центральная Куба", owner: 31, lon: -78.60, lat: 21.40, region: 0, factories: 0, terrain: 0 }, // 947
        ProvinceDef { name: "Пуэрто-Рико", owner: 7, lon: -66.50, lat: 18.25, region: 0, factories: 0, terrain: 4 }, // 948
        ProvinceDef { name: "Западный Амазонас и Табатинга", owner: 19, lon: -68.80, lat: -4.40, region: 1, factories: 0, terrain: 4 }, // 949
        ProvinceDef { name: "Тефе и Риу-Негру", owner: 19, lon: -65.40, lat: 0.20, region: 1, factories: 0, terrain: 4 }, // 950
        ProvinceDef { name: "Восточный Амазонас и Паринтинс", owner: 19, lon: -57.60, lat: -2.60, region: 1, factories: 0, terrain: 4 }, // 951
        ProvinceDef { name: "Акри и Риу-Бранку", owner: 19, lon: -69.40, lat: -9.20, region: 1, factories: 0, terrain: 4 }, // 952
        ProvinceDef { name: "Рондония и Порту-Велью", owner: 19, lon: -63.00, lat: -10.80, region: 1, factories: 0, terrain: 4 }, // 953
        ProvinceDef { name: "Амапа и Устье Амазонки", owner: 19, lon: -51.60, lat: 1.40, region: 1, factories: 0, terrain: 4 }, // 954
        ProvinceDef { name: "Сантарен и Западная Пара", owner: 19, lon: -55.20, lat: -3.20, region: 1, factories: 0, terrain: 4 }, // 955
        ProvinceDef { name: "Южная Пара и Мараба", owner: 19, lon: -50.60, lat: -7.20, region: 1, factories: 0, terrain: 4 }, // 956
        ProvinceDef { name: "Западный Мараньян", owner: 19, lon: -46.20, lat: -4.40, region: 1, factories: 0, terrain: 4 }, // 957
        ProvinceDef { name: "Пиауи и Терезина", owner: 19, lon: -42.40, lat: -7.20, region: 1, factories: 0, terrain: 3 }, // 958
        ProvinceDef { name: "Сеара и Форталеза", owner: 19, lon: -39.60, lat: -5.20, region: 1, factories: 0, terrain: 3 }, // 959
        ProvinceDef { name: "Параиба и Натал", owner: 19, lon: -36.60, lat: -6.80, region: 1, factories: 0, terrain: 1 }, // 960
        ProvinceDef { name: "Западный Пернамбуку", owner: 19, lon: -40.20, lat: -8.60, region: 1, factories: 0, terrain: 3 }, // 961
        ProvinceDef { name: "Сержипи и Северная Баия", owner: 19, lon: -38.80, lat: -11.20, region: 1, factories: 0, terrain: 1 }, // 962
        ProvinceDef { name: "Западная Баия", owner: 19, lon: -44.60, lat: -12.60, region: 1, factories: 0, terrain: 1 }, // 963
        ProvinceDef { name: "Южная Баия и Ильеус", owner: 19, lon: -40.20, lat: -15.40, region: 1, factories: 0, terrain: 1 }, // 964
        ProvinceDef { name: "Северный Мату-Гросу и Жуина", owner: 19, lon: -57.80, lat: -11.80, region: 1, factories: 0, terrain: 4 }, // 965
        ProvinceDef { name: "Южный Мату-Гросу и Кампу-Гранди", owner: 19, lon: -55.20, lat: -20.20, region: 1, factories: 0, terrain: 1 }, // 966
        ProvinceDef { name: "Куяба и Пантанал", owner: 19, lon: -56.40, lat: -16.00, region: 1, factories: 0, terrain: 1 }, // 967
        ProvinceDef { name: "Токантинс и Палмас", owner: 19, lon: -48.20, lat: -9.80, region: 1, factories: 0, terrain: 1 }, // 968
        ProvinceDef { name: "Южный Гояс", owner: 19, lon: -49.20, lat: -16.80, region: 1, factories: 0, terrain: 1 }, // 969
        ProvinceDef { name: "Северный Минас-Жерайс", owner: 19, lon: -44.40, lat: -16.60, region: 1, factories: 0, terrain: 1 }, // 970
        ProvinceDef { name: "Триангулу и Убераба", owner: 19, lon: -47.80, lat: -19.20, region: 1, factories: 0, terrain: 1 }, // 971
        ProvinceDef { name: "Эспириту-Санту и Витория", owner: 19, lon: -40.60, lat: -19.80, region: 1, factories: 0, terrain: 1 }, // 972
        ProvinceDef { name: "Рио-де-Жанейро", owner: 19, lon: -42.80, lat: -22.40, region: 1, factories: 0, terrain: 1 }, // 973
        ProvinceDef { name: "Западный Сан-Паулу", owner: 19, lon: -50.20, lat: -21.80, region: 1, factories: 0, terrain: 0 }, // 974
        ProvinceDef { name: "Санта-Катарина", owner: 19, lon: -50.60, lat: -27.20, region: 1, factories: 0, terrain: 1 }, // 975
        ProvinceDef { name: "Западный Риу-Гранди-ду-Сул", owner: 19, lon: -55.60, lat: -29.20, region: 1, factories: 0, terrain: 0 }, // 976
        ProvinceDef { name: "Порту-Алегри", owner: 19, lon: -51.60, lat: -30.20, region: 1, factories: 0, terrain: 0 }, // 977
        ProvinceDef { name: "Риу-Гранди и Пелотас", owner: 19, lon: -53.20, lat: -32.00, region: 1, factories: 0, terrain: 0 }, // 978
        ProvinceDef { name: "Формоса и Чако", owner: 20, lon: -60.40, lat: -25.80, region: 1, factories: 0, terrain: 1 }, // 979
        ProvinceDef { name: "Корриентес и Мисьонес", owner: 20, lon: -57.20, lat: -28.40, region: 1, factories: 0, terrain: 1 }, // 980
        ProvinceDef { name: "Катамарка и Ла-Риоха", owner: 20, lon: -67.20, lat: -28.60, region: 1, factories: 0, terrain: 2 }, // 981
        ProvinceDef { name: "Сан-Хуан", owner: 20, lon: -68.80, lat: -31.00, region: 1, factories: 0, terrain: 2 }, // 982
        ProvinceDef { name: "Сан-Луис", owner: 20, lon: -66.00, lat: -33.80, region: 1, factories: 0, terrain: 0 }, // 983
        ProvinceDef { name: "Санта-Фе", owner: 20, lon: -61.00, lat: -31.80, region: 1, factories: 0, terrain: 0 }, // 984
        ProvinceDef { name: "Энтре-Риос и Парана", owner: 20, lon: -59.20, lat: -32.20, region: 1, factories: 0, terrain: 0 }, // 985
        ProvinceDef { name: "Мар-дель-Плата", owner: 20, lon: -58.40, lat: -37.80, region: 1, factories: 0, terrain: 0 }, // 986
        ProvinceDef { name: "Баия-Бланка", owner: 20, lon: -62.20, lat: -38.40, region: 1, factories: 0, terrain: 0 }, // 987
        ProvinceDef { name: "Неукен и Барилоче", owner: 20, lon: -70.00, lat: -39.60, region: 1, factories: 0, terrain: 2 }, // 988
        ProvinceDef { name: "Рио-Негро и Вьедма", owner: 20, lon: -66.40, lat: -40.80, region: 1, factories: 0, terrain: 0 }, // 989
        ProvinceDef { name: "Западный Чубут и Эскель", owner: 20, lon: -70.20, lat: -44.20, region: 1, factories: 0, terrain: 2 }, // 990
        ProvinceDef { name: "Восточный Чубут и Росон", owner: 20, lon: -66.20, lat: -44.40, region: 1, factories: 0, terrain: 0 }, // 991
        ProvinceDef { name: "Северная Санта-Крус", owner: 20, lon: -69.20, lat: -47.60, region: 1, factories: 0, terrain: 2 }, // 992
        ProvinceDef { name: "Южная Санта-Крус и Рио-Гальегос", owner: 20, lon: -70.40, lat: -50.80, region: 1, factories: 0, terrain: 2 }, // 993
        ProvinceDef { name: "Огненная Земля и Ушуая", owner: 20, lon: -67.40, lat: -54.20, region: 1, factories: 0, terrain: 2 }, // 994
        ProvinceDef { name: "Икитос и Северный Лорето", owner: 25, lon: -73.40, lat: -3.20, region: 1, factories: 0, terrain: 4 }, // 995
        ProvinceDef { name: "Укаяли и Пукальпа", owner: 25, lon: -74.00, lat: -8.80, region: 1, factories: 0, terrain: 4 }, // 996
        ProvinceDef { name: "Пьюра и Тумбес", owner: 25, lon: -80.20, lat: -5.20, region: 1, factories: 0, terrain: 3 }, // 997
        ProvinceDef { name: "Сан-Мартин и Амасонас", owner: 25, lon: -76.80, lat: -6.80, region: 1, factories: 0, terrain: 2 }, // 998
        ProvinceDef { name: "Анкаш и Уарас", owner: 25, lon: -77.60, lat: -9.60, region: 1, factories: 0, terrain: 2 }, // 999
        ProvinceDef { name: "Уануко и Паско", owner: 25, lon: -75.80, lat: -9.80, region: 1, factories: 0, terrain: 2 }, // 1000
        ProvinceDef { name: "Аякучо и Ика", owner: 25, lon: -74.40, lat: -14.20, region: 1, factories: 0, terrain: 2 }, // 1001
        ProvinceDef { name: "Мадре-де-Дьос", owner: 25, lon: -70.60, lat: -12.20, region: 1, factories: 0, terrain: 4 }, // 1002
        ProvinceDef { name: "Пуно и Титикака", owner: 25, lon: -70.40, lat: -15.60, region: 1, factories: 0, terrain: 2 }, // 1003
        ProvinceDef { name: "Гуахира и Санта-Марта", owner: 21, lon: -73.00, lat: 10.60, region: 1, factories: 0, terrain: 3 }, // 1004
        ProvinceDef { name: "Чоко и Тихоокеанский берег", owner: 21, lon: -77.00, lat: 5.40, region: 1, factories: 0, terrain: 4 }, // 1005
        ProvinceDef { name: "Сантандер и Кукута", owner: 21, lon: -73.20, lat: 7.20, region: 1, factories: 0, terrain: 2 }, // 1006
        ProvinceDef { name: "Араука и Касанаре", owner: 21, lon: -71.00, lat: 6.00, region: 1, factories: 0, terrain: 0 }, // 1007
        ProvinceDef { name: "Мета и Вичада", owner: 21, lon: -69.20, lat: 4.40, region: 1, factories: 0, terrain: 0 }, // 1008
        ProvinceDef { name: "Какета и Путумайо", owner: 21, lon: -74.80, lat: 1.20, region: 1, factories: 0, terrain: 4 }, // 1009
        ProvinceDef { name: "Ваупес и Гуайния", owner: 21, lon: -69.80, lat: 1.60, region: 1, factories: 0, terrain: 4 }, // 1010
        ProvinceDef { name: "Толима и Уила", owner: 21, lon: -75.40, lat: 3.60, region: 1, factories: 0, terrain: 2 }, // 1011
        ProvinceDef { name: "Пандо и Кобиха", owner: 27, lon: -67.80, lat: -11.00, region: 1, factories: 0, terrain: 4 }, // 1012
        ProvinceDef { name: "Бени и Тринидад", owner: 27, lon: -65.20, lat: -14.40, region: 1, factories: 0, terrain: 4 }, // 1013
        ProvinceDef { name: "Южный Ла-Пас и Альтийплано", owner: 27, lon: -68.20, lat: -16.80, region: 1, factories: 0, terrain: 2 }, // 1014
        ProvinceDef { name: "Северный Санта-Крус", owner: 27, lon: -61.80, lat: -16.20, region: 1, factories: 0, terrain: 1 }, // 1015
        ProvinceDef { name: "Восточный Санта-Крус и Чикитос", owner: 27, lon: -59.20, lat: -18.20, region: 1, factories: 0, terrain: 1 }, // 1016
        ProvinceDef { name: "Чукисака и Сукре", owner: 27, lon: -64.40, lat: -19.60, region: 1, factories: 0, terrain: 2 }, // 1017
        ProvinceDef { name: "Потоси", owner: 27, lon: -66.80, lat: -21.20, region: 1, factories: 0, terrain: 2 }, // 1018
        ProvinceDef { name: "Тариха и Боливийский Чако", owner: 27, lon: -62.60, lat: -21.60, region: 1, factories: 0, terrain: 0 }, // 1019
        ProvinceDef { name: "Арика и Икике", owner: 26, lon: -69.40, lat: -19.60, region: 1, factories: 0, terrain: 3 }, // 1020
        ProvinceDef { name: "Атакама и Копьяпо", owner: 26, lon: -70.20, lat: -27.40, region: 1, factories: 0, terrain: 3 }, // 1021
        ProvinceDef { name: "Кокимбо и Ла-Серена", owner: 26, lon: -71.00, lat: -30.20, region: 1, factories: 0, terrain: 2 }, // 1022
        ProvinceDef { name: "Мауле и Био-Био", owner: 26, lon: -71.80, lat: -36.20, region: 1, factories: 0, terrain: 2 }, // 1023
        ProvinceDef { name: "Пуэрто-Монт и Чилоэ", owner: 26, lon: -72.80, lat: -42.20, region: 1, factories: 0, terrain: 2 }, // 1024
        ProvinceDef { name: "Айсен и Магальянес", owner: 26, lon: -73.38, lat: -50.12, region: 1, factories: 0, terrain: 2 }, // 1025
        ProvinceDef { name: "Тачира и Мерида", owner: 24, lon: -71.40, lat: 8.20, region: 1, factories: 0, terrain: 2 }, // 1026
        ProvinceDef { name: "Фалькон и Лара", owner: 24, lon: -69.60, lat: 10.60, region: 1, factories: 0, terrain: 3 }, // 1027
        ProvinceDef { name: "Ориноко и Дельта-Амакуро", owner: 24, lon: -62.40, lat: 8.60, region: 1, factories: 0, terrain: 4 }, // 1028
        ProvinceDef { name: "Ансоатеги и Сукре", owner: 24, lon: -64.20, lat: 9.20, region: 1, factories: 0, terrain: 0 }, // 1029
        ProvinceDef { name: "Амасонас (Вен.) и Касикьяре", owner: 24, lon: -66.20, lat: 3.60, region: 1, factories: 0, terrain: 4 }, // 1030
        ProvinceDef { name: "Гран-Сабана", owner: 24, lon: -62.20, lat: 5.20, region: 1, factories: 0, terrain: 4 }, // 1031
        ProvinceDef { name: "Эсмеральдас и Манаби", owner: 28, lon: -79.40, lat: 0.20, region: 1, factories: 0, terrain: 4 }, // 1032
        ProvinceDef { name: "Лоха и Асуай", owner: 28, lon: -79.20, lat: -3.60, region: 1, factories: 0, terrain: 2 }, // 1033
        ProvinceDef { name: "Северный Парагвай и Альто-Парагвай", owner: 29, lon: -59.20, lat: -20.60, region: 1, factories: 0, terrain: 1 }, // 1034
        ProvinceDef { name: "Южный Парагвай и Энкарнасьон", owner: 29, lon: -56.40, lat: -26.80, region: 1, factories: 0, terrain: 1 }, // 1035
        ProvinceDef { name: "Северный Уругвай и Сальто", owner: 30, lon: -56.40, lat: -31.40, region: 1, factories: 1, terrain: 0 }, // 1036
        ProvinceDef { name: "Южный Уругвай и Мальдонадо", owner: 30, lon: -54.40, lat: -33.60, region: 1, factories: 0, terrain: 0 }, // 1037
        ProvinceDef { name: "Внутренняя Гвиана (Брит.)", owner: 4, lon: -59.00, lat: 2.80, region: 1, factories: 0, terrain: 4 }, // 1038
        ProvinceDef { name: "Внутренний Суринам", owner: 13, lon: -55.80, lat: 3.20, region: 1, factories: 0, terrain: 4 }, // 1039
        ProvinceDef { name: "Внутренняя Фр. Гвиана", owner: 3, lon: -53.20, lat: 3.00, region: 1, factories: 0, terrain: 4 }, // 1040
        ProvinceDef { name: "Восточное Марокко и Уджда", owner: 3, lon: -2.60, lat: 33.40, region: 4, factories: 0, terrain: 2 }, // 1041
        ProvinceDef { name: "Сус и Агадир", owner: 3, lon: -9.20, lat: 29.80, region: 4, factories: 0, terrain: 3 }, // 1042
        ProvinceDef { name: "Алжир и Кабилия", owner: 3, lon: 3.20, lat: 36.20, region: 4, factories: 0, terrain: 2 }, // 1043
        ProvinceDef { name: "Бешар и Западная Сахара", owner: 3, lon: -1.80, lat: 30.20, region: 4, factories: 0, terrain: 3 }, // 1044
        ProvinceDef { name: "Адрар и Тидикельт", owner: 3, lon: 0.40, lat: 26.80, region: 4, factories: 0, terrain: 3 }, // 1045
        ProvinceDef { name: "Ин-Салах и Таманрассет", owner: 3, lon: 5.20, lat: 23.60, region: 4, factories: 0, terrain: 3 }, // 1046
        ProvinceDef { name: "Уаргла и Мзаб", owner: 3, lon: 5.60, lat: 30.60, region: 4, factories: 0, terrain: 3 }, // 1047
        ProvinceDef { name: "Иллизи и Тассили", owner: 3, lon: 8.20, lat: 25.80, region: 4, factories: 0, terrain: 3 }, // 1048
        ProvinceDef { name: "Южный Тунис и Габес", owner: 3, lon: 9.80, lat: 33.20, region: 4, factories: 0, terrain: 3 }, // 1049
        ProvinceDef { name: "Северная Мавритания и Бир-Могрейн", owner: 3, lon: -10.40, lat: 24.40, region: 4, factories: 0, terrain: 3 }, // 1050
        ProvinceDef { name: "Восточная Мавритания и Нема", owner: 3, lon: -7.80, lat: 18.20, region: 4, factories: 0, terrain: 3 }, // 1051
        ProvinceDef { name: "Южная Мавритания и Нуакшот", owner: 3, lon: -15.40, lat: 18.20, region: 4, factories: 0, terrain: 3 }, // 1052
        ProvinceDef { name: "Восточный Сенегал и Тамбакунда", owner: 3, lon: -12.60, lat: 13.80, region: 4, factories: 0, terrain: 0 }, // 1053
        ProvinceDef { name: "Кайес и Западный Судан", owner: 3, lon: -9.80, lat: 14.20, region: 4, factories: 0, terrain: 0 }, // 1054
        ProvinceDef { name: "Бамако и Верхний Нигер", owner: 3, lon: -7.60, lat: 12.60, region: 4, factories: 0, terrain: 0 }, // 1055
        ProvinceDef { name: "Тауденни и Азавад", owner: 3, lon: -3.20, lat: 21.80, region: 4, factories: 0, terrain: 3 }, // 1056
        ProvinceDef { name: "Гао и Кидаль", owner: 3, lon: 1.40, lat: 17.60, region: 4, factories: 0, terrain: 3 }, // 1057
        ProvinceDef { name: "Лесная Гвинея", owner: 3, lon: -9.00, lat: 9.20, region: 4, factories: 0, terrain: 4 }, // 1058
        ProvinceDef { name: "Фута-Джаллон", owner: 3, lon: -12.20, lat: 11.40, region: 4, factories: 0, terrain: 2 }, // 1059
        ProvinceDef { name: "Северный Кот-д'Ивуар", owner: 3, lon: -5.60, lat: 9.40, region: 4, factories: 0, terrain: 4 }, // 1060
        ProvinceDef { name: "Бобо-Диуласо и Западная Вольта", owner: 3, lon: -3.80, lat: 11.60, region: 4, factories: 0, terrain: 0 }, // 1061
        ProvinceDef { name: "Северная Дагомея", owner: 3, lon: 2.20, lat: 11.20, region: 4, factories: 0, terrain: 0 }, // 1062
        ProvinceDef { name: "Зиндер и Агадес", owner: 3, lon: 8.40, lat: 15.20, region: 4, factories: 0, terrain: 3 }, // 1063
        ProvinceDef { name: "Тенере и Бильма", owner: 3, lon: 12.40, lat: 18.80, region: 4, factories: 0, terrain: 3 }, // 1064
        ProvinceDef { name: "Ниамей и Западный Нигер", owner: 3, lon: 2.80, lat: 14.80, region: 4, factories: 0, terrain: 3 }, // 1065
        ProvinceDef { name: "Тибести и Борку", owner: 3, lon: 17.40, lat: 20.60, region: 4, factories: 0, terrain: 3 }, // 1066
        ProvinceDef { name: "Вадай и Абеше", owner: 3, lon: 20.60, lat: 14.20, region: 4, factories: 0, terrain: 3 }, // 1067
        ProvinceDef { name: "Форт-Лами и Багирми", owner: 3, lon: 16.00, lat: 11.20, region: 4, factories: 0, terrain: 0 }, // 1068
        ProvinceDef { name: "Шар и Сара (Юж. Чад)", owner: 3, lon: 17.60, lat: 9.20, region: 4, factories: 0, terrain: 0 }, // 1069
        ProvinceDef { name: "Западное Убанги-Шари", owner: 3, lon: 16.20, lat: 5.20, region: 4, factories: 0, terrain: 4 }, // 1070
        ProvinceDef { name: "Восточное Убанги-Шари", owner: 3, lon: 22.80, lat: 7.20, region: 4, factories: 0, terrain: 4 }, // 1071
        ProvinceDef { name: "Банги и Мбому", owner: 3, lon: 19.62, lat: 5.12, region: 4, factories: 0, terrain: 4 }, // 1072
        ProvinceDef { name: "Габон и Либревиль", owner: 3, lon: 11.40, lat: -0.60, region: 4, factories: 0, terrain: 4 }, // 1073
        ProvinceDef { name: "Среднее Конго и Браззавиль", owner: 3, lon: 15.00, lat: -2.60, region: 4, factories: 0, terrain: 4 }, // 1074
        ProvinceDef { name: "Уэссо и Санга", owner: 3, lon: 16.20, lat: 1.40, region: 4, factories: 0, terrain: 4 }, // 1075
        ProvinceDef { name: "Диего-Суарес", owner: 3, lon: 49.00, lat: -14.20, region: 5, factories: 0, terrain: 4 }, // 1076
        ProvinceDef { name: "Таматаве и Антананариву", owner: 3, lon: 47.60, lat: -19.20, region: 5, factories: 0, terrain: 2 }, // 1077
        ProvinceDef { name: "Мадзунга и Западный берег", owner: 3, lon: 45.60, lat: -17.60, region: 5, factories: 0, terrain: 4 }, // 1078
        ProvinceDef { name: "Фианаранцуа и Юго-Восток", owner: 3, lon: 46.80, lat: -22.80, region: 5, factories: 0, terrain: 2 }, // 1079
        ProvinceDef { name: "Тулеар и Крайний Юг", owner: 3, lon: 45.20, lat: -24.40, region: 5, factories: 0, terrain: 3 }, // 1080
        ProvinceDef { name: "Александрия", owner: 54, lon: 29.80, lat: 30.80, region: 4, factories: 0, terrain: 3 }, // 1081
        ProvinceDef { name: "Западная пустыня и Сива", owner: 54, lon: 26.60, lat: 28.40, region: 4, factories: 0, terrain: 3 }, // 1082
        ProvinceDef { name: "Синай и Суэц", owner: 54, lon: 33.40, lat: 29.60, region: 4, factories: 0, terrain: 3 }, // 1083
        ProvinceDef { name: "Асьют и Средний Египет", owner: 54, lon: 30.60, lat: 27.00, region: 4, factories: 0, terrain: 3 }, // 1084
        ProvinceDef { name: "Красное море (Египет)", owner: 54, lon: 33.80, lat: 25.00, region: 4, factories: 0, terrain: 3 }, // 1085
        ProvinceDef { name: "Нубийская пустыня и Вади-Хальфа", owner: 54, lon: 31.80, lat: 21.00, region: 4, factories: 0, terrain: 3 }, // 1086
        ProvinceDef { name: "Порт-Судан и Кассала", owner: 4, lon: 36.20, lat: 18.20, region: 4, factories: 0, terrain: 3 }, // 1087
        ProvinceDef { name: "Донгола и Баюда", owner: 4, lon: 28.80, lat: 18.40, region: 4, factories: 0, terrain: 3 }, // 1088
        ProvinceDef { name: "Эль-Обейд и Кордофан", owner: 4, lon: 29.80, lat: 13.00, region: 4, factories: 0, terrain: 3 }, // 1089
        ProvinceDef { name: "Эль-Фашер и Западный Дарфур", owner: 4, lon: 24.40, lat: 13.80, region: 4, factories: 0, terrain: 3 }, // 1090
        ProvinceDef { name: "Бахр-эль-Газаль", owner: 4, lon: 28.00, lat: 8.60, region: 4, factories: 0, terrain: 4 }, // 1091
        ProvinceDef { name: "Верхний Нил и Малакаль", owner: 4, lon: 32.80, lat: 9.60, region: 4, factories: 0, terrain: 4 }, // 1092
        ProvinceDef { name: "Экватория и Джуба", owner: 4, lon: 31.60, lat: 4.80, region: 4, factories: 0, terrain: 4 }, // 1093
        ProvinceDef { name: "Сьерра-Леоне и Фритаун", owner: 4, lon: -12.00, lat: 8.60, region: 4, factories: 0, terrain: 4 }, // 1094
        ProvinceDef { name: "Золотой Берег и Аккра", owner: 4, lon: -1.20, lat: 6.80, region: 4, factories: 0, terrain: 4 }, // 1095
        ProvinceDef { name: "Ашанти и Северная Гана", owner: 4, lon: -1.60, lat: 9.40, region: 4, factories: 0, terrain: 0 }, // 1096
        ProvinceDef { name: "Борну и Майдугури", owner: 4, lon: 12.60, lat: 11.40, region: 4, factories: 0, terrain: 0 }, // 1097
        ProvinceDef { name: "Сокото и Кацина", owner: 4, lon: 5.40, lat: 12.60, region: 4, factories: 0, terrain: 0 }, // 1098
        ProvinceDef { name: "Восточная Нигерия и Порт-Харкорт", owner: 4, lon: 8.40, lat: 6.40, region: 4, factories: 0, terrain: 4 }, // 1099
        ProvinceDef { name: "Бенин и Дельта Нигера", owner: 4, lon: 6.00, lat: 7.60, region: 4, factories: 0, terrain: 4 }, // 1100
        ProvinceDef { name: "Джос и Средний пояс", owner: 4, lon: 9.20, lat: 9.20, region: 4, factories: 0, terrain: 2 }, // 1101
        ProvinceDef { name: "Северная Кения и Туркана", owner: 4, lon: 38.20, lat: 2.80, region: 4, factories: 0, terrain: 3 }, // 1102
        ProvinceDef { name: "Момбаса и Прибрежная Кения", owner: 4, lon: 39.40, lat: -2.60, region: 4, factories: 0, terrain: 1 }, // 1103
        ProvinceDef { name: "Найроби и Рифт-Валли", owner: 4, lon: 36.40, lat: -0.80, region: 4, factories: 0, terrain: 2 }, // 1104
        ProvinceDef { name: "Северная Уганда", owner: 4, lon: 33.40, lat: 2.80, region: 4, factories: 0, terrain: 4 }, // 1105
        ProvinceDef { name: "Британское Сомали и Бербера", owner: 4, lon: 46.20, lat: 9.80, region: 4, factories: 0, terrain: 3 }, // 1106
        ProvinceDef { name: "Северо-Восточная Родезия", owner: 4, lon: 31.00, lat: -11.40, region: 4, factories: 0, terrain: 1 }, // 1107
        ProvinceDef { name: "Северо-Западная Родезия и Лусака", owner: 4, lon: 26.20, lat: -14.80, region: 4, factories: 0, terrain: 1 }, // 1108
        ProvinceDef { name: "Баротселенд", owner: 4, lon: 23.40, lat: -15.60, region: 4, factories: 0, terrain: 1 }, // 1109
        ProvinceDef { name: "Южная Родезия и Солсбери", owner: 4, lon: 30.80, lat: -17.80, region: 4, factories: 0, terrain: 1 }, // 1110
        ProvinceDef { name: "Матабелеленд и Булавайо", owner: 4, lon: 28.80, lat: -20.40, region: 4, factories: 0, terrain: 1 }, // 1111
        ProvinceDef { name: "Ньясаленд и Блантайр", owner: 4, lon: 33.80, lat: -13.40, region: 4, factories: 0, terrain: 1 }, // 1112
        ProvinceDef { name: "Калахари и Ганзи", owner: 4, lon: 22.00, lat: -21.80, region: 4, factories: 0, terrain: 3 }, // 1113
        ProvinceDef { name: "Южный Бечуаналенд и Габороне", owner: 52, lon: 24.40, lat: -24.80, region: 4, factories: 0, terrain: 3 }, // 1114
        ProvinceDef { name: "Намакваленд", owner: 52, lon: 19.20, lat: -30.20, region: 4, factories: 0, terrain: 3 }, // 1115
        ProvinceDef { name: "Восточная Капская и Порт-Элизабет", owner: 52, lon: 25.40, lat: -32.20, region: 4, factories: 0, terrain: 0 }, // 1116
        ProvinceDef { name: "Оранжевое Свободное Государство", owner: 52, lon: 26.60, lat: -28.80, region: 4, factories: 0, terrain: 0 }, // 1117
        ProvinceDef { name: "Наталь и Дурбан", owner: 52, lon: 30.40, lat: -29.20, region: 4, factories: 0, terrain: 1 }, // 1118
        ProvinceDef { name: "Йоханнесбург и Претория", owner: 52, lon: 28.60, lat: -25.40, region: 4, factories: 0, terrain: 0 }, // 1119
        ProvinceDef { name: "Убанги и Экватор", owner: 62, lon: 19.60, lat: 2.20, region: 4, factories: 0, terrain: 4 }, // 1120
        ProvinceDef { name: "Уэле и Бута", owner: 62, lon: 24.80, lat: 3.20, region: 4, factories: 0, terrain: 4 }, // 1121
        ProvinceDef { name: "Итури и Стэнливиль", owner: 62, lon: 27.60, lat: 1.40, region: 4, factories: 0, terrain: 4 }, // 1122
        ProvinceDef { name: "Маниема и Киву", owner: 62, lon: 27.20, lat: -2.60, region: 4, factories: 0, terrain: 4 }, // 1123
        ProvinceDef { name: "Касаи и Лулуа", owner: 62, lon: 22.20, lat: -5.80, region: 4, factories: 0, terrain: 4 }, // 1124
        ProvinceDef { name: "Бандунду и Кванго", owner: 62, lon: 18.20, lat: -5.20, region: 4, factories: 0, terrain: 4 }, // 1125
        ProvinceDef { name: "Майомбе и Матади", owner: 62, lon: 14.00, lat: -5.40, region: 4, factories: 0, terrain: 4 }, // 1126
        ProvinceDef { name: "Санкуру и Ломами", owner: 62, lon: 23.60, lat: -3.20, region: 4, factories: 0, terrain: 4 }, // 1127
        ProvinceDef { name: "Танганьика (Конго)", owner: 62, lon: 28.20, lat: -6.20, region: 4, factories: 0, terrain: 4 }, // 1128
        ProvinceDef { name: "Элизабетвиль и Юж. Катанга", owner: 62, lon: 26.80, lat: -10.40, region: 4, factories: 0, terrain: 4 }, // 1129
        ProvinceDef { name: "Луалаба и Колвези", owner: 62, lon: 24.20, lat: -9.20, region: 4, factories: 0, terrain: 4 }, // 1130
        ProvinceDef { name: "Адамауа и Гаруа", owner: 1, lon: 13.80, lat: 7.60, region: 4, factories: 0, terrain: 1 }, // 1131
        ProvinceDef { name: "Яунде и Восточный Камерун", owner: 1, lon: 14.40, lat: 3.80, region: 4, factories: 0, terrain: 4 }, // 1132
        ProvinceDef { name: "Руанда-Урунди", owner: 1, lon: 29.80, lat: -2.40, region: 4, factories: 0, terrain: 2 }, // 1133
        ProvinceDef { name: "Табора и Западная Танганьика", owner: 1, lon: 32.40, lat: -5.20, region: 4, factories: 0, terrain: 1 }, // 1134
        ProvinceDef { name: "Дар-эс-Салам и Танга", owner: 1, lon: 38.20, lat: -6.40, region: 4, factories: 0, terrain: 1 }, // 1135
        ProvinceDef { name: "Килиманджаро и Аруша", owner: 1, lon: 36.60, lat: -3.20, region: 4, factories: 0, terrain: 2 }, // 1136
        ProvinceDef { name: "Линди и Рувума", owner: 1, lon: 37.80, lat: -10.00, region: 4, factories: 0, terrain: 1 }, // 1137
        ProvinceDef { name: "Овамболенд и Дамараленд", owner: 1, lon: 16.40, lat: -19.20, region: 4, factories: 0, terrain: 3 }, // 1138
        ProvinceDef { name: "Каприви и Каванго", owner: 1, lon: 19.60, lat: -18.80, region: 4, factories: 0, terrain: 3 }, // 1139
        ProvinceDef { name: "Намаленд и Людериц", owner: 1, lon: 17.60, lat: -26.20, region: 4, factories: 0, terrain: 3 }, // 1140
        ProvinceDef { name: "Виндхук и Свакопмунд", owner: 1, lon: 16.80, lat: -22.20, region: 4, factories: 0, terrain: 3 }, // 1141
        ProvinceDef { name: "Калахари (ЮЗ Африка)", owner: 1, lon: 19.20, lat: -24.20, region: 4, factories: 0, terrain: 3 }, // 1142
        ProvinceDef { name: "Кабинда и Заире", owner: 11, lon: 14.20, lat: -6.80, region: 4, factories: 0, terrain: 4 }, // 1143
        ProvinceDef { name: "Маланже и Лунда", owner: 11, lon: 19.20, lat: -9.20, region: 4, factories: 0, terrain: 1 }, // 1144
        ProvinceDef { name: "Бенгела и Лобиту", owner: 11, lon: 14.40, lat: -12.60, region: 4, factories: 0, terrain: 1 }, // 1145
        ProvinceDef { name: "Мошико и Восточная Ангола", owner: 11, lon: 21.00, lat: -13.00, region: 4, factories: 0, terrain: 1 }, // 1146
        ProvinceDef { name: "Мосамедиш и Кунене", owner: 11, lon: 14.60, lat: -15.80, region: 4, factories: 0, terrain: 3 }, // 1147
        ProvinceDef { name: "Квандо-Кубанго", owner: 11, lon: 19.40, lat: -16.40, region: 4, factories: 0, terrain: 3 }, // 1148
        ProvinceDef { name: "Кабу-Делгаду и Ньяса", owner: 11, lon: 38.40, lat: -13.20, region: 4, factories: 0, terrain: 1 }, // 1149
        ProvinceDef { name: "Тете и Замбези", owner: 11, lon: 33.40, lat: -15.80, region: 4, factories: 0, terrain: 1 }, // 1150
        ProvinceDef { name: "Бейра и Софала", owner: 11, lon: 34.40, lat: -19.20, region: 4, factories: 0, terrain: 1 }, // 1151
        ProvinceDef { name: "Лоренсу-Маркиш", owner: 11, lon: 32.60, lat: -24.40, region: 4, factories: 0, terrain: 1 }, // 1152
        ProvinceDef { name: "Гадамес и Западная Триполитания", owner: 5, lon: 10.60, lat: 30.80, region: 4, factories: 0, terrain: 3 }, // 1153
        ProvinceDef { name: "Мисурата и Сирт", owner: 5, lon: 16.20, lat: 30.80, region: 4, factories: 0, terrain: 3 }, // 1154
        ProvinceDef { name: "Гат и Тадрарт", owner: 5, lon: 11.40, lat: 25.40, region: 4, factories: 0, terrain: 3 }, // 1155
        ProvinceDef { name: "Марзук и Себха", owner: 5, lon: 14.80, lat: 26.80, region: 4, factories: 0, terrain: 3 }, // 1156
        ProvinceDef { name: "Джагбуб и Эль-Куфра", owner: 5, lon: 22.80, lat: 24.40, region: 4, factories: 0, terrain: 3 }, // 1157
        ProvinceDef { name: "Бенгази и Барка", owner: 5, lon: 20.60, lat: 31.60, region: 4, factories: 0, terrain: 3 }, // 1158
        ProvinceDef { name: "Тобрук и Дерна", owner: 5, lon: 23.40, lat: 31.80, region: 4, factories: 0, terrain: 3 }, // 1159
        ProvinceDef { name: "Восточный Феццан", owner: 5, lon: 19.40, lat: 26.60, region: 4, factories: 0, terrain: 3 }, // 1160
        ProvinceDef { name: "Гондэр и Годжам", owner: 17, lon: 37.62, lat: 11.62, region: 4, factories: 0, terrain: 2 }, // 1161
        ProvinceDef { name: "Уоллега и Кафа", owner: 17, lon: 36.20, lat: 7.60, region: 4, factories: 0, terrain: 2 }, // 1162
        ProvinceDef { name: "Харар и Дыре-Дауа", owner: 17, lon: 42.20, lat: 9.40, region: 4, factories: 0, terrain: 2 }, // 1163
        ProvinceDef { name: "Бали и Сидамо", owner: 17, lon: 39.80, lat: 5.80, region: 4, factories: 0, terrain: 2 }, // 1164
        ProvinceDef { name: "Афар и Данакиль", owner: 17, lon: 40.80, lat: 12.20, region: 4, factories: 0, terrain: 3 }, // 1165
        ProvinceDef { name: "Огаден Восточный", owner: 17, lon: 45.60, lat: 6.40, region: 4, factories: 0, terrain: 3 }, // 1166
        ProvinceDef { name: "Джибути и Ассаб", owner: 6, lon: 42.38, lat: 12.38, region: 4, factories: 0, terrain: 3 }, // 1167
        ProvinceDef { name: "Пунтленд и Босасо", owner: 6, lon: 49.40, lat: 9.80, region: 4, factories: 0, terrain: 3 }, // 1168
        ProvinceDef { name: "Могадишо и Бенадир", owner: 6, lon: 45.40, lat: 2.40, region: 4, factories: 0, terrain: 3 }, // 1169
        ProvinceDef { name: "Джубаленд и Кисмайо", owner: 6, lon: 42.60, lat: 0.20, region: 4, factories: 0, terrain: 3 }, // 1170
        ProvinceDef { name: "Северная Сахара и Эль-Аюн", owner: 10, lon: -11.90, lat: 26.60, region: 4, factories: 0, terrain: 3 }, // 1171
        ProvinceDef { name: "Южная Сахара и Дахла", owner: 10, lon: -14.20, lat: 23.60, region: 4, factories: 0, terrain: 3 }, // 1172
        ProvinceDef { name: "Внутренняя Либерия", owner: 33, lon: -8.62, lat: 6.88, region: 4, factories: 0, terrain: 4 }, // 1173
        ProvinceDef { name: "Юго-Запад и Олбани", owner: 51, lon: 117.20, lat: -33.60, region: 9, factories: 0, terrain: 1 }, // 1174
        ProvinceDef { name: "Калгурли и Голдфилдс", owner: 51, lon: 122.20, lat: -30.20, region: 9, factories: 0, terrain: 3 }, // 1175
        ProvinceDef { name: "Эсперанс и Налларбор", owner: 51, lon: 125.60, lat: -31.80, region: 9, factories: 0, terrain: 3 }, // 1176
        ProvinceDef { name: "Карнарвон и Гаскойн", owner: 51, lon: 115.60, lat: -24.60, region: 9, factories: 0, terrain: 3 }, // 1177
        ProvinceDef { name: "Большая Песчаная пустыня", owner: 51, lon: 123.60, lat: -22.20, region: 9, factories: 0, terrain: 3 }, // 1178
        ProvinceDef { name: "Пустыня Гибсона", owner: 51, lon: 126.00, lat: -25.40, region: 9, factories: 0, terrain: 3 }, // 1179
        ProvinceDef { name: "Пустыня Виктория", owner: 51, lon: 126.40, lat: -28.80, region: 9, factories: 0, terrain: 3 }, // 1180
        ProvinceDef { name: "Западный Кимберли и Брум", owner: 51, lon: 124.20, lat: -17.60, region: 9, factories: 0, terrain: 3 }, // 1181
        ProvinceDef { name: "Восточный Кимберли", owner: 51, lon: 127.80, lat: -16.60, region: 9, factories: 0, terrain: 3 }, // 1182
        ProvinceDef { name: "Арнем-Ленд", owner: 51, lon: 134.80, lat: -13.20, region: 9, factories: 0, terrain: 4 }, // 1183
        ProvinceDef { name: "Баркли и Кэтрин", owner: 51, lon: 134.20, lat: -18.80, region: 9, factories: 0, terrain: 3 }, // 1184
        ProvinceDef { name: "Алис-Спрингс и Центр. Австралия", owner: 51, lon: 133.40, lat: -23.60, region: 9, factories: 0, terrain: 3 }, // 1185
        ProvinceDef { name: "Озеро Эйр и Уднадатта", owner: 51, lon: 136.60, lat: -27.40, region: 9, factories: 0, terrain: 3 }, // 1186
        ProvinceDef { name: "Седуна и Эйр", owner: 51, lon: 133.20, lat: -31.40, region: 9, factories: 0, terrain: 3 }, // 1187
        ProvinceDef { name: "Маунт-Гамбир и Риверленд", owner: 51, lon: 139.60, lat: -33.80, region: 9, factories: 0, terrain: 0 }, // 1188
        ProvinceDef { name: "Кейп-Йорк", owner: 51, lon: 142.80, lat: -13.60, region: 9, factories: 0, terrain: 4 }, // 1189
        ProvinceDef { name: "Залив Карпентария и Маунт-Айза", owner: 51, lon: 140.20, lat: -20.20, region: 9, factories: 0, terrain: 3 }, // 1190
        ProvinceDef { name: "Таунсвилл и Кэрнс", owner: 51, lon: 146.40, lat: -19.80, region: 9, factories: 0, terrain: 4 }, // 1191
        ProvinceDef { name: "Рокхемптон и Центральный Квинсленд", owner: 51, lon: 148.20, lat: -23.60, region: 9, factories: 0, terrain: 0 }, // 1192
        ProvinceDef { name: "Юго-Западный Квинсленд", owner: 51, lon: 142.60, lat: -26.20, region: 9, factories: 0, terrain: 3 }, // 1193
        ProvinceDef { name: "Дарлинг и Брокен-Хилл", owner: 51, lon: 143.40, lat: -31.40, region: 9, factories: 0, terrain: 3 }, // 1194
        ProvinceDef { name: "Ньюкасл и Северный НЮУ", owner: 51, lon: 150.60, lat: -30.20, region: 9, factories: 0, terrain: 1 }, // 1195
        ProvinceDef { name: "Гоулберн и Риверина", owner: 51, lon: 148.20, lat: -34.80, region: 9, factories: 0, terrain: 0 }, // 1196
        ProvinceDef { name: "Гиппсленд и Бендиго", owner: 51, lon: 146.60, lat: -37.20, region: 9, factories: 0, terrain: 1 }, // 1197
        ProvinceDef { name: "Уарнамбул и Западная Виктория", owner: 51, lon: 142.40, lat: -37.40, region: 9, factories: 0, terrain: 0 }, // 1198
        ProvinceDef { name: "Веллингтон", owner: 53, lon: 175.40, lat: -40.80, region: 10, factories: 0, terrain: 2 }, // 1199
        ProvinceDef { name: "Хокс-Бей и Гисборн", owner: 53, lon: 177.20, lat: -38.80, region: 10, factories: 0, terrain: 2 }, // 1200
        ProvinceDef { name: "Нельсон и Западный берег", owner: 53, lon: 171.60, lat: -42.20, region: 10, factories: 0, terrain: 2 }, // 1201
        ProvinceDef { name: "Отаго и Данидин", owner: 53, lon: 169.40, lat: -45.40, region: 10, factories: 0, terrain: 2 }, // 1202
        ProvinceDef { name: "Корсика", owner: 3, lon: 9.10, lat: 42.10, region: 2, factories: 0, terrain: 2 }, // 1203
        ProvinceDef { name: "Крит", owner: 39, lon: 25.00, lat: 35.20, region: 2, factories: 0, terrain: 2 }, // 1204
        ProvinceDef { name: "Кипр", owner: 5, lon: 33.20, lat: 35.10, region: 6, factories: 0, terrain: 2 }, // 1205
        ProvinceDef { name: "Ямайка", owner: 4, lon: -77.33, lat: 18.15, region: 0, factories: 0, terrain: 4 }, // 1206
        ProvinceDef { name: "Палаван", owner: 61, lon: 118.40, lat: 9.60, region: 8, factories: 0, terrain: 4 }, // 1207
        ProvinceDef { name: "Западные Каролины и Палау", owner: 1, lon: 138.00, lat: 9.50, region: 8, factories: 0, terrain: 4 }, // 1208
        ProvinceDef { name: "Британский Гондурас (Белиз)", owner: 4, lon: -88.73, lat: 17.22, region: 0, factories: 0, terrain: 4 }, // 1209
        ProvinceDef { name: "Сальвадор", owner: 42, lon: -88.86, lat: 13.76, region: 0, factories: 1, terrain: 4 }, // 1210
        ProvinceDef { name: "Северная Никарагуа", owner: 44, lon: -84.70, lat: 13.80, region: 0, factories: 0, terrain: 4 }, // 1211
        ProvinceDef { name: "Восточная Панама и Дарьен", owner: 46, lon: -78.17, lat: 8.52, region: 0, factories: 0, terrain: 4 }, // 1212
        ProvinceDef { name: "Доминиканская Республика", owner: 48, lon: -70.52, lat: 18.91, region: 0, factories: 1, terrain: 2 }, // 1213
        ProvinceDef { name: "Багамские острова", owner: 4, lon: -77.93, lat: 24.55, region: 0, factories: 0, terrain: 4 }, // 1214
    ]
}

pub fn province_links() -> Vec<(usize, usize)> {
    vec![
        (0, 1), (0, 2), (0, 865), (0, 885), (0, 887), (0, 888), (1, 885), (1, 886),
        (1, 887), (2, 864), (2, 865), (2, 866), (2, 888), (3, 4), (3, 862), (3, 863),
        (3, 864), (3, 866), (3, 868), (4, 5), (4, 866), (4, 867), (4, 868), (5, 6),
        (5, 867), (5, 868), (5, 869), (5, 870), (6, 7), (6, 869), (6, 870), (6, 871),
        (6, 873), (7, 870), (7, 872), (7, 873), (7, 874), (8, 9), (8, 874), (8, 875),
        (8, 877), (8, 921), (9, 52), (9, 875), (9, 876), (9, 877), (9, 879), (10, 11),
        (10, 55), (10, 876), (10, 879), (10, 881), (10, 930), (11, 878), (11, 879), (11, 880),
        (11, 881), (11, 884), (12, 13), (12, 880), (12, 883), (12, 884), (13, 880), (13, 882),
        (13, 883), (14, 15), (14, 867), (14, 889), (14, 890), (14, 891), (14, 897), (15, 890),
        (15, 891), (15, 892), (16, 18), (16, 892), (16, 893), (16, 895), (17, 893), (17, 894),
        (17, 896), (17, 931), (18, 22), (18, 893), (18, 895), (18, 896), (19, 22), (19, 890),
        (19, 895), (19, 897), (19, 898), (19, 900), (20, 869), (20, 871), (20, 898), (20, 899),
        (20, 900), (21, 22), (21, 899), (21, 900), (21, 901), (21, 907), (22, 895), (22, 896),
        (22, 900), (22, 902), (22, 907), (23, 24), (23, 894), (23, 903), (23, 904), (23, 905),
        (24, 904), (24, 905), (24, 906), (24, 914), (25, 901), (25, 905), (25, 907), (25, 908),
        (26, 27), (26, 34), (26, 873), (26, 909), (26, 910), (26, 918), (27, 28), (27, 34),
        (27, 35), (27, 910), (27, 911), (28, 29), (28, 35), (28, 911), (28, 912), (29, 30),
        (29, 35), (29, 36), (29, 912), (29, 913), (29, 919), (30, 32), (30, 37), (30, 913),
        (30, 919), (31, 32), (31, 33), (31, 906), (31, 914), (31, 915), (31, 917), (32, 33),
        (32, 37), (32, 913), (32, 914), (32, 916), (32, 920), (33, 915), (33, 916), (34, 35),
        (34, 39), (34, 918), (35, 36), (35, 39), (35, 40), (36, 40), (36, 919), (36, 922),
        (37, 46), (37, 919), (37, 920), (37, 922), (38, 46), (38, 916), (38, 920), (39, 40),
        (39, 918), (39, 921), (40, 42), (40, 922), (41, 42), (41, 43), (41, 877), (41, 921),
        (42, 43), (42, 44), (42, 922), (43, 44), (43, 877), (43, 927), (43, 928), (44, 45),
        (44, 50), (44, 922), (44, 927), (45, 46), (45, 47), (45, 49), (45, 50), (45, 922),
        (46, 47), (46, 920), (46, 922), (47, 49), (47, 923), (48, 923), (48, 924), (49, 50),
        (49, 923), (49, 925), (49, 926), (50, 51), (50, 926), (50, 927), (51, 52), (51, 927),
        (51, 928), (52, 53), (52, 928), (53, 54), (53, 929), (53, 930), (54, 930), (55, 881),
        (55, 930), (56, 931), (56, 932), (57, 932), (57, 933), (57, 934), (58, 60), (58, 906),
        (58, 917), (58, 934), (58, 936), (58, 938), (59, 915), (59, 935), (59, 936), (59, 937),
        (59, 938), (60, 62), (60, 932), (60, 934), (60, 938), (61, 63), (61, 915), (61, 935),
        (61, 937), (62, 63), (62, 937), (62, 938), (62, 939), (63, 64), (63, 937), (63, 939),
        (63, 940), (64, 940), (64, 941), (65, 941), (65, 942), (65, 943), (65, 1209), (66, 67),
        (66, 941), (66, 943), (66, 1209), (66, 1210), (67, 944), (67, 945), (67, 1210), (67, 1211),
        (68, 945), (68, 946), (69, 946), (69, 1212), (70, 924), (70, 942), (70, 947), (70, 1214),
        (71, 72), (71, 947), (71, 1206), (72, 1206), (72, 1213), (73, 74), (73, 1004), (73, 1006),
        (73, 1212), (74, 75), (74, 1005), (74, 1006), (74, 1011), (74, 1212), (75, 76), (75, 78),
        (75, 1006), (75, 1007), (75, 1009), (75, 1010), (75, 1011), (76, 1007), (76, 1008), (76, 1010),
        (77, 86), (77, 1005), (77, 1009), (77, 1011), (77, 1032), (77, 1212), (78, 949), (78, 995),
        (78, 1009), (78, 1010), (79, 80), (79, 81), (79, 1004), (79, 1026), (79, 1027), (80, 81),
        (80, 1027), (80, 1029), (81, 82), (81, 1007), (81, 1008), (81, 1026), (81, 1029), (81, 1030),
        (82, 83), (82, 1028), (82, 1029), (82, 1030), (82, 1031), (83, 84), (83, 117), (83, 1028),
        (83, 1031), (83, 1038), (84, 85), (84, 1038), (84, 1039), (85, 954), (85, 1039), (85, 1040),
        (86, 87), (86, 88), (86, 995), (86, 1009), (86, 1032), (87, 88), (87, 1032), (87, 1033),
        (88, 89), (88, 995), (88, 997), (88, 1033), (89, 949), (89, 952), (89, 995), (89, 996),
        (89, 997), (89, 998), (90, 997), (90, 998), (90, 999), (91, 92), (91, 996), (91, 999),
        (91, 1000), (91, 1001), (91, 1002), (92, 93), (92, 1001), (92, 1002), (92, 1003), (93, 1001),
        (93, 1003), (94, 1002), (94, 1003), (94, 1012), (94, 1013), (94, 1014), (95, 96), (95, 1013),
        (95, 1014), (95, 1015), (95, 1017), (95, 1018), (95, 1020), (96, 1015), (96, 1016), (96, 1017),
        (96, 1019), (96, 1034), (97, 106), (97, 1017), (97, 1018), (97, 1019), (98, 99), (98, 1018),
        (98, 1020), (99, 106), (99, 981), (99, 1020), (99, 1021), (100, 110), (100, 982), (100, 1022),
        (100, 1023), (101, 988), (101, 1023), (101, 1024), (102, 990), (102, 992), (102, 1024), (102, 1025),
        (103, 104), (103, 128), (103, 966), (103, 979), (103, 980), (103, 1035), (104, 106), (104, 966),
        (104, 979), (104, 1019), (104, 1034), (105, 985), (105, 1036), (105, 1037), (106, 107), (106, 979),
        (106, 981), (106, 1018), (106, 1019), (106, 1020), (107, 108), (107, 109), (107, 979), (107, 981),
        (107, 984), (108, 981), (108, 982), (108, 983), (108, 984), (109, 979), (109, 980), (109, 984),
        (109, 985), (109, 1036), (110, 112), (110, 982), (110, 983), (110, 988), (110, 1023), (111, 112),
        (111, 984), (111, 985), (111, 986), (111, 987), (112, 113), (112, 983), (112, 987), (112, 988),
        (113, 987), (113, 988), (113, 989), (114, 989), (114, 990), (114, 991), (114, 992), (115, 992),
        (115, 993), (116, 117), (116, 118), (116, 949), (116, 950), (116, 951), (116, 953), (117, 950),
        (117, 951), (117, 954), (117, 1031), (117, 1038), (117, 1039), (118, 949), (118, 952), (118, 953),
        (118, 1012), (119, 954), (119, 955), (119, 956), (119, 957), (120, 957), (120, 958), (120, 959),
        (120, 968), (121, 959), (121, 960), (121, 961), (122, 960), (122, 961), (122, 962), (123, 961),
        (123, 962), (123, 963), (123, 964), (123, 970), (124, 125), (124, 956), (124, 965), (124, 967),
        (124, 968), (124, 969), (125, 963), (125, 968), (125, 969), (125, 970), (126, 127), (126, 970),
        (126, 971), (126, 972), (126, 973), (127, 128), (127, 971), (127, 973), (127, 974), (128, 129),
        (128, 966), (128, 974), (128, 975), (128, 980), (129, 975), (129, 976), (129, 977), (129, 978),
        (129, 980), (130, 131), (130, 133), (130, 146), (130, 547), (130, 561), (130, 562), (131, 132),
        (131, 145), (131, 562), (132, 136), (132, 562), (132, 563), (133, 561), (133, 562), (133, 563),
        (133, 564), (134, 565), (134, 566), (134, 567), (135, 136), (135, 563), (135, 565), (135, 568),
        (136, 568), (137, 138), (137, 139), (137, 582), (138, 575), (138, 582), (138, 583), (139, 574),
        (139, 575), (139, 582), (140, 574), (140, 575), (140, 576), (140, 577), (141, 142), (141, 554),
        (141, 574), (141, 577), (142, 554), (142, 555), (142, 577), (142, 578), (143, 576), (143, 577),
        (143, 579), (144, 575), (144, 576), (144, 580), (144, 581), (145, 146), (145, 546), (146, 148),
        (146, 151), (146, 546), (146, 547), (146, 548), (147, 148), (147, 156), (147, 547), (147, 549),
        (148, 149), (148, 547), (148, 548), (148, 550), (149, 150), (149, 549), (149, 550), (150, 157),
        (150, 163), (150, 549), (150, 550), (150, 551), (151, 546), (151, 548), (151, 552), (151, 553),
        (152, 550), (152, 551), (152, 557), (152, 558), (152, 559), (153, 552), (153, 553), (153, 554),
        (153, 555), (154, 155), (154, 553), (154, 555), (154, 556), (154, 557), (155, 556), (155, 558),
        (155, 559), (155, 560), (156, 157), (156, 158), (156, 547), (156, 549), (157, 158), (157, 161),
        (157, 163), (157, 549), (158, 159), (158, 161), (158, 561), (159, 161), (159, 162), (159, 517),
        (160, 167), (160, 196), (160, 584), (161, 162), (161, 163), (161, 524), (162, 164), (162, 167),
        (162, 517), (162, 519), (162, 524), (163, 165), (163, 175), (163, 524), (163, 551), (164, 519),
        (164, 520), (164, 522), (164, 523), (164, 524), (165, 176), (165, 520), (165, 524), (165, 534),
        (166, 186), (166, 520), (166, 521), (166, 522), (166, 534), (166, 535), (167, 517), (167, 518),
        (167, 519), (168, 169), (168, 170), (168, 518), (168, 519), (168, 523), (169, 170), (169, 522),
        (169, 523), (169, 525), (169, 528), (169, 530), (169, 531), (170, 171), (170, 518), (170, 528),
        (171, 173), (171, 199), (171, 518), (171, 528), (171, 529), (172, 173), (172, 184), (172, 223),
        (172, 525), (173, 223), (173, 525), (173, 526), (173, 528), (173, 529), (174, 457), (174, 461),
        (174, 526), (174, 527), (175, 176), (175, 551), (175, 559), (175, 560), (176, 177), (176, 534),
        (176, 569), (177, 178), (177, 186), (177, 187), (177, 534), (177, 535), (177, 569), (178, 179),
        (178, 569), (178, 570), (179, 180), (179, 570), (179, 573), (180, 181), (180, 571), (181, 571),
        (181, 572), (182, 258), (182, 572), (182, 1049), (183, 184), (183, 530), (183, 531), (183, 532),
        (184, 185), (184, 190), (184, 192), (184, 525), (184, 531), (184, 532), (185, 187), (185, 192),
        (185, 193), (185, 532), (185, 533), (185, 536), (186, 534), (186, 535), (187, 188), (187, 533),
        (187, 535), (187, 536), (188, 189), (188, 536), (189, 194), (189, 536), (189, 537), (189, 539),
        (190, 192), (190, 223), (190, 459), (190, 538), (190, 545), (191, 458), (191, 462), (191, 540),
        (191, 543), (191, 544), (191, 545), (192, 193), (192, 538), (193, 536), (193, 538), (193, 539),
        (194, 202), (194, 537), (194, 538), (194, 539), (194, 542), (195, 540), (195, 541), (195, 542),
        (195, 543), (195, 608), (196, 197), (196, 588), (196, 594), (196, 599), (196, 600), (197, 567),
        (197, 586), (197, 594), (197, 595), (197, 599), (198, 201), (198, 590), (198, 592), (198, 596),
        (198, 597), (199, 584), (199, 587), (199, 588), (200, 436), (200, 587), (200, 588), (200, 589),
        (200, 593), (201, 590), (201, 591), (201, 592), (201, 593), (202, 203), (202, 204), (202, 537),
        (202, 542), (202, 605), (203, 204), (203, 206), (203, 211), (203, 601), (203, 605), (204, 205),
        (204, 537), (204, 601), (205, 206), (205, 601), (205, 603), (206, 208), (206, 211), (206, 601),
        (206, 602), (206, 603), (206, 606), (207, 212), (207, 307), (207, 602), (207, 772), (208, 209),
        (208, 603), (208, 604), (209, 210), (209, 604), (209, 1204), (210, 604), (210, 1204), (211, 213),
        (211, 605), (211, 606), (211, 607), (211, 608), (212, 602), (212, 606), (212, 607), (213, 541),
        (213, 607), (213, 608), (213, 609), (214, 496), (214, 497), (214, 541), (214, 543), (214, 609),
        (214, 611), (215, 216), (215, 435), (215, 436), (215, 437), (215, 438), (215, 453), (216, 217),
        (216, 437), (216, 438), (216, 439), (217, 438), (217, 439), (217, 440), (217, 441), (217, 442),
        (218, 219), (218, 435), (218, 441), (218, 450), (218, 452), (219, 450), (219, 451), (219, 452),
        (219, 468), (220, 453), (220, 454), (220, 455), (221, 224), (221, 455), (221, 456), (221, 457),
        (222, 223), (222, 459), (222, 460), (222, 527), (223, 459), (223, 526), (224, 225), (224, 455),
        (224, 457), (224, 461), (224, 462), (224, 463), (224, 465), (225, 463), (225, 464), (225, 465),
        (225, 467), (225, 495), (226, 227), (226, 451), (226, 464), (226, 466), (227, 451), (227, 464),
        (227, 468), (227, 476), (228, 231), (228, 452), (228, 468), (228, 469), (229, 440), (229, 446),
        (229, 447), (229, 448), (229, 471), (230, 236), (230, 443), (230, 445), (230, 446), (230, 448),
        (231, 232), (231, 468), (231, 469), (231, 473), (231, 474), (231, 475), (232, 474), (232, 475),
        (232, 476), (232, 478), (232, 479), (233, 478), (233, 479), (233, 480), (233, 506), (233, 508),
        (234, 470), (234, 472), (234, 473), (234, 475), (234, 477), (234, 481), (234, 483), (235, 236),
        (235, 482), (235, 483), (235, 484), (235, 494), (236, 445), (236, 446), (236, 483), (236, 484),
        (237, 445), (237, 484), (237, 485), (237, 486), (237, 639), (238, 484), (238, 486), (238, 493),
        (238, 638), (239, 484), (239, 487), (239, 493), (239, 494), (239, 617), (240, 481), (240, 488),
        (240, 489), (240, 492), (241, 488), (241, 489), (241, 490), (241, 491), (241, 509), (241, 616),
        (242, 463), (242, 495), (242, 496), (242, 498), (242, 544), (243, 244), (243, 464), (243, 495),
        (243, 498), (243, 499), (243, 502), (244, 464), (244, 476), (244, 499), (244, 500), (244, 501),
        (245, 246), (245, 479), (245, 480), (245, 500), (245, 501), (245, 506), (246, 500), (246, 504),
        (246, 505), (246, 506), (247, 248), (247, 497), (247, 498), (247, 502), (247, 503), (248, 502),
        (248, 504), (249, 506), (249, 507), (249, 508), (249, 509), (250, 330), (250, 507), (250, 510),
        (250, 511), (250, 512), (250, 516), (251, 490), (251, 491), (251, 513), (251, 514), (251, 516),
        (252, 253), (252, 581), (252, 1041), (253, 254), (253, 1041), (253, 1044), (254, 1042), (254, 1044),
        (255, 256), (255, 1041), (255, 1043), (255, 1044), (255, 1047), (256, 258), (256, 1043), (256, 1047),
        (256, 1049), (257, 1045), (257, 1046), (257, 1047), (257, 1048), (258, 573), (258, 1049), (259, 1153),
        (259, 1154), (259, 1155), (259, 1156), (260, 1064), (260, 1066), (260, 1155), (260, 1156), (260, 1157),
        (260, 1160), (261, 1082), (261, 1154), (261, 1157), (261, 1158), (261, 1159), (261, 1160), (262, 1081),
        (262, 1082), (262, 1083), (262, 1084), (263, 1082), (263, 1084), (263, 1085), (263, 1086), (263, 1088),
        (264, 1086), (264, 1087), (264, 1088), (264, 1089), (264, 1092), (265, 1088), (265, 1089), (265, 1090),
        (265, 1091), (266, 1089), (266, 1091), (266, 1092), (266, 1093), (267, 1050), (267, 1051), (267, 1052),
        (267, 1053), (267, 1054), (267, 1172), (268, 1052), (268, 1053), (268, 1059), (268, 1094), (269, 273),
        (269, 1051), (269, 1054), (269, 1055), (269, 1056), (269, 1057), (269, 1061), (270, 1055), (270, 1058),
        (270, 1059), (270, 1094), (271, 272), (271, 1094), (271, 1173), (272, 1058), (272, 1060), (272, 1095),
        (272, 1096), (272, 1173), (273, 1057), (273, 1061), (273, 1062), (273, 1065), (273, 1096), (274, 275),
        (274, 1062), (274, 1095), (274, 1096), (275, 278), (275, 1062), (275, 1098), (275, 1100), (276, 1046),
        (276, 1048), (276, 1057), (276, 1063), (276, 1064), (276, 1065), (277, 1063), (277, 1064), (277, 1066),
        (277, 1067), (277, 1068), (277, 1097), (278, 1099), (278, 1100), (279, 1063), (279, 1097), (279, 1098),
        (279, 1100), (279, 1101), (280, 1068), (280, 1069), (280, 1097), (280, 1101), (280, 1131), (281, 283),
        (281, 1070), (281, 1073), (281, 1075), (281, 1099), (281, 1131), (281, 1132), (282, 1073), (282, 1074),
        (282, 1075), (282, 1143), (283, 1069), (283, 1070), (283, 1072), (283, 1131), (284, 785), (284, 1087),
        (284, 1161), (284, 1165), (284, 1167), (285, 286), (285, 1161), (285, 1162), (285, 1163), (285, 1165),
        (286, 1162), (286, 1163), (286, 1164), (287, 1106), (287, 1163), (287, 1164), (287, 1166), (288, 1106),
        (288, 1166), (288, 1168), (288, 1169), (289, 290), (289, 1074), (289, 1075), (289, 1120), (289, 1125),
        (289, 1126), (289, 1127), (290, 1120), (290, 1121), (290, 1122), (290, 1123), (290, 1127), (291, 1124),
        (291, 1127), (291, 1128), (291, 1129), (291, 1130), (292, 1093), (292, 1104), (292, 1105), (292, 1122),
        (292, 1123), (292, 1133), (293, 1102), (293, 1103), (293, 1104), (293, 1105), (293, 1170), (294, 295),
        (294, 1133), (294, 1134), (294, 1135), (294, 1136), (295, 298), (295, 1107), (295, 1134), (295, 1135),
        (295, 1137), (296, 297), (296, 1125), (296, 1143), (296, 1144), (296, 1145), (296, 1146), (297, 1138),
        (297, 1145), (297, 1146), (297, 1147), (297, 1148), (298, 1076), (298, 1112), (298, 1137), (298, 1149),
        (298, 1150), (298, 1151), (299, 1110), (299, 1111), (299, 1151), (299, 1152), (300, 1107), (300, 1108),
        (300, 1109), (300, 1110), (300, 1111), (300, 1112), (300, 1150), (301, 1138), (301, 1140), (301, 1141),
        (301, 1142), (302, 1109), (302, 1111), (302, 1113), (302, 1114), (302, 1119), (303, 1115), (303, 1116),
        (303, 1117), (304, 1114), (304, 1117), (304, 1118), (304, 1119), (305, 1076), (305, 1077), (305, 1078),
        (306, 1077), (306, 1078), (306, 1079), (306, 1080), (307, 308), (307, 602), (307, 772), (307, 773),
        (307, 774), (307, 1204), (308, 311), (308, 772), (308, 774), (308, 775), (308, 776), (309, 310),
        (309, 775), (309, 776), (309, 777), (310, 612), (310, 777), (310, 778), (311, 774), (311, 776),
        (311, 779), (311, 781), (311, 1205), (312, 313), (312, 321), (312, 777), (312, 778), (312, 780),
        (312, 790), (313, 314), (313, 780), (313, 787), (313, 790), (313, 791), (314, 324), (314, 786),
        (314, 787), (314, 791), (315, 779), (315, 780), (315, 781), (315, 782), (315, 787), (316, 781),
        (316, 782), (316, 1083), (317, 783), (317, 785), (317, 786), (318, 785), (318, 788), (318, 789),
        (319, 786), (319, 788), (319, 807), (320, 788), (320, 805), (320, 806), (320, 807), (321, 322),
        (321, 332), (321, 613), (321, 614), (321, 615), (321, 778), (321, 790), (322, 323), (322, 790),
        (322, 791), (322, 792), (323, 791), (323, 792), (323, 793), (323, 794), (324, 791), (324, 793),
        (324, 795), (325, 794), (325, 795), (325, 796), (325, 799), (326, 327), (326, 631), (326, 792),
        (326, 794), (326, 797), (326, 798), (326, 802), (327, 631), (327, 800), (327, 802), (327, 804),
        (328, 338), (328, 750), (328, 800), (328, 801), (328, 803), (328, 804), (329, 357), (329, 747),
        (329, 802), (329, 803), (329, 804), (330, 331), (330, 512), (330, 513), (330, 516), (330, 612),
        (331, 513), (331, 514), (331, 515), (331, 612), (331, 613), (331, 614), (332, 515), (332, 614),
        (332, 615), (333, 487), (333, 493), (333, 616), (333, 617), (333, 618), (333, 619), (333, 629),
        (333, 638), (334, 344), (334, 620), (334, 621), (334, 622), (334, 623), (334, 627), (335, 345),
        (335, 622), (335, 623), (335, 624), (335, 625), (336, 630), (336, 632), (336, 633), (336, 792),
        (336, 798), (337, 338), (337, 627), (337, 629), (337, 633), (337, 636), (338, 339), (338, 627),
        (338, 628), (338, 634), (338, 635), (338, 636), (338, 800), (338, 801), (339, 626), (339, 628),
        (339, 635), (340, 623), (340, 625), (340, 626), (340, 700), (341, 342), (341, 640), (341, 641),
        (341, 642), (341, 643), (341, 645), (342, 642), (342, 644), (342, 645), (342, 646), (342, 651),
        (343, 618), (343, 637), (343, 638), (343, 639), (343, 644), (343, 651), (343, 652), (344, 621),
        (344, 622), (344, 646), (344, 650), (345, 346), (345, 622), (345, 624), (345, 647), (345, 648),
        (345, 649), (345, 650), (346, 348), (346, 647), (346, 649), (346, 655), (347, 348), (347, 653),
        (347, 654), (347, 655), (347, 656), (348, 649), (348, 655), (348, 656), (348, 657), (348, 659),
        (348, 660), (349, 661), (349, 662), (349, 664), (349, 665), (349, 695), (350, 662), (350, 664),
        (350, 666), (350, 667), (350, 669), (351, 658), (351, 668), (351, 692), (351, 693), (352, 670),
        (352, 673), (352, 674), (352, 677), (352, 679), (353, 354), (353, 671), (353, 679), (353, 680),
        (353, 681), (353, 682), (354, 402), (354, 680), (354, 681), (354, 684), (354, 685), (354, 721),
        (354, 819), (355, 674), (355, 675), (355, 676), (355, 677), (355, 678), (356, 676), (356, 678),
        (356, 688), (356, 690), (357, 358), (357, 746), (357, 747), (357, 748), (357, 802), (358, 747),
        (358, 748), (358, 749), (358, 752), (359, 360), (359, 361), (359, 363), (359, 749), (359, 750),
        (359, 751), (360, 699), (360, 700), (360, 750), (360, 751), (360, 801), (361, 363), (361, 749),
        (361, 752), (361, 753), (361, 754), (362, 754), (362, 757), (362, 762), (363, 364), (363, 365),
        (363, 707), (363, 751), (363, 753), (363, 755), (364, 367), (364, 375), (364, 707), (364, 708),
        (364, 755), (364, 756), (364, 759), (364, 808), (365, 366), (365, 755), (365, 756), (365, 757),
        (365, 758), (366, 367), (366, 756), (366, 759), (366, 760), (367, 368), (367, 708), (367, 759),
        (367, 761), (367, 808), (368, 376), (368, 709), (368, 741), (368, 761), (368, 766), (368, 808),
        (369, 758), (369, 762), (369, 763), (369, 764), (370, 763), (370, 765), (371, 765), (372, 766),
        (372, 767), (372, 768), (372, 769), (372, 809), (373, 770), (373, 771), (374, 625), (374, 696),
        (374, 697), (374, 699), (374, 700), (374, 701), (375, 699), (375, 701), (375, 707), (375, 708),
        (375, 710), (376, 703), (376, 708), (376, 709), (376, 710), (376, 808), (377, 702), (377, 703),
        (377, 704), (377, 706), (377, 709), (377, 740), (378, 379), (378, 660), (378, 665), (378, 711),
        (378, 713), (378, 714), (379, 383), (379, 713), (379, 714), (379, 717), (379, 718), (380, 381),
        (380, 719), (380, 720), (380, 723), (381, 720), (381, 721), (381, 722), (381, 723), (381, 826),
        (382, 718), (382, 719), (382, 723), (382, 724), (382, 725), (383, 717), (383, 718), (383, 725),
        (383, 726), (383, 728), (384, 386), (384, 726), (384, 727), (384, 730), (384, 731), (384, 732),
        (385, 716), (385, 728), (385, 729), (385, 730), (386, 388), (386, 730), (386, 731), (387, 392),
        (387, 705), (387, 733), (387, 738), (387, 739), (387, 740), (388, 730), (388, 731), (388, 734),
        (388, 736), (388, 737), (389, 727), (389, 732), (389, 735), (390, 731), (390, 735), (390, 736),
        (390, 742), (391, 734), (391, 737), (391, 738), (391, 739), (391, 745), (392, 394), (392, 396),
        (392, 738), (392, 740), (392, 741), (392, 768), (392, 813), (392, 814), (393, 400), (393, 736),
        (393, 737), (393, 742), (393, 743), (394, 738), (394, 743), (394, 744), (394, 745), (394, 813),
        (395, 769), (395, 809), (395, 810), (395, 812), (396, 813), (396, 814), (396, 815), (397, 810),
        (397, 816), (397, 817), (397, 818), (398, 723), (398, 724), (398, 826), (398, 827), (398, 828),
        (399, 407), (399, 825), (399, 828), (399, 829), (400, 742), (400, 825), (400, 846), (401, 402),
        (401, 683), (402, 819), (402, 820), (403, 820), (403, 821), (404, 405), (404, 423), (404, 821),
        (404, 822), (405, 406), (405, 822), (406, 823), (406, 824), (407, 823), (407, 824), (407, 825),
        (408, 846), (408, 847), (408, 1207), (409, 421), (409, 839), (409, 848), (410, 830), (411, 831),
        (411, 832), (412, 832), (412, 833), (413, 833), (413, 834), (413, 837), (414, 838), (414, 844),
        (414, 845), (415, 416), (415, 771), (415, 836), (415, 837), (415, 838), (415, 844), (416, 837),
        (416, 838), (417, 839), (417, 840), (418, 842), (418, 843), (419, 842), (419, 849), (419, 850),
        (420, 850), (420, 851), (421, 423), (421, 1208), (422, 433), (422, 851), (423, 893), (424, 1174),
        (424, 1175), (424, 1177), (424, 1178), (424, 1179), (425, 1177), (425, 1178), (425, 1181), (425, 1182),
        (426, 835), (426, 1182), (426, 1183), (426, 1184), (426, 1190), (427, 1186), (427, 1187), (427, 1188),
        (427, 1194), (428, 1189), (428, 1190), (428, 1191), (429, 430), (429, 1192), (429, 1193), (429, 1194),
        (429, 1195), (430, 431), (430, 433), (430, 1194), (430, 1195), (430, 1196), (431, 432), (431, 433),
        (431, 1194), (431, 1196), (431, 1197), (431, 1198), (433, 1199), (433, 1200), (434, 1201), (434, 1202),
        (435, 438), (435, 441), (435, 450), (435, 454), (436, 437), (436, 453), (438, 441), (439, 440),
        (439, 592), (439, 597), (439, 598), (440, 442), (441, 442), (441, 447), (441, 452), (442, 447),
        (443, 444), (443, 445), (443, 448), (443, 449), (444, 449), (444, 640), (444, 642), (445, 449),
        (445, 484), (445, 485), (446, 448), (446, 471), (446, 472), (446, 483), (447, 452), (447, 471),
        (449, 485), (449, 639), (449, 642), (450, 451), (450, 454), (450, 465), (451, 465), (451, 466),
        (451, 468), (452, 468), (452, 469), (452, 471), (453, 454), (453, 455), (453, 456), (454, 455),
        (454, 465), (455, 456), (455, 465), (456, 457), (457, 461), (458, 459), (458, 460), (458, 462),
        (458, 545), (459, 545), (460, 461), (460, 462), (460, 527), (461, 462), (461, 527), (462, 463),
        (463, 495), (463, 544), (464, 466), (464, 467), (464, 476), (464, 495), (465, 466), (465, 467),
        (466, 467), (468, 474), (468, 476), (469, 470), (469, 471), (469, 473), (470, 471), (470, 472),
        (470, 473), (471, 472), (472, 483), (473, 475), (474, 476), (475, 477), (475, 478), (476, 479),
        (476, 501), (477, 478), (477, 481), (477, 489), (477, 508), (478, 479), (479, 480), (479, 501),
        (480, 506), (481, 482), (481, 483), (481, 489), (481, 492), (482, 483), (482, 492), (482, 494),
        (484, 486), (484, 494), (485, 639), (486, 637), (486, 638), (486, 639), (487, 493), (487, 617),
        (488, 489), (488, 492), (488, 494), (488, 616), (489, 508), (489, 509), (490, 491), (490, 616),
        (491, 509), (491, 511), (491, 516), (492, 494), (493, 638), (494, 617), (495, 498), (496, 497),
        (496, 498), (496, 544), (497, 498), (497, 503), (497, 611), (498, 502), (499, 500), (499, 502),
        (500, 501), (500, 502), (500, 504), (502, 504), (503, 610), (503, 611), (505, 506), (505, 507),
        (505, 510), (505, 512), (506, 507), (506, 508), (507, 510), (507, 511), (508, 509), (509, 511),
        (510, 512), (511, 516), (513, 514), (513, 516), (514, 515), (515, 614), (518, 519), (518, 584),
        (519, 523), (520, 522), (520, 524), (520, 534), (521, 522), (521, 530), (521, 533), (521, 535),
        (522, 523), (522, 530), (525, 528), (525, 531), (526, 527), (526, 529), (530, 532), (530, 533),
        (532, 533), (533, 535), (536, 539), (538, 539), (538, 540), (538, 542), (538, 545), (540, 542),
        (540, 543), (540, 545), (541, 543), (541, 608), (541, 609), (542, 605), (542, 608), (543, 544),
        (546, 552), (548, 550), (548, 553), (548, 557), (550, 557), (551, 559), (552, 553), (553, 555),
        (553, 557), (554, 555), (555, 556), (555, 578), (556, 578), (557, 558), (558, 559), (559, 560),
        (560, 1203), (562, 563), (563, 564), (563, 565), (564, 565), (565, 566), (566, 567), (566, 586),
        (568, 883), (570, 573), (571, 603), (573, 1203), (575, 576), (575, 581), (575, 582), (575, 583),
        (576, 577), (576, 579), (576, 580), (579, 580), (581, 583), (585, 586), (585, 852), (588, 589),
        (588, 600), (589, 590), (589, 593), (589, 600), (590, 593), (590, 595), (590, 596), (591, 592),
        (591, 593), (592, 597), (595, 596), (595, 599), (595, 600), (597, 598), (599, 600), (602, 606),
        (602, 772), (603, 604), (605, 608), (606, 607), (607, 609), (607, 610), (609, 610), (609, 611),
        (610, 611), (612, 613), (612, 778), (613, 614), (613, 778), (614, 615), (616, 617), (616, 629),
        (616, 632), (616, 633), (618, 619), (618, 620), (618, 638), (618, 652), (619, 620), (619, 627),
        (619, 629), (620, 621), (620, 627), (620, 652), (621, 646), (621, 651), (621, 652), (622, 623),
        (622, 650), (623, 626), (623, 627), (623, 628), (624, 625), (624, 648), (624, 696), (625, 696),
        (625, 700), (626, 628), (626, 635), (626, 700), (627, 628), (627, 629), (629, 633), (630, 631),
        (630, 633), (630, 798), (631, 633), (631, 636), (631, 798), (631, 800), (632, 633), (632, 792),
        (633, 636), (634, 635), (634, 700), (634, 801), (635, 700), (635, 801), (636, 800), (637, 638),
        (637, 639), (639, 642), (639, 644), (640, 641), (640, 642), (641, 643), (641, 654), (642, 644),
        (643, 645), (643, 647), (643, 654), (643, 655), (644, 651), (645, 646), (645, 647), (645, 650),
        (646, 650), (646, 651), (647, 650), (647, 655), (648, 649), (648, 659), (648, 663), (648, 696),
        (648, 712), (649, 659), (651, 652), (653, 656), (653, 658), (653, 694), (654, 655), (656, 657),
        (656, 694), (657, 660), (657, 661), (657, 694), (657, 695), (658, 668), (658, 672), (658, 692),
        (658, 694), (659, 660), (659, 663), (660, 661), (660, 663), (660, 665), (660, 711), (661, 665),
        (661, 695), (662, 664), (662, 668), (662, 669), (662, 695), (663, 711), (663, 712), (664, 665),
        (664, 667), (665, 667), (665, 714), (666, 667), (666, 669), (666, 691), (666, 715), (666, 719),
        (667, 714), (667, 715), (668, 669), (668, 693), (668, 694), (668, 695), (669, 671), (669, 691),
        (669, 693), (670, 671), (670, 672), (670, 673), (670, 679), (670, 692), (670, 693), (671, 679),
        (671, 680), (671, 691), (671, 693), (672, 673), (672, 692), (673, 674), (673, 675), (674, 675),
        (674, 677), (675, 676), (676, 678), (676, 686), (676, 687), (676, 688), (677, 679), (679, 682),
        (680, 691), (680, 720), (680, 721), (681, 682), (681, 683), (681, 685), (681, 721), (682, 683),
        (684, 721), (684, 722), (686, 687), (686, 887), (687, 688), (687, 887), (689, 690), (691, 719),
        (691, 720), (692, 693), (694, 695), (696, 697), (696, 712), (697, 698), (697, 701), (697, 712),
        (698, 701), (698, 702), (698, 706), (698, 711), (698, 712), (699, 700), (699, 701), (699, 707),
        (699, 751), (700, 801), (701, 702), (701, 703), (701, 710), (702, 703), (702, 706), (703, 709),
        (703, 710), (704, 705), (704, 706), (704, 713), (704, 716), (704, 740), (705, 716), (705, 729),
        (705, 733), (705, 740), (706, 711), (706, 713), (707, 751), (708, 710), (708, 808), (709, 740),
        (709, 741), (711, 712), (711, 713), (713, 716), (713, 717), (714, 715), (714, 718), (715, 718),
        (715, 719), (716, 717), (716, 728), (716, 729), (717, 728), (718, 719), (718, 725), (719, 720),
        (719, 723), (720, 721), (721, 722), (722, 826), (723, 724), (723, 826), (724, 725), (724, 827),
        (726, 728), (726, 730), (727, 732), (728, 730), (729, 730), (729, 733), (729, 734), (730, 734),
        (731, 732), (731, 735), (731, 736), (732, 735), (733, 734), (733, 739), (734, 737), (734, 739),
        (735, 742), (736, 737), (736, 742), (737, 743), (737, 745), (738, 739), (738, 745), (740, 741),
        (741, 766), (741, 768), (743, 744), (743, 745), (744, 813), (746, 796), (746, 797), (746, 802),
        (747, 749), (747, 750), (747, 803), (748, 752), (748, 754), (749, 750), (749, 752), (750, 801),
        (750, 803), (752, 754), (753, 754), (753, 757), (754, 757), (755, 756), (756, 759), (757, 758),
        (757, 762), (758, 760), (758, 762), (758, 764), (760, 764), (761, 766), (761, 767), (762, 763),
        (766, 767), (766, 768), (768, 809), (768, 814), (769, 809), (769, 811), (769, 812), (770, 811),
        (771, 830), (771, 832), (773, 774), (773, 1205), (774, 1205), (775, 776), (776, 777), (776, 779),
        (777, 778), (777, 779), (777, 780), (779, 780), (779, 781), (780, 787), (781, 782), (781, 1205),
        (782, 784), (782, 787), (782, 1083), (783, 784), (783, 786), (783, 787), (784, 787), (785, 786),
        (785, 788), (786, 787), (786, 788), (788, 789), (788, 806), (788, 807), (789, 1106), (789, 1167),
        (790, 791), (791, 793), (792, 794), (792, 798), (793, 794), (793, 795), (794, 795), (794, 797),
        (794, 799), (796, 797), (796, 799), (796, 805), (796, 807), (797, 799), (797, 802), (800, 804),
        (802, 804), (803, 804), (805, 807), (809, 810), (809, 814), (810, 812), (810, 814), (810, 815),
        (810, 816), (810, 817), (811, 812), (812, 817), (814, 815), (815, 816), (817, 818), (821, 822),
        (823, 824), (827, 828), (830, 831), (834, 835), (834, 840), (836, 844), (838, 839), (838, 844),
        (838, 845), (839, 841), (841, 843), (843, 1208), (845, 1207), (847, 848), (849, 1189), (852, 853),
        (852, 854), (852, 855), (852, 856), (853, 855), (854, 855), (854, 856), (854, 857), (856, 857),
        (856, 860), (856, 861), (856, 878), (856, 884), (857, 860), (858, 859), (858, 860), (858, 861),
        (858, 862), (858, 863), (858, 870), (858, 872), (859, 862), (860, 861), (861, 872), (862, 863),
        (862, 864), (862, 865), (863, 868), (863, 870), (864, 865), (864, 866), (865, 885), (866, 888),
        (867, 869), (867, 889), (867, 897), (868, 870), (869, 871), (869, 897), (869, 898), (870, 872),
        (871, 873), (871, 899), (871, 909), (872, 874), (873, 874), (873, 909), (873, 918), (874, 918),
        (875, 878), (875, 879), (876, 879), (876, 929), (876, 930), (878, 879), (878, 884), (880, 881),
        (880, 883), (880, 884), (881, 882), (882, 883), (883, 884), (885, 886), (889, 891), (890, 895),
        (890, 897), (891, 892), (892, 895), (893, 896), (894, 896), (894, 903), (894, 904), (894, 931),
        (896, 902), (896, 903), (897, 898), (898, 900), (899, 900), (899, 901), (899, 909), (899, 910),
        (901, 907), (901, 908), (901, 910), (901, 911), (902, 903), (902, 907), (903, 905), (904, 906),
        (904, 931), (904, 933), (904, 934), (905, 907), (905, 908), (905, 914), (906, 914), (906, 917),
        (906, 934), (908, 911), (908, 912), (908, 914), (909, 910), (910, 911), (911, 912), (912, 913),
        (912, 914), (913, 914), (915, 917), (915, 935), (915, 936), (916, 920), (917, 936), (919, 922),
        (923, 925), (924, 1214), (925, 926), (927, 928), (929, 930), (931, 933), (932, 934), (933, 934),
        (935, 937), (936, 938), (937, 938), (939, 940), (941, 943), (943, 1209), (944, 1211), (945, 1211),
        (946, 1212), (947, 1206), (947, 1214), (948, 1029), (948, 1213), (949, 950), (949, 952), (949, 995),
        (949, 1010), (950, 1010), (950, 1030), (950, 1031), (951, 953), (951, 954), (951, 955), (951, 965),
        (952, 996), (952, 1002), (952, 1012), (953, 965), (953, 1012), (953, 1013), (953, 1015), (954, 955),
        (954, 957), (954, 1039), (954, 1040), (955, 956), (955, 965), (956, 957), (956, 965), (956, 968),
        (957, 959), (957, 968), (958, 959), (958, 961), (958, 963), (958, 968), (959, 961), (961, 962),
        (961, 963), (963, 968), (963, 970), (964, 970), (964, 972), (965, 967), (965, 1015), (966, 967),
        (966, 969), (966, 974), (966, 1016), (966, 1034), (967, 969), (967, 1015), (967, 1016), (969, 970),
        (969, 971), (969, 974), (970, 971), (970, 972), (971, 974), (972, 973), (975, 977), (976, 978),
        (976, 980), (976, 1036), (977, 978), (978, 1036), (978, 1037), (979, 980), (979, 1035), (980, 1035),
        (980, 1036), (981, 982), (981, 1021), (982, 1022), (983, 984), (984, 985), (985, 1036), (986, 987),
        (987, 989), (988, 989), (988, 990), (988, 1023), (988, 1024), (989, 990), (989, 991), (990, 992),
        (990, 1024), (992, 993), (992, 1025), (993, 994), (993, 1025), (994, 1025), (995, 1009), (996, 998),
        (996, 1000), (996, 1002), (997, 998), (997, 1033), (998, 999), (998, 1000), (999, 1000), (1002, 1003),
        (1002, 1012), (1003, 1014), (1003, 1020), (1004, 1006), (1004, 1026), (1004, 1027), (1005, 1011), (1006, 1007),
        (1006, 1026), (1007, 1008), (1007, 1026), (1008, 1010), (1008, 1030), (1009, 1011), (1010, 1030), (1012, 1013),
        (1013, 1014), (1013, 1015), (1014, 1020), (1015, 1016), (1016, 1034), (1017, 1018), (1017, 1019), (1018, 1020),
        (1019, 1034), (1021, 1022), (1027, 1213), (1028, 1029), (1028, 1031), (1030, 1031), (1038, 1039), (1039, 1040),
        (1041, 1043), (1041, 1044), (1042, 1044), (1042, 1050), (1042, 1171), (1044, 1045), (1044, 1047), (1044, 1056),
        (1045, 1046), (1045, 1047), (1045, 1056), (1046, 1048), (1046, 1056), (1046, 1057), (1047, 1048), (1047, 1049),
        (1047, 1153), (1048, 1064), (1048, 1153), (1048, 1155), (1049, 1153), (1050, 1051), (1050, 1056), (1050, 1171),
        (1050, 1172), (1051, 1054), (1051, 1056), (1052, 1172), (1053, 1054), (1053, 1059), (1054, 1055), (1054, 1059),
        (1055, 1058), (1055, 1059), (1055, 1060), (1055, 1061), (1056, 1057), (1057, 1065), (1058, 1060), (1058, 1094),
        (1058, 1173), (1060, 1061), (1060, 1096), (1061, 1096), (1062, 1065), (1062, 1098), (1063, 1064), (1063, 1065),
        (1063, 1097), (1063, 1098), (1064, 1066), (1064, 1155), (1065, 1098), (1066, 1067), (1066, 1088), (1066, 1157),
        (1067, 1068), (1067, 1069), (1067, 1071), (1067, 1088), (1067, 1090), (1068, 1069), (1069, 1071), (1069, 1072),
        (1069, 1131), (1070, 1072), (1070, 1075), (1070, 1132), (1071, 1072), (1071, 1090), (1071, 1091), (1071, 1121),
        (1072, 1075), (1072, 1120), (1072, 1121), (1073, 1075), (1074, 1075), (1074, 1126), (1074, 1143), (1075, 1120),
        (1075, 1132), (1077, 1078), (1077, 1079), (1078, 1149), (1079, 1080), (1080, 1151), (1081, 1082), (1081, 1083),
        (1082, 1084), (1082, 1088), (1082, 1157), (1082, 1159), (1083, 1084), (1083, 1085), (1084, 1085), (1085, 1086),
        (1085, 1087), (1086, 1087), (1086, 1088), (1087, 1092), (1087, 1161), (1088, 1089), (1088, 1090), (1088, 1157),
        (1089, 1091), (1089, 1092), (1090, 1091), (1091, 1093), (1091, 1121), (1092, 1093), (1092, 1161), (1092, 1162),
        (1093, 1105), (1093, 1121), (1093, 1122), (1093, 1162), (1094, 1173), (1095, 1096), (1097, 1101), (1098, 1100),
        (1099, 1100), (1099, 1101), (1099, 1131), (1100, 1101), (1101, 1131), (1102, 1105), (1102, 1162), (1102, 1164),
        (1102, 1169), (1102, 1170), (1103, 1104), (1103, 1135), (1103, 1136), (1103, 1170), (1104, 1105), (1104, 1136),
        (1105, 1162), (1106, 1163), (1106, 1166), (1106, 1167), (1106, 1168), (1107, 1108), (1107, 1112), (1107, 1128),
        (1107, 1129), (1107, 1134), (1108, 1109), (1108, 1129), (1108, 1130), (1108, 1146), (1109, 1111), (1109, 1113),
        (1109, 1139), (1109, 1146), (1109, 1148), (1110, 1111), (1110, 1150), (1110, 1151), (1111, 1119), (1111, 1152),
        (1112, 1150), (1113, 1114), (1113, 1139), (1113, 1142), (1114, 1115), (1114, 1117), (1114, 1119), (1114, 1142),
        (1115, 1117), (1115, 1140), (1116, 1117), (1116, 1118), (1117, 1118), (1118, 1119), (1118, 1152), (1119, 1152),
        (1120, 1121), (1121, 1122), (1122, 1123), (1123, 1127), (1123, 1128), (1123, 1133), (1124, 1125), (1124, 1127),
        (1124, 1130), (1124, 1144), (1125, 1126), (1125, 1127), (1125, 1143), (1125, 1144), (1126, 1143), (1127, 1128),
        (1129, 1130), (1130, 1144), (1130, 1146), (1133, 1134), (1135, 1136), (1135, 1137), (1137, 1149), (1138, 1139),
        (1138, 1141), (1138, 1147), (1138, 1148), (1139, 1141), (1139, 1142), (1139, 1148), (1140, 1142), (1141, 1142),
        (1144, 1146), (1145, 1147), (1146, 1148), (1150, 1151), (1153, 1155), (1154, 1156), (1154, 1158), (1154, 1160),
        (1155, 1156), (1156, 1160), (1157, 1160), (1158, 1159), (1159, 1204), (1161, 1162), (1161, 1165), (1162, 1164),
        (1163, 1164), (1163, 1165), (1163, 1167), (1164, 1166), (1164, 1169), (1165, 1167), (1166, 1169), (1169, 1170),
        (1171, 1172), (1174, 1175), (1175, 1176), (1175, 1179), (1175, 1180), (1176, 1180), (1176, 1187), (1177, 1178),
        (1178, 1179), (1178, 1182), (1178, 1185), (1179, 1180), (1179, 1185), (1180, 1185), (1180, 1187), (1181, 1182),
        (1182, 1183), (1182, 1184), (1182, 1185), (1184, 1185), (1184, 1190), (1185, 1186), (1185, 1187), (1185, 1190),
        (1186, 1187), (1186, 1190), (1186, 1193), (1186, 1194), (1188, 1194), (1188, 1198), (1190, 1191), (1190, 1193),
        (1191, 1192), (1191, 1193), (1192, 1193), (1193, 1194), (1194, 1198), (1195, 1196), (1196, 1197), (1199, 1200),
        (1199, 1201),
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

/// Исторические запасы ресурсов на 1910 год: (уголь, нефть, железо, каучук, вольфрам, алюминий).
pub fn province_resources_1910(name: &str, terrain: u8) -> (u16, u16, u16, u16, u16, u16) {
    // (уголь, нефть, железо, каучук, вольфрам, алюминий)
    if name.contains("Донбасс") {
        (46, 0, 28, 0, 0, 0) // Донбасс + Криворожский бассейн рядом
    } else if name.contains("Баку") {
        (2, 54, 4, 0, 0, 0) // Крупнейший мировой центр нефтедобычи 1910 года
    } else if name.contains("Эссен") || name.contains("Вестфалия и Рур") {
        (58, 0, 32, 0, 0, 6)
    } else if name.contains("Кёльн") || name.contains("Рейнланд") {
        (24, 0, 14, 0, 0, 10)
    } else if name.contains("Бреслау") || name.contains("Силезия") {
        (42, 0, 16, 0, 0, 4)
    } else if name.contains("Страсбург") || name.contains("Эльзас-Лотарингия") {
        (18, 0, 38, 0, 0, 4)
    } else if name.contains("Верден") || name.contains("Лотарингия и Верден") {
        (10, 0, 44, 0, 0, 8)
    } else if name.contains("Марсель") || name.contains("Прованс") || name.contains("Лангедок") || name.contains("Рона") || name.contains("Лион") {
        (4, 0, 6, 0, 0, 32) // Знаменитые французские бокситы (Ле-Бо-де-Прованс)
    } else if name.contains("Кардифф") || name.contains("Уэльс") || name.contains("Сидней") {
        (44, 0, 14, 0, 0, 4)
    } else if name.contains("Эдинбург") || name.contains("Глазго") || name.contains("Шотландия") {
        (28, 0, 16, 0, 0, 8)
    } else if name.contains("Филадельфия") || name.contains("Пенсильвания") {
        (62, 10, 42, 0, 0, 8)
    } else if name.contains("Арканзас") || name.contains("Огайо") {
        (8, 6, 6, 0, 0, 28) // Американские бокситы и выплавка алюминия
    } else if name.contains("Хьюстон") || name.contains("Южный Техас") {
        (4, 46, 2, 0, 0, 4)
    } else if name.contains("Даллас") || name.contains("Северный Техас") || name.contains("Западный Техас") {
        (2, 24, 2, 0, 0, 0)
    } else if name.contains("Лос-Анджелес") || name.contains("Южная Калифорния") {
        (0, 34, 4, 0, 2, 4)
    } else if name == "Сан-Франциско" || name.contains("Северная Калифорния") {
        (2, 16, 6, 0, 4, 4)
    } else if name.contains("Бухарест") || name.contains("Валахия и Бухарест") {
        (4, 28, 4, 0, 0, 2) // Плоешти
    } else if name.contains("Будапешт") || name.contains("Дебрецен") || name.contains("Сегед") || name.contains("Венгрия") || name.contains("Далмация") {
        (6, 0, 6, 0, 0, 20) // Венгерские и балканские бокситы
    } else if name.contains("Львов") || name.contains("Восточная Галиция") {
        (6, 20, 4, 0, 0, 0) // Борислав / Дрогобыч
    } else if name.contains("Краков") || name.contains("Западная Галиция") {
        (18, 2, 6, 0, 0, 0)
    } else if name.contains("Прага") || name.contains("Богемия") {
        (24, 0, 14, 0, 2, 4)
    } else if name.contains("Брно") || name.contains("Моравия") {
        (22, 0, 10, 0, 0, 0)
    } else if name.contains("Норрланд") {
        (2, 0, 48, 0, 4, 6) // Кируна
    } else if name.contains("Пермь и Северный Урал") {
        (14, 2, 26, 0, 8, 12)
    } else if name.contains("Уфа и Южный Урал") {
        (10, 4, 24, 0, 6, 8)
    } else if name.contains("Харьков") {
        (12, 0, 10, 0, 0, 0)
    } else if name.contains("Хузестан") {
        (0, 32, 0, 0, 0, 0) // Персидская нефть (Абадан / Месджеде-Солейман)
    } else if name.contains("Северная Суматра") {
        (2, 24, 0, 14, 0, 4)
    } else if name.contains("Южная Суматра") {
        (2, 18, 0, 16, 0, 4)
    } else if name.contains("Батавия") || name.contains("Сурабая") || name.contains("Ява") {
        (2, 8, 2, 24, 0, 2)
    } else if name.contains("Куала-Лумпур") || name.contains("Британская Малайя") {
        (2, 2, 4, 48, 12, 4)
    } else if name.contains("Гвиана") || name.contains("Суринам") {
        (0, 0, 2, 6, 0, 26) // Крупнейшие мировые залежи бокситов
    } else if name.contains("Амазонас") || name.contains("Риу-Бранку") {
        (0, 0, 2, 34, 0, 6)
    } else if name.contains("Колумбийская Амазония") {
        (0, 2, 0, 14, 0, 0)
    } else if name.contains("Нижнее Конго") || name.contains("Экваториальное Конго") || name.contains("Габон") {
        (0, 0, 4, 26, 2, 4)
    } else if name.contains("Венесуэльские") {
        (0, 22, 2, 0, 0, 4)
    } else if name.contains("Северная Аляска") {
        (4, 14, 4, 0, 2, 0)
    } else if name.contains("Торонто") || name.contains("Южное Онтарио") {
        (6, 2, 22, 0, 4, 10)
    } else if name.contains("Монреаль") || name.contains("Квебек") {
        (4, 0, 8, 0, 2, 22) // Крупный центр алюминия в Канаде
    } else if name.contains("Кочабамба и Оруро") {
        (0, 0, 6, 0, 28, 4)
    } else if name == "Порту" || name.contains("Северная Португалия") {
        (2, 0, 4, 0, 18, 2)
    } else if name.contains("Шаньси") {
        (36, 0, 18, 0, 2, 4)
    } else if name.contains("Амой") || name.contains("Фуцзянь") {
        (8, 0, 6, 0, 18, 6)
    } else if name.contains("Северная Корея") {
        (16, 0, 14, 0, 6, 6)
    } else if name.contains("Невада") {
        (2, 0, 6, 0, 16, 6)
    } else if name.contains("Родезия") {
        (8, 0, 6, 0, 16, 4)
    } else if name.contains("Хэнань") {
        (14, 0, 8, 0, 0, 4)
    } else if name.contains("Уральск") {
        (6, 10, 4, 0, 0, 0)
    } else if name.contains("Альберта") {
        (14, 8, 4, 0, 2, 0)
    } else if terrain == 2 {
        (4, 0, 4, 0, 1, 2) // Горы: базовые залежи угля/руды/бокситов
    } else {
        (0, 0, 0, 0, 0, 0)
    }
}
