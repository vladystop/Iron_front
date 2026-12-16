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
    pub terrain: u8, // 0: Равнины, 1: Леса, 2: Горы, 3: Пустыня, 4: Джунгли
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
        CountryDef { tag: "РУС", name: "Российская империя",     color: [60, 128, 72],   manpower: 1200.0, treasury: 320.0 }, // 0
        CountryDef { tag: "ГЕР", name: "Германская империя",     color: [108, 114, 120], manpower: 720.0,  treasury: 400.0 }, // 1
        CountryDef { tag: "АВВ", name: "Австро-Венгрия",         color: [214, 198, 146], manpower: 540.0,  treasury: 260.0 }, // 2
        CountryDef { tag: "ФРА", name: "Французская республика", color: [66, 112, 196],  manpower: 560.0,  treasury: 340.0 }, // 3
        CountryDef { tag: "БРИ", name: "Британская империя",     color: [194, 68, 78],   manpower: 780.0,  treasury: 480.0 }, // 4
        CountryDef { tag: "ОСМ", name: "Османская империя",      color: [134, 166, 102], manpower: 360.0,  treasury: 180.0 }, // 5
        CountryDef { tag: "ИТА", name: "Королевство Италия",     color: [86, 168, 92],   manpower: 380.0,  treasury: 220.0 }, // 6
        CountryDef { tag: "США", name: "США",                    color: [74, 134, 186],  manpower: 850.0,  treasury: 520.0 }, // 7
        CountryDef { tag: "ЯПО", name: "Японская империя",       color: [208, 96, 84],   manpower: 460.0,  treasury: 270.0 }, // 8
        CountryDef { tag: "ЦИН", name: "Империя Цин",            color: [218, 184, 62],  manpower: 1250.0, treasury: 210.0 }, // 9
        CountryDef { tag: "ИСП", name: "Королевство Испания",    color: [212, 168, 72],  manpower: 210.0,  treasury: 130.0 }, // 10
        CountryDef { tag: "ПОР", name: "Португалия",             color: [56, 134, 114],  manpower: 140.0,  treasury: 110.0 }, // 11
        CountryDef { tag: "БЕЛ", name: "Бельгия",                color: [188, 166, 78],  manpower: 150.0,  treasury: 160.0 }, // 12
        CountryDef { tag: "НИД", name: "Нидерланды",             color: [222, 132, 54],  manpower: 160.0,  treasury: 175.0 }, // 13
        CountryDef { tag: "ШВЕ", name: "Швеция",                 color: [78, 146, 198],  manpower: 150.0,  treasury: 140.0 }, // 14
        CountryDef { tag: "СЕР", name: "Сербия и Балканы",       color: [152, 92, 132],  manpower: 190.0,  treasury: 120.0 }, // 15
        CountryDef { tag: "ПЕР", name: "Персия",                 color: [104, 164, 162], manpower: 180.0,  treasury: 105.0 }, // 16
        CountryDef { tag: "ЭФИ", name: "Абиссиния",              color: [118, 138, 72],  manpower: 160.0,  treasury: 90.0  }, // 17
        CountryDef { tag: "МЕК", name: "Мексика",                color: [68, 142, 92],   manpower: 240.0,  treasury: 130.0 }, // 18
        CountryDef { tag: "БРА", name: "Бразилия",               color: [64, 164, 96],   manpower: 320.0,  treasury: 165.0 }, // 19
        CountryDef { tag: "АРГ", name: "Аргентина",              color: [118, 178, 214], manpower: 210.0,  treasury: 155.0 }, // 20
        CountryDef { tag: "АНД", name: "Андские штаты",          color: [186, 146, 86],  manpower: 190.0,  treasury: 120.0 }, // 21
        CountryDef { tag: "СИА", name: "Сиам",                   color: [118, 108, 178], manpower: 140.0,  treasury: 100.0 }, // 22
        CountryDef { tag: "НОР", name: "Норвегия",               color: [176, 84, 108],  manpower: 120.0,  treasury: 125.0 }, // 23
    ]
}

pub fn provinces_1910() -> Vec<ProvinceDef> {
    vec![
        // --- Северная Америка (region 0) --- 0..=14
        ProvinceDef { name: "Аляска",                      owner: 7,  lon: -152.0, lat: 64.5,  region: 0, factories: 1, terrain: 2 }, // 0
        ProvinceDef { name: "Британская Колумбия",         owner: 4,  lon: -122.0, lat: 55.0,  region: 0, factories: 2, terrain: 2 }, // 1
        ProvinceDef { name: "Канадские прерии",            owner: 4,  lon: -104.0, lat: 54.0,  region: 0, factories: 2, terrain: 0 }, // 2
        ProvinceDef { name: "Онтарио и Квебек",            owner: 4,  lon: -79.0,  lat: 50.0,  region: 0, factories: 4, terrain: 1 }, // 3
        ProvinceDef { name: "Приморская Канада",           owner: 4,  lon: -64.0,  lat: 47.0,  region: 0, factories: 2, terrain: 1 }, // 4
        ProvinceDef { name: "Тихоокеанский Северо-Запад",  owner: 7,  lon: -120.0, lat: 45.0,  region: 0, factories: 3, terrain: 2 }, // 5
        ProvinceDef { name: "Калифорния и Невада",         owner: 7,  lon: -118.0, lat: 36.5,  region: 0, factories: 4, terrain: 2 }, // 6
        ProvinceDef { name: "Великие равнины",             owner: 7,  lon: -102.0, lat: 42.0,  region: 0, factories: 3, terrain: 0 }, // 7
        ProvinceDef { name: "Средний Запад и Чикаго",      owner: 7,  lon: -89.0,  lat: 41.5,  region: 0, factories: 6, terrain: 0 }, // 8
        ProvinceDef { name: "Техас и Оклахома",            owner: 7,  lon: -98.0,  lat: 31.5,  region: 0, factories: 4, terrain: 0 }, // 9
        ProvinceDef { name: "Юг и Атланта",                owner: 7,  lon: -84.5,  lat: 33.0,  region: 0, factories: 4, terrain: 1 }, // 10
        ProvinceDef { name: "Вашингтон и Нью-Йорк",        owner: 7,  lon: -76.0,  lat: 40.5,  region: 0, factories: 8, terrain: 0 }, // 11
        ProvinceDef { name: "Северная Мексика",            owner: 18, lon: -104.0, lat: 26.0,  region: 0, factories: 2, terrain: 3 }, // 12
        ProvinceDef { name: "Мехико и Юкатан",             owner: 18, lon: -96.0,  lat: 18.5,  region: 0, factories: 3, terrain: 4 }, // 13
        ProvinceDef { name: "Центральная Америка",         owner: 18, lon: -85.5,  lat: 13.0,  region: 0, factories: 1, terrain: 4 }, // 14

        // --- Южная Америка (region 1) --- 15..=22
        ProvinceDef { name: "Колумбия и Венесуэла",        owner: 21, lon: -71.0,  lat: 6.0,   region: 1, factories: 2, terrain: 4 }, // 15
        ProvinceDef { name: "Перу и Эквадор",              owner: 21, lon: -75.5,  lat: -9.0,  region: 1, factories: 2, terrain: 2 }, // 16
        ProvinceDef { name: "Боливия и Чили",              owner: 21, lon: -68.0,  lat: -19.0, region: 1, factories: 2, terrain: 2 }, // 17
        ProvinceDef { name: "Амазония",                    owner: 19, lon: -60.0,  lat: -5.0,  region: 1, factories: 2, terrain: 4 }, // 18
        ProvinceDef { name: "Северо-Восток Бразилии",      owner: 19, lon: -42.0,  lat: -9.0,  region: 1, factories: 2, terrain: 1 }, // 19
        ProvinceDef { name: "Рио-де-Жанейро",              owner: 19, lon: -47.0,  lat: -21.0, region: 1, factories: 5, terrain: 1 }, // 20
        ProvinceDef { name: "Пампасы и Буэнос-Айрес",      owner: 20, lon: -61.0,  lat: -33.0, region: 1, factories: 4, terrain: 0 }, // 21
        ProvinceDef { name: "Патагония",                   owner: 20, lon: -67.0,  lat: -45.0, region: 1, factories: 1, terrain: 0 }, // 22

        // --- Британские острова (region 3) --- 23..=25
        ProvinceDef { name: "Южная Англия и Лондон",       owner: 4,  lon: -1.2,   lat: 51.8,  region: 3, factories: 7, terrain: 0 }, // 23
        ProvinceDef { name: "Северная Англия и Шотландия", owner: 4,  lon: -3.2,   lat: 55.8,  region: 3, factories: 5, terrain: 2 }, // 24
        ProvinceDef { name: "Ирландия",                    owner: 4,  lon: -7.8,   lat: 53.2,  region: 3, factories: 2, terrain: 0 }, // 25

        // --- Континентальная Европа (region 2) --- 26..=75
        ProvinceDef { name: "Португалия",                  owner: 11, lon: -8.2,   lat: 39.6,  region: 2, factories: 2, terrain: 0 }, // 26
        ProvinceDef { name: "Кастилия и Мадрид",           owner: 10, lon: -4.5,   lat: 41.0,  region: 2, factories: 3, terrain: 2 }, // 27
        ProvinceDef { name: "Каталония и Арагон",          owner: 10, lon: 0.2,    lat: 41.4,  region: 2, factories: 3, terrain: 2 }, // 28
        ProvinceDef { name: "Андалусия",                   owner: 10, lon: -4.5,   lat: 37.6,  region: 2, factories: 2, terrain: 0 }, // 29

        ProvinceDef { name: "Нормандия и Бретань",         owner: 3,  lon: -2.0,   lat: 48.2,  region: 2, factories: 3, terrain: 0 }, // 30
        ProvinceDef { name: "Париж и Иль-де-Франс",        owner: 3,  lon: 2.3,    lat: 48.8,  region: 2, factories: 6, terrain: 0 }, // 31
        ProvinceDef { name: "Лотарингия и Шампань",        owner: 3,  lon: 5.2,    lat: 48.5,  region: 2, factories: 5, terrain: 1 }, // 32
        ProvinceDef { name: "Аквитания и Бордо",           owner: 3,  lon: -0.2,   lat: 44.8,  region: 2, factories: 3, terrain: 0 }, // 33
        ProvinceDef { name: "Прованс и Лион",              owner: 3,  lon: 4.8,    lat: 44.6,  region: 2, factories: 4, terrain: 2 }, // 34

        ProvinceDef { name: "Бельгия",                     owner: 12, lon: 4.4,    lat: 50.5,  region: 2, factories: 4, terrain: 0 }, // 35
        ProvinceDef { name: "Нидерланды",                  owner: 13, lon: 5.4,    lat: 52.3,  region: 2, factories: 4, terrain: 0 }, // 36

        ProvinceDef { name: "Рейнланд и Рур",              owner: 1,  lon: 7.2,    lat: 50.8,  region: 2, factories: 7, terrain: 1 }, // 37
        ProvinceDef { name: "Ганновер и Шлезвиг",          owner: 1,  lon: 9.6,    lat: 53.2,  region: 2, factories: 4, terrain: 0 }, // 38
        ProvinceDef { name: "Бавария и Вюртемберг",        owner: 1,  lon: 10.8,   lat: 48.8,  region: 2, factories: 5, terrain: 1 }, // 39
        ProvinceDef { name: "Берлин и Бранденбург",        owner: 1,  lon: 13.4,   lat: 52.5,  region: 2, factories: 7, terrain: 0 }, // 40
        ProvinceDef { name: "Силезия",                     owner: 1,  lon: 16.8,   lat: 51.0,  region: 2, factories: 5, terrain: 0 }, // 41
        ProvinceDef { name: "Восточная Пруссия",           owner: 1,  lon: 20.2,   lat: 54.3,  region: 2, factories: 3, terrain: 1 }, // 42

        ProvinceDef { name: "Пьемонт и Ломбардия",         owner: 6,  lon: 8.8,    lat: 45.2,  region: 2, factories: 5, terrain: 2 }, // 43
        ProvinceDef { name: "Венеция и Тоскана",           owner: 6,  lon: 11.5,   lat: 44.2,  region: 2, factories: 4, terrain: 0 }, // 44
        ProvinceDef { name: "Рим и Лацио",                 owner: 6,  lon: 13.2,   lat: 41.8,  region: 2, factories: 4, terrain: 2 }, // 45
        ProvinceDef { name: "Неаполь и Сицилия",           owner: 6,  lon: 15.2,   lat: 39.2,  region: 2, factories: 3, terrain: 2 }, // 46

        ProvinceDef { name: "Богемия и Прага",             owner: 2,  lon: 14.5,   lat: 49.8,  region: 2, factories: 5, terrain: 2 }, // 47
        ProvinceDef { name: "Австрия и Тироль",            owner: 2,  lon: 14.8,   lat: 47.4,  region: 2, factories: 5, terrain: 2 }, // 48
        ProvinceDef { name: "Галиция и Львов",             owner: 2,  lon: 22.5,   lat: 49.6,  region: 2, factories: 3, terrain: 0 }, // 49
        ProvinceDef { name: "Венгрия и Будапешт",          owner: 2,  lon: 19.2,   lat: 47.2,  region: 2, factories: 4, terrain: 0 }, // 50
        ProvinceDef { name: "Хорватия и Босния",           owner: 2,  lon: 17.2,   lat: 44.6,  region: 2, factories: 3, terrain: 2 }, // 51
        ProvinceDef { name: "Трансильвания",               owner: 2,  lon: 24.0,   lat: 46.5,  region: 2, factories: 3, terrain: 2 }, // 52

        ProvinceDef { name: "Южная Норвегия",             owner: 23, lon: 8.5,    lat: 60.5,  region: 2, factories: 2, terrain: 2 }, // 53
        ProvinceDef { name: "Северная Норвегия",          owner: 23, lon: 16.0,   lat: 67.5,  region: 2, factories: 1, terrain: 2 }, // 54
        ProvinceDef { name: "Южная Швеция",               owner: 14, lon: 15.0,   lat: 58.5,  region: 2, factories: 3, terrain: 1 }, // 55
        ProvinceDef { name: "Северная Швеция",            owner: 14, lon: 18.5,   lat: 64.5,  region: 2, factories: 2, terrain: 1 }, // 56

        ProvinceDef { name: "Сербия и Белград",           owner: 15, lon: 20.8,   lat: 43.8,  region: 2, factories: 3, terrain: 2 }, // 57
        ProvinceDef { name: "Болгария и Румыния",         owner: 15, lon: 25.5,   lat: 43.5,  region: 2, factories: 3, terrain: 0 }, // 58
        ProvinceDef { name: "Греция и Афины",             owner: 15, lon: 22.5,   lat: 39.0,  region: 2, factories: 2, terrain: 2 }, // 59
        ProvinceDef { name: "Константинополь и Фракия",    owner: 5,  lon: 27.2,   lat: 41.2,  region: 2, factories: 4, terrain: 0 }, // 60

        // --- Европейская Россия (15 регионов) --- 61..=75
        ProvinceDef { name: "Финляндия и Гельсингфорс",    owner: 0,  lon: 26.0,   lat: 62.5,  region: 2, factories: 3, terrain: 1 }, // 61
        ProvinceDef { name: "Петроград и Карелия",         owner: 0,  lon: 31.5,   lat: 60.5,  region: 2, factories: 6, terrain: 1 }, // 62
        ProvinceDef { name: "Архангельск и Север",         owner: 0,  lon: 43.0,   lat: 64.0,  region: 2, factories: 2, terrain: 1 }, // 63
        ProvinceDef { name: "Прибалтика и Рига",           owner: 0,  lon: 24.5,   lat: 57.0,  region: 2, factories: 4, terrain: 0 }, // 64
        ProvinceDef { name: "Варшава и Польша",            owner: 0,  lon: 20.8,   lat: 52.0,  region: 2, factories: 5, terrain: 0 }, // 65
        ProvinceDef { name: "Минск и Беларусь",            owner: 0,  lon: 27.8,   lat: 53.8,  region: 2, factories: 3, terrain: 1 }, // 66
        ProvinceDef { name: "Смоленск и Тверь",            owner: 0,  lon: 33.5,   lat: 55.8,  region: 2, factories: 4, terrain: 1 }, // 67
        ProvinceDef { name: "Москва и Центр",              owner: 0,  lon: 38.5,   lat: 55.8,  region: 2, factories: 8, terrain: 1 }, // 68
        ProvinceDef { name: "Нижний Новгород и Казань",    owner: 0,  lon: 47.5,   lat: 56.0,  region: 2, factories: 4, terrain: 1 }, // 69
        ProvinceDef { name: "Киев и Малороссия",           owner: 0,  lon: 30.5,   lat: 49.8,  region: 2, factories: 5, terrain: 0 }, // 70
        ProvinceDef { name: "Харьков и Донбасс",           owner: 0,  lon: 36.5,   lat: 49.2,  region: 2, factories: 6, terrain: 0 }, // 71
        ProvinceDef { name: "Одесса и Крым",               owner: 0,  lon: 33.2,   lat: 46.2,  region: 2, factories: 4, terrain: 0 }, // 72
        ProvinceDef { name: "Саратов и Нижняя Волга",      owner: 0,  lon: 45.5,   lat: 50.5,  region: 2, factories: 3, terrain: 0 }, // 73
        ProvinceDef { name: "Кубань и Сев. Кавказ",        owner: 0,  lon: 42.5,   lat: 44.5,  region: 2, factories: 3, terrain: 2 }, // 74
        ProvinceDef { name: "Урал и Пермь",                owner: 0,  lon: 56.0,   lat: 58.0,  region: 2, factories: 5, terrain: 2 }, // 75

        // --- Африка и Мадагаскар (region 4 & 5) --- 76..=90
        ProvinceDef { name: "Марокко",                     owner: 3,  lon: -6.0,   lat: 32.0,  region: 4, factories: 2, terrain: 2 }, // 76
        ProvinceDef { name: "Алжир и Тунис",               owner: 3,  lon: 4.5,    lat: 33.5,  region: 4, factories: 2, terrain: 3 }, // 77
        ProvinceDef { name: "Триполитания и Ливия",        owner: 5,  lon: 17.5,   lat: 28.5,  region: 4, factories: 1, terrain: 3 }, // 78
        ProvinceDef { name: "Египет и Суэц",               owner: 4,  lon: 30.5,   lat: 27.5,  region: 4, factories: 3, terrain: 3 }, // 79
        ProvinceDef { name: "Англо-Египетский Судан",      owner: 4,  lon: 30.5,   lat: 15.5,  region: 4, factories: 2, terrain: 3 }, // 80
        ProvinceDef { name: "Франц. Западная Африка",      owner: 3,  lon: -5.0,   lat: 14.5,  region: 4, factories: 2, terrain: 3 }, // 81
        ProvinceDef { name: "Нигерия и Золотой Берег",     owner: 4,  lon: 7.5,    lat: 9.0,   region: 4, factories: 2, terrain: 4 }, // 82
        ProvinceDef { name: "Эфиопия (Абиссиния)",        owner: 17, lon: 40.5,   lat: 9.0,   region: 4, factories: 2, terrain: 2 }, // 83
        ProvinceDef { name: "Бельгийское Конго",          owner: 12, lon: 22.5,   lat: -3.0,  region: 4, factories: 2, terrain: 4 }, // 84
        ProvinceDef { name: "Герм. Восточная Африка",      owner: 1,  lon: 35.0,   lat: -6.0,  region: 4, factories: 1, terrain: 1 }, // 85
        ProvinceDef { name: "Ангола",                     owner: 11, lon: 17.5,   lat: -12.5, region: 4, factories: 1, terrain: 1 }, // 86
        ProvinceDef { name: "Мозамбик",                   owner: 11, lon: 35.5,   lat: -17.5, region: 4, factories: 1, terrain: 1 }, // 87
        ProvinceDef { name: "Герм. Юго-Зап. Африка",       owner: 1,  lon: 16.5,   lat: -22.5, region: 4, factories: 1, terrain: 3 }, // 88
        ProvinceDef { name: "Южно-Африканский Союз",       owner: 4,  lon: 25.0,   lat: -29.0, region: 4, factories: 4, terrain: 0 }, // 89
        ProvinceDef { name: "Мадагаскар",                  owner: 3,  lon: 46.8,   lat: -19.0, region: 5, factories: 1, terrain: 4 }, // 90

        // --- Азия (region 6) --- 91..=117
        ProvinceDef { name: "Западная Анатолия",           owner: 5,  lon: 31.5,   lat: 39.2,  region: 6, factories: 3, terrain: 2 }, // 91
        ProvinceDef { name: "Восточная Анатолия",          owner: 5,  lon: 39.5,   lat: 39.5,  region: 6, factories: 2, terrain: 2 }, // 92
        ProvinceDef { name: "Месопотамия и Багдад",        owner: 5,  lon: 44.5,   lat: 33.0,  region: 6, factories: 2, terrain: 3 }, // 93
        ProvinceDef { name: "Сирия и Палестина",           owner: 5,  lon: 36.8,   lat: 33.5,  region: 6, factories: 2, terrain: 3 }, // 94
        ProvinceDef { name: "Хиджаз и Аравия",             owner: 5,  lon: 43.5,   lat: 22.0,  region: 6, factories: 1, terrain: 3 }, // 95
        ProvinceDef { name: "Западная Персия и Тегеран",  owner: 16, lon: 50.5,   lat: 34.5,  region: 6, factories: 2, terrain: 2 }, // 96
        ProvinceDef { name: "Восточная Персия",           owner: 16, lon: 57.5,   lat: 30.5,  region: 6, factories: 1, terrain: 3 }, // 97

        // --- Азиатская Россия (7 регионов) --- 98..=104
        ProvinceDef { name: "Закавказье и Баку",           owner: 0,  lon: 46.5,   lat: 40.8,  region: 6, factories: 4, terrain: 2 }, // 98
        ProvinceDef { name: "Степной край и Акмолинск",    owner: 0,  lon: 67.0,   lat: 51.0,  region: 6, factories: 2, terrain: 0 }, // 99
        ProvinceDef { name: "Туркестан и Ташкент",         owner: 0,  lon: 65.0,   lat: 41.5,  region: 6, factories: 3, terrain: 3 }, // 100
        ProvinceDef { name: "Западная Сибирь и Томск",     owner: 0,  lon: 78.0,   lat: 60.0,  region: 6, factories: 3, terrain: 1 }, // 101
        ProvinceDef { name: "Восточная Сибирь и Иркутск",  owner: 0,  lon: 106.0,  lat: 60.0,  region: 6, factories: 3, terrain: 1 }, // 102
        ProvinceDef { name: "Якутия и Приамурье",          owner: 0,  lon: 132.0,  lat: 61.0,  region: 6, factories: 2, terrain: 1 }, // 103
        ProvinceDef { name: "Приморье и Владивосток",      owner: 0,  lon: 134.5,  lat: 46.5,  region: 6, factories: 3, terrain: 1 }, // 104

        ProvinceDef { name: "Пенджаб и Дели",              owner: 4,  lon: 74.0,   lat: 29.0,  region: 6, factories: 4, terrain: 0 }, // 105
        ProvinceDef { name: "Бенгалия и Калькутта",        owner: 4,  lon: 86.0,   lat: 23.5,  region: 6, factories: 4, terrain: 0 }, // 106
        ProvinceDef { name: "Бомбей и Южная Индия",        owner: 4,  lon: 77.5,   lat: 15.5,  region: 6, factories: 4, terrain: 0 }, // 107
        ProvinceDef { name: "Бирма и Малайя",              owner: 4,  lon: 97.5,   lat: 16.0,  region: 6, factories: 2, terrain: 4 }, // 108

        ProvinceDef { name: "Синьцзян и Тибет",            owner: 9,  lon: 86.0,   lat: 36.0,  region: 6, factories: 1, terrain: 2 }, // 109
        ProvinceDef { name: "Монголия",                    owner: 9,  lon: 105.0,  lat: 45.0,  region: 6, factories: 1, terrain: 3 }, // 110
        ProvinceDef { name: "Маньчжурия и Мукден",         owner: 9,  lon: 124.5,  lat: 45.5,  region: 6, factories: 3, terrain: 0 }, // 111
        ProvinceDef { name: "Пекин и Северный Китай",      owner: 9,  lon: 115.5,  lat: 37.5,  region: 6, factories: 4, terrain: 0 }, // 112
        ProvinceDef { name: "Сычуань и Центр. Китай",      owner: 9,  lon: 106.0,  lat: 30.5,  region: 6, factories: 3, terrain: 2 }, // 113
        ProvinceDef { name: "Шанхай и Южный Китай",        owner: 9,  lon: 115.0,  lat: 25.5,  region: 6, factories: 5, terrain: 0 }, // 114

        ProvinceDef { name: "Сиам",                       owner: 22, lon: 101.0,  lat: 15.0,  region: 6, factories: 2, terrain: 4 }, // 115
        ProvinceDef { name: "Французский Индокитай",       owner: 3,  lon: 106.5,  lat: 16.0,  region: 6, factories: 2, terrain: 4 }, // 116
        ProvinceDef { name: "Корея",                       owner: 8,  lon: 127.5,  lat: 37.8,  region: 6, factories: 2, terrain: 2 }, // 117

        // --- Япония, Ост-Индия, Австралия и Новая Зеландия (7..=10) --- 118..=126
        ProvinceDef { name: "Хоккайдо и Сев. Хонсю",       owner: 8,  lon: 141.5,  lat: 41.5,  region: 7, factories: 3, terrain: 2 }, // 118
        ProvinceDef { name: "Токио и Центр. Япония",       owner: 8,  lon: 136.5,  lat: 35.2,  region: 7, factories: 6, terrain: 2 }, // 119
        ProvinceDef { name: "Филиппины",                   owner: 7,  lon: 122.0,  lat: 13.0,  region: 8, factories: 2, terrain: 4 }, // 120
        ProvinceDef { name: "Суматра и Ява",              owner: 13, lon: 104.0,  lat: -3.5,  region: 8, factories: 2, terrain: 4 }, // 121
        ProvinceDef { name: "Борнео и Новая Гвинея",      owner: 13, lon: 122.0,  lat: -2.0,  region: 8, factories: 2, terrain: 4 }, // 122
        ProvinceDef { name: "Западная Австралия",          owner: 4,  lon: 122.0,  lat: -25.0, region: 9, factories: 2, terrain: 3 }, // 123
        ProvinceDef { name: "Квинсленд и Север",           owner: 4,  lon: 142.0,  lat: -20.0, region: 9, factories: 2, terrain: 0 }, // 124
        ProvinceDef { name: "Новый Южный Уэльс",           owner: 4,  lon: 147.0,  lat: -33.5, region: 9, factories: 4, terrain: 0 }, // 125
        ProvinceDef { name: "Новая Зеландия",              owner: 4,  lon: 172.5,  lat: -41.5, region: 10,factories: 2, terrain: 2 }, // 126
    ]
}

pub fn province_links() -> Vec<(usize, usize)> {
    vec![
        // Северная Америка
        (0, 1), (1, 2), (1, 5), (2, 3), (2, 5), (2, 7), (3, 4), (3, 7), (3, 8), (3, 11), (4, 11),
        (5, 6), (5, 7), (6, 7), (6, 9), (6, 12), (7, 8), (7, 9), (8, 9), (8, 10), (8, 11),
        (9, 10), (9, 12), (10, 11), (12, 13), (13, 14),
        // Панама -> Южная Америка
        (14, 15),
        // Южная Америка
        (15, 16), (15, 18), (16, 17), (16, 18), (17, 18), (17, 20), (17, 21),
        (18, 19), (18, 20), (19, 20), (20, 21), (21, 22),
        // Британия и трансатлантические пути
        (23, 24), (24, 25), (23, 25),
        (4, 24), (11, 23), (23, 30), (23, 31), (23, 36), (24, 53), (19, 81),
        // Западная и Центральная Европа
        (26, 27), (26, 29), (27, 28), (27, 29), (28, 29), (27, 33), (28, 33), (28, 34),
        (30, 31), (30, 33), (31, 32), (31, 33), (31, 34), (31, 35), (32, 34), (32, 35),
        (33, 34), (32, 37), (32, 39), (34, 43),
        (35, 36), (35, 37), (36, 37), (36, 38),
        // Германия
        (37, 38), (37, 39), (37, 40), (38, 40), (38, 55), (39, 40), (39, 41), (39, 43), (39, 47), (39, 48),
        (40, 41), (40, 42), (40, 47), (41, 42), (41, 47), (41, 49),
        // Италия
        (43, 44), (43, 48), (44, 45), (44, 48), (44, 51), (45, 46),
        // Австро-Венгрия
        (47, 48), (47, 49), (47, 50), (48, 50), (48, 51), (49, 50), (49, 52), (50, 51), (50, 52),
        // Скандинавия
        (53, 54), (53, 55), (53, 56), (54, 56), (55, 56), (55, 42), (55, 61), (56, 61),
        // Балканы и Фракия
        (51, 57), (50, 57), (52, 57), (52, 58), (57, 58), (57, 59), (58, 59), (58, 60), (59, 60),
        // Европейская Россия и её границы
        (61, 62), (61, 63), (61, 64),
        (62, 63), (62, 64), (62, 67),
        (63, 67), (63, 69), (63, 75),
        (42, 64), (42, 65),
        (64, 65), (64, 66), (64, 67),
        (41, 65), (49, 65), (65, 66), (65, 70),
        (49, 70), (66, 67), (66, 70),
        (67, 68), (67, 70), (67, 71),
        (68, 69), (68, 71), (68, 73),
        (69, 73), (69, 75),
        (52, 70), (58, 72), (70, 71), (70, 72),
        (71, 72), (71, 73), (71, 74),
        (72, 74), (73, 74), (73, 75),
        // Средиземное море -> Африка
        (29, 76), (34, 77), (46, 77), (46, 78),
        // Африка и Мадагаскар
        (76, 77), (76, 81), (77, 78), (77, 81), (78, 79), (78, 80), (78, 81),
        (79, 80), (80, 81), (80, 82), (80, 83), (80, 84), (80, 85),
        (81, 82), (82, 84), (83, 85), (84, 85), (84, 86),
        (85, 86), (85, 87), (86, 87), (86, 88), (86, 89), (87, 89), (87, 90), (88, 89),
        // Азия: Османская империя, Персия, Кавказ
        (60, 91), (91, 92), (91, 94), (92, 93), (92, 94), (92, 96), (92, 98),
        (74, 98), (98, 96), (93, 94), (93, 95), (93, 96), (94, 95), (94, 79),
        (96, 97), (96, 100), (97, 100), (97, 105),
        // Азиатская Россия: Урал -> Сибирь -> Средняя Азия -> Дальний Восток
        (75, 99), (75, 101), (73, 99),
        (98, 100), (99, 100), (99, 101), (99, 109),
        (100, 109), (101, 102), (101, 109), (101, 110),
        (102, 103), (102, 110), (102, 111),
        (103, 104), (103, 111), (103, 118),
        (104, 111), (104, 117), (104, 118),
        // Берингов пролив (Якутия и Приамурье <-> Аляска)
        (103, 0),
        // Индия и Китай
        (105, 106), (105, 107), (105, 109), (106, 107), (106, 108), (106, 109),
        (108, 113), (108, 115),
        (109, 110), (109, 112), (109, 113),
        (110, 111), (110, 112),
        (111, 112), (111, 117),
        (112, 113), (112, 114),
        (113, 114), (113, 116),
        (114, 116), (114, 119), (114, 120),
        (115, 116), (116, 120),
        // Япония, Океания, Австралия
        (117, 118), (117, 119), (118, 119), (119, 120),
        (107, 79), (107, 121), (108, 121),
        (120, 122), (121, 122), (121, 123), (122, 123), (122, 124),
        (123, 124), (123, 125), (124, 125), (125, 126),
        (6, 119), (6, 120),
    ]
}

pub fn historical_events() -> Vec<HistEventDef> {
    vec![
        HistEventDef { year: 1910, month: 5,  day: 31, title: "Образован Южно-Африканский Союз",             war: None },
        HistEventDef { year: 1910, month: 8,  day: 22, title: "Япония официально аннексировала Корею",       war: None },
        HistEventDef { year: 1910, month: 10, day: 5,  title: "Португальская революция: свержение монархии", war: None },
        HistEventDef { year: 1910, month: 11, day: 20, title: "Началась Мексиканская революция",             war: None },
        HistEventDef { year: 1911, month: 9,  day: 29, title: "Итало-турецкая война за Ливию!",              war: Some((6, 5)) },
        HistEventDef { year: 1911, month: 10, day: 10, title: "Синьхайская революция в Империи Цин",         war: None },
        HistEventDef { year: 1912, month: 10, day: 8,  title: "Балканская война: Балканы против Османов!",   war: Some((15, 5)) },
        HistEventDef { year: 1914, month: 6,  day: 28, title: "Сараевское убийство! Европа на грани войны",  war: None },
        HistEventDef { year: 1914, month: 7,  day: 28, title: "ВЕЛИКАЯ ВОЙНА: Австро-Венгрия против Сербии!",war: Some((2, 15)) },
        HistEventDef { year: 1914, month: 8,  day: 1,  title: "Германия объявила войну Российской империи!", war: Some((1, 0)) },
        HistEventDef { year: 1914, month: 8,  day: 3,  title: "Германия объявила войну Франции!",            war: Some((1, 3)) },
    ]
}
