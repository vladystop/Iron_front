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
    pub terrain: u8, // 0: Plains, 1: Forest, 2: Mountains, 3: Desert, 4: Jungle
}

pub struct Landmass {
    pub region: u8,
    pub poly: &'static [(f32, f32)],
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
        CountryDef { tag: "RUS", name: "Russian Empire",    color: [60, 128, 72],  manpower: 900.0, treasury: 280.0 }, // 0
        CountryDef { tag: "GER", name: "German Empire",     color: [108, 114, 120],manpower: 620.0, treasury: 360.0 }, // 1
        CountryDef { tag: "AUH", name: "Austria-Hungary",   color: [214, 198, 146],manpower: 460.0, treasury: 230.0 }, // 2
        CountryDef { tag: "FRA", name: "French Republic",   color: [66, 112, 196], manpower: 480.0, treasury: 310.0 }, // 3
        CountryDef { tag: "GBR", name: "British Empire",    color: [194, 68, 78],  manpower: 680.0, treasury: 440.0 }, // 4
        CountryDef { tag: "OTT", name: "Ottoman Empire",    color: [134, 166, 102],manpower: 300.0, treasury: 150.0 }, // 5
        CountryDef { tag: "ITA", name: "Kingdom of Italy",  color: [86, 168, 92],  manpower: 310.0, treasury: 190.0 }, // 6
        CountryDef { tag: "USA", name: "United States",     color: [74, 134, 186], manpower: 750.0, treasury: 480.0 }, // 7
        CountryDef { tag: "JAP", name: "Empire of Japan",   color: [208, 96, 84],  manpower: 420.0, treasury: 250.0 }, // 8
        CountryDef { tag: "QNG", name: "Qing Empire",       color: [218, 184, 62], manpower: 1100.0,treasury: 180.0 }, // 9
        CountryDef { tag: "SPA", name: "Kingdom of Spain",  color: [212, 168, 72], manpower: 180.0, treasury: 120.0 }, // 10
        CountryDef { tag: "POR", name: "Portugal",          color: [56, 134, 114], manpower: 120.0, treasury: 100.0 }, // 11
        CountryDef { tag: "BEL", name: "Belgium",           color: [188, 166, 78], manpower: 130.0, treasury: 150.0 }, // 12
        CountryDef { tag: "HOL", name: "Netherlands",       color: [222, 132, 54], manpower: 140.0, treasury: 165.0 }, // 13
        CountryDef { tag: "SWE", name: "Sweden",            color: [78, 146, 198], manpower: 130.0, treasury: 130.0 }, // 14
        CountryDef { tag: "SER", name: "Kingdom of Serbia", color: [152, 92, 132], manpower: 140.0, treasury: 100.0 }, // 15
        CountryDef { tag: "PER", name: "Qajar Persia",      color: [104, 164, 162],manpower: 160.0, treasury: 95.0  }, // 16
        CountryDef { tag: "ETH", name: "Abyssinia",         color: [118, 138, 72], manpower: 150.0, treasury: 80.0  }, // 17
        CountryDef { tag: "MEX", name: "Mexico",            color: [68, 142, 92],  manpower: 210.0, treasury: 120.0 }, // 18
        CountryDef { tag: "BRA", name: "Brazil",            color: [64, 164, 96],  manpower: 290.0, treasury: 155.0 }, // 19
        CountryDef { tag: "ARG", name: "Argentina",         color: [118, 178, 214],manpower: 190.0, treasury: 145.0 }, // 20
        CountryDef { tag: "COL", name: "Andean States",     color: [186, 146, 86], manpower: 170.0, treasury: 110.0 }, // 21
        CountryDef { tag: "SIA", name: "Siam",              color: [118, 108, 178],manpower: 130.0, treasury: 95.0  }, // 22
        CountryDef { tag: "NOR", name: "Norway",            color: [176, 84, 108], manpower: 100.0, treasury: 115.0 }, // 23
    ]
}

// Упрощённые контуры материков и крупных островов (долгота, широта)
pub fn landmasses() -> Vec<Landmass> {
    vec![
        // 0: Северная Америка
        Landmass {
            region: 0,
            poly: &[
                (-166.0, 66.0), (-156.0, 71.0), (-135.0, 69.0), (-110.0, 68.0),
                (-92.0, 64.0), (-78.0, 62.0), (-62.0, 58.0), (-55.0, 50.0),
                (-66.0, 44.0), (-75.0, 36.0), (-81.0, 26.0), (-88.0, 30.0),
                (-97.0, 26.0), (-95.0, 18.0), (-83.0, 10.0), (-79.0, 8.0),
                (-85.0, 10.0), (-94.0, 15.0), (-106.0, 21.0), (-115.0, 30.0),
                (-124.0, 41.0), (-132.0, 54.0), (-148.0, 60.0), (-164.0, 57.0),
            ],
        },
        // 1: Южная Америка
        Landmass {
            region: 1,
            poly: &[
                (-78.0, 9.0), (-70.0, 12.0), (-60.0, 8.0), (-50.0, 1.0),
                (-35.0, -6.0), (-39.0, -18.0), (-48.0, -26.0), (-55.0, -35.0),
                (-65.0, -44.0), (-68.0, -55.0), (-74.0, -52.0), (-72.0, -35.0),
                (-71.0, -18.0), (-81.0, -5.0), (-78.0, 2.0),
            ],
        },
        // 2: Континентальная Европа (до Урала)
        Landmass {
            region: 2,
            poly: &[
                (-9.5, 37.0), (-9.0, 43.0), (-2.0, 43.5), (-4.5, 48.5),
                (2.0, 51.0), (8.0, 54.5), (10.5, 57.5), (5.0, 61.0),
                (14.0, 68.0), (28.0, 71.0), (42.0, 67.0), (59.0, 69.0),
                (60.0, 52.0), (50.0, 46.0), (41.0, 41.5), (36.0, 45.0),
                (29.0, 41.2), (24.0, 38.0), (19.5, 40.0), (16.0, 45.0),
                (15.5, 38.0), (12.0, 41.5), (8.5, 44.3), (3.0, 42.5),
                (-5.5, 36.0),
            ],
        },
        // 3: Британские острова
        Landmass {
            region: 3,
            poly: &[
                (-10.0, 52.0), (-8.0, 55.5), (-5.5, 58.5), (-1.5, 57.5),
                (1.7, 52.5), (-0.5, 50.5), (-5.5, 50.0), (-9.5, 51.5),
            ],
        },
        // 4: Африка
        Landmass {
            region: 4,
            poly: &[
                (-17.0, 15.0), (-12.0, 28.0), (-6.0, 35.5), (10.5, 37.0),
                (20.0, 32.0), (32.5, 31.0), (38.0, 21.0), (43.0, 12.0),
                (51.0, 11.5), (41.0, -2.0), (40.5, -14.0), (33.0, -26.0),
                (20.0, -34.8), (15.0, -26.0), (12.0, -12.0), (9.0, 3.0),
                (-7.0, 5.0), (-16.0, 11.0),
            ],
        },
        // 5: Мадагаскар
        Landmass {
            region: 5,
            poly: &[
                (44.0, -25.0), (47.0, -25.0), (50.0, -15.0), (49.0, -12.0),
                (45.5, -16.0), (43.5, -21.0),
            ],
        },
        // 6: Азия (материковая часть)
        Landmass {
            region: 6,
            poly: &[
                (27.0, 40.5), (41.0, 41.5), (50.0, 46.0), (60.0, 52.0),
                (59.0, 69.0), (90.0, 73.0), (135.0, 71.0), (170.0, 66.0),
                (162.0, 55.0), (141.0, 53.0), (135.0, 43.0), (129.0, 35.0),
                (125.0, 39.0), (121.0, 31.0), (118.0, 23.0), (109.0, 19.0),
                (109.0, 11.0), (103.5, 1.5), (99.0, 8.0), (94.0, 17.0),
                (88.0, 22.0), (80.0, 8.0), (72.0, 20.0), (62.0, 25.0),
                (56.0, 26.0), (59.5, 22.0), (44.0, 12.5), (35.0, 29.0),
                (36.0, 36.5), (27.0, 37.0),
            ],
        },
        // 7: Япония
        Landmass {
            region: 7,
            poly: &[
                (130.0, 31.5), (135.0, 33.5), (141.0, 36.0), (145.0, 43.5),
                (140.5, 44.0), (138.0, 38.0), (131.0, 34.0),
            ],
        },
        // 8: Филиппины и Голландская Ост-Индия (Индонезия)
        Landmass {
            region: 8,
            poly: &[
                (96.0, 5.0), (106.0, -6.5), (126.0, -8.5), (138.0, -5.0),
                (126.0, 15.0), (119.0, 18.5), (117.0, 7.0), (108.0, 2.0),
            ],
        },
        // 9: Австралия
        Landmass {
            region: 9,
            poly: &[
                (114.0, -22.0), (122.0, -17.0), (136.0, -12.0), (143.0, -11.0),
                (153.0, -26.0), (150.0, -37.5), (138.0, -35.5), (124.0, -33.0),
                (115.0, -34.0),
            ],
        },
        // 10: Новая Зеландия
        Landmass {
            region: 10,
            poly: &[
                (167.0, -46.0), (174.0, -41.0), (178.0, -36.5), (173.0, -35.0),
                (170.0, -42.0), (166.5, -45.0),
            ],
        },
    ]
}

pub fn provinces_1910() -> Vec<ProvinceDef> {
    vec![
        // --- Северная Америка (region 0) ---
        ProvinceDef { name: "Alaska",            owner: 7,  lon: -150.0, lat: 64.0,  region: 0, factories: 1, terrain: 2 }, // 0
        ProvinceDef { name: "West Canada",       owner: 4,  lon: -115.0, lat: 56.0,  region: 0, factories: 2, terrain: 1 }, // 1
        ProvinceDef { name: "East Canada",       owner: 4,  lon: -78.0,  lat: 50.0,  region: 0, factories: 4, terrain: 1 }, // 2
        ProvinceDef { name: "California",        owner: 7,  lon: -119.0, lat: 37.0,  region: 0, factories: 4, terrain: 2 }, // 3
        ProvinceDef { name: "Midwest",           owner: 7,  lon: -94.0,  lat: 41.0,  region: 0, factories: 6, terrain: 0 }, // 4
        ProvinceDef { name: "Washington & NY",   owner: 7,  lon: -77.0,  lat: 39.0,  region: 0, factories: 8, terrain: 0 }, // 5
        ProvinceDef { name: "Texas",             owner: 7,  lon: -99.0,  lat: 31.0,  region: 0, factories: 3, terrain: 0 }, // 6
        ProvinceDef { name: "Mexico",            owner: 18, lon: -101.0, lat: 22.0,  region: 0, factories: 3, terrain: 2 }, // 7
        ProvinceDef { name: "Central America",   owner: 18, lon: -87.0,  lat: 14.0,  region: 0, factories: 1, terrain: 4 }, // 8

        // --- Южная Америка (region 1) ---
        ProvinceDef { name: "Colombia",          owner: 21, lon: -72.0,  lat: 5.0,   region: 1, factories: 2, terrain: 4 }, // 9
        ProvinceDef { name: "Peru & Andes",      owner: 21, lon: -74.0,  lat: -12.0, region: 1, factories: 2, terrain: 2 }, // 10
        ProvinceDef { name: "Amazonia",          owner: 19, lon: -58.0,  lat: -6.0,  region: 1, factories: 2, terrain: 4 }, // 11
        ProvinceDef { name: "Rio de Janeiro",    owner: 19, lon: -45.0,  lat: -19.0, region: 1, factories: 4, terrain: 1 }, // 12
        ProvinceDef { name: "Argentina",         owner: 20, lon: -64.0,  lat: -36.0, region: 1, factories: 4, terrain: 0 }, // 13

        // --- Британские острова (region 3) ---
        ProvinceDef { name: "London & Britain",  owner: 4,  lon: -2.0,   lat: 53.5,  region: 3, factories: 9, terrain: 0 }, // 14

        // --- Континентальная Европа (region 2) ---
        ProvinceDef { name: "Portugal",          owner: 11, lon: -8.0,   lat: 39.5,  region: 2, factories: 2, terrain: 0 }, // 15
        ProvinceDef { name: "Spain",             owner: 10, lon: -4.0,   lat: 40.5,  region: 2, factories: 3, terrain: 2 }, // 16
        ProvinceDef { name: "Paris & France",    owner: 3,  lon: 2.5,    lat: 46.8,  region: 2, factories: 8, terrain: 0 }, // 17
        ProvinceDef { name: "Belgium",           owner: 12, lon: 4.5,    lat: 50.6,  region: 2, factories: 4, terrain: 0 }, // 18
        ProvinceDef { name: "Netherlands",       owner: 13, lon: 5.5,    lat: 52.4,  region: 2, factories: 4, terrain: 0 }, // 19
        ProvinceDef { name: "Berlin & Prussia",  owner: 1,  lon: 13.4,   lat: 52.6,  region: 2, factories: 9, terrain: 0 }, // 20
        ProvinceDef { name: "Bavaria & Rhine",   owner: 1,  lon: 9.5,    lat: 49.0,  region: 2, factories: 7, terrain: 1 }, // 21
        ProvinceDef { name: "Norway",            owner: 23, lon: 9.5,    lat: 62.5,  region: 2, factories: 2, terrain: 2 }, // 22
        ProvinceDef { name: "Sweden",            owner: 14, lon: 16.5,   lat: 61.5,  region: 2, factories: 3, terrain: 1 }, // 23
        ProvinceDef { name: "Rome & Italy",      owner: 6,  lon: 12.5,   lat: 42.5,  region: 2, factories: 5, terrain: 2 }, // 24
        ProvinceDef { name: "Vienna & Bohemia",  owner: 2,  lon: 15.8,   lat: 48.2,  region: 2, factories: 6, terrain: 2 }, // 25
        ProvinceDef { name: "Budapest & Bosnia", owner: 2,  lon: 19.2,   lat: 45.8,  region: 2, factories: 4, terrain: 0 }, // 26
        ProvinceDef { name: "Serbia & Balkans",  owner: 15, lon: 21.8,   lat: 42.6,  region: 2, factories: 2, terrain: 2 }, // 27
        ProvinceDef { name: "Constantinople",    owner: 5,  lon: 27.5,   lat: 41.6,  region: 2, factories: 3, terrain: 0 }, // 28
        ProvinceDef { name: "Warsaw (Poland)",   owner: 0,  lon: 21.0,   lat: 52.2,  region: 2, factories: 4, terrain: 0 }, // 29
        ProvinceDef { name: "St. Petersburg",    owner: 0,  lon: 29.5,   lat: 61.5,  region: 2, factories: 6, terrain: 1 }, // 30
        ProvinceDef { name: "Moscow",            owner: 0,  lon: 38.5,   lat: 56.0,  region: 2, factories: 7, terrain: 1 }, // 31
        ProvinceDef { name: "Kyiv & Ukraine",    owner: 0,  lon: 32.0,   lat: 49.0,  region: 2, factories: 5, terrain: 0 }, // 32
        ProvinceDef { name: "Volga & Caucasus",  owner: 0,  lon: 46.0,   lat: 47.0,  region: 2, factories: 4, terrain: 2 }, // 33

        // --- Африка (region 4) ---
        ProvinceDef { name: "Algeria",           owner: 3,  lon: 2.0,    lat: 32.0,  region: 4, factories: 2, terrain: 3 }, // 34
        ProvinceDef { name: "Tripolitania",      owner: 5,  lon: 16.0,   lat: 28.0,  region: 4, factories: 1, terrain: 3 }, // 35
        ProvinceDef { name: "Egypt & Sudan",     owner: 4,  lon: 31.0,   lat: 23.0,  region: 4, factories: 3, terrain: 3 }, // 36
        ProvinceDef { name: "French W. Africa",  owner: 3,  lon: -6.0,   lat: 14.0,  region: 4, factories: 1, terrain: 3 }, // 37
        ProvinceDef { name: "Nigeria",           owner: 4,  lon: 8.5,    lat: 9.5,   region: 4, factories: 2, terrain: 4 }, // 38
        ProvinceDef { name: "Abyssinia",         owner: 17, lon: 39.5,   lat: 9.0,   region: 4, factories: 2, terrain: 2 }, // 39
        ProvinceDef { name: "Belgian Congo",     owner: 12, lon: 23.0,   lat: -2.5,  region: 4, factories: 2, terrain: 4 }, // 40
        ProvinceDef { name: "German E. Africa",  owner: 1,  lon: 35.0,   lat: -6.0,  region: 4, factories: 1, terrain: 1 }, // 41
        ProvinceDef { name: "Angola",            owner: 11, lon: 17.5,   lat: -12.5, region: 4, factories: 1, terrain: 1 }, // 42
        ProvinceDef { name: "Mozambique",        owner: 11, lon: 35.0,   lat: -18.0, region: 4, factories: 1, terrain: 1 }, // 43
        ProvinceDef { name: "German SW Africa",  owner: 1,  lon: 17.0,   lat: -22.5, region: 4, factories: 1, terrain: 3 }, // 44
        ProvinceDef { name: "South Africa",      owner: 4,  lon: 25.0,   lat: -29.0, region: 4, factories: 3, terrain: 0 }, // 45

        // --- Мадагаскар (region 5) ---
        ProvinceDef { name: "Madagascar",        owner: 3,  lon: 46.8,   lat: -19.0, region: 5, factories: 1, terrain: 4 }, // 46

        // --- Азия (region 6) ---
        ProvinceDef { name: "Anatolia",          owner: 5,  lon: 35.0,   lat: 39.0,  region: 6, factories: 3, terrain: 2 }, // 47
        ProvinceDef { name: "Syria & Arabia",    owner: 5,  lon: 43.0,   lat: 26.0,  region: 6, factories: 2, terrain: 3 }, // 48
        ProvinceDef { name: "Persia",            owner: 16, lon: 53.0,   lat: 32.5,  region: 6, factories: 2, terrain: 2 }, // 49
        ProvinceDef { name: "Siberia",           owner: 0,  lon: 82.0,   lat: 61.0,  region: 6, factories: 3, terrain: 1 }, // 50
        ProvinceDef { name: "Turkestan",         owner: 0,  lon: 66.0,   lat: 43.0,  region: 6, factories: 2, terrain: 3 }, // 51
        ProvinceDef { name: "Russian Far East",  owner: 0,  lon: 132.0,  lat: 58.0,  region: 6, factories: 2, terrain: 1 }, // 52
        ProvinceDef { name: "British India",     owner: 4,  lon: 78.0,   lat: 21.0,  region: 6, factories: 6, terrain: 0 }, // 53
        ProvinceDef { name: "Burma & Malaya",    owner: 4,  lon: 97.5,   lat: 15.0,  region: 6, factories: 2, terrain: 4 }, // 54
        ProvinceDef { name: "Xinjiang & Tibet",  owner: 9,  lon: 88.0,   lat: 36.0,  region: 6, factories: 1, terrain: 2 }, // 55
        ProvinceDef { name: "Beijing & Manchuria",owner: 9, lon: 118.0,  lat: 41.0,  region: 6, factories: 4, terrain: 0 }, // 56
        ProvinceDef { name: "Shanghai & Canton", owner: 9,  lon: 113.0,  lat: 26.0,  region: 6, factories: 5, terrain: 0 }, // 57
        ProvinceDef { name: "Siam",              owner: 22, lon: 101.0,  lat: 15.5,  region: 6, factories: 2, terrain: 4 }, // 58
        ProvinceDef { name: "Indochina",         owner: 3,  lon: 106.5,  lat: 16.5,  region: 6, factories: 2, terrain: 4 }, // 59
        ProvinceDef { name: "Korea",             owner: 8,  lon: 127.5,  lat: 37.5,  region: 6, factories: 2, terrain: 2 }, // 60

        // --- Япония (region 7) ---
        ProvinceDef { name: "Tokyo & Japan",     owner: 8,  lon: 138.0,  lat: 36.5,  region: 7, factories: 7, terrain: 2 }, // 61

        // --- Филиппины и Ост-Индия (region 8) ---
        ProvinceDef { name: "Philippines",       owner: 7,  lon: 122.0,  lat: 13.0,  region: 8, factories: 2, terrain: 4 }, // 62
        ProvinceDef { name: "Dutch East Indies", owner: 13, lon: 113.0,  lat: -2.5,  region: 8, factories: 3, terrain: 4 }, // 63

        // --- Австралия и Новая Зеландия (region 9, 10) ---
        ProvinceDef { name: "West Australia",    owner: 4,  lon: 122.0,  lat: -25.0, region: 9, factories: 2, terrain: 3 }, // 64
        ProvinceDef { name: "East Australia",    owner: 4,  lon: 146.0,  lat: -28.0, region: 9, factories: 4, terrain: 0 }, // 65
        ProvinceDef { name: "New Zealand",       owner: 4,  lon: 172.0,  lat: -42.0, region: 10,factories: 2, terrain: 2 }, // 66
    ]
}

// Сухопутные и стратегические морские переправы между провинциями
pub fn province_links() -> Vec<(usize, usize)> {
    vec![
        // Северная Америка
        (0, 1), (1, 2), (1, 3), (1, 4), (2, 4), (2, 5), (3, 4), (3, 6), (4, 5), (4, 6),
        (3, 7), (6, 7), (7, 8), (8, 9),
        // Южная Америка
        (9, 10), (9, 11), (10, 11), (10, 13), (11, 12), (12, 13),
        // Трансатлантика и Северное море
        (2, 14), (5, 14), (14, 17), (14, 19), (14, 22), (12, 37),
        // Европа
        (15, 16), (16, 17), (17, 18), (17, 21), (17, 24), (18, 19), (18, 21),
        (19, 20), (19, 21), (20, 21), (20, 23), (20, 25), (20, 29),
        (21, 24), (21, 25), (22, 23), (23, 30),
        (24, 25), (24, 26), (25, 26), (25, 29), (26, 27), (26, 29), (26, 32),
        (27, 28), (27, 32), (29, 30), (29, 31), (29, 32),
        (30, 31), (31, 32), (31, 33), (32, 33),
        // Средиземное море и выход в Азию/Африку
        (16, 34), (17, 34), (24, 35), (28, 47), (33, 47), (33, 49), (33, 50), (33, 51), (31, 50),
        // Африка
        (34, 35), (34, 37), (35, 36), (35, 38), (36, 39), (36, 40), (36, 41), (36, 48),
        (37, 38), (38, 40), (39, 41), (40, 41), (40, 42), (41, 42), (41, 43),
        (42, 44), (42, 45), (43, 45), (43, 46), (44, 45),
        // Азия
        (47, 48), (47, 49), (48, 49), (49, 51), (49, 53),
        (50, 51), (50, 52), (50, 55), (50, 56), (51, 55), (52, 56), (52, 60), (52, 61),
        (53, 54), (53, 55), (54, 57), (54, 58), (55, 56), (55, 57),
        (56, 57), (56, 60), (57, 59), (58, 59), (60, 61),
        // Тихий и Индийский океаны
        (53, 36), (53, 63), (54, 63), (57, 61), (57, 62), (59, 62), (61, 62),
        (62, 63), (63, 64), (64, 65), (65, 66), (3, 61), (3, 62),
    ]
}

pub fn historical_events() -> Vec<HistEventDef> {
    vec![
        HistEventDef { year: 1910, month: 5,  day: 31, title: "Union of South Africa formed",              war: None },
        HistEventDef { year: 1910, month: 8,  day: 22, title: "Japan formally annexes Korea",              war: None },
        HistEventDef { year: 1910, month: 10, day: 5,  title: "Portuguese Republican Revolution",          war: None },
        HistEventDef { year: 1910, month: 11, day: 20, title: "Mexican Revolution begins",                 war: None },
        HistEventDef { year: 1911, month: 9,  day: 29, title: "Italo-Turkish War erupts over Libya!",      war: Some((6, 5)) },
        HistEventDef { year: 1911, month: 10, day: 10, title: "Xinhai Revolution shakes Qing Empire",      war: None },
                HistEventDef { year: 1912, month: 10, day: 8,  title: "First Balkan War: Serbia vs Ottomans!",     war: Some((15, 5)) },
        HistEventDef { year: 1914, month: 6,  day: 28, title: "Assassination in Sarajevo! Europe on edge", war: None },
        HistEventDef { year: 1914, month: 7,  day: 28, title: "THE GREAT WAR: Austria-Hungary vs Serbia!", war: Some((2, 15)) },
        HistEventDef { year: 1914, month: 8,  day: 1,  title: "Germany declares war on Russian Empire!",   war: Some((1, 0)) },
        HistEventDef { year: 1914, month: 8,  day: 3,  title: "Germany declares war on France!",           war: Some((1, 3)) },
    ]
}

