use crate::sim::{BattalionKind, DivisionTemplate, SupportKind};
use macroquad::prelude::*;

pub const TECH_COUNT: usize = 102;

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
}

impl TechBranch {
    pub fn all() -> [TechBranch; 7] {
        [
            TechBranch::Infantry,
            TechBranch::Support,
            TechBranch::Armor,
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
            _ => None,
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            TechBranch::Infantry => "ПЕХ",
            TechBranch::Support => "ПОДД",
            TechBranch::Armor => "БРОН",
            TechBranch::Air => "АВИА",
            TechBranch::Navy => "ФЛОТ",
            TechBranch::Science => "НАУ",
            TechBranch::Industry => "ПРОМ",
        }
    }

    pub fn rows(self) -> u8 {
        match self {
            TechBranch::Infantry | TechBranch::Armor | TechBranch::Science => 3,
            TechBranch::Support | TechBranch::Air | TechBranch::Navy | TechBranch::Industry => 5,
        }
    }

    pub fn cols(self) -> u8 {
        match self {
            TechBranch::Infantry => 6,
            TechBranch::Armor | TechBranch::Industry => 5,
            TechBranch::Air | TechBranch::Navy | TechBranch::Science => 4,
            TechBranch::Support => 3,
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
}

const ALL_TECH_IDS: [TechId; TECH_COUNT] = [
    TechId::Rifles1890, TechId::Rifles1900, TechId::Rifles1910, TechId::Rifles1918,
    TechId::Smg1936, TechId::AssaultRifle1942, TechId::Mg1895, TechId::Mg1914,
    TechId::Mortars1915, TechId::AtRifle1918, TechId::Mg1936, TechId::Rpg1942,
    TechId::Helmets1915, TechId::Mountaineers1914, TechId::Marines1918, TechId::Paratroopers1936,
    TechId::Eng1895, TechId::Eng1914, TechId::Eng1936, TechId::Recon1900,
    TechId::Recon1916, TechId::Recon1936, TechId::Hosp1900, TechId::Hosp1916,
    TechId::Hosp1938, TechId::Log1900, TechId::Log1918, TechId::Log1936,
    TechId::Sig1905, TechId::Sig1918, TechId::Sig1938,
    TechId::ArmCar1904, TechId::ArmCar1914, TechId::ArmCar1928, TechId::Trucks1914,
    TechId::MotorInf1932, TechId::MechApc1940, TechId::TankRhomb1916, TechId::TankLight1918,
    TechId::TankEarlyMed1934, TechId::TankMed1939, TechId::TankHeavy1942,
    TechId::Zepp1900, TechId::Zepp1914, TechId::Fight1909, TechId::Fight1918,
    TechId::Fight1936, TechId::Fight1942, TechId::Cas1915, TechId::Cas1936,
    TechId::Cas1942, TechId::Bomb1914, TechId::Bomb1936, TechId::Bomb1942,
    TechId::CargoAir1918, TechId::CargoAir1936,
    TechId::Dd1895, TechId::Dd1910, TechId::Dd1918, TechId::Dd1936,
    TechId::Cl1895, TechId::Cl1910, TechId::Cl1922, TechId::Cl1936,
    TechId::Bb1895, TechId::Bb1906, TechId::Bb1914, TechId::Bb1936,
    TechId::Sub1900, TechId::Sub1914, TechId::Sub1936, TechId::Sub1942,
    TechId::Cv1914, TechId::Cv1922, TechId::Cv1936,
    TechId::Lightbulb1890, TechId::PowerGrid1910, TechId::RadioPhys1920, TechId::Computers1940,
    TechId::Antiseptics1895, TechId::Vaccines1910, TechId::Penicillin1938, TechId::Explosives1895,
    TechId::Optics1910, TechId::SyntheticsChem1936,
    TechId::Tools1895, TechId::Tools1910, TechId::Tools1918, TechId::Tools1936,
    TechId::Constr1895, TechId::Constr1910, TechId::Constr1918, TechId::Constr1936,
    TechId::ConcInd1910, TechId::ConcInd1936, TechId::DispInd1910, TechId::DispInd1936,
    TechId::Excav1900, TechId::Excav1916, TechId::Excav1936, TechId::Refinery1914,
    TechId::SynRubber1936,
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
    // 0: Пехота (0..=15)
    td(T::Rifles1890,       B::Infantry, 0, 0, 1890,  60, None,                   None, "Винтовки 1890",    "Атк+4% Защ+4%"),
    td(T::Rifles1900,       B::Infantry, 0, 1, 1900,  75, Some(T::Rifles1890),    None, "Винтовки 1900",    "Атк+6% Защ+5%"),
    td(T::Rifles1910,       B::Infantry, 0, 2, 1910,  90, Some(T::Rifles1900),    None, "Винтовки 1910",    "Атк+8% Защ+7%"),
    td(T::Rifles1918,       B::Infantry, 0, 3, 1918, 105, Some(T::Rifles1910),    None, "Стрелковое 1918",  "Атк+10% Защ+8%"),
    td(T::Smg1936,          B::Infantry, 0, 4, 1936, 120, Some(T::Rifles1918),    None, "ПП и ранн. авт.",  "Атк+14% Прр+10%"),
    td(T::AssaultRifle1942, B::Infantry, 0, 5, 1942, 135, Some(T::Smg1936),       None, "Автоматы WW2",     "Атк+18% Защ+12% Прр+12%"),
    td(T::Mg1895,           B::Infantry, 1, 0, 1895,  75, None,                   None, "Пулемёт Максима",  "Защ+5% Атк+4%"),
    td(T::Mg1914,           B::Infantry, 1, 1, 1914,  95, Some(T::Mg1895),        None, "Пулемёты 1914",    "Защ+8% Атк+6%"),
    td(T::Mortars1915,      B::Infantry, 1, 2, 1915,  95, Some(T::Mg1914),        None, "Миномёты",         "Атк+6% Прр+6%"),
    td(T::AtRifle1918,      B::Infantry, 1, 3, 1918, 100, Some(T::Mortars1915),   None, "ПТ-ружья 1918",    "Атк+5% Защ+8%"),
    td(T::Mg1936,           B::Infantry, 1, 4, 1936, 115, Some(T::AtRifle1918),   None, "Единый пулемёт",   "Защ+10% Атк+8%"),
    td(T::Rpg1942,          B::Infantry, 1, 5, 1942, 130, Some(T::Mg1936),        None, "Гранатомёты WW2",  "Атк+12% Прр+10%"),
    td(T::Helmets1915,      B::Infantry, 2, 0, 1915,  80, None,                   None, "Стальные каски",   "Защ+5% Пот-4%"),
    td(T::Mountaineers1914, B::Infantry, 2, 1, 1914,  95, None,                   None, "Горнострелки",     "Спец.бат. Защ+3% Орг+2"),
    td(T::Marines1918,      B::Infantry, 2, 2, 1918, 105, Some(T::Mountaineers1914), None, "Морская пехота", "Спец.бат. Прр+4% Орг+2"),
    td(T::Paratroopers1936, B::Infantry, 2, 3, 1936, 125, Some(T::Marines1918),   None, "ВДВ (десант)",     "Спец.бат. Прр+5% Орг+3"),

    // 1: Вспомогательные роты (16..=30)
    td(T::Eng1895,          B::Support, 0, 0, 1895,  70, None,                  None, "Сапёры I",          "Рота сап. Защ+10%"),
    td(T::Eng1914,          B::Support, 0, 1, 1914,  90, Some(T::Eng1895),      None, "Сапёры II",         "Рота сап. Защ+12%"),
    td(T::Eng1936,          B::Support, 0, 2, 1936, 115, Some(T::Eng1914),      None, "Сапёры III",        "Рота сап. Защ+15%"),
    td(T::Recon1900,        B::Support, 1, 0, 1900,  75, None,                  None, "Разведка I",        "Рота разв. Прр+10%"),
    td(T::Recon1916,        B::Support, 1, 1, 1916,  95, Some(T::Recon1900),    None, "Разведка II",       "Рота разв. Прр+12%"),
    td(T::Recon1936,        B::Support, 1, 2, 1936, 115, Some(T::Recon1916),    None, "Разведка III",      "Рота разв. Прр+15%"),
    td(T::Hosp1900,         B::Support, 2, 0, 1900,  75, None,                  None, "Госпиталь I",       "Рота госп. Пот-4%"),
    td(T::Hosp1916,         B::Support, 2, 1, 1916,  95, Some(T::Hosp1900),     None, "Госпиталь II",      "Рота госп. Пот-6%"),
    td(T::Hosp1938,         B::Support, 2, 2, 1938, 120, Some(T::Hosp1916),     None, "Госпиталь III",     "Рота госп. Пот-8%"),
    td(T::Log1900,          B::Support, 3, 0, 1900,  75, None,                  None, "Снабжение I",       "Снабж.+10%"),
    td(T::Log1918,          B::Support, 3, 1, 1918,  95, Some(T::Log1900),      None, "Снабжение II",      "Снабж.+12%"),
    td(T::Log1936,          B::Support, 3, 2, 1936, 115, Some(T::Log1918),      None, "Снабжение III",     "Снабж.+15%"),
    td(T::Sig1905,          B::Support, 4, 0, 1905,  80, None,                  None, "Полевая связь I",   "Восст.орг+8% Коорд+4%"),
    td(T::Sig1918,          B::Support, 4, 1, 1918, 100, Some(T::Sig1905),      None, "Полевая связь II",  "Восст.орг+10% Коорд+5%"),
    td(T::Sig1938,          B::Support, 4, 2, 1938, 120, Some(T::Sig1918),      None, "Полевая связь III", "Восст.орг+12% Коорд+6%"),

    // 2: Танки, машины и броневики (31..=41)
    td(T::ArmCar1904,       B::Armor, 0, 0, 1904,  80, None,                    None, "Броневики I",       "Броня: Атк+10% Прр+10%"),
    td(T::ArmCar1914,       B::Armor, 0, 1, 1914,  95, Some(T::ArmCar1904),     None, "Броневики II",      "Броня: Атк+14% Прр+14%"),
    td(T::ArmCar1928,       B::Armor, 0, 2, 1928, 110, Some(T::ArmCar1914),     None, "Броневики III",     "Броня: Атк+18% Прр+16%"),
    td(T::Trucks1914,       B::Armor, 1, 0, 1914,  90, None,                    None, "Грузовики 1914",    "Арм: Прр+5% Снабж+5%"),
    td(T::MotorInf1932,     B::Armor, 1, 1, 1932, 115, Some(T::Trucks1914),     None, "Мотопехота 1932",   "Откр.мото Прр+8%"),
    td(T::MechApc1940,      B::Armor, 1, 2, 1940, 130, Some(T::MotorInf1932),   None, "БТР 1940",          "Откр.БТР Атк+10% Прр+10%"),
    td(T::TankRhomb1916,    B::Armor, 2, 0, 1916, 120, None,                    None, "Ромб-танк 1916",    "Танк I Прр+12% Атк+8%"),
    td(T::TankLight1918,    B::Armor, 2, 1, 1918, 120, Some(T::TankRhomb1916),  None, "Лёгкий танк 1918",  "Танк II Прр+14% Атк+10%"),
    td(T::TankEarlyMed1934, B::Armor, 2, 2, 1934, 130, Some(T::TankLight1918),  None, "Ранн. сред. танк",  "Танк III Прр+16% Атк+14%"),
    td(T::TankMed1939,      B::Armor, 2, 3, 1939, 140, Some(T::TankEarlyMed1934), None, "Средний танк 1939", "Танк IV Прр+20% Атк+18%"),
    td(T::TankHeavy1942,    B::Armor, 2, 4, 1942, 150, Some(T::TankMed1939),    None, "Тяжёлый танк 1942", "Танк V Прр+24% Атк+20%"),

    // 3: Авиация (42..=55)
    td(T::Zepp1900,         B::Air, 0, 0, 1900,  80, None,                    None, "Дирижабль I",      "Бомб+8% Дальн+1"),
    td(T::Zepp1914,         B::Air, 0, 1, 1914, 100, Some(T::Zepp1900),       None, "Дирижабль II",     "Бомб+12% Дальн+1"),
    td(T::Fight1909,        B::Air, 1, 0, 1909,  85, None,                    None, "Биплан 1909",      "Возд.+10%"),
    td(T::Fight1918,        B::Air, 1, 1, 1918, 100, Some(T::Fight1909),      None, "Моноплан 1918",    "Возд.+14%"),
    td(T::Fight1936,        B::Air, 1, 2, 1936, 120, Some(T::Fight1918),      None, "Истребитель 1936", "Возд.+18%"),
    td(T::Fight1942,        B::Air, 1, 3, 1942, 135, Some(T::Fight1936),      None, "Истребитель 1942", "Возд.+22%"),
    td(T::Cas1915,          B::Air, 2, 0, 1915,  95, None,                    None, "Штурмовик 1915",   "Штурм+12%"),
    td(T::Cas1936,          B::Air, 2, 1, 1936, 120, Some(T::Cas1915),        None, "Штурмовик 1936",   "Штурм+18%"),
    td(T::Cas1942,          B::Air, 2, 2, 1942, 135, Some(T::Cas1936),        None, "Штурмовик 1942",   "Штурм+22%"),
    td(T::Bomb1914,         B::Air, 3, 0, 1914,  95, None,                    None, "Бомбардир. 1914",  "Бомб+10%"),
    td(T::Bomb1936,         B::Air, 3, 1, 1936, 120, Some(T::Bomb1914),       None, "Бомбардир. 1936",  "Бомб+15%"),
    td(T::Bomb1942,         B::Air, 3, 2, 1942, 135, Some(T::Bomb1936),       None, "Бомбардир. 1942",  "Бомб+20%"),
    td(T::CargoAir1918,     B::Air, 4, 0, 1918, 100, None,                    None, "Груз. авиа 1918",  "Возд.снабж.+10%"),
    td(T::CargoAir1936,     B::Air, 4, 1, 1936, 120, Some(T::CargoAir1918),   None, "Груз. авиа 1936",  "Возд.снабж.+15%"),

    // 4: Флот (56..=74)
    td(T::Dd1895,           B::Navy, 0, 0, 1895,  75, None,              None, "Эсминец 1895",     "Флот+4%"),
    td(T::Dd1910,           B::Navy, 0, 1, 1910,  90, Some(T::Dd1895),   None, "Эсминец 1910",     "Флот+6%"),
    td(T::Dd1918,           B::Navy, 0, 2, 1918, 105, Some(T::Dd1910),   None, "Эсминец 1918",     "Флот+8%"),
    td(T::Dd1936,           B::Navy, 0, 3, 1936, 120, Some(T::Dd1918),   None, "Эсминец 1936",     "Флот+10%"),
    td(T::Cl1895,           B::Navy, 1, 0, 1895,  80, None,              None, "Бронепал. крейс.", "Флот+5%"),
    td(T::Cl1910,           B::Navy, 1, 1, 1910,  95, Some(T::Cl1895),   None, "Крейсер 1910",     "Флот+7%"),
    td(T::Cl1922,           B::Navy, 1, 2, 1922, 110, Some(T::Cl1910),   None, "Крейсер 1922",     "Флот+9%"),
    td(T::Cl1936,           B::Navy, 1, 3, 1936, 125, Some(T::Cl1922),   None, "Крейсер 1936",     "Флот+11%"),
    td(T::Bb1895,           B::Navy, 2, 0, 1895,  85, None,              None, "Броненосец 1895",  "Флот+6%"),
    td(T::Bb1906,           B::Navy, 2, 1, 1906, 105, Some(T::Bb1895),   None, "Дредноут 1906",    "Флот+10%"),
    td(T::Bb1914,           B::Navy, 2, 2, 1914, 120, Some(T::Bb1906),   None, "Сверхдредноут",    "Флот+12%"),
    td(T::Bb1936,           B::Navy, 2, 3, 1936, 140, Some(T::Bb1914),   None, "Линкор 1936",      "Флот+16%"),
    td(T::Sub1900,          B::Navy, 3, 0, 1900,  85, None,              None, "Подлодка 1900",    "Флот+4% (ПЛ I)"),
    td(T::Sub1914,          B::Navy, 3, 1, 1914, 105, Some(T::Sub1900),  None, "Подлодка 1914",    "Флот+6% (ПЛ II)"),
    td(T::Sub1936,          B::Navy, 3, 2, 1936, 125, Some(T::Sub1914),  None, "Подлодка 1936",    "Флот+8% (ПЛ III)"),
    td(T::Sub1942,          B::Navy, 3, 3, 1942, 140, Some(T::Sub1936),  None, "Подлодка 1942",    "Флот+10% (ПЛ IV)"),
    td(T::Cv1914,           B::Navy, 4, 0, 1914, 110, None,              None, "Гидроавиатрансп.", "Флот+5% (АВ I)"),
    td(T::Cv1922,           B::Navy, 4, 1, 1922, 125, Some(T::Cv1914),   None, "Авианосец 1922",   "Флот+9% (АВ II)"),
    td(T::Cv1936,           B::Navy, 4, 2, 1936, 140, Some(T::Cv1922),   None, "Авианосец 1936",   "Флот+13% (АВ III)"),

    // 5: Наука и медицина (75..=84)
    td(T::Lightbulb1890,      B::Science, 0, 0, 1890,  75, None,                    None, "Лампочка",         "Наука+4%"),
    td(T::PowerGrid1910,      B::Science, 0, 1, 1910,  95, Some(T::Lightbulb1890),  None, "Электросети",      "Наука+5%"),
    td(T::RadioPhys1920,      B::Science, 0, 2, 1920, 110, Some(T::PowerGrid1910),  None, "Радиофизика",      "Наука+6%"),
    td(T::Computers1940,      B::Science, 0, 3, 1940, 130, Some(T::RadioPhys1920),  None, "Вычислители",      "Наука+8%"),
    td(T::Antiseptics1895,    B::Science, 1, 0, 1895,  75, None,                    None, "Антисептика",      "Пот-5% Нас+3%"),
    td(T::Vaccines1910,       B::Science, 1, 1, 1910,  95, Some(T::Antiseptics1895),None, "Вакцины",          "Пот-6% Нас+5%"),
    td(T::Penicillin1938,     B::Science, 1, 2, 1938, 125, Some(T::Vaccines1910),   None, "Пенициллин",       "Пот-12% Нас+12%"),
    td(T::Explosives1895,     B::Science, 2, 0, 1895,  80, None,                    None, "Взрывчатка",       "Арт.атк+8%"),
    td(T::Optics1910,         B::Science, 2, 1, 1910,  95, Some(T::Explosives1895), None, "Оптика/дальн.",    "Флот+8% Арт+5%"),
    td(T::SyntheticsChem1936, B::Science, 2, 2, 1936, 120, Some(T::Optics1910),     None, "Синтетика/химия",  "Вып+10% Атк+6%"),

    // 6: Промышленность и ресурсы (85..=101)
    td(T::Tools1895,          B::Industry, 0, 0, 1895,  80, None,                   None, "Станки I",          "Вып+6% Эфф+10%"),
    td(T::Tools1910,          B::Industry, 0, 1, 1910,  95, Some(T::Tools1895),     None, "Станки II",         "Вып+7% Эфф+12%"),
    td(T::Tools1918,          B::Industry, 0, 2, 1918, 110, Some(T::Tools1910),     None, "Станки III",        "Вып+8% Эфф+15%"),
    td(T::Tools1936,          B::Industry, 0, 3, 1936, 125, Some(T::Tools1918),     None, "Станки IV",         "Вып+10% Эфф+18%"),
    td(T::Constr1895,         B::Industry, 1, 0, 1895,  80, None,                   None, "Стройка I",         "Стройка+8%"),
    td(T::Constr1910,         B::Industry, 1, 1, 1910,  95, Some(T::Constr1895),    None, "Стройка II",        "Стройка+10%"),
    td(T::Constr1918,         B::Industry, 1, 2, 1918, 110, Some(T::Constr1910),    None, "Стройка III",       "Стройка+10%"),
    td(T::Constr1936,         B::Industry, 1, 3, 1936, 125, Some(T::Constr1918),    None, "Стройка IV",        "Стройка+12%"),
    td(T::ConcInd1910,        B::Industry, 2, 0, 1910, 100, None,                   Some(T::DispInd1910), "Концентр. I",  "Яч+1 Вып+8%"),
    td(T::ConcInd1936,        B::Industry, 2, 1, 1936, 125, Some(T::ConcInd1910),   None,                 "Концентр. II", "Яч+1 Вып+12%"),
    td(T::DispInd1910,        B::Industry, 2, 3, 1910, 100, None,                   Some(T::ConcInd1910), "Рассред. I",   "Яч+1 Вып+4% Защ.б+25%"),
    td(T::DispInd1936,        B::Industry, 2, 4, 1936, 125, Some(T::DispInd1910),   None,                 "Рассред. II",  "Яч+1 Вып+6% Защ.б+25%"),
    td(T::Excav1900,          B::Industry, 3, 0, 1900,  80, None,                   None, "Разведка I",        "Ресурсы+15%"),
    td(T::Excav1916,          B::Industry, 3, 1, 1916, 100, Some(T::Excav1900),     None, "Разведка II",       "Ресурсы+20%"),
    td(T::Excav1936,          B::Industry, 3, 2, 1936, 120, Some(T::Excav1916),     None, "Разведка III",      "Ресурсы+25%"),
    td(T::Refinery1914,       B::Industry, 4, 0, 1914, 105, None,                   None, "НПЗ (нефть)",       "Откр. НПЗ"),
    td(T::SynRubber1936,      B::Industry, 4, 1, 1936, 125, Some(T::Refinery1914),  None, "Синт. каучук",      "Откр. каучук"),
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
    pub slots: Vec<ResearchSlot>,
    pub bonuses: Vec<ResearchBonus>,
}

fn mask_of(list: &[TechId]) -> u128 {
    let mut m = 0u128;
    for &id in list {
        m |= 1u128 << (id as u8);
    }
    m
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
                ],
            ),
            // Развитые миноры и доминионы (3 ячейки): ИСП, ПОР, БЕЛ, НИД, ШВЕ, БРА, АРГ, НОР, ЧИЛ, ДАН, ИНД, КАН, АВС, ЮАС, НЗЛ, ФИН
            10 | 11 | 12 | 13 | 14 | 19 | 20 | 23 | 26 | 35 | 49 | 50 | 51 | 52 | 53 | 55 => (
                3,
                &[
                    T::Rifles1890, T::Rifles1900, T::Mg1895,
                    T::Eng1895, T::Recon1900,
                    T::Dd1895, T::Cl1895,
                    T::Lightbulb1890, T::Antiseptics1895,
                    T::Tools1895, T::Constr1895,
                ],
            ),
            // Балканские миноры, Мексика и Ост-Индия (2 ячейки, винтовки 1900)
            15 | 18 | 39 | 40 | 41 | 59 => (
                2,
                &[T::Rifles1890, T::Rifles1900, T::Eng1895, T::Antiseptics1895, T::Tools1895],
            ),
            // Остальные миноры и протектораты (2 ячейки, уровень 1890)
            _ => (2, &[T::Rifles1890, T::Antiseptics1895]),
        };

        Self {
            max_slots,
            unlocked: mask_of(techs),
            slots: Vec::new(),
            bonuses: Vec::new(),
        }
    }

    #[inline]
    pub fn has(&self, id: TechId) -> bool {
        (self.unlocked & (1u128 << (id as u8))) != 0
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
                self.unlocked |= 1u128 << (tid as u8);
            }
            self.slots.retain(|s| !completed.contains(&s.tech));
        }
        completed
    }

    // ===== ИГРОВЫЕ МОДИФИКАТОРЫ =====
    pub fn research_speed_bonus(&self) -> f32 {
        let mut b = 0.0f32;
        if self.has(T::Lightbulb1890) { b += 0.04; }
        if self.has(T::PowerGrid1910) { b += 0.05; }
        if self.has(T::RadioPhys1920) { b += 0.06; }
        if self.has(T::Computers1940) { b += 0.08; }
        b
    }

    pub fn inf_attack_mult(&self) -> f32 {
        let mut m = 1.0f32;
        for (t, v) in [
            (T::Rifles1890, 0.04), (T::Rifles1900, 0.06), (T::Rifles1910, 0.08),
            (T::Rifles1918, 0.10), (T::Smg1936, 0.14), (T::AssaultRifle1942, 0.18),
            (T::Mg1895, 0.04), (T::Mg1914, 0.06), (T::Mortars1915, 0.06),
            (T::AtRifle1918, 0.05), (T::Mg1936, 0.08), (T::Rpg1942, 0.12),
            (T::SyntheticsChem1936, 0.06),
        ] {
            if self.has(t) { m += v; }
        }
        m
    }

    pub fn inf_defense_mult(&self) -> f32 {
        let mut m = 1.0f32;
        for (t, v) in [
            (T::Rifles1890, 0.04), (T::Rifles1900, 0.05), (T::Rifles1910, 0.07),
            (T::Rifles1918, 0.08), (T::AssaultRifle1942, 0.12),
            (T::Mg1895, 0.05), (T::Mg1914, 0.08), (T::AtRifle1918, 0.08),
            (T::Mg1936, 0.10), (T::Helmets1915, 0.05), (T::Mountaineers1914, 0.03),
        ] {
            if self.has(t) { m += v; }
        }
        m
    }

    pub fn inf_breakthrough_mult(&self) -> f32 {
        let mut m = 1.0f32;
        for (t, v) in [
            (T::Smg1936, 0.10), (T::AssaultRifle1942, 0.12), (T::Mortars1915, 0.06),
            (T::Rpg1942, 0.10), (T::Marines1918, 0.04), (T::Paratroopers1936, 0.05),
        ] {
            if self.has(t) { m += v; }
        }
        m
    }

    pub fn artillery_bonus_mult(&self) -> f32 {
        let mut m = 1.0f32;
        if self.has(T::Explosives1895) { m += 0.08; }
        if self.has(T::Optics1910) { m += 0.05; }
        m
    }

    pub fn armor_attack_mult(&self) -> f32 {
        let mut m = 1.0f32;
        for (t, v) in [
            (T::ArmCar1904, 0.10), (T::ArmCar1914, 0.14), (T::ArmCar1928, 0.18),
            (T::MechApc1940, 0.10),
            (T::TankRhomb1916, 0.08), (T::TankLight1918, 0.10), (T::TankEarlyMed1934, 0.14),
            (T::TankMed1939, 0.18), (T::TankHeavy1942, 0.20),
        ] {
            if self.has(t) { m += v; }
        }
        m
    }

    pub fn armor_breakthrough_mult(&self) -> f32 {
        let mut m = 1.0f32;
        for (t, v) in [
            (T::ArmCar1904, 0.10), (T::ArmCar1914, 0.14), (T::ArmCar1928, 0.16),
            (T::Trucks1914, 0.05), (T::MotorInf1932, 0.08), (T::MechApc1940, 0.10),
            (T::TankRhomb1916, 0.12), (T::TankLight1918, 0.14), (T::TankEarlyMed1934, 0.16),
            (T::TankMed1939, 0.20), (T::TankHeavy1942, 0.24),
        ] {
            if self.has(t) { m += v; }
        }
        m
    }

    pub fn support_eng_bonus(&self) -> f32 {
        let mut b = 0.0f32;
        if self.has(T::Eng1895) { b += 0.10; }
        if self.has(T::Eng1914) { b += 0.12; }
        if self.has(T::Eng1936) { b += 0.15; }
        b
    }

    pub fn support_recon_bonus(&self) -> f32 {
        let mut b = 0.0f32;
        if self.has(T::Recon1900) { b += 0.10; }
        if self.has(T::Recon1916) { b += 0.12; }
        if self.has(T::Recon1936) { b += 0.15; }
        b
    }

    pub fn support_hosp_save(&self) -> f32 {
        let mut s = 0.0f32;
        if self.has(T::Hosp1900) { s += 0.04; }
        if self.has(T::Hosp1916) { s += 0.06; }
        if self.has(T::Hosp1938) { s += 0.08; }
        s
    }

    pub fn support_log_bonus(&self) -> f32 {
        let mut b = 0.0f32;
        if self.has(T::Log1900) { b += 0.10; }
        if self.has(T::Log1918) { b += 0.12; }
        if self.has(T::Log1936) { b += 0.15; }
        if self.has(T::Trucks1914) { b += 0.05; }
        b
    }

    pub fn signal_org_regen_mult(&self) -> f32 {
        let mut m = 1.0f32;
        if self.has(T::Sig1905) { m += 0.08; }
        if self.has(T::Sig1918) { m += 0.10; }
        if self.has(T::Sig1938) { m += 0.12; }
        m
    }

    pub fn signal_coord_bonus(&self) -> f32 {
        let mut b = 0.0f32;
        if self.has(T::Sig1905) { b += 0.04; }
        if self.has(T::Sig1918) { b += 0.05; }
        if self.has(T::Sig1938) { b += 0.06; }
        b
    }

    pub fn max_org_bonus(&self) -> f32 {
        let mut o = 0.0f32;
        if self.has(T::Mountaineers1914) { o += 2.0; }
        if self.has(T::Marines1918) { o += 2.0; }
        if self.has(T::Paratroopers1936) { o += 3.0; }
        o
    }

    pub fn medicine_loss_save(&self) -> f32 {
        let mut s = 0.0f32;
        if self.has(T::Helmets1915) { s += 0.04; }
        if self.has(T::Antiseptics1895) { s += 0.05; }
        if self.has(T::Vaccines1910) { s += 0.06; }
        if self.has(T::Penicillin1938) { s += 0.12; }
        s
    }

    pub fn manpower_growth_mult(&self) -> f32 {
        let mut m = 1.0f32;
        if self.has(T::Antiseptics1895) { m += 0.03; }
        if self.has(T::Vaccines1910) { m += 0.05; }
        if self.has(T::Penicillin1938) { m += 0.12; }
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
        (atk, def.max(0.5), brk.max(0.5), sup_bonus.min(0.65), (1.0 - loss_save).clamp(0.45, 1.0))
    }

    pub fn air_attack_mult(&self) -> f32 {
        let mut m = 1.0f32;
        if self.has(T::Fight1909) { m += 0.10; }
        if self.has(T::Fight1918) { m += 0.14; }
        if self.has(T::Fight1936) { m += 0.18; }
        if self.has(T::Fight1942) { m += 0.22; }
        m
    }

    pub fn air_ground_attack_mult(&self) -> f32 {
        let mut m = 1.0f32;
        if self.has(T::Zepp1900) { m += 0.08; }
        if self.has(T::Zepp1914) { m += 0.12; }
        if self.has(T::Cas1915) { m += 0.12; }
        if self.has(T::Cas1936) { m += 0.18; }
        if self.has(T::Cas1942) { m += 0.22; }
        if self.has(T::Bomb1914) { m += 0.10; }
        if self.has(T::Bomb1936) { m += 0.15; }
        if self.has(T::Bomb1942) { m += 0.20; }
        m
    }

    pub fn cargo_air_supply_save(&self) -> f32 {
        let mut s = 0.0f32;
        if self.has(T::CargoAir1918) { s += 0.10; }
        if self.has(T::CargoAir1936) { s += 0.15; }
        s
    }

    pub fn naval_power_mult(&self) -> f32 {
        let mut m = 1.0f32;
        for (t, v) in [
            (T::Dd1895, 0.04), (T::Dd1910, 0.06), (T::Dd1918, 0.08), (T::Dd1936, 0.10),
            (T::Cl1895, 0.05), (T::Cl1910, 0.07), (T::Cl1922, 0.09), (T::Cl1936, 0.11),
            (T::Bb1895, 0.06), (T::Bb1906, 0.10), (T::Bb1914, 0.12), (T::Bb1936, 0.16),
            (T::Sub1900, 0.04), (T::Sub1914, 0.06), (T::Sub1936, 0.08), (T::Sub1942, 0.10),
            (T::Cv1914, 0.05), (T::Cv1922, 0.09), (T::Cv1936, 0.13),
            (T::Optics1910, 0.08),
        ] {
            if self.has(t) { m += v; }
        }
        m
    }

    pub fn factory_output_mult(&self) -> f32 {
        let mut m = 1.0f32;
        for (t, v) in [
            (T::Tools1895, 0.06), (T::Tools1910, 0.07), (T::Tools1918, 0.08), (T::Tools1936, 0.10),
            (T::ConcInd1910, 0.08), (T::ConcInd1936, 0.12),
            (T::DispInd1910, 0.04), (T::DispInd1936, 0.06),
            (T::SyntheticsChem1936, 0.10),
        ] {
            if self.has(t) { m += v; }
        }
        m
    }

    pub fn factory_eff_gain_mult(&self) -> f32 {
        let mut m = 1.0f32;
        if self.has(T::Tools1895) { m += 0.10; }
        if self.has(T::Tools1910) { m += 0.12; }
        if self.has(T::Tools1918) { m += 0.15; }
        if self.has(T::Tools1936) { m += 0.18; }
        m
    }

    pub fn build_speed_mult(&self) -> f32 {
        let mut m = 1.0f32;
        if self.has(T::Constr1895) { m += 0.08; }
        if self.has(T::Constr1910) { m += 0.10; }
        if self.has(T::Constr1918) { m += 0.10; }
        if self.has(T::Constr1936) { m += 0.12; }
        m
    }

    // Флаги-крючки для конструкторов и ресурсов (v10)
    #[allow(dead_code)]
    pub fn resource_yield_mult(&self) -> f32 {
        let mut m = 1.0f32;
        if self.has(T::Excav1900) { m += 0.15; }
        if self.has(T::Excav1916) { m += 0.20; }
        if self.has(T::Excav1936) { m += 0.25; }
        m
    }

    #[allow(dead_code)]
    pub fn refinery_tier(&self) -> u8 {
        if self.has(T::SynRubber1936) { 2 } else if self.has(T::Refinery1914) { 1 } else { 0 }
    }

    #[allow(dead_code)]
    pub fn tank_tier(&self) -> u8 {
        if self.has(T::TankHeavy1942) { 5 }
        else if self.has(T::TankMed1939) { 4 }
        else if self.has(T::TankEarlyMed1934) { 3 }
        else if self.has(T::TankLight1918) { 2 }
        else if self.has(T::TankRhomb1916) { 1 }
        else { 0 }
    }

    #[allow(dead_code)]
    pub fn factory_bomb_resist(&self) -> f32 {
        let mut r = 0.0f32;
        if self.has(T::DispInd1910) { r += 0.25; }
        if self.has(T::DispInd1936) { r += 0.25; }
        r
    }

    // ===== СЕРИАЛИЗАЦИЯ В IFS2 (строка RES|{cid}|...) =====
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
        format!("{}|{:x}|{}|{}", self.max_slots, self.unlocked, slots_s, bonus_s)
    }

    pub fn apply_res_fields(&mut self, p: &[&str]) {
        if p.len() < 6 {
            return;
        }
        self.max_slots = p[2].parse::<u8>().unwrap_or(self.max_slots).clamp(2, 5);
        if let Ok(mask) = u128::from_str_radix(p[3], 16) {
            self.unlocked = mask;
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
// ВЕКТОРНЫЕ ИКОНКИ И МОБИЛЬНЫЙ UI ОКНА «НАУКА» (БЕЗ ЭМОДЗИ!)
// =====================================================================

pub enum ResearchUiAction {
    None,
    Close,
    SelectBranch(TechBranch),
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

fn hit(tap: Option<Vec2>, x: f32, y: f32, w: f32, h: f32) -> bool {
    tap.map(|p| p.x >= x && p.x <= x + w && p.y >= y && p.y <= y + h).unwrap_or(false)
}

pub fn draw_flask_icon(cx: f32, cy: f32, sz: f32, col: Color) {
    let top_y = cy - sz * 0.42;
    let neck_y = cy - sz * 0.10;
    let bot_y = cy + sz * 0.38;
    draw_rectangle(cx - sz * 0.12, top_y, sz * 0.24, neck_y - top_y + 1.0, col);
    draw_triangle(
        vec2(cx - sz * 0.12, neck_y),
        vec2(cx + sz * 0.12, neck_y),
        vec2(cx - sz * 0.38, bot_y),
        col,
    );
    draw_triangle(
        vec2(cx + sz * 0.12, neck_y),
        vec2(cx + sz * 0.38, bot_y),
        vec2(cx - sz * 0.38, bot_y),
        col,
    );
    draw_rectangle(cx - sz * 0.18, top_y, sz * 0.36, sz * 0.08, WHITE);
    draw_line(
        cx - sz * 0.26,
        cy + sz * 0.18,
        cx + sz * 0.26,
        cy + sz * 0.18,
        (sz * 0.09).max(1.2),
        Color::from_rgba(110, 245, 195, 255),
    );
}

fn draw_lock_mini(cx: f32, cy: f32, sz: f32, col: Color) {
    draw_circle_lines(cx, cy - sz * 0.14, sz * 0.20, (sz * 0.10).max(1.0), col);
    draw_rectangle(cx - sz * 0.28, cy - sz * 0.08, sz * 0.56, sz * 0.42, col);
}

fn draw_check_mini(cx: f32, cy: f32, sz: f32, col: Color) {
    let th = (sz * 0.16).max(1.3);
    draw_line(cx - sz * 0.30, cy, cx - sz * 0.06, cy + sz * 0.26, th, col);
    draw_line(cx - sz * 0.06, cy + sz * 0.26, cx + sz * 0.34, cy - sz * 0.26, th, col);
}

fn draw_clock_mini(cx: f32, cy: f32, sz: f32, col: Color) {
    draw_circle_lines(cx, cy, sz * 0.36, (sz * 0.11).max(1.0), col);
    draw_line(cx, cy, cx, cy - sz * 0.22, (sz * 0.10).max(1.0), col);
    draw_line(cx, cy, cx + sz * 0.18, cy + sz * 0.08, (sz * 0.10).max(1.0), col);
}

fn draw_tag_mini(cx: f32, cy: f32, sz: f32, col: Color) {
    draw_rectangle(cx - sz * 0.34, cy - sz * 0.22, sz * 0.56, sz * 0.44, col);
    draw_triangle(
        vec2(cx + sz * 0.22, cy - sz * 0.22),
        vec2(cx + sz * 0.40, cy),
        vec2(cx + sz * 0.22, cy + sz * 0.22),
        col,
    );
    draw_circle(cx - sz * 0.16, cy, sz * 0.08, Color::from_rgba(20, 22, 18, 255));
}

fn draw_branch_icon(branch: TechBranch, cx: f32, cy: f32, sz: f32, col: Color) {
    match branch {
        B::Infantry => {
            draw_line(cx - sz * 0.38, cy + sz * 0.22, cx + sz * 0.12, cy - sz * 0.08, (sz * 0.14).max(1.6), Color::from_rgba(196, 134, 68, 255));
            draw_line(cx + sz * 0.04, cy - sz * 0.04, cx + sz * 0.42, cy - sz * 0.26, (sz * 0.09).max(1.2), col);
        }
        B::Support => {
            draw_rectangle(cx - sz * 0.34, cy - sz * 0.26, sz * 0.68, sz * 0.52, col);
            draw_rectangle(cx - sz * 0.07, cy - sz * 0.18, sz * 0.14, sz * 0.36, Color::from_rgba(20, 26, 30, 255));
            draw_rectangle(cx - sz * 0.18, cy - sz * 0.07, sz * 0.36, sz * 0.14, Color::from_rgba(20, 26, 30, 255));
        }
        B::Armor => {
            draw_rectangle(cx - sz * 0.40, cy + sz * 0.04, sz * 0.80, sz * 0.24, col);
            draw_rectangle(cx - sz * 0.20, cy - sz * 0.16, sz * 0.38, sz * 0.20, col);
            draw_line(cx + sz * 0.16, cy - sz * 0.08, cx + sz * 0.46, cy - sz * 0.08, (sz * 0.09).max(1.3), WHITE);
        }
        B::Air => {
            draw_rectangle(cx - sz * 0.42, cy - sz * 0.06, sz * 0.84, sz * 0.12, col);
            draw_rectangle(cx - sz * 0.07, cy - sz * 0.34, sz * 0.14, sz * 0.68, col);
            draw_rectangle(cx - sz * 0.20, cy + sz * 0.24, sz * 0.40, sz * 0.09, col);
        }
        B::Navy => {
            draw_circle_lines(cx, cy - sz * 0.24, sz * 0.11, (sz * 0.09).max(1.1), col);
            draw_line(cx, cy - sz * 0.13, cx, cy + sz * 0.34, (sz * 0.11).max(1.3), col);
            draw_line(cx - sz * 0.26, cy, cx + sz * 0.26, cy, (sz * 0.09).max(1.1), col);
            draw_line(cx - sz * 0.30, cy + sz * 0.16, cx, cy + sz * 0.34, (sz * 0.11).max(1.3), col);
            draw_line(cx + sz * 0.30, cy + sz * 0.16, cx, cy + sz * 0.34, (sz * 0.11).max(1.3), col);
        }
        B::Science => {
            draw_circle(cx, cy - sz * 0.08, sz * 0.28, col);
            draw_rectangle(cx - sz * 0.13, cy + sz * 0.16, sz * 0.26, sz * 0.18, LIGHTGRAY);
            draw_line(cx - sz * 0.10, cy + sz * 0.38, cx + sz * 0.10, cy + sz * 0.38, (sz * 0.08).max(1.1), GRAY);
        }
        B::Industry => {
            draw_rectangle(cx - sz * 0.40, cy - sz * 0.02, sz * 0.80, sz * 0.40, col);
            draw_rectangle(cx + sz * 0.18, cy - sz * 0.40, sz * 0.15, sz * 0.38, col);
            draw_triangle(
                vec2(cx - sz * 0.40, cy - sz * 0.02),
                vec2(cx - sz * 0.40, cy - sz * 0.24),
                vec2(cx - sz * 0.10, cy - sz * 0.02),
                col,
            );
        }
    }
}

fn draw_tech_icon(id: TechId, cx: f32, cy: f32, sz: f32, col: Color) {
    let d = tech_def(id);
    match id {
        T::Helmets1915 => {
            draw_circle(cx, cy, sz * 0.30, col);
            draw_rectangle(cx - sz * 0.38, cy + sz * 0.08, sz * 0.76, sz * 0.12, col);
        }
        T::Mountaineers1914 => {
            draw_triangle(vec2(cx, cy - sz * 0.32), vec2(cx - sz * 0.38, cy + sz * 0.30), vec2(cx + sz * 0.38, cy + sz * 0.30), col);
        }
        T::Marines1918 => draw_branch_icon(B::Navy, cx, cy, sz, col),
        T::Paratroopers1936 => {
            draw_circle(cx, cy - sz * 0.12, sz * 0.30, col);
            draw_rectangle(cx - sz * 0.30, cy - sz * 0.12, sz * 0.60, sz * 0.20, Color::from_rgba(22, 26, 30, 255));
            draw_line(cx - sz * 0.28, cy - sz * 0.10, cx, cy + sz * 0.28, 1.0, col);
            draw_line(cx + sz * 0.28, cy - sz * 0.10, cx, cy + sz * 0.28, 1.0, col);
        }
        T::Antiseptics1895 | T::Vaccines1910 | T::Penicillin1938 => {
            let red = Color::from_rgba(232, 86, 86, 255);
            draw_rectangle(cx - sz * 0.30, cy - sz * 0.30, sz * 0.60, sz * 0.60, Color::from_rgba(235, 240, 245, 255));
            draw_rectangle(cx - sz * 0.09, cy - sz * 0.22, sz * 0.18, sz * 0.44, red);
            draw_rectangle(cx - sz * 0.22, cy - sz * 0.09, sz * 0.44, sz * 0.18, red);
        }
        T::Refinery1914 | T::SynRubber1936 => {
            draw_triangle(vec2(cx, cy - sz * 0.36), vec2(cx - sz * 0.26, cy + sz * 0.06), vec2(cx + sz * 0.26, cy + sz * 0.06), col);
            draw_circle(cx, cy + sz * 0.10, sz * 0.25, col);
        }
        T::Excav1900 | T::Excav1916 | T::Excav1936 => {
            draw_line(cx - sz * 0.28, cy + sz * 0.30, cx + sz * 0.22, cy - sz * 0.20, (sz * 0.12).max(1.2), col);
            draw_line(cx - sz * 0.08, cy - sz * 0.28, cx + sz * 0.34, cy + sz * 0.04, (sz * 0.14).max(1.4), WHITE);
        }
        _ => match (d.branch, d.row) {
            (B::Infantry, 1) => {
                draw_rectangle(cx - sz * 0.34, cy - sz * 0.08, sz * 0.68, sz * 0.16, col);
                draw_line(cx - sz * 0.14, cy + sz * 0.06, cx - sz * 0.30, cy + sz * 0.32, 1.3, col);
                draw_line(cx + sz * 0.06, cy + sz * 0.06, cx + sz * 0.20, cy + sz * 0.32, 1.3, col);
            }
            (B::Support, 1) => {
                draw_circle_lines(cx - sz * 0.16, cy, sz * 0.17, 1.3, col);
                draw_circle_lines(cx + sz * 0.16, cy, sz * 0.17, 1.3, col);
            }
            (B::Support, 2) => {
                let red = Color::from_rgba(232, 86, 86, 255);
                draw_rectangle(cx - sz * 0.08, cy - sz * 0.28, sz * 0.16, sz * 0.56, red);
                draw_rectangle(cx - sz * 0.28, cy - sz * 0.08, sz * 0.56, sz * 0.16, red);
            }
            (B::Support, 4) => {
                draw_line(cx, cy + sz * 0.32, cx, cy - sz * 0.22, 1.4, col);
                draw_circle_lines(cx, cy - sz * 0.22, sz * 0.16, 1.1, col);
                draw_circle_lines(cx, cy - sz * 0.22, sz * 0.28, 0.9, col);
            }
            (B::Air, 0) => {
                draw_rectangle(cx - sz * 0.32, cy - sz * 0.18, sz * 0.64, sz * 0.34, col);
                draw_circle(cx - sz * 0.30, cy - sz * 0.01, sz * 0.17, col);
                draw_circle(cx + sz * 0.30, cy - sz * 0.01, sz * 0.17, col);
            }
            (B::Air, 4) => {
                draw_rectangle(cx - sz * 0.30, cy - sz * 0.14, sz * 0.60, sz * 0.28, col);
                draw_line(cx - sz * 0.30, cy - sz * 0.14, cx + sz * 0.30, cy + sz * 0.14, 1.0, WHITE);
            }
            (B::Navy, 3) => {
                draw_rectangle(cx - sz * 0.36, cy + sz * 0.04, sz * 0.72, sz * 0.18, col);
                draw_rectangle(cx - sz * 0.08, cy - sz * 0.18, sz * 0.16, sz * 0.22, col);
            }
            (B::Navy, 4) => {
                draw_rectangle(cx - sz * 0.42, cy - sz * 0.06, sz * 0.84, sz * 0.14, col);
                draw_rectangle(cx - sz * 0.34, cy + sz * 0.08, sz * 0.68, sz * 0.18, Color::from_rgba(92, 128, 152, 255));
            }
            (B::Science, 2) => draw_flask_icon(cx, cy, sz, col),
            (B::Industry, 0) => {
                for k in 0..6 {
                    let a = k as f32 * std::f32::consts::TAU / 6.0;
                    draw_circle(cx + a.cos() * sz * 0.24, cy + a.sin() * sz * 0.24, sz * 0.09, col);
                }
                draw_circle(cx, cy, sz * 0.20, col);
                draw_circle(cx, cy, sz * 0.08, Color::from_rgba(20, 26, 30, 255));
            }
            (B::Industry, 1) => {
                draw_line(cx - sz * 0.24, cy + sz * 0.34, cx - sz * 0.24, cy - sz * 0.28, 1.6, col);
                draw_line(cx - sz * 0.26, cy - sz * 0.26, cx + sz * 0.34, cy - sz * 0.26, 1.6, col);
                draw_line(cx + sz * 0.22, cy - sz * 0.26, cx + sz * 0.22, cy + sz * 0.10, 1.2, WHITE);
            }
            _ => draw_branch_icon(d.branch, cx, cy, sz, col),
        },
    }
}

pub fn draw_research_panel(
    state: &ResearchState,
    current_year: i32,
    active_branch: TechBranch,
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
    draw_rectangle(dx + 3.0 * s, dy + 4.0 * s, dw, dh, Color::from_rgba(0, 0, 0, 120));
    draw_rectangle(dx, dy, dw, dh, Color::from_rgba(14, 18, 22, 246));
    draw_rectangle_lines(dx, dy, dw, dh, 1.8 * s, Color::from_rgba(168, 140, 78, 242));

    // Шапка
    draw_rectangle(dx + 2.0 * s, dy + 2.0 * s, dw - 4.0 * s, 26.0 * s, Color::from_rgba(24, 30, 34, 250));
    draw_line(dx, dy + 28.0 * s, dx + dw, dy + 28.0 * s, 1.2 * s, Color::from_rgba(140, 118, 70, 230));
    draw_flask_icon(dx + 16.0 * s, dy + 15.0 * s, 17.0 * s, Color::from_rgba(110, 238, 186, 255));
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
            draw_tech_icon(sl.tech, sx + 17.0 * s, sy + 17.0 * s, 18.0 * s, Color::from_rgba(155, 242, 218, 255));
            r_txt(&format!("{}", d.year), sx + 32.0 * s, sy + 15.0 * s, 10.6 * s, WHITE, font);
            r_txt(&format!("{}д", days_left), sx + 32.0 * s, sy + 28.0 * s, 9.6 * s, GOLD, font);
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

    // 7 компактных иконочных вкладок веток
    let ty = dy + 76.0 * s;
    let th = 34.0 * s;
    let tgap = 3.0 * s;
    let tab_w = (dw - 16.0 * s - 6.0 * tgap) / 7.0;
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
        let ic_col = if is_act { GOLD } else { Color::from_rgba(200, 212, 220, 245) };
        draw_branch_icon(br, tx + tab_w * 0.5, ty + 12.5 * s, 16.0 * s, ic_col);
        r_txt_c(br.short_label(), tx + tab_w * 0.5, ty + 29.5 * s, 8.6 * s, if is_act { GOLD } else { LIGHTGRAY }, font);
        if hit(tap, tx, ty, tab_w, th) {
            act = ResearchUiAction::SelectBranch(br);
        }
    }

    // Сетка карточек активной ветки: [значки углов] + [иконка] + [год] + [полоса]
    let gy = dy + 114.0 * s;
    let gh = 214.0 * s;
    let gx_base = dx + 8.0 * s;
    let gw = dw - 16.0 * s;
    draw_rectangle(gx_base, gy, gw, gh, Color::from_rgba(18, 22, 28, 232));
    draw_rectangle_lines(gx_base, gy, gw, gh, 1.0 * s, Color::from_rgba(68, 76, 86, 215));

    let rows = active_branch.rows() as usize;
    let cols = active_branch.cols() as usize;
    let cgap = 4.0 * s;
    let rgap = 4.0 * s;
    let inner_x = gx_base + 11.0 * s;
    let inner_w = gw - 22.0 * s;
    let card_w = (inner_w - (cols - 1) as f32 * cgap) / cols as f32;
    let card_h = ((gh - 10.0 * s - (rows - 1) as f32 * rgap) / rows as f32).min(62.0 * s);
    let total_rows_h = rows as f32 * card_h + (rows - 1) as f32 * rgap;
    let start_y = gy + (gh - total_rows_h) * 0.5;

    // Разделитель взаимоисключающей развилки индустрии (Концентр. / Рассред.)
    if active_branch == B::Industry {
        let mid_x = inner_x + 2.0 * (card_w + cgap) + card_w * 0.5;
        let mid_y = start_y + 2.0 * (card_h + rgap) + card_h * 0.5;
        r_txt_c("ИЛИ", mid_x, mid_y + 4.0 * s, 9.5 * s, Color::from_rgba(232, 178, 86, 240), font);
    }

    for d in ALL_TECHS.iter().filter(|t| t.branch == active_branch) {
        let cx = inner_x + d.col as f32 * (card_w + cgap);
        let cy = start_y + d.row as f32 * (card_h + rgap);

        // Короткая связь-стрелка от предыдущей карточки в том же ряду
        if let Some(pre) = d.prereq {
            let pd = tech_def(pre);
            if pd.branch == active_branch && pd.row == d.row && pd.col + 1 == d.col {
                let lx1 = cx - cgap;
                let lx2 = cx;
                let ly = cy + card_h * 0.5;
                let lc = if state.has(pre) {
                    Color::from_rgba(116, 206, 128, 235)
                } else {
                    Color::from_rgba(88, 96, 108, 220)
                };
                draw_line(lx1, ly, lx2, ly, 2.0 * s, lc);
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
                Color::from_rgba(110, 116, 126, 210),
            )
        };

        draw_rectangle(cx, cy, card_w, card_h, bg);
        draw_rectangle_lines(cx, cy, card_w, card_h, if is_sel { 2.0 * s } else { 1.0 * s }, brd);

        // Микро-значки в верхних углах карточки
        if done {
            draw_check_mini(cx + card_w - 8.5 * s, cy + 7.5 * s, 10.0 * s, Color::from_rgba(104, 236, 116, 255));
        } else if !prereq_ok || blocked_ex {
            draw_lock_mini(cx + card_w - 8.5 * s, cy + 7.5 * s, 9.5 * s, if blocked_ex { RED } else { GRAY });
        }
        if !done && !researching {
            if disc_pct > 0.01 {
                draw_tag_mini(cx + 8.5 * s, cy + 7.5 * s, 10.0 * s, GOLD);
            } else if aot_mult > 1.05 {
                draw_clock_mini(cx + 8.5 * s, cy + 7.5 * s, 9.5 * s, Color::from_rgba(244, 168, 68, 255));
            }
        }

        // Центр карточки: иконка + год (вертикально на высоких карточках, горизонтально на узких)
        if card_h >= 52.0 * s {
            draw_tech_icon(d.id, cx + card_w * 0.5, cy + card_h * 0.40, 19.0 * s, ic_col);
            r_txt_c(&format!("{}", d.year), cx + card_w * 0.5, cy + card_h - 10.0 * s, 10.6 * s, if done || avail || researching { WHITE } else { GRAY }, font);
        } else {
            draw_tech_icon(d.id, cx + 17.0 * s, cy + card_h * 0.52, 15.0 * s, ic_col);
            r_txt(&format!("{}", d.year), cx + 30.0 * s, cy + card_h * 0.62, 10.4 * s, if done || avail || researching { WHITE } else { GRAY }, font);
        }

        // Полоса прогресса внизу карточки
        let bar_y = cy + card_h - 4.5 * s;
        if done {
            draw_rectangle(cx + 2.0 * s, bar_y, card_w - 4.0 * s, 3.0 * s, Color::from_rgba(88, 212, 102, 235));
        } else if let Some(sl) = active_slot {
            let pct = (sl.progress / sl.work_cost).clamp(0.0, 1.0);
            draw_rectangle(cx + 2.0 * s, bar_y, card_w - 4.0 * s, 3.0 * s, Color::from_rgba(14, 22, 28, 255));
            draw_rectangle(cx + 2.0 * s, bar_y, (card_w - 4.0 * s) * pct, 3.0 * s, GOLD);
        }

        if hit(tap, cx, cy, card_w, card_h) {
            act = ResearchUiAction::SelectTech(d.id);
        }
    }

    // Нижняя компактная плашка выбранной технологии и кнопка действия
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

        draw_tech_icon(sel_id, gx_base + 21.0 * s, by + bh * 0.5, 22.0 * s, GOLD);
        r_txt(&format!("{} · {}", d.name, d.year), gx_base + 38.0 * s, by + 19.0 * s, 12.0 * s, GOLD, font);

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
        r_txt(
            &stat_line,
            gx_base + 38.0 * s,
            by + 37.5 * s,
            10.2 * s,
            if aot_mult > 1.05 && !done { Color::from_rgba(248, 186, 98, 255) } else { WHITE },
            font,
        );

        let bx = gx_base + gw - 122.0 * s;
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
