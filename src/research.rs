use crate::sim::{
    AirDefense, AirEngine, AirWeapon, BattalionKind, DivisionTemplate, ShipArmor, ShipAux,
    ShipEngine, ShipGun, ShipSpec, SupportKind,
};
use macroquad::prelude::*;

pub const TECH_COUNT: usize = 227;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum TechBranch {
    Infantry = 0,
    Support = 1,
    Armor = 2,
    Air = 3,
    Navy = 4,
    Science = 5,
    Industry = 6,
    Artillery = 7,
}

impl TechBranch {
    pub fn all() -> [TechBranch; 8] {
        [
            TechBranch::Infantry,
            TechBranch::Support,
            TechBranch::Armor,
            TechBranch::Artillery,
            TechBranch::Air,
            TechBranch::Navy,
            TechBranch::Science,
            TechBranch::Industry,
        ]
    }

    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(TechBranch::Infantry),
            1 => Some(TechBranch::Support),
            2 => Some(TechBranch::Armor),
            3 => Some(TechBranch::Air),
            4 => Some(TechBranch::Navy),
            5 => Some(TechBranch::Science),
            6 => Some(TechBranch::Industry),
            7 => Some(TechBranch::Artillery),
            _ => None,
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            TechBranch::Infantry => "ПЕХ",
            TechBranch::Support => "ПОДД",
            TechBranch::Armor => "БРОН",
            TechBranch::Artillery => "АРТ",
            TechBranch::Air => "АВИА",
            TechBranch::Navy => "ФЛОТ",
            TechBranch::Science => "НАУ",
            TechBranch::Industry => "ПРОМ",
        }
    }

    pub fn has_modules_subtab(self) -> bool {
        matches!(self, TechBranch::Armor | TechBranch::Air | TechBranch::Navy)
    }

    pub fn subtab_labels(self) -> (&'static str, &'static str) {
        match self {
            TechBranch::Armor => ("АВТО / БТР", "ТАНКИ"),
            _ => ("КОРПУСА", "МОДУЛИ"),
        }
    }

    pub fn rows(self) -> u8 {
        match self {
            TechBranch::Infantry | TechBranch::Armor | TechBranch::Artillery | TechBranch::Science => 3,
            TechBranch::Support | TechBranch::Air | TechBranch::Navy | TechBranch::Industry => 5,
        }
    }

    pub fn cols(self) -> u8 {
        match self {
            TechBranch::Infantry => 8,
            TechBranch::Armor => 7,
            TechBranch::Air | TechBranch::Navy | TechBranch::Science | TechBranch::Industry => 6,
            TechBranch::Support | TechBranch::Artillery => 5,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum TechId {
    // 0: Пехота (0..=15)
    Rifles1890 = 0,
    Rifles1900 = 1,
    Rifles1910 = 2,
    Rifles1918 = 3,
    Smg1936 = 4,
    AssaultRifle1942 = 5,
    Mg1895 = 6,
    Mg1914 = 7,
    Mortars1915 = 8,
    AtRifle1918 = 9,
    Mg1936 = 10,
    Rpg1942 = 11,
    Helmets1915 = 12,
    Mountaineers1914 = 13,
    Marines1918 = 14,
    Paratroopers1936 = 15,

    // 1: Вспомогательные роты (16..=30)
    Eng1895 = 16,
    Eng1914 = 17,
    Eng1936 = 18,
    Recon1900 = 19,
    Recon1916 = 20,
    Recon1936 = 21,
    Hosp1900 = 22,
    Hosp1916 = 23,
    Hosp1938 = 24,
    Log1900 = 25,
    Log1918 = 26,
    Log1936 = 27,
    Sig1905 = 28,
    Sig1918 = 29,
    Sig1938 = 30,

    // 2: Танки, машины и броневики (31..=41)
    ArmCar1904 = 31,
    ArmCar1914 = 32,
    ArmCar1928 = 33,
    Trucks1914 = 34,
    MotorInf1932 = 35,
    MechApc1940 = 36,
    TankRhomb1916 = 37,
    TankLight1918 = 38,
    TankEarlyMed1934 = 39,
    TankMed1939 = 40,
    TankHeavy1942 = 41,

    // 3: Авиация (42..=55)
    Zepp1900 = 42,
    Zepp1914 = 43,
    Fight1909 = 44,
    Fight1918 = 45,
    Fight1936 = 46,
    Fight1942 = 47,
    Cas1915 = 48,
    Cas1936 = 49,
    Cas1942 = 50,
    Bomb1914 = 51,
    Bomb1936 = 52,
    Bomb1942 = 53,
    CargoAir1918 = 54,
    CargoAir1936 = 55,

    // 4: Флот (56..=74)
    Dd1895 = 56,
    Dd1910 = 57,
    Dd1918 = 58,
    Dd1936 = 59,
    Cl1895 = 60,
    Cl1910 = 61,
    Cl1922 = 62,
    Cl1936 = 63,
    Bb1895 = 64,
    Bb1906 = 65,
    Bb1914 = 66,
    Bb1936 = 67,
    Sub1900 = 68,
    Sub1914 = 69,
    Sub1936 = 70,
    Sub1942 = 71,
    Cv1914 = 72,
    Cv1922 = 73,
    Cv1936 = 74,

    // 5: Наука и медицина (75..=84)
    Lightbulb1890 = 75,
    PowerGrid1910 = 76,
    RadioPhys1920 = 77,
    Computers1940 = 78,
    Antiseptics1895 = 79,
    Vaccines1910 = 80,
    Penicillin1938 = 81,
    Explosives1895 = 82,
    Optics1910 = 83,
    SyntheticsChem1936 = 84,

    // 6: Промышленность и ресурсы (85..=101)
    Tools1895 = 85,
    Tools1910 = 86,
    Tools1918 = 87,
    Tools1936 = 88,
    Constr1895 = 89,
    Constr1910 = 90,
    Constr1918 = 91,
    Constr1936 = 92,
    ConcInd1910 = 93,
    ConcInd1936 = 94,
    DispInd1910 = 95,
    DispInd1936 = 96,
    Excav1900 = 97,
    Excav1916 = 98,
    Excav1936 = 99,
    Refinery1914 = 100,
    SynRubber1936 = 101,

    // === Новые межвоенные технологии (102..=164), старые индексы 0..=101 сохранены для совместимости сохранений ===
    // Пехота (+7)
    Smg1924 = 102,
    SemiAuto1931 = 103,
    Lmg1924 = 104,
    HeavyMortar1930 = 105,
    Helmets1926 = 106,
    Stormtroop1924 = 107,
    Jaegers1930 = 108,

    // Поддержка (+10)
    Eng1922 = 109,
    Eng1929 = 110,
    Recon1923 = 111,
    Recon1930 = 112,
    Hosp1924 = 113,
    Hosp1931 = 114,
    Log1924 = 115,
    Log1930 = 116,
    Sig1925 = 117,
    Sig1931 = 118,

    // Бронетехника (+6)
    ArmCar1921 = 119,
    ArmCar1935 = 120,
    Tractor1920 = 121,
    Trucks1926 = 122,
    Tank1923 = 123,
    TankCruiser1928 = 124,

    // Авиация (+10)
    Zepp1922 = 125,
    Zepp1930 = 126,
    Fight1924 = 127,
    Fight1930 = 128,
    Cas1922 = 129,
    Cas1929 = 130,
    Bomb1921 = 131,
    Bomb1928 = 132,
    CargoAir1925 = 133,
    CargoAir1931 = 134,

    // Флот (+9)
    Dd1924 = 135,
    Dd1930 = 136,
    Cl1916 = 137,
    Cl1929 = 138,
    Bb1921 = 139,
    Bb1929 = 140,
    Sub1921 = 141,
    Sub1928 = 142,
    Cv1929 = 143,

    // Наука и медицина (+8)
    VacuumTubes1927 = 144,
    EarlyRadar1934 = 145,
    BloodTransf1917 = 146,
    Vitamins1924 = 147,
    Sulfonamides1931 = 148,
    ChemInd1916 = 149,
    Rangefinder1923 = 150,
    Polymers1930 = 151,

    // Промышленность и ресурсы (+13)
    Tools1924 = 152,
    Tools1930 = 153,
    Constr1924 = 154,
    Constr1930 = 155,
    ConcInd1919 = 156,
    ConcInd1928 = 157,
    DispInd1919 = 158,
    DispInd1928 = 159,
    Excav1912 = 160,
    Excav1923 = 161,
    Excav1929 = 162,
    Cracking1921 = 163,
    Hydrog1928 = 164,

    // === HoI4-стиль: Артиллерия/ПТО/ПВО (модули танков) и модули флота/авиации (165..=208) ===
    // Артиллерия, ПТО и ПВО (165..=177)
    Art1900 = 165,
    Art1914 = 166,
    Art1924 = 167,
    Art1936 = 168,
    Art1942 = 169,
    At1916 = 170,
    At1928 = 171,
    At1936 = 172,
    At1942 = 173,
    Aa1915 = 174,
    Aa1928 = 175,
    Aa1936 = 176,
    Aa1942 = 177,

    // Модули флота (178..=195)
    NavGunLight1900 = 178,
    NavGunMed1906 = 179,
    NavGunHeavy1910 = 180,
    NavGunDual1932 = 181,
    NavTorp1904 = 182,
    NavTorp1918 = 183,
    NavTorp1934 = 184,
    NavAa1916 = 185,
    NavAaDual1936 = 186,
    NavDcharge1916 = 187,
    NavBelt1906 = 188,
    NavArmorHeavy1912 = 189,
    NavBunkers1905 = 190,
    NavMines1910 = 191,
    NavFireCtrl1912 = 192,
    NavSteam1895 = 193,
    NavTurbine1912 = 194,
    NavSuperTurb1930 = 195,

    // Модули авиации (196..=208)
    AirMgSingle1909 = 196,
    AirMgTwin1916 = 197,
    AirCannon1934 = 198,
    AirBombLight1914 = 199,
    AirBombHeavy1922 = 200,
    AirRockets1940 = 201,
    AirEngRotary1909 = 202,
    AirEngInline1916 = 203,
    AirEngTwin1930 = 204,
    AirDefCanvas1909 = 205,
    AirDefArmor1918 = 206,
    AirDefTanks1926 = 207,
    AirDefCam1915 = 208,

    // === Плавные промежуточные ступени и ветвление танков HoI4 (209..=226) ===
    // Флот: промежуточные модули
    NavGun356_1920 = 209,
    NavTorp1912 = 210,
    NavTorp1926 = 211,
    NavAa1923 = 212,
    NavAa1930 = 213,
    NavDcharge1925 = 214,
    NavDcharge1934 = 215,
    NavTurbine1921 = 216,
    NavArmor1926 = 217,
    // Авиация: промежуточные модули
    AirEng200_1923 = 218,
    AirEng400_1938 = 219,
    AirCannon1926 = 220,
    AirBomb1930 = 221,
    AirDefArmor1930 = 222,
    AirDefTanks1918 = 223,
    // Танки: ветвление Лёгкие / Средние / Тяжёлые от Ромб-танка
    TankLight1927 = 224,
    TankLight1936 = 225,
    TankHeavy1933 = 226,
}

const ALL_TECH_IDS: [TechId; TECH_COUNT] = [
    TechId::Rifles1890, TechId::Rifles1900, TechId::Rifles1910, TechId::Rifles1918,
    TechId::Smg1936, TechId::AssaultRifle1942, TechId::Mg1895, TechId::Mg1914,
    TechId::Mortars1915, TechId::AtRifle1918, TechId::Mg1936, TechId::Rpg1942,
    TechId::Helmets1915, TechId::Mountaineers1914, TechId::Marines1918, TechId::Paratroopers1936,
    TechId::Eng1895, TechId::Eng1914, TechId::Eng1936, TechId::Recon1900,
    TechId::Recon1916, TechId::Recon1936, TechId::Hosp1900, TechId::Hosp1916,
    TechId::Hosp1938, TechId::Log1900, TechId::Log1918, TechId::Log1936,
    TechId::Sig1905, TechId::Sig1918, TechId::Sig1938, TechId::ArmCar1904,
    TechId::ArmCar1914, TechId::ArmCar1928, TechId::Trucks1914, TechId::MotorInf1932,
    TechId::MechApc1940, TechId::TankRhomb1916, TechId::TankLight1918, TechId::TankEarlyMed1934,
    TechId::TankMed1939, TechId::TankHeavy1942, TechId::Zepp1900, TechId::Zepp1914,
    TechId::Fight1909, TechId::Fight1918, TechId::Fight1936, TechId::Fight1942,
    TechId::Cas1915, TechId::Cas1936, TechId::Cas1942, TechId::Bomb1914,
    TechId::Bomb1936, TechId::Bomb1942, TechId::CargoAir1918, TechId::CargoAir1936,
    TechId::Dd1895, TechId::Dd1910, TechId::Dd1918, TechId::Dd1936,
    TechId::Cl1895, TechId::Cl1910, TechId::Cl1922, TechId::Cl1936,
    TechId::Bb1895, TechId::Bb1906, TechId::Bb1914, TechId::Bb1936,
    TechId::Sub1900, TechId::Sub1914, TechId::Sub1936, TechId::Sub1942,
    TechId::Cv1914, TechId::Cv1922, TechId::Cv1936, TechId::Lightbulb1890,
    TechId::PowerGrid1910, TechId::RadioPhys1920, TechId::Computers1940, TechId::Antiseptics1895,
    TechId::Vaccines1910, TechId::Penicillin1938, TechId::Explosives1895, TechId::Optics1910,
    TechId::SyntheticsChem1936, TechId::Tools1895, TechId::Tools1910, TechId::Tools1918,
    TechId::Tools1936, TechId::Constr1895, TechId::Constr1910, TechId::Constr1918,
    TechId::Constr1936, TechId::ConcInd1910, TechId::ConcInd1936, TechId::DispInd1910,
    TechId::DispInd1936, TechId::Excav1900, TechId::Excav1916, TechId::Excav1936,
    TechId::Refinery1914, TechId::SynRubber1936, TechId::Smg1924, TechId::SemiAuto1931,
    TechId::Lmg1924, TechId::HeavyMortar1930, TechId::Helmets1926, TechId::Stormtroop1924,
    TechId::Jaegers1930, TechId::Eng1922, TechId::Eng1929, TechId::Recon1923,
    TechId::Recon1930, TechId::Hosp1924, TechId::Hosp1931, TechId::Log1924,
    TechId::Log1930, TechId::Sig1925, TechId::Sig1931, TechId::ArmCar1921,
    TechId::ArmCar1935, TechId::Tractor1920, TechId::Trucks1926, TechId::Tank1923,
    TechId::TankCruiser1928, TechId::Zepp1922, TechId::Zepp1930, TechId::Fight1924,
    TechId::Fight1930, TechId::Cas1922, TechId::Cas1929, TechId::Bomb1921,
    TechId::Bomb1928, TechId::CargoAir1925, TechId::CargoAir1931, TechId::Dd1924,
    TechId::Dd1930, TechId::Cl1916, TechId::Cl1929, TechId::Bb1921,
    TechId::Bb1929, TechId::Sub1921, TechId::Sub1928, TechId::Cv1929,
    TechId::VacuumTubes1927, TechId::EarlyRadar1934, TechId::BloodTransf1917, TechId::Vitamins1924,
    TechId::Sulfonamides1931, TechId::ChemInd1916, TechId::Rangefinder1923, TechId::Polymers1930,
    TechId::Tools1924, TechId::Tools1930, TechId::Constr1924, TechId::Constr1930,
    TechId::ConcInd1919, TechId::ConcInd1928, TechId::DispInd1919, TechId::DispInd1928,
    TechId::Excav1912, TechId::Excav1923, TechId::Excav1929, TechId::Cracking1921,
    TechId::Hydrog1928,
    TechId::Art1900, TechId::Art1914, TechId::Art1924, TechId::Art1936, TechId::Art1942,
    TechId::At1916, TechId::At1928, TechId::At1936, TechId::At1942,
    TechId::Aa1915, TechId::Aa1928, TechId::Aa1936, TechId::Aa1942,
    TechId::NavGunLight1900, TechId::NavGunMed1906, TechId::NavGunHeavy1910, TechId::NavGunDual1932,
    TechId::NavTorp1904, TechId::NavTorp1918, TechId::NavTorp1934,
    TechId::NavAa1916, TechId::NavAaDual1936, TechId::NavDcharge1916,
    TechId::NavBelt1906, TechId::NavArmorHeavy1912, TechId::NavBunkers1905,
    TechId::NavMines1910, TechId::NavFireCtrl1912,
    TechId::NavSteam1895, TechId::NavTurbine1912, TechId::NavSuperTurb1930,
    TechId::AirMgSingle1909, TechId::AirMgTwin1916, TechId::AirCannon1934,
    TechId::AirBombLight1914, TechId::AirBombHeavy1922, TechId::AirRockets1940,
    TechId::AirEngRotary1909, TechId::AirEngInline1916, TechId::AirEngTwin1930,
    TechId::AirDefCanvas1909, TechId::AirDefArmor1918, TechId::AirDefTanks1926, TechId::AirDefCam1915,
    TechId::NavGun356_1920, TechId::NavTorp1912, TechId::NavTorp1926,
    TechId::NavAa1923, TechId::NavAa1930, TechId::NavDcharge1925, TechId::NavDcharge1934,
    TechId::NavTurbine1921, TechId::NavArmor1926,
    TechId::AirEng200_1923, TechId::AirEng400_1938, TechId::AirCannon1926, TechId::AirBomb1930,
    TechId::AirDefArmor1930, TechId::AirDefTanks1918,
    TechId::TankLight1927, TechId::TankLight1936, TechId::TankHeavy1933,
];

impl TechId {
    pub fn from_u8(v: u8) -> Option<Self> {
        ALL_TECH_IDS.get(v as usize).copied()
    }
}

pub struct TechDef {
    pub id: TechId,
    pub branch: TechBranch,
    pub row: u8,
    pub col: u8,
    pub year: i32,
    pub base_days: u16,
    pub prereq: Option<TechId>,
    pub exclusive_with: Option<TechId>,
    pub name: &'static str,
    pub effect_hint: &'static str,
}

const fn td(
    id: TechId,
    branch: TechBranch,
    row: u8,
    col: u8,
    year: i32,
    base_days: u16,
    prereq: Option<TechId>,
    exclusive_with: Option<TechId>,
    name: &'static str,
    effect_hint: &'static str,
) -> TechDef {
    TechDef { id, branch, row, col, year, base_days, prereq, exclusive_with, name, effect_hint }
}

use TechBranch as B;
use TechId as T;

pub const ALL_TECHS: [TechDef; TECH_COUNT] = [
    td(T::Rifles1890,       B::Infantry, 0, 0, 1890,  60, None,                       None, "Винтовки 1890",     "Атк+4% Защ+4%"), // 0
    td(T::Rifles1900,       B::Infantry, 0, 1, 1900,  75, Some(T::Rifles1890),        None, "Винтовки 1900",     "Атк+6% Защ+5%"), // 1
    td(T::Rifles1910,       B::Infantry, 0, 2, 1910,  90, Some(T::Rifles1900),        None, "Винтовки 1910",     "Атк+8% Защ+7%"), // 2
    td(T::Rifles1918,       B::Infantry, 0, 3, 1918, 100, Some(T::Rifles1910),        None, "Стрелковое 1918",   "Атк+10% Защ+8%"), // 3
    td(T::Smg1936,          B::Infantry, 0, 6, 1936, 120, Some(T::SemiAuto1931),      None, "ПП и ранн. авт.",   "Атк+12% Прр+8%"), // 4
    td(T::AssaultRifle1942, B::Infantry, 0, 7, 1942, 135, Some(T::Smg1936),           None, "Автоматы WW2",      "Атк+16% Защ+10% Прр+10%"), // 5
    td(T::Mg1895,           B::Infantry, 1, 0, 1895,  75, None,                       None, "Пулемёт Максима",   "Защ+5% Атк+4%"), // 6
    td(T::Mg1914,           B::Infantry, 1, 1, 1914,  90, Some(T::Mg1895),            None, "Пулемёты 1914",     "Защ+8% Атк+6%"), // 7
    td(T::Mortars1915,      B::Infantry, 1, 2, 1915,  95, Some(T::Mg1914),            None, "Миномёты",          "Атк+6% Прр+6%"), // 8
    td(T::AtRifle1918,      B::Infantry, 1, 3, 1918, 100, Some(T::Mortars1915),       None, "ПТ-ружья 1918",     "Атк+5% Защ+8%"), // 9
    td(T::Mg1936,           B::Infantry, 1, 6, 1936, 115, Some(T::HeavyMortar1930),   None, "Единый пулемёт",    "Защ+10% Атк+8%"), // 10
    td(T::Rpg1942,          B::Infantry, 1, 7, 1942, 130, Some(T::Mg1936),            None, "Гранатомёты WW2",   "Атк+12% Прр+10%"), // 11
    td(T::Helmets1915,      B::Infantry, 2, 0, 1915,  80, None,                       None, "Стальные каски",    "Защ+5% Пот-4%"), // 12
    td(T::Mountaineers1914, B::Infantry, 2, 2, 1914,  95, None,                       None, "Горнострелки",      "Спец.бат. Защ+3% Орг+2"), // 13
    td(T::Marines1918,      B::Infantry, 2, 3, 1918, 105, Some(T::Mountaineers1914),   None, "Морская пехота",    "Спец.бат. Прр+4% Орг+2"), // 14
    td(T::Paratroopers1936, B::Infantry, 2, 6, 1936, 125, Some(T::Jaegers1930),       None, "ВДВ (десант)",      "Спец.бат. Прр+5% Орг+3"), // 15
    td(T::Eng1895,          B::Support, 0, 0, 1895,  70, None,                  None, "Сапёры I",          "Рота сап. Защ+10%"), // 16
    td(T::Eng1914,          B::Support, 0, 1, 1914,  90, Some(T::Eng1895),      None, "Сапёры II",         "Рота сап. Защ+12%"), // 17
    td(T::Eng1936,          B::Support, 0, 4, 1936, 115, Some(T::Eng1929),      None, "Сапёры V",          "Рота сап. Защ+14%"), // 18
    td(T::Recon1900,        B::Support, 1, 0, 1900,  75, None,                  None, "Разведка I",        "Рота разв. Прр+10%"), // 19
    td(T::Recon1916,        B::Support, 1, 1, 1916,  90, Some(T::Recon1900),    None, "Разведка II",       "Рота разв. Прр+12%"), // 20
    td(T::Recon1936,        B::Support, 1, 4, 1936, 115, Some(T::Recon1930),    None, "Разведка V",        "Рота разв. Прр+14%"), // 21
    td(T::Hosp1900,         B::Support, 2, 0, 1900,  75, None,                  None, "Госпиталь I",       "Рота госп. Пот-4%"), // 22
    td(T::Hosp1916,         B::Support, 2, 1, 1916,  90, Some(T::Hosp1900),     None, "Госпиталь II",      "Рота госп. Пот-5%"), // 23
    td(T::Hosp1938,         B::Support, 2, 4, 1938, 120, Some(T::Hosp1931),     None, "Госпиталь V",       "Рота госп. Пот-7%"), // 24
    td(T::Log1900,          B::Support, 3, 0, 1900,  75, None,                  None, "Снабжение I",       "Снабж.+10%"), // 25
    td(T::Log1918,          B::Support, 3, 1, 1918,  90, Some(T::Log1900),      None, "Снабжение II",      "Снабж.+12%"), // 26
    td(T::Log1936,          B::Support, 3, 4, 1936, 115, Some(T::Log1930),      None, "Снабжение V",       "Снабж.+14%"), // 27
    td(T::Sig1905,          B::Support, 4, 0, 1905,  80, None,                  None, "Полевая связь I",   "Восст.орг+8% Коорд+4%"), // 28
    td(T::Sig1918,          B::Support, 4, 1, 1918,  95, Some(T::Sig1905),      None, "Полевая связь II",  "Восст.орг+10% Коорд+4%"), // 29
    td(T::Sig1938,          B::Support, 4, 4, 1938, 120, Some(T::Sig1931),      None, "Полевая связь V",   "Восст.орг+12% Коорд+5%"), // 30
    td(T::ArmCar1904,       B::Armor, 0, 0, 1904,  80, None,                       None, "Броневики I",       "Броня: Атк+10% Прр+10%"), // 31
    td(T::ArmCar1914,       B::Armor, 0, 1, 1914,  95, Some(T::ArmCar1904),        None, "Броневики II",      "Броня: Атк+12% Прр+12%"), // 32
    td(T::ArmCar1928,       B::Armor, 0, 3, 1928, 110, Some(T::ArmCar1921),        None, "Броневики IV",      "Броня: Атк+14% Прр+12%"), // 33
    td(T::Trucks1914,       B::Armor, 1, 0, 1914,  90, None,                       None, "Грузовики 1914",    "Арм: Прр+5% Снабж+5%"), // 34
    td(T::MotorInf1932,     B::Armor, 1, 3, 1932, 115, Some(T::Trucks1926),        None, "Мотопехота 1932",   "Откр.мото Прр+8%"), // 35
    td(T::MechApc1940,      B::Armor, 1, 4, 1940, 130, Some(T::MotorInf1932),      None, "БТР 1940",          "Откр.БТР Атк+10% Прр+10%"), // 36
    td(T::TankRhomb1916,    B::Armor, 6, 0, 1916, 115, None,                       None, "Ромб-танк 1916",    "Базовое шасси (ветви Л/С/Т)"), // 37
    td(T::TankLight1918,    B::Armor, 5, 1, 1918, 115, Some(T::TankRhomb1916),     None, "Лёгкий танк 1918",  "ЛТ I Прр+12% Атк+10%"), // 38
    td(T::TankEarlyMed1934, B::Armor, 6, 3, 1934, 130, Some(T::TankCruiser1928),   None, "Ранн. сред. танк",  "СТ III Прр+14% Атк+12%"), // 39
    td(T::TankMed1939,      B::Armor, 6, 4, 1939, 140, Some(T::TankEarlyMed1934),  None, "Средний танк 1939", "СТ IV Прр+18% Атк+16%"), // 40
    td(T::TankHeavy1942,    B::Armor, 7, 3, 1942, 150, Some(T::TankHeavy1933),     None, "Тяжёлый танк 1942", "ТТ II Прр+22% Атк+18%"), // 41
    td(T::Zepp1900,         B::Air, 0, 0, 1900,  80, None,                       None, "Дирижабль I",      "Бомб+8% Дальн+1"), // 42
    td(T::Zepp1914,         B::Air, 0, 1, 1914,  95, Some(T::Zepp1900),          None, "Дирижабль II",     "Бомб+10% Дальн+1"), // 43
    td(T::Fight1909,        B::Air, 1, 0, 1909,  85, None,                       None, "Биплан 1909",      "Возд.+10%"), // 44
    td(T::Fight1918,        B::Air, 1, 1, 1918, 100, Some(T::Fight1909),         None, "Моноплан 1918",    "Возд.+12%"), // 45
    td(T::Fight1936,        B::Air, 1, 4, 1936, 120, Some(T::Fight1930),         None, "Истребитель 1936", "Возд.+16%"), // 46
    td(T::Fight1942,        B::Air, 1, 5, 1942, 135, Some(T::Fight1936),         None, "Истребитель 1942", "Возд.+20%"), // 47
    td(T::Cas1915,          B::Air, 2, 0, 1915,  95, None,                       None, "Штурмовик 1915",   "Штурм+10%"), // 48
    td(T::Cas1936,          B::Air, 2, 3, 1936, 120, Some(T::Cas1929),           None, "Штурмовик 1936",   "Штурм+16%"), // 49
    td(T::Cas1942,          B::Air, 2, 4, 1942, 135, Some(T::Cas1936),           None, "Штурмовик 1942",   "Штурм+20%"), // 50
    td(T::Bomb1914,         B::Air, 3, 0, 1914,  95, None,                       None, "Бомбардир. 1914",  "Бомб+10%"), // 51
    td(T::Bomb1936,         B::Air, 3, 3, 1936, 120, Some(T::Bomb1928),          None, "Бомбардир. 1936",  "Бомб+14%"), // 52
    td(T::Bomb1942,         B::Air, 3, 4, 1942, 135, Some(T::Bomb1936),          None, "Бомбардир. 1942",  "Бомб+18%"), // 53
    td(T::CargoAir1918,     B::Air, 4, 0, 1918, 100, None,                       None, "Груз. авиа 1918",  "Возд.снабж.+8%"), // 54
    td(T::CargoAir1936,     B::Air, 4, 3, 1936, 120, Some(T::CargoAir1931),      None, "Груз. авиа 1936",  "Возд.снабж.+12%"), // 55
    td(T::Dd1895,           B::Navy, 0, 0, 1895,  75, None,              None, "Эсминец 1895",     "Флот+4%"), // 56
    td(T::Dd1910,           B::Navy, 0, 1, 1910,  90, Some(T::Dd1895),   None, "Эсминец 1910",     "Флот+6%"), // 57
    td(T::Dd1918,           B::Navy, 0, 2, 1918, 100, Some(T::Dd1910),   None, "Эсминец 1918",     "Флот+7%"), // 58
    td(T::Dd1936,           B::Navy, 0, 5, 1936, 120, Some(T::Dd1930),   None, "Эсминец 1936",     "Флот+9%"), // 59
    td(T::Cl1895,           B::Navy, 1, 0, 1895,  80, None,              None, "Бронепал. крейс.", "Флот+5%"), // 60
    td(T::Cl1910,           B::Navy, 1, 1, 1910,  95, Some(T::Cl1895),   None, "Крейсер 1910",     "Флот+6%"), // 61
    td(T::Cl1922,           B::Navy, 1, 3, 1922, 105, Some(T::Cl1916),   None, "Крейсер 1922",     "Флот+8%"), // 62
    td(T::Cl1936,           B::Navy, 1, 5, 1936, 125, Some(T::Cl1929),   None, "Крейсер 1936",     "Флот+10%"), // 63
    td(T::Bb1895,           B::Navy, 2, 0, 1895,  85, None,              None, "Броненосец 1895",  "Флот+6%"), // 64
    td(T::Bb1906,           B::Navy, 2, 1, 1906, 100, Some(T::Bb1895),   None, "Дредноут 1906",    "Флот+9%"), // 65
    td(T::Bb1914,           B::Navy, 2, 2, 1914, 115, Some(T::Bb1906),   None, "Сверхдредноут",    "Флот+11%"), // 66
    td(T::Bb1936,           B::Navy, 2, 5, 1936, 140, Some(T::Bb1929),   None, "Линкор 1936",      "Флот+14%"), // 67
    td(T::Sub1900,          B::Navy, 3, 0, 1900,  85, None,              None, "Подлодка 1900",    "Флот+4% (ПЛ I)"), // 68
    td(T::Sub1914,          B::Navy, 3, 1, 1914, 100, Some(T::Sub1900),  None, "Подлодка 1914",    "Флот+5% (ПЛ II)"), // 69
    td(T::Sub1936,          B::Navy, 3, 4, 1936, 125, Some(T::Sub1928),  None, "Подлодка 1936",    "Флот+7% (ПЛ V)"), // 70
    td(T::Sub1942,          B::Navy, 3, 5, 1942, 140, Some(T::Sub1936),  None, "Подлодка 1942",    "Флот+9% (ПЛ VI)"), // 71
    td(T::Cv1914,           B::Navy, 4, 0, 1914, 110, None,              None, "Гидроавиатрансп.", "Флот+5% (АВ I)"), // 72
    td(T::Cv1922,           B::Navy, 4, 1, 1922, 120, Some(T::Cv1914),   None, "Авианосец 1922",   "Флот+8% (АВ II)"), // 73
    td(T::Cv1936,           B::Navy, 4, 3, 1936, 140, Some(T::Cv1929),   None, "Авианосец 1936",   "Флот+12% (АВ IV)"), // 74
    td(T::Lightbulb1890,      B::Science, 0, 0, 1890,  75, None,                      None, "Лампочка",         "Наука+4%"), // 75
    td(T::PowerGrid1910,      B::Science, 0, 1, 1910,  90, Some(T::Lightbulb1890),    None, "Электросети",      "Наука+5%"), // 76
    td(T::RadioPhys1920,      B::Science, 0, 2, 1920, 105, Some(T::PowerGrid1910),    None, "Радиофизика",      "Наука+5%"), // 77
    td(T::Computers1940,      B::Science, 0, 5, 1940, 130, Some(T::EarlyRadar1934),   None, "Вычислители",      "Наука+8%"), // 78
    td(T::Antiseptics1895,    B::Science, 1, 0, 1895,  75, None,                      None, "Антисептика",      "Пот-4% Нас+3%"), // 79
    td(T::Vaccines1910,       B::Science, 1, 1, 1910,  90, Some(T::Antiseptics1895),  None, "Вакцины",          "Пот-5% Нас+4%"), // 80
    td(T::Penicillin1938,     B::Science, 1, 5, 1938, 125, Some(T::Sulfonamides1931), None, "Пенициллин",       "Пот-10% Нас+10%"), // 81
    td(T::Explosives1895,     B::Science, 2, 0, 1895,  80, None,                      None, "Взрывчатка",       "Арт.атк+8%"), // 82
    td(T::Optics1910,         B::Science, 2, 1, 1910,  95, Some(T::Explosives1895),   None, "Оптика/дальн.",    "Флот+6% Арт+4%"), // 83
    td(T::SyntheticsChem1936, B::Science, 2, 5, 1936, 120, Some(T::Polymers1930),     None, "Синтетика/химия",  "Вып+8% Атк+5%"), // 84
    td(T::Tools1895,     B::Industry, 0, 0, 1895,  80, None,                   None,                 "Станки I",          "Выпуск+5% · Эфф.+8%"), // 85
    td(T::Tools1910,     B::Industry, 0, 1, 1910,  90, Some(T::Tools1895),     None,                 "Станки II",         "Выпуск+6% · Эфф.+10%"), // 86
    td(T::Tools1918,     B::Industry, 0, 2, 1918, 100, Some(T::Tools1910),     None,                 "Станки III",        "Выпуск+7% · Эфф.+12%"), // 87
    td(T::Tools1936,     B::Industry, 0, 5, 1936, 125, Some(T::Tools1930),     None,                 "Станки VI",         "Выпуск+8% · Эфф.+14%"), // 88
    td(T::Constr1895,    B::Industry, 1, 0, 1895,  80, None,                   None,                 "Стройка I",         "Скорость стройки +7%"), // 89
    td(T::Constr1910,    B::Industry, 1, 1, 1910,  90, Some(T::Constr1895),    None,                 "Стройка II",        "Скорость стройки +8%"), // 90
    td(T::Constr1918,    B::Industry, 1, 2, 1918, 100, Some(T::Constr1910),    None,                 "Стройка III",       "Скорость стройки +9%"), // 91
    td(T::Constr1936,    B::Industry, 1, 5, 1936, 125, Some(T::Constr1930),    None,                 "Стройка VI",        "Скорость стройки +10%"), // 92
    td(T::ConcInd1910,   B::Industry, 2, 0, 1910,  95, None,                   Some(T::DispInd1910), "Концентр. пром. I",  "Яч.+1 · Выпуск+7%"), // 93
    td(T::ConcInd1936,   B::Industry, 2, 3, 1936, 125, Some(T::ConcInd1928),   None,                 "Концентр. пром. IV", "Яч.+1 · Выпуск+10%"), // 94
    td(T::DispInd1910,   B::Industry, 2, 4, 1910,  95, None,                   Some(T::ConcInd1910), "Рассред. пром. I",   "Яч.+1 · Вып.+3% · Бомб.защ.+15%"), // 95
    td(T::DispInd1936,   B::Industry, 2, 7, 1936, 125, Some(T::DispInd1928),   None,                 "Рассред. пром. IV",  "Яч.+1 · Вып.+5% · Бомб.защ.+20%"), // 96
    td(T::Excav1900,     B::Industry, 3, 0, 1900,  80, None,                   None,                 "Добыча I",          "Добыча ресурсов +12%"), // 97
    td(T::Excav1916,     B::Industry, 3, 2, 1916,  95, Some(T::Excav1912),     None,                 "Добыча III",        "Добыча ресурсов +15%"), // 98
    td(T::Excav1936,     B::Industry, 3, 5, 1936, 120, Some(T::Excav1929),     None,                 "Добыча VI",         "Добыча ресурсов +18%"), // 99
    td(T::Refinery1914,  B::Industry, 4, 0, 1914, 100, None,                   None,                 "Нефтедобыча и НПЗ", "Открывает НПЗ (нефть)"), // 100
    td(T::SynRubber1936, B::Industry, 4, 3, 1936, 125, Some(T::Hydrog1928),    None,                 "Синтетика и каучук","Открывает синт. каучук"), // 101
    td(T::Smg1924,         B::Infantry, 0, 4, 1924, 105, Some(T::Rifles1918),      None, "Ранние ПП 1924",     "Атк+6% Прр+5%"), // 102
    td(T::SemiAuto1931,    B::Infantry, 0, 5, 1931, 112, Some(T::Smg1924),         None, "Самозарядки 1931",   "Атк+8% Защ+5%"), // 103
    td(T::Lmg1924,         B::Infantry, 1, 4, 1924, 105, Some(T::AtRifle1918),     None, "Ручной пулемёт",     "Защ+7% Атк+5%"), // 104
    td(T::HeavyMortar1930, B::Infantry, 1, 5, 1930, 110, Some(T::Lmg1924),         None, "Тяжёлый миномёт",    "Атк+7% Прр+6%"), // 105
    td(T::Helmets1926,     B::Infantry, 2, 1, 1926,  90, Some(T::Helmets1915),     None, "Каски II 1926",      "Защ+5% Пот-3%"), // 106
    td(T::Stormtroop1924,  B::Infantry, 2, 4, 1924, 110, Some(T::Marines1918),     None, "Штурмовые отряды",   "Спец.бат. Атк+4% Прр+4%"), // 107
    td(T::Jaegers1930,     B::Infantry, 2, 5, 1930, 115, Some(T::Stormtroop1924),  None, "Егеря / рейдеры",    "Спец.бат. Защ+4% Орг+2"), // 108
    td(T::Eng1922,   B::Support, 0, 2, 1922,  95, Some(T::Eng1914),   None, "Сапёры III",        "Рота сап. Защ+9%"), // 109
    td(T::Eng1929,   B::Support, 0, 3, 1929, 105, Some(T::Eng1922),   None, "Сапёры IV",         "Рота сап. Защ+11%"), // 110
    td(T::Recon1923, B::Support, 1, 2, 1923,  95, Some(T::Recon1916), None, "Разведка III",      "Рота разв. Прр+9%"), // 111
    td(T::Recon1930, B::Support, 1, 3, 1930, 105, Some(T::Recon1923), None, "Разведка IV",       "Рота разв. Прр+11%"), // 112
    td(T::Hosp1924,  B::Support, 2, 2, 1924,  95, Some(T::Hosp1916),  None, "Госпиталь III",     "Рота госп. Пот-4%"), // 113
    td(T::Hosp1931,  B::Support, 2, 3, 1931, 105, Some(T::Hosp1924),  None, "Госпиталь IV",      "Рота госп. Пот-5%"), // 114
    td(T::Log1924,   B::Support, 3, 2, 1924,  95, Some(T::Log1918),   None, "Снабжение III",     "Снабж.+9%"), // 115
    td(T::Log1930,   B::Support, 3, 3, 1930, 105, Some(T::Log1924),   None, "Снабжение IV",      "Снабж.+11%"), // 116
    td(T::Sig1925,   B::Support, 4, 2, 1925, 100, Some(T::Sig1918),   None, "Полевая связь III", "Восст.орг+8% Коорд+3%"), // 117
    td(T::Sig1931,   B::Support, 4, 3, 1931, 110, Some(T::Sig1925),   None, "Полевая связь IV",  "Восст.орг+9% Коорд+4%"), // 118
    td(T::ArmCar1921,      B::Armor, 0, 2, 1921, 100, Some(T::ArmCar1914),    None, "Броневики III",    "Броня: Атк+10% Прр+10%"), // 119
    td(T::ArmCar1935,      B::Armor, 0, 4, 1935, 118, Some(T::ArmCar1928),    None, "Броневики V",      "Броня: Атк+14% Прр+12%"), // 120
    td(T::Tractor1920,     B::Armor, 1, 1, 1920,  95, Some(T::Trucks1914),    None, "Арт. тягачи 1920", "Арм: Прр+4% Снабж+4%"), // 121
    td(T::Trucks1926,      B::Armor, 1, 2, 1926, 105, Some(T::Tractor1920),   None, "Грузовики 1926",   "Арм: Прр+5% Снабж+5%"), // 122
    td(T::Tank1923,        B::Armor, 6, 1, 1923, 120, Some(T::TankRhomb1916),  None, "Сред. танк 1923",  "СТ I Прр+10% Атк+8%"), // 123
    td(T::TankCruiser1928, B::Armor, 6, 2, 1928, 125, Some(T::Tank1923),       None, "Крейс. танк 1928", "СТ II Прр+12% Атк+10%"), // 124
    td(T::Zepp1922,     B::Air, 0, 2, 1922, 105, Some(T::Zepp1914),     None, "Дирижабль III",    "Бомб+8% Дальн+1"), // 125
    td(T::Zepp1930,     B::Air, 0, 3, 1930, 115, Some(T::Zepp1922),     None, "Дирижабль IV",     "Бомб+10% Дальн+1"), // 126
    td(T::Fight1924,    B::Air, 1, 2, 1924, 108, Some(T::Fight1918),    None, "Истребитель 1924", "Возд.+12%"), // 127
    td(T::Fight1930,    B::Air, 1, 3, 1930, 114, Some(T::Fight1924),    None, "Истребитель 1930", "Возд.+14%"), // 128
    td(T::Cas1922,      B::Air, 2, 1, 1922, 105, Some(T::Cas1915),      None, "Штурмовик 1922",   "Штурм+10%"), // 129
    td(T::Cas1929,      B::Air, 2, 2, 1929, 112, Some(T::Cas1922),      None, "Штурмовик 1929",   "Штурм+12%"), // 130
    td(T::Bomb1921,     B::Air, 3, 1, 1921, 105, Some(T::Bomb1914),     None, "Бомбардир. 1921",  "Бомб+10%"), // 131
    td(T::Bomb1928,     B::Air, 3, 2, 1928, 112, Some(T::Bomb1921),     None, "Бомбардир. 1928",  "Бомб+12%"), // 132
    td(T::CargoAir1925, B::Air, 4, 1, 1925, 108, Some(T::CargoAir1918), None, "Груз. авиа 1925",  "Возд.снабж.+8%"), // 133
    td(T::CargoAir1931, B::Air, 4, 2, 1931, 114, Some(T::CargoAir1925), None, "Груз. авиа 1931",  "Возд.снабж.+10%"), // 134
    td(T::Dd1924,  B::Navy, 0, 3, 1924, 108, Some(T::Dd1918),  None, "Эсминец 1924",     "Флот+6%"), // 135
    td(T::Dd1930,  B::Navy, 0, 4, 1930, 114, Some(T::Dd1924),  None, "Эсминец 1930",     "Флот+7%"), // 136
    td(T::Cl1916,  B::Navy, 1, 2, 1916, 100, Some(T::Cl1910),  None, "Крейсер 1916",     "Флот+6%"), // 137
    td(T::Cl1929,  B::Navy, 1, 4, 1929, 116, Some(T::Cl1922),  None, "Тяж. крейс. 1929", "Флот+8%"), // 138
    td(T::Bb1921,  B::Navy, 2, 3, 1921, 122, Some(T::Bb1914),  None, "Линкор 1921",      "Флот+9%"), // 139
    td(T::Bb1929,  B::Navy, 2, 4, 1929, 130, Some(T::Bb1921),  None, "Линкор 1929",      "Флот+11%"), // 140
    td(T::Sub1921, B::Navy, 3, 2, 1921, 108, Some(T::Sub1914), None, "Подлодка 1921",    "Флот+5% (ПЛ III)"), // 141
    td(T::Sub1928, B::Navy, 3, 3, 1928, 116, Some(T::Sub1921), None, "Подлодка 1928",    "Флот+6% (ПЛ IV)"), // 142
    td(T::Cv1929,  B::Navy, 4, 2, 1929, 130, Some(T::Cv1922),  None, "Авианосец 1929",   "Флот+10% (АВ III)"), // 143
    td(T::VacuumTubes1927,  B::Science, 0, 3, 1927, 112, Some(T::RadioPhys1920),   None, "Радиолампы",      "Наука+5%"), // 144
    td(T::EarlyRadar1934,   B::Science, 0, 4, 1934, 120, Some(T::VacuumTubes1927), None, "Ранний радар",    "Наука+6% Возд.+4%"), // 145
    td(T::BloodTransf1917,  B::Science, 1, 2, 1917,  95, Some(T::Vaccines1910),    None, "Переливание",     "Пот-5% Нас+4%"), // 146
    td(T::Vitamins1924,     B::Science, 1, 3, 1924, 105, Some(T::BloodTransf1917), None, "Витамины",        "Пот-4% Нас+5%"), // 147
    td(T::Sulfonamides1931, B::Science, 1, 4, 1931, 115, Some(T::Vitamins1924),    None, "Сульфаниламиды",  "Пот-6% Нас+6%"), // 148
    td(T::ChemInd1916,      B::Science, 2, 2, 1916,  98, Some(T::Optics1910),      None, "Химпром",         "Вып+4% Арт.атк+4%"), // 149
    td(T::Rangefinder1923,  B::Science, 2, 3, 1923, 106, Some(T::ChemInd1916),     None, "Дальномеры",      "Флот+6% Арт.атк+4%"), // 150
    td(T::Polymers1930,     B::Science, 2, 4, 1930, 114, Some(T::Rangefinder1923), None, "Полимеры",        "Вып+5% Атк+3%"), // 151
    td(T::Tools1924,    B::Industry, 0, 3, 1924, 108, Some(T::Tools1918),    None, "Станки IV",          "Выпуск+6% · Эфф.+10%"), // 152
    td(T::Tools1930,    B::Industry, 0, 4, 1930, 116, Some(T::Tools1924),    None, "Станки V",           "Выпуск+7% · Эфф.+12%"), // 153
    td(T::Constr1924,   B::Industry, 1, 3, 1924, 108, Some(T::Constr1918),   None, "Стройка IV",         "Скорость стройки +8%"), // 154
    td(T::Constr1930,   B::Industry, 1, 4, 1930, 116, Some(T::Constr1924),   None, "Стройка V",          "Скорость стройки +9%"), // 155
    td(T::ConcInd1919,  B::Industry, 2, 1, 1919, 105, Some(T::ConcInd1910),  None, "Концентр. пром. II", "Выпуск+6%"), // 156
    td(T::ConcInd1928,  B::Industry, 2, 2, 1928, 115, Some(T::ConcInd1919),  None, "Концентр. пром. III","Выпуск+8%"), // 157
    td(T::DispInd1919,  B::Industry, 2, 5, 1919, 105, Some(T::DispInd1910),  None, "Рассред. пром. II",  "Вып.+3% · Бомб.защ.+15%"), // 158
    td(T::DispInd1928,  B::Industry, 2, 6, 1928, 115, Some(T::DispInd1919),  None, "Рассред. пром. III", "Вып.+4% · Бомб.защ.+15%"), // 159
    td(T::Excav1912,    B::Industry, 3, 1, 1912,  88, Some(T::Excav1900),    None, "Добыча II",          "Добыча ресурсов +12%"), // 160
    td(T::Excav1923,    B::Industry, 3, 3, 1923, 104, Some(T::Excav1916),    None, "Добыча IV",          "Добыча ресурсов +15%"), // 161
    td(T::Excav1929,    B::Industry, 3, 4, 1929, 112, Some(T::Excav1923),    None, "Добыча V",           "Добыча ресурсов +16%"), // 162
    td(T::Cracking1921, B::Industry, 4, 1, 1921, 110, Some(T::Refinery1914), None, "Крекинг нефти",      "Улучш. НПЗ (топливо)"), // 163
    td(T::Hydrog1928,   B::Industry, 4, 2, 1928, 118, Some(T::Cracking1921), None, "Гидрогенизация угля","Улучш. НПЗ (синтез)"), // 164
    // --- Артиллерия, ПТО и ПВО (165..=177) — открывают модули для танков ---
    td(T::Art1900, B::Artillery, 0, 0, 1900,  75, None,             None, "Полевая арт. I",   "Арт+8% · Танк: Гаубица I"), // 165
    td(T::Art1914, B::Artillery, 0, 1, 1914,  95, Some(T::Art1900), None, "Гаубица 1914",     "Арт+10% · Танк: Гаубица II"), // 166
    td(T::Art1924, B::Artillery, 0, 2, 1924, 110, Some(T::Art1914), None, "Артиллерия 1924",  "Арт+10% · Танк: Гаубица III"), // 167
    td(T::Art1936, B::Artillery, 0, 3, 1936, 125, Some(T::Art1924), None, "Гаубица 1936",     "Арт+12% · Танк: Орудие СР"), // 168
    td(T::Art1942, B::Artillery, 0, 4, 1942, 140, Some(T::Art1936), None, "Тяж. арт. 1942",   "Арт+14% · Танк: Орудие ТЖ"), // 169
    td(T::At1916,  B::Artillery, 1, 1, 1916,  95, None,             None, "ПТО I (1916)",     "Брон+5% · Танк: ПТ-пушка I"), // 170
    td(T::At1928,  B::Artillery, 1, 2, 1928, 110, Some(T::At1916),  None, "ПТО II (1928)",    "Брон+7% · Танк: ПТ-пушка II"), // 171
    td(T::At1936,  B::Artillery, 1, 3, 1936, 125, Some(T::At1928),  None, "ПТО III (1936)",   "Брон+9% · Танк: ПТ-пушка III"), // 172
    td(T::At1942,  B::Artillery, 1, 4, 1942, 140, Some(T::At1936),  None, "ПТО IV (1942)",    "Брон+12% · Танк: ПТ-пушка IV"), // 173
    td(T::Aa1915,  B::Artillery, 2, 1, 1915,  90, None,             None, "ПВО I (1915)",     "Защ+4% · Танк: ЗСУ I"), // 174
    td(T::Aa1928,  B::Artillery, 2, 2, 1928, 108, Some(T::Aa1915),  None, "ПВО II (1928)",    "Защ+6% · Танк: ЗСУ II"), // 175
    td(T::Aa1936,  B::Artillery, 2, 3, 1936, 122, Some(T::Aa1928),  None, "ПВО III (1936)",   "Защ+8% · Танк: ЗСУ III"), // 176
    td(T::Aa1942,  B::Artillery, 2, 4, 1942, 138, Some(T::Aa1936),  None, "ПВО IV (1942)",    "Защ+10% · Танк: ЗСУ IV"), // 177
    // --- Модули флота (178..=195, ряды 5..=11 — каждый тип строго в своей строке!) ---
    td(T::NavGunLight1900,   B::Navy, 5, 0, 1900,  75, None,                    None, "Батарея 102мм",   "Откр. лёгк. модуль 102мм"), // 178
    td(T::NavGunMed1906,     B::Navy, 5, 1, 1906,  92, Some(T::NavGunLight1900), None, "Батарея 152мм",   "Откр. сред. модуль 152мм"), // 179
    td(T::NavGunHeavy1910,   B::Navy, 5, 2, 1910, 108, Some(T::NavGunMed1906),   None, "Батарея 305мм",   "Откр. тяж. модуль 305мм"), // 180
    td(T::NavGunDual1932,    B::Navy, 5, 4, 1932, 125, Some(T::NavGun356_1920),  None, "Двухбат. 380мм",  "Флот+8% (усил. батарей)"), // 181
    td(T::NavTorp1904,       B::Navy, 6, 0, 1904,  80, None,                    None, "Торпеды I",       "Откр. модуль: Торпеды"), // 182
    td(T::NavTorp1918,       B::Navy, 6, 2, 1918, 100, Some(T::NavTorp1912),     None, "Торпеды III",     "Флот+5% (усил. торпед)"), // 183
    td(T::NavTorp1934,       B::Navy, 6, 4, 1934, 120, Some(T::NavTorp1926),     None, "Торпеды V",       "Флот+7% (кислор. торп.)"), // 184
    td(T::NavAa1916,         B::Navy, 7, 0, 1916,  95, None,                    None, "Кораб. ПВО I",    "Откр. модуль: Зенитки"), // 185
    td(T::NavAaDual1936,     B::Navy, 7, 3, 1936, 120, Some(T::NavAa1930),       None, "Кораб. ПВО IV",   "Флот+6% (усил. ПВО)"), // 186
    td(T::NavDcharge1916,    B::Navy, 8, 0, 1916,  95, None,                    None, "Глуб. бомбы I",   "Откр. модуль: Глуб. бомбы"), // 187
    td(T::NavBelt1906,       B::Navy, 9, 0, 1906,  85, None,                    None, "Крейс. броня",    "Откр. крейс. бронепояс"), // 188
    td(T::NavArmorHeavy1912, B::Navy, 9, 1, 1912, 105, Some(T::NavBelt1906),     None, "Броня 300мм",     "Откр. броня дредноута"), // 189
    td(T::NavBunkers1905,    B::Navy, 10, 0, 1905,  80, None,                   None, "Угол. бункеры",   "Откр. модуль: Бункеры"), // 190
    td(T::NavMines1910,      B::Navy, 10, 1, 1910,  90, None,                   None, "Мин. рельсы",     "Откр. модуль: Мин. рельсы"), // 191
    td(T::NavFireCtrl1912,   B::Navy, 10, 2, 1912, 100, None,                   None, "СУО / дальномер", "Откр. модуль: Дальномер"), // 192
    td(T::NavSteam1895,      B::Navy, 11, 0, 1895,  70, None,                   None, "Паровая I",       "Откр. двиг.: Паровая I"), // 193
    td(T::NavTurbine1912,    B::Navy, 11, 1, 1912,  95, Some(T::NavSteam1895),   None, "Турбина II",      "Откр. двиг.: Турбина II"), // 194
    td(T::NavSuperTurb1930,  B::Navy, 11, 3, 1930, 120, Some(T::NavTurbine1921), None, "Форсаж IV",       "Откр. двиг.: Форсаж III"), // 195
    // --- Модули авиации (196..=208, ряды 5..=10 — каждый тип строго в своей строке!) ---
    td(T::AirMgSingle1909,  B::Air, 5, 0, 1909,  75, None,                      None, "Пулемёт I",      "Откр. пулемёт самолёта"), // 196
    td(T::AirMgTwin1916,    B::Air, 5, 1, 1916,  95, Some(T::AirMgSingle1909),  None, "Спар. пулемёт",  "Откр. спар. пулемёты"), // 197
    td(T::AirCannon1934,    B::Air, 5, 3, 1934, 120, Some(T::AirCannon1926),    None, "Авиапушка 20мм", "Возд.+10% (авиапушка)"), // 198
    td(T::AirBombLight1914, B::Air, 6, 0, 1914,  90, None,                      None, "Лёгкие бомбы",   "Откр. модуль: Лёгк. бомбы"), // 199
    td(T::AirBombHeavy1922, B::Air, 6, 1, 1922, 110, Some(T::AirBombLight1914), None, "Тяж. бомбы",     "Откр. модуль: Тяж. бомбы"), // 200
    td(T::AirRockets1940,   B::Air, 6, 3, 1940, 130, Some(T::AirBomb1930),      None, "Авиаракеты",     "Штурм+12% (ракеты)"), // 201
    td(T::AirEngRotary1909, B::Air, 7, 0, 1909,  75, None,                      None, "Ротат. 80л.с.",  "Откр. двиг.: Ротат. 80"), // 202
    td(T::AirEngInline1916, B::Air, 7, 1, 1916,  95, Some(T::AirEngRotary1909), None, "Рядный 150л.с.", "Откр. двиг.: Рядн. 150"), // 203
    td(T::AirEngTwin1930,   B::Air, 7, 3, 1930, 120, Some(T::AirEng200_1923),   None, "Двойн. 260л.с.", "Откр. двиг.: Двойн. 260"), // 204
    td(T::AirDefCanvas1909, B::Air, 8, 0, 1909,  70, None,                      None, "Полотно",        "Откр. обшивку: Полотно"), // 205
    td(T::AirDefArmor1918,  B::Air, 8, 1, 1918,  95, Some(T::AirDefCanvas1909), None, "Бронеспинка",    "Откр. защиту: Бронеспинка"), // 206
    td(T::AirDefTanks1926,  B::Air, 9, 1, 1926, 108, Some(T::AirDefTanks1918),  None, "Доп. баки",      "Откр. модуль: Доп. баки"), // 207
    td(T::AirDefCam1915,    B::Air, 10, 0, 1915,  90, None,                     None, "Фотокамера",     "Откр. модуль: Фотокамера"), // 208
    // --- Новые промежуточные модули и ветви танков (209..=226) ---
    td(T::NavGun356_1920,   B::Navy, 5, 3, 1920, 116, Some(T::NavGunHeavy1910), None, "Батарея 356мм",  "Флот+6% (усил. батарей)"), // 209
    td(T::NavTorp1912,      B::Navy, 6, 1, 1912,  90, Some(T::NavTorp1904),     None, "Торпеды II",     "Флот+4% (усил. торпед)"), // 210
    td(T::NavTorp1926,      B::Navy, 6, 3, 1926, 110, Some(T::NavTorp1918),     None, "Торпеды IV",     "Флот+5% (усил. торпед)"), // 211
    td(T::NavAa1923,        B::Navy, 7, 1, 1923, 104, Some(T::NavAa1916),       None, "Кораб. ПВО II",  "Флот+4% (усил. ПВО)"), // 212
    td(T::NavAa1930,        B::Navy, 7, 2, 1930, 112, Some(T::NavAa1923),       None, "Кораб. ПВО III", "Флот+5% (усил. ПВО)"), // 213
    td(T::NavDcharge1925,   B::Navy, 8, 1, 1925, 106, Some(T::NavDcharge1916),  None, "Глуб. бомбы II", "Флот+4% (ПЛО)"), // 214
    td(T::NavDcharge1934,   B::Navy, 8, 2, 1934, 116, Some(T::NavDcharge1925),  None, "Глуб. бомбы III","Флот+5% (ПЛО)"), // 215
    td(T::NavTurbine1921,   B::Navy, 11, 2, 1921, 108, Some(T::NavTurbine1912), None, "Турбина III",    "Флот+4% (скорость)"), // 216
    td(T::NavArmor1926,     B::Navy, 9, 2, 1926, 114, Some(T::NavArmorHeavy1912), None, "Броня 350мм",   "Флот+5% (бронезащита)"), // 217
    td(T::AirEng200_1923,   B::Air, 7, 2, 1923, 108, Some(T::AirEngInline1916), None, "Двигатель 200л.с.","Возд.+5% (скорость)"), // 218
    td(T::AirEng400_1938,   B::Air, 7, 4, 1938, 130, Some(T::AirEngTwin1930),   None, "Двигатель 400л.с.","Возд.+8% (скорость)"), // 219
    td(T::AirCannon1926,    B::Air, 5, 2, 1926, 108, Some(T::AirMgTwin1916),    None, "Крупн. пулем.",  "Возд.+6% (вооружение)"), // 220
    td(T::AirBomb1930,      B::Air, 6, 2, 1930, 118, Some(T::AirBombHeavy1922), None, "Бомбы III",      "Штурм+8% (бомбовая)"), // 221
    td(T::AirDefArmor1930,  B::Air, 8, 2, 1930, 112, Some(T::AirDefArmor1918),  None, "Бронекабина",    "Возд.+4% (живучесть)"), // 222
    td(T::AirDefTanks1918,  B::Air, 9, 0, 1918,  88, None,                      None, "Ранн. баки",     "Возд.+3% (дальность)"), // 223
    td(T::TankLight1927,    B::Armor, 5, 2, 1927, 118, Some(T::TankLight1918),  None, "Лёгкий танк 1927","ЛТ II Прр+10% Атк+8%"), // 224
    td(T::TankLight1936,    B::Armor, 5, 3, 1936, 128, Some(T::TankLight1927),  None, "Лёгкий танк 1936","ЛТ III Прр+12% Атк+10%"), // 225
    td(T::TankHeavy1933,    B::Armor, 7, 1, 1933, 132, Some(T::TankRhomb1916),  None, "Тяж. танк 1933", "ТТ I Прр+14% Атк+14%"), // 226
];

pub fn tech_def(id: TechId) -> &'static TechDef {
    &ALL_TECHS[id as usize]
}

pub fn first_tech_in_branch(branch: TechBranch) -> Option<TechId> {
    ALL_TECHS.iter().find(|t| t.branch == branch).map(|t| t.id)
}

pub fn industry_bonus_slots_gain(id: TechId) -> u32 {
    match id {
        T::ConcInd1910 | T::ConcInd1936 | T::DispInd1910 | T::DispInd1936 => 1,
        _ => 0,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ResearchTarget {
    All,
    Branch(TechBranch),
    Tech(TechId),
}

#[derive(Clone, Copy, Debug)]
pub struct ResearchBonus {
    pub target: ResearchTarget,
    pub discount_pct: f32,
    pub aot_reduction_years: f32,
    pub uses_left: u8,
}

#[derive(Clone, Copy, Debug)]
pub struct ResearchSlot {
    pub tech: TechId,
    pub progress: f32,
    pub work_cost: f32,
    pub discount_used: f32,
}

#[derive(Clone, Debug)]
pub struct ResearchState {
    pub max_slots: u8,
    pub unlocked: u128,
    pub unlocked_hi: u128,
    pub slots: Vec<ResearchSlot>,
    pub bonuses: Vec<ResearchBonus>,
}

fn masks_of(list: &[TechId]) -> (u128, u128) {
    let mut lo = 0u128;
    let mut hi = 0u128;
    for &id in list {
        let v = id as u8;
        if v < 128 {
            lo |= 1u128 << v;
        } else {
            hi |= 1u128 << (v - 128);
        }
    }
    (lo, hi)
}

impl ResearchState {
    /// Стартовые технологии и ячейки на 1910 год по историческим категориям из world_1910.rs.
    pub fn init_for_country(cid: usize) -> Self {
        let (max_slots, techs): (u8, &[TechId]) = match cid {
            // Передовые великие державы (4 ячейки, 5-я одним фокусом): ГЕР, ФРА, БРИ, США
            1 | 3 | 4 | 7 => (
                4,
                &[
                    T::Rifles1890, T::Rifles1900, T::Rifles1910, T::Mg1895,
                    T::Eng1895, T::Recon1900, T::Hosp1900, T::Log1900, T::Sig1905,
                    T::ArmCar1904,
                    T::Zepp1900, T::Fight1909,
                    T::Dd1895, T::Dd1910, T::Cl1895, T::Cl1910, T::Bb1895, T::Bb1906, T::Sub1900,
                    T::Lightbulb1890, T::PowerGrid1910, T::Antiseptics1895, T::Vaccines1910,
                    T::Explosives1895, T::Optics1910,
                    T::Tools1895, T::Tools1910, T::Constr1895, T::Constr1910, T::Excav1900,
                    T::Art1900,
                    T::NavGunLight1900, T::NavGunMed1906, T::NavTorp1904, T::NavBelt1906, T::NavBunkers1905, T::NavSteam1895,
                    T::AirMgSingle1909, T::AirEngRotary1909, T::AirDefCanvas1909,
                ],
            ),
            // Догоняющие великие державы (3 ячейки, длинные реформы -> 4 -> 5): РУС, АВВ, ИТА, ЯПО
            0 | 2 | 6 | 8 => (
                3,
                &[
                    T::Rifles1890, T::Rifles1900, T::Mg1895,
                    T::Eng1895, T::Recon1900, T::Hosp1900, T::Log1900,
                    T::ArmCar1904,
                    T::Dd1895, T::Cl1895, T::Bb1895, T::Sub1900,
                    T::Lightbulb1890, T::Antiseptics1895, T::Explosives1895,
                    T::Tools1895, T::Constr1895, T::Excav1900,
                    T::Art1900,
                    T::NavGunLight1900, T::NavGunMed1906, T::NavTorp1904, T::NavBelt1906, T::NavSteam1895,
                    T::AirMgSingle1909, T::AirEngRotary1909, T::AirDefCanvas1909,
                ],
            ),
            // Угасающие великие державы (3 ячейки, долгий путь реформ -> 4 -> 5): ОСМ, ЦИН
            5 | 9 => (
                3,
                &[
                    T::Rifles1890,
                    T::Eng1895,
                    T::Dd1895, T::Bb1895,
                    T::Antiseptics1895,
                    T::Tools1895,
                    T::NavGunLight1900, T::NavSteam1895,
                    T::AirMgSingle1909, T::AirEngRotary1909, T::AirDefCanvas1909,
                ],
            ),
            // Развитые миноры и доминионы (3 ячейки)
            10 | 11 | 12 | 13 | 14 | 19 | 20 | 23 | 26 | 35 | 49 | 50 | 51 | 52 | 53 | 55 => (
                3,
                &[
                    T::Rifles1890, T::Rifles1900, T::Mg1895,
                    T::Eng1895, T::Recon1900,
                    T::Dd1895, T::Cl1895,
                    T::Lightbulb1890, T::Antiseptics1895,
                    T::Tools1895, T::Constr1895,
                    T::NavGunLight1900, T::NavSteam1895,
                    T::AirMgSingle1909, T::AirEngRotary1909, T::AirDefCanvas1909,
                ],
            ),
            // Балканские миноры, Мексика и Ост-Индия (2 ячейки, винтовки 1900)
            15 | 18 | 39 | 40 | 41 | 59 => (
                2,
                &[
                    T::Rifles1890, T::Rifles1900, T::Eng1895, T::Antiseptics1895, T::Tools1895,
                    T::NavGunLight1900, T::NavSteam1895,
                    T::AirMgSingle1909, T::AirEngRotary1909, T::AirDefCanvas1909,
                ],
            ),
            // Остальные миноры и протектораты (2 ячейки, уровень 1890)
            _ => (
                2,
                &[
                    T::Rifles1890, T::Antiseptics1895,
                    T::NavGunLight1900, T::NavSteam1895,
                    T::AirMgSingle1909, T::AirEngRotary1909, T::AirDefCanvas1909,
                ],
            ),
        };

        let (unlocked, unlocked_hi) = masks_of(techs);
        Self {
            max_slots,
            unlocked,
            unlocked_hi,
            slots: Vec::new(),
            bonuses: Vec::new(),
        }
    }

    #[inline]
    pub fn has(&self, id: TechId) -> bool {
        let v = id as u8;
        if v < 128 {
            (self.unlocked & (1u128 << v)) != 0
        } else {
            (self.unlocked_hi & (1u128 << (v - 128))) != 0
        }
    }

    #[inline]
    fn set_unlocked(&mut self, id: TechId) {
        let v = id as u8;
        if v < 128 {
            self.unlocked |= 1u128 << v;
        } else {
            self.unlocked_hi |= 1u128 << (v - 128);
        }
    }

    #[inline]
    pub fn is_researching(&self, id: TechId) -> bool {
        self.slots.iter().any(|s| s.tech == id)
    }

    #[inline]
    pub fn has_or_researching(&self, id: TechId) -> bool {
        self.has(id) || self.is_researching(id)
    }

    #[inline]
    pub fn free_slots(&self) -> usize {
        (self.max_slots as usize).saturating_sub(self.slots.len())
    }

    pub fn is_blocked_by_exclusive(&self, id: TechId) -> bool {
        let mut cur = Some(id);
        let mut steps = 0;
        while let Some(tid) = cur {
            let d = tech_def(tid);
            if let Some(ex) = d.exclusive_with {
                if self.has_or_researching(ex) {
                    return true;
                }
            }
            cur = d.prereq;
            steps += 1;
            if steps > 8 {
                break;
            }
        }
        false
    }

    pub fn prereq_ok(&self, id: TechId) -> bool {
        tech_def(id).prereq.map(|p| self.has(p)).unwrap_or(true)
    }

    pub fn can_research(&self, id: TechId) -> bool {
        !self.has(id)
            && !self.is_researching(id)
            && self.free_slots() > 0
            && self.prereq_ok(id)
            && !self.is_blocked_by_exclusive(id)
    }

    pub fn best_bonus_index(&self, id: TechId) -> Option<usize> {
        let br = tech_def(id).branch;
        let mut best: Option<(usize, u8, f32, f32)> = None;
        for (i, b) in self.bonuses.iter().enumerate() {
            if b.uses_left == 0 {
                continue;
            }
            let prio = match b.target {
                ResearchTarget::Tech(t) if t == id => 3u8,
                ResearchTarget::Branch(tb) if tb == br => 2,
                ResearchTarget::All => 1,
                _ => continue,
            };
            let better = match best {
                None => true,
                Some((_, bp, bd, ba)) => {
                    prio > bp
                        || (prio == bp && b.discount_pct > bd)
                        || (prio == bp && (b.discount_pct - bd).abs() < 1e-4 && b.aot_reduction_years > ba)
                }
            };
            if better {
                best = Some((i, prio, b.discount_pct, b.aot_reduction_years));
            }
        }
        best.map(|x| x.0)
    }

    /// Возвращает (work_cost, aot_mult, discount_pct, est_days).
    pub fn estimate_cost(&self, id: TechId, current_year: i32) -> (f32, f32, f32, f32) {
        let d = tech_def(id);
        let (disc, aot_red) = if let Some(bi) = self.best_bonus_index(id) {
            let b = self.bonuses[bi];
            (b.discount_pct.clamp(0.0, 0.75), b.aot_reduction_years.max(0.0))
        } else {
            (0.0, 0.0)
        };
        let ahead_eff = ((d.year - current_year) as f32 - aot_red).max(0.0);
        let aot_mult = 1.0 + 1.5 * ahead_eff;
        let work_cost = (d.base_days as f32 * aot_mult * (1.0 - disc)).max(10.0);
        let step = (1.0 + self.research_speed_bonus()).max(0.1);
        let est_days = (work_cost / step).ceil().max(1.0);
        (work_cost, aot_mult, disc, est_days)
    }

    pub fn start(&mut self, id: TechId, current_year: i32) -> bool {
        if !self.can_research(id) {
            return false;
        }
        let (work_cost, _aot, disc, _days) = self.estimate_cost(id, current_year);
        if let Some(bi) = self.best_bonus_index(id) {
            self.bonuses[bi].uses_left = self.bonuses[bi].uses_left.saturating_sub(1);
            if self.bonuses[bi].uses_left == 0 {
                self.bonuses.remove(bi);
            }
        }
        self.slots.push(ResearchSlot {
            tech: id,
            progress: 0.0,
            work_cost,
            discount_used: disc,
        });
        true
    }

    pub fn cancel(&mut self, id: TechId) -> bool {
        let before = self.slots.len();
        self.slots.retain(|s| s.tech != id);
        self.slots.len() < before
    }

    pub fn add_bonus(&mut self, bonus: ResearchBonus) {
        if bonus.uses_left > 0 {
            self.bonuses.push(bonus);
        }
    }

    pub fn grant_slot(&mut self) -> bool {
        if self.max_slots >= 5 {
            return false;
        }
        self.max_slots += 1;
        true
    }

    pub fn tick_day(&mut self) -> Vec<TechId> {
        if self.slots.is_empty() {
            return Vec::new();
        }
        let step = (1.0 + self.research_speed_bonus()).max(0.1);
        let mut completed = Vec::new();
        for s in &mut self.slots {
            s.progress += step;
            if s.progress >= s.work_cost {
                completed.push(s.tech);
            }
        }
        if !completed.is_empty() {
            for &tid in &completed {
                self.set_unlocked(tid);
            }
            self.slots.retain(|s| !completed.contains(&s.tech));
        }
        completed
    }

    // ===== ИГРОВЫЕ МОДИФИКАТОРЫ (сбалансированы под 165 технологий) =====
    pub fn research_speed_bonus(&self) -> f32 {
        let mut b = 0.0f32;
        for (t, v) in [
            (T::Lightbulb1890, 0.04), (T::PowerGrid1910, 0.05), (T::RadioPhys1920, 0.05),
            (T::VacuumTubes1927, 0.05), (T::EarlyRadar1934, 0.06), (T::Computers1940, 0.08),
        ] {
            if self.has(t) { b += v; }
        }
        b
    }

    pub fn inf_attack_mult(&self) -> f32 {
        let mut m = 1.0f32;
        for (t, v) in [
            (T::Rifles1890, 0.04), (T::Rifles1900, 0.06), (T::Rifles1910, 0.08),
            (T::Rifles1918, 0.10), (T::Smg1924, 0.06), (T::SemiAuto1931, 0.08),
            (T::Smg1936, 0.12), (T::AssaultRifle1942, 0.16),
            (T::Mg1895, 0.04), (T::Mg1914, 0.06), (T::Mortars1915, 0.06),
            (T::AtRifle1918, 0.05), (T::Lmg1924, 0.05), (T::HeavyMortar1930, 0.07),
            (T::Mg1936, 0.08), (T::Rpg1942, 0.12),
            (T::Stormtroop1924, 0.04), (T::Polymers1930, 0.03), (T::SyntheticsChem1936, 0.05),
        ] {
            if self.has(t) { m += v; }
        }
        m
    }

    pub fn inf_defense_mult(&self) -> f32 {
        let mut m = 1.0f32;
        for (t, v) in [
            (T::Rifles1890, 0.04), (T::Rifles1900, 0.05), (T::Rifles1910, 0.07),
            (T::Rifles1918, 0.08), (T::SemiAuto1931, 0.05), (T::AssaultRifle1942, 0.10),
            (T::Mg1895, 0.05), (T::Mg1914, 0.08), (T::AtRifle1918, 0.08),
            (T::Lmg1924, 0.07), (T::Mg1936, 0.10),
            (T::Helmets1915, 0.05), (T::Helmets1926, 0.05),
            (T::Mountaineers1914, 0.03), (T::Jaegers1930, 0.04),
            // ПВО прикрывает войска и открывает ЗСУ-модули для танков
            (T::Aa1915, 0.04), (T::Aa1928, 0.06), (T::Aa1936, 0.08), (T::Aa1942, 0.10),
        ] {
            if self.has(t) { m += v; }
        }
        m
    }

    pub fn inf_breakthrough_mult(&self) -> f32 {
        let mut m = 1.0f32;
        for (t, v) in [
            (T::Smg1924, 0.05), (T::Smg1936, 0.08), (T::AssaultRifle1942, 0.10),
            (T::Mortars1915, 0.06), (T::HeavyMortar1930, 0.06), (T::Rpg1942, 0.10),
            (T::Marines1918, 0.04), (T::Stormtroop1924, 0.04), (T::Paratroopers1936, 0.05),
        ] {
            if self.has(t) { m += v; }
        }
        m
    }

    pub fn artillery_bonus_mult(&self) -> f32 {
        let mut m = 1.0f32;
        if self.has(T::Explosives1895) { m += 0.08; }
        if self.has(T::Optics1910) { m += 0.04; }
        if self.has(T::ChemInd1916) { m += 0.04; }
        if self.has(T::Rangefinder1923) { m += 0.04; }
        for (t, v) in [
            (T::Art1900, 0.08), (T::Art1914, 0.10), (T::Art1924, 0.10),
            (T::Art1936, 0.12), (T::Art1942, 0.14),
        ] {
            if self.has(t) { m += v; }
        }
        m
    }

    pub fn armor_attack_mult(&self) -> f32 {
        let mut m = 1.0f32;
        for (t, v) in [
            (T::ArmCar1904, 0.10), (T::ArmCar1914, 0.12), (T::ArmCar1921, 0.10),
            (T::ArmCar1928, 0.14), (T::ArmCar1935, 0.14),
            (T::MechApc1940, 0.10),
            (T::TankRhomb1916, 0.08), (T::TankLight1918, 0.10),
            (T::TankLight1927, 0.08), (T::TankLight1936, 0.10),
            (T::Tank1923, 0.08), (T::TankCruiser1928, 0.10),
            (T::TankEarlyMed1934, 0.12), (T::TankMed1939, 0.16),
            (T::TankHeavy1933, 0.14), (T::TankHeavy1942, 0.18),
            // Модули орудий из ветки Артиллерии / ПТО
            (T::Art1914, 0.04), (T::Art1924, 0.05), (T::Art1936, 0.06), (T::Art1942, 0.08),
            (T::At1916, 0.05), (T::At1928, 0.07), (T::At1936, 0.09), (T::At1942, 0.12),
        ] {
            if self.has(t) { m += v; }
        }
        m
    }

    pub fn armor_breakthrough_mult(&self) -> f32 {
        let mut m = 1.0f32;
        for (t, v) in [
            (T::ArmCar1904, 0.10), (T::ArmCar1914, 0.12), (T::ArmCar1921, 0.10),
            (T::ArmCar1928, 0.12), (T::ArmCar1935, 0.12),
            (T::Trucks1914, 0.05), (T::Tractor1920, 0.04), (T::Trucks1926, 0.05),
            (T::MotorInf1932, 0.08), (T::MechApc1940, 0.10),
            (T::TankRhomb1916, 0.12), (T::TankLight1918, 0.12),
            (T::TankLight1927, 0.10), (T::TankLight1936, 0.12),
            (T::Tank1923, 0.10), (T::TankCruiser1928, 0.12),
            (T::TankEarlyMed1934, 0.14), (T::TankMed1939, 0.18),
            (T::TankHeavy1933, 0.14), (T::TankHeavy1942, 0.22),
        ] {
            if self.has(t) { m += v; }
        }
        m
    }

    pub fn support_eng_bonus(&self) -> f32 {
        let mut b = 0.0f32;
        for (t, v) in [
            (T::Eng1895, 0.10), (T::Eng1914, 0.12), (T::Eng1922, 0.09),
            (T::Eng1929, 0.11), (T::Eng1936, 0.14),
        ] {
            if self.has(t) { b += v; }
        }
        b
    }

    pub fn support_recon_bonus(&self) -> f32 {
        let mut b = 0.0f32;
        for (t, v) in [
            (T::Recon1900, 0.10), (T::Recon1916, 0.12), (T::Recon1923, 0.09),
            (T::Recon1930, 0.11), (T::Recon1936, 0.14),
        ] {
            if self.has(t) { b += v; }
        }
        b
    }

    pub fn support_hosp_save(&self) -> f32 {
        let mut s = 0.0f32;
        for (t, v) in [
            (T::Hosp1900, 0.04), (T::Hosp1916, 0.05), (T::Hosp1924, 0.04),
            (T::Hosp1931, 0.05), (T::Hosp1938, 0.07),
        ] {
            if self.has(t) { s += v; }
        }
        s
    }

    pub fn support_log_bonus(&self) -> f32 {
        let mut b = 0.0f32;
        for (t, v) in [
            (T::Log1900, 0.10), (T::Log1918, 0.12), (T::Log1924, 0.09),
            (T::Log1930, 0.11), (T::Log1936, 0.14),
            (T::Trucks1914, 0.05), (T::Tractor1920, 0.04), (T::Trucks1926, 0.05),
        ] {
            if self.has(t) { b += v; }
        }
        b
    }

    pub fn signal_org_regen_mult(&self) -> f32 {
        let mut m = 1.0f32;
        for (t, v) in [
            (T::Sig1905, 0.08), (T::Sig1918, 0.10), (T::Sig1925, 0.08),
            (T::Sig1931, 0.09), (T::Sig1938, 0.12),
        ] {
            if self.has(t) { m += v; }
        }
        m
    }

    pub fn signal_coord_bonus(&self) -> f32 {
        let mut b = 0.0f32;
        for (t, v) in [
            (T::Sig1905, 0.04), (T::Sig1918, 0.04), (T::Sig1925, 0.03),
            (T::Sig1931, 0.04), (T::Sig1938, 0.05),
        ] {
            if self.has(t) { b += v; }
        }
        b
    }

    pub fn max_org_bonus(&self) -> f32 {
        let mut o = 0.0f32;
        if self.has(T::Mountaineers1914) { o += 2.0; }
        if self.has(T::Marines1918) { o += 2.0; }
        if self.has(T::Jaegers1930) { o += 2.0; }
        if self.has(T::Paratroopers1936) { o += 3.0; }
        o
    }

    pub fn medicine_loss_save(&self) -> f32 {
        let mut s = 0.0f32;
        for (t, v) in [
            (T::Helmets1915, 0.04), (T::Helmets1926, 0.03),
            (T::Antiseptics1895, 0.04), (T::Vaccines1910, 0.05),
            (T::BloodTransf1917, 0.05), (T::Vitamins1924, 0.04),
            (T::Sulfonamides1931, 0.06), (T::Penicillin1938, 0.10),
        ] {
            if self.has(t) { s += v; }
        }
        s
    }

    pub fn manpower_growth_mult(&self) -> f32 {
        let mut m = 1.0f32;
        for (t, v) in [
            (T::Antiseptics1895, 0.03), (T::Vaccines1910, 0.04),
            (T::BloodTransf1917, 0.04), (T::Vitamins1924, 0.05),
            (T::Sulfonamides1931, 0.06), (T::Penicillin1938, 0.10),
        ] {
            if self.has(t) { m += v; }
        }
        m
    }

    /// Возвращает (atk_mult, def_mult, brk_mult, sup_save_bonus, hp_loss_mult) для конкретного шаблона дивизии.
    pub fn div_combat_mults(&self, tpl: &DivisionTemplate) -> (f32, f32, f32, f32, f32) {
        let mut inf_n = 0u32;
        let mut art_n = 0u32;
        let mut arm_n = 0u32;
        for b in tpl.grid.iter().flatten() {
            match b {
                BattalionKind::Infantry | BattalionKind::Cavalry => inf_n += 1,
                BattalionKind::Artillery => art_n += 1,
                BattalionKind::ArmoredCar => arm_n += 1,
            }
        }
        let tot = (inf_n + art_n + arm_n).max(1) as f32;
        let sig = self.signal_coord_bonus();
        let mut atk = (inf_n as f32 * self.inf_attack_mult()
            + art_n as f32 * self.artillery_bonus_mult()
            + arm_n as f32 * self.armor_attack_mult())
            / tot
            + sig;
        let mut def = self.inf_defense_mult() + sig;
        let mut brk = (self.inf_breakthrough_mult() * (inf_n + art_n) as f32
            + self.armor_breakthrough_mult() * arm_n as f32)
            / tot;
        let mut loss_save = self.medicine_loss_save();
        let mut sup_bonus = self.cargo_air_supply_save();

        for s in tpl.support.iter().flatten() {
            match s {
                SupportKind::Engineers => def += self.support_eng_bonus(),
                SupportKind::Recon => brk += self.support_recon_bonus(),
                SupportKind::FieldHospital => loss_save += self.support_hosp_save(),
                SupportKind::Logistics => sup_bonus += self.support_log_bonus(),
            }
        }
        if tpl.grid.iter().any(|b| b.is_some()) {
            atk = atk.max(0.5);
        }
        (atk, def.max(0.5), brk.max(0.5), sup_bonus.min(0.65), (1.0 - loss_save).clamp(0.42, 1.0))
    }

    pub fn air_attack_mult(&self) -> f32 {
        let mut m = 1.0f32;
        for (t, v) in [
            (T::Fight1909, 0.10), (T::Fight1918, 0.12), (T::Fight1924, 0.12),
            (T::Fight1930, 0.14), (T::Fight1936, 0.16), (T::Fight1942, 0.20),
            (T::EarlyRadar1934, 0.04), (T::AirCannon1926, 0.06), (T::AirCannon1934, 0.10),
            (T::AirEng200_1923, 0.05), (T::AirEng400_1938, 0.08),
            (T::AirDefArmor1930, 0.04), (T::AirDefTanks1918, 0.03),
        ] {
            if self.has(t) { m += v; }
        }
        m
    }

    pub fn air_ground_attack_mult(&self) -> f32 {
        let mut m = 1.0f32;
        for (t, v) in [
            (T::Zepp1900, 0.08), (T::Zepp1914, 0.10), (T::Zepp1922, 0.08), (T::Zepp1930, 0.10),
            (T::Cas1915, 0.10), (T::Cas1922, 0.10), (T::Cas1929, 0.12), (T::Cas1936, 0.16), (T::Cas1942, 0.20),
            (T::Bomb1914, 0.10), (T::Bomb1921, 0.10), (T::Bomb1928, 0.12), (T::Bomb1936, 0.14), (T::Bomb1942, 0.18),
            (T::AirBomb1930, 0.08), (T::AirRockets1940, 0.12),
        ] {
            if self.has(t) { m += v; }
        }
        m
    }

    pub fn cargo_air_supply_save(&self) -> f32 {
        let mut s = 0.0f32;
        for (t, v) in [
            (T::CargoAir1918, 0.08), (T::CargoAir1925, 0.08),
            (T::CargoAir1931, 0.10), (T::CargoAir1936, 0.12),
        ] {
            if self.has(t) { s += v; }
        }
        s
    }

    pub fn naval_power_mult(&self) -> f32 {
        let mut m = 1.0f32;
        for (t, v) in [
            (T::Dd1895, 0.04), (T::Dd1910, 0.06), (T::Dd1918, 0.07), (T::Dd1924, 0.06), (T::Dd1930, 0.07), (T::Dd1936, 0.09),
            (T::Cl1895, 0.05), (T::Cl1910, 0.06), (T::Cl1916, 0.06), (T::Cl1922, 0.08), (T::Cl1929, 0.08), (T::Cl1936, 0.10),
            (T::Bb1895, 0.06), (T::Bb1906, 0.09), (T::Bb1914, 0.11), (T::Bb1921, 0.09), (T::Bb1929, 0.11), (T::Bb1936, 0.14),
            (T::Sub1900, 0.04), (T::Sub1914, 0.05), (T::Sub1921, 0.05), (T::Sub1928, 0.06), (T::Sub1936, 0.07), (T::Sub1942, 0.09),
            (T::Cv1914, 0.05), (T::Cv1922, 0.08), (T::Cv1929, 0.10), (T::Cv1936, 0.12),
            (T::Optics1910, 0.06), (T::Rangefinder1923, 0.06),
            // Улучшения корабельных модулей (батареи, торпеды, ПВО, ПЛО, броня, турбины)
            (T::NavGun356_1920, 0.06), (T::NavGunDual1932, 0.08),
            (T::NavTorp1912, 0.04), (T::NavTorp1918, 0.05), (T::NavTorp1926, 0.05), (T::NavTorp1934, 0.07),
            (T::NavAa1923, 0.04), (T::NavAa1930, 0.05), (T::NavAaDual1936, 0.06),
            (T::NavDcharge1925, 0.04), (T::NavDcharge1934, 0.05),
            (T::NavTurbine1921, 0.04), (T::NavArmor1926, 0.05),
        ] {
            if self.has(t) { m += v; }
        }
        m
    }

    // ===== ДОСТУПНОСТЬ МОДУЛЕЙ КОРАБЛЕЙ, САМОЛЁТОВ И ТАНКОВ (HoI4) =====
    pub fn is_ship_gun_unlocked(&self, gun: ShipGun) -> bool {
        match gun {
            ShipGun::Light102 => self.has(T::NavGunLight1900),
            ShipGun::Medium152 => self.has(T::NavGunMed1906),
            ShipGun::Heavy305 => self.has(T::NavGunHeavy1910),
        }
    }

    pub fn is_ship_aux_unlocked(&self, aux: ShipAux) -> bool {
        match aux {
            ShipAux::None => true,
            ShipAux::Torpedoes => self.has(T::NavTorp1904),
            ShipAux::AntiAir => self.has(T::NavAa1916),
            ShipAux::DepthCharges => self.has(T::NavDcharge1916),
        }
    }

    pub fn is_ship_armor_unlocked(&self, armor: ShipArmor) -> bool {
        match armor {
            ShipArmor::Unarmored => true,
            ShipArmor::CruiserBelt => self.has(T::NavBelt1906),
            ShipArmor::DreadnoughtBelt => self.has(T::NavArmorHeavy1912),
        }
    }

    pub fn is_ship_engine_unlocked(&self, engine: ShipEngine) -> bool {
        match engine {
            ShipEngine::SteamI => self.has(T::NavSteam1895),
            ShipEngine::TurbineII => self.has(T::NavTurbine1912),
            ShipEngine::SuperTurbineIII => self.has(T::NavSuperTurb1930),
        }
    }

    pub fn is_ship_spec_unlocked(&self, spec: ShipSpec) -> bool {
        match spec {
            ShipSpec::None => true,
            ShipSpec::FireControl => self.has(T::NavFireCtrl1912),
            ShipSpec::CoalBunkers => self.has(T::NavBunkers1905),
            ShipSpec::MineRails => self.has(T::NavMines1910),
        }
    }

    pub fn ship_module_unlocked_count(&self, slot: u8) -> (usize, usize) {
        match slot {
            0 => (3, 3),
            1 => (
                [ShipGun::Light102, ShipGun::Medium152, ShipGun::Heavy305]
                    .into_iter()
                    .filter(|&g| self.is_ship_gun_unlocked(g))
                    .count(),
                3,
            ),
            2 => (
                [ShipAux::None, ShipAux::Torpedoes, ShipAux::AntiAir, ShipAux::DepthCharges]
                    .into_iter()
                    .filter(|&a| self.is_ship_aux_unlocked(a))
                    .count(),
                4,
            ),
            3 => (
                [ShipArmor::Unarmored, ShipArmor::CruiserBelt, ShipArmor::DreadnoughtBelt]
                    .into_iter()
                    .filter(|&a| self.is_ship_armor_unlocked(a))
                    .count(),
                3,
            ),
            4 => (
                [ShipEngine::SteamI, ShipEngine::TurbineII, ShipEngine::SuperTurbineIII]
                    .into_iter()
                    .filter(|&e| self.is_ship_engine_unlocked(e))
                    .count(),
                3,
            ),
            _ => (
                [ShipSpec::None, ShipSpec::FireControl, ShipSpec::CoalBunkers, ShipSpec::MineRails]
                    .into_iter()
                    .filter(|&sp| self.is_ship_spec_unlocked(sp))
                    .count(),
                4,
            ),
        }
    }

    pub fn is_air_weapon_unlocked(&self, w: AirWeapon) -> bool {
        match w {
            AirWeapon::SingleMg => self.has(T::AirMgSingle1909),
            AirWeapon::TwinMg => self.has(T::AirMgTwin1916),
            AirWeapon::LightBombs => self.has(T::AirBombLight1914),
            AirWeapon::HeavyBombs => self.has(T::AirBombHeavy1922),
        }
    }

    pub fn is_air_engine_unlocked(&self, e: AirEngine) -> bool {
        match e {
            AirEngine::Rotary80 => self.has(T::AirEngRotary1909),
            AirEngine::Inline150 => self.has(T::AirEngInline1916),
            AirEngine::Twin260 => self.has(T::AirEngTwin1930),
        }
    }

    pub fn is_air_defense_unlocked(&self, d: AirDefense) -> bool {
        match d {
            AirDefense::Canvas => self.has(T::AirDefCanvas1909),
            AirDefense::ArmorPlate => self.has(T::AirDefArmor1918),
            AirDefense::ExtraTanks => self.has(T::AirDefTanks1926),
            AirDefense::ReconCamera => self.has(T::AirDefCam1915),
        }
    }

    pub fn air_module_unlocked_count(&self, slot: u8) -> (usize, usize) {
        match slot {
            0 => (3, 3),
            1 => (
                [AirWeapon::SingleMg, AirWeapon::TwinMg, AirWeapon::LightBombs, AirWeapon::HeavyBombs]
                    .into_iter()
                    .filter(|&w| self.is_air_weapon_unlocked(w))
                    .count(),
                4,
            ),
            2 => (
                [AirEngine::Rotary80, AirEngine::Inline150, AirEngine::Twin260]
                    .into_iter()
                    .filter(|&e| self.is_air_engine_unlocked(e))
                    .count(),
                3,
            ),
            _ => (
                [AirDefense::Canvas, AirDefense::ArmorPlate, AirDefense::ExtraTanks, AirDefense::ReconCamera]
                    .into_iter()
                    .filter(|&d| self.is_air_defense_unlocked(d))
                    .count(),
                4,
            ),
        }
    }

    #[allow(dead_code)]
    pub fn tank_artillery_module_tier(&self) -> u8 {
        if self.has(T::Art1942) { 5 }
        else if self.has(T::Art1936) { 4 }
        else if self.has(T::Art1924) { 3 }
        else if self.has(T::Art1914) { 2 }
        else if self.has(T::Art1900) { 1 }
        else { 0 }
    }

    #[allow(dead_code)]
    pub fn tank_at_module_tier(&self) -> u8 {
        if self.has(T::At1942) { 4 }
        else if self.has(T::At1936) { 3 }
        else if self.has(T::At1928) { 2 }
        else if self.has(T::At1916) { 1 }
        else { 0 }
    }

    #[allow(dead_code)]
    pub fn tank_aa_module_tier(&self) -> u8 {
        if self.has(T::Aa1942) { 4 }
        else if self.has(T::Aa1936) { 3 }
        else if self.has(T::Aa1928) { 2 }
        else if self.has(T::Aa1915) { 1 }
        else { 0 }
    }

    pub fn factory_output_mult(&self) -> f32 {
        let mut m = 1.0f32;
        for (t, v) in [
            (T::Tools1895, 0.05), (T::Tools1910, 0.06), (T::Tools1918, 0.07),
            (T::Tools1924, 0.06), (T::Tools1930, 0.07), (T::Tools1936, 0.08),
            (T::ConcInd1910, 0.07), (T::ConcInd1919, 0.06), (T::ConcInd1928, 0.08), (T::ConcInd1936, 0.10),
            (T::DispInd1910, 0.03), (T::DispInd1919, 0.03), (T::DispInd1928, 0.04), (T::DispInd1936, 0.05),
            (T::ChemInd1916, 0.04), (T::Polymers1930, 0.05), (T::SyntheticsChem1936, 0.08),
        ] {
            if self.has(t) { m += v; }
        }
        m
    }

    pub fn factory_eff_gain_mult(&self) -> f32 {
        let mut m = 1.0f32;
        for (t, v) in [
            (T::Tools1895, 0.08), (T::Tools1910, 0.10), (T::Tools1918, 0.12),
            (T::Tools1924, 0.10), (T::Tools1930, 0.12), (T::Tools1936, 0.14),
        ] {
            if self.has(t) { m += v; }
        }
        m
    }

    pub fn build_speed_mult(&self) -> f32 {
        let mut m = 1.0f32;
        for (t, v) in [
            (T::Constr1895, 0.07), (T::Constr1910, 0.08), (T::Constr1918, 0.09),
            (T::Constr1924, 0.08), (T::Constr1930, 0.09), (T::Constr1936, 0.10),
        ] {
            if self.has(t) { m += v; }
        }
        m
    }

    // Флаги-крючки для конструкторов и ресурсов (v10)
    #[allow(dead_code)]
    pub fn resource_yield_mult(&self) -> f32 {
        let mut m = 1.0f32;
        for (t, v) in [
            (T::Excav1900, 0.12), (T::Excav1912, 0.12), (T::Excav1916, 0.15),
            (T::Excav1923, 0.15), (T::Excav1929, 0.16), (T::Excav1936, 0.18),
        ] {
            if self.has(t) { m += v; }
        }
        m
    }

    #[allow(dead_code)]
    pub fn refinery_tier(&self) -> u8 {
        if self.has(T::SynRubber1936) { 4 }
        else if self.has(T::Hydrog1928) { 3 }
        else if self.has(T::Cracking1921) { 2 }
        else if self.has(T::Refinery1914) { 1 }
        else { 0 }
    }

    #[allow(dead_code)]
    pub fn tank_tier(&self) -> u8 {
        if self.has(T::TankHeavy1942) { 7 }
        else if self.has(T::TankMed1939) { 6 }
        else if self.has(T::TankEarlyMed1934) { 5 }
        else if self.has(T::TankCruiser1928) { 4 }
        else if self.has(T::Tank1923) { 3 }
        else if self.has(T::TankLight1918) { 2 }
        else if self.has(T::TankRhomb1916) { 1 }
        else { 0 }
    }

    #[allow(dead_code)]
    pub fn factory_bomb_resist(&self) -> f32 {
        let mut r = 0.0f32;
        if self.has(T::DispInd1910) { r += 0.15; }
        if self.has(T::DispInd1919) { r += 0.15; }
        if self.has(T::DispInd1928) { r += 0.15; }
        if self.has(T::DispInd1936) { r += 0.20; }
        r
    }

    // ===== СЕРИАЛИЗАЦИЯ В IFS2 (обратно совместимо: lo или lo:hi) =====
    pub fn serialize_res_fields(&self) -> String {
        let slots_s = if self.slots.is_empty() {
            "-".to_string()
        } else {
            self.slots
                .iter()
                .map(|sl| format!("{}:{:.2}:{:.2}:{:.2}", sl.tech as u8, sl.progress, sl.work_cost, sl.discount_used))
                .collect::<Vec<_>>()
                .join(",")
        };
        let bonus_s = if self.bonuses.is_empty() {
            "-".to_string()
        } else {
            self.bonuses
                .iter()
                .map(|b| {
                    let (sc, id) = match b.target {
                        ResearchTarget::All => (0u8, 0u8),
                        ResearchTarget::Branch(br) => (1, br as u8),
                        ResearchTarget::Tech(t) => (2, t as u8),
                    };
                    format!("{sc}:{id}:{:.2}:{:.2}:{}", b.discount_pct, b.aot_reduction_years, b.uses_left)
                })
                .collect::<Vec<_>>()
                .join(",")
        };
        format!("{}|{:x}:{:x}|{}|{}", self.max_slots, self.unlocked, self.unlocked_hi, slots_s, bonus_s)
    }

    pub fn apply_res_fields(&mut self, p: &[&str]) {
        if p.len() < 6 {
            return;
        }
        self.max_slots = p[2].parse::<u8>().unwrap_or(self.max_slots).clamp(2, 5);
        if let Some((lo_s, hi_s)) = p[3].split_once(':') {
            if let Ok(lo) = u128::from_str_radix(lo_s, 16) {
                self.unlocked = lo;
            }
            if let Ok(hi) = u128::from_str_radix(hi_s, 16) {
                self.unlocked_hi = hi;
            }
        } else if let Ok(mask) = u128::from_str_radix(p[3], 16) {
            self.unlocked = mask;
            self.unlocked_hi = 0;
        }
        self.slots.clear();
        if p[4] != "-" && !p[4].is_empty() {
            for tok in p[4].split(',') {
                let f: Vec<&str> = tok.split(':').collect();
                if f.len() >= 4 {
                    if let (Ok(tid_u), Ok(prog), Ok(cost), Ok(disc)) = (
                        f[0].parse::<u8>(),
                        f[1].parse::<f32>(),
                        f[2].parse::<f32>(),
                        f[3].parse::<f32>(),
                    ) {
                        if let Some(tech) = TechId::from_u8(tid_u) {
                            if cost.is_finite() && prog.is_finite() && self.slots.len() < self.max_slots as usize {
                                self.slots.push(ResearchSlot {
                                    tech,
                                    progress: prog.max(0.0),
                                    work_cost: cost.max(1.0),
                                    discount_used: if disc.is_finite() { disc.clamp(0.0, 0.75) } else { 0.0 },
                                });
                            }
                        }
                    }
                }
            }
        }
        self.bonuses.clear();
        if p[5] != "-" && !p[5].is_empty() {
            for tok in p[5].split(',') {
                let f: Vec<&str> = tok.split(':').collect();
                if f.len() >= 5 {
                    if let (Ok(sc), Ok(id_u), Ok(disc), Ok(aot), Ok(uses)) = (
                        f[0].parse::<u8>(),
                        f[1].parse::<u8>(),
                        f[2].parse::<f32>(),
                        f[3].parse::<f32>(),
                        f[4].parse::<u8>(),
                    ) {
                        let target = match sc {
                            1 => TechBranch::from_u8(id_u).map(ResearchTarget::Branch),
                            2 => TechId::from_u8(id_u).map(ResearchTarget::Tech),
                            _ => Some(ResearchTarget::All),
                        };
                        if let Some(tg) = target {
                            if uses > 0 && disc.is_finite() && aot.is_finite() {
                                self.bonuses.push(ResearchBonus {
                                    target: tg,
                                    discount_pct: disc.clamp(0.0, 0.75),
                                    aot_reduction_years: aot.max(0.0),
                                    uses_left: uses,
                                });
                            }
                        }
                    }
                }
            }
        }
    }
}

// =====================================================================
// =====================================================================
// ВЕКТОРНЫЕ ИКОНКИ И МОБИЛЬНЫЙ UI ОКНА «НАУКА» (БЕЗ ЭМОДЗИ!)
// =====================================================================

pub enum ResearchUiAction {
    None,
    Close,
    SelectBranch(TechBranch),
    SelectSubtab(u8),
    SelectModPage(u8),
    SelectTech(TechId),
    Start(TechId),
    Cancel(TechId),
}

fn r_txt(text: &str, x: f32, y: f32, size: f32, color: Color, font: Option<&Font>) {
    draw_text_ex(
        text,
        x,
        y,
        TextParams {
            font,
            font_size: size.round().max(8.0) as u16,
            color,
            ..Default::default()
        },
    );
}

fn r_txt_c(text: &str, cx: f32, y: f32, size: f32, color: Color, font: Option<&Font>) {
    let fsz = size.round().max(8.0) as u16;
    let m = measure_text(text, font, fsz, 1.0);
    draw_text_ex(
        text,
        cx - m.width * 0.5,
        y,
        TextParams { font, font_size: fsz, color, ..Default::default() },
    );
}

fn r_txt_fit(
    text: &str,
    x: f32,
    y: f32,
    max_w: f32,
    size: f32,
    min_size: f32,
    color: Color,
    font: Option<&Font>,
) {
    let mut fsz = size.round().max(min_size.round()).max(8.0) as u16;
    let min_fsz = min_size.round().max(8.0) as u16;
    let w = measure_text(text, font, fsz, 1.0).width;
    if w > max_w && fsz > min_fsz {
        let est = ((fsz as f32) * (max_w / w.max(1.0))).floor() as u16;
        fsz = est.clamp(min_fsz, fsz.saturating_sub(1));
        if fsz > min_fsz && measure_text(text, font, fsz, 1.0).width > max_w {
            fsz -= 1;
        }
    }
    draw_text_ex(
        text,
        x,
        y,
        TextParams { font, font_size: fsz, color, ..Default::default() },
    );
}

fn r_txt_c_fit(
    text: &str,
    cx: f32,
    y: f32,
    max_w: f32,
    size: f32,
    min_size: f32,
    color: Color,
    font: Option<&Font>,
) {
    let mut fsz = size.round().max(min_size.round()).max(8.0) as u16;
    let min_fsz = min_size.round().max(8.0) as u16;
    let mut w = measure_text(text, font, fsz, 1.0).width;
    if w > max_w && fsz > min_fsz {
        let est = ((fsz as f32) * (max_w / w.max(1.0))).floor() as u16;
        fsz = est.clamp(min_fsz, fsz.saturating_sub(1));
        w = measure_text(text, font, fsz, 1.0).width;
        if w > max_w && fsz > min_fsz {
            fsz -= 1;
            w = measure_text(text, font, fsz, 1.0).width;
        }
    }
    draw_text_ex(
        text,
        cx - w * 0.5,
        y,
        TextParams { font, font_size: fsz, color, ..Default::default() },
    );
}

fn hit(tap: Option<Vec2>, x: f32, y: f32, w: f32, h: f32) -> bool {
    tap.map(|p| p.x >= x && p.x <= x + w && p.y >= y && p.y <= y + h).unwrap_or(false)
}

fn shade_k(col: Color) -> f32 {
    let lum = col.r * 0.299 + col.g * 0.587 + col.b * 0.114;
    (lum / 0.85).clamp(0.42, 1.0)
}

fn sc_rgb(r: u8, g: u8, b: u8, a: u8, k: f32) -> Color {
    let k = k.clamp(0.0, 1.0);
    Color::from_rgba(
        (r as f32 * k) as u8,
        (g as f32 * k) as u8,
        (b as f32 * k) as u8,
        a,
    )
}

fn draw_arrow_h(x1: f32, x2: f32, y: f32, th: f32, head: f32, col: Color) {
    let dir = if x2 >= x1 { 1.0 } else { -1.0 };
    let tip = x2;
    let base = x2 - dir * head;
    draw_line(x1, y, base, y, th, col);
    draw_triangle(
        vec2(tip, y),
        vec2(base, y - head * 0.65),
        vec2(base, y + head * 0.65),
        col,
    );
}

fn draw_gear_icon(
    cx: f32,
    cy: f32,
    r: f32,
    teeth: usize,
    phase: f32,
    outer_col: Color,
    inner_col: Color,
    hole_col: Color,
) {
    let tooth_w = (r * 0.42).max(1.4);
    for k in 0..teeth {
        let a = phase + k as f32 * std::f32::consts::TAU / teeth as f32;
        let x1 = cx + a.cos() * r * 0.66;
        let y1 = cy + a.sin() * r * 0.66;
        let x2 = cx + a.cos() * r * 1.18;
        let y2 = cy + a.sin() * r * 1.18;
        draw_line(x1, y1, x2, y2, tooth_w, outer_col);
    }
    draw_circle(cx, cy, r * 0.88, outer_col);
    draw_circle(cx, cy, r * 0.64, inner_col);
    draw_circle_lines(cx, cy, r * 0.64, (r * 0.10).max(0.8), hole_col);
    draw_circle(cx, cy, r * 0.30, hole_col);
    draw_circle_lines(cx, cy, r * 0.30, (r * 0.08).max(0.7), outer_col);
}


fn tech_card_label(id: TechId) -> &'static str {
    match id {
        // Пехота (8 колонок)
        T::Rifles1890 | T::Rifles1900 | T::Rifles1910 => "Винт.",
        T::Rifles1918 => "Стрелк.",
        T::Smg1924 => "ПП 24",
        T::SemiAuto1931 => "Самоз.",
        T::Smg1936 => "ПП 36",
        T::AssaultRifle1942 => "Автом.",
        T::Mg1895 | T::Mg1914 | T::Mg1936 => "Пулем.",
        T::Mortars1915 => "Мином.",
        T::AtRifle1918 => "ПТ-р.",
        T::Lmg1924 => "Руч.П.",
        T::HeavyMortar1930 => "Т.Мин.",
        T::Rpg1942 => "Гран.",
        T::Helmets1915 => "Каски",
        T::Helmets1926 => "Каск.II",
        T::Mountaineers1914 => "Горные",
        T::Marines1918 => "Морпех",
        T::Stormtroop1924 => "Штурм.",
        T::Jaegers1930 => "Егеря",
        T::Paratroopers1936 => "ВДВ",
        // Промышленность (6 колонок, Row 2 — 4+4)
        T::Tools1895 => "Ст.I",
        T::Tools1910 => "Ст.II",
        T::Tools1918 => "Ст.III",
        T::Tools1924 => "Ст.IV",
        T::Tools1930 => "Ст.V",
        T::Tools1936 => "Ст.VI",
        T::Constr1895 => "Стр.I",
        T::Constr1910 => "Стр.II",
        T::Constr1918 => "Стр.III",
        T::Constr1924 => "Стр.IV",
        T::Constr1930 => "Стр.V",
        T::Constr1936 => "Стр.VI",
        T::ConcInd1910 => "I",
        T::ConcInd1919 => "II",
        T::ConcInd1928 => "III",
        T::ConcInd1936 => "IV",
        T::DispInd1910 => "I",
        T::DispInd1919 => "II",
        T::DispInd1928 => "III",
        T::DispInd1936 => "IV",
        T::Excav1900 => "Доб.I",
        T::Excav1912 => "Доб.II",
        T::Excav1916 => "Доб.III",
        T::Excav1923 => "Доб.IV",
        T::Excav1929 => "Доб.V",
        T::Excav1936 => "Доб.VI",
        T::Refinery1914 => "НПЗ",
        T::Cracking1921 => "Крекинг",
        T::Hydrog1928 => "Гидрог.",
        T::SynRubber1936 => "Каучук",
        // Поддержка (5x5)
        T::Eng1895 => "Сапёры I",
        T::Eng1914 => "Сапёры II",
        T::Eng1922 => "Сапёры III",
        T::Eng1929 => "Сапёры IV",
        T::Eng1936 => "Сапёры V",
        T::Recon1900 => "Разв. I",
        T::Recon1916 => "Разв. II",
        T::Recon1923 => "Разв. III",
        T::Recon1930 => "Разв. IV",
        T::Recon1936 => "Разв. V",
        T::Hosp1900 => "Госп. I",
        T::Hosp1916 => "Госп. II",
        T::Hosp1924 => "Госп. III",
        T::Hosp1931 => "Госп. IV",
        T::Hosp1938 => "Госп. V",
        T::Log1900 => "Снабж. I",
        T::Log1918 => "Снабж. II",
        T::Log1924 => "Снабж. III",
        T::Log1930 => "Снабж. IV",
        T::Log1936 => "Снабж. V",
        T::Sig1905 => "Связь I",
        T::Sig1918 => "Связь II",
        T::Sig1925 => "Связь III",
        T::Sig1931 => "Связь IV",
        T::Sig1938 => "Связь V",
        // Бронетехника (7 колонок)
        T::ArmCar1904 | T::ArmCar1914 | T::ArmCar1921 | T::ArmCar1928 | T::ArmCar1935 => "Бронев.",
        T::Trucks1914 | T::Trucks1926 => "Грузов.",
        T::Tractor1920 => "Тягачи",
        T::MotorInf1932 => "Мотоп.",
        T::MechApc1940 => "БТР",
        T::TankRhomb1916 => "Ромб",
        T::TankLight1918 => "Лёгк.",
        T::Tank1923 => "Танк 23",
        T::TankCruiser1928 => "Крейс.",
        T::TankEarlyMed1934 | T::TankMed1939 => "Ср.танк",
        T::TankHeavy1942 => "Тяж.",
        // Авиация (6 колонок)
        T::Zepp1900 | T::Zepp1914 | T::Zepp1922 | T::Zepp1930 => "Дириж.",
        T::Fight1909 => "Биплан",
        T::Fight1918 => "Монопл.",
        T::Fight1924 | T::Fight1930 | T::Fight1936 | T::Fight1942 => "Истреб.",
        T::Cas1915 | T::Cas1922 | T::Cas1929 | T::Cas1936 | T::Cas1942 => "Штурм.",
        T::Bomb1914 | T::Bomb1921 | T::Bomb1928 | T::Bomb1936 | T::Bomb1942 => "Бомб.",
        T::CargoAir1918 | T::CargoAir1925 | T::CargoAir1931 | T::CargoAir1936 => "Груз.",
        // Флот (6 колонок)
        T::Dd1895 | T::Dd1910 | T::Dd1918 | T::Dd1924 | T::Dd1930 | T::Dd1936 => "Эсмин.",
        T::Cl1895 | T::Cl1910 | T::Cl1916 | T::Cl1922 | T::Cl1929 | T::Cl1936 => "Крейс.",
        T::Bb1895 => "Брон.",
        T::Bb1906 => "Дредн.",
        T::Bb1914 => "Св.др.",
        T::Bb1921 | T::Bb1929 | T::Bb1936 => "Линкор",
        T::Sub1900 | T::Sub1914 | T::Sub1921 | T::Sub1928 | T::Sub1936 | T::Sub1942 => "Подл.",
        T::Cv1914 => "Гидро",
        T::Cv1922 | T::Cv1929 | T::Cv1936 => "Авиан.",
        // Наука (6x3)
        T::Lightbulb1890 => "Лампа",
        T::PowerGrid1910 => "Электро",
        T::RadioPhys1920 => "Радио",
        T::VacuumTubes1927 => "Лампы",
        T::EarlyRadar1934 => "Радар",
        T::Computers1940 => "Вычисл.",
        T::Antiseptics1895 => "Антис.",
        T::Vaccines1910 => "Вакц.",
        T::BloodTransf1917 => "Кровь",
        T::Vitamins1924 => "Витам.",
        T::Sulfonamides1931 => "Сульф.",
        T::Penicillin1938 => "Пениц.",
        T::Explosives1895 => "Взрывч.",
        T::Optics1910 => "Оптика",
        T::ChemInd1916 => "Химпр.",
        T::Rangefinder1923 => "Дальн.",
        T::Polymers1930 => "Полим.",
        T::SyntheticsChem1936 => "Химия",
        // Артиллерия, ПТО и ПВО (5x3)
        T::Art1900 => "Арт I",
        T::Art1914 => "Гауб.14",
        T::Art1924 => "Арт 24",
        T::Art1936 => "Гауб.36",
        T::Art1942 => "Тяж.арт",
        T::At1916 => "ПТО I",
        T::At1928 => "ПТО II",
        T::At1936 => "ПТО III",
        T::At1942 => "ПТО IV",
        T::Aa1915 => "ПВО I",
        T::Aa1928 => "ПВО II",
        T::Aa1936 => "ПВО III",
        T::Aa1942 => "ПВО IV",
        // Модули флота
        T::NavGunLight1900 => "102 мм",
        T::NavGunMed1906 => "152 мм",
        T::NavGunHeavy1910 => "305 мм",
        T::NavGunDual1932 => "380 мм",
        T::NavTorp1904 => "Торп. I",
        T::NavTorp1918 => "Торп. II",
        T::NavTorp1934 => "Торп.III",
        T::NavAa1916 => "ПВО I",
        T::NavAaDual1936 => "ПВО II",
        T::NavDcharge1916 => "Гл.бомб",
        T::NavBelt1906 => "Кр.брон",
        T::NavArmorHeavy1912 => "300 мм",
        T::NavBunkers1905 => "Бункер",
        T::NavMines1910 => "Мины",
        T::NavFireCtrl1912 => "СУО",
        T::NavSteam1895 => "Пар I",
        T::NavTurbine1912 => "Турб.II",
        T::NavSuperTurb1930 => "Форс.III",
        // Модули авиации
        T::AirMgSingle1909 => "Пул. I",
        T::AirMgTwin1916 => "Сп.пул.",
        T::AirCannon1934 => "Пуш.20",
        T::AirBombLight1914 => "Бомб. I",
        T::AirBombHeavy1922 => "Бомб.II",
        T::AirRockets1940 => "Ракеты",
        T::AirEngRotary1909 => "80 л.с.",
        T::AirEngInline1916 => "150л.с.",
        T::AirEngTwin1930 => "260л.с.",
        T::AirDefCanvas1909 => "Полотн.",
        T::AirDefArmor1918 => "Броня",
        T::AirDefTanks1926 => "Баки II",
        T::AirDefCam1915 => "Камера",
        // Новые промежуточные модули и ветви танков (209..=226)
        T::NavGun356_1920 => "356 мм",
        T::NavTorp1912 => "Торп.II",
        T::NavTorp1926 => "Торп.IV",
        T::NavAa1923 => "ПВО II",
        T::NavAa1930 => "ПВО III",
        T::NavDcharge1925 => "ПЛО II",
        T::NavDcharge1934 => "ПЛО III",
        T::NavTurbine1921 => "Тур.III",
        T::NavArmor1926 => "350 мм",
        T::AirEng200_1923 => "200л.с.",
        T::AirEng400_1938 => "400л.с.",
        T::AirCannon1926 => "Круп.П",
        T::AirBomb1930 => "Бом.III",
        T::AirDefArmor1930 => "Бронек.",
        T::AirDefTanks1918 => "Баки I",
        T::TankLight1927 => "ЛТ 27",
        T::TankLight1936 => "ЛТ 36",
        T::TankHeavy1933 => "ТТ 33",
    }
}

pub fn draw_flask_icon(cx: f32, cy: f32, sz: f32, col: Color) {
    let top_y = cy - sz * 0.44;
    let neck_y = cy - sz * 0.12;
    let liq_y = cy + sz * 0.08;
    let bot_y = cy + sz * 0.40;
    let outline = Color::from_rgba(12, 18, 22, 235);
    let glass = Color::from_rgba(210, 240, 248, 210);
    let rim_th = (sz * 0.08).max(1.0);

    // Внешний стеклянный силуэт
    draw_rectangle(cx - sz * 0.13, top_y, sz * 0.26, neck_y - top_y + 1.0, Color::from_rgba(32, 48, 56, 220));
    draw_triangle(
        vec2(cx - sz * 0.13, neck_y),
        vec2(cx + sz * 0.13, neck_y),
        vec2(cx - sz * 0.41, bot_y),
        Color::from_rgba(32, 48, 56, 220),
    );
    draw_triangle(
        vec2(cx + sz * 0.13, neck_y),
        vec2(cx + sz * 0.41, bot_y),
        vec2(cx - sz * 0.41, bot_y),
        Color::from_rgba(32, 48, 56, 220),
    );

    // Светящаяся жидкость внутри
    let w_top = sz * 0.19;
    let w_bot = sz * 0.35;
    draw_triangle(vec2(cx - w_top, liq_y), vec2(cx + w_top, liq_y), vec2(cx - w_bot, bot_y - sz * 0.04), col);
    draw_triangle(vec2(cx + w_top, liq_y), vec2(cx + w_bot, bot_y - sz * 0.04), vec2(cx - w_bot, bot_y - sz * 0.04), col);
    // Мениск и пузырьки
    draw_line(cx - w_top, liq_y, cx + w_top, liq_y, (sz * 0.07).max(0.9), Color::from_rgba(195, 255, 232, 245));
    draw_circle(cx - sz * 0.10, cy + sz * 0.24, sz * 0.055, Color::from_rgba(220, 255, 240, 220));
    draw_circle(cx + sz * 0.12, cy + sz * 0.18, sz * 0.040, Color::from_rgba(220, 255, 240, 210));
    draw_circle(cx + sz * 0.02, cy - sz * 0.02, sz * 0.032, col);

    // Стеклянный контур и блик
    draw_line(cx - sz * 0.12, top_y, cx - sz * 0.12, neck_y, rim_th, glass);
    draw_line(cx + sz * 0.12, top_y, cx + sz * 0.12, neck_y, rim_th, glass);
    draw_line(cx - sz * 0.12, neck_y, cx - sz * 0.40, bot_y, rim_th, glass);
    draw_line(cx + sz * 0.12, neck_y, cx + sz * 0.40, bot_y, rim_th, glass);
    draw_line(cx - sz * 0.40, bot_y, cx + sz * 0.40, bot_y, rim_th, glass);
    draw_rectangle(cx - sz * 0.20, top_y - sz * 0.02, sz * 0.40, sz * 0.09, glass);
    draw_line(cx - sz * 0.18, top_y + sz * 0.07, cx + sz * 0.18, top_y + sz * 0.07, 0.8, outline);
    draw_line(cx - sz * 0.17, neck_y + sz * 0.08, cx - sz * 0.28, bot_y - sz * 0.10, (sz * 0.055).max(0.7), Color::from_rgba(255, 255, 255, 190));
}

fn draw_lock_mini(cx: f32, cy: f32, sz: f32, col: Color) {
    draw_circle_lines(cx, cy - sz * 0.16, sz * 0.20, (sz * 0.11).max(1.0), col);
    draw_rectangle(cx - sz * 0.29, cy - sz * 0.08, sz * 0.58, sz * 0.44, col);
    draw_rectangle_lines(cx - sz * 0.29, cy - sz * 0.08, sz * 0.58, sz * 0.44, 0.8, Color::from_rgba(12, 16, 20, 210));
    draw_circle(cx, cy + sz * 0.09, sz * 0.07, Color::from_rgba(16, 20, 26, 240));
    draw_rectangle(cx - sz * 0.03, cy + sz * 0.12, sz * 0.06, sz * 0.13, Color::from_rgba(16, 20, 26, 240));
}

fn draw_check_mini(cx: f32, cy: f32, sz: f32, col: Color) {
    let th = (sz * 0.17).max(1.3);
    let sh = Color::from_rgba(8, 22, 10, 200);
    draw_line(cx - sz * 0.30, cy + 0.8, cx - sz * 0.06, cy + sz * 0.27 + 0.8, th + 0.8, sh);
    draw_line(cx - sz * 0.06, cy + sz * 0.27 + 0.8, cx + sz * 0.34, cy - sz * 0.26 + 0.8, th + 0.8, sh);
    draw_line(cx - sz * 0.30, cy, cx - sz * 0.06, cy + sz * 0.27, th, col);
    draw_line(cx - sz * 0.06, cy + sz * 0.27, cx + sz * 0.34, cy - sz * 0.26, th, col);
}

fn draw_clock_mini(cx: f32, cy: f32, sz: f32, col: Color) {
    draw_rectangle(cx - sz * 0.09, cy - sz * 0.46, sz * 0.18, sz * 0.10, col);
    draw_circle(cx, cy, sz * 0.36, Color::from_rgba(24, 20, 14, 225));
    draw_circle_lines(cx, cy, sz * 0.36, (sz * 0.11).max(1.0), col);
    draw_line(cx, cy, cx, cy - sz * 0.21, (sz * 0.10).max(0.9), col);
    draw_line(cx, cy, cx + sz * 0.19, cy + sz * 0.08, (sz * 0.10).max(0.9), col);
    draw_circle(cx, cy, sz * 0.055, WHITE);
}

fn draw_tag_mini(cx: f32, cy: f32, sz: f32, col: Color) {
    draw_rectangle(cx - sz * 0.35, cy - sz * 0.22, sz * 0.54, sz * 0.44, col);
    draw_triangle(
        vec2(cx + sz * 0.19, cy - sz * 0.22),
        vec2(cx + sz * 0.41, cy),
        vec2(cx + sz * 0.19, cy + sz * 0.22),
        col,
    );
    draw_circle(cx - sz * 0.16, cy, sz * 0.085, Color::from_rgba(20, 22, 18, 255));
    draw_line(cx - sz * 0.28, cy - sz * 0.14, cx + sz * 0.14, cy - sz * 0.14, 0.7, Color::from_rgba(255, 250, 210, 180));
}

fn draw_factory_complex(cx: f32, cy: f32, sz: f32, k: f32, accent: Color) {
    let dark = sc_rgb(42, 46, 54, 255, k);
    let wall = sc_rgb(84, 86, 92, 255, k);
    let roof = sc_rgb(122, 114, 98, 255, k);
    let brick = sc_rgb(148, 86, 62, 255, k);
    let win = sc_rgb(248, 194, 92, 255, k);
    let smoke = Color::from_rgba(195, 202, 212, (135.0 * k) as u8);

    // Клубы дыма
    draw_circle(cx + sz * 0.24, cy - sz * 0.44, sz * 0.07, smoke);
    draw_circle(cx + sz * 0.33, cy - sz * 0.48, sz * 0.085, smoke);
    draw_circle(cx + sz * 0.42, cy - sz * 0.45, sz * 0.06, smoke);

    // Труба
    draw_rectangle(cx + sz * 0.16, cy - sz * 0.38, sz * 0.13, sz * 0.42, brick);
    draw_rectangle(cx + sz * 0.14, cy - sz * 0.39, sz * 0.17, sz * 0.06, roof);
    draw_line(cx + sz * 0.16, cy - sz * 0.26, cx + sz * 0.29, cy - sz * 0.26, 0.9, accent);

    // Второй корпус справа
    draw_rectangle(cx + sz * 0.05, cy - sz * 0.06, sz * 0.35, sz * 0.40, dark);
    draw_rectangle(cx - sz * 0.42, cy + sz * 0.02, sz * 0.56, sz * 0.32, wall);

    // Пилообразная крыша
    for i in 0..3 {
        let rx = cx - sz * 0.42 + i as f32 * sz * 0.186;
        draw_triangle(
            vec2(rx, cy + sz * 0.02),
            vec2(rx, cy - sz * 0.16),
            vec2(rx + sz * 0.186, cy + sz * 0.02),
            roof,
        );
    }

    // Светящиеся окна цехов
    for i in 0..4 {
        let wx = cx - sz * 0.36 + i as f32 * sz * 0.12;
        draw_rectangle(wx, cy + sz * 0.12, sz * 0.075, sz * 0.10, win);
    }
    draw_rectangle(cx + sz * 0.20, cy + sz * 0.08, sz * 0.07, sz * 0.10, win);
    draw_rectangle(cx + sz * 0.29, cy + sz * 0.08, sz * 0.07, sz * 0.10, win);

    // Цоколь и обводка
    draw_rectangle(cx - sz * 0.44, cy + sz * 0.31, sz * 0.88, sz * 0.06, dark);
    draw_line(cx - sz * 0.44, cy + sz * 0.36, cx + sz * 0.44, cy + sz * 0.36, 1.0, accent);
}

fn draw_rifle_detailed(cx: f32, cy: f32, sz: f32, k: f32, metal: Color) {
    let wood = sc_rgb(176, 114, 58, 255, k);
    let wood_d = sc_rgb(108, 64, 30, 255, k);
    let steel_d = sc_rgb(66, 74, 84, 255, k);
    let steel_hi = sc_rgb(232, 240, 248, 255, k);
    let brass = sc_rgb(226, 188, 94, 255, k);

    // Приклад (трапециевидная форма)
    draw_triangle(
        vec2(cx - sz * 0.44, cy + sz * 0.19),
        vec2(cx - sz * 0.40, cy + sz * 0.34),
        vec2(cx - sz * 0.14, cy + sz * 0.11),
        wood_d,
    );
    // Ложе / цевьё
    draw_line(cx - sz * 0.22, cy + sz * 0.14, cx + sz * 0.12, cy - sz * 0.08, (sz * 0.105).max(1.4), wood);
    // Ствольная коробка и затвор
    draw_line(cx - sz * 0.14, cy + sz * 0.04, cx + sz * 0.04, cy - sz * 0.08, (sz * 0.105).max(1.4), steel_d);
    draw_circle(cx - sz * 0.08, cy - sz * 0.04, sz * 0.04, brass);
    // Ствол с прицелом и дульным срезом
    draw_line(cx + sz * 0.02, cy - sz * 0.06, cx + sz * 0.32, cy - sz * 0.26, (sz * 0.072).max(1.2), metal);
    draw_line(cx + sz * 0.26, cy - sz * 0.22, cx + sz * 0.23, cy - sz * 0.29, (sz * 0.042).max(0.8), steel_hi);
    // Магазин и латунное кольцо
    draw_line(cx - sz * 0.04, cy + sz * 0.02, cx + sz * 0.01, cy + sz * 0.17, (sz * 0.072).max(1.0), steel_d);
    draw_circle(cx + sz * 0.12, cy - sz * 0.12, sz * 0.04, brass);
    // Штык с бликом
    draw_line(cx + sz * 0.31, cy - sz * 0.25, cx + sz * 0.47, cy - sz * 0.36, (sz * 0.048).max(0.9), steel_hi);
}

fn draw_tank_detailed(cx: f32, cy: f32, sz: f32, k: f32, hull_col: Color, heavy: bool) {
    let track = sc_rgb(44, 48, 52, 255, k);
    let wheel = sc_rgb(112, 118, 124, 255, k);
    let steel = sc_rgb(218, 224, 232, 255, k);
    let hw = if heavy { sz * 0.42 } else { sz * 0.37 };

    // Гусеничная рама и катки
    draw_rectangle(cx - hw, cy + sz * 0.08, hw * 2.0, sz * 0.23, track);
    draw_circle(cx - hw, cy + sz * 0.195, sz * 0.115, track);
    draw_circle(cx + hw, cy + sz * 0.195, sz * 0.115, track);
    draw_rectangle_lines(cx - hw, cy + sz * 0.08, hw * 2.0, sz * 0.23, 0.9, wheel);
    let nw = if heavy { 5 } else { 4 };
    for i in 0..nw {
        let wx = cx - hw + sz * 0.09 + i as f32 * ((hw * 2.0 - sz * 0.18) / (nw - 1) as f32);
        draw_circle(wx, cy + sz * 0.20, sz * 0.068, wheel);
        draw_circle(wx, cy + sz * 0.20, sz * 0.025, track);
    }

    // Бронекорпус и надгусеничные полки
    draw_rectangle(cx - hw + sz * 0.02, cy - sz * 0.02, hw * 2.0 - sz * 0.04, sz * 0.12, hull_col);
    draw_triangle(
        vec2(cx + hw - sz * 0.02, cy - sz * 0.02),
        vec2(cx + hw + sz * 0.08, cy + sz * 0.10),
        vec2(cx + hw - sz * 0.02, cy + sz * 0.10),
        hull_col,
    );

    // Башня и командирская башенка
    let tw = if heavy { sz * 0.38 } else { sz * 0.32 };
    draw_rectangle(cx - sz * 0.20, cy - sz * 0.20, tw, sz * 0.18, hull_col);
    draw_rectangle(cx - sz * 0.14, cy - sz * 0.26, sz * 0.12, sz * 0.06, sc_rgb(180, 186, 178, 255, k));
    draw_line(cx - sz * 0.20, cy - sz * 0.20, cx - sz * 0.20 + tw, cy - sz * 0.20, 0.9, steel);

    // Орудие с дульным тормозом
    let gun_end = cx + if heavy { sz * 0.49 } else { sz * 0.44 };
    draw_line(cx - sz * 0.20 + tw, cy - sz * 0.11, gun_end, cy - sz * 0.11, (sz * 0.085).max(1.3), steel);
    if heavy {
        draw_rectangle(gun_end - sz * 0.04, cy - sz * 0.16, sz * 0.07, sz * 0.10, steel);
    }
}

fn draw_plane_detailed(cx: f32, cy: f32, sz: f32, k: f32, col: Color, twin_engine: bool) {
    let dark = sc_rgb(48, 56, 66, 255, k);
    let accent = sc_rgb(232, 188, 92, 255, k);
    let roundel = sc_rgb(112, 178, 224, 255, k);

    // Крылья
    draw_rectangle(cx - sz * 0.45, cy - sz * 0.09, sz * 0.90, sz * 0.16, col);
    draw_triangle(
        vec2(cx - sz * 0.45, cy - sz * 0.09),
        vec2(cx - sz * 0.12, cy - sz * 0.14),
        vec2(cx - sz * 0.12, cy - sz * 0.09),
        col,
    );
    draw_triangle(
        vec2(cx + sz * 0.45, cy - sz * 0.09),
        vec2(cx + sz * 0.12, cy - sz * 0.14),
        vec2(cx + sz * 0.12, cy - sz * 0.09),
        col,
    );
    // Опознавательные знаки на крыльях
    draw_circle(cx - sz * 0.29, cy - sz * 0.01, sz * 0.055, roundel);
    draw_circle(cx + sz * 0.29, cy - sz * 0.01, sz * 0.055, roundel);
    if twin_engine {
        draw_rectangle(cx - sz * 0.22, cy - sz * 0.19, sz * 0.09, sz * 0.22, dark);
        draw_rectangle(cx + sz * 0.13, cy - sz * 0.19, sz * 0.09, sz * 0.22, dark);
        draw_line(cx - sz * 0.26, cy - sz * 0.20, cx - sz * 0.09, cy - sz * 0.20, 1.1, WHITE);
        draw_line(cx + sz * 0.09, cy - sz * 0.20, cx + sz * 0.26, cy - sz * 0.20, 1.1, WHITE);
    }

    // Фюзеляж
    draw_rectangle(cx - sz * 0.075, cy - sz * 0.34, sz * 0.15, sz * 0.66, col);
    draw_triangle(vec2(cx, cy - sz * 0.42), vec2(cx - sz * 0.075, cy - sz * 0.34), vec2(cx + sz * 0.075, cy - sz * 0.34), accent);
    draw_rectangle(cx - sz * 0.04, cy - sz * 0.12, sz * 0.08, sz * 0.16, dark);

    // Хвостовое оперение
    draw_rectangle(cx - sz * 0.21, cy + sz * 0.23, sz * 0.42, sz * 0.085, col);
    draw_line(cx - sz * 0.14, cy - sz * 0.39, cx + sz * 0.14, cy - sz * 0.39, 1.2, Color::from_rgba(240, 246, 255, 220));
}

fn draw_anchor_detailed(cx: f32, cy: f32, sz: f32, k: f32, col: Color) {
    let sh = Color::from_rgba(14, 18, 24, 210);
    let hl = sc_rgb(232, 240, 248, 255, k);
    let th = (sz * 0.11).max(1.3);

    // Кольцо, веретено, шток
    draw_circle_lines(cx, cy - sz * 0.30, sz * 0.10, (sz * 0.075).max(1.0), col);
    draw_line(cx, cy - sz * 0.20, cx, cy + sz * 0.35, th + 1.0, sh);
    draw_line(cx, cy - sz * 0.20, cx, cy + sz * 0.35, th, col);
    draw_line(cx - sz * 0.24, cy - sz * 0.05, cx + sz * 0.24, cy - sz * 0.05, th * 0.85, col);
    draw_circle(cx - sz * 0.25, cy - sz * 0.05, sz * 0.055, hl);
    draw_circle(cx + sz * 0.25, cy - sz * 0.05, sz * 0.055, hl);

    // Рога и лапы
    draw_line(cx - sz * 0.30, cy + sz * 0.16, cx - sz * 0.16, cy + sz * 0.31, th, col);
    draw_line(cx - sz * 0.16, cy + sz * 0.31, cx, cy + sz * 0.35, th, col);
    draw_line(cx + sz * 0.30, cy + sz * 0.16, cx + sz * 0.16, cy + sz * 0.31, th, col);
    draw_line(cx + sz * 0.16, cy + sz * 0.31, cx, cy + sz * 0.35, th, col);
    draw_triangle(vec2(cx - sz * 0.36, cy + sz * 0.06), vec2(cx - sz * 0.33, cy + sz * 0.22), vec2(cx - sz * 0.20, cy + sz * 0.14), hl);
    draw_triangle(vec2(cx + sz * 0.36, cy + sz * 0.06), vec2(cx + sz * 0.33, cy + sz * 0.22), vec2(cx + sz * 0.20, cy + sz * 0.14), hl);
}

fn draw_bulb_detailed(cx: f32, cy: f32, sz: f32, k: f32, col: Color) {
    let glow = Color::from_rgba(255, 224, 118, (88.0 * k) as u8);
    let glass = sc_rgb(248, 226, 134, 255, k);
    let base = sc_rgb(164, 146, 98, 255, k);
    draw_circle(cx, cy - sz * 0.10, sz * 0.36, glow);
    draw_circle(cx, cy - sz * 0.10, sz * 0.26, col);
    draw_circle_lines(cx, cy - sz * 0.10, sz * 0.26, 0.9, glass);
    // Спираль накаливания
    draw_line(cx - sz * 0.08, cy + sz * 0.12, cx - sz * 0.08, cy - sz * 0.08, 0.9, Color::from_rgba(72, 58, 28, 230));
    draw_line(cx + sz * 0.08, cy + sz * 0.12, cx + sz * 0.08, cy - sz * 0.08, 0.9, Color::from_rgba(72, 58, 28, 230));
    draw_line(cx - sz * 0.09, cy - sz * 0.08, cx, cy - sz * 0.15, 1.0, WHITE);
    draw_line(cx, cy - sz * 0.15, cx + sz * 0.09, cy - sz * 0.08, 1.0, WHITE);
    // Цоколь
    draw_rectangle(cx - sz * 0.13, cy + sz * 0.13, sz * 0.26, sz * 0.20, base);
    draw_line(cx - sz * 0.13, cy + sz * 0.20, cx + sz * 0.13, cy + sz * 0.20, 0.9, Color::from_rgba(52, 46, 36, 220));
    draw_line(cx - sz * 0.13, cy + sz * 0.27, cx + sz * 0.13, cy + sz * 0.27, 0.9, Color::from_rgba(52, 46, 36, 220));
    draw_rectangle(cx - sz * 0.08, cy + sz * 0.33, sz * 0.16, sz * 0.06, sc_rgb(100, 106, 114, 255, k));
}

fn draw_ship_detailed(cx: f32, cy: f32, sz: f32, k: f32, hull: Color, stacks: u8, big_guns: bool) {
    let dark = sc_rgb(46, 56, 68, 255, k);
    let water = Color::from_rgba(92, 168, 208, (185.0 * k) as u8);
    let steel = sc_rgb(206, 214, 222, 255, k);

    // Корпус
    draw_rectangle(cx - sz * 0.36, cy + sz * 0.04, sz * 0.72, sz * 0.17, hull);
    draw_triangle(vec2(cx + sz * 0.36, cy + sz * 0.04), vec2(cx + sz * 0.46, cy + sz * 0.02), vec2(cx + sz * 0.36, cy + sz * 0.21), hull);
    draw_triangle(vec2(cx - sz * 0.36, cy + sz * 0.04), vec2(cx - sz * 0.42, cy + sz * 0.21), vec2(cx - sz * 0.36, cy + sz * 0.21), hull);
    draw_line(cx - sz * 0.45, cy + sz * 0.23, cx + sz * 0.45, cy + sz * 0.23, 1.4, water);

    // Надстройка и трубы
    draw_rectangle(cx - sz * 0.18, cy - sz * 0.10, sz * 0.34, sz * 0.14, dark);
    draw_line(cx + sz * 0.04, cy - sz * 0.10, cx + sz * 0.04, cy - sz * 0.30, 1.0, steel);
    for i in 0..stacks {
        let fx = cx - sz * 0.14 + i as f32 * sz * 0.11;
        draw_rectangle(fx, cy - sz * 0.24, sz * 0.065, sz * 0.15, sc_rgb(186, 134, 78, 255, k));
        draw_rectangle(fx, cy - sz * 0.24, sz * 0.065, sz * 0.04, dark);
    }

    // Башни ГК
    if big_guns {
        draw_rectangle(cx - sz * 0.30, cy - sz * 0.04, sz * 0.11, sz * 0.08, steel);
        draw_line(cx - sz * 0.30, cy - sz * 0.01, cx - sz * 0.42, cy - sz * 0.04, 1.2, steel);
        draw_rectangle(cx + sz * 0.18, cy - sz * 0.04, sz * 0.11, sz * 0.08, steel);
        draw_line(cx + sz * 0.29, cy - sz * 0.01, cx + sz * 0.42, cy - sz * 0.04, 1.2, steel);
    } else {
        draw_line(cx + sz * 0.20, cy + sz * 0.01, cx + sz * 0.36, cy - sz * 0.03, 1.1, steel);
    }
}

fn draw_branch_icon(branch: TechBranch, cx: f32, cy: f32, sz: f32, col: Color) {
    let k = shade_k(col);
    match branch {
        B::Infantry => draw_rifle_detailed(cx, cy, sz, k, col),
        B::Support => {
            let box_c = sc_rgb(112, 132, 108, 255, k);
            let rim = sc_rgb(56, 66, 54, 255, k);
            let cross = sc_rgb(232, 86, 82, 255, k);
            draw_rectangle_lines(cx - sz * 0.12, cy - sz * 0.34, sz * 0.24, sz * 0.12, 1.2, col);
            draw_rectangle(cx - sz * 0.36, cy - sz * 0.22, sz * 0.72, sz * 0.54, box_c);
            draw_rectangle_lines(cx - sz * 0.36, cy - sz * 0.22, sz * 0.72, sz * 0.54, 1.0, rim);
            draw_rectangle(cx - sz * 0.26, cy - sz * 0.26, sz * 0.10, sz * 0.09, col);
            draw_rectangle(cx + sz * 0.16, cy - sz * 0.26, sz * 0.10, sz * 0.09, col);
            draw_rectangle(cx - sz * 0.19, cy - sz * 0.14, sz * 0.38, sz * 0.38, sc_rgb(240, 242, 236, 255, k));
            draw_rectangle(cx - sz * 0.06, cy - sz * 0.09, sz * 0.12, sz * 0.28, cross);
            draw_rectangle(cx - sz * 0.14, cy - sz * 0.01, sz * 0.28, sz * 0.12, cross);
        }
        B::Armor => draw_tank_detailed(cx, cy, sz, k, col, false),
        B::Artillery => {
            // Полевое орудие: ствол, щит, колесо
            draw_line(cx - sz * 0.34, cy + sz * 0.22, cx + sz * 0.04, cy + sz * 0.14, (sz * 0.12).max(1.4), sc_rgb(138, 128, 102, 255, k));
            draw_line(cx - sz * 0.06, cy + sz * 0.02, cx + sz * 0.38, cy - sz * 0.18, (sz * 0.14).max(1.6), col);
            draw_rectangle(cx - sz * 0.06, cy - sz * 0.18, sz * 0.12, sz * 0.32, sc_rgb(176, 184, 192, 255, k));
            draw_circle_lines(cx + sz * 0.02, cy + sz * 0.14, sz * 0.19, (sz * 0.08).max(1.2), col);
            draw_circle(cx + sz * 0.02, cy + sz * 0.14, sz * 0.06, sc_rgb(228, 194, 112, 255, k));
        }
        B::Air => draw_plane_detailed(cx, cy, sz, k, col, false),
        B::Navy => draw_anchor_detailed(cx, cy, sz, k, col),
        B::Science => draw_bulb_detailed(cx, cy, sz, k, col),
        B::Industry => draw_factory_complex(cx, cy, sz, k, col),
    }
}


fn draw_tech_icon(id: TechId, cx: f32, cy: f32, sz: f32, col: Color) {
    let k = shade_k(col);
    let d = tech_def(id);
    match id {
        // --- Пехота ---
        T::Helmets1915 | T::Helmets1926 => {
            // Аккуратная стальная каска (купол, козырёк, блик, ремешок)
            let dark_rim = sc_rgb(56, 66, 74, 255, k);
            let hi = sc_rgb(214, 224, 234, 255, k);
            let strap = sc_rgb(138, 96, 56, 255, k);
            draw_circle(cx, cy + sz * 0.02, sz * 0.29, col);
            draw_rectangle(cx - sz * 0.32, cy + sz * 0.05, sz * 0.64, sz * 0.26, Color::from_rgba(18, 24, 30, 0));
            draw_line(cx - sz * 0.36, cy + sz * 0.09, cx + sz * 0.36, cy + sz * 0.09, (sz * 0.11).max(1.5), dark_rim);
            draw_line(cx - sz * 0.39, cy + sz * 0.12, cx + sz * 0.39, cy + sz * 0.12, (sz * 0.08).max(1.2), col);
            draw_line(cx - sz * 0.16, cy - sz * 0.13, cx - sz * 0.02, cy - sz * 0.19, (sz * 0.06).max(1.0), hi);
            draw_line(cx - sz * 0.23, cy + sz * 0.15, cx - sz * 0.08, cy + sz * 0.31, 1.1, strap);
            draw_line(cx + sz * 0.23, cy + sz * 0.15, cx + sz * 0.08, cy + sz * 0.31, 1.1, strap);
            draw_circle(cx, cy + sz * 0.31, sz * 0.04, sc_rgb(220, 186, 98, 255, k));
        }
        T::Mountaineers1914 | T::Jaegers1930 => {
            draw_triangle(vec2(cx - sz * 0.14, cy - sz * 0.30), vec2(cx - sz * 0.44, cy + sz * 0.30), vec2(cx + sz * 0.18, cy + sz * 0.30), sc_rgb(122, 134, 146, 255, k));
            draw_triangle(vec2(cx + sz * 0.12, cy - sz * 0.34), vec2(cx - sz * 0.18, cy + sz * 0.30), vec2(cx + sz * 0.44, cy + sz * 0.30), col);
            // Снежные шапки
            draw_triangle(vec2(cx + sz * 0.12, cy - sz * 0.34), vec2(cx + sz * 0.01, cy - sz * 0.11), vec2(cx + sz * 0.24, cy - sz * 0.11), sc_rgb(240, 246, 252, 255, k));
            draw_triangle(vec2(cx - sz * 0.14, cy - sz * 0.30), vec2(cx - sz * 0.24, cy - sz * 0.10), vec2(cx - sz * 0.04, cy - sz * 0.10), sc_rgb(230, 238, 248, 255, k));
        }
        T::Marines1918 => draw_anchor_detailed(cx, cy, sz, k, col),
        T::Paratroopers1936 => {
            draw_circle(cx, cy - sz * 0.12, sz * 0.32, col);
            draw_rectangle(cx - sz * 0.34, cy - sz * 0.12, sz * 0.68, sz * 0.24, Color::from_rgba(22, 28, 34, 255));
            draw_line(cx - sz * 0.12, cy - sz * 0.42, cx - sz * 0.16, cy - sz * 0.12, 0.9, Color::from_rgba(40, 48, 56, 200));
            draw_line(cx + sz * 0.12, cy - sz * 0.42, cx + sz * 0.16, cy - sz * 0.12, 0.9, Color::from_rgba(40, 48, 56, 200));
            draw_line(cx - sz * 0.28, cy - sz * 0.11, cx, cy + sz * 0.28, 0.9, sc_rgb(220, 224, 214, 255, k));
            draw_line(cx - sz * 0.10, cy - sz * 0.11, cx, cy + sz * 0.28, 0.8, sc_rgb(220, 224, 214, 255, k));
            draw_line(cx + sz * 0.10, cy - sz * 0.11, cx, cy + sz * 0.28, 0.8, sc_rgb(220, 224, 214, 255, k));
            draw_line(cx + sz * 0.28, cy - sz * 0.11, cx, cy + sz * 0.28, 0.9, sc_rgb(220, 224, 214, 255, k));
            draw_circle(cx, cy + sz * 0.28, sz * 0.07, sc_rgb(232, 198, 134, 255, k));
        }
        T::Mortars1915 | T::HeavyMortar1930 => {
            draw_rectangle(cx - sz * 0.28, cy + sz * 0.26, sz * 0.34, sz * 0.09, sc_rgb(96, 102, 110, 255, k));
            draw_line(cx - sz * 0.16, cy + sz * 0.26, cx + sz * 0.22, cy - sz * 0.22, (sz * 0.16).max(1.8), col);
            draw_line(cx + sz * 0.06, cy - sz * 0.02, cx + sz * 0.28, cy + sz * 0.32, 1.3, sc_rgb(164, 172, 180, 255, k));
            draw_line(cx + sz * 0.06, cy - sz * 0.02, cx - sz * 0.02, cy + sz * 0.32, 1.1, sc_rgb(142, 148, 156, 255, k));
            draw_circle(cx + sz * 0.32, cy - sz * 0.32, sz * 0.07, sc_rgb(244, 194, 92, 255, k));
        }
        // --- Промышленность (детализированные отдельные иконки) ---
        T::Tools1895 | T::Tools1910 | T::Tools1918 | T::Tools1924 | T::Tools1930 | T::Tools1936 => {
            let brass = sc_rgb(214, 166, 78, 255, k);
            let steel = sc_rgb(208, 218, 228, 255, k);
            let dark = Color::from_rgba(18, 24, 30, 255);
            let main_col = match id {
                T::Tools1895 => brass,
                T::Tools1910 => sc_rgb(226, 194, 112, 255, k),
                T::Tools1918 | T::Tools1924 => steel,
                _ => sc_rgb(156, 226, 232, 255, k),
            };
            draw_gear_icon(cx - sz * 0.12, cy + sz * 0.08, sz * 0.26, 8, 0.2, main_col, sc_rgb(92, 98, 108, 255, k), dark);
            draw_gear_icon(cx + sz * 0.21, cy - sz * 0.16, sz * 0.17, 6, 0.5, steel, sc_rgb(76, 84, 92, 255, k), dark);
        }
        T::Constr1895 | T::Constr1910 | T::Constr1918 | T::Constr1924 | T::Constr1930 | T::Constr1936 => {
            let crane = sc_rgb(228, 178, 72, 255, k);
            let bldg = sc_rgb(104, 112, 122, 255, k);
            let win = sc_rgb(246, 196, 98, 255, k);
            // Строящееся здание слева
            draw_rectangle(cx - sz * 0.42, cy + sz * 0.02, sz * 0.36, sz * 0.36, bldg);
            draw_rectangle(cx - sz * 0.36, cy + sz * 0.09, sz * 0.08, sz * 0.09, win);
            draw_rectangle(cx - sz * 0.22, cy + sz * 0.09, sz * 0.08, sz * 0.09, win);
            draw_rectangle(cx - sz * 0.36, cy + sz * 0.23, sz * 0.08, sz * 0.09, win);
            // Мачта и стрела башенного крана
            draw_rectangle(cx + sz * 0.10, cy - sz * 0.34, sz * 0.10, sz * 0.72, crane);
            draw_line(cx + sz * 0.10, cy - sz * 0.14, cx + sz * 0.20, cy + sz * 0.06, 0.9, Color::from_rgba(32, 30, 24, 210));
            draw_line(cx + sz * 0.20, cy - sz * 0.14, cx + sz * 0.10, cy + sz * 0.06, 0.9, Color::from_rgba(32, 30, 24, 210));
            draw_rectangle(cx - sz * 0.36, cy - sz * 0.30, sz * 0.76, sz * 0.08, crane);
            draw_rectangle(cx + sz * 0.26, cy - sz * 0.34, sz * 0.14, sz * 0.12, sc_rgb(132, 138, 146, 255, k));
            // Трос и балка
            draw_line(cx - sz * 0.24, cy - sz * 0.22, cx - sz * 0.24, cy - sz * 0.05, 1.0, WHITE);
            draw_rectangle(cx - sz * 0.34, cy - sz * 0.06, sz * 0.20, sz * 0.05, sc_rgb(198, 206, 216, 255, k));
        }
        T::ConcInd1910 | T::ConcInd1919 | T::ConcInd1928 | T::ConcInd1936 => {
            let accent = sc_rgb(242, 184, 84, 255, k);
            let brick = sc_rgb(162, 88, 60, 255, k);
            let win = sc_rgb(252, 208, 102, 255, k);
            // Три плотно стоящие трубы и массивный заводской комплекс
            for i in 0..3 {
                let fx = cx - sz * 0.28 + i as f32 * sz * 0.22;
                draw_rectangle(fx, cy - sz * 0.36, sz * 0.11, sz * 0.42, brick);
                draw_circle(fx + sz * 0.08, cy - sz * 0.42, sz * 0.06, Color::from_rgba(195, 200, 206, (125.0 * k) as u8));
            }
            draw_rectangle(cx - sz * 0.42, cy - sz * 0.02, sz * 0.84, sz * 0.38, sc_rgb(88, 78, 68, 255, k));
            draw_rectangle_lines(cx - sz * 0.42, cy - sz * 0.02, sz * 0.84, sz * 0.38, 1.0, accent);
            for i in 0..5 {
                let wx = cx - sz * 0.36 + i as f32 * sz * 0.15;
                draw_rectangle(wx, cy + sz * 0.08, sz * 0.09, sz * 0.10, win);
                draw_rectangle(wx, cy + sz * 0.22, sz * 0.09, sz * 0.08, win);
            }
        }
        T::DispInd1910 | T::DispInd1919 | T::DispInd1928 | T::DispInd1936 => {
            let steel_blue = sc_rgb(112, 184, 224, 255, k);
            let wall = sc_rgb(88, 102, 118, 255, k);
            let win = sc_rgb(232, 212, 128, 255, k);
            // Защитная дуга сверху (рассредоточение и защита от бомб)
            draw_line(cx - sz * 0.42, cy - sz * 0.14, cx, cy - sz * 0.40, 1.4, steel_blue);
            draw_line(cx, cy - sz * 0.40, cx + sz * 0.42, cy - sz * 0.14, 1.4, steel_blue);
            // Два разнесённых малых цеха
            draw_rectangle(cx - sz * 0.42, cy + sz * 0.04, sz * 0.32, sz * 0.30, wall);
            draw_rectangle(cx - sz * 0.36, cy - sz * 0.12, sz * 0.08, sz * 0.18, sc_rgb(142, 152, 164, 255, k));
            draw_rectangle(cx - sz * 0.35, cy + sz * 0.13, sz * 0.08, sz * 0.09, win);
            draw_rectangle(cx - sz * 0.22, cy + sz * 0.13, sz * 0.08, sz * 0.09, win);

            draw_rectangle(cx + sz * 0.10, cy + sz * 0.04, sz * 0.32, sz * 0.30, wall);
            draw_rectangle(cx + sz * 0.28, cy - sz * 0.12, sz * 0.08, sz * 0.18, sc_rgb(142, 152, 164, 255, k));
            draw_rectangle(cx + sz * 0.16, cy + sz * 0.13, sz * 0.08, sz * 0.09, win);
            draw_rectangle(cx + sz * 0.29, cy + sz * 0.13, sz * 0.08, sz * 0.09, win);

            // Центральный щиток защиты
            draw_triangle(vec2(cx, cy + sz * 0.22), vec2(cx - sz * 0.09, cy + sz * 0.04), vec2(cx + sz * 0.09, cy + sz * 0.04), steel_blue);
            draw_rectangle(cx - sz * 0.09, cy - sz * 0.06, sz * 0.18, sz * 0.11, steel_blue);
        }
        T::Excav1900 | T::Excav1912 | T::Excav1916 | T::Excav1923 | T::Excav1929 | T::Excav1936 => {
            let rock = sc_rgb(92, 98, 108, 255, k);
            let ore = sc_rgb(232, 178, 78, 255, k);
            let wood = sc_rgb(184, 122, 62, 255, k);
            let steel = sc_rgb(226, 234, 242, 255, k);
            // Рудная порода с жилами
            draw_triangle(vec2(cx + sz * 0.12, cy + sz * 0.02), vec2(cx - sz * 0.14, cy + sz * 0.36), vec2(cx + sz * 0.42, cy + sz * 0.36), rock);
            draw_triangle(vec2(cx + sz * 0.14, cy + sz * 0.14), vec2(cx + sz * 0.04, cy + sz * 0.30), vec2(cx + sz * 0.24, cy + sz * 0.28), ore);
            // Кирка
            draw_line(cx - sz * 0.36, cy + sz * 0.34, cx + sz * 0.12, cy - sz * 0.18, (sz * 0.10).max(1.3), wood);
            draw_line(cx - sz * 0.12, cy - sz * 0.30, cx + sz * 0.28, cy + sz * 0.04, (sz * 0.12).max(1.5), steel);
            draw_triangle(vec2(cx - sz * 0.18, cy - sz * 0.26), vec2(cx - sz * 0.06, cy - sz * 0.33), vec2(cx - sz * 0.08, cy - sz * 0.18), steel);
            draw_triangle(vec2(cx + sz * 0.34, cy + sz * 0.10), vec2(cx + sz * 0.24, cy - sz * 0.04), vec2(cx + sz * 0.18, cy + sz * 0.08), steel);
        }
        T::Refinery1914 | T::Cracking1921 => {
            let steel = sc_rgb(176, 186, 196, 255, k);
            let oil = sc_rgb(238, 178, 52, 255, k);
            // Нефтяная вышка слева
            draw_line(cx - sz * 0.18, cy - sz * 0.38, cx - sz * 0.38, cy + sz * 0.34, 1.3, steel);
            draw_line(cx - sz * 0.18, cy - sz * 0.38, cx + sz * 0.02, cy + sz * 0.34, 1.3, steel);
            draw_line(cx - sz * 0.28, cy + sz * 0.02, cx - sz * 0.08, cy + sz * 0.02, 1.0, steel);
            draw_line(cx - sz * 0.34, cy + sz * 0.20, cx - sz * 0.02, cy + sz * 0.20, 1.0, steel);
            draw_line(cx - sz * 0.24, cy - sz * 0.14, cx - sz * 0.06, cy + sz * 0.02, 0.9, steel);
            draw_line(cx - sz * 0.12, cy - sz * 0.14, cx - sz * 0.30, cy + sz * 0.02, 0.9, steel);
            // Капля нефти справа
            draw_triangle(vec2(cx + sz * 0.24, cy - sz * 0.22), vec2(cx + sz * 0.06, cy + sz * 0.12), vec2(cx + sz * 0.42, cy + sz * 0.12), oil);
            draw_circle(cx + sz * 0.24, cy + sz * 0.14, sz * 0.18, oil);
            draw_circle(cx + sz * 0.18, cy + sz * 0.10, sz * 0.045, Color::from_rgba(255, 248, 210, 220));
        }
        T::Hydrog1928 | T::SynRubber1936 => {
            draw_flask_icon(cx - sz * 0.12, cy + sz * 0.02, sz * 0.88, sc_rgb(92, 232, 182, 255, k));
            // Молекула/капля каучука
            let atom = sc_rgb(236, 198, 92, 255, k);
            draw_line(cx + sz * 0.18, cy - sz * 0.24, cx + sz * 0.34, cy - sz * 0.06, 1.1, col);
            draw_line(cx + sz * 0.34, cy - sz * 0.06, cx + sz * 0.22, cy + sz * 0.22, 1.1, col);
            draw_circle(cx + sz * 0.18, cy - sz * 0.24, sz * 0.085, atom);
            draw_circle(cx + sz * 0.34, cy - sz * 0.06, sz * 0.075, sc_rgb(112, 212, 246, 255, k));
            draw_circle(cx + sz * 0.22, cy + sz * 0.22, sz * 0.085, atom);
        }
        // --- Медицина (в ветке Наука) ---
        T::Antiseptics1895 | T::Vaccines1910 | T::BloodTransf1917 | T::Vitamins1924 | T::Sulfonamides1931 | T::Penicillin1938 => {
            let red = sc_rgb(232, 78, 76, 255, k);
            draw_rectangle(cx - sz * 0.30, cy - sz * 0.30, sz * 0.60, sz * 0.60, sc_rgb(238, 242, 246, 255, k));
            draw_rectangle_lines(cx - sz * 0.30, cy - sz * 0.30, sz * 0.60, sz * 0.60, 1.0, red);
            draw_rectangle(cx - sz * 0.085, cy - sz * 0.21, sz * 0.17, sz * 0.42, red);
            draw_rectangle(cx - sz * 0.21, cy - sz * 0.085, sz * 0.42, sz * 0.17, red);
        }
        // --- Остальные по рядам веток ---
        T::PowerGrid1910 => {
            let bolt = sc_rgb(252, 218, 92, 255, k);
            draw_line(cx, cy - sz * 0.38, cx - sz * 0.26, cy + sz * 0.36, 1.2, col);
            draw_line(cx, cy - sz * 0.38, cx + sz * 0.26, cy + sz * 0.36, 1.2, col);
            draw_line(cx - sz * 0.34, cy - sz * 0.16, cx + sz * 0.34, cy - sz * 0.16, 1.3, col);
            draw_line(cx - sz * 0.28, cy + sz * 0.06, cx + sz * 0.28, cy + sz * 0.06, 1.1, col);
            draw_triangle(vec2(cx + sz * 0.08, cy - sz * 0.26), vec2(cx - sz * 0.08, cy), vec2(cx + sz * 0.06, cy), bolt);
            draw_triangle(vec2(cx + sz * 0.04, cy - sz * 0.02), vec2(cx - sz * 0.10, cy + sz * 0.24), vec2(cx + sz * 0.10, cy - sz * 0.02), bolt);
        }
        T::RadioPhys1920 => {
            let wave = sc_rgb(122, 232, 246, 255, k);
            draw_circle(cx, cy, sz * 0.10, wave);
            draw_circle_lines(cx, cy, sz * 0.22, 1.1, wave);
            draw_circle_lines(cx, cy, sz * 0.34, 1.0, col);
        }
        T::Computers1940 => {
            draw_rectangle(cx - sz * 0.34, cy - sz * 0.30, sz * 0.68, sz * 0.60, sc_rgb(66, 76, 88, 255, k));
            draw_rectangle_lines(cx - sz * 0.34, cy - sz * 0.30, sz * 0.68, sz * 0.60, 1.0, col);
            for r in 0..3 {
                for c in 0..4 {
                    let lc = if (r + c) % 2 == 0 { sc_rgb(104, 242, 152, 255, k) } else { sc_rgb(248, 198, 92, 255, k) };
                    draw_circle(cx - sz * 0.21 + c as f32 * sz * 0.14, cy - sz * 0.16 + r as f32 * sz * 0.16, sz * 0.04, lc);
                }
            }
        }
        T::Optics1910 | T::Rangefinder1923 => {
            let lens = sc_rgb(122, 212, 242, 255, k);
            draw_circle_lines(cx, cy, sz * 0.32, 1.5, col);
            draw_circle(cx, cy, sz * 0.24, Color::from_rgba(24, 52, 68, 220));
            draw_line(cx - sz * 0.32, cy, cx + sz * 0.32, cy, 0.9, lens);
            draw_line(cx, cy - sz * 0.32, cx, cy + sz * 0.32, 0.9, lens);
            draw_circle(cx - sz * 0.08, cy - sz * 0.08, sz * 0.055, WHITE);
        }
        T::Explosives1895 => {
            let spark = sc_rgb(248, 178, 72, 255, k);
            draw_rectangle(cx - sz * 0.16, cy - sz * 0.06, sz * 0.32, sz * 0.40, sc_rgb(112, 118, 126, 255, k));
            draw_triangle(vec2(cx, cy - sz * 0.32), vec2(cx - sz * 0.16, cy - sz * 0.06), vec2(cx + sz * 0.16, cy - sz * 0.06), spark);
            draw_circle(cx, cy - sz * 0.34, sz * 0.08, sc_rgb(255, 228, 130, 255, k));
        }
        T::Stormtroop1924 => {
            draw_rifle_detailed(cx, cy, sz, k, col);
            draw_circle(cx + sz * 0.28, cy + sz * 0.24, sz * 0.14, sc_rgb(242, 166, 62, 255, k));
        }
        T::VacuumTubes1927 => {
            let glass = sc_rgb(166, 224, 246, 255, k);
            let warm = sc_rgb(248, 166, 72, 255, k);
            draw_rectangle(cx - sz * 0.18, cy - sz * 0.28, sz * 0.36, sz * 0.48, Color::from_rgba(32, 48, 56, 230));
            draw_circle(cx, cy - sz * 0.28, sz * 0.18, Color::from_rgba(32, 48, 56, 230));
            draw_rectangle_lines(cx - sz * 0.18, cy - sz * 0.28, sz * 0.36, sz * 0.48, 1.0, glass);
            draw_circle(cx, cy - sz * 0.04, sz * 0.08, warm);
            draw_rectangle(cx - sz * 0.22, cy + sz * 0.18, sz * 0.44, sz * 0.12, sc_rgb(122, 128, 136, 255, k));
            draw_line(cx - sz * 0.12, cy + sz * 0.30, cx - sz * 0.12, cy + sz * 0.40, 1.2, col);
            draw_line(cx, cy + sz * 0.30, cx, cy + sz * 0.40, 1.2, col);
            draw_line(cx + sz * 0.12, cy + sz * 0.30, cx + sz * 0.12, cy + sz * 0.40, 1.2, col);
        }
        T::EarlyRadar1934 => {
            let wave = sc_rgb(104, 242, 166, 255, k);
            draw_circle_lines(cx - sz * 0.06, cy + sz * 0.08, sz * 0.24, 1.2, wave);
            draw_circle_lines(cx - sz * 0.06, cy + sz * 0.08, sz * 0.38, 1.0, col);
            draw_line(cx - sz * 0.06, cy + sz * 0.08, cx + sz * 0.26, cy - sz * 0.20, 1.5, wave);
            draw_circle(cx + sz * 0.20, cy - sz * 0.10, sz * 0.055, sc_rgb(248, 224, 92, 255, k));
        }
        T::ChemInd1916 | T::Polymers1930 | T::SyntheticsChem1936 => draw_flask_icon(cx, cy, sz, sc_rgb(104, 238, 186, 255, k)),
        _ => match (d.branch, d.row) {
            (B::Infantry, 1) => {
                // Пулемёт на треноге с кожухом и патронным коробом
                draw_rectangle(cx - sz * 0.34, cy - sz * 0.12, sz * 0.56, sz * 0.16, col);
                draw_line(cx + sz * 0.22, cy - sz * 0.04, cx + sz * 0.44, cy - sz * 0.04, 1.8, sc_rgb(220, 226, 232, 255, k));
                draw_rectangle(cx - sz * 0.22, cy + sz * 0.04, sz * 0.16, sz * 0.14, sc_rgb(168, 128, 66, 255, k));
                draw_line(cx - sz * 0.04, cy + sz * 0.04, cx - sz * 0.28, cy + sz * 0.34, 1.4, col);
                draw_line(cx - sz * 0.04, cy + sz * 0.04, cx + sz * 0.24, cy + sz * 0.34, 1.4, col);
            }
            (B::Support, 0) => {
                // Сапёры: скрещённые лопата и кирка
                let wood = sc_rgb(184, 122, 62, 255, k);
                let steel = sc_rgb(218, 226, 234, 255, k);
                draw_line(cx - sz * 0.30, cy + sz * 0.30, cx + sz * 0.24, cy - sz * 0.24, 1.6, wood);
                draw_triangle(vec2(cx + sz * 0.34, cy - sz * 0.34), vec2(cx + sz * 0.14, cy - sz * 0.28), vec2(cx + sz * 0.28, cy - sz * 0.14), steel);
                draw_line(cx + sz * 0.28, cy + sz * 0.28, cx - sz * 0.20, cy - sz * 0.20, 1.4, wood);
                draw_line(cx - sz * 0.34, cy - sz * 0.06, cx - sz * 0.02, cy - sz * 0.34, 1.8, steel);
            }
            (B::Support, 1) => {
                // Разведка: бинокль с бликом линз
                let lens = sc_rgb(112, 212, 242, 255, k);
                draw_rectangle(cx - sz * 0.08, cy - sz * 0.12, sz * 0.16, sz * 0.12, col);
                draw_circle(cx - sz * 0.20, cy + sz * 0.04, sz * 0.19, sc_rgb(56, 66, 76, 255, k));
                draw_circle(cx + sz * 0.20, cy + sz * 0.04, sz * 0.19, sc_rgb(56, 66, 76, 255, k));
                draw_circle(cx - sz * 0.20, cy + sz * 0.04, sz * 0.13, lens);
                draw_circle(cx + sz * 0.20, cy + sz * 0.04, sz * 0.13, lens);
                draw_circle(cx - sz * 0.24, cy, sz * 0.045, WHITE);
                draw_circle(cx + sz * 0.16, cy, sz * 0.045, WHITE);
            }
            (B::Support, 2) => {
                let red = sc_rgb(232, 82, 80, 255, k);
                draw_rectangle(cx - sz * 0.30, cy - sz * 0.30, sz * 0.60, sz * 0.60, sc_rgb(240, 244, 248, 255, k));
                draw_rectangle(cx - sz * 0.085, cy - sz * 0.21, sz * 0.17, sz * 0.42, red);
                draw_rectangle(cx - sz * 0.21, cy - sz * 0.085, sz * 0.42, sz * 0.17, red);
            }
            (B::Support, 3) => {
                // Снабжение: деревянный ящик с диагональной планкой
                let wood = sc_rgb(176, 128, 74, 255, k);
                draw_rectangle(cx - sz * 0.34, cy - sz * 0.26, sz * 0.68, sz * 0.52, wood);
                draw_rectangle_lines(cx - sz * 0.34, cy - sz * 0.26, sz * 0.68, sz * 0.52, 1.4, sc_rgb(84, 58, 32, 255, k));
                draw_line(cx - sz * 0.32, cy + sz * 0.24, cx + sz * 0.32, cy - sz * 0.24, 1.4, sc_rgb(108, 74, 38, 255, k));
                draw_line(cx - sz * 0.34, cy, cx + sz * 0.34, cy, 1.0, col);
            }
            (B::Support, 4) => {
                // Связь: радиомачта и волны
                let wave = sc_rgb(122, 232, 242, 255, k);
                draw_line(cx, cy + sz * 0.34, cx, cy - sz * 0.20, 1.5, col);
                draw_line(cx - sz * 0.18, cy + sz * 0.34, cx, cy - sz * 0.10, 1.0, col);
                draw_line(cx + sz * 0.18, cy + sz * 0.34, cx, cy - sz * 0.10, 1.0, col);
                draw_circle(cx, cy - sz * 0.22, sz * 0.06, wave);
                draw_circle_lines(cx, cy - sz * 0.22, sz * 0.17, 1.0, wave);
                draw_circle_lines(cx, cy - sz * 0.22, sz * 0.29, 0.9, col);
            }
            (B::Armor, 0) => {
                // Броневик
                draw_rectangle(cx - sz * 0.34, cy - sz * 0.08, sz * 0.68, sz * 0.24, col);
                draw_rectangle(cx - sz * 0.18, cy - sz * 0.26, sz * 0.30, sz * 0.18, col);
                draw_line(cx + sz * 0.12, cy - sz * 0.18, cx + sz * 0.40, cy - sz * 0.18, 1.3, WHITE);
                draw_circle(cx - sz * 0.20, cy + sz * 0.20, sz * 0.11, sc_rgb(44, 48, 52, 255, k));
                draw_circle(cx + sz * 0.22, cy + sz * 0.20, sz * 0.11, sc_rgb(44, 48, 52, 255, k));
                draw_circle(cx - sz * 0.20, cy + sz * 0.20, sz * 0.05, col);
                draw_circle(cx + sz * 0.22, cy + sz * 0.20, sz * 0.05, col);
            }
            (B::Armor, 1) => {
                // Грузовик / мотопехота / БТР
                draw_rectangle(cx - sz * 0.40, cy - sz * 0.16, sz * 0.48, sz * 0.30, sc_rgb(138, 152, 118, 255, k));
                draw_rectangle(cx + sz * 0.08, cy - sz * 0.06, sz * 0.28, sz * 0.20, col);
                draw_rectangle(cx + sz * 0.16, cy - sz * 0.02, sz * 0.14, sz * 0.08, sc_rgb(122, 198, 224, 255, k));
                draw_circle(cx - sz * 0.22, cy + sz * 0.20, sz * 0.10, sc_rgb(44, 48, 52, 255, k));
                draw_circle(cx + sz * 0.20, cy + sz * 0.20, sz * 0.10, sc_rgb(44, 48, 52, 255, k));
            }
            (B::Armor, 5) | (B::Armor, 6) | (B::Armor, 7) => {
                let heavy = matches!(id, T::TankHeavy1933 | T::TankHeavy1942 | T::TankEarlyMed1934 | T::TankMed1939);
                draw_tank_detailed(cx, cy, sz, k, col, heavy);
            }
            (B::Air, 0) => {
                // Дирижабль
                draw_rectangle(cx - sz * 0.28, cy - sz * 0.18, sz * 0.56, sz * 0.30, col);
                draw_circle(cx - sz * 0.28, cy - sz * 0.03, sz * 0.15, col);
                draw_circle(cx + sz * 0.28, cy - sz * 0.03, sz * 0.15, col);
                draw_line(cx - sz * 0.36, cy - sz * 0.03, cx + sz * 0.36, cy - sz * 0.03, 0.8, Color::from_rgba(32, 38, 46, 150));
                draw_triangle(vec2(cx - sz * 0.30, cy - sz * 0.18), vec2(cx - sz * 0.44, cy - sz * 0.30), vec2(cx - sz * 0.44, cy - sz * 0.12), sc_rgb(176, 184, 196, 255, k));
                draw_rectangle(cx - sz * 0.08, cy + sz * 0.13, sz * 0.18, sz * 0.09, sc_rgb(76, 84, 96, 255, k));
            }
            (B::Air, 1) => draw_plane_detailed(cx, cy, sz, k, col, false),
            (B::Air, 2) => {
                draw_plane_detailed(cx, cy - sz * 0.04, sz * 0.92, k, col, false);
                draw_circle(cx - sz * 0.16, cy + sz * 0.22, sz * 0.055, sc_rgb(242, 118, 72, 255, k));
                draw_circle(cx + sz * 0.16, cy + sz * 0.22, sz * 0.055, sc_rgb(242, 118, 72, 255, k));
            }
            (B::Air, 3) => draw_plane_detailed(cx, cy, sz, k, col, true),
            (B::Air, 4) => {
                draw_plane_detailed(cx, cy - sz * 0.06, sz * 0.92, k, sc_rgb(186, 206, 214, 255, k), true);
                draw_rectangle(cx - sz * 0.09, cy + sz * 0.24, sz * 0.18, sz * 0.13, sc_rgb(198, 152, 86, 255, k));
            }
            (B::Navy, 0) => draw_ship_detailed(cx, cy, sz, k, col, 2, false),
            (B::Navy, 1) => draw_ship_detailed(cx, cy, sz, k, col, 3, false),
            (B::Navy, 2) => draw_ship_detailed(cx, cy, sz, k, col, 2, true),
            (B::Navy, 3) => {
                // Подлодка
                let water = Color::from_rgba(92, 168, 208, (185.0 * k) as u8);
                draw_rectangle(cx - sz * 0.34, cy + sz * 0.02, sz * 0.68, sz * 0.18, col);
                draw_circle(cx - sz * 0.34, cy + sz * 0.11, sz * 0.09, col);
                draw_circle(cx + sz * 0.34, cy + sz * 0.11, sz * 0.09, col);
                draw_rectangle(cx - sz * 0.08, cy - sz * 0.14, sz * 0.18, sz * 0.17, col);
                draw_line(cx + sz * 0.02, cy - sz * 0.14, cx + sz * 0.02, cy - sz * 0.28, 1.2, sc_rgb(220, 228, 236, 255, k));
                draw_line(cx - sz * 0.44, cy + sz * 0.22, cx + sz * 0.44, cy + sz * 0.22, 1.2, water);
            }
            (B::Navy, 4) => {
                // Авианосец
                let deck = sc_rgb(104, 114, 126, 255, k);
                draw_rectangle(cx - sz * 0.44, cy - sz * 0.06, sz * 0.88, sz * 0.11, deck);
                draw_line(cx - sz * 0.38, cy - sz * 0.01, cx + sz * 0.38, cy - sz * 0.01, 0.9, sc_rgb(248, 212, 104, 255, k));
                draw_rectangle(cx + sz * 0.14, cy - sz * 0.22, sz * 0.12, sz * 0.16, col);
                draw_rectangle(cx - sz * 0.34, cy + sz * 0.05, sz * 0.68, sz * 0.19, sc_rgb(76, 106, 128, 255, k));
                draw_line(cx - sz * 0.44, cy + sz * 0.25, cx + sz * 0.44, cy + sz * 0.25, 1.2, Color::from_rgba(92, 168, 208, (185.0 * k) as u8));
            }
            // Артиллерия / ПТО / ПВО (детализированные, симметричные)
            (B::Artillery, 0) => {
                // Полевая гаубица: станина, щит, ствол с дульным тормозом, спицованное колесо
                let wood = sc_rgb(138, 108, 72, 255, k);
                let steel = sc_rgb(218, 226, 236, 255, k);
                let dark = sc_rgb(56, 64, 74, 255, k);
                draw_line(cx - sz * 0.40, cy + sz * 0.26, cx + sz * 0.04, cy + sz * 0.10, (sz * 0.10).max(1.4), wood);
                draw_rectangle(cx - sz * 0.43, cy + sz * 0.20, sz * 0.07, sz * 0.11, dark);
                draw_line(cx - sz * 0.10, cy + sz * 0.02, cx + sz * 0.38, cy - sz * 0.22, (sz * 0.12).max(1.6), steel);
                draw_line(cx - sz * 0.06, cy + sz * 0.09, cx + sz * 0.16, cy - sz * 0.02, (sz * 0.08).max(1.1), dark);
                draw_rectangle(cx + sz * 0.35, cy - sz * 0.26, sz * 0.09, sz * 0.09, steel);
                draw_rectangle(cx - sz * 0.07, cy - sz * 0.13, sz * 0.10, sz * 0.24, col);
                draw_circle(cx + sz * 0.02, cy + sz * 0.14, sz * 0.17, dark);
                draw_circle_lines(cx + sz * 0.02, cy + sz * 0.14, sz * 0.17, 1.3, col);
                draw_circle(cx + sz * 0.02, cy + sz * 0.14, sz * 0.06, sc_rgb(228, 192, 108, 255, k));
            }
            (B::Artillery, 1) => {
                // ПТО: длинный низкий ствол, наклонный бронещит, раздвижные станины
                let steel = sc_rgb(222, 232, 242, 255, k);
                let dark = sc_rgb(48, 56, 66, 255, k);
                draw_line(cx - sz * 0.42, cy + sz * 0.24, cx - sz * 0.04, cy + sz * 0.14, (sz * 0.09).max(1.3), col);
                draw_line(cx - sz * 0.14, cy + sz * 0.02, cx + sz * 0.44, cy - sz * 0.06, (sz * 0.095).max(1.4), steel);
                draw_rectangle(cx + sz * 0.40, cy - sz * 0.11, sz * 0.08, sz * 0.10, steel);
                draw_triangle(
                    vec2(cx - sz * 0.12, cy - sz * 0.17),
                    vec2(cx + sz * 0.04, cy - sz * 0.13),
                    vec2(cx - sz * 0.02, cy + sz * 0.15),
                    col,
                );
                draw_circle(cx - sz * 0.04, cy + sz * 0.17, sz * 0.13, dark);
                draw_circle_lines(cx - sz * 0.04, cy + sz * 0.17, sz * 0.13, 1.2, steel);
            }
            (B::Artillery, 2) | (B::Navy, 7) => {
                // Зенитное орудие ПВО: тренога/тумба, щит и ровная спаренная пара стволов вверх
                let steel = sc_rgb(224, 234, 244, 255, k);
                let dark = sc_rgb(56, 66, 78, 255, k);
                let base_c = sc_rgb(104, 118, 134, 255, k);
                // Устойчивая платформа и тренога
                draw_line(cx - sz * 0.34, cy + sz * 0.30, cx, cy + sz * 0.12, (sz * 0.08).max(1.2), base_c);
                draw_line(cx + sz * 0.34, cy + sz * 0.30, cx, cy + sz * 0.12, (sz * 0.08).max(1.2), base_c);
                draw_rectangle(cx - sz * 0.36, cy + sz * 0.27, sz * 0.72, sz * 0.07, dark);
                // Тумба и башенка
                draw_rectangle(cx - sz * 0.13, cy + sz * 0.02, sz * 0.26, sz * 0.16, col);
                draw_circle(cx, cy + sz * 0.04, sz * 0.11, dark);
                // Ровные параллельные зенитные стволы
                draw_line(cx - sz * 0.06, cy + sz * 0.02, cx + sz * 0.22, cy - sz * 0.30, (sz * 0.075).max(1.2), steel);
                draw_line(cx + sz * 0.04, cy + sz * 0.07, cx + sz * 0.32, cy - sz * 0.25, (sz * 0.075).max(1.2), steel);
                // Кольцевой прицел / вспышка
                draw_circle(cx + sz * 0.28, cy - sz * 0.29, sz * 0.055, sc_rgb(248, 206, 98, 255, k));
            }
            // Модули флота (ряды 5..=11 — каждый тип отдельно!)
            (B::Navy, 5) => {
                // Корабельные батареи (башня с длинными стволами)
                draw_rectangle(cx - sz * 0.28, cy - sz * 0.06, sz * 0.42, sz * 0.24, col);
                draw_line(cx + sz * 0.12, cy - sz * 0.01, cx + sz * 0.42, cy - sz * 0.12, (sz * 0.11).max(1.4), WHITE);
                draw_line(cx + sz * 0.12, cy + sz * 0.09, cx + sz * 0.42, cy - sz * 0.02, (sz * 0.11).max(1.4), WHITE);
            }
            (B::Navy, 6) => {
                // Торпеда
                draw_rectangle(cx - sz * 0.34, cy - sz * 0.08, sz * 0.62, sz * 0.16, col);
                draw_triangle(vec2(cx + sz * 0.28, cy - sz * 0.08), vec2(cx + sz * 0.44, cy), vec2(cx + sz * 0.28, cy + sz * 0.08), sc_rgb(242, 118, 86, 255, k));
                draw_line(cx - sz * 0.42, cy - sz * 0.12, cx - sz * 0.32, cy, 1.2, sc_rgb(122, 224, 248, 255, k));
                draw_line(cx - sz * 0.42, cy + sz * 0.12, cx - sz * 0.32, cy, 1.2, sc_rgb(122, 224, 248, 255, k));
            }
            (B::Navy, 8) => {
                // ПЛО: глубинная бомба
                draw_rectangle(cx - sz * 0.20, cy - sz * 0.26, sz * 0.40, sz * 0.52, sc_rgb(92, 132, 162, 255, k));
                draw_line(cx - sz * 0.20, cy, cx + sz * 0.20, cy, 1.2, col);
                draw_circle(cx, cy - sz * 0.12, sz * 0.07, WHITE);
            }
            (B::Navy, 9) => {
                // Бронепояс (щит)
                draw_triangle(vec2(cx, cy - sz * 0.32), vec2(cx - sz * 0.30, cy - sz * 0.14), vec2(cx + sz * 0.30, cy - sz * 0.14), col);
                draw_triangle(vec2(cx - sz * 0.30, cy - sz * 0.14), vec2(cx + sz * 0.30, cy - sz * 0.14), vec2(cx, cy + sz * 0.34), sc_rgb(138, 164, 188, 255, k));
            }
            (B::Navy, 10) => {
                // Спец. модули (СУО / мины / бункеры)
                draw_circle_lines(cx, cy, sz * 0.26, 1.4, col);
                draw_line(cx - sz * 0.32, cy, cx + sz * 0.32, cy, 1.0, col);
                draw_line(cx, cy - sz * 0.32, cx, cy + sz * 0.32, 1.0, col);
                draw_circle(cx, cy, sz * 0.07, sc_rgb(248, 206, 98, 255, k));
            }
            (B::Navy, 11) | (B::Air, 7) => {
                // Двигатель / турбина (шестерёнка)
                draw_gear_icon(cx, cy, sz * 0.30, 8, 0.2, col, sc_rgb(76, 86, 98, 255, k), Color::from_rgba(18, 24, 30, 255));
            }
            // Модули авиации (ряды 5..=10 — каждый тип отдельно!)
            (B::Air, 5) => draw_rifle_detailed(cx, cy, sz, k, col),
            (B::Air, 6) => {
                // Авиабомба
                draw_rectangle(cx - sz * 0.26, cy - sz * 0.10, sz * 0.44, sz * 0.20, col);
                draw_circle(cx + sz * 0.18, cy, sz * 0.10, sc_rgb(242, 136, 78, 255, k));
                draw_triangle(vec2(cx - sz * 0.26, cy - sz * 0.10), vec2(cx - sz * 0.40, cy - sz * 0.22), vec2(cx - sz * 0.40, cy + sz * 0.22), col);
            }
            (B::Air, 8) => {
                // Защита / бронекабина
                draw_triangle(vec2(cx, cy - sz * 0.32), vec2(cx - sz * 0.30, cy - sz * 0.14), vec2(cx + sz * 0.30, cy - sz * 0.14), col);
                draw_triangle(vec2(cx - sz * 0.30, cy - sz * 0.14), vec2(cx + sz * 0.30, cy - sz * 0.14), vec2(cx, cy + sz * 0.32), sc_rgb(122, 146, 168, 255, k));
            }
            (B::Air, 9) => {
                // Топливные баки
                draw_rectangle(cx - sz * 0.24, cy - sz * 0.24, sz * 0.48, sz * 0.48, sc_rgb(218, 162, 72, 255, k));
                draw_rectangle_lines(cx - sz * 0.24, cy - sz * 0.24, sz * 0.48, sz * 0.48, 1.1, col);
                draw_line(cx - sz * 0.12, cy - sz * 0.12, cx + sz * 0.12, cy + sz * 0.12, 1.2, sc_rgb(255, 226, 152, 255, k));
            }
            (B::Air, 10) => {
                // Фотокамера
                draw_rectangle(cx - sz * 0.30, cy - sz * 0.20, sz * 0.60, sz * 0.42, col);
                draw_circle(cx, cy + sz * 0.02, sz * 0.16, Color::from_rgba(24, 34, 44, 255));
                draw_circle(cx, cy + sz * 0.02, sz * 0.10, sc_rgb(112, 214, 246, 255, k));
            }
            _ => draw_branch_icon(d.branch, cx, cy, sz, col),
        },
    }
}


pub fn draw_research_panel(
    state: &ResearchState,
    current_year: i32,
    active_branch: TechBranch,
    subtab: u8,
    scroll: &mut Vec2,
    selected: Option<TechId>,
    s: f32,
    tap: Option<Vec2>,
    font: Option<&Font>,
) -> ResearchUiAction {
    let mut act = ResearchUiAction::None;

    let dx = 10.0 * s;
    let dy = 66.0 * s;
    let dw = 472.0 * s;
    let dh = 388.0 * s;

    // Рамка панели
    draw_rectangle(dx + 3.0 * s, dy + 4.0 * s, dw, dh, Color::from_rgba(0, 0, 0, 128));
    draw_rectangle(dx, dy, dw, dh, Color::from_rgba(14, 18, 22, 246));
    draw_rectangle_lines(dx, dy, dw, dh, 1.8 * s, Color::from_rgba(168, 140, 78, 242));

    // Шапка
    draw_rectangle(dx + 2.0 * s, dy + 2.0 * s, dw - 4.0 * s, 26.0 * s, Color::from_rgba(24, 30, 34, 250));
    draw_line(dx, dy + 28.0 * s, dx + dw, dy + 28.0 * s, 1.2 * s, Color::from_rgba(140, 118, 70, 230));
    draw_flask_icon(dx + 16.0 * s, dy + 15.0 * s, 17.5 * s, Color::from_rgba(104, 238, 186, 255));
    r_txt("НАУКА", dx + 30.0 * s, dy + 19.5 * s, 14.0 * s, GOLD, font);
    r_txt(
        &format!("{} г.  ·  +{:.0}%  ·  Яч: {}/{}", current_year, state.research_speed_bonus() * 100.0, state.slots.len(), state.max_slots),
        dx + 102.0 * s,
        dy + 19.0 * s,
        11.0 * s,
        Color::from_rgba(142, 228, 212, 255),
        font,
    );
    let cx_btn = dx + dw - 30.0 * s;
    draw_rectangle(cx_btn, dy + 4.0 * s, 24.0 * s, 20.0 * s, Color::from_rgba(44, 34, 34, 245));
    draw_rectangle_lines(cx_btn, dy + 4.0 * s, 24.0 * s, 20.0 * s, 1.0 * s, Color::from_rgba(168, 108, 92, 230));
    r_txt_c("X", cx_btn + 12.0 * s, dy + 18.0 * s, 11.5 * s, WHITE, font);
    if hit(tap, cx_btn, dy + 4.0 * s, 24.0 * s, 20.0 * s) {
        return ResearchUiAction::Close;
    }

    // Полоса из 5 слотов исследований
    let sy = dy + 32.0 * s;
    let sh = 40.0 * s;
    let sgap = 4.0 * s;
    let slot_w = (dw - 16.0 * s - 4.0 * sgap) / 5.0;
    for i in 0..5usize {
        let sx = dx + 8.0 * s + i as f32 * (slot_w + sgap);
        if i >= state.max_slots as usize {
            draw_rectangle(sx, sy, slot_w, sh, Color::from_rgba(18, 21, 26, 225));
            draw_rectangle_lines(sx, sy, slot_w, sh, 1.0 * s, Color::from_rgba(58, 62, 68, 210));
            draw_lock_mini(sx + slot_w * 0.5, sy + 16.0 * s, 15.0 * s, GRAY);
            r_txt_c(&format!("Фокус #{}", i + 1), sx + slot_w * 0.5, sy + 34.0 * s, 8.8 * s, GRAY, font);
        } else if let Some(sl) = state.slots.get(i) {
            let d = tech_def(sl.tech);
            let pct = (sl.progress / sl.work_cost).clamp(0.0, 1.0);
            let step = (1.0 + state.research_speed_bonus()).max(0.1);
            let days_left = ((sl.work_cost - sl.progress).max(0.0) / step).ceil() as u32;
            draw_rectangle(sx, sy, slot_w, sh, Color::from_rgba(24, 42, 48, 248));
            draw_rectangle_lines(sx, sy, slot_w, sh, 1.4 * s, GOLD);
            draw_tech_icon(sl.tech, sx + 17.0 * s, sy + 17.0 * s, 19.5 * s, Color::from_rgba(155, 242, 218, 255));
            r_txt(&format!("{}", d.year), sx + 32.0 * s, sy + 15.0 * s, 10.4 * s, WHITE, font);
            r_txt(&format!("{}д", days_left), sx + 32.0 * s, sy + 27.5 * s, 9.4 * s, GOLD, font);
            draw_rectangle(sx + 3.0 * s, sy + sh - 6.0 * s, slot_w - 6.0 * s, 4.0 * s, Color::from_rgba(14, 22, 28, 255));
            draw_rectangle(sx + 3.0 * s, sy + sh - 6.0 * s, (slot_w - 6.0 * s) * pct, 4.0 * s, Color::from_rgba(92, 228, 152, 255));
            if hit(tap, sx, sy, slot_w, sh) {
                act = ResearchUiAction::SelectTech(sl.tech);
            }
        } else {
            draw_rectangle(sx, sy, slot_w, sh, Color::from_rgba(22, 32, 26, 238));
            draw_rectangle_lines(sx, sy, slot_w, sh, 1.0 * s, Color::from_rgba(88, 156, 102, 215));
            let px = sx + slot_w * 0.5;
            let py = sy + 16.0 * s;
            draw_line(px - 6.0 * s, py, px + 6.0 * s, py, 2.0 * s, Color::from_rgba(122, 232, 134, 255));
            draw_line(px, py - 6.0 * s, px, py + 6.0 * s, 2.0 * s, Color::from_rgba(122, 232, 134, 255));
            r_txt_c("СВОБ.", px, sy + 34.0 * s, 8.8 * s, Color::from_rgba(148, 222, 156, 255), font);
        }
    }

    // 8 вкладок веток с проработанными иконками (как в HoI4, добавлена АРТ)
    let ty = dy + 76.0 * s;
    let th = 34.0 * s;
    let tgap = 2.5 * s;
    let tab_w = (dw - 16.0 * s - 7.0 * tgap) / 8.0;
    for (bi, &br) in TechBranch::all().iter().enumerate() {
        let tx = dx + 8.0 * s + bi as f32 * (tab_w + tgap);
        let is_act = br == active_branch;
        draw_rectangle(
            tx,
            ty,
            tab_w,
            th,
            if is_act { Color::from_rgba(68, 56, 32, 250) } else { Color::from_rgba(26, 32, 38, 245) },
        );
        if is_act {
            draw_rectangle(tx, ty + th - 2.5 * s, tab_w, 2.5 * s, GOLD);
        }
        draw_rectangle_lines(
            tx,
            ty,
            tab_w,
            th,
            if is_act { 1.4 * s } else { 1.0 * s },
            if is_act { GOLD } else { Color::from_rgba(74, 82, 92, 225) },
        );
        let ic_col = if is_act { GOLD } else { Color::from_rgba(204, 214, 222, 245) };
        draw_branch_icon(br, tx + tab_w * 0.5, ty + 12.5 * s, 18.0 * s, ic_col);
        r_txt_c(br.short_label(), tx + tab_w * 0.5, ty + 29.8 * s, 8.2 * s, if is_act { GOLD } else { LIGHTGRAY }, font);
        if hit(tap, tx, ty, tab_w, th) {
            act = ResearchUiAction::SelectBranch(br);
        }
    }

    // Сетка карточек активной ветки + HoI4 полоса годов и переключатель «КОРПУСА / МОДУЛИ»
    let gy = dy + 114.0 * s;
    let gh = 214.0 * s;
    let gx_base = dx + 8.0 * s;
    let gw = dw - 16.0 * s;
    draw_rectangle(gx_base, gy, gw, gh, Color::from_rgba(18, 22, 28, 234));
    draw_rectangle_lines(gx_base, gy, gw, gh, 1.0 * s, Color::from_rgba(68, 76, 86, 215));

    let has_mods = active_branch.has_modules_subtab();
    let is_mod_view = has_mods && subtab == 1;
    let hdr_h = if has_mods { 20.0 * s } else { 14.0 * s };
    let grid_top = gy + hdr_h;
    let grid_h = gh - hdr_h;

    if has_mods {
        let bw_sub = 94.0 * s;
        let bh_sub = 16.0 * s;
        let by_sub = gy + 2.0 * s;
        let (lbl0, lbl1) = active_branch.subtab_labels();
        for (si, lbl) in [(0u8, lbl0), (1u8, lbl1)] {
            let bx_sub = gx_base + 7.0 * s + si as f32 * (bw_sub + 4.0 * s);
            let is_sact = subtab == si;
            draw_rectangle(
                bx_sub,
                by_sub,
                bw_sub,
                bh_sub,
                if is_sact { Color::from_rgba(68, 56, 32, 250) } else { Color::from_rgba(24, 30, 38, 240) },
            );
            draw_rectangle_lines(
                bx_sub,
                by_sub,
                bw_sub,
                bh_sub,
                if is_sact { 1.3 * s } else { 0.9 * s },
                if is_sact { GOLD } else { Color::from_rgba(74, 86, 98, 220) },
            );
            r_txt_c(lbl, bx_sub + bw_sub * 0.5, by_sub + 11.4 * s, 8.6 * s, if is_sact { GOLD } else { LIGHTGRAY }, font);
            if hit(tap, bx_sub, by_sub, bw_sub, bh_sub) {
                act = ResearchUiAction::SelectSubtab(si);
            }
        }
        let hint = "Листайте пальцем / мышкой ↔ ↕";
        r_txt_fit(
            hint,
            gx_base + 206.0 * s,
            gy + 13.4 * s,
            gw - 214.0 * s,
            8.2 * s,
            7.0 * s,
            Color::from_rgba(164, 184, 200, 225),
            font,
        );
    } else {
        // Компактная полоса эпох/годов (как на скриншоте HoI4)
        let years_bar = ["1900", "1910", "1918", "1924", "1936", "1942"];
        let yb_w = (gw - 14.0 * s) / years_bar.len() as f32;
        for (yi, ylbl) in years_bar.iter().enumerate() {
            r_txt_c(ylbl, gx_base + 7.0 * s + (yi as f32 + 0.5) * yb_w, gy + 10.6 * s, 7.8 * s, Color::from_rgba(148, 162, 176, 205), font);
        }
        draw_line(gx_base + 4.0 * s, grid_top, gx_base + gw - 4.0 * s, grid_top, 0.8 * s, Color::from_rgba(62, 70, 80, 180));
    }

    let is_ind = active_branch == B::Industry;
    let row_min: u8 = if is_mod_view { 5 } else { 0 };
    let row_max: u8 = match (active_branch, is_mod_view) {
        (B::Navy, true) => 11,  // ОРУД..ДВИГ (7 рядов, листаются пальцем!)
        (B::Air, true) => 10,   // ПУЛ..КАМ. (6 рядов, листаются пальцем!)
        (B::Armor, true) => 7,  // ЛЁГК, СРЕД, ТЯЖ (3 ряда)
        (B::Armor, false) => 1, // АВТО, БТР (2 ряда)
        _ => active_branch.rows().saturating_sub(1),
    };

    let show_row_labels = is_mod_view || active_branch == B::Armor;
    let row_lbl_w = if show_row_labels { 38.0 * s } else { 0.0 };

    let rows = (row_max - row_min + 1) as usize;
    let cols = match (active_branch, is_mod_view) {
        (B::Navy, true) | (B::Air, true) | (B::Armor, _) => 5usize,
        _ => active_branch.cols() as usize,
    };
    let cgap = if is_ind { 4.0 * s } else { 10.0 * s };
    let rgap = if is_ind { 4.5 * s } else { 8.0 * s };
    let pad_l = 7.0 * s;
    let card_w = if is_ind {
        (gw - 14.0 * s - (cols - 1) as f32 * cgap) / cols as f32
    } else {
        // Крупные, чёткие карточки во всех ветках — всё, что не влезает, плавно листается пальцем/мышкой!
        92.0 * s
    };
    let card_h = if is_ind { 33.0 * s } else { 52.0 * s };

    let content_w = row_lbl_w + pad_l * 2.0 + cols as f32 * card_w + (cols - 1) as f32 * cgap;
    let content_h = 10.0 * s + rows as f32 * card_h + (rows - 1) as f32 * rgap;
    let max_scroll_x = if is_ind { 0.0 } else { (content_w - gw).max(0.0) };
    let max_scroll_y = if is_ind { 0.0 } else { (content_h - grid_h).max(0.0) };
    scroll.x = scroll.x.clamp(0.0, max_scroll_x);
    scroll.y = scroll.y.clamp(0.0, max_scroll_y);

    let inner_x = gx_base + pad_l + row_lbl_w - scroll.x;
    let inner_w = gw - 14.0 * s - row_lbl_w;
    let total_rows_h = rows as f32 * card_h + (rows - 1) as f32 * rgap;
    let start_y = if max_scroll_y > 0.5 {
        grid_top + 6.0 * s - scroll.y
    } else {
        grid_top + (grid_h - total_rows_h) * 0.5
    };
    let ind_row_y = [
        grid_top + 4.0 * s,
        grid_top + 41.0 * s,
        grid_top + 88.0 * s,
        grid_top + 126.0 * s,
        grid_top + 163.0 * s,
    ];

    // Подписи строк слева (листаются по вертикали вместе с рядами, но всегда закреплены слева!)
    if show_row_labels {
        let labels: &[&str] = match (active_branch, is_mod_view) {
            (B::Navy, true) => &["ОРУД", "ТОРП", "ПВО", "ПЛО", "БРОН", "СПЕЦ", "ДВИГ"],
            (B::Air, true) => &["ПУЛ.", "БОМБ", "ДВИГ", "ЗАЩ.", "БАКИ", "КАМ."],
            (B::Armor, true) => &["ЛЁГК", "СРЕД", "ТЯЖ"],
            (B::Armor, false) => &["АВТО", "БТР"],
            _ => &[],
        };
        for (ri, rlbl) in labels.iter().enumerate() {
            let ry = start_y + ri as f32 * (card_h + rgap);
            if ry + card_h < grid_top || ry > grid_top + grid_h {
                continue;
            }
            draw_rectangle(gx_base + 3.0 * s, ry, row_lbl_w - 2.0 * s, card_h, Color::from_rgba(24, 30, 38, 240));
            draw_rectangle_lines(gx_base + 3.0 * s, ry, row_lbl_w - 2.0 * s, card_h, 0.9 * s, Color::from_rgba(68, 80, 94, 210));
            r_txt_c(rlbl, gx_base + 3.0 * s + (row_lbl_w - 2.0 * s) * 0.5, ry + card_h * 0.5 + 3.0 * s, 8.2 * s, GOLD, font);
        }
    }

    // Геометрия ряда 2 ветви «ПРОМ»: 4 карточки Конц. | ИЛИ | 4 карточки Расср.
    let ind_mid_w = 46.0 * s;
    let ind_grp_w = (inner_w - ind_mid_w) * 0.5;
    let ind_r2_gap = 2.5 * s;
    let ind_r2_cw = (ind_grp_w - 4.0 * s - 3.0 * ind_r2_gap) / 4.0;
    let conc_grp_x = inner_x;
    let disp_grp_x = inner_x + ind_grp_w + ind_mid_w;

    if is_ind {
        let conc_done = state.has(T::ConcInd1910) || state.has(T::ConcInd1919) || state.has(T::ConcInd1928) || state.has(T::ConcInd1936);
        let disp_done = state.has(T::DispInd1910) || state.has(T::DispInd1919) || state.has(T::DispInd1928) || state.has(T::DispInd1936);
        let conc_blk = state.is_blocked_by_exclusive(T::ConcInd1910);
        let disp_blk = state.is_blocked_by_exclusive(T::DispInd1910);

        let ry2 = ind_row_y[2];
        let bx_top = ry2 - 12.0 * s;
        let bx_h = card_h + 14.5 * s;

        // Левый блок: Концентрированная (4 уровня)
        let conc_bg = if conc_blk { Color::from_rgba(24, 22, 24, 155) } else { Color::from_rgba(52, 38, 22, 130) };
        let conc_brd = if conc_done {
            Color::from_rgba(124, 214, 128, 220)
        } else if conc_blk {
            Color::from_rgba(92, 58, 56, 175)
        } else {
            Color::from_rgba(202, 152, 74, 200)
        };
        draw_rectangle(conc_grp_x, bx_top, ind_grp_w, bx_h, conc_bg);
        draw_rectangle_lines(conc_grp_x, bx_top, ind_grp_w, bx_h, 1.0 * s, conc_brd);
        let conc_lbl = if conc_blk { "КОНЦЕНТРИРОВ. (ЗАКР.)" } else { "КОНЦЕНТРИРОВАННАЯ (+выпуск)" };
        r_txt_c_fit(
            conc_lbl,
            conc_grp_x + ind_grp_w * 0.5,
            ry2 - 3.3 * s,
            ind_grp_w - 8.0 * s,
            8.2 * s,
            7.5 * s,
            if conc_blk { GRAY } else { Color::from_rgba(244, 198, 108, 255) },
            font,
        );

        // Правый блок: Рассредоточенная (4 уровня)
        let disp_bg = if disp_blk { Color::from_rgba(24, 22, 24, 155) } else { Color::from_rgba(22, 38, 52, 130) };
        let disp_brd = if disp_done {
            Color::from_rgba(124, 214, 128, 220)
        } else if disp_blk {
            Color::from_rgba(92, 58, 56, 175)
        } else {
            Color::from_rgba(104, 176, 222, 200)
        };
        draw_rectangle(disp_grp_x, bx_top, ind_grp_w, bx_h, disp_bg);
        draw_rectangle_lines(disp_grp_x, bx_top, ind_grp_w, bx_h, 1.0 * s, disp_brd);
        let disp_lbl = if disp_blk { "РАССРЕДОТОЧ. (ЗАКР.)" } else { "РАССРЕДОТОЧЕННАЯ (+защ. бомб)" };
        r_txt_c_fit(
            disp_lbl,
            disp_grp_x + ind_grp_w * 0.5,
            ry2 - 3.3 * s,
            ind_grp_w - 8.0 * s,
            8.2 * s,
            7.5 * s,
            if disp_blk { GRAY } else { Color::from_rgba(136, 208, 248, 255) },
            font,
        );

        // Разделитель «ИЛИ» со стрелками влево/вправо
        let mid_x = inner_x + ind_grp_w + ind_mid_w * 0.5;
        let mid_y = ry2 + card_h * 0.5;
        let or_w = 28.0 * s;
        let or_h = 17.0 * s;
        let or_col = Color::from_rgba(236, 186, 88, 245);
        draw_arrow_h(mid_x - or_w * 0.5 - 1.0 * s, conc_grp_x + ind_grp_w + 1.0 * s, mid_y, 1.3 * s, 4.2 * s, or_col);
        draw_arrow_h(mid_x + or_w * 0.5 + 1.0 * s, disp_grp_x - 1.0 * s, mid_y, 1.3 * s, 4.2 * s, or_col);
        draw_rectangle(mid_x - or_w * 0.5, mid_y - or_h * 0.5, or_w, or_h, Color::from_rgba(32, 28, 22, 248));
        draw_rectangle_lines(mid_x - or_w * 0.5, mid_y - or_h * 0.5, or_w, or_h, 1.2 * s, or_col);
        r_txt_c("ИЛИ", mid_x, mid_y + 3.2 * s, 8.4 * s, or_col, font);

        // Пояснительная табличка в свободных колонках 4..5 ряда переработки
        let lx = inner_x + 4.0 * (card_w + cgap);
        let lw = 2.0 * card_w + cgap;
        let ly = ind_row_y[4];
        draw_rectangle(lx, ly, lw, card_h, Color::from_rgba(24, 30, 38, 175));
        draw_rectangle_lines(lx, ly, lw, card_h, 0.9 * s, Color::from_rgba(62, 74, 88, 165));
        r_txt_c_fit("ПЕРЕРАБОТКА И СИНТЕЗ", lx + lw * 0.5, ly + 13.5 * s, lw - 8.0 * s, 8.2 * s, 7.5 * s, Color::from_rgba(214, 198, 148, 235), font);
        r_txt_c_fit("НПЗ · крекинг · гидрог. · каучук", lx + lw * 0.5, ly + 25.5 * s, lw - 8.0 * s, 8.0 * s, 7.2 * s, Color::from_rgba(148, 164, 178, 230), font);
    }

    // Включаем жёсткое обрезание (scissor) по границам окна сетки, чтобы карточки не вылезали за рамку!
    let clip_x = gx_base + row_lbl_w + 1.0 * s;
    let clip_w = (gw - row_lbl_w - 2.0 * s).max(1.0);
    let clip_y = grid_top + 1.0 * s;
    let clip_h = (grid_h - 2.0 * s).max(1.0);
    {
        let dpi = screen_dpi_scale().max(1.0);
        let sc_x = (clip_x * dpi).round().max(0.0) as i32;
        let sc_y = (clip_y * dpi).round().max(0.0) as i32;
        let sc_w = (clip_w * dpi).round().max(1.0) as i32;
        let sc_h = (clip_h * dpi).round().max(1.0) as i32;
        let mut gl = unsafe { get_internal_gl() };
        gl.flush();
        gl.quad_gl.scissor(Some((sc_x, sc_y, sc_w, sc_h)));
    }

    for d in ALL_TECHS.iter().filter(|t| {
        if t.branch != active_branch {
            return false;
        }
        if has_mods {
            t.row >= row_min && t.row <= row_max
        } else {
            true
        }
    }) {
        let disp_row = if is_mod_view { d.row - row_min } else { d.row };
        let is_ind_r2 = is_ind && disp_row == 2;
        let (cx, cy, cw, gap_here) = if is_ind_r2 {
            let cy = ind_row_y[2];
            let cx = if d.col < 4 {
                conc_grp_x + 2.0 * s + d.col as f32 * (ind_r2_cw + ind_r2_gap)
            } else {
                disp_grp_x + 2.0 * s + (d.col - 4) as f32 * (ind_r2_cw + ind_r2_gap)
            };
            (cx, cy, ind_r2_cw, ind_r2_gap)
        } else {
            let cx = inner_x + d.col as f32 * (card_w + cgap);
            let cy = if is_ind {
                ind_row_y[disp_row as usize]
            } else {
                start_y + disp_row as f32 * (card_h + rgap)
            };
            (cx, cy, card_w, cgap)
        };

        // Не рисуем карточки, полностью уехавшие за пределы видимого окна сетки
        let min_vis_x = gx_base + row_lbl_w + 1.0 * s;
        if cx + cw < min_vis_x || cx > gx_base + gw || cy + card_h < grid_top || cy > grid_top + grid_h {
            continue;
        }

        // Связь-стрелка от предыдущей карточки (чисто в зазоре между колонками — без наложений!)
        if let Some(pre) = d.prereq {
            let pd = tech_def(pre);
            let same_page = !has_mods || (pd.row >= row_min && pd.row <= row_max);
            let same_grp = !is_ind_r2 || ((pd.col < 4) == (d.col < 4));
            if pd.branch == active_branch && same_page && same_grp {
                let lc = if state.has(pre) {
                    Color::from_rgba(116, 214, 130, 240)
                } else {
                    Color::from_rgba(92, 102, 114, 220)
                };
                if pd.row == d.row && pd.col + 1 == d.col {
                    let ax1 = (cx - gap_here - 0.5 * s).max(min_vis_x);
                    if ax1 < cx + 0.5 * s {
                        draw_arrow_h(ax1, cx + 0.5 * s, cy + card_h * 0.5, 1.6 * s, 3.0 * s, lc);
                    }
                } else if !is_ind {
                    let p_disp_row = if is_mod_view { pd.row - row_min } else { pd.row };
                    let px_right = inner_x + pd.col as f32 * (card_w + cgap) + card_w;
                    let gx = px_right + cgap * 0.5;
                    let py = (start_y + p_disp_row as f32 * (card_h + rgap) + card_h * 0.5).clamp(grid_top, grid_top + grid_h);
                    let my = (cy + card_h * 0.5).clamp(grid_top, grid_top + grid_h);
                    if gx >= min_vis_x {
                        draw_line(px_right.max(min_vis_x), py, gx, py, 1.4 * s, lc);
                        draw_line(gx, py, gx, my, 1.4 * s, lc);
                        draw_arrow_h(gx, cx + 0.5 * s, my, 1.4 * s, 3.0 * s, lc);
                    }
                }
            }
        }

        let done = state.has(d.id);
        let active_slot = state.slots.iter().find(|sl| sl.tech == d.id);
        let researching = active_slot.is_some();
        let blocked_ex = state.is_blocked_by_exclusive(d.id);
        let prereq_ok = state.prereq_ok(d.id);
        let avail = !done && !researching && prereq_ok && !blocked_ex;
        let is_sel = selected == Some(d.id);

        let (_, aot_mult, disc_pct, _) = state.estimate_cost(d.id, current_year);

        let (bg, brd, ic_col) = if done {
            (
                Color::from_rgba(32, 48, 34, 248),
                if is_sel { WHITE } else { Color::from_rgba(112, 198, 118, 240) },
                Color::from_rgba(176, 238, 180, 255),
            )
        } else if researching {
            (
                Color::from_rgba(24, 48, 56, 250),
                if is_sel { WHITE } else { GOLD },
                Color::from_rgba(150, 244, 228, 255),
            )
        } else if avail {
            (
                Color::from_rgba(32, 38, 46, 248),
                if is_sel { GOLD } else { Color::from_rgba(128, 140, 156, 235) },
                Color::from_rgba(232, 234, 226, 255),
            )
        } else {
            (
                Color::from_rgba(20, 23, 28, 228),
                if is_sel { ORANGE } else { Color::from_rgba(56, 62, 70, 210) },
                Color::from_rgba(118, 124, 134, 210),
            )
        };

        draw_rectangle(cx, cy, cw, card_h, bg);
        draw_rectangle_lines(cx, cy, cw, card_h, if is_sel { 2.0 * s } else { 1.0 * s }, brd);

        // Микро-значки в верхних углах карточки
        if done {
            draw_check_mini(cx + cw - 7.5 * s, cy + 7.0 * s, 9.0 * s, Color::from_rgba(104, 236, 116, 255));
        } else if !prereq_ok || blocked_ex {
            draw_lock_mini(cx + cw - 7.5 * s, cy + 7.0 * s, 8.8 * s, if blocked_ex { RED } else { GRAY });
        }
        if !done && !researching {
            if disc_pct > 0.01 {
                draw_tag_mini(cx + 7.5 * s, cy + 7.0 * s, 9.0 * s, GOLD);
            } else if aot_mult > 1.05 {
                draw_clock_mini(cx + 7.5 * s, cy + 7.0 * s, 8.5 * s, Color::from_rgba(244, 168, 68, 255));
            }
        }

        let txt_col = if done || avail || researching { WHITE } else { GRAY };
        let sub_col = if done || avail || researching { LIGHTGRAY } else { Color::from_rgba(112, 118, 126, 220) };
        let short = tech_card_label(d.id);

        if is_ind {
            draw_tech_icon(d.id, cx + cw * 0.5, cy + 13.0 * s, if is_ind_r2 { 16.5 * s } else { 18.0 * s }, ic_col);
            let lbl = if is_ind_r2 {
                format!("{}·{}", short, d.year)
            } else {
                format!("{} · {}", short, d.year)
            };
            r_txt_c_fit(&lbl, cx + cw * 0.5, cy + 29.8 * s, cw - 4.0 * s, 8.2 * s, 7.2 * s, txt_col, font);
        } else if card_h < 30.0 * s {
            // Сверхкомпактные строки модулей (6-7 рядов): всё в одну строку (иконка + название + год)
            draw_tech_icon(d.id, cx + 11.5 * s, cy + card_h * 0.5, 13.0 * s, ic_col);
            let tx = cx + 21.0 * s;
            let tw = cw - 23.0 * s;
            r_txt_fit(&format!("{} {}", short, d.year), tx, cy + card_h * 0.5 + 3.2 * s, tw, 8.0 * s, 6.8 * s, txt_col, font);
        } else if card_h >= 52.0 * s {
            // Высокие карточки: ПЕХ (8 кол.), БРОН (7 кол.), НАУ (6 кол.)
            draw_tech_icon(d.id, cx + cw * 0.5, cy + 22.0 * s, if cw < 56.0 * s { 19.5 * s } else { 22.0 * s }, ic_col);
            r_txt_c_fit(short, cx + cw * 0.5, cy + card_h - 19.0 * s, cw - 5.0 * s, 8.2 * s, 7.2 * s, sub_col, font);
            r_txt_c(&format!("{}", d.year), cx + cw * 0.5, cy + card_h - 8.2 * s, 9.6 * s, txt_col, font);
        } else if cw >= 80.0 * s {
            // Горизонтальные широкие карточки: ПОДД (5 кол.)
            draw_tech_icon(d.id, cx + 16.5 * s, cy + card_h * 0.54, 16.5 * s, ic_col);
            let tx = cx + 30.0 * s;
            let tw = cw - 38.0 * s;
            r_txt_fit(short, tx, cy + 16.0 * s, tw, 8.6 * s, 7.2 * s, txt_col, font);
            r_txt(&format!("{}", d.year), tx, cy + 28.5 * s, 9.0 * s, sub_col, font);
        } else {
            // Компактные карточки: АВИА и ФЛОТ (6 кол. x 5 рядов)
            draw_tech_icon(d.id, cx + 14.5 * s, cy + card_h * 0.54, 15.0 * s, ic_col);
            let tx = cx + 26.0 * s;
            let tw = cw - 30.0 * s;
            r_txt_fit(short, tx, cy + 16.5 * s, tw, 8.2 * s, 7.2 * s, txt_col, font);
            r_txt(&format!("{}", d.year), tx, cy + 28.5 * s, 8.8 * s, sub_col, font);
        }

        // Полоса прогресса внизу карточки
        let bar_h = if is_ind { 2.2 * s } else { 2.8 * s };
        let bar_y = cy + card_h - bar_h - 1.2 * s;
        if done {
            draw_rectangle(cx + 2.0 * s, bar_y, cw - 4.0 * s, bar_h, Color::from_rgba(88, 212, 102, 235));
        } else if let Some(sl) = active_slot {
            let pct = (sl.progress / sl.work_cost).clamp(0.0, 1.0);
            draw_rectangle(cx + 2.0 * s, bar_y, cw - 4.0 * s, bar_h, Color::from_rgba(14, 22, 28, 255));
            draw_rectangle(cx + 2.0 * s, bar_y, (cw - 4.0 * s) * pct, bar_h, GOLD);
        }

        if hit(tap, cx, cy, cw, card_h) && hit(tap, clip_x, clip_y, clip_w, clip_h) {
            act = ResearchUiAction::SelectTech(d.id);
        }
    }

    // Снимаем обрезание (scissor) перед отрисовкой ползунков и рамки
    {
        let mut gl = unsafe { get_internal_gl() };
        gl.flush();
        gl.quad_gl.scissor(None);
    }

    // Аккуратные индикаторы прокрутки (показывают, что дерево можно листать ↔ ↕)
    if max_scroll_y > 1.0 {
        let track_h = grid_h - 8.0 * s;
        let thumb_h = (track_h * (grid_h / content_h)).clamp(18.0 * s, track_h);
        let ty_s = grid_top + 4.0 * s + (track_h - thumb_h) * (scroll.y / max_scroll_y);
        draw_rectangle(gx_base + gw - 4.0 * s, grid_top + 4.0 * s, 2.5 * s, track_h, Color::from_rgba(40, 48, 58, 150));
        draw_rectangle(gx_base + gw - 4.0 * s, ty_s, 2.5 * s, thumb_h, Color::from_rgba(218, 178, 86, 210));
    }
    if max_scroll_x > 1.0 {
        let track_w = gw - row_lbl_w - 10.0 * s;
        let thumb_w = (track_w * (gw / content_w)).clamp(24.0 * s, track_w);
        let tx_s = gx_base + row_lbl_w + 4.0 * s + (track_w - thumb_w) * (scroll.x / max_scroll_x);
        draw_rectangle(gx_base + row_lbl_w + 4.0 * s, grid_top + grid_h - 4.0 * s, track_w, 2.5 * s, Color::from_rgba(40, 48, 58, 150));
        draw_rectangle(tx_s, grid_top + grid_h - 4.0 * s, thumb_w, 2.5 * s, Color::from_rgba(218, 178, 86, 210));
    }
    draw_rectangle_lines(gx_base, gy, gw, gh, 1.0 * s, Color::from_rgba(78, 88, 102, 230));

    // Нижняя плашка выбранной технологии с витриной иконки
    let by = dy + 332.0 * s;
    let bh = 50.0 * s;
    draw_rectangle(gx_base, by, gw, bh, Color::from_rgba(22, 28, 34, 248));
    draw_rectangle_lines(gx_base, by, gw, bh, 1.2 * s, Color::from_rgba(128, 114, 72, 230));

    if let Some(sel_id) = selected {
        let d = tech_def(sel_id);
        let done = state.has(sel_id);
        let researching = state.is_researching(sel_id);
        let blocked_ex = state.is_blocked_by_exclusive(sel_id);
        let can_start = state.can_research(sel_id);
        let (_wc, aot_mult, disc_pct, est_days) = state.estimate_cost(sel_id, current_year);

        let ibx = gx_base + 7.0 * s;
        let iby = by + 7.0 * s;
        let ibs = 36.0 * s;
        draw_rectangle(ibx, iby, ibs, ibs, Color::from_rgba(14, 19, 24, 245));
        draw_rectangle_lines(ibx, iby, ibs, ibs, 1.0 * s, Color::from_rgba(122, 108, 70, 220));
        draw_tech_icon(sel_id, ibx + ibs * 0.5, iby + ibs * 0.5, 25.5 * s, GOLD);

        let bx = gx_base + gw - 122.0 * s;
        let tx = gx_base + 50.0 * s;
        let text_max_w = bx - tx - 8.0 * s;
        r_txt_fit(&format!("{} · {}", d.name, d.year), tx, by + 19.0 * s, text_max_w, 12.0 * s, 9.0 * s, GOLD, font);

        let extra = if disc_pct > 0.01 {
            format!(" · скидка -{:.0}%", disc_pct * 100.0)
        } else if aot_mult > 1.05 {
            format!(" · опер. x{:.1}", aot_mult)
        } else {
            String::new()
        };
        let stat_line = if done {
            format!("{} · Изучено", d.effect_hint)
        } else if blocked_ex {
            "Заблокировано выбором другой ветки".to_string()
        } else {
            format!("{} · {:.0}д{}", d.effect_hint, est_days, extra)
        };
        r_txt_fit(
            &stat_line,
            tx,
            by + 37.0 * s,
            text_max_w,
            10.2 * s,
            8.0 * s,
            if aot_mult > 1.05 && !done { Color::from_rgba(248, 186, 98, 255) } else { WHITE },
            font,
        );

        let bby = by + 7.0 * s;
        let bw = 114.0 * s;
        let bbh = 36.0 * s;
        let (lbl, bg, bcol, enabled) = if done {
            ("ИЗУЧЕНО", Color::from_rgba(32, 48, 34, 235), Color::from_rgba(110, 198, 118, 220), false)
        } else if researching {
            ("ОТМЕНА", Color::from_rgba(116, 38, 36, 248), Color::from_rgba(232, 108, 98, 245), true)
        } else if can_start {
            ("ИЗУЧИТЬ", Color::from_rgba(52, 92, 58, 248), GOLD, true)
        } else if state.free_slots() == 0 {
            ("НЕТ ЯЧЕЕК", Color::from_rgba(44, 42, 36, 235), GRAY, false)
        } else {
            ("ЗАКРЫТО", Color::from_rgba(32, 34, 38, 235), GRAY, false)
        };
        draw_rectangle(bx, bby, bw, bbh, bg);
        draw_rectangle_lines(bx, bby, bw, bbh, 1.4 * s, bcol);
        r_txt_c(lbl, bx + bw * 0.5, bby + 22.5 * s, 11.8 * s, if enabled { WHITE } else { LIGHTGRAY }, font);
        if enabled && hit(tap, bx, bby, bw, bbh) {
            act = if researching {
                ResearchUiAction::Cancel(sel_id)
            } else {
                ResearchUiAction::Start(sel_id)
            };
        }
    } else {
        r_txt("Нажмите на карточку технологии выше", gx_base + 14.0 * s, by + 30.0 * s, 11.5 * s, GRAY, font);
    }

    act
}
