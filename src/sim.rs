use crate::decisions::{ALL_DECISIONS, DECISION_COUNT, DecisionId};
use crate::focuses::{FocusReward, focus_locked_by_excl, focuses_for_country};
use crate::geo_shapes::compute_coastal_provinces;
use crate::research::*;
use crate::world_1910::*;

pub const MAX_BUILD_QUEUE: usize = 64;
/// Потолок числа дивизий у каждой страны под управлением ИИ (иначе их число растёт бесконечно и грузит процессор).
pub const MAX_AI_DIVISIONS: usize = 80;
pub const BASE_COMBAT_WIDTH: u32 = 80;
pub const FLANK_COMBAT_WIDTH: u32 = 40;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuildKind {
    CivFactory,
    MilFactory,
    Infrastructure,
    Fort,
    Dockyard,
    Airbase,
}

impl BuildKind {
    pub fn label(self) -> &'static str {
        match self {
            BuildKind::CivFactory => "Гражд. фабрика",
            BuildKind::MilFactory => "Воен. завод",
            BuildKind::Infrastructure => "Инфраструктура",
            BuildKind::Fort => "Укрепления (Дот)",
            BuildKind::Dockyard => "Военная верфь",
            BuildKind::Airbase => "Аэродром",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            BuildKind::CivFactory => "Гр. фаб.",
            BuildKind::MilFactory => "Воен. зав.",
            BuildKind::Infrastructure => "Инфр.",
            BuildKind::Fort => "Дот",
            BuildKind::Dockyard => "Верфь",
            BuildKind::Airbase => "Аэродром",
        }
    }

    pub fn base_cost(self) -> f32 {
        match self {
            BuildKind::CivFactory => 10800.0,
            BuildKind::MilFactory => 7200.0,
            BuildKind::Infrastructure => 4500.0,
            BuildKind::Fort => 1500.0,
            BuildKind::Dockyard => 6400.0,
            BuildKind::Airbase => 3200.0,
        }
    }

    pub fn uses_factory_slot(self) -> bool {
        matches!(
            self,
            BuildKind::CivFactory | BuildKind::MilFactory | BuildKind::Dockyard
        )
    }
}

#[derive(Clone)]
pub struct BuildOrder {
    pub province: usize,
    pub kind: BuildKind,
    pub count: u32,
    pub progress: f32,
    pub cost: f32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BattalionKind {
    Infantry,   // Пехота (каска, шир. 2)
    Cavalry,    // Кавалерия (сабля, шир. 2)
    Artillery,  // Артиллерия (пушка, шир. 3)
    ArmoredCar, // Броневики (броня, шир. 2)
}

impl BattalionKind {
    pub fn label(self) -> &'static str {
        match self {
            BattalionKind::Infantry => "Пехота",
            BattalionKind::Cavalry => "Кавалерия",
            BattalionKind::Artillery => "Артиллерия",
            BattalionKind::ArmoredCar => "Броневики",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            BattalionKind::Infantry => "Пех.",
            BattalionKind::Cavalry => "Кав.",
            BattalionKind::Artillery => "Арт.",
            BattalionKind::ArmoredCar => "Брон.",
        }
    }

    pub fn width(self) -> u32 {
        match self {
            BattalionKind::Artillery => 3,
            _ => 2,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SupportKind {
    Engineers,     // Сапёрная рота
    Recon,         // Разведрота
    FieldHospital, // Полевой госпиталь
    Logistics,     // Рота снабжения
}

impl SupportKind {
    pub fn label(self) -> &'static str {
        match self {
            SupportKind::Engineers => "Сапёры",
            SupportKind::Recon => "Разведка",
            SupportKind::FieldHospital => "Госпиталь",
            SupportKind::Logistics => "Снабжение",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            SupportKind::Engineers => "Сап.",
            SupportKind::Recon => "Разв.",
            SupportKind::FieldHospital => "Госп.",
            SupportKind::Logistics => "Снаб.",
        }
    }
}

#[derive(Clone)]
pub struct DivisionTemplate {
    pub name: String,
    pub grid: [Option<BattalionKind>; 16], // 4 колонки x 4 ряда (как в HoI4)
    pub support: [Option<SupportKind>; 4], // 4 слота рот поддержки слева
    pub combat_width: u32,
    pub soft_attack: f32,
    pub defense: f32,
    pub breakthrough: f32,
    pub max_org: f32,
    pub speed: f32,
    pub supply_save: f32,
    pub hp_save: f32,
    pub req_manpower: f32,
    pub req_rifles: f32,
    pub req_artillery: f32,
    pub req_support: f32,
    pub train_days: f32,
}

impl DivisionTemplate {
    pub fn new_with_layout(
        name: &str,
        grid: [Option<BattalionKind>; 16],
        support: [Option<SupportKind>; 4],
    ) -> Self {
        let mut tpl = Self {
            name: name.to_string(),
            grid,
            support,
            combat_width: 0,
            soft_attack: 0.0,
            defense: 0.0,
            breakthrough: 0.0,
            max_org: 50.0,
            speed: 5.0,
            supply_save: 0.0,
            hp_save: 0.0,
            req_manpower: 0.0,
            req_rifles: 0.0,
            req_artillery: 0.0,
            req_support: 0.0,
            train_days: 30.0,
        };
        tpl.recompute();
        tpl
    }

    pub fn combat_battalion_count(&self) -> usize {
        self.grid.iter().filter(|b| b.is_some()).count()
    }

    pub fn recompute(&mut self) {
        let mut cw = 0u32;
        let mut sa = 0.0f32;
        let mut def = 0.0f32;
        let mut brk = 0.0f32;
        let mut org_sum = 0.0f32;
        let mut min_spd = 99.0f32;
        let mut b_cnt = 0.0f32;
        let mut mp = 0.0f32;
        let mut rif = 0.0f32;
        let mut art = 0.0f32;
        let mut sup = 0.0f32;

        for slot in &self.grid {
            let Some(bk) = slot else { continue; };
            b_cnt += 1.0;
            cw += bk.width();
            match bk {
                BattalionKind::Infantry => {
                    sa += 5.5;
                    def += 10.0;
                    brk += 3.2;
                    org_sum += 68.0;
                    min_spd = min_spd.min(5.0);
                    mp += 1.5;
                    rif += 20.0;
                }
                BattalionKind::Cavalry => {
                    sa += 4.5;
                    def += 6.0;
                    brk += 8.0;
                    org_sum += 72.0;
                    min_spd = min_spd.min(7.5);
                    mp += 1.2;
                    rif += 16.0;
                }
                BattalionKind::Artillery => {
                    sa += 14.5;
                    def += 4.5;
                    brk += 7.0;
                    org_sum += 18.0;
                    min_spd = min_spd.min(4.2);
                    mp += 0.8;
                    rif += 4.0;
                    art += 10.0;
                    sup += 2.0;
                }
                BattalionKind::ArmoredCar => {
                    sa += 8.5;
                    def += 7.5;
                    brk += 12.5;
                    org_sum += 45.0;
                    min_spd = min_spd.min(8.0);
                    mp += 0.8;
                    rif += 8.0;
                    art += 2.0;
                    sup += 10.0;
                }
            }
        }

        if b_cnt < 1.0 {
            b_cnt = 1.0;
            cw = 2;
            min_spd = 5.0;
        }

        let mut def_mult = 1.0f32;
        let mut brk_mult = 1.0f32;
        let mut spd_mult = 1.0f32;
        let mut sup_save = 0.0f32;
        let mut hp_save = 0.0f32;
        let mut sup_cnt = 0.0f32;

        for s_slot in &self.support {
            let Some(sk) = s_slot else { continue; };
            sup_cnt += 1.0;
            mp += 0.4;
            match sk {
                SupportKind::Engineers => {
                    def_mult += 0.14;
                    sa += 1.5;
                    def += 6.0;
                    org_sum += 45.0;
                    sup += 12.0;
                }
                SupportKind::Recon => {
                    brk_mult += 0.12;
                    spd_mult += 0.10;
                    brk += 3.0;
                    org_sum += 45.0;
                    sup += 10.0;
                }
                SupportKind::FieldHospital => {
                    hp_save += 0.18;
                    org_sum += 50.0;
                    sup += 14.0;
                }
                SupportKind::Logistics => {
                    sup_save += 0.50;
                    org_sum += 45.0;
                    sup += 12.0;
                }
            }
        }

        self.combat_width = cw.max(2);
        self.soft_attack = sa;
        self.defense = def * def_mult;
        self.breakthrough = brk * brk_mult;
        self.max_org = (org_sum / (b_cnt + sup_cnt * 0.65)).clamp(30.0, 95.0);
        self.speed = min_spd * spd_mult;
        self.supply_save = sup_save.min(0.75);
        self.hp_save = hp_save.min(0.35);
        self.req_manpower = mp.max(1.0);
        self.req_rifles = rif;
        self.req_artillery = art;
        self.req_support = sup;
        self.train_days = (22.0 + (b_cnt + sup_cnt * 0.5) * 4.0).round();
    }
}

#[derive(Clone)]
pub struct TrainingOrder {
    pub template_idx: usize,
    pub deploy_province: usize,
    pub count: u32,
    pub progress: f32,
    pub equipped: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ShipKind {
    Destroyer,
    Cruiser,
    Battleship,
}

impl ShipKind {
    pub fn label(self) -> &'static str {
        match self {
            ShipKind::Destroyer => "Эсминец",
            ShipKind::Cruiser => "Крейсер",
            ShipKind::Battleship => "Дредноут",
        }
    }

    pub fn cost(self) -> f32 {
        match self {
            ShipKind::Destroyer => 1800.0,
            ShipKind::Cruiser => 4200.0,
            ShipKind::Battleship => 9500.0,
        }
    }

    pub fn manpower(self) -> f32 {
        match self {
            ShipKind::Destroyer => 1.0,
            ShipKind::Cruiser => 2.5,
            ShipKind::Battleship => 5.0,
        }
    }

    pub fn power(self) -> f32 {
        match self {
            ShipKind::Destroyer => 8.0,
            ShipKind::Cruiser => 22.0,
            ShipKind::Battleship => 56.0,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ShipGun {
    Light102,
    Medium152,
    Heavy305,
}

impl ShipGun {
    pub fn label(self) -> &'static str {
        match self {
            ShipGun::Light102 => "102 мм лёгк.",
            ShipGun::Medium152 => "152 мм сред.",
            ShipGun::Heavy305 => "305 мм тяж.",
        }
    }
    pub fn next(self) -> Self {
        match self {
            ShipGun::Light102 => ShipGun::Medium152,
            ShipGun::Medium152 => ShipGun::Heavy305,
            ShipGun::Heavy305 => ShipGun::Light102,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ShipAux {
    None,
    Torpedoes,
    AntiAir,
    DepthCharges,
}

impl ShipAux {
    pub fn label(self) -> &'static str {
        match self {
            ShipAux::None => "Нет",
            ShipAux::Torpedoes => "Торпеды",
            ShipAux::AntiAir => "Зенитки",
            ShipAux::DepthCharges => "Глуб. бомбы",
        }
    }
    pub fn next(self) -> Self {
        match self {
            ShipAux::None => ShipAux::Torpedoes,
            ShipAux::Torpedoes => ShipAux::AntiAir,
            ShipAux::AntiAir => ShipAux::DepthCharges,
            ShipAux::DepthCharges => ShipAux::None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ShipArmor {
    Unarmored,
    CruiserBelt,
    DreadnoughtBelt,
}

impl ShipArmor {
    pub fn label(self) -> &'static str {
        match self {
            ShipArmor::Unarmored => "Без брони",
            ShipArmor::CruiserBelt => "Крейс. пояс",
            ShipArmor::DreadnoughtBelt => "Броня 300мм",
        }
    }
    pub fn next(self) -> Self {
        match self {
            ShipArmor::Unarmored => ShipArmor::CruiserBelt,
            ShipArmor::CruiserBelt => ShipArmor::DreadnoughtBelt,
            ShipArmor::DreadnoughtBelt => ShipArmor::Unarmored,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ShipEngine {
    SteamI,
    TurbineII,
    SuperTurbineIII,
}

impl ShipEngine {
    pub fn label(self) -> &'static str {
        match self {
            ShipEngine::SteamI => "Паровая I",
            ShipEngine::TurbineII => "Турбина II",
            ShipEngine::SuperTurbineIII => "Форсаж III",
        }
    }
    pub fn next(self) -> Self {
        match self {
            ShipEngine::SteamI => ShipEngine::TurbineII,
            ShipEngine::TurbineII => ShipEngine::SuperTurbineIII,
            ShipEngine::SuperTurbineIII => ShipEngine::SteamI,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ShipSpec {
    None,
    FireControl,
    CoalBunkers,
    MineRails,
}

impl ShipSpec {
    pub fn label(self) -> &'static str {
        match self {
            ShipSpec::None => "Нет",
            ShipSpec::FireControl => "Дальномер",
            ShipSpec::CoalBunkers => "Бункеры",
            ShipSpec::MineRails => "Мин. рельсы",
        }
    }
    pub fn next(self) -> Self {
        match self {
            ShipSpec::None => ShipSpec::FireControl,
            ShipSpec::FireControl => ShipSpec::CoalBunkers,
            ShipSpec::CoalBunkers => ShipSpec::MineRails,
            ShipSpec::MineRails => ShipSpec::None,
        }
    }
}

#[derive(Clone)]
pub struct ShipTemplate {
    pub name: String,
    pub hull: ShipKind,
    pub gun: ShipGun,
    pub aux: ShipAux,
    pub armor: ShipArmor,
    pub engine: ShipEngine,
    pub spec: ShipSpec,
    pub power: f32,
    pub armor_val: f32,
    pub speed: f32,
    pub cost: f32,
    pub manpower: f32,
}

impl ShipTemplate {
    pub fn new(
        name: &str,
        hull: ShipKind,
        gun: ShipGun,
        aux: ShipAux,
        armor: ShipArmor,
        engine: ShipEngine,
        spec: ShipSpec,
    ) -> Self {
        let mut s = Self {
            name: name.to_string(),
            hull,
            gun,
            aux,
            armor,
            engine,
            spec,
            power: 0.0,
            armor_val: 0.0,
            speed: 20.0,
            cost: 1800.0,
            manpower: 1.0,
        };
        s.recompute();
        s
    }

    pub fn recompute(&mut self) {
        let (base_p, base_a, base_s, base_c, base_mp): (f32, f32, f32, f32, f32) = match self.hull {
            ShipKind::Destroyer => (6.0, 2.0, 29.0, 1400.0, 1.0),
            ShipKind::Cruiser => (16.0, 10.0, 23.0, 3400.0, 2.5),
            ShipKind::Battleship => (42.0, 26.0, 18.0, 7800.0, 5.0),
        };
        let (gp, gc, gs): (f32, f32, f32) = match self.gun {
            ShipGun::Light102 => (3.0, 250.0, 0.0),
            ShipGun::Medium152 => (9.0, 750.0, -1.2),
            ShipGun::Heavy305 => (22.0, 1900.0, -3.0),
        };
        let (ap, ac): (f32, f32) = match self.aux {
            ShipAux::None => (0.0, 0.0),
            ShipAux::Torpedoes => (6.5, 350.0),
            ShipAux::AntiAir => (4.0, 300.0),
            ShipAux::DepthCharges => (5.0, 320.0),
        };
        let (arm_v, arm_c, arm_s): (f32, f32, f32) = match self.armor {
            ShipArmor::Unarmored => (0.0, 0.0, 1.0),
            ShipArmor::CruiserBelt => (10.0, 650.0, -1.5),
            ShipArmor::DreadnoughtBelt => (24.0, 1700.0, -3.5),
        };
        let (eng_s, eng_c): (f32, f32) = match self.engine {
            ShipEngine::SteamI => (0.0, 200.0),
            ShipEngine::TurbineII => (4.5, 650.0),
            ShipEngine::SuperTurbineIII => (8.5, 1300.0),
        };
        let (sp_p, sp_a, sp_c): (f32, f32, f32) = match self.spec {
            ShipSpec::None => (0.0, 0.0, 0.0),
            ShipSpec::FireControl => (7.0, 0.0, 450.0),
            ShipSpec::CoalBunkers => (2.0, 6.0, 300.0),
            ShipSpec::MineRails => (5.5, 2.0, 380.0),
        };

        self.armor_val = base_a + arm_v + sp_a;
        self.speed = (base_s + gs + arm_s + eng_s).clamp(11.0, 40.0);
        self.power = (base_p + gp + ap + sp_p) * (1.0 + self.armor_val * 0.006);
        self.cost = (base_c + gc + ac + arm_c + eng_c + sp_c).max(1200.0);
        self.manpower = base_mp;
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AirframeKind {
    Biplane,
    HeavyPlane,
    Zeppelin,
}

impl AirframeKind {
    pub fn label(self) -> &'static str {
        match self {
            AirframeKind::Biplane => "Биплан",
            AirframeKind::HeavyPlane => "Бомбер",
            AirframeKind::Zeppelin => "Дирижабль",
        }
    }
    pub fn next(self) -> Self {
        match self {
            AirframeKind::Biplane => AirframeKind::HeavyPlane,
            AirframeKind::HeavyPlane => AirframeKind::Zeppelin,
            AirframeKind::Zeppelin => AirframeKind::Biplane,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AirWeapon {
    SingleMg,
    TwinMg,
    LightBombs,
    HeavyBombs,
}

impl AirWeapon {
    pub fn label(self) -> &'static str {
        match self {
            AirWeapon::SingleMg => "Пулемёт I",
            AirWeapon::TwinMg => "Спар. пулем.",
            AirWeapon::LightBombs => "Лёгк. бомбы",
            AirWeapon::HeavyBombs => "Тяж. бомбы",
        }
    }
    pub fn next(self) -> Self {
        match self {
            AirWeapon::SingleMg => AirWeapon::TwinMg,
            AirWeapon::TwinMg => AirWeapon::LightBombs,
            AirWeapon::LightBombs => AirWeapon::HeavyBombs,
            AirWeapon::HeavyBombs => AirWeapon::SingleMg,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AirEngine {
    Rotary80,
    Inline150,
    Twin260,
}

impl AirEngine {
    pub fn label(self) -> &'static str {
        match self {
            AirEngine::Rotary80 => "Ротат. 80л.с.",
            AirEngine::Inline150 => "Рядн. 150л.с.",
            AirEngine::Twin260 => "Двойн. 260л.с.",
        }
    }
    pub fn next(self) -> Self {
        match self {
            AirEngine::Rotary80 => AirEngine::Inline150,
            AirEngine::Inline150 => AirEngine::Twin260,
            AirEngine::Twin260 => AirEngine::Rotary80,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AirDefense {
    Canvas,
    ArmorPlate,
    ExtraTanks,
    ReconCamera,
}

impl AirDefense {
    pub fn label(self) -> &'static str {
        match self {
            AirDefense::Canvas => "Полотно",
            AirDefense::ArmorPlate => "Бронеспинка",
            AirDefense::ExtraTanks => "Доп. баки",
            AirDefense::ReconCamera => "Фотокамера",
        }
    }
    pub fn next(self) -> Self {
        match self {
            AirDefense::Canvas => AirDefense::ArmorPlate,
            AirDefense::ArmorPlate => AirDefense::ExtraTanks,
            AirDefense::ExtraTanks => AirDefense::ReconCamera,
            AirDefense::ReconCamera => AirDefense::Canvas,
        }
    }
}

#[derive(Clone)]
pub struct AirTemplate {
    pub name: String,
    pub frame: AirframeKind,
    pub weapon: AirWeapon,
    pub engine: AirEngine,
    pub defense: AirDefense,
    pub air_attack: f32,
    pub ground_attack: f32,
    pub agility: f32,
    pub range: u8,
    pub cost_planes: f32,
}

impl AirTemplate {
    pub fn new(
        name: &str,
        frame: AirframeKind,
        weapon: AirWeapon,
        engine: AirEngine,
        defense: AirDefense,
    ) -> Self {
        let mut a = Self {
            name: name.to_string(),
            frame,
            weapon,
            engine,
            defense,
            air_attack: 10.0,
            ground_attack: 6.0,
            agility: 40.0,
            range: 1,
            cost_planes: 20.0,
        };
        a.recompute();
        a
    }

    pub fn recompute(&mut self) {
        let (ba, bg, bag, br, bc): (f32, f32, f32, u8, f32) = match self.frame {
            AirframeKind::Biplane => (8.0, 2.0, 48.0, 1, 16.0),
            AirframeKind::HeavyPlane => (4.0, 9.0, 24.0, 1, 22.0),
            AirframeKind::Zeppelin => (3.0, 14.0, 10.0, 2, 26.0),
        };
        let (wa, wg, wag, wc): (f32, f32, f32, f32) = match self.weapon {
            AirWeapon::SingleMg => (6.0, 1.0, 0.0, 2.0),
            AirWeapon::TwinMg => (12.0, 2.0, -3.0, 4.0),
            AirWeapon::LightBombs => (2.0, 8.0, -5.0, 4.0),
            AirWeapon::HeavyBombs => (1.0, 15.0, -10.0, 6.0),
        };
        let (eag, ec): (f32, f32) = match self.engine {
            AirEngine::Rotary80 => (0.0, 0.0),
            AirEngine::Inline150 => (8.0, 3.0),
            AirEngine::Twin260 => (14.0, 6.0),
        };
        let (da, dg, dag, dr, dc): (f32, f32, f32, u8, f32) = match self.defense {
            AirDefense::Canvas => (0.0, 0.0, 4.0, 0, 0.0),
            AirDefense::ArmorPlate => (3.0, 2.0, -4.0, 0, 2.0),
            AirDefense::ExtraTanks => (0.0, 0.0, -5.0, 1, 2.0),
            AirDefense::ReconCamera => (4.0, 5.0, -2.0, 0, 2.0),
        };

        self.air_attack = (ba + wa + da).max(2.0);
        self.ground_attack = (bg + wg + dg).max(1.0);
        self.agility = (bag + wag + eag + dag).clamp(6.0, 85.0);
        self.range = (br + dr).min(2);
        self.cost_planes = (bc + wc + ec + dc).clamp(14.0, 36.0);
    }
}

pub fn default_ship_templates() -> Vec<ShipTemplate> {
    vec![
        ShipTemplate::new(
            "Эсминец 1910",
            ShipKind::Destroyer,
            ShipGun::Light102,
            ShipAux::Torpedoes,
            ShipArmor::Unarmored,
            ShipEngine::TurbineII,
            ShipSpec::None,
        ),
        ShipTemplate::new(
            "Бронепал. крейсер",
            ShipKind::Cruiser,
            ShipGun::Medium152,
            ShipAux::AntiAir,
            ShipArmor::CruiserBelt,
            ShipEngine::TurbineII,
            ShipSpec::FireControl,
        ),
        ShipTemplate::new(
            "Дредноут 1910",
            ShipKind::Battleship,
            ShipGun::Heavy305,
            ShipAux::AntiAir,
            ShipArmor::DreadnoughtBelt,
            ShipEngine::SteamI,
            ShipSpec::FireControl,
        ),
    ]
}

pub fn default_air_templates() -> Vec<AirTemplate> {
    vec![
        AirTemplate::new(
            "Истребитель 1910",
            AirframeKind::Biplane,
            AirWeapon::TwinMg,
            AirEngine::Rotary80,
            AirDefense::Canvas,
        ),
        AirTemplate::new(
            "Штурмовик 1910",
            AirframeKind::HeavyPlane,
            AirWeapon::LightBombs,
            AirEngine::Inline150,
            AirDefense::ArmorPlate,
        ),
        AirTemplate::new(
            "Дирижабль 1910",
            AirframeKind::Zeppelin,
            AirWeapon::HeavyBombs,
            AirEngine::Twin260,
            AirDefense::ExtraTanks,
        ),
    ]
}

#[derive(Clone)]
pub struct NavalOrder {
    pub kind: ShipKind,
    pub template_idx: usize,
    pub count: u32,
    pub progress: f32,
    pub cost: f32,
}

pub const SEA_ZONE_COUNT: usize = 12;

pub fn sea_zone_name(z: u8) -> &'static str {
    match z {
        0 => "Балтийское море",
        1 => "Северное море",
        2 => "Ла-Манш и Вост. Атлантика",
        3 => "Западное Средиземноморье",
        4 => "Вост. Средиземноморье и Адриатика",
        5 => "Чёрное море",
        6 => "Красное море и Перс. залив",
        7 => "Индийский океан",
        8 => "Южно-Китайское море",
        9 => "Японское и Вост.-Китайское м.",
        10 => "Тихий океан",
        _ => "Зап. Атлантика и Карибы",
    }
}

pub fn sea_zone_short(z: u8) -> &'static str {
    match z {
        0 => "Балтика",
        1 => "Сев. море",
        2 => "Вост. Атл.",
        3 => "Зап. Средиз.",
        4 => "Вост. Средиз.",
        5 => "Чёрное м.",
        6 => "Красное м.",
        7 => "Инд. океан",
        8 => "Юж.-Кит. м.",
        9 => "Япон. море",
        10 => "Тихий ок.",
        _ => "Зап. Атл.",
    }
}

pub fn sea_zone_anchor(z: u8) -> (f32, f32) {
    match z {
        0 => (19.8, 57.6),
        1 => (3.2, 56.8),
        2 => (-11.5, 45.5),
        3 => (8.2, 38.8),
        4 => (21.5, 35.2),
        5 => (34.5, 43.3),
        6 => (41.5, 17.5),
        7 => (72.0, 8.0),
        8 => (114.0, 11.5),
        9 => (131.5, 35.5),
        10 => (-152.0, 16.0),
        _ => (-58.0, 25.0),
    }
}

pub fn province_sea_zone(lon: f32, lat: f32) -> u8 {
    // Чёрное море
    if (26.5..=43.5).contains(&lon) && (40.7..=48.2).contains(&lat) {
        return 5;
    }
    // Балтийское море (кроме западной Норвегии и Северного моря)
    if (10.0..=31.5).contains(&lon) && (53.2..=66.5).contains(&lat) {
        return 0;
    }
    // Адриатическое море и Восточное Средиземноморье
    if ((11.4..=20.6).contains(&lon) && (40.0..=46.6).contains(&lat))
        || ((15.4..=37.0).contains(&lon) && (29.5..=41.8).contains(&lat))
    {
        return 4;
    }
    // Западное Средиземноморье
    if (-5.6..=15.4).contains(&lon) && (30.0..=44.8).contains(&lat) {
        return 3;
    }
    // Красное море, Аденский и Персидский заливы
    if (31.5..=61.0).contains(&lon) && (1.5..=30.5).contains(&lat) {
        return 6;
    }
    // Северное море
    if (-4.8..=10.5).contains(&lon) && (50.8..=65.0).contains(&lat) {
        return 1;
    }
    // Ла-Манш и Восточная Атлантика
    if (-28.0..=19.5).contains(&lon) && (-38.0..=72.0).contains(&lat) {
        return 2;
    }
    // Индийский океан
    if (19.5..=105.0).contains(&lon) && (-45.0..=28.0).contains(&lat) {
        return 7;
    }
    // Южно-Китайское море и архипелаг
    if (100.0..=127.0).contains(&lon) && (-12.0..=25.5).contains(&lat) {
        return 8;
    }
    // Японское и Восточно-Китайское моря
    if (117.0..=148.0).contains(&lon) && (25.5..=52.0).contains(&lat) {
        return 9;
    }
    // Западная Атлантика и Карибское море
    if lon <= -28.0 && lon >= -100.0 && lat <= 70.0 && lat >= -60.0 {
        if lon < -76.0 && lat < 24.0 && lat > -55.0 {
            return 10;
        }
        return 11;
    }
    10
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NavalMission {
    HoldInPort,
    Patrol,
    StrikeForce,
    ConvoyEscort,
    ConvoyRaiding,
}

impl NavalMission {
    pub fn all() -> [NavalMission; 5] {
        [
            NavalMission::HoldInPort,
            NavalMission::Patrol,
            NavalMission::StrikeForce,
            NavalMission::ConvoyEscort,
            NavalMission::ConvoyRaiding,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            NavalMission::HoldInPort => "В ПОРТУ",
            NavalMission::Patrol => "ПАТРУЛЬ",
            NavalMission::StrikeForce => "УДАРН.",
            NavalMission::ConvoyEscort => "ЭСКОРТ",
            NavalMission::ConvoyRaiding => "РЕЙД",
        }
    }

    pub fn supremacy_weight(self) -> f32 {
        match self {
            NavalMission::HoldInPort => 0.0,
            NavalMission::Patrol => 1.00,
            NavalMission::StrikeForce => 1.25,
            NavalMission::ConvoyEscort => 0.85,
            NavalMission::ConvoyRaiding => 0.55,
        }
    }

    pub fn to_u8(self) -> u8 {
        match self {
            NavalMission::HoldInPort => 0,
            NavalMission::Patrol => 1,
            NavalMission::StrikeForce => 2,
            NavalMission::ConvoyEscort => 3,
            NavalMission::ConvoyRaiding => 4,
        }
    }

    pub fn from_u8(v: u8) -> NavalMission {
        match v {
            0 => NavalMission::HoldInPort,
            2 => NavalMission::StrikeForce,
            3 => NavalMission::ConvoyEscort,
            4 => NavalMission::ConvoyRaiding,
            _ => NavalMission::Patrol,
        }
    }
}

#[derive(Clone)]
pub struct NavalBattleReport {
    pub date: String,
    pub sea_zone: u8,
    pub winner_tag: &'static str,
    pub loser_tag: &'static str,
    pub sunk_dd: u32,
    pub sunk_ca: u32,
    pub sunk_bb: u32,
    pub convoys_sunk: u32,
    pub summary: String,
}

pub struct Fleet {
    pub owner: usize,
    pub name: String,
    pub port_province: usize,
    pub sea_zone: u8,
    pub mission: NavalMission,
    pub destroyers: u32,
    pub cruisers: u32,
    pub battleships: u32,
    pub damage: f32,
}

impl Fleet {
    pub fn total_ships(&self) -> u32 {
        self.destroyers + self.cruisers + self.battleships
    }

    /// Коэффициент охранения HoI4: на каждый линкор нужно 3 корабля охранения (ЭСМ или КР).
    pub fn screening_pct(&self) -> u32 {
        if self.battleships == 0 {
            100
        } else {
            (((self.destroyers + self.cruisers) * 100) / (self.battleships * 3)).min(100)
        }
    }

    pub fn naval_power_with(&self, templates: &[ShipTemplate]) -> f32 {
        let dd_p = templates
            .iter()
            .filter(|t| t.hull == ShipKind::Destroyer)
            .map(|t| t.power)
            .fold(ShipKind::Destroyer.power(), f32::max);
        let ca_p = templates
            .iter()
            .filter(|t| t.hull == ShipKind::Cruiser)
            .map(|t| t.power)
            .fold(ShipKind::Cruiser.power(), f32::max);
        let bb_p = templates
            .iter()
            .filter(|t| t.hull == ShipKind::Battleship)
            .map(|t| t.power)
            .fold(ShipKind::Battleship.power(), f32::max);
        let raw = self.destroyers as f32 * dd_p + self.cruisers as f32 * ca_p + self.battleships as f32 * bb_p;
        raw * (1.0 - self.damage.clamp(0.0, 95.0) * 0.006)
    }

    pub fn effective_supremacy(&self, templates: &[ShipTemplate], nav_mult: f32) -> f32 {
        self.naval_power_with(templates) * nav_mult * self.mission.supremacy_weight()
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AirMission {
    Standby,
    AirSuperiority,
    CloseAirSupport,
}

impl AirMission {
    pub fn label(self) -> &'static str {
        match self {
            AirMission::Standby => "В ангарах",
            AirMission::AirSuperiority => "Господство",
            AirMission::CloseAirSupport => "Штурмовка",
        }
    }
}

pub struct AirWing {
    pub owner: usize,
    pub province: usize,
    pub mission: AirMission,
    pub template_idx: usize,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OccupationLaw {
    CivilianOversight,
    LocalPolice,
    MilitaryGovernor,
    MartialLaw,
    BrutalOppression,
}

impl OccupationLaw {
    pub fn all() -> [OccupationLaw; 5] {
        [
            OccupationLaw::CivilianOversight,
            OccupationLaw::LocalPolice,
            OccupationLaw::MilitaryGovernor,
            OccupationLaw::MartialLaw,
            OccupationLaw::BrutalOppression,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            OccupationLaw::CivilianOversight => "Гражд. надзор",
            OccupationLaw::LocalPolice => "Местн. полиция",
            OccupationLaw::MilitaryGovernor => "Воен. губернатор",
            OccupationLaw::MartialLaw => "Воен. положение",
            OccupationLaw::BrutalOppression => "Жёсткий террор",
        }
    }

    pub fn garrison_mult(self) -> f32 {
        match self {
            OccupationLaw::CivilianOversight => 0.60,
            OccupationLaw::LocalPolice => 0.90,
            OccupationLaw::MilitaryGovernor => 1.35,
            OccupationLaw::MartialLaw => 1.85,
            OccupationLaw::BrutalOppression => 2.40,
        }
    }

    pub fn resistance_reduction(self) -> f32 {
        match self {
            OccupationLaw::CivilianOversight => 8.0,
            OccupationLaw::LocalPolice => 18.0,
            OccupationLaw::MilitaryGovernor => 30.0,
            OccupationLaw::MartialLaw => 44.0,
            OccupationLaw::BrutalOppression => 62.0,
        }
    }

    pub fn compliance_gain(self) -> f32 {
        match self {
            OccupationLaw::CivilianOversight => 0.24,
            OccupationLaw::LocalPolice => 0.16,
            OccupationLaw::MilitaryGovernor => 0.10,
            OccupationLaw::MartialLaw => 0.05,
            OccupationLaw::BrutalOppression => 0.015,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ConscriptionLaw {
    Volunteer,
    Limited,
    Extensive,
    ServiceByReq,
}

impl ConscriptionLaw {
    pub fn all() -> [ConscriptionLaw; 4] {
        [
            ConscriptionLaw::Volunteer,
            ConscriptionLaw::Limited,
            ConscriptionLaw::Extensive,
            ConscriptionLaw::ServiceByReq,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            ConscriptionLaw::Volunteer => "Добровольцы",
            ConscriptionLaw::Limited => "Огр. призыв",
            ConscriptionLaw::Extensive => "Расш. призыв",
            ConscriptionLaw::ServiceByReq => "Всеобщ. призыв",
        }
    }

    pub fn manpower_mult(self) -> f32 {
        match self {
            ConscriptionLaw::Volunteer => 1.0,
            ConscriptionLaw::Limited => 1.45,
            ConscriptionLaw::Extensive => 2.0,
            ConscriptionLaw::ServiceByReq => 2.75,
        }
    }

    pub fn cost_pp(self) -> f32 {
        50.0
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EconomyLaw {
    Civilian,
    EarlyMob,
    PartialMob,
    WarEconomy,
}

impl EconomyLaw {
    pub fn all() -> [EconomyLaw; 4] {
        [
            EconomyLaw::Civilian,
            EconomyLaw::EarlyMob,
            EconomyLaw::PartialMob,
            EconomyLaw::WarEconomy,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            EconomyLaw::Civilian => "Гражд. экон.",
            EconomyLaw::EarlyMob => "Ранняя моб.",
            EconomyLaw::PartialMob => "Част. моб.",
            EconomyLaw::WarEconomy => "Воен. экон.",
        }
    }

    pub fn consumer_goods_rate(self) -> f32 {
        match self {
            EconomyLaw::Civilian => 0.30,
            EconomyLaw::EarlyMob => 0.24,
            EconomyLaw::PartialMob => 0.18,
            EconomyLaw::WarEconomy => 0.12,
        }
    }

    pub fn build_speed_mult(self) -> f32 {
        match self {
            EconomyLaw::Civilian => 0.92,
            EconomyLaw::EarlyMob => 1.00,
            EconomyLaw::PartialMob => 1.14,
            EconomyLaw::WarEconomy => 1.28,
        }
    }

    pub fn cost_pp(self) -> f32 {
        50.0
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TradeLaw {
    FreeTrade,
    ExportFocus,
    LimitedExports,
    ClosedEconomy,
}

impl TradeLaw {
    pub fn all() -> [TradeLaw; 4] {
        [
            TradeLaw::FreeTrade,
            TradeLaw::ExportFocus,
            TradeLaw::LimitedExports,
            TradeLaw::ClosedEconomy,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            TradeLaw::FreeTrade => "Своб. торговля",
            TradeLaw::ExportFocus => "Экспорт. фокус",
            TradeLaw::LimitedExports => "Огр. экспорт",
            TradeLaw::ClosedEconomy => "Закрытая экон.",
        }
    }

    pub fn prod_mult(self) -> f32 {
        match self {
            TradeLaw::FreeTrade => 1.15,
            TradeLaw::ExportFocus => 1.10,
            TradeLaw::LimitedExports => 1.05,
            TradeLaw::ClosedEconomy => 1.00,
        }
    }

    pub fn cost_pp(self) -> f32 {
        50.0
    }
}


#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AutonomyLevel {
    Dominion,
    Protectorate,
    Colony,
    Puppet,
}

impl AutonomyLevel {
    pub fn label(self) -> &'static str {
        match self {
            AutonomyLevel::Dominion => "Доминион",
            AutonomyLevel::Protectorate => "Протекторат",
            AutonomyLevel::Colony => "Колония",
            AutonomyLevel::Puppet => "Марионетка",
        }
    }

    pub fn civ_tribute_rate(self) -> f32 {
        match self {
            AutonomyLevel::Dominion => 0.00,
            AutonomyLevel::Protectorate => 0.15,
            AutonomyLevel::Colony => 0.25,
            AutonomyLevel::Puppet => 0.35,
        }
    }

    pub fn mil_tribute_rate(self) -> f32 {
        match self {
            AutonomyLevel::Dominion => 0.00,
            AutonomyLevel::Protectorate => 0.10,
            AutonomyLevel::Colony => 0.25,
            AutonomyLevel::Puppet => 0.50,
        }
    }

    pub fn lower(self) -> Option<AutonomyLevel> {
        match self {
            AutonomyLevel::Dominion => Some(AutonomyLevel::Protectorate),
            AutonomyLevel::Protectorate => Some(AutonomyLevel::Colony),
            AutonomyLevel::Colony => Some(AutonomyLevel::Puppet),
            AutonomyLevel::Puppet => None,
        }
    }

    pub fn raise(self) -> Option<AutonomyLevel> {
        match self {
            AutonomyLevel::Puppet => Some(AutonomyLevel::Colony),
            AutonomyLevel::Colony => Some(AutonomyLevel::Protectorate),
            AutonomyLevel::Protectorate => Some(AutonomyLevel::Dominion),
            AutonomyLevel::Dominion => None,
        }
    }
}

pub fn country_leader_info(tag: &str, cname: &str) -> (&'static str, &'static str, &'static str) {
    match tag {
        "РУС" | "RUS" => ("Николай II", "Самодержавная монархия", "Бесконечная ширь"),
        "ГЕР" | "GER" => ("Вильгельм II", "Кайзеровская империя", "Прусский генштаб"),
        "АВВ" | "АВГ" | "AUH" => ("Франц Иосиф I", "Дуалист. монархия", "Лоскутная империя"),
        "ФРА" | "FRA" => ("Арман Фальер", "Третья республика", "Реванш за Эльзас"),
        "БРИ" | "ВБР" | "GBR" => ("Георг V", "Конст. монархия", "Владычица морей"),
        "ОСМ" | "OTT" => ("Мехмед V", "Конст. султанат", "Больной человек Европы"),
        "ИТА" | "ITA" => ("Виктор Эммануил III", "Конст. монархия", "Мечта о Средиземном"),
        "США" | "USA" => ("Уильям Говард Тафт", "Федерат. республика", "Промышленный гигант"),
        "ЯПО" | "JAP" => ("Император Мэйдзи", "Императорская власть", "Восходящее солнце"),
        "ЦИН" | "КИТ" | "CHI" => ("Император Пу И", "Империя Цин", "Спящий дракон"),
        "ИСП" | "SPA" => ("Альфонсо XIII", "Конст. монархия", "Потерянные колонии"),
        "ПОР" | "POR" => ("Мануэл II", "Конст. монархия", "Заморские владения"),
        "СЕР" | "SER" => ("Пётр I Карагеоргиевич", "Конст. монархия", "Балканский щит"),
        "БЛГ" | "BUL" => ("Фердинанд I", "Царство Болгария", "Пруссия Балкан"),
        "РУМ" | "ROM" => ("Кароль I", "Конст. монархия", "Нефть Плоешти"),
        "ГРЕ" | "GRE" => ("Георг I", "Конст. монархия", "Великая идея"),
        "БРА" | "BRA" => ("Нилу Песанья", "Республика", "Кофейная республика"),
        "АРГ" | "ARG" => ("Хосе Фигероа Алькорта", "Республика", "Житница Юга"),
        "МЕК" | "MEX" => ("Порфирио Диас", "Президентская дикт.", "Порфириат"),
        "ШВЕ" | "SWE" => ("Густав V", "Конст. монархия", "Северный нейтралитет"),
        "НИД" | "HOL" => ("Вильгельмина", "Конст. монархия", "Ост-Индская торговля"),
        "БЕЛ" | "BEL" => ("Альберт I", "Конст. монархия", "Нейтральный барьер"),
        "ИНД" => ("Граф Минто", "Колониал. администрация", "Жемчужина короны"),
        "КАН" => ("Граф Грей", "Доминион", "Северный форпост"),
        "АВС" => ("Граф Дадли", "Доминион", "Южный континент"),
        "ЮАС" => ("Луис Бота", "Доминион", "Золото и алмазы Витватерсранда"),
        "НЗЛ" => ("Лорд Ислингтон", "Доминион", "Далёкие острова"),
        "ЕГИ" => ("Аббас II Хильми", "Протекторат (Хедиват)", "Страж Суэцкого канала"),
        "ФИН" => ("Франц-Альберт Зейн", "Великое княжество", "Автономия Севера"),
        "БУХ" => ("Сеид Абдул-Ахад-хан", "Эмират (протекторат)", "Шёлковый путь"),
        "ХИВ" => ("Мухаммад Рахим-хан II", "Ханство (протекторат)", "Оазис Амударьи"),
        "ИНК" => ("Антони Клобуковский", "Колониал. федерация", "Каучук и рис"),
        "ОИД" => ("Александр Иденбург", "Колония Нидерландов", "Нефть и пряности"),
        "КОР" => ("Император Сунджон", "Протекторат Японии", "Утренняя свежесть"),
        "ФИЛ" => ("Уильям Кэмерон Форбс", "Островное правительство", "Форпост в Тихом океане"),
        "КОН" => ("Теофиль Вахис", "Колониал. администрация", "Кладовая Центральной Африки"),
        _ => {
            if cname.contains("империя") || cname.contains("Империя") {
                ("Император", "Монархия", "Имперские традиции")
            } else if cname.contains("Королевство") || cname.contains("королевство") {
                ("Король", "Конст. монархия", "Королевская гвардия")
            } else {
                ("Глава государства", "Республика", "Национальный суверенитет")
            }
        }
    }
}

pub fn country_brief_history(tag: &str, cname: &str) -> &'static str {
    match tag {
        "РУС" | "RUS" => "Крупнейшая континентальная империя мира. После потрясений 1905 года экономика быстро растёт, но армия требует перевооружения. На Балканах и у западных границ сгущаются тучи перед схваткой с Центральными державами.",
        "ГЕР" | "GER" => "Молодая промышленная сверхдержава в центре Европы. Кайзер Вильгельм II стремится к «месту под солнцем» и строит флот, бросая вызов Британии. Зажатая между Францией и Россией, Германия делает ставку на молниеносный удар.",
        "АВВ" | "АВГ" | "AUH" => "Двуединая монархия Габсбургов объединяет десятки народов под одной короной. Аннексия Боснии обострила отношения с Сербией и Россией. Удержать лоскутную империю в надвигающейся буре будет непросто.",
        "ФРА" | "FRA" => "Третья республика обладает обширной колониальной империей и союзом с Россией и Британией. В обществе не утихает жажда реванша за поражение 1871 года и возвращения Эльзаса и Лотарингии.",
        "БРИ" | "ВБР" | "GBR" => "Империя, над которой никогда не заходит солнце. Владычица морей опирается на Гранд-Флит и колоссальные ресурсы колоний, но рост германского флота и напряжённость в Европе угрожают вековому равновесию.",
        "ОСМ" | "OTT" => "Некогда могущественная империя переживает глубокий кризис после младотурецкой революции. Владения на Балканах и в Северной Африке под ударом соседей. Лишь реформы и сильные союзники способны спасти Константинополь.",
        "ИТА" | "ITA" => "Объединённое королевство ищет пути к статусу великой державы. Формально состоя в Тройственном союзе, Рим присматривается к османской Ливии и землям на Адриатике, лавируя между военными блоками.",
        "США" | "USA" => "За океаном набирает мощь промышленный гигант Нового Света. Доктрина Монро и изоляционизм держат Вашингтон в стороне от европейских распрей, но контроль над Панамским каналом и флотом открывает путь к мировому лидерству.",
        "ЯПО" | "JAP" => "После триумфа в войне с Россией и аннексии Кореи Страна восходящего солнца стала главной силой Восточной Азии. Мощный флот и дисциплинированная армия готовы к дальнейшему расширению влияния на Тихом океане.",
        "ЦИН" | "КИТ" | "CHI" => "Древняя империя под властью династии Цин ослаблена неравноправными договорами и внутренним брожением. Огромное население таит колоссальный потенциал, если удастся провести модернизацию раньше, чем вспыхнет революция.",
        "ИСП" | "SPA" => "После утраты заморских колоний королевство пытается восстановить внутреннюю стабильность и укрепить позиции в Марокко, сохраняя нейтралитет в европейских спорах.",
        "СЕР" | "SER" => "Небольшое, но закалённое королевство на Балканах, ставшее центром притяжения южных славян. При поддержке России Белград готовится к борьбе за освобождение Балкан и противостоянию Вене.",
        "БЛГ" | "BUL" => "Молодое царство с одной из самых боеспособных армий на Балканах. София стремится объединить болгарские земли и готова бросить вызов Османской империи.",
        "РУМ" | "ROM" => "Богатое нефтью Плоешти королевство на перекрёстке интересов Австро-Венгрии и России. Умелая дипломатия позволит расширить границы в нужный час.",
        "ГРЕ" | "GRE" => "Вдохновлённая «Великой идеей», Греция укрепляет армию и флот, рассчитывая вернуть исторические земли в Эгейском море и на Балканах.",
        "БРА" | "BRA" => "Крупнейшая республика Южной Америки с богатыми ресурсами и растущим флотом, претендующая на безусловное лидерство в регионе.",
        "АРГ" | "ARG" => "Процветающая житница Южной Америки с быстро растущей экономикой и сильным флотом, соперничающая с Бразилией и Чили.",
        "МЕК" | "MEX" => "Страна на пороге больших перемен: десятилетия правления Порфирио Диаса принесли железные дороги, но социальное напряжение грозит перерасти в революцию.",
        "ШВЕ" | "SWE" => "Северное королевство с развитой металлургией и строгим нейтралитетом. Железная руда делает Швецию важным игроком в европейской экономике.",
        "НИД" | "HOL" => "Небольшая европейская страна, владеющая богатейшей Ост-Индией. Нейтралитет и торговый флот — главная опора Амстердама.",
        "БЕЛ" | "BEL" => "Индустриальное сердце Западной Европы и владелец огромного Конго. Нейтралитет Бельгии гарантирован Британией, но география ставит её на пути великих армий.",
        "КУБ" | "CUB" => "Молодая республика на крупнейшем острове Карибского моря, богатая сахаром и табаком. Гавана опирается на торговый порт и стратегическое положение у проливов к Мексиканскому заливу.",
        "ГАИ" | "HAI" => "Первая независимая республика Латинской Америки на западе острова Эспаньола. Внутренняя нестабильность и внешние долги требуют осторожной дипломатии.",
        "ДОМ" | "DOM" => "Восточная часть Эспаньолы с плодородными долинами и портами Карибского моря. Укрепление власти в Санто-Доминго открывает путь к экономическому росту.",
        "ГВА" | "GUA" => "Самая населённая республика Центральной Америки с горными рубежами и выходом к двум океанам. Развитие железных дорог и экспорт кофе укрепляют позиции столицы.",
        "САЛ" | "SAL" => "Компактная, но густонаселённая кофейная республика на тихоокеанском берегу. Грамотная оборона и союз с соседями помогут отстоять независимость.",
        "ГОН" | "HON" => "Горная республика в сердце перешейка, где переплетаются интересы плантаторов и соседних держав. Удержание ключевых перевалов и портов — залог выживания.",
        "НИК" | "NIC" => "Просторная республика между двух озёр и океанов — давний соперник Панамы за право прокладки межокеанского канала.",
        "КОС" | "COS" => "Миролюбивая и относительно устойчивая республика перешейка с развитым экспортом кофе и бананов. Прибрежные горы служат естественной защитой.",
        "ПАН" | "PAN" => "Молодое государство, возникшее в 1903 году на стратегическом перешейке. Строительство межокеанского канала США привлекает торговлю всего мира.",
        "ИНД" => "Жемчужина Британской короны с колоссальным населением и растущей металлургией Бихара. Огромные ресурсы Индии питают промышленность и армии всей империи.",
        "КАН" => "Крупнейший самоуправляемый доминион Британии с богатейшими лесами, углём и сталью Онтарио. Трансконтинентальная железная дорога связала два океана.",
        "АВС" => "Молодой британский доминион, объединивший колонии Южного континента в 1901 году. Опора империи на Тихом океане с развитыми портами и рудниками.",
        "ЮАС" => "В 1910 году британские колонии и бывшие бурские республики объединяются в Союз под руководством Луиса Боты. Уголь и золото делают регион ключом к Южной Африке.",
        "НЗЛ" => "Верный британский доминион на краю мира с развитым сельским хозяйством, портами Окленда и Веллингтона и готовностью поддержать метрополию.",
        "ЕГИ" => "Формально османский хедиват, фактически управляемый британской администрацией. Контроль над Суэцким каналом превращает Египет в жизненную артерию империи.",
        "ФИН" => "Великое княжество в составе Российской империи с широкой автономией и развитой промышленностью Гельсингфорса, прикрывающее подступы к Санкт-Петербургу.",
        "БУХ" => "Древний эмират под русским протекторатом на перекрёстке караванных и железнодорожных путей Средней Азии, граничащий с Афганистаном.",
        "ХИВ" => "Пустынное ханство в низовьях Амударьи, сохранившее внутреннее самоуправление под протекторатом Российской империи.",
        "ИНК" => "Французская колониальная федерация в Юго-Восточной Азии, объединившая Вьетнам, Лаос и Камбоджу. Источник каучука, олова и колониальных стрелков.",
        "ОИД" => "Богатейшее заморское владение Нидерландов. Нефть Борнео и Суматры, а также каучук делают архипелаг главной целью тихоокеанских держав.",
        "КОР" => "Ослабленная империя под японским протекторатом с 1905 года. Токио готовит окончательное присоединение полуострова к владениям Японской империи.",
        "ФИЛ" => "Архипелаг под протекторатным управлением Островного правительства США с 1898 года. Стратегическая база Вашингтона в западной части Тихого океана.",
        "КОН" => "Огромная колония Бельгии в самом сердце Африки, богатая каучуком и рудами Катанги.",
        _ => {
            if cname.contains("империя") || cname.contains("Империя") {
                "Древняя держава вступает в 1910 год на перепутье эпох. Укрепляйте промышленность, армию и дипломатические связи, чтобы выстоять в грядущей мировой буре."
            } else if cname.contains("Королевство") || cname.contains("королевство") {
                "Региональное королевство на пороге перемен. Грамотное развитие фабрик, союзы с великими державами и своевременные манёвры позволят изменить ход истории."
            } else {
                "Независимое государство в неспокойном мире 1910 года. Развивайте экономику, формируйте дивизии и выбирайте верных союзников, чтобы проложить свой путь к величию."
            }
        }
    }
}

pub fn country_short_ru(tag: &str, cname: &str) -> String {
    match tag {
        "РУС" | "RUS" => "Россия",
        "ГЕР" | "GER" => "Германия",
        "АВВ" | "АВГ" | "AUH" => "Австро-Венгрия",
        "ФРА" | "FRA" => "Франция",
        "БРИ" | "ВБР" | "GBR" => "Великобритания",
        "ОСМ" | "OTT" => "Османская империя",
        "ИТА" | "ITA" => "Италия",
        "США" | "USA" => "США",
        "ЯПО" | "JAP" => "Япония",
        "ЦИН" | "КИТ" | "CHI" => "Китай",
        "ИСП" | "SPA" => "Испания",
        "ПОР" | "POR" => "Португалия",
        "СЕР" | "SER" => "Сербия",
        "ЧРН" | "MNT" => "Черногория",
        "БЛГ" | "BUL" => "Болгария",
        "РУМ" | "ROM" => "Румыния",
        "ГРЕ" | "GRE" => "Греция",
        "БРА" | "BRA" => "Бразилия",
        "АРГ" | "ARG" => "Аргентина",
        "МЕК" | "MEX" => "Мексика",
        "ШВЕ" | "SWE" => "Швеция",
        "НИД" | "HOL" => "Нидерланды",
        "БЕЛ" | "BEL" => "Бельгия",
        "КУБ" | "CUB" => "Куба",
        "ГАИ" | "HAI" => "Гаити",
        "ДОМ" | "DOM" => "Доминикана",
        "ГВА" | "GUA" => "Гватемала",
        "САЛ" | "SAL" => "Сальвадор",
        "ГОН" | "HON" => "Гондурас",
        "НИК" | "NIC" => "Никарагуа",
        "КОС" | "COS" => "Коста-Рика",
        "ПАН" | "PAN" => "Панама",
        "ИНД" => "Брит. Индия",
        "КАН" => "Канада",
        "АВС" => "Австралия",
        "ЮАС" => "ЮАС",
        "НЗЛ" => "Нов. Зеландия",
        "ЕГИ" => "Египет",
        "ФИН" => "Финляндия",
        "БУХ" => "Бухара",
        "ХИВ" => "Хива",
        "ИНК" => "Индокитай",
        "ОИД" => "Ост-Индия",
        "КОР" => "Корея",
        "ФИЛ" => "Филиппины",
        "КОН" => "Конго",
        _ => return cname.to_string(),
    }
    .to_string()
}

pub fn country_dat_ru(tag: &str, cname: &str) -> String {
    match tag {
        "РУС" | "RUS" => "России".to_string(),
        "ГЕР" | "GER" => "Германии".to_string(),
        "АВВ" | "АВГ" | "AUH" => "Австро-Венгрии".to_string(),
        "ФРА" | "FRA" => "Франции".to_string(),
        "БРИ" | "ВБР" | "GBR" => "Великобритании".to_string(),
        "ОСМ" | "OTT" => "Османской империи".to_string(),
        "ИТА" | "ITA" => "Италии".to_string(),
        "США" | "USA" => "США".to_string(),
        "ЯПО" | "JAP" => "Японии".to_string(),
        "ЦИН" | "КИТ" | "CHI" => "Китаю".to_string(),
        "ИСП" | "SPA" => "Испании".to_string(),
        "ПОР" | "POR" => "Португалии".to_string(),
        "СЕР" | "SER" => "Сербии".to_string(),
        "ЧРН" | "MNT" => "Черногории".to_string(),
        "БЛГ" | "BUL" => "Болгарии".to_string(),
        "РУМ" | "ROM" => "Румынии".to_string(),
        "ГРЕ" | "GRE" => "Греции".to_string(),
        "БРА" | "BRA" => "Бразилии".to_string(),
        "АРГ" | "ARG" => "Аргентине".to_string(),
        "МЕК" | "MEX" => "Мексике".to_string(),
        "ШВЕ" | "SWE" => "Швеции".to_string(),
        "НИД" | "HOL" => "Нидерландам".to_string(),
        "БЕЛ" | "BEL" => "Бельгии".to_string(),
        "КУБ" | "CUB" => "Кубе".to_string(),
        "ГАИ" | "HAI" => "Гаити".to_string(),
        "ДОМ" | "DOM" => "Доминиканской Республике".to_string(),
        "ГВА" | "GUA" => "Гватемале".to_string(),
        "САЛ" | "SAL" => "Сальвадору".to_string(),
        "ГОН" | "HON" => "Гондурасу".to_string(),
        "НИК" | "NIC" => "Никарагуа".to_string(),
        "КОС" | "COS" => "Коста-Рике".to_string(),
        "ПАН" | "PAN" => "Панаме".to_string(),
        "ИНД" => "Британской Индии".to_string(),
        "КАН" => "Канаде".to_string(),
        "АВС" => "Австралии".to_string(),
        "ЮАС" => "Южно-Африканскому Союзу".to_string(),
        "НЗЛ" => "Новой Зеландии".to_string(),
        "ЕГИ" => "Египту".to_string(),
        "ФИН" => "Финляндии".to_string(),
        "БУХ" => "Бухарскому эмирату".to_string(),
        "ХИВ" => "Хивинскому ханству".to_string(),
        "ИНК" => "Индокитаю".to_string(),
        "ОИД" => "Голландской Ост-Индии".to_string(),
        "КОР" => "Корее".to_string(),
        "ФИЛ" => "Филиппинам".to_string(),
        "КОН" => "Бельгийскому Конго".to_string(),
        _ => format!("державе {}", cname),
    }
}

pub fn country_ins_ru(tag: &str, cname: &str) -> String {
    match tag {
        "РУС" | "RUS" => "Россией".to_string(),
        "ГЕР" | "GER" => "Германией".to_string(),
        "АВВ" | "АВГ" | "AUH" => "Австро-Венгрией".to_string(),
        "ФРА" | "FRA" => "Францией".to_string(),
        "БРИ" | "ВБР" | "GBR" => "Великобританией".to_string(),
        "ОСМ" | "OTT" => "Османской империей".to_string(),
        "ИТА" | "ITA" => "Италией".to_string(),
        "США" | "USA" => "США".to_string(),
        "ЯПО" | "JAP" => "Японией".to_string(),
        "ЦИН" | "КИТ" | "CHI" => "Китаем".to_string(),
        "ИСП" | "SPA" => "Испанией".to_string(),
        "ПОР" | "POR" => "Португалией".to_string(),
        "СЕР" | "SER" => "Сербией".to_string(),
        "ЧРН" | "MNT" => "Черногорией".to_string(),
        "БЛГ" | "BUL" => "Болгарией".to_string(),
        "РУМ" | "ROM" => "Румынией".to_string(),
        "ГРЕ" | "GRE" => "Грецией".to_string(),
        "БРА" | "BRA" => "Бразилией".to_string(),
        "АРГ" | "ARG" => "Аргентиной".to_string(),
        "МЕК" | "MEX" => "Мексикой".to_string(),
        "ШВЕ" | "SWE" => "Швецией".to_string(),
        "НИД" | "HOL" => "Нидерландами".to_string(),
        "БЕЛ" | "BEL" => "Бельгией".to_string(),
        "КУБ" | "CUB" => "Кубой".to_string(),
        "ГАИ" | "HAI" => "Гаити".to_string(),
        "ДОМ" | "DOM" => "Доминиканской Республикой".to_string(),
        "ГВА" | "GUA" => "Гватемалой".to_string(),
        "САЛ" | "SAL" => "Сальвадором".to_string(),
        "ГОН" | "HON" => "Гондурасом".to_string(),
        "НИК" | "NIC" => "Никарагуа".to_string(),
        "КОС" | "COS" => "Коста-Рикой".to_string(),
        "ПАН" | "PAN" => "Панамой".to_string(),
        "ИНД" => "Британской Индией".to_string(),
        "КАН" => "Канадой".to_string(),
        "АВС" => "Австралией".to_string(),
        "ЮАС" => "Южно-Африканским Союзом".to_string(),
        "НЗЛ" => "Новой Зеландией".to_string(),
        "ЕГИ" => "Египтом".to_string(),
        "ФИН" => "Финляндией".to_string(),
        "БУХ" => "Бухарским эмиратом".to_string(),
        "ХИВ" => "Хивинским ханством".to_string(),
        "ИНК" => "Индокитаем".to_string(),
        "ОИД" => "Голландской Ост-Индией".to_string(),
        "КОР" => "Кореей".to_string(),
        "ФИЛ" => "Филиппинами".to_string(),
        "КОН" => "Бельгийским Конго".to_string(),
        _ => format!("державой {}", cname),
    }
}

pub fn country_gen_ru(tag: &str, cname: &str) -> String {
    match tag {
        "РУС" | "RUS" => "России".to_string(),
        "ГЕР" | "GER" => "Германии".to_string(),
        "АВВ" | "АВГ" | "AUH" => "Австро-Венгрии".to_string(),
        "ФРА" | "FRA" => "Франции".to_string(),
        "БРИ" | "ВБР" | "GBR" => "Великобритании".to_string(),
        "ОСМ" | "OTT" => "Османской империи".to_string(),
        "ИТА" | "ITA" => "Италии".to_string(),
        "США" | "USA" => "США".to_string(),
        "ЯПО" | "JAP" => "Японии".to_string(),
        "ЦИН" | "КИТ" | "CHI" => "Китая".to_string(),
        "ИСП" | "SPA" => "Испании".to_string(),
        "ПОР" | "POR" => "Португалии".to_string(),
        "СЕР" | "SER" => "Сербии".to_string(),
        "ЧРН" | "MNT" => "Черногории".to_string(),
        "БЛГ" | "BUL" => "Болгарии".to_string(),
        "РУМ" | "ROM" => "Румынии".to_string(),
        "ГРЕ" | "GRE" => "Греции".to_string(),
        "БРА" | "BRA" => "Бразилии".to_string(),
        "АРГ" | "ARG" => "Аргентины".to_string(),
        "МЕК" | "MEX" => "Мексики".to_string(),
        "ШВЕ" | "SWE" => "Швеции".to_string(),
        "НИД" | "HOL" => "Нидерландов".to_string(),
        "БЕЛ" | "BEL" => "Бельгии".to_string(),
        "КУБ" | "CUB" => "Кубы".to_string(),
        "ГАИ" | "HAI" => "Гаити".to_string(),
        "ДОМ" | "DOM" => "Доминиканской Республики".to_string(),
        "ГВА" | "GUA" => "Гватемалы".to_string(),
        "САЛ" | "SAL" => "Сальвадора".to_string(),
        "ГОН" | "HON" => "Гондураса".to_string(),
        "НИК" | "NIC" => "Никарагуа".to_string(),
        "КОС" | "COS" => "Коста-Рики".to_string(),
        "ПАН" | "PAN" => "Панамы".to_string(),
        "ИНД" => "Британской Индии".to_string(),
        "КАН" => "Канады".to_string(),
        "АВС" => "Австралии".to_string(),
        "ЮАС" => "Южно-Африканского Союза".to_string(),
        "НЗЛ" => "Новой Зеландии".to_string(),
        "ЕГИ" => "Египта".to_string(),
        "ФИН" => "Финляндии".to_string(),
        "БУХ" => "Бухарского эмирата".to_string(),
        "ХИВ" => "Хивинского ханства".to_string(),
        "ИНК" => "Индокитая".to_string(),
        "ОИД" => "Голландской Ост-Индии".to_string(),
        "КОР" => "Кореи".to_string(),
        "ФИЛ" => "Филиппин".to_string(),
        "КОН" => "Бельгийского Конго".to_string(),
        _ => format!("державы {}", cname),
    }
}

pub fn country_acc_ru(tag: &str, cname: &str) -> String {
    match tag {
        "РУС" | "RUS" => "Россию".to_string(),
        "ГЕР" | "GER" => "Германию".to_string(),
        "АВВ" | "АВГ" | "AUH" => "Австро-Венгрию".to_string(),
        "ФРА" | "FRA" => "Францию".to_string(),
        "БРИ" | "ВБР" | "GBR" => "Великобританию".to_string(),
        "ОСМ" | "OTT" => "Османскую империю".to_string(),
        "ИТА" | "ITA" => "Италию".to_string(),
        "США" | "USA" => "США".to_string(),
        "ЯПО" | "JAP" => "Японию".to_string(),
        "ЦИН" | "КИТ" | "CHI" => "Китай".to_string(),
        "ИСП" | "SPA" => "Испанию".to_string(),
        "ПОР" | "POR" => "Португалию".to_string(),
        "СЕР" | "SER" => "Сербию".to_string(),
        "ЧРН" | "MNT" => "Черногорию".to_string(),
        "БЛГ" | "BUL" => "Болгарию".to_string(),
        "РУМ" | "ROM" => "Румынию".to_string(),
        "ГРЕ" | "GRE" => "Грецию".to_string(),
        "БРА" | "BRA" => "Бразилию".to_string(),
        "АРГ" | "ARG" => "Аргентину".to_string(),
        "МЕК" | "MEX" => "Мексику".to_string(),
        "ШВЕ" | "SWE" => "Швецию".to_string(),
        "НИД" | "HOL" => "Нидерланды".to_string(),
        "БЕЛ" | "BEL" => "Бельгию".to_string(),
        "КУБ" | "CUB" => "Кубу".to_string(),
        "ГАИ" | "HAI" => "Гаити".to_string(),
        "ДОМ" | "DOM" => "Доминиканскую Республику".to_string(),
        "ГВА" | "GUA" => "Гватемалу".to_string(),
        "САЛ" | "SAL" => "Сальвадор".to_string(),
        "ГОН" | "HON" => "Гондурас".to_string(),
        "НИК" | "NIC" => "Никарагуа".to_string(),
        "КОС" | "COS" => "Коста-Рику".to_string(),
        "ПАН" | "PAN" => "Панаму".to_string(),
        "ИНД" => "Британскую Индию".to_string(),
        "КАН" => "Канаду".to_string(),
        "АВС" => "Австралию".to_string(),
        "ЮАС" => "Южно-Африканский Союз".to_string(),
        "НЗЛ" => "Новую Зеландию".to_string(),
        "ЕГИ" => "Египет".to_string(),
        "ФИН" => "Финляндию".to_string(),
        "БУХ" => "Бухарский эмират".to_string(),
        "ХИВ" => "Хивинское ханство".to_string(),
        "ИНК" => "Индокитай".to_string(),
        "ОИД" => "Голландскую Ост-Индию".to_string(),
        "КОР" => "Корею".to_string(),
        "ФИЛ" => "Филиппины".to_string(),
        "КОН" => "Бельгийское Конго".to_string(),
        _ => format!("державу {}", cname),
    }
}

pub fn country_verb_suffix(tag: &str) -> &'static str {
    match tag {
        "ЦИН" | "КИТ" | "CHI" | "АФГ" | "САЛ" | "ГОН" | "ГАИ" | "ЮАС" | "ЕГИ" | "ИНК" | "БУХ" | "ХИВ" => "",
        "КОН" => "о",
        "США" | "USA" | "НИД" | "HOL" | "ФИЛ" => "и",
        _ => "а",
    }
}

pub fn country_past_verb(
    tag: &str,
    masc: &'static str,
    fem: &'static str,
    plur: &'static str,
) -> &'static str {
    match tag {
        "ЦИН" | "КИТ" | "CHI" | "АФГ" | "САЛ" | "ГОН" | "ГАИ" | "ЮАС" | "ЕГИ" | "ИНК" | "БУХ" | "ХИВ" | "КОН" => masc,
        "США" | "USA" | "НИД" | "HOL" | "ФИЛ" => plur,
        _ => fem,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Ideology {
    Monarchist = 0,
    Democratic = 1,
    Communist = 2,
    Nationalist = 3,
}

impl Ideology {
    pub fn label(self) -> &'static str {
        match self {
            Ideology::Monarchist => "Монархизм",
            Ideology::Democratic => "Демократия",
            Ideology::Communist => "Коммунизм",
            Ideology::Nationalist => "Национализм",
        }
    }
    pub fn color_rgb(self) -> [u8; 3] {
        match self {
            Ideology::Monarchist => [196, 174, 118],
            Ideology::Democratic => [76, 152, 228],
            Ideology::Communist => [212, 72, 68],
            Ideology::Nationalist => [218, 132, 54],
        }
    }
    pub fn idx(self) -> usize {
        self as usize
    }
}

/// Исторический политический строй, правящая идеология, популярность и 4 партии на 1910 год.
pub fn country_politics_1910(cid: usize) -> (Ideology, &'static str, [f32; 4], [&'static str; 4]) {
    match cid {
        0 => (Ideology::Monarchist, "Самодержавие", [54.0, 18.0, 16.0, 12.0], ["Дом Романовых", "Кадеты", "РСДРП", "Союз рус. народа"]), // РУС
        1 => (Ideology::Monarchist, "Конст. монархия", [46.0, 20.0, 22.0, 12.0], ["Консерваторы", "Прогрессисты", "СДПГ", "Пангерманцы"]), // ГЕР
        2 => (Ideology::Monarchist, "Дуалист. монархия", [52.0, 18.0, 16.0, 14.0], ["Габсбурги", "Либералы", "СДП", "Христиан.-соц."]), // АВВ
        3 => (Ideology::Democratic, "Парл. республика", [14.0, 52.0, 22.0, 12.0], ["Аксьон Франсез", "Радикалы", "СФИО", "Лига патриотов"]), // ФРА
        4 => (Ideology::Monarchist, "Конст. монархия", [44.0, 38.0, 12.0, 6.0], ["Консерваторы", "Либералы", "Лейбористы", "Оранж. лига"]), // БРИ
        5 => (Ideology::Nationalist, "Младотурки", [28.0, 16.0, 10.0, 46.0], ["Абдулхамидисты", "Свобода и соглас.", "Социалисты", "Иттихад"]), // ОСМ
        6 => (Ideology::Monarchist, "Конст. монархия", [42.0, 28.0, 18.0, 12.0], ["Савойский дом", "Либералы", "ИСП", "Националисты"]), // ИТА
        7 => (Ideology::Democratic, "Презид. республика", [6.0, 68.0, 14.0, 12.0], ["Аристократы", "Республиканцы", "Соц. партия", "Популисты"]), // США
        8 => (Ideology::Monarchist, "Империя Мэйдзи", [48.0, 22.0, 6.0, 24.0], ["Гэнро", "Кэнсэйкай", "Сякай-то", "Чёрный дракон"]), // ЯПО
        9 => (Ideology::Monarchist, "Абс. монархия", [50.0, 22.0, 10.0, 18.0], ["Династия Цин", "Тунмэнхой", "Соц. лига", "Реваншисты"]), // ЦИН
        10 => (Ideology::Monarchist, "Конст. монархия", [48.0, 26.0, 14.0, 12.0], ["Консерваторы", "Либералы", "ИСРП", "Нац. фронт"]), // ИСП
        11 => (Ideology::Monarchist, "Конст. монархия", [44.0, 32.0, 14.0, 10.0], ["Мигелисты", "Республиканцы", "ПСП", "Интегралисты"]), // ПОР
        12 => (Ideology::Monarchist, "Конст. монархия", [48.0, 26.0, 16.0, 10.0], ["Католич. партия", "Либералы", "БРП", "Рексисты"]), // БЕЛ
        13 => (Ideology::Monarchist, "Конст. монархия", [46.0, 28.0, 16.0, 10.0], ["Антиревол.", "Либералы", "СДРП", "Нац. блок"]), // НИД
        14 => (Ideology::Monarchist, "Конст. монархия", [44.0, 28.0, 20.0, 8.0], ["Консерваторы", "Либералы", "СДРПШ", "Активисты"]), // ШВЕ
        15 => (Ideology::Monarchist, "Конст. монархия", [46.0, 28.0, 10.0, 16.0], ["Радикалы", "Прогрессисты", "ССДП", "Чёрная рука"]), // СЕР
        16 => (Ideology::Monarchist, "Конст. монархия", [52.0, 24.0, 8.0, 16.0], ["Каджары", "Конституционал.", "Эдтемаийун", "Ревнители"]), // ПЕР
        17 => (Ideology::Monarchist, "Совет расов", [58.0, 16.0, 8.0, 18.0], ["Двор Соломонидов", "Младоэфиопы", "Общины габбаров", "Стражи Адуа"]), // ЭФИ
        18 => (Ideology::Democratic, "Дикт. / республика", [18.0, 44.0, 18.0, 20.0], ["Порфиристы", "Мадеристы", "Анархо-синдик.", "Националисты"]), // МЕК
        19 => (Ideology::Democratic, "Олигарх. республ.", [14.0, 52.0, 16.0, 18.0], ["Патриановы", "Респ. партия", "Рабочая конфед.", "Тенентисты"]), // БРА
        20 => (Ideology::Democratic, "Презид. республ.", [16.0, 52.0, 18.0, 14.0], ["Автономисты PAN", "Радик. союз ГРС", "Соц. партия", "Патриот. лига"]), // АРГ
        22 => (Ideology::Monarchist, "Абс. монархия", [60.0, 16.0, 6.0, 18.0], ["Династия Чакри", "Кхана Ратсадон", "Цеховое братство", "Дикий тигр"]), // СИА
        23 => (Ideology::Monarchist, "Конст. монархия", [44.0, 34.0, 14.0, 8.0], ["Хёйре", "Венстре", "Рабочая партия", "Федералисты"]), // НОР
        26 => (Ideology::Democratic, "Парл. республика", [18.0, 48.0, 20.0, 14.0], ["Консерваторы", "Либерал. альянс", "Рабочая п. (ПОС)", "Нац. лига"]), // ЧИЛ
        30 => (Ideology::Democratic, "Респ. батльизма", [14.0, 58.0, 16.0, 12.0], ["Бланко (традиц.)", "Колорадо (Батлье)", "Соц. партия", "Восточн. патриоты"]), // УРУ
        31 => (Ideology::Democratic, "Республика", [12.0, 54.0, 16.0, 18.0], ["Консерваторы", "Либералы (Гомес)", "Табачн. синдикат", "Ветераны Мамби"]), // КУБ
        32 => (Ideology::Monarchist, "Эмират", [60.0, 14.0, 6.0, 20.0], ["Дом Баракзаев", "Машрутахохан", "Народная шура", "Совет гази"]), // АФГ
        35 => (Ideology::Monarchist, "Конст. монархия", [36.0, 38.0, 18.0, 8.0], ["Хёйре", "Радикал. Венстре", "Социал-демокр.", "Ютландск. союз"]), // ДАН
        37 => (Ideology::Monarchist, "Режим Рана", [64.0, 16.0, 6.0, 14.0], ["Династия Рана", "Реформат. Шах", "Дем. кружок", "Клан гуркхов"]), // НЕП (ист. 1910: Чандра Шамшер)
        38 => (Ideology::Monarchist, "Королевство", [58.0, 22.0, 8.0, 12.0], ["Негоши", "Народная п.", "Социалисты", "Пансербы"]), // ЧРН
        39 => (Ideology::Monarchist, "Конст. монархия", [40.0, 36.0, 8.0, 16.0], ["Королев. двор", "Либералы (Вениз.)", "СРК", "Мегали-идея"]), // ГРЕ
        40 => (Ideology::Monarchist, "Конст. монархия", [46.0, 26.0, 14.0, 14.0], ["Консерваторы", "Либералы", "БРСДП", "Рев. нац."]), // БОЛ
        41 => (Ideology::Monarchist, "Конст. монархия", [48.0, 28.0, 10.0, 14.0], ["Консерваторы", "Нац.-либералы", "Социалисты", "Желез. кружки"]), // РУМ
        49 => (Ideology::Monarchist, "Вице-королевство", [48.0, 26.0, 8.0, 18.0], ["Корона и князья", "Нац. конгресс", "Движение Гхадар", "Свадеши (Тилак)"]), // ИНД
        50 => (Ideology::Democratic, "Доминион", [34.0, 46.0, 10.0, 10.0], ["Тори (Борден)", "Либералы (Лорье)", "Соц. п. Канады", "Национал. лига"]), // КАН
        51 => (Ideology::Democratic, "Доминион", [24.0, 36.0, 32.0, 8.0], ["Импер. лоялисты", "Либералы (Дикин)", "Лейбористы", "Австрал. ассоц."]), // АВС
        52 => (Ideology::Democratic, "Доминион", [26.0, 42.0, 10.0, 22.0], ["Юнионисты", "Южноафр. п. Боты", "Лейбористы Ранда", "Бурские нац."]), // ЮАС
        53 => (Ideology::Democratic, "Доминион", [28.0, 46.0, 18.0, 8.0], ["Партия реформ", "Либералы (Уорд)", "Красные феды", "Имперская лига"]), // НЗЛ
        54 => (Ideology::Monarchist, "Хедиват", [44.0, 22.0, 8.0, 26.0], ["Двор хедива", "Партия Умма", "Профсоюзы Суэца", "Партия Ватан"]), // ЕГИ
        55 => (Ideology::Monarchist, "Вел. княжество", [30.0, 32.0, 26.0, 12.0], ["Старофинны", "Младофинны", "СДП Финляндии", "Активисты-егеря"]), // ФИН
        56 => (Ideology::Monarchist, "Эмират", [62.0, 16.0, 6.0, 16.0], ["Династия Мангыт", "Младобухарцы", "Союз дехкан", "Совет улемов"]), // БУХ
        57 => (Ideology::Monarchist, "Ханство", [64.0, 14.0, 6.0, 16.0], ["Династия Кунграт", "Младохивинцы", "Народн. кружок", "Ясаулы и беки"]), // ХИВ
        58 => (Ideology::Monarchist, "Колон. союз", [48.0, 20.0, 10.0, 22.0], ["Двор Хюэ и ген.", "Донгкинь нгиатхук", "Рабочие Сайгона", "Зуйтанхой (Бой Чау)"]), // ИНК
        59 => (Ideology::Monarchist, "Колон. админ.", [50.0, 22.0, 10.0, 18.0], ["Генерал-губерн.", "Буди Утомо", "ИСДВ (социал.)", "Сарекат Ислам"]), // ОИД
        60 => (Ideology::Monarchist, "Империя Тэхан", [46.0, 22.0, 10.0, 22.0], ["Двор династии Ли", "Синминхве", "Общины Тонхак", "Армия Ыйбён"]), // КОР
        61 => (Ideology::Democratic, "Остр. админ.", [24.0, 44.0, 10.0, 22.0], ["Прогрессисты", "Насионалистас", "Рабочий конгресс", "Ветераны Катипунан"]), // ФИЛ
        63 => (Ideology::Monarchist, "Насл. монархия", [72.0, 10.0, 4.0, 14.0], ["Династия Вангчук", "Реформаторы", "Нар. кружок", "Совет пенлопов"]), // БУТ (ист. 1910: Угьен Вангчук)
        21 | 24 | 25 | 27 | 28 | 29 | 34 | 42 | 43 | 44 | 45 | 46 | 47 | 48 => {
            (Ideology::Democratic, "Республика", [18.0, 54.0, 14.0, 14.0], ["Консерваторы", "Либералы", "Социалисты", "Каудильо"])
        }
        _ => (Ideology::Monarchist, "Протекторат / монарх.", [52.0, 24.0, 12.0, 12.0], ["Монархисты", "Либералы", "Социалисты", "Националисты"]),
    }
}

pub struct Country {
    pub tag: &'static str,
    pub name: &'static str,
    pub color: [u8; 3],
    pub manpower: f32,
    pub pp: f32,
    pub stability: f32,
    pub war_support: f32,
    pub army_xp: f32,

    pub rifles: f32,
    pub artillery: f32,
    pub support: f32,
    pub planes: f32,

    pub line_rifles: u32,
    pub line_artillery: u32,
    pub line_support: u32,
    pub line_planes: u32,
    pub eff_rifles: f32,
    pub eff_artillery: f32,
    pub eff_support: f32,
    pub eff_planes: f32,

    pub build_queue: Vec<BuildOrder>,
    pub templates: Vec<DivisionTemplate>,
    pub ship_templates: Vec<ShipTemplate>,
    pub air_templates: Vec<AirTemplate>,
    pub train_queue: Vec<TrainingOrder>,
    pub naval_queue: Vec<NavalOrder>,
    pub occupation_law: OccupationLaw,
    pub conscription_law: ConscriptionLaw,
    pub economy_law: EconomyLaw,
    pub trade_law: TradeLaw,
    pub overlord: Option<usize>,
    pub autonomy: AutonomyLevel,
    pub autonomy_pts: f32,
    pub ideology: Ideology,
    pub gov_type: &'static str,
    pub party_pop: [f32; 4],
    pub party_names: [&'static str; 4],
    pub decision_cd: [u16; DECISION_COUNT],
    pub active_focus: Option<u8>,
    pub focus_progress: f32,
    pub focus_done: u128,
    pub convoys: u32,
    pub convoy_prod_on: bool,
    pub convoy_progress: f32,
    pub econ_spirit_lvl: i8, // -1=нач. индустр. (-20%), 0=нейтр., +1=модерн. (+10%), +2=лидер (+20%)
    pub army_spirit_lvl: i8, // -1=децентрал. армия, 0=нейтр., +1=реформ., +2=элитная армия
    pub advisors_mask: u8,   // битовая маска 6 советников/офицеров (0..2 полит., 3..5 офицеры)
    pub research: ResearchState,
}

pub const ADVISOR_COUNT: usize = 6;

pub struct AdvisorDef {
    pub role: &'static str,
    pub name: &'static str,
    pub cost_pp: f32,
    pub is_officer: bool,
    pub pp_day: f32,
    pub prod_mult: f32,
    pub xp_day: f32,
    pub stab_day: f32,
    pub ws_day: f32,
    pub buff_txt: &'static str,
    pub debuff_txt: &'static str,
}

pub const ADVISORS: [AdvisorDef; ADVISOR_COUNT] = [
    AdvisorDef {
        role: "Полит. советник",
        name: "Капитан промышл.",
        cost_pp: 100.0,
        is_officer: false,
        pp_day: 0.0,
        prod_mult: 0.10,
        xp_day: 0.0,
        stab_day: -0.02,
        ws_day: 0.0,
        buff_txt: "+10% выпуск заводов",
        debuff_txt: "-0.02% стаб./д",
    },
    AdvisorDef {
        role: "Полит. советник",
        name: "Министр агитации",
        cost_pp: 90.0,
        is_officer: false,
        pp_day: 0.22,
        prod_mult: -0.04,
        xp_day: 0.0,
        stab_day: 0.0,
        ws_day: 0.04,
        buff_txt: "+0.22 ПВ/д  +0.04% ВП/д",
        debuff_txt: "-4% выпуск заводов",
    },
    AdvisorDef {
        role: "Полит. советник",
        name: "Финансист кабинета",
        cost_pp: 90.0,
        is_officer: false,
        pp_day: 0.12,
        prod_mult: 0.0,
        xp_day: 0.0,
        stab_day: 0.04,
        ws_day: -0.03,
        buff_txt: "+0.04% стаб./д  +0.12 ПВ/д",
        debuff_txt: "-0.03% ВП/д",
    },
    AdvisorDef {
        role: "Офицер штаба",
        name: "Нач. Генштаба",
        cost_pp: 110.0,
        is_officer: true,
        pp_day: -0.08,
        prod_mult: 0.0,
        xp_day: 0.14,
        stab_day: 0.0,
        ws_day: 0.02,
        buff_txt: "+0.14 опыт/д  +0.02% ВП/д",
        debuff_txt: "-0.08 ПВ/д",
    },
    AdvisorDef {
        role: "Офицер штаба",
        name: "Комиссар снабж.",
        cost_pp: 100.0,
        is_officer: true,
        pp_day: 0.0,
        prod_mult: 0.07,
        xp_day: 0.09,
        stab_day: -0.015,
        ws_day: 0.0,
        buff_txt: "+0.09 опыт/д  +7% пр-во",
        debuff_txt: "-0.015% стаб./д",
    },
    AdvisorDef {
        role: "Офицер штаба",
        name: "Реформатор армии",
        cost_pp: 120.0,
        is_officer: true,
        pp_day: -0.05,
        prod_mult: -0.05,
        xp_day: 0.20,
        stab_day: 0.0,
        ws_day: 0.0,
        buff_txt: "+0.20 опыт армии/д",
        debuff_txt: "-5% пр-во  -0.05 ПВ/д",
    },
];

impl Country {
    pub fn econ_spirit_label(&self) -> (&'static str, &'static str) {
        match self.econ_spirit_lvl {
            i if i < 0 => ("Нач. индустриализация", "-20% пр-во"),
            0 => ("Переходн. экономика", "0% бонус"),
            1 => ("Развитая индустрия", "+10% пр-во"),
            _ => ("Промышл. сверхдержава", "+20% пр-во"),
        }
    }

    pub fn econ_prod_mult(&self) -> f32 {
        match self.econ_spirit_lvl {
            i if i < 0 => 0.80,
            0 => 1.00,
            1 => 1.10,
            _ => 1.20,
        }
    }

    pub fn army_spirit_label(&self) -> (&'static str, &'static str) {
        match self.army_spirit_lvl {
            i if i < 0 => ("Децентрализ. армия", "нужна реформа"),
            0 => ("Регулярная армия", "0% бонус"),
            1 => ("Реформиров. штаб", "+10% орг."),
            _ => ("Военная машина", "+20% орг."),
        }
    }

    pub fn advisor_active(&self, idx: usize) -> bool {
        idx < ADVISOR_COUNT && (self.advisors_mask & (1u8 << idx)) != 0
    }

    pub fn advisor_count(&self) -> usize {
        self.advisors_mask.count_ones() as usize
    }

    /// Возвращает суммарные модификаторы советников/офицеров: (pp_day, prod_mult, xp_day, stab_day, ws_day).
    pub fn advisor_totals(&self) -> (f32, f32, f32, f32, f32) {
        let mut pp = 0.0;
        let mut prod = 0.0;
        let mut xp = 0.0;
        let mut stab = 0.0;
        let mut ws = 0.0;
        for (i, a) in ADVISORS.iter().enumerate() {
            if self.advisor_active(i) {
                pp += a.pp_day;
                prod += a.prod_mult;
                xp += a.xp_day;
                stab += a.stab_day;
                ws += a.ws_day;
            }
        }
        (pp, prod, xp, stab, ws)
    }

    /// Плавно меняет популярность указанной идеологии, сохраняя сумму 100%.
    #[allow(dead_code)]
    pub fn shift_party_pop(&mut self, target: Ideology, delta: f32) {
        let ti = target.idx();
        let before = self.party_pop[ti];
        let after = (before + delta).clamp(0.0, 100.0);
        let diff = after - before;
        if diff.abs() < 0.01 {
            return;
        }
        self.party_pop[ti] = after;
        let other_sum: f32 = (0..4).filter(|&i| i != ti).map(|i| self.party_pop[i]).sum();
        if other_sum > 0.01 {
            let scale = ((100.0 - after) / other_sum).max(0.0);
            for i in 0..4 {
                if i != ti {
                    self.party_pop[i] *= scale;
                }
            }
        }
        // Выравниваем сумму ровно в 100
        let tot: f32 = self.party_pop.iter().sum();
        if (tot - 100.0).abs() > 0.01 {
            self.party_pop[ti] = (self.party_pop[ti] + (100.0 - tot)).clamp(0.0, 100.0);
        }
    }
}

pub struct Province {
    pub name: &'static str,
    pub owner: usize,
    pub lon: f32,
    pub lat: f32,
    pub region: u8,
    pub civ_factories: u32,
    pub mil_factories: u32,
    pub dockyards: u32,
    pub airbase: u8,
    pub max_slots: u32,
    pub bonus_slots: u32,
    pub infrastructure: u8,
    pub forts: u8,
    pub coastal: bool,
    pub supplied: bool,
    pub terrain: u8,
    pub neighbors: Vec<usize>,
    pub cores: Vec<usize>,
    pub resistance: f32,
    pub compliance: f32,
    pub garrison_fill: f32,
    // Исторические ресурсы (1910): (уголь, нефть, железо, каучук, вольфрам, алюминий)
    pub coal: u16,
    pub oil: u16,
    pub iron: u16,
    pub rubber: u16,
    pub tungsten: u16,
    pub aluminum: u16,
}

impl Province {
    pub fn total_slots(&self) -> u32 {
        self.max_slots + self.bonus_slots
    }

    pub fn used_slots(&self) -> u32 {
        self.civ_factories + self.mil_factories + self.dockyards
    }

    pub fn is_core(&self, cid: usize) -> bool {
        self.cores.contains(&cid)
    }

    pub fn effective_factory_mult(&self) -> f32 {
        if self.is_core(self.owner) {
            1.0
        } else {
            (0.25 + 0.65 * (self.compliance / 100.0)).clamp(0.25, 0.90)
        }
    }

    pub fn effective_manpower_mult(&self) -> f32 {
        if self.is_core(self.owner) {
            1.0
        } else {
            (0.05 + 0.25 * (self.compliance / 100.0)).clamp(0.05, 0.30)
        }
    }
}

pub const MAX_ARMY_DIVISIONS: usize = 24;
pub const MAX_MARSHAL_ARMIES: usize = 5;

#[derive(Clone)]
pub struct FieldMarshal {
    pub id: u32,
    pub owner: usize,
    pub name: String,
    pub color: [u8; 3],
    pub skill: u8,
    pub attack_bonus: f32,
    pub defense_bonus: f32,
    pub frontline_enemy: Option<usize>,
    pub frontline_provinces: Vec<usize>,
    pub frontline_anchor: Option<(f32, f32)>,
    pub execute_plan: bool,
    pub collapsed: bool,
}

#[derive(Clone)]
pub struct Army {
    pub id: u32,
    pub owner: usize,
    pub general_name: String,
    pub color: [u8; 3],
    pub skill: u8,
    pub attack_bonus: f32,
    pub defense_bonus: f32,
    pub marshal_id: Option<u32>,
    pub frontline_enemy: Option<usize>,
    pub frontline_provinces: Vec<usize>,
    pub frontline_anchor: Option<(f32, f32)>,
    pub execute_plan: bool,
}

pub fn army_palette_color(idx: usize) -> [u8; 3] {
    const PALETTE: [[u8; 3]; 8] = [
        [235, 185, 52],  // Золото
        [68, 206, 232],  // Бирюза
        [108, 224, 102], // Лайм
        [242, 112, 86],  // Коралл
        [188, 134, 246], // Сирень
        [246, 152, 64],  // Янтарь
        [96, 168, 248],  // Небо
        [236, 118, 178], // Малина
    ];
    PALETTE[idx % PALETTE.len()]
}

fn historical_general_name(tag: &str, idx: usize) -> String {
    let pool: &[&str] = match tag {
        "РУС" | "RUS" => &[
            "А. А. Брусилов",
            "А. В. Самсонов",
            "Н. Н. Юденич",
            "П. К. Ренненкампф",
            "А. М. Каледин",
            "Л. Г. Корнилов",
        ],
        "ГЕР" | "GER" => &[
            "Э. Людендорф",
            "А. фон Макензен",
            "А. фон Клюк",
            "К. фон Бюлов",
            "О. фон Белов",
            "Ф. фон Сикст",
        ],
        "ФРА" | "FRA" => &[
            "Ф. Петен",
            "Ш. Ланрезак",
            "Л. Франше д'Эспере",
            "Р. Нивель",
            "Э. де Кастельно",
            "М. Монури",
        ],
        "БРИ" | "ВБР" | "GBR" => &[
            "Д. Хейг",
            "Г. Плюмер",
            "Э. Алленби",
            "Г. Роулинсон",
            "Дж. Френч",
            "Я. Гамильтон",
        ],
        "АВВ" | "АВГ" | "AUH" => &[
            "С. Бороевич",
            "В. Данкль",
            "Э. фон Бём-Эрмоли",
            "М. Ауффенберг",
            "Г. Кёвесс",
            "А. Арц",
        ],
        "ИТА" | "ITA" => &[
            "А. Диас",
            "Л. Капелло",
            "П. Бадольо",
            "Э. Кавилья",
            "Г. Пекори-Джиральди",
        ],
        "ОСМ" | "OTT" => &[
            "Мустафа Кемаль",
            "Джемаль-паша",
            "Ахмед Иззет-паша",
            "Халиль-паша",
            "Февзи-паша",
        ],
        "ЯПО" | "JAP" => &[
            "Ноги Марэсукэ",
            "Куроки Тамэмото",
            "Оку Ясуката",
            "Камио Мицуоми",
            "Тэраути Масатакэ",
        ],
        "США" | "USA" => &[
            "Дж. Першинг",
            "Х. Лиггетт",
            "Р. Буллард",
            "Дж. Харборд",
            "У. Митчелл",
        ],
        _ => &[
            "Ген. А. фон Штаб",
            "Ген. К. Морозов",
            "Ген. М. Дюбуа",
            "Ген. В. Орлов",
            "Ген. Л. Варгас",
            "Ген. Р. Кларк",
        ],
    };
    if idx < pool.len() {
        pool[idx].to_string()
    } else {
        format!("Генерал #{}-й армии", idx + 1)
    }
}

fn historical_marshal_name(tag: &str, idx: usize) -> String {
    let pool: &[&str] = match tag {
        "РУС" | "RUS" => &[
            "Вел. кн. Николай Николаевич",
            "М. В. Алексеев",
            "Н. И. Иванов",
        ],
        "ГЕР" | "GER" => &[
            "П. фон Гинденбург",
            "Х. фон Мольтке",
            "Э. фон Фалькенхайн",
        ],
        "ФРА" | "FRA" => &["Ж. Жоффр", "Ф. Фош", "Ж. Галлиени"],
        "БРИ" | "ВБР" | "GBR" => &["Г. Китченер", "У. Робертсон", "Дж. Френч"],
        "АВВ" | "АВГ" | "AUH" => &["Ф. Конрад фон Гётцендорф", "Эрцг. Фридрих"],
        "ИТА" | "ITA" => &["Л. Кадорна", "А. Диас"],
        "ОСМ" | "OTT" => &["Энвер-паша", "Лиман фон Сандерс"],
        "ЯПО" | "JAP" => &["Ямагата Аритомо", "Ояма Ивао"],
        "США" | "USA" => &["Дж. Першинг", "П. Марч"],
        _ => &["Фельдмаршал Штаба", "Главком Фронта"],
    };
    if idx < pool.len() {
        pool[idx].to_string()
    } else {
        format!("Фельдмаршал #{}", idx + 1)
    }
}

pub struct Division {
    pub owner: usize,
    pub template_idx: usize,
    pub province: usize,
    pub hp: f32,
    pub org: f32,
    pub entrench: f32,
    pub supplied: bool,
    pub moving_to: Option<usize>,
    pub move_path: Vec<usize>,
    pub move_progress: f32,
    pub army_id: Option<u32>,
}

#[derive(Clone)]
pub struct Alliance {
    pub name: String,
    pub leader: usize,
    pub color: [u8; 3],
    pub members: Vec<usize>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DiploNoticeKind {
    War,
    WarGoal,
    WhitePeace,
    PeaceConference,
    Nap,
    NapBroken,
    Alliance,
    AllianceLeave,
    Guarantee,
    GuaranteeRevoked,
    CallToWar,
}

#[derive(Clone)]
pub struct WarGoalJustification {
    pub actor: usize,
    pub target: usize,
    pub days_done: u32,
    pub days_total: u32,
}

#[derive(Clone)]
pub struct DiploNotice {
    pub id: u32,
    pub kind: DiploNoticeKind,
    pub actor: usize,
    pub target: Option<usize>,
    pub title: &'static str,
    pub body: String,
    pub time_left: f32,
    pub max_time: f32,
    pub date_str: String,
}

#[derive(Clone)]
pub struct PeaceConference {
    pub winner: usize,
    pub loser: usize,
    pub points_total: f32,
    pub claims: Vec<(usize, usize)>, // (province_id, recipient_cid)
    pub recipient: usize,
    pub allies: Vec<usize>,
    pub auto_capitulated: bool,
    pub scroll: usize,
}

#[derive(Clone, Copy, Default)]
struct CountryEconCache {
    raw_civ: u32,
    raw_mil: u32,
    eff_civ: u32,
    eff_mil: u32,
    trib_paid_c: u32,
    trib_paid_m: u32,
    trib_rec_c: u32,
    trib_rec_m: u32,
    docks: u32,
    prov_count: u32,
    mp_base: f32,
    raw_res: [u32; 6],
    occ_cnt: usize,
    occ_res_avg: f32,
    occ_comp_avg: f32,
    occ_gar_avg: f32,
}

#[derive(Default)]
struct SimScratch {
    divs_by_prov: Vec<Vec<usize>>,
    attackers_by_target: Vec<Vec<usize>>,
    org_dmg: Vec<f32>,
    hp_dmg: Vec<f32>,
    xp_gain: Vec<f32>,
    ws_gain: Vec<(usize, usize, f32)>,
    defenders: Vec<usize>,
    from_provs: Vec<usize>,
    active_att: Vec<usize>,
    active_def: Vec<usize>,
    captured: Vec<(usize, usize)>,
    touched_losers: Vec<(usize, usize)>,
    capitals: Vec<Option<(usize, u32)>>,
    bfs_q: Vec<usize>,
    sea_q: Vec<usize>,
    has_sea_supply: Vec<bool>,
    bfs_target: Vec<bool>,
    bfs_first_step: Vec<Option<usize>>,
    bfs_visited: Vec<bool>,
    bfs_deque: std::collections::VecDeque<usize>,
    fl_is_border: Vec<bool>,
    fl_border_load: Vec<u32>,
    fl_enemy_divs: Vec<usize>,
    ai_div_counts: Vec<usize>,
    ai_first_prov: Vec<Option<usize>>,
}

pub struct Sim {
    pub countries: Vec<Country>,
    pub provinces: Vec<Province>,
    pub divisions: Vec<Division>,
    pub armies: Vec<Army>,
    pub marshals: Vec<FieldMarshal>,
    pub next_cmd_id: u32,
    pub fleets: Vec<Fleet>,
    pub last_naval_battle: Option<NavalBattleReport>,
    pub air_wings: Vec<AirWing>,
    pub wars: Vec<(usize, usize)>,
    pub alliances: Vec<Alliance>,
    pub non_aggression: Vec<(usize, usize)>,
    pub guarantees: Vec<(usize, usize)>,
    pub relations: Vec<(usize, usize, i32)>,
    pub improving_relations: Vec<(usize, usize)>,
    pub justifications: Vec<WarGoalJustification>,
    pub war_goals: Vec<(usize, usize, u32)>, // (actor, target, days_left)
    pub war_scores: Vec<(usize, usize, f32)>,
    pub war_occupations: Vec<(usize, usize, usize)>, // (pid, prewar_owner, occupier)
    pub peace_conf: Option<PeaceConference>,
    pub diplo_notices: Vec<DiploNotice>,
    pub next_notice_id: u32,
    pub player_id: usize,
    pub events: Vec<(HistEventDef, bool)>,
    pub logs: Vec<String>,
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub world_tension: f32,
    pub tech_alert_count: u32,
    pub tech_alert_title: String,
    pub map_dirty: bool,
    pub supply_dirty: bool,
    war_masks: Vec<u128>,
    econ_cache: Vec<CountryEconCache>,
    scratch: SimScratch,
}

pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 {
                29
            } else {
                28
            }
        }
        _ => 30,
    }
}

pub fn terrain_name(t: u8) -> &'static str {
    match t {
        0 => "Равнины",
        1 => "Леса",
        2 => "Горы",
        3 => "Пустыня",
        4 => "Джунгли",
        _ => "Равнины",
    }
}

pub fn terrain_defense_bonus(t: u8) -> f32 {
    match t {
        2 => 1.45,
        4 => 1.30,
        1 => 1.15,
        3 => 1.10,
        _ => 1.0,
    }
}

pub fn slot_category(slots: u32) -> &'static str {
    match slots {
        12.. => "Мегаполис",
        9..=11 => "Метрополия",
        7..=8 => "Крупный город",
        5..=6 => "Развитый регион",
        3..=4 => "Сельский регион",
        2 => "Окраина / Колония",
        _ => "Пустошь / Колония",
    }
}

fn default_templates() -> Vec<DivisionTemplate> {
    // 1. Пехотная дивизия (6 касок + 1 арт = шир. 15)
    let mut g_inf = [None; 16];
    for idx in [0, 1, 4, 5, 8, 9] {
        g_inf[idx] = Some(BattalionKind::Infantry);
    }
    g_inf[2] = Some(BattalionKind::Artillery);
    let mut s_inf = [None; 4];
    s_inf[0] = Some(SupportKind::Engineers);

    // 2. Кавалерийский корпус (6 кав. эскадронов = шир. 12)
    let mut g_cav = [None; 16];
    for idx in [0, 1, 4, 5, 8, 9] {
        g_cav[idx] = Some(BattalionKind::Cavalry);
    }
    let mut s_cav = [None; 4];
    s_cav[0] = Some(SupportKind::Recon);

    // 3. Ударная гвардия (7 касок + 2 арт = шир. 20)
    let mut g_grd = [None; 16];
    for idx in [0, 1, 4, 5, 8, 9, 12] {
        g_grd[idx] = Some(BattalionKind::Infantry);
    }
    g_grd[2] = Some(BattalionKind::Artillery);
    g_grd[6] = Some(BattalionKind::Artillery);
    let mut s_grd = [None; 4];
    s_grd[0] = Some(SupportKind::Engineers);
    s_grd[1] = Some(SupportKind::Recon);

    vec![
        DivisionTemplate::new_with_layout("Пехотная дивизия", g_inf, s_inf),
        DivisionTemplate::new_with_layout("Кавалерийский корпус", g_cav, s_cav),
        DivisionTemplate::new_with_layout("Ударная гвардия", g_grd, s_grd),
    ]
}

fn initial_max_slots(owner: usize, lon: f32, lat: f32, region: u8, fac: u32, terrain: u8, start_used: u32) -> u32 {
    let slots = match region {
        2 | 3 => match fac {
            11.. => 18,
            9..=10 => 15,
            7..=8 => 13,
            5..=6 => 10,
            4 => 8,
            3 => 6,
            _ => if terrain <= 1 { 4 } else { 3 },
        },
        0 => {
            if owner == 7 && lat > 24.0 && lat < 55.0 {
                match fac {
                    11.. => 18,
                    8..=10 => 14,
                    6..=7 => 11,
                    4..=5 => 8,
                    3 => 6,
                    _ => if terrain == 3 { 3 } else { 4 },
                }
            } else if owner == 4 && lat < 52.0 && fac >= 3 {
                7
            } else if owner == 18 && fac >= 3 {
                6
            } else if lat >= 58.0 {
                2
            } else if fac >= 2 {
                3
            } else {
                2
            }
        }
        7 => match fac {
            6.. => 10,
            4..=5 => 8,
            3 => 6,
            _ => 4,
        },
        6 => {
            if lat >= 58.0 && lon >= 60.0 {
                2
            } else if terrain == 3 && fac <= 2 {
                2
            } else {
                match fac {
                    5.. => 7,
                    4 => 6,
                    3 => 4,
                    2 => 3,
                    _ => 2,
                }
            }
        }
        4 | 5 => match fac {
            4.. => 5,
            3 => 4,
            2 => if terrain <= 2 { 3 } else { 2 },
            _ => if terrain == 3 { 1 } else { 2 },
        },
        1 => match fac {
            5.. => 8,
            3..=4 => 5,
            2 => 3,
            _ => 2,
        },
        9 | 10 => match fac {
            4.. => 7,
            3 => 6,
            2 => if terrain == 3 { 3 } else { 4 },
            _ => 2,
        },
        _ => match fac {
            3.. => 4,
            2 => 3,
            _ => 2,
        },
    };
    slots.max(start_used)
}

fn target_civ_mil_1910(cid: usize) -> (u32, u32) {
    const TABLE: [(u32, u32); 63] = [
            ( 42, 24), // 0,
            ( 68, 42), // 1,
            ( 28, 16), // 2,
            ( 44, 22), // 3,
            ( 66, 26), // 4,
            ( 12,  7), // 5,
            ( 20, 12), // 6,
            (115, 25), // 7,
            ( 18, 12), // 8,
            ( 14,  6), // 9,
            ( 11,  5), // 10,
            (  4,  2), // 11,
            ( 12,  5), // 12,
            (  9,  3), // 13,
            (  8,  4), // 14,
            (  3,  2), // 15,
            (  4,  2), // 16,
            (  3,  1), // 17,
            (  9,  3), // 18,
            (  8,  3), // 19,
            (  9,  3), // 20,
            (  4,  1), // 21,
            (  2,  1), // 22,
            (  4,  2), // 23,
            (  3,  1), // 24,
            (  4,  1), // 25,
            (  5,  2), // 26,
            (  3,  1), // 27,
            (  2,  1), // 28,
            (  2,  1), // 29,
            (  3,  1), // 30,
            (  3,  1), // 31,
            (  2,  1), // 32,
            (  1,  1), // 33,
            (  2,  0), // 34,
            (  4,  1), // 35,
            (  1,  0), // 36,
            (  1,  1), // 37,
            (  1,  1), // 38,
            (  4,  2), // 39,
            (  3,  2), // 40,
            (  4,  2), // 41,
            (  1,  0), // 42,
            (  1,  0), // 43,
            (  1,  0), // 44,
            (  1,  0), // 45,
            (  1,  0), // 46,
            (  1,  0), // 47,
            (  1,  0), // 48,
            ( 14,  4), // 49,
            ( 12,  4), // 50,
            (  8,  3), // 51,
            (  6,  2), // 52,
            (  3,  1), // 53,
            (  4,  1), // 54,
            (  4,  1), // 55,
            (  1,  1), // 56,
            (  1,  0), // 57,
            (  4,  1), // 58,
            (  5,  2), // 59,
            (  2,  1), // 60,
            (  3,  1), // 61,
            (  3,  1), // 62
    ];
    if cid < TABLE.len() { TABLE[cid] } else { (1, 0) }
}

fn target_divisions_1910(cid: usize) -> usize {
    match cid {
        0 => 44,  // РУС
        1 => 42,  // ГЕР
        3 => 34,  // ФРА
        2 => 24,  // АВВ
        4 => 18,  // БРИ (плюс доминионы и Радж!)
        9 => 18,  // ЦИН
        7 => 16,  // США (мирная армия 1910)
        8 => 16,  // ЯПО
        6 => 15,  // ИТА
        5 => 15,  // ОСМ
        49 => 12, // ИНД
        10 => 8,  // ИСП
        41 => 7,  // РУМ
        15 | 40 | 50 => 6, // СЕР, БЛГ, КАН
        12 | 13 | 14 | 18 | 19 | 20 | 39 => 5,
        11 | 51 | 55 | 59 => 4,
        16 | 17 | 23 | 26 | 35 | 52 | 54 | 58 | 60 => 3,
        21 | 22 | 24 | 25 | 27 | 32 | 53 | 56 | 61 | 62 => 2,
        _ => 1,
    }
}

impl Sim {
    pub fn new() -> Self {
        let mut countries: Vec<Country> = countries_1910()
            .into_iter()
            .enumerate()
            .map(|(cid, c)| {
                let (ideology, gov_type, party_pop, party_names) = country_politics_1910(cid);
                Country {
                tag: c.tag,
                name: c.name,
                color: c.color,
                manpower: c.manpower,
                pp: 60.0,
                stability: 78.0,
                war_support: 52.0,
                army_xp: 35.0,
                rifles: (c.treasury * 1.6).max(220.0),
                artillery: (c.treasury * 0.30).max(40.0),
                support: (c.treasury * 0.35).max(50.0),
                planes: if c.treasury >= 240.0 { 16.0 } else if c.treasury >= 140.0 { 6.0 } else { 0.0 },
                line_rifles: 0,
                line_artillery: 0,
                line_support: 0,
                line_planes: 0,
                eff_rifles: 0.55,
                eff_artillery: 0.50,
                eff_support: 0.50,
                eff_planes: 0.35,
                build_queue: Vec::new(),
                templates: default_templates(),
                ship_templates: default_ship_templates(),
                air_templates: default_air_templates(),
                train_queue: Vec::new(),
                naval_queue: Vec::new(),
                occupation_law: OccupationLaw::LocalPolice,
                conscription_law: ConscriptionLaw::Limited,
                economy_law: EconomyLaw::Civilian,
                trade_law: TradeLaw::ExportFocus,
                overlord: None,
                autonomy: AutonomyLevel::Dominion,
                autonomy_pts: 0.0,
                ideology,
                gov_type,
                party_pop,
                party_names,
                decision_cd: [0; DECISION_COUNT],
                active_focus: None,
                focus_progress: 0.0,
                focus_done: 0,
                convoys: if cid <= 9 { 35 } else { 15 },
                convoy_prod_on: true,
                convoy_progress: 0.0,
                econ_spirit_lvl: if cid == 1 || cid == 4 || cid == 7 { 1 } else if cid == 0 || cid == 2 || cid == 3 || cid == 5 || cid == 6 || cid == 9 { -1 } else { 0 },
                army_spirit_lvl: if cid == 1 || cid == 3 { 1 } else if cid == 0 || cid == 2 || cid == 5 || cid == 6 || cid == 7 || cid == 9 { -1 } else { 0 },
                advisors_mask: 0,
                research: ResearchState::init_for_country(cid),
            }})
            .collect();

        // Исторические стартовые законы 1910 года
        for (cid, (con, eco, trd)) in [
            (0usize, (ConscriptionLaw::Limited,   EconomyLaw::Civilian, TradeLaw::LimitedExports)), // РУС
            (1,      (ConscriptionLaw::Limited,   EconomyLaw::EarlyMob, TradeLaw::ExportFocus)),    // ГЕР
            (2,      (ConscriptionLaw::Limited,   EconomyLaw::Civilian, TradeLaw::LimitedExports)), // АВВ
            (3,      (ConscriptionLaw::Extensive, EconomyLaw::EarlyMob, TradeLaw::ExportFocus)),    // ФРА
            (4,      (ConscriptionLaw::Volunteer, EconomyLaw::EarlyMob, TradeLaw::FreeTrade)),      // БРИ
            (5,      (ConscriptionLaw::Limited,   EconomyLaw::Civilian, TradeLaw::LimitedExports)), // ОСМ
            (6,      (ConscriptionLaw::Limited,   EconomyLaw::Civilian, TradeLaw::ExportFocus)),    // ИТА
            (7,      (ConscriptionLaw::Volunteer, EconomyLaw::Civilian, TradeLaw::ExportFocus)),    // США
            (8,      (ConscriptionLaw::Limited,   EconomyLaw::EarlyMob, TradeLaw::ExportFocus)),    // ЯПО
            (9,      (ConscriptionLaw::Volunteer, EconomyLaw::Civilian, TradeLaw::ClosedEconomy)),  // ЦИН
            (50,     (ConscriptionLaw::Volunteer, EconomyLaw::Civilian, TradeLaw::FreeTrade)),      // КАН
            (51,     (ConscriptionLaw::Volunteer, EconomyLaw::Civilian, TradeLaw::FreeTrade)),      // АВС
            (52,     (ConscriptionLaw::Volunteer, EconomyLaw::Civilian, TradeLaw::FreeTrade)),      // ЮАС
            (53,     (ConscriptionLaw::Volunteer, EconomyLaw::Civilian, TradeLaw::FreeTrade)),      // НЗЛ
            (49,     (ConscriptionLaw::Volunteer, EconomyLaw::Civilian, TradeLaw::ExportFocus)),    // ИНД
            (54,     (ConscriptionLaw::Volunteer, EconomyLaw::Civilian, TradeLaw::ExportFocus)),    // ЕГИ
            (55,     (ConscriptionLaw::Volunteer, EconomyLaw::Civilian, TradeLaw::ExportFocus)),    // ФИН
            (56,     (ConscriptionLaw::Volunteer, EconomyLaw::Civilian, TradeLaw::ExportFocus)),    // БУХ
            (57,     (ConscriptionLaw::Volunteer, EconomyLaw::Civilian, TradeLaw::ExportFocus)),    // ХИВ
            (58,     (ConscriptionLaw::Volunteer, EconomyLaw::Civilian, TradeLaw::ExportFocus)),    // ИНК
            (59,     (ConscriptionLaw::Volunteer, EconomyLaw::Civilian, TradeLaw::ExportFocus)),    // ОИД
            (60,     (ConscriptionLaw::Volunteer, EconomyLaw::Civilian, TradeLaw::ExportFocus)),    // КОР
            (61,     (ConscriptionLaw::Volunteer, EconomyLaw::Civilian, TradeLaw::ExportFocus)),    // ФИЛ
            (62,     (ConscriptionLaw::Volunteer, EconomyLaw::Civilian, TradeLaw::ExportFocus)),    // КОН
        ] {
            if cid < countries.len() {
                countries[cid].conscription_law = con;
                countries[cid].economy_law = eco;
                countries[cid].trade_law = trd;
            }
        }

        // Исторические доминионы, колонии и протектораты 1910 года (49..=62)
        for &(sub, ov, aut, pts) in &[
            (49usize, 4usize,  AutonomyLevel::Colony,       320.0), // Британская Индия
            (50,      4,       AutonomyLevel::Dominion,     820.0), // Канада
            (51,      4,       AutonomyLevel::Dominion,     800.0), // Австралия
            (52,      4,       AutonomyLevel::Dominion,     760.0), // ЮАС
            (53,      4,       AutonomyLevel::Dominion,     780.0), // Новая Зеландия
            (54,      4,       AutonomyLevel::Protectorate, 440.0), // Египетский хедиват
            (55,      0,       AutonomyLevel::Protectorate, 520.0), // Великое княжество Финляндское
            (56,      0,       AutonomyLevel::Protectorate, 220.0), // Бухарский эмират
            (57,      0,       AutonomyLevel::Protectorate, 180.0), // Хивинское ханство
            (58,      3,       AutonomyLevel::Colony,       260.0), // Французский Индокитай
            (59,      13,      AutonomyLevel::Colony,       280.0), // Голландская Ост-Индия
            (60,      8,       AutonomyLevel::Protectorate, 120.0), // Корейская империя
            (61,      7,       AutonomyLevel::Protectorate, 380.0), // Филиппины
            (62,      12,      AutonomyLevel::Colony,       240.0), // Бельгийское Конго
        ] {
            if sub < countries.len() && ov < countries.len() {
                countries[sub].overlord = Some(ov);
                countries[sub].autonomy = aut;
                countries[sub].autonomy_pts = pts;
            }
        }

        let mut provinces: Vec<Province> = provinces_1910()
            .into_iter()
            .map(|p| {
                let total = p.factories;
                let infra = match total {
                    0..=1 => 1,
                    2..=3 => 2,
                    4..=6 => 3,
                    _ => 4,
                };
                let airbase = if total >= 8 { 2 } else if total >= 5 { 1 } else { 0 };
                let max_slots = initial_max_slots(
                    p.owner,
                    p.lon,
                    p.lat,
                    p.region,
                    p.factories,
                    p.terrain,
                    total,
                );
                let (coal, oil, iron, rubber, tungsten, aluminum) = province_resources_1910(p.name, p.terrain);
                Province {
                    name: p.name,
                    owner: p.owner,
                    lon: p.lon,
                    lat: p.lat,
                    region: p.region,
                    civ_factories: total,
                    mil_factories: 0,
                    dockyards: 0,
                    airbase,
                    max_slots,
                    bonus_slots: 0,
                    infrastructure: infra,
                    forts: 0,
                    coastal: false,
                    supplied: true,
                    terrain: p.terrain,
                    neighbors: Vec::new(),
                    cores: vec![p.owner],
                    resistance: 0.0,
                    compliance: 100.0,
                    garrison_fill: 1.0,
                    coal,
                    oil,
                    iron,
                    rubber,
                    tungsten,
                    aluminum,
                }
            })
            .collect();

        // Точное историческое разделение civ/mil по каждой державе (сумма совпадает с world_1910.rs)
        for cid in 0..countries.len() {
            let (_t_civ, t_mil) = target_civ_mil_1910(cid);
            let mut active: Vec<usize> = provinces
                .iter()
                .enumerate()
                .filter(|(_, p)| p.owner == cid && p.civ_factories > 0)
                .map(|(i, _)| i)
                .collect();
            active.sort_by_key(|&pid| std::cmp::Reverse(provinces[pid].civ_factories));
            let mut mil_left = t_mil;
            let mut idx = 0usize;
            while mil_left > 0 && !active.is_empty() {
                let pid = active[idx % active.len()];
                if provinces[pid].civ_factories > 0 {
                    // Сначала переводим до половины мощностей в крупнейших центрах, потом добиваем
                    let total_p = provinces[pid].civ_factories + provinces[pid].mil_factories;
                    if provinces[pid].mil_factories * 2 < total_p || idx >= active.len() * 3 {
                        provinces[pid].civ_factories -= 1;
                        provinces[pid].mil_factories += 1;
                        mil_left -= 1;
                    }
                }
                idx += 1;
                if idx > active.len() * 20 {
                    break;
                }
            }
        }

        for (a, b) in province_links() {
            if a < provinces.len() && b < provinces.len() {
                if !provinces[a].neighbors.contains(&b) {
                    provinces[a].neighbors.push(b);
                }
                if !provinces[b].neighbors.contains(&a) {
                    provinces[b].neighbors.push(a);
                }
            }
        }

        for cid in 0..countries.len() {
            let best_pid = provinces
                .iter()
                .enumerate()
                .filter(|(_, p)| p.owner == cid)
                .max_by_key(|(_, p)| p.used_slots())
                .map(|(i, _)| i);
            if let Some(pid) = best_pid {
                let min_cap = provinces[pid].used_slots() + 1;
                if provinces[pid].max_slots < min_cap {
                    provinces[pid].max_slots = min_cap;
                }
            }
        }

        let mut raw_mil = vec![0u32; countries.len()];
        for p in &provinces {
            raw_mil[p.owner] += p.mil_factories;
        }
        let mut eff_mil = raw_mil.clone();
        for sub in 0..countries.len() {
            if let Some(ov) = countries[sub].overlord {
                let paid = (raw_mil[sub] as f32 * countries[sub].autonomy.mil_tribute_rate()).round() as u32;
                let paid_c = paid.min(raw_mil[sub]);
                eff_mil[sub] = eff_mil[sub].saturating_sub(paid_c);
                eff_mil[ov] += paid_c;
            }
        }
        for (cid, &m) in eff_mil.iter().enumerate() {
            let p_line = if m >= 10 { 1 } else { 0 };
            let rem = m.saturating_sub(p_line);
            let r = (rem * 60 / 100).max(if rem > 0 { 1 } else { 0 });
            let a = (rem.saturating_sub(r)) * 65 / 100;
            let s = rem.saturating_sub(r + a);
            countries[cid].line_rifles = r;
            countries[cid].line_artillery = a;
            countries[cid].line_support = s;
            countries[cid].line_planes = p_line;
        }

        // Исторически сбалансированное размещение дивизий по главным городам и рубежам
        let mut divisions = Vec::new();
        for cid in 0..countries.len() {
            let desired = target_divisions_1910(cid);
            let mut hubs: Vec<usize> = provinces
                .iter()
                .enumerate()
                .filter(|(_, p)| p.owner == cid)
                .map(|(i, _)| i)
                .collect();
            if hubs.is_empty() {
                continue;
            }
            hubs.sort_by_key(|&pid| {
                let p = &provinces[pid];
                std::cmp::Reverse((p.civ_factories + p.mil_factories) * 10 + p.infrastructure as u32)
            });
            let active_hubs: Vec<usize> = hubs
                .iter()
                .copied()
                .take(desired.min(hubs.len()).max(1))
                .collect();
            for di in 0..desired {
                let pid = active_hubs[di % active_hubs.len()];
                let p = &provinces[pid];
                let tpl = if p.terrain == 3 || (di % 5 == 4) { 1 } else { 0 };
                let max_org = countries[cid].templates[tpl].max_org;
                divisions.push(Division {
                    owner: cid,
                    template_idx: tpl,
                    province: pid,
                    hp: 100.0,
                    org: max_org,
                    entrench: 4.0,
                    supplied: true,
                    moving_to: None,
                    move_path: Vec::new(),
                    move_progress: 0.0,
                    army_id: None,
                });
            }
        }

        let mut air_wings = Vec::new();
        for cid in [0usize, 1, 2, 3, 4, 6, 7, 8] {
            if let Some(pid) = provinces
                .iter()
                .enumerate()
                .filter(|(_, p)| p.owner == cid && p.airbase > 0)
                .max_by_key(|(_, p)| p.airbase)
                .map(|(i, _)| i)
            {
                air_wings.push(AirWing {
                    owner: cid,
                    province: pid,
                    mission: AirMission::AirSuperiority,
                    template_idx: 0,
                });
            }
        }

        let events = historical_events().into_iter().map(|e| (e, false)).collect();

        let find_tag = |tags: &[&str]| -> Option<usize> {
            countries.iter().position(|c| tags.contains(&c.tag))
        };

        let mut alliances = Vec::new();
        // Историческая Антанта (1910): Россия, Франция, Великобритания
        let mut entente = Vec::new();
        for group in [&["БРИ", "ВБР", "GBR"][..], &["ФРА", "FRA"][..], &["РУС", "RUS"][..]] {
            if let Some(cid) = find_tag(group) {
                entente.push(cid);
            }
        }
        if entente.len() >= 2 {
            alliances.push(Alliance {
                name: "Антанта".to_string(),
                leader: entente[0],
                color: [72, 168, 232],
                members: entente,
            });
        }

        // Исторический Тройственный союз (1910): Германия, Австро-Венгрия, Италия
        let mut triple = Vec::new();
        for group in [&["ГЕР", "GER"][..], &["АВВ", "АВГ", "AUH"][..], &["ИТА", "ITA"][..]] {
            if let Some(cid) = find_tag(group) {
                triple.push(cid);
            }
        }
        if triple.len() >= 2 {
            alliances.push(Alliance {
                name: "Тройственный союз".to_string(),
                leader: triple[0],
                color: [188, 134, 84],
                members: triple,
            });
        }

        // Исторические гарантии независимости на 1910 год
        let mut guarantees = Vec::new();
        if let Some(rus) = find_tag(&["РУС", "RUS"]) {
            if let Some(ser) = find_tag(&["СЕР", "SER"]) {
                guarantees.push((rus, ser));
            }
            if let Some(mnt) = find_tag(&["ЧРН", "MNT"]) {
                guarantees.push((rus, mnt));
            }
        }
        if let Some(gbr) = find_tag(&["БРИ", "ВБР", "GBR"]) {
            if let Some(bel) = find_tag(&["БЕЛ", "BEL"]) {
                guarantees.push((gbr, bel));
            }
            if let Some(por) = find_tag(&["ПОР", "POR"]) {
                guarantees.push((gbr, por));
            }
            if let Some(jap) = find_tag(&["ЯПО", "JAP"]) {
                guarantees.push((gbr, jap));
            }
        }

        // Начальные отношения держав в 1910 году (-100..+100)
        let mut relations: Vec<(usize, usize, i32)> = Vec::new();
        let mut add_init_rel = |a: usize, b: usize, delta: i32| {
            if a == b {
                return;
            }
            let k = (a.min(b), a.max(b));
            if let Some(entry) = relations.iter_mut().find(|(x, y, _)| *x == k.0 && *y == k.1) {
                entry.2 = (entry.2 + delta).clamp(-100, 100);
            } else {
                relations.push((k.0, k.1, delta.clamp(-100, 100)));
            }
        };
        for al in &alliances {
            for i in 0..al.members.len() {
                for j in (i + 1)..al.members.len() {
                    add_init_rel(al.members[i], al.members[j], 60);
                }
            }
        }
        if alliances.len() >= 2 {
            for &m1 in &alliances[0].members {
                for &m2 in &alliances[1].members {
                    add_init_rel(m1, m2, -45);
                }
            }
        }
        for &(g, t) in &guarantees {
            add_init_rel(g, t, 35);
        }
        for sub in 0..countries.len() {
            if let Some(ov) = countries[sub].overlord {
                add_init_rel(sub, ov, 80);
                for sib in 0..countries.len() {
                    if sib != sub && countries[sib].overlord == Some(ov) {
                        add_init_rel(sub, sib, 45);
                    }
                }
            }
        }

        let num_c = countries.len();
        let mut sim = Self {
            countries,
            provinces,
            divisions,
            armies: Vec::new(),
            marshals: Vec::new(),
            next_cmd_id: 1,
            fleets: Vec::new(),
            last_naval_battle: None,
            air_wings,
            wars: Vec::new(),
            alliances,
            non_aggression: Vec::new(),
            guarantees,
            relations,
            improving_relations: Vec::new(),
            justifications: Vec::new(),
            war_goals: Vec::new(),
            war_scores: Vec::new(),
            war_occupations: Vec::new(),
            peace_conf: None,
            diplo_notices: Vec::new(),
            next_notice_id: 1,
            player_id: 0,
            events,
            logs: vec!["1910-01-01: Мир замер в ожидании грядущей бури.".to_string()],
            year: 1910,
            month: 1,
            day: 1,
            hour: 0,
            world_tension: 0.0,
            tech_alert_count: 0,
            tech_alert_title: String::new(),
            map_dirty: false,
            supply_dirty: true,
            war_masks: vec![0u128; num_c],
            econ_cache: vec![CountryEconCache::default(); num_c],
            scratch: SimScratch::default(),
        };
        sim.rebuild_war_masks();
        sim.rebuild_econ_cache();
        sim
    }

    pub fn apply_coastal_map(&mut self, grid: &[Option<usize>]) {
        let flags = compute_coastal_provinces(&self.provinces, grid);
        for (i, is_c) in flags.into_iter().enumerate() {
            self.provinces[i].coastal = is_c;
        }

        self.fleets.clear();
        for cid in 0..self.countries.len() {
            let mut ports: Vec<usize> = self
                .provinces
                .iter()
                .enumerate()
                .filter(|(_, p)| p.owner == cid && p.coastal)
                .map(|(i, _)| i)
                .collect();
            if ports.is_empty() {
                continue;
            }
            ports.sort_by_key(|&i| {
                let p = &self.provinces[i];
                std::cmp::Reverse(p.used_slots() * 10 + p.infrastructure as u32)
            });

            let (start_docks, dd, ca, bb) = match cid {
                4 => (18, 24, 14, 10),     // Британия (Гранд-Флит)
                7 => (12, 14, 8, 5),       // США
                1 => (10, 14, 8, 6),       // Германия (Флот Открытого моря)
                3 => (8, 10, 6, 4),        // Франция
                8 => (6, 10, 6, 3),        // Япония
                0 => (5, 8, 4, 2),         // Россия
                6 => (5, 8, 4, 2),         // Италия
                2 => (4, 6, 3, 2),         // Австро-Венгрия
                5 | 10 | 13 | 14 | 19 | 20 | 50 | 51 => (2, 4, 2, 0),
                9 | 11 | 12 | 23 | 26 | 35 | 39 | 49 | 52 | 53 | 54 | 55 | 59 => (1, 2, 1, 0),
                _ => (0, 0, 0, 0),
            };

            // Распределяем верфи по нескольким крупнейшим прибрежным портам державы
            if start_docks > 0 {
                let want_ports = match start_docks {
                    9.. => 4,
                    5..=8 => 3,
                    2..=4 => 2,
                    _ => 1,
                };
                let use_n = want_ports.min(ports.len());
                let base = start_docks / use_n as u32;
                let rem = start_docks % use_n as u32;
                for i in 0..use_n {
                    let pid = ports[i];
                    let add = base + if (i as u32) < rem { 1 } else { 0 };
                    self.provinces[pid].dockyards = add;
                    let min_cap = self.provinces[pid].used_slots() + 1;
                    if self.provinces[pid].max_slots < min_cap {
                        self.provinces[pid].max_slots = min_cap;
                    }
                }
            }
            if dd + ca + bb > 0 {
                // Ищем второй порт в другом морском регионе для исторического разделения флотов великих держав
                let z0 = province_sea_zone(self.provinces[ports[0]].lon, self.provinces[ports[0]].lat);
                let second_port = if matches!(cid, 0 | 1 | 3 | 4 | 6 | 7 | 8) && dd >= 4 && ca >= 2 {
                    ports
                        .iter()
                        .copied()
                        .find(|&pid| province_sea_zone(self.provinces[pid].lon, self.provinces[pid].lat) != z0)
                } else {
                    None
                };

                let (name1, name2) = match cid {
                    0 => ("Балтийский флот", "Черноморский флот"),
                    1 => ("Флот Открытого моря", "Балтийская эскадра"),
                    3 => ("Атлантическая эскадра", "Средиземном. эскадра"),
                    4 => ("Гранд-Флит", "Средиземном. флот"),
                    6 => ("Тирренская эскадра", "Адриатическая эскадра"),
                    7 => ("Атлантический флот", "Тихоокеанский флот"),
                    8 => ("1-й Объединённый флот", "2-я эскадра"),
                    _ => ("Главная эскадра", "2-я эскадра"),
                };

                if let Some(p2) = second_port {
                    let z2 = province_sea_zone(self.provinces[p2].lon, self.provinces[p2].lat);
                    let dd2 = dd / 3;
                    let ca2 = ca / 3;
                    let bb2 = bb / 3;
                    self.fleets.push(Fleet {
                        owner: cid,
                        name: name1.to_string(),
                        port_province: ports[0],
                        sea_zone: z0,
                        mission: NavalMission::StrikeForce,
                        destroyers: dd - dd2,
                        cruisers: ca - ca2,
                        battleships: bb - bb2,
                        damage: 0.0,
                    });
                    self.fleets.push(Fleet {
                        owner: cid,
                        name: name2.to_string(),
                        port_province: p2,
                        sea_zone: z2,
                        mission: NavalMission::Patrol,
                        destroyers: dd2,
                        cruisers: ca2,
                        battleships: bb2,
                        damage: 0.0,
                    });
                } else {
                    self.fleets.push(Fleet {
                        owner: cid,
                        name: name1.to_string(),
                        port_province: ports[0],
                        sea_zone: z0,
                        mission: NavalMission::Patrol,
                        destroyers: dd,
                        cruisers: ca,
                        battleships: bb,
                        damage: 0.0,
                    });
                }
            }
        }

        self.rebuild_econ_cache();
        self.recompute_supply();
    }

    pub fn rebuild_econ_cache(&mut self) {
        let num_c = self.countries.len();
        self.econ_cache.clear();
        self.econ_cache.resize(num_c, CountryEconCache::default());

        let mut civ_f = vec![0.0f32; num_c];
        let mut mil_f = vec![0.0f32; num_c];
        let mut dock_f = vec![0.0f32; num_c];
        let mut raw_civ_cnt = vec![0u32; num_c];
        let mut raw_mil_cnt = vec![0u32; num_c];
        let mut raw_dock_cnt = vec![0u32; num_c];
        let mut occ_res_sum = vec![0.0f32; num_c];
        let mut occ_comp_sum = vec![0.0f32; num_c];
        let mut occ_gar_sum = vec![0.0f32; num_c];

        for p in &self.provinces {
            let cid = p.owner;
            if cid >= num_c {
                continue;
            }
            let mult = p.effective_factory_mult();
            civ_f[cid] += p.civ_factories as f32 * mult;
            mil_f[cid] += p.mil_factories as f32 * mult;
            dock_f[cid] += p.dockyards as f32 * mult;
            raw_civ_cnt[cid] += p.civ_factories;
            raw_mil_cnt[cid] += p.mil_factories;
            raw_dock_cnt[cid] += p.dockyards;

            let ec = &mut self.econ_cache[cid];
            ec.prov_count += 1;
            ec.mp_base += (p.used_slots().max(1) as f32) * p.effective_manpower_mult();
            ec.raw_res[0] += p.coal as u32;
            ec.raw_res[1] += p.oil as u32;
            ec.raw_res[2] += p.iron as u32;
            ec.raw_res[3] += p.rubber as u32;
            ec.raw_res[4] += p.tungsten as u32;
            ec.raw_res[5] += p.aluminum as u32;

            if !p.is_core(cid) {
                ec.occ_cnt += 1;
                occ_res_sum[cid] += p.resistance;
                occ_comp_sum[cid] += p.compliance;
                occ_gar_sum[cid] += p.garrison_fill;
            }
        }

        for cid in 0..num_c {
            let rc = (civ_f[cid].round() as u32).max(if raw_civ_cnt[cid] > 0 { 1 } else { 0 });
            let rm = (mil_f[cid].round() as u32).max(if raw_mil_cnt[cid] > 0 { 1 } else { 0 });
            let docks = (dock_f[cid].round() as u32).max(if raw_dock_cnt[cid] > 0 { 1 } else { 0 });
            let ec = &mut self.econ_cache[cid];
            ec.raw_civ = rc;
            ec.raw_mil = rm;
            ec.eff_civ = rc;
            ec.eff_mil = rm;
            ec.docks = docks;
            if ec.occ_cnt == 0 {
                ec.occ_res_avg = 0.0;
                ec.occ_comp_avg = 0.0;
                ec.occ_gar_avg = 1.0;
            } else {
                let f = ec.occ_cnt as f32;
                ec.occ_res_avg = occ_res_sum[cid] / f;
                ec.occ_comp_avg = occ_comp_sum[cid] / f;
                ec.occ_gar_avg = occ_gar_sum[cid] / f;
            }
        }

        for sub in 0..num_c {
            let Some(ov) = self.countries[sub].overlord else { continue; };
            if ov >= num_c || ov == sub {
                continue;
            }
            let rc = self.econ_cache[sub].raw_civ;
            let rm = self.econ_cache[sub].raw_mil;
            let aut = self.countries[sub].autonomy;
            let pc = ((rc as f32 * aut.civ_tribute_rate()).round() as u32).min(rc);
            let pm = ((rm as f32 * aut.mil_tribute_rate()).round() as u32).min(rm);
            self.econ_cache[sub].trib_paid_c = pc;
            self.econ_cache[sub].trib_paid_m = pm;
            self.econ_cache[sub].eff_civ = self.econ_cache[sub].eff_civ.saturating_sub(pc);
            self.econ_cache[sub].eff_mil = self.econ_cache[sub].eff_mil.saturating_sub(pm);
            self.econ_cache[ov].trib_rec_c += pc;
            self.econ_cache[ov].trib_rec_m += pm;
            self.econ_cache[ov].eff_civ += pc;
            self.econ_cache[ov].eff_mil += pm;
        }
    }

    pub fn rebuild_war_masks(&mut self) {
        let len = self.countries.len();
        self.war_masks.clear();
        self.war_masks.resize(len, 0u128);
        for &(a, b) in &self.wars {
            if a != b && a < len && b < 128 {
                self.war_masks[a] |= 1u128 << b;
            }
            if a != b && b < len && a < 128 {
                self.war_masks[b] |= 1u128 << a;
            }
        }
    }

    fn push_war_pair(&mut self, a: usize, b: usize) {
        self.wars.push((a, b));
        if a != b && a < self.war_masks.len() && b < 128 {
            self.war_masks[a] |= 1u128 << b;
        }
        if a != b && b < self.war_masks.len() && a < 128 {
            self.war_masks[b] |= 1u128 << a;
        }
        self.supply_dirty = true;
    }

    pub fn country_prov_count(&self, cid: usize) -> usize {
        self.econ_cache.get(cid).map(|e| e.prov_count as usize).unwrap_or(0)
    }

    pub fn is_subject_of(&self, sub: usize, overlord: usize) -> bool {
        sub < self.countries.len() && self.countries[sub].overlord == Some(overlord)
    }

    pub fn are_same_imperial_bloc(&self, a: usize, b: usize) -> bool {
        if a == b {
            return true;
        }
        let oa = self.countries.get(a).and_then(|c| c.overlord).unwrap_or(a);
        let ob = self.countries.get(b).and_then(|c| c.overlord).unwrap_or(b);
        oa == ob
    }

    pub fn subjects_of(&self, overlord: usize) -> Vec<usize> {
        self.countries
            .iter()
            .enumerate()
            .filter(|&(_, c)| c.overlord == Some(overlord))
            .map(|(i, _)| i)
            .collect()
    }

    pub fn raw_country_factories(&self, cid: usize) -> (u32, u32) {
        self.econ_cache.get(cid).map(|e| (e.raw_civ, e.raw_mil)).unwrap_or((0, 0))
    }

    pub fn factory_tribute_to_overlord(&self, sub: usize) -> (u32, u32) {
        self.econ_cache.get(sub).map(|e| (e.trib_paid_c, e.trib_paid_m)).unwrap_or((0, 0))
    }

    pub fn factory_tribute_received(&self, overlord: usize) -> (u32, u32) {
        self.econ_cache.get(overlord).map(|e| (e.trib_rec_c, e.trib_rec_m)).unwrap_or((0, 0))
    }

    pub fn country_factories(&self, cid: usize) -> (u32, u32) {
        self.econ_cache.get(cid).map(|e| (e.eff_civ, e.eff_mil)).unwrap_or((0, 0))
    }

    pub fn start_focus(&mut self, cid: usize, idx: usize) -> bool {
        let list = focuses_for_country(cid);
        if idx >= list.len() {
            return false;
        }
        let f = &list[idx];
        let done = (self.countries[cid].focus_done & (1u128 << f.idx)) != 0;
        let pre_ok = f.prereq.map(|p| (self.countries[cid].focus_done & (1u128 << p)) != 0).unwrap_or(true);
        let excl_locked = focus_locked_by_excl(list, self.countries[cid].focus_done, self.countries[cid].active_focus, f);
        if done || excl_locked || self.countries[cid].active_focus.is_some() || !pre_ok {
            return false;
        }
        self.countries[cid].active_focus = Some(idx as u8);
        self.countries[cid].focus_progress = 0.0;
        self.push_log(format!("{}: начат фокус «{}»", self.countries[cid].name, f.title));
        true
    }

    pub fn execute_decision(&mut self, cid: usize, id: DecisionId) -> bool {
        let def = &ALL_DECISIONS[id as usize];
        let idx = id as usize;
        if self.countries[cid].decision_cd[idx] > 0 || self.countries[cid].pp < def.cost_pp {
            return false;
        }
        self.countries[cid].pp -= def.cost_pp;
        self.countries[cid].decision_cd[idx] = def.cooldown_days;
        let ruling = self.countries[cid].ideology;
        match id {
            DecisionId::RaidCommunist => {
                self.countries[cid].shift_party_pop(Ideology::Communist, -8.0);
                self.countries[cid].shift_party_pop(ruling, 3.0);
                self.countries[cid].stability = (self.countries[cid].stability - 3.0).clamp(0.0, 100.0);
            }
            DecisionId::RaidDemocratic => {
                self.countries[cid].shift_party_pop(Ideology::Democratic, -8.0);
                self.countries[cid].shift_party_pop(ruling, 3.0);
                self.countries[cid].stability = (self.countries[cid].stability - 3.0).clamp(0.0, 100.0);
            }
            DecisionId::RaidMonarchist => {
                self.countries[cid].shift_party_pop(Ideology::Monarchist, -8.0);
                self.countries[cid].shift_party_pop(ruling, 3.0);
                self.countries[cid].stability = (self.countries[cid].stability - 3.0).clamp(0.0, 100.0);
            }
            DecisionId::RaidNationalist => {
                self.countries[cid].shift_party_pop(Ideology::Nationalist, -8.0);
                self.countries[cid].shift_party_pop(ruling, 3.0);
                self.countries[cid].stability = (self.countries[cid].stability - 3.0).clamp(0.0, 100.0);
            }
            DecisionId::Propaganda => {
                self.countries[cid].shift_party_pop(ruling, 10.0);
                self.countries[cid].stability = (self.countries[cid].stability + 5.0).clamp(0.0, 100.0);
            }
            DecisionId::WarBonds => {
                self.countries[cid].war_support = (self.countries[cid].war_support + 6.0).clamp(0.0, 100.0);
                self.countries[cid].rifles += 200.0;
                self.countries[cid].artillery += 40.0;
            }
            DecisionId::ProspectCoal => {
                if let Some(pid) = self.provinces.iter().enumerate().filter(|(_, p)| p.owner == cid).max_by_key(|(_, p)| (p.coal as u32) * 10 + p.civ_factories).map(|(i, _)| i) {
                    self.provinces[pid].coal = self.provinces[pid].coal.saturating_add(16);
                    self.rebuild_econ_cache();
                }
            }
            DecisionId::ProspectOil => {
                if let Some(pid) = self.provinces.iter().enumerate().filter(|(_, p)| p.owner == cid).max_by_key(|(_, p)| (p.oil as u32) * 10 + p.civ_factories).map(|(i, _)| i) {
                    self.provinces[pid].oil = self.provinces[pid].oil.saturating_add(14);
                    self.rebuild_econ_cache();
                }
            }
            DecisionId::ProspectIron => {
                if let Some(pid) = self.provinces.iter().enumerate().filter(|(_, p)| p.owner == cid).max_by_key(|(_, p)| (p.iron as u32) * 10 + p.civ_factories).map(|(i, _)| i) {
                    self.provinces[pid].iron = self.provinces[pid].iron.saturating_add(14);
                    self.rebuild_econ_cache();
                }
            }
            DecisionId::ProspectRubber => {
                if let Some(pid) = self.provinces.iter().enumerate().filter(|(_, p)| p.owner == cid).max_by_key(|(_, p)| (p.rubber as u32) * 10 + if p.terrain == 4 { 5 } else { 0 }).map(|(i, _)| i) {
                    self.provinces[pid].rubber = self.provinces[pid].rubber.saturating_add(12);
                    self.rebuild_econ_cache();
                }
            }
            DecisionId::ProspectTungsten => {
                if let Some(pid) = self.provinces.iter().enumerate().filter(|(_, p)| p.owner == cid).max_by_key(|(_, p)| (p.tungsten as u32) * 10 + if p.terrain == 2 { 5 } else { 0 }).map(|(i, _)| i) {
                    self.provinces[pid].tungsten = self.provinces[pid].tungsten.saturating_add(10);
                    self.rebuild_econ_cache();
                }
            }
            DecisionId::ProspectAluminum => {
                if let Some(pid) = self.provinces.iter().enumerate().filter(|(_, p)| p.owner == cid).max_by_key(|(_, p)| (p.aluminum as u32) * 10 + if p.terrain == 2 { 5 } else { 0 }).map(|(i, _)| i) {
                    self.provinces[pid].aluminum = self.provinces[pid].aluminum.saturating_add(12);
                    self.rebuild_econ_cache();
                }
            }
        }
        self.push_log(format!("{}: принято решение «{}»", self.countries[cid].name, def.title));
        true
    }

    pub fn country_dockyards(&self, cid: usize) -> u32 {
        self.econ_cache.get(cid).map(|e| e.docks).unwrap_or(0)
    }

    /// Суммарная добыча ресурсов страны с учётом технологий добычи и НПЗ: (уголь, нефть, железо, каучук, вольфрам, алюминий).
    #[allow(dead_code)]
    pub fn country_resources(&self, cid: usize) -> (u32, u32, u32, u32, u32, u32) {
        let raw = self.econ_cache.get(cid).map(|e| e.raw_res).unwrap_or([0; 6]);
        let mult = self.countries[cid].research.resource_yield_mult();
        let ref_t = self.countries[cid].research.refinery_tier() as u32;
        let syn_oil = ref_t * 10;
        let syn_rub = if ref_t >= 4 { 14 } else { 0 };
        (
            ((raw[0] as f32) * mult).round() as u32,
            ((raw[1] as f32) * mult).round() as u32 + syn_oil,
            ((raw[2] as f32) * mult).round() as u32,
            ((raw[3] as f32) * mult).round() as u32 + syn_rub,
            ((raw[4] as f32) * mult).round() as u32,
            ((raw[5] as f32) * mult).round() as u32,
        )
    }

    pub fn set_occupation_law(&mut self, cid: usize, law: OccupationLaw) {
        self.countries[cid].occupation_law = law;
        self.push_log(format!("Закон оккупации: {}", law.label()));
    }

    pub fn set_conscription_law(&mut self, cid: usize, law: ConscriptionLaw) -> bool {
        if self.countries[cid].conscription_law == law {
            return false;
        }
        let cost = law.cost_pp();
        if self.countries[cid].pp < cost {
            self.push_log(format!("Нужно {:.0} ПВ для смены закона о призыве!", cost));
            return false;
        }
        self.countries[cid].pp -= cost;
        self.countries[cid].conscription_law = law;
        self.push_log(format!("Закон о призыве: {}", law.label()));
        true
    }

    pub fn set_economy_law(&mut self, cid: usize, law: EconomyLaw) -> bool {
        if self.countries[cid].economy_law == law {
            return false;
        }
        let cost = law.cost_pp();
        if self.countries[cid].pp < cost {
            self.push_log(format!("Нужно {:.0} ПВ для смены экономического закона!", cost));
            return false;
        }
        self.countries[cid].pp -= cost;
        self.countries[cid].economy_law = law;
        self.push_log(format!("Экономический закон: {}", law.label()));
        true
    }

    pub fn set_trade_law(&mut self, cid: usize, law: TradeLaw) -> bool {
        if self.countries[cid].trade_law == law {
            return false;
        }
        let cost = law.cost_pp();
        if self.countries[cid].pp < cost {
            self.push_log(format!("Нужно {:.0} ПВ для смены торгового закона!", cost));
            return false;
        }
        self.countries[cid].pp -= cost;
        self.countries[cid].trade_law = law;
        self.push_log(format!("Торговый закон: {}", law.label()));
        true
    }

    pub fn toggle_marshal_collapse(&mut self, cid: usize, marshal_id: u32) {
        if let Some(m) = self.marshals.iter_mut().find(|m| m.id == marshal_id && m.owner == cid) {
            m.collapsed = !m.collapsed;
        }
    }

    pub fn integrate_province(&mut self, cid: usize, pid: usize) -> bool {
        if self.provinces[pid].owner != cid {
            return false;
        }
        if self.provinces[pid].is_core(cid) {
            return false;
        }
        if self.provinces[pid].compliance < 80.0 {
            self.push_log("Для национализации нужно минимум 80% подчинения!".to_string());
            return false;
        }
        if self.provinces[pid].resistance > 20.0 {
            self.push_log("Сначала подавите сопротивление ниже 20%!".to_string());
            return false;
        }
        if self.countries[cid].pp < 50.0 {
            self.push_log("Нужно 50 ПВ для национализации региона!".to_string());
            return false;
        }
        self.countries[cid].pp -= 50.0;
        let pname = self.provinces[pid].name;
        self.provinces[pid].cores.push(cid);
        self.provinces[pid].resistance = 0.0;
        self.provinces[pid].compliance = 100.0;
        self.provinces[pid].garrison_fill = 1.0;
        self.rebuild_econ_cache();
        self.push_log(format!("Регион {} стал национальной территорией!", pname));
        true
    }

    pub fn country_occupation_stats(&self, cid: usize) -> (usize, f32, f32, f32) {
        self.econ_cache
            .get(cid)
            .map(|e| (e.occ_cnt, e.occ_res_avg, e.occ_comp_avg, e.occ_gar_avg))
            .unwrap_or((0, 0.0, 0.0, 1.0))
    }

    pub fn is_country_at_war(&self, cid: usize) -> bool {
        if cid < self.war_masks.len() && self.countries.len() <= 128 {
            self.war_masks[cid] != 0
        } else {
            self.wars.iter().any(|&(a, b)| a == cid || b == cid)
        }
    }

    pub fn consumer_goods_civ(&self, cid: usize) -> u32 {
        let (civ, mil) = self.country_factories(cid);
        let rate = self.countries[cid].economy_law.consumer_goods_rate();
        (((civ + mil) as f32 * rate).floor() as u32).min(civ.saturating_sub(1))
    }

    pub fn available_civ(&self, cid: usize) -> u32 {
        let (civ, mil) = self.country_factories(cid);
        let rate = self.countries[cid].economy_law.consumer_goods_rate();
        let cg = (((civ + mil) as f32 * rate).floor() as u32).min(civ.saturating_sub(1));
        civ.saturating_sub(cg)
    }

    pub fn assigned_mil(&self, cid: usize) -> u32 {
        let c = &self.countries[cid];
        c.line_rifles + c.line_artillery + c.line_support + c.line_planes
    }

    pub fn free_mil(&self, cid: usize) -> u32 {
        let (_, mil) = self.country_factories(cid);
        mil.saturating_sub(self.assigned_mil(cid))
    }

    pub fn clamp_prod_lines(&mut self, cid: usize) {
        let (_, mil) = self.country_factories(cid);
        let c = &mut self.countries[cid];
        while c.line_rifles + c.line_artillery + c.line_support + c.line_planes > mil {
            if c.line_planes > 0 {
                c.line_planes -= 1;
            } else if c.line_support > 0 {
                c.line_support -= 1;
            } else if c.line_artillery > 0 {
                c.line_artillery -= 1;
            } else if c.line_rifles > 0 {
                c.line_rifles -= 1;
            } else {
                break;
            }
        }
    }

    pub fn adjust_prod_line(&mut self, cid: usize, line: u8, delta: i32) {
        if delta > 0 {
            let can_add = self.free_mil(cid).min(delta as u32);
            if can_add == 0 {
                return;
            }
            let c = &mut self.countries[cid];
            let (assigned, eff) = match line {
                0 => (&mut c.line_rifles, &mut c.eff_rifles),
                1 => (&mut c.line_artillery, &mut c.eff_artillery),
                2 => (&mut c.line_support, &mut c.eff_support),
                _ => (&mut c.line_planes, &mut c.eff_planes),
            };
            let old = *assigned as f32;
            let add = can_add as f32;
            *eff = ((old * *eff + add * 0.25) / (old + add)).clamp(0.20, 1.0);
            *assigned += can_add;
        } else if delta < 0 {
            let want_sub = (-delta) as u32;
            let c = &mut self.countries[cid];
            match line {
                0 => c.line_rifles = c.line_rifles.saturating_sub(want_sub),
                1 => c.line_artillery = c.line_artillery.saturating_sub(want_sub),
                2 => c.line_support = c.line_support.saturating_sub(want_sub),
                _ => c.line_planes = c.line_planes.saturating_sub(want_sub),
            }
        }
    }

    pub fn queued_factory_slots(&self, cid: usize, pid: usize) -> u32 {
        self.countries[cid]
            .build_queue
            .iter()
            .filter(|b| b.province == pid && b.kind.uses_factory_slot())
            .map(|b| b.count)
            .sum()
    }

    pub fn queued_kind_count(&self, cid: usize, pid: usize, kind: BuildKind) -> u8 {
        self.countries[cid]
            .build_queue
            .iter()
            .filter(|b| b.province == pid && b.kind == kind)
            .map(|b| b.count as u8)
            .sum()
    }

    pub fn free_building_slots(&self, cid: usize, pid: usize) -> u32 {
        let p = &self.provinces[pid];
        let total = p.total_slots();
        let used = p.used_slots() + self.queued_factory_slots(cid, pid);
        total.saturating_sub(used)
    }

    pub fn infra_speed_pct(&self, pid: usize) -> u32 {
        self.provinces[pid].infrastructure as u32 * 15
    }

    pub fn start_research(&mut self, cid: usize, tid: TechId) -> bool {
        let ok = self.countries[cid].research.start(tid, self.year);
        if ok {
            let d = tech_def(tid);
            self.push_log(format!("Исследование: {} ({})", d.name, d.year));
        }
        ok
    }

    pub fn cancel_research(&mut self, cid: usize, tid: TechId) -> bool {
        self.countries[cid].research.cancel(tid)
    }

    #[allow(dead_code)]
    pub fn grant_research_slot(&mut self, cid: usize) -> bool {
        let ok = self.countries[cid].research.grant_slot();
        if ok {
            let n = self.countries[cid].research.max_slots;
            self.push_log(format!("Открыта новая ячейка исследований ({}/5)!", n));
        }
        ok
    }

    #[allow(dead_code)]
    pub fn add_research_bonus(&mut self, cid: usize, bonus: ResearchBonus) {
        self.countries[cid].research.add_bonus(bonus);
    }

    pub fn daily_build_rate(&self, province: usize, used_civ: u32) -> f32 {
        let owner = self.provinces[province].owner;
        let infra_bonus = 1.0 + self.provinces[province].infrastructure as f32 * 0.15;
        let eco_m = self.countries[owner].economy_law.build_speed_mult();
        let tr_m = self.countries[owner].trade_law.prod_mult();
        let tech_m = self.countries[owner].research.build_speed_mult();
        used_civ as f32 * 5.0 * infra_bonus * eco_m * tr_m * tech_m
    }

    pub fn estimate_build_days(&self, order: &BuildOrder, used_civ: u32) -> Option<u32> {
        if used_civ == 0 {
            return None;
        }
        let rate = self.daily_build_rate(order.province, used_civ);
        if rate <= 0.01 {
            return None;
        }
        let rem = (order.cost - order.progress).max(0.0);
        Some((rem / rate).ceil().max(1.0) as u32)
    }

    pub fn queue_building(&mut self, cid: usize, pid: usize, kind: BuildKind) -> bool {
        if self.provinces[pid].owner != cid {
            return false;
        }

        if kind == BuildKind::Dockyard && !self.provinces[pid].coastal {
            self.push_log(format!("{}: нет выхода к морю для верфи!", self.provinces[pid].name));
            return false;
        }

        if kind.uses_factory_slot() && self.free_building_slots(cid, pid) == 0 {
            let (pname, cap, used_now) = {
                let p = &self.provinces[pid];
                (p.name, p.total_slots(), p.used_slots())
            };
            let used = used_now + self.queued_factory_slots(cid, pid);
            self.push_log(format!(
                "{}: нет свободных ячеек стройки ({}/{})!",
                pname, used, cap
            ));
            return false;
        }

        let queued_same = self.queued_kind_count(cid, pid, kind);
        match kind {
            BuildKind::Infrastructure if self.provinces[pid].infrastructure + queued_same >= 5 => {
                self.push_log(format!("{}: инфраструктура уже макс. (5 ур.)", self.provinces[pid].name));
                return false;
            }
            BuildKind::Fort if self.provinces[pid].forts + queued_same >= 5 => {
                self.push_log(format!("{}: укрепления уже макс. (5 ур.)", self.provinces[pid].name));
                return false;
            }
            BuildKind::Airbase if self.provinces[pid].airbase + queued_same >= 5 => {
                self.push_log(format!("{}: аэродром уже макс. (5 ур.)", self.provinces[pid].name));
                return false;
            }
            _ => {}
        }

        if let Some(existing) = self.countries[cid]
            .build_queue
            .iter_mut()
            .find(|o| o.province == pid && o.kind == kind)
        {
            existing.count += 1;
            let new_cnt = existing.count;
            let pname = self.provinces[pid].name;
            self.push_log(format!("В очередь: {} x{} ({})", kind.short_label(), new_cnt, pname));
            return true;
        }

        if self.countries[cid].build_queue.len() >= MAX_BUILD_QUEUE {
            self.push_log(format!("Очередь строительства заполнена (макс. {}).", MAX_BUILD_QUEUE));
            return false;
        }

        let cost = match kind {
            BuildKind::Fort => {
                let next_lvl = self.provinces[pid].forts as f32;
                kind.base_cost() + next_lvl * 600.0
            }
            _ => kind.base_cost(),
        };

        self.countries[cid].build_queue.push(BuildOrder {
            province: pid,
            kind,
            count: 1,
            progress: 0.0,
            cost,
        });
        self.push_log(format!(
            "В очередь: {} ({})",
            kind.label(),
            self.provinces[pid].name
        ));
        true
    }

    pub fn adjust_building_count(&mut self, cid: usize, idx: usize, delta: i32) {
        if idx >= self.countries[cid].build_queue.len() {
            return;
        }
        if delta > 0 {
            let pid = self.countries[cid].build_queue[idx].province;
            let kind = self.countries[cid].build_queue[idx].kind;
            self.queue_building(cid, pid, kind);
        } else if delta < 0 {
            let q = &mut self.countries[cid].build_queue;
            if q[idx].count > 1 {
                q[idx].count -= 1;
            } else {
                q.remove(idx);
            }
        }
    }

    pub fn move_building(&mut self, cid: usize, idx: usize, delta: i32) {
        let q = &mut self.countries[cid].build_queue;
        if idx >= q.len() {
            return;
        }
        if delta < 0 && idx > 0 {
            q.swap(idx, idx - 1);
        } else if delta > 0 && idx + 1 < q.len() {
            q.swap(idx, idx + 1);
        }
    }

    pub fn cancel_building(&mut self, cid: usize, idx: usize) {
        if idx < self.countries[cid].build_queue.len() {
            self.countries[cid].build_queue.remove(idx);
        }
    }

    // ===== АРМИЯ: ШАБЛОНЫ HoI4 (СЕТКА 4x4 + ПОДДЕРЖКА) И ШИРИНА ФРОНТА =====
    pub fn create_new_template(&mut self, cid: usize) -> Option<usize> {
        let len = self.countries[cid].templates.len();
        if len >= 6 {
            self.push_log("Максимум 6 шаблонов дивизий!".to_string());
            return None;
        }
        if self.countries[cid].army_xp < 10.0 {
            self.push_log("Нужно 10 опыта армии для нового шаблона!".to_string());
            return None;
        }
        let mut grid = [None; 16];
        grid[0] = Some(BattalionKind::Infantry);
        grid[1] = Some(BattalionKind::Infantry);
        grid[4] = Some(BattalionKind::Infantry);
        grid[5] = Some(BattalionKind::Infantry);
        let tpl = DivisionTemplate::new_with_layout(&format!("Дивизия тип {}", len + 1), grid, [None; 4]);
        let c = &mut self.countries[cid];
        c.army_xp -= 10.0;
        c.templates.push(tpl);
        self.push_log(format!("Создан новый шаблон: Дивизия тип {}", len + 1));
        Some(len)
    }

    pub fn set_template_grid_slot(
        &mut self,
        cid: usize,
        tpl_idx: usize,
        slot: usize,
        new_bat: Option<BattalionKind>,
    ) -> bool {
        if tpl_idx >= self.countries[cid].templates.len() || slot >= 16 {
            return false;
        }
        let cur_bat = self.countries[cid].templates[tpl_idx].grid[slot];
        if cur_bat == new_bat {
            return false;
        }
        match new_bat {
            None => {
                if self.countries[cid].templates[tpl_idx].combat_battalion_count() <= 1 {
                    self.push_log("В дивизии должен остаться хотя бы 1 батальон!".to_string());
                    return false;
                }
                let c = &mut self.countries[cid];
                c.templates[tpl_idx].grid[slot] = None;
                c.templates[tpl_idx].recompute();
                c.army_xp = (c.army_xp + 2.0).min(500.0);
                true
            }
            Some(bk) => {
                if self.countries[cid].army_xp < 5.0 {
                    self.push_log("Нужно 5 опыта армии для изменения батальона!".to_string());
                    return false;
                }
                let c = &mut self.countries[cid];
                c.army_xp -= 5.0;
                c.templates[tpl_idx].grid[slot] = Some(bk);
                c.templates[tpl_idx].recompute();
                true
            }
        }
    }

    pub fn set_template_support_slot(
        &mut self,
        cid: usize,
        tpl_idx: usize,
        slot: usize,
        new_sup: Option<SupportKind>,
    ) -> bool {
        if tpl_idx >= self.countries[cid].templates.len() || slot >= 4 {
            return false;
        }
        let cur_sup = self.countries[cid].templates[tpl_idx].support[slot];
        if cur_sup == new_sup {
            return false;
        }
        match new_sup {
            None => {
                let c = &mut self.countries[cid];
                c.templates[tpl_idx].support[slot] = None;
                c.templates[tpl_idx].recompute();
                c.army_xp = (c.army_xp + 2.0).min(500.0);
                true
            }
            Some(sk) => {
                let dup = self.countries[cid].templates[tpl_idx]
                    .support
                    .iter()
                    .enumerate()
                    .any(|(i, &s)| i != slot && s == Some(sk));
                if dup {
                    self.push_log(format!("Рота «{}» уже есть в шаблоне!", sk.label()));
                    return false;
                }
                if self.countries[cid].army_xp < 5.0 {
                    self.push_log("Нужно 5 опыта армии для роты поддержки!".to_string());
                    return false;
                }
                let c = &mut self.countries[cid];
                c.army_xp -= 5.0;
                c.templates[tpl_idx].support[slot] = Some(sk);
                c.templates[tpl_idx].recompute();
                true
            }
        }
    }

    pub fn queue_division_training(&mut self, cid: usize, tpl_idx: usize, deploy_pid: usize) -> bool {
        if self.provinces[deploy_pid].owner != cid {
            self.push_log("Выберите свой регион для развёртывания!".to_string());
            return false;
        }
        if tpl_idx >= self.countries[cid].templates.len() {
            return false;
        }
        if let Some(existing) = self.countries[cid]
            .train_queue
            .iter_mut()
            .find(|o| o.template_idx == tpl_idx && o.deploy_province == deploy_pid)
        {
            existing.count += 1;
            let cnt = existing.count;
            let tname = self.countries[cid].templates[tpl_idx].name.clone();
            self.push_log(format!("Обучение: {} x{}", tname, cnt));
            return true;
        }
        if self.countries[cid].train_queue.len() >= 12 {
            self.push_log("Очередь обучения заполнена (макс. 12).".to_string());
            return false;
        }
        let tname = self.countries[cid].templates[tpl_idx].name.clone();
        let pname = self.provinces[deploy_pid].name;
        self.countries[cid].train_queue.push(TrainingOrder {
            template_idx: tpl_idx,
            deploy_province: deploy_pid,
            count: 1,
            progress: 0.0,
            equipped: false,
        });
        self.push_log(format!("Начато обучение: {} -> {}", tname, pname));
        true
    }

    pub fn cancel_training(&mut self, cid: usize, idx: usize) {
        if idx >= self.countries[cid].train_queue.len() {
            return;
        }
        let ord = self.countries[cid].train_queue.remove(idx);
        if ord.equipped {
            let t = self.countries[cid].templates[ord.template_idx].clone();
            let c = &mut self.countries[cid];
            c.manpower += t.req_manpower;
            c.rifles += t.req_rifles;
            c.artillery += t.req_artillery;
            c.support += t.req_support;
        }
    }

    pub fn province_battle_info(&self, pid: usize) -> Option<(u32, u32, u32, usize, usize)> {
        let def_owner = self.provinces[pid].owner;
        let mut att_provs: Vec<usize> = Vec::new();
        let mut att_ids: Vec<usize> = Vec::new();
        for (i, d) in self.divisions.iter().enumerate() {
            if d.moving_to == Some(pid) && self.is_at_war(d.owner, def_owner) {
                att_ids.push(i);
                if !att_provs.contains(&d.province) {
                    att_provs.push(d.province);
                }
            }
        }
        if att_ids.is_empty() {
            return None;
        }
        let def_ids: Vec<usize> = self
            .divisions
            .iter()
            .enumerate()
            .filter(|(_, d)| d.province == pid && self.is_at_war(d.owner, self.divisions[att_ids[0]].owner))
            .map(|(i, _)| i)
            .collect();
        if def_ids.is_empty() {
            return None;
        }
        let max_w = BASE_COMBAT_WIDTH + (att_provs.len().saturating_sub(1) as u32) * FLANK_COMBAT_WIDTH;
        let mut att_w = 0u32;
        for &id in &att_ids {
            let w = self.countries[self.divisions[id].owner].templates[self.divisions[id].template_idx].combat_width;
            if att_w < max_w {
                att_w += w;
            }
        }
        let mut def_w = 0u32;
        for &id in &def_ids {
            let w = self.countries[self.divisions[id].owner].templates[self.divisions[id].template_idx].combat_width;
            if def_w < max_w {
                def_w += w;
            }
        }
        Some((att_w, def_w, max_w, att_ids.len(), def_ids.len()))
    }

    pub fn recompute_supply(&mut self) {
        let num_p = self.provinces.len();
        let num_c = self.countries.len();
        let mut sc = std::mem::take(&mut self.scratch);
        for p in &mut self.provinces {
            p.supplied = false;
        }

        sc.capitals.clear();
        sc.capitals.resize(num_c, None);
        for (pid, p) in self.provinces.iter().enumerate() {
            let score = p.used_slots() * 10 + p.infrastructure as u32;
            match sc.capitals[p.owner] {
                None => sc.capitals[p.owner] = Some((pid, score)),
                Some((_, best_s)) if score > best_s => sc.capitals[p.owner] = Some((pid, score)),
                _ => {}
            }
        }

        sc.bfs_q.clear();
        for cid in 0..num_c {
            if let Some((cap, _)) = sc.capitals[cid] {
                self.provinces[cap].supplied = true;
                sc.bfs_q.push(cap);
            }
        }

        let mut head = 0;
        while head < sc.bfs_q.len() {
            let u = sc.bfs_q[head];
            head += 1;
            let own = self.provinces[u].owner;
            for idx in 0..self.provinces[u].neighbors.len() {
                let v = self.provinces[u].neighbors[idx];
                if self.are_same_imperial_bloc(self.provinces[v].owner, own) && !self.provinces[v].supplied {
                    self.provinces[v].supplied = true;
                    sc.bfs_q.push(v);
                }
            }
        }

        sc.has_sea_supply.clear();
        sc.has_sea_supply.resize(num_c, false);
        for p in &self.provinces {
            if p.coastal && p.supplied {
                let root = self.countries[p.owner].overlord.unwrap_or(p.owner);
                sc.has_sea_supply[p.owner] = true;
                sc.has_sea_supply[root] = true;
            }
        }
        sc.sea_q.clear();
        for (pid, p) in self.provinces.iter_mut().enumerate() {
            let root = self.countries[p.owner].overlord.unwrap_or(p.owner);
            if p.coastal && !p.supplied && (sc.has_sea_supply[p.owner] || sc.has_sea_supply[root]) {
                p.supplied = true;
                sc.sea_q.push(pid);
            }
        }
        let mut sh = 0;
        while sh < sc.sea_q.len() {
            let u = sc.sea_q[sh];
            sh += 1;
            let own = self.provinces[u].owner;
            for idx in 0..self.provinces[u].neighbors.len() {
                let v = self.provinces[u].neighbors[idx];
                if self.are_same_imperial_bloc(self.provinces[v].owner, own) && !self.provinces[v].supplied {
                    self.provinces[v].supplied = true;
                    sc.sea_q.push(v);
                }
            }
        }

        for d in &mut self.divisions {
            if d.province < num_p {
                d.supplied = self.provinces[d.province].supplied;
            }
        }
        self.scratch = sc;
        self.supply_dirty = false;
    }

    // ===== ФЛОТ, АВИАЦИЯ И КОНСТРУКТОРЫ HoI4 =====
    pub fn create_ship_template(&mut self, cid: usize, hull: ShipKind) -> Option<usize> {
        let len = self.countries[cid].ship_templates.len();
        if len >= 6 {
            self.push_log("Максимум 6 проектов кораблей!".to_string());
            return None;
        }
        if self.countries[cid].army_xp < 10.0 {
            self.push_log("Нужно 10 опыта для нового проекта корабля!".to_string());
            return None;
        }
        let name = format!("{} проект {}", hull.label(), len + 1);
        let tpl = ShipTemplate::new(
            &name,
            hull,
            match hull {
                ShipKind::Destroyer => ShipGun::Light102,
                ShipKind::Cruiser => ShipGun::Medium152,
                ShipKind::Battleship => ShipGun::Heavy305,
            },
            ShipAux::Torpedoes,
            match hull {
                ShipKind::Destroyer => ShipArmor::Unarmored,
                ShipKind::Cruiser => ShipArmor::CruiserBelt,
                ShipKind::Battleship => ShipArmor::DreadnoughtBelt,
            },
            ShipEngine::TurbineII,
            ShipSpec::None,
        );
        self.countries[cid].army_xp -= 10.0;
        self.countries[cid].ship_templates.push(tpl);
        self.push_log(format!("Создан проект корабля: {}", name));
        Some(len)
    }

    pub fn cycle_ship_module(&mut self, cid: usize, tpl_idx: usize, slot: u8) -> bool {
        if tpl_idx >= self.countries[cid].ship_templates.len() {
            return false;
        }
        if self.countries[cid].army_xp < 5.0 {
            self.push_log("Нужно 5 опыта для модернизации корабля!".to_string());
            return false;
        }
        let changed = {
            let c = &mut self.countries[cid];
            let res = c.research.clone();
            let t = &mut c.ship_templates[tpl_idx];
            let mut ch = false;
            match slot {
                0 => {
                    t.hull = match t.hull {
                        ShipKind::Destroyer => ShipKind::Cruiser,
                        ShipKind::Cruiser => ShipKind::Battleship,
                        ShipKind::Battleship => ShipKind::Destroyer,
                    };
                    ch = true;
                }
                1 => {
                    let start = t.gun;
                    let mut nxt = t.gun.next();
                    for _ in 0..3 {
                        if res.is_ship_gun_unlocked(nxt) {
                            if nxt != start {
                                t.gun = nxt;
                                ch = true;
                            }
                            break;
                        }
                        nxt = nxt.next();
                    }
                }
                2 => {
                    let start = t.aux;
                    let mut nxt = t.aux.next();
                    for _ in 0..4 {
                        if res.is_ship_aux_unlocked(nxt) {
                            if nxt != start {
                                t.aux = nxt;
                                ch = true;
                            }
                            break;
                        }
                        nxt = nxt.next();
                    }
                }
                3 => {
                    let start = t.armor;
                    let mut nxt = t.armor.next();
                    for _ in 0..3 {
                        if res.is_ship_armor_unlocked(nxt) {
                            if nxt != start {
                                t.armor = nxt;
                                ch = true;
                            }
                            break;
                        }
                        nxt = nxt.next();
                    }
                }
                4 => {
                    let start = t.engine;
                    let mut nxt = t.engine.next();
                    for _ in 0..3 {
                        if res.is_ship_engine_unlocked(nxt) {
                            if nxt != start {
                                t.engine = nxt;
                                ch = true;
                            }
                            break;
                        }
                        nxt = nxt.next();
                    }
                }
                _ => {
                    let start = t.spec;
                    let mut nxt = t.spec.next();
                    for _ in 0..4 {
                        if res.is_ship_spec_unlocked(nxt) {
                            if nxt != start {
                                t.spec = nxt;
                                ch = true;
                            }
                            break;
                        }
                        nxt = nxt.next();
                    }
                }
            }
            if ch {
                c.army_xp -= 5.0;
                t.recompute();
            }
            ch
        };
        if !changed {
            self.push_log("Нет других изученных модулей! Исследуйте: ФЛОТ -> МОДУЛИ.".to_string());
            return false;
        }
        true
    }

    pub fn toggle_convoy_prod(&mut self, cid: usize) {
        let on = {
            let c = &mut self.countries[cid];
            c.convoy_prod_on = !c.convoy_prod_on;
            c.convoy_prod_on
        };
        let cname = self.countries[cid].name;
        if on {
            self.push_log(format!("{}: верфи начали строить конвои.", cname));
        } else {
            self.push_log(format!("{}: постройка конвоев приостановлена.", cname));
        }
    }

    pub fn sea_distance_deg(&self, a: usize, b: usize) -> f32 {
        let (lon1, lat1) = (self.provinces[a].lon, self.provinces[a].lat);
        let (lon2, lat2) = (self.provinces[b].lon, self.provinces[b].lat);
        let mut dlon = (lon1 - lon2).abs();
        if dlon > 180.0 {
            dlon = 360.0 - dlon;
        }
        let dlat = (lat1 - lat2).abs();
        (dlon * dlon + dlat * dlat).sqrt()
    }

    pub fn is_friendly_territory(&self, actor: usize, pid: usize) -> bool {
        let p_own = self.provinces[pid].owner;
        p_own == actor || self.are_allies(actor, p_own) || self.are_same_imperial_bloc(actor, p_own)
    }

    pub fn convoys_in_use(&self, cid: usize) -> u32 {
        self.divisions
            .iter()
            .filter(|d| {
                d.owner == cid
                    && d.moving_to
                        .map(|t| self.is_sea_crossing(d.province, t))
                        .unwrap_or(false)
            })
            .count() as u32
    }

    pub fn can_step_between(&self, owner: usize, from_p: usize, to_p: usize) -> bool {
        if from_p == to_p || from_p >= self.provinces.len() || to_p >= self.provinces.len() {
            return false;
        }
        let to_own = self.provinces[to_p].owner;
        let to_ok = self.is_friendly_territory(owner, to_p) || self.is_at_war(owner, to_own);
        if !to_ok {
            return false;
        }
        if self.provinces[from_p].neighbors.contains(&to_p) {
            return true;
        }
        self.provinces[from_p].coastal
            && self.provinces[to_p].coastal
            && self.is_friendly_territory(owner, from_p)
    }

    /// Проверяет, является ли переход между провинциями морским (нужны конвои).
    /// Любой виртуальный переход между несоседними прибрежными провинциями — морской рейс!
    /// Узкие разрешённые проходы: Корсика(1203)↔Сардиния(573)↔Пьемонт(175), Синай/Суэц(1083).
    pub fn is_sea_crossing(&self, a: usize, b: usize) -> bool {
        if a == b || a >= self.provinces.len() || b >= self.provinces.len() {
            return false;
        }
        if !self.provinces[a].neighbors.contains(&b) {
            return true;
        }
        let pair = (a.min(b), a.max(b));
        const ALLOWED_LAND_BRIDGES: [(usize, usize); 3] = [
            (175, 1203), // Турин ↔ Корсика
            (573, 1203), // Сардиния ↔ Корсика
            (175, 573),  // Турин ↔ Сардиния
        ];
        if ALLOWED_LAND_BRIDGES.contains(&pair) || a == 1083 || b == 1083 {
            return false;
        }
        // Сицилия — только морем / конвоями!
        if a == 182 || b == 182 {
            return true;
        }
        let (lon1, lat1) = (self.provinces[a].lon, self.provinces[a].lat);
        let (lon2, lat2) = (self.provinces[b].lon, self.provinces[b].lat);
        let mut dlon = (lon1 - lon2).abs();
        if dlon > 180.0 {
            dlon = 360.0 - dlon;
        }
        let dlat = (lat1 - lat2).abs();
        const SEA_STRAITS: [(usize, usize); 71] = [
            (1, 356), (13, 134), (17, 423), (48, 70), (53, 130), (65, 70), (71, 72), (72, 79),
            (130, 146), (130, 147), (130, 158), (131, 145), (132, 136), (134, 135), (134, 197),
            (144, 252), (155, 256), (181, 205), (182, 210), (182, 258),
            (209, 307), (210, 307), (262, 370), (263, 317), (284, 318), (285, 318), (288, 318),
            (298, 305), (299, 306), (354, 401), (354, 402), (354, 403), (370, 371),
            (373, 410), (373, 414), (393, 400), (393, 408), (397, 408), (397, 414),
            (398, 407), (399, 407), (400, 407), (400, 408), (401, 402), (402, 403), (404, 423),
            (406, 407), (408, 414), (408, 423), (409, 414), (409, 416), (409, 417), (409, 421),
            (411, 412), (413, 415), (413, 416), (413, 417), (413, 424), (416, 417), (417, 418),
            (418, 428), (419, 420), (419, 421), (419, 428), (420, 421), (420, 422), (421, 423),
            (422, 433), (431, 432), (431, 433), (431, 434),
        ];
        dlon > 16.0 || dlat > 14.0 || SEA_STRAITS.contains(&pair)
    }

    pub fn queue_ship_template(&mut self, cid: usize, tpl_idx: usize) -> bool {
        if self.country_dockyards(cid) == 0 {
            self.push_log("Нет военных верфей! Постройте верфь в прибрежном регионе.".to_string());
            return false;
        }
        if tpl_idx >= self.countries[cid].ship_templates.len() {
            return false;
        }
        let (hull, cost, name) = {
            let t = &self.countries[cid].ship_templates[tpl_idx];
            (t.hull, t.cost, t.name.clone())
        };
        if let Some(existing) = self.countries[cid]
            .naval_queue
            .iter_mut()
            .find(|o| o.template_idx == tpl_idx)
        {
            existing.count += 1;
            let cnt = existing.count;
            self.push_log(format!("Верфи: заложен {} (всего x{})", name, cnt));
            return true;
        }
        if self.countries[cid].naval_queue.len() >= 8 {
            return false;
        }
        self.countries[cid].naval_queue.push(NavalOrder {
            kind: hull,
            template_idx: tpl_idx,
            count: 1,
            progress: 0.0,
            cost,
        });
        self.push_log(format!("Верфи: заложен {}", name));
        true
    }

    pub fn cancel_ship(&mut self, cid: usize, idx: usize) {
        if idx < self.countries[cid].naval_queue.len() {
            self.countries[cid].naval_queue.remove(idx);
        }
    }

    pub fn set_fleet_mission(&mut self, cid: usize, fleet_idx: usize, mission: NavalMission) {
        let info = if let Some(f) = self.fleets.iter_mut().filter(|f| f.owner == cid).nth(fleet_idx) {
            f.mission = mission;
            Some((f.name.clone(), f.sea_zone))
        } else {
            None
        };
        if let Some((nm, z)) = info {
            self.push_log(format!(
                "ВМФ: «{}» -> миссия {} ({})",
                nm,
                mission.label(),
                sea_zone_short(z)
            ));
        }
    }

    pub fn set_fleet_sea_zone(&mut self, cid: usize, fleet_idx: usize, zone: u8) {
        let z = zone.min((SEA_ZONE_COUNT - 1) as u8);
        let info = if let Some(f) = self.fleets.iter_mut().filter(|f| f.owner == cid).nth(fleet_idx) {
            f.sea_zone = z;
            if f.mission == NavalMission::HoldInPort {
                f.mission = NavalMission::Patrol;
            }
            Some((f.name.clone(), f.mission))
        } else {
            None
        };
        if let Some((nm, m)) = info {
            self.push_log(format!(
                "ВМФ: «{}» направлена в {} ({})",
                nm,
                sea_zone_name(z),
                m.label()
            ));
        }
    }

    pub fn rebase_fleet(&mut self, cid: usize, fleet_idx: usize, port_pid: usize) -> bool {
        if port_pid >= self.provinces.len()
            || !self.provinces[port_pid].coastal
            || !self.is_friendly_territory(cid, port_pid)
        {
            self.push_log("Перебазировать флот можно только в дружественный прибрежный порт!".to_string());
            return false;
        }
        let z = province_sea_zone(self.provinces[port_pid].lon, self.provinces[port_pid].lat);
        let info = if let Some(f) = self.fleets.iter_mut().filter(|f| f.owner == cid).nth(fleet_idx) {
            f.port_province = port_pid;
            f.sea_zone = z;
            Some(f.name.clone())
        } else {
            None
        };
        if let Some(nm) = info {
            self.push_log(format!(
                "ВМФ: «{}» перебазирована в {} ({})",
                nm,
                self.provinces[port_pid].name,
                sea_zone_short(z)
            ));
            true
        } else {
            false
        }
    }

    pub fn split_fleet(&mut self, cid: usize, fleet_idx: usize) -> bool {
        let count_mine = self.fleets.iter().filter(|f| f.owner == cid).count();
        if count_mine >= 6 {
            self.push_log("Максимум 6 эскадр у державы!".to_string());
            return false;
        }
        let mut real_idx = None;
        let mut seen = 0usize;
        for (i, f) in self.fleets.iter().enumerate() {
            if f.owner == cid {
                if seen == fleet_idx {
                    real_idx = Some(i);
                    break;
                }
                seen += 1;
            }
        }
        let Some(ri) = real_idx else { return false; };
        if self.fleets[ri].total_ships() < 2 {
            self.push_log("Для разделения в эскадре нужно хотя бы 2 корабля!".to_string());
            return false;
        }
        let (dd2, ca2, bb2, port, z, nm) = {
            let f = &mut self.fleets[ri];
            let mut d2 = f.destroyers / 2;
            let mut c2 = f.cruisers / 2;
            let mut b2 = f.battleships / 2;
            if d2 + c2 + b2 == 0 {
                if f.destroyers > 0 { d2 = 1; } else if f.cruisers > 0 { c2 = 1; } else { b2 = 1; }
            }
            f.destroyers -= d2;
            f.cruisers -= c2;
            f.battleships -= b2;
            (d2, c2, b2, f.port_province, f.sea_zone, format!("{}-я эскадра", count_mine + 1))
        };
        let dmg = self.fleets[ri].damage;
        self.fleets.push(Fleet {
            owner: cid,
            name: nm.clone(),
            port_province: port,
            sea_zone: z,
            mission: NavalMission::Patrol,
            destroyers: dd2,
            cruisers: ca2,
            battleships: bb2,
            damage: dmg,
        });
        self.push_log(format!("ВМФ: выделена новая «{}» ({} ЭСМ, {} КР, {} ЛК)", nm, dd2, ca2, bb2));
        true
    }

    pub fn merge_fleets_in_port(&mut self, cid: usize, fleet_idx: usize) -> bool {
        let mut real_idx = None;
        let mut seen = 0usize;
        for (i, f) in self.fleets.iter().enumerate() {
            if f.owner == cid {
                if seen == fleet_idx {
                    real_idx = Some(i);
                    break;
                }
                seen += 1;
            }
        }
        let Some(ri) = real_idx else { return false; };
        let port = self.fleets[ri].port_province;
        let mut merged_dd = 0u32;
        let mut merged_ca = 0u32;
        let mut merged_bb = 0u32;
        let mut merged_cnt = 0usize;
        for (i, f) in self.fleets.iter_mut().enumerate() {
            if i != ri && f.owner == cid && f.port_province == port {
                merged_dd += f.destroyers;
                merged_ca += f.cruisers;
                merged_bb += f.battleships;
                f.destroyers = 0;
                f.cruisers = 0;
                f.battleships = 0;
                merged_cnt += 1;
            }
        }
        if merged_cnt == 0 {
            self.push_log("В этом порту нет других ваших эскадр для объединения.".to_string());
            return false;
        }
        self.fleets[ri].destroyers += merged_dd;
        self.fleets[ri].cruisers += merged_ca;
        self.fleets[ri].battleships += merged_bb;
        let nm = self.fleets[ri].name.clone();
        self.fleets.retain(|f| f.total_ships() > 0);
        self.push_log(format!("ВМФ: {} эскадр. в порту объединены в «{}».", merged_cnt, nm));
        true
    }

    pub fn sea_zone_supremacy_pair(&self, cid: usize, zone: u8) -> (f32, f32) {
        let mut my = 0.0f32;
        let mut en = 0.0f32;
        for f in &self.fleets {
            if f.sea_zone != zone || f.mission == NavalMission::HoldInPort {
                continue;
            }
            let pwr = f.effective_supremacy(
                &self.countries[f.owner].ship_templates,
                self.countries[f.owner].research.naval_power_mult(),
            );
            if f.owner == cid || self.are_allies(cid, f.owner) || self.are_same_imperial_bloc(cid, f.owner) {
                my += pwr;
            } else if self.is_at_war(cid, f.owner) {
                en += pwr;
            }
        }
        (my, en)
    }

    pub fn sea_zone_supremacy_pct(&self, cid: usize, zone: u8) -> u32 {
        let (my, en) = self.sea_zone_supremacy_pair(cid, zone);
        if my + en < 0.1 {
            0
        } else if en < 0.1 {
            100
        } else {
            ((my / (my + en)) * 100.0).clamp(0.0, 100.0).round() as u32
        }
    }

    pub fn country_naval_supremacy(&self, cid: usize) -> f32 {
        let tpls = &self.countries[cid].ship_templates;
        let nav_m = self.countries[cid].research.naval_power_mult();
        self.fleets
            .iter()
            .filter(|f| f.owner == cid && f.mission != NavalMission::HoldInPort)
            .map(|f| f.effective_supremacy(tpls, nav_m))
            .sum::<f32>()
    }

    pub fn create_air_template(&mut self, cid: usize, frame: AirframeKind) -> Option<usize> {
        let len = self.countries[cid].air_templates.len();
        if len >= 6 {
            self.push_log("Максимум 6 проектов самолётов!".to_string());
            return None;
        }
        if self.countries[cid].army_xp < 10.0 {
            self.push_log("Нужно 10 опыта для нового проекта самолёта!".to_string());
            return None;
        }
        let name = format!("{} проект {}", frame.label(), len + 1);
        let tpl = AirTemplate::new(
            &name,
            frame,
            match frame {
                AirframeKind::Biplane => AirWeapon::TwinMg,
                AirframeKind::HeavyPlane => AirWeapon::LightBombs,
                AirframeKind::Zeppelin => AirWeapon::HeavyBombs,
            },
            AirEngine::Inline150,
            AirDefense::Canvas,
        );
        self.countries[cid].army_xp -= 10.0;
        self.countries[cid].air_templates.push(tpl);
        self.push_log(format!("Создан проект самолёта: {}", name));
        Some(len)
    }

    pub fn cycle_air_module(&mut self, cid: usize, tpl_idx: usize, slot: u8) -> bool {
        if tpl_idx >= self.countries[cid].air_templates.len() {
            return false;
        }
        if self.countries[cid].army_xp < 5.0 {
            self.push_log("Нужно 5 опыта для модернизации самолёта!".to_string());
            return false;
        }
        let changed = {
            let c = &mut self.countries[cid];
            let res = c.research.clone();
            let t = &mut c.air_templates[tpl_idx];
            let mut ch = false;
            match slot {
                0 => {
                    t.frame = t.frame.next();
                    ch = true;
                }
                1 => {
                    let start = t.weapon;
                    let mut nxt = t.weapon.next();
                    for _ in 0..4 {
                        if res.is_air_weapon_unlocked(nxt) {
                            if nxt != start {
                                t.weapon = nxt;
                                ch = true;
                            }
                            break;
                        }
                        nxt = nxt.next();
                    }
                }
                2 => {
                    let start = t.engine;
                    let mut nxt = t.engine.next();
                    for _ in 0..3 {
                        if res.is_air_engine_unlocked(nxt) {
                            if nxt != start {
                                t.engine = nxt;
                                ch = true;
                            }
                            break;
                        }
                        nxt = nxt.next();
                    }
                }
                _ => {
                    let start = t.defense;
                    let mut nxt = t.defense.next();
                    for _ in 0..4 {
                        if res.is_air_defense_unlocked(nxt) {
                            if nxt != start {
                                t.defense = nxt;
                                ch = true;
                            }
                            break;
                        }
                        nxt = nxt.next();
                    }
                }
            }
            if ch {
                c.army_xp -= 5.0;
                t.recompute();
            }
            ch
        };
        if !changed {
            self.push_log("Нет других изученных модулей! Исследуйте: АВИА -> МОДУЛИ.".to_string());
            return false;
        }
        true
    }

    pub fn deploy_air_wing_template(&mut self, cid: usize, pid: usize, tpl_idx: usize) -> bool {
        if self.provinces[pid].owner != cid {
            self.push_log("Авиазвено можно разместить только в своём регионе!".to_string());
            return false;
        }
        if self.provinces[pid].airbase == 0 {
            self.push_log(format!("{}: сначала постройте аэродром!", self.provinces[pid].name));
            return false;
        }
        let wings_here = self.air_wings.iter().filter(|w| w.province == pid).count() as u8;
        if wings_here >= self.provinces[pid].airbase {
            self.push_log(format!("{}: лимит аэродрома ({} зв.)", self.provinces[pid].name, self.provinces[pid].airbase));
            return false;
        }
        let idx = tpl_idx.min(self.countries[cid].air_templates.len().saturating_sub(1));
        let (need_p, tname, default_mission) = {
            let t = &self.countries[cid].air_templates[idx];
            let m = if t.ground_attack > t.air_attack {
                AirMission::CloseAirSupport
            } else {
                AirMission::AirSuperiority
            };
            (t.cost_planes, t.name.clone(), m)
        };
        if self.countries[cid].planes < need_p || self.countries[cid].manpower < 1.0 {
            self.push_log(format!("Нужно: {:.0} аэропланов и 1к люд.", need_p));
            return false;
        }
        self.countries[cid].planes -= need_p;
        self.countries[cid].manpower -= 1.0;
        self.air_wings.push(AirWing {
            owner: cid,
            province: pid,
            mission: default_mission,
            template_idx: idx,
        });
        let pname = self.provinces[pid].name;
        self.push_log(format!("Развёрнуто звено «{}» ({:.0} сам.): {}", tname, need_p, pname));
        true
    }

    pub fn cycle_air_mission(&mut self, cid: usize, wing_idx: usize) {
        if let Some(w) = self.air_wings.iter_mut().filter(|w| w.owner == cid).nth(wing_idx) {
            w.mission = match w.mission {
                AirMission::AirSuperiority => AirMission::CloseAirSupport,
                AirMission::CloseAirSupport => AirMission::Standby,
                AirMission::Standby => AirMission::AirSuperiority,
            };
        }
    }

    pub fn rebase_air_wing(&mut self, cid: usize, wing_idx: usize, target_pid: usize) -> bool {
        if self.provinces[target_pid].owner != cid || self.provinces[target_pid].airbase == 0 {
            self.push_log("Выберите свой регион с аэродромом!".to_string());
            return false;
        }
        let wings_here = self.air_wings.iter().filter(|w| w.province == target_pid).count() as u8;
        if wings_here >= self.provinces[target_pid].airbase {
            self.push_log("На целевом аэродроме нет свободных ангаров!".to_string());
            return false;
        }
        if let Some(w) = self.air_wings.iter_mut().filter(|w| w.owner == cid).nth(wing_idx) {
            w.province = target_pid;
            self.push_log(format!("Авиазвено перебазировано: {}", self.provinces[target_pid].name));
            return true;
        }
        false
    }

    pub fn air_support_for_province(&self, owner: usize, pid: usize) -> (f32, f32) {
        let mut cas = 0.0f32;
        let mut sup = 0.0f32;
        let (air_a_m, air_g_m) = {
            let r = &self.countries[owner].research;
            (r.air_attack_mult(), r.air_ground_attack_mult())
        };
        let tpls = &self.countries[owner].air_templates;
        for w in &self.air_wings {
            if w.owner != owner || w.mission == AirMission::Standby {
                continue;
            }
            let tpl = tpls.get(w.template_idx).or_else(|| tpls.first());
            let range = tpl.map(|t| t.range).unwrap_or(1);
            let mut in_range = w.province == pid || self.provinces[w.province].neighbors.contains(&pid);
            if !in_range && range >= 2 {
                in_range = self.provinces[w.province]
                    .neighbors
                    .iter()
                    .any(|&mid| self.provinces[mid].neighbors.contains(&pid));
            }
            if in_range {
                let (ga, aa) = tpl.map(|t| (t.ground_attack, t.air_attack)).unwrap_or((10.0, 10.0));
                match w.mission {
                    AirMission::CloseAirSupport => cas += (0.06 + ga * 0.008).min(0.26),
                    AirMission::AirSuperiority => sup += (0.05 + aa * 0.006).min(0.20),
                    AirMission::Standby => {}
                }
            }
        }
        ((cas * air_g_m).min(0.65), (sup * air_a_m).min(0.48))
    }

    pub fn is_at_war(&self, a: usize, b: usize) -> bool {
        if a == b {
            return false;
        }
        if a < self.war_masks.len() && b < 128 {
            (self.war_masks[a] & (1u128 << b)) != 0
        } else if b < self.war_masks.len() && a < 128 {
            (self.war_masks[b] & (1u128 << a)) != 0
        } else {
            self.wars.iter().any(|&(x, y)| (x == a && y == b) || (x == b && y == a))
        }
    }

    pub fn country_alliance(&self, cid: usize) -> Option<usize> {
        self.alliances.iter().position(|al| al.members.contains(&cid))
    }

    pub fn are_allies(&self, a: usize, b: usize) -> bool {
        if a == b {
            return false;
        }
        match (self.country_alliance(a), self.country_alliance(b)) {
            (Some(ia), Some(ib)) => ia == ib,
            _ => false,
        }
    }

    pub fn has_nap(&self, a: usize, b: usize) -> bool {
        let p = (a.min(b), a.max(b));
        self.non_aggression.contains(&p)
    }

    pub fn is_guaranteeing(&self, guarantor: usize, target: usize) -> bool {
        self.guarantees.contains(&(guarantor, target))
    }

    pub fn guarantors_of(&self, target: usize) -> Vec<usize> {
        self.guarantees
            .iter()
            .filter(|&&(_, t)| t == target)
            .map(|&(g, _)| g)
            .collect()
    }

    pub fn is_player_or_ally(&self, cid: usize) -> bool {
        cid == self.player_id || self.are_allies(self.player_id, cid)
    }

    fn c_nom(&self, cid: usize) -> String {
        let c = &self.countries[cid];
        country_short_ru(c.tag, c.name)
    }

    fn c_dat(&self, cid: usize) -> String {
        let c = &self.countries[cid];
        country_dat_ru(c.tag, c.name)
    }

    fn c_ins(&self, cid: usize) -> String {
        let c = &self.countries[cid];
        country_ins_ru(c.tag, c.name)
    }

    fn c_gen(&self, cid: usize) -> String {
        let c = &self.countries[cid];
        country_gen_ru(c.tag, c.name)
    }

    fn c_acc(&self, cid: usize) -> String {
        let c = &self.countries[cid];
        country_acc_ru(c.tag, c.name)
    }

    fn c_sfx(&self, cid: usize) -> &'static str {
        country_verb_suffix(self.countries[cid].tag)
    }

    fn c_past(&self, cid: usize, masc: &'static str, fem: &'static str, plur: &'static str) -> &'static str {
        country_past_verb(self.countries[cid].tag, masc, fem, plur)
    }

    pub fn get_relation(&self, a: usize, b: usize) -> i32 {
        if a == b {
            return 100;
        }
        let k = (a.min(b), a.max(b));
        self.relations
            .iter()
            .find(|&&(x, y, _)| x == k.0 && y == k.1)
            .map(|&(_, _, v)| v)
            .unwrap_or(0)
    }

    pub fn set_relation(&mut self, a: usize, b: usize, val: i32) {
        if a == b {
            return;
        }
        let k = (a.min(b), a.max(b));
        let clamped = val.clamp(-100, 100);
        if let Some(entry) = self.relations.iter_mut().find(|(x, y, _)| *x == k.0 && *y == k.1) {
            entry.2 = clamped;
        } else {
            self.relations.push((k.0, k.1, clamped));
        }
    }

    pub fn adjust_relation(&mut self, a: usize, b: usize, delta: i32) {
        let cur = self.get_relation(a, b);
        self.set_relation(a, b, cur + delta);
    }

    pub fn is_improving_relations(&self, actor: usize, target: usize) -> bool {
        self.improving_relations.contains(&(actor, target))
    }

    pub fn toggle_improve_relations(&mut self, actor: usize, target: usize) -> bool {
        if actor == target {
            return false;
        }
        if self.is_improving_relations(actor, target) {
            self.improving_relations.retain(|&p| p != (actor, target));
            self.push_log(format!(
                "Улучшение отношений с {} прекращено.",
                self.c_ins(target)
            ));
            return true;
        }
        if self.is_at_war(actor, target) {
            self.push_log("Нельзя улучшать отношения во время войны!".to_string());
            return false;
        }
        if self.get_relation(actor, target) >= 100 {
            self.push_log("Отношения уже на максимуме (+100).".to_string());
            return false;
        }
        if self.countries[actor].pp < 10.0 {
            self.push_log("Нужно 10 ПВ для улучшения отношений!".to_string());
            return false;
        }
        self.countries[actor].pp -= 10.0;
        self.improving_relations.push((actor, target));
        self.adjust_relation(actor, target, 5);
        self.push_log(format!(
            "Начато улучшение отношений с {} (+2/д, сейчас {:+}).",
            self.c_ins(target),
            self.get_relation(actor, target)
        ));
        true
    }

    pub fn get_justification(&self, actor: usize, target: usize) -> Option<&WarGoalJustification> {
        self.justifications.iter().find(|j| j.actor == actor && j.target == target)
    }

    pub fn has_war_goal(&self, actor: usize, target: usize) -> bool {
        self.war_goals.iter().any(|&(a, t, _)| a == actor && t == target)
    }

    pub fn war_goal_days_left(&self, actor: usize, target: usize) -> Option<u32> {
        self.war_goals
            .iter()
            .find(|&&(a, t, _)| a == actor && t == target)
            .map(|&(_, _, d)| d)
    }

    pub fn justification_days_cost(&self, actor: usize, target: usize) -> u32 {
        let rel = self.get_relation(actor, target);
        (45 + rel / 5).clamp(30, 65) as u32
    }

    pub fn start_war_goal(&mut self, actor: usize, target: usize) -> bool {
        if actor == target {
            return false;
        }
        if self.is_at_war(actor, target) {
            self.push_log("Вы уже находитесь в состоянии войны!".to_string());
            return false;
        }
        if self.are_same_imperial_bloc(actor, target) {
            self.push_log("Нельзя оправдать войну внутри своей империи!".to_string());
            return false;
        }
        if self.are_allies(actor, target) {
            self.push_log("Нельзя оправдать войну против союзника по альянсу!".to_string());
            return false;
        }
        if self.has_nap(actor, target) {
            self.push_log("Действует пакт о ненападении! Сначала расторгните его.".to_string());
            return false;
        }
        if self.get_justification(actor, target).is_some() {
            self.push_log("Оправдание цели войны уже идёт!".to_string());
            return false;
        }
        if self.has_war_goal(actor, target) {
            self.push_log("Цель войны уже готова — можно объявлять войну!".to_string());
            return false;
        }
        if self.countries[actor].pp < 30.0 {
            self.push_log("Нужно 30 ПВ для оправдания цели войны!".to_string());
            return false;
        }
        self.countries[actor].pp -= 30.0;
        let days_total = self.justification_days_cost(actor, target);
        self.justifications.push(WarGoalJustification {
            actor,
            target,
            days_done: 0,
            days_total,
        });
        self.improving_relations.retain(|&p| p != (actor, target));
        self.adjust_relation(actor, target, -35);
        if let Some(ia) = self.country_alliance(target) {
            let allies: Vec<usize> = self.alliances[ia]
                .members
                .iter()
                .copied()
                .filter(|&m| m != target && m != actor)
                .collect();
            for m in allies {
                self.adjust_relation(actor, m, -15);
            }
        }
        for g in self.guarantors_of(target) {
            if g != actor {
                self.adjust_relation(actor, g, -20);
            }
        }
        let body = format!(
            "{} {} оправдание цели войны против {} ({} дн.).",
            self.c_nom(actor),
            self.c_past(actor, "начал", "начала", "начали"),
            self.c_gen(target),
            days_total
        );
        self.push_log(body.clone());
        self.push_diplo_notice(DiploNoticeKind::WarGoal, actor, Some(target), "ОПРАВДАНИЕ ВОЙНЫ", body);
        true
    }

    pub fn cancel_war_goal(&mut self, actor: usize, target: usize) -> bool {
        let before = self.justifications.len();
        self.justifications.retain(|j| !(j.actor == actor && j.target == target));
        if self.justifications.len() < before {
            self.push_log(format!("Оправдание цели войны против {} отменено.", self.c_gen(target)));
            return true;
        }
        false
    }

    pub fn daily_manpower_gain(&self, cid: usize) -> f32 {
        let eff_mp_base = self.econ_cache.get(cid).map(|e| e.mp_base).unwrap_or(0.0);
        let mp_m = self.countries[cid].conscription_law.manpower_mult();
        let med_m = self.countries[cid].research.manpower_growth_mult();
        // Исправлено: было 0.16 (~+1.5M за 1.5 мес. у АВВ); теперь реалистичные ~12K–23K/мес
        eff_mp_base * 0.005 * mp_m * med_m
    }

    pub fn push_diplo_notice(
        &mut self,
        kind: DiploNoticeKind,
        actor: usize,
        target: Option<usize>,
        title: &'static str,
        body: String,
    ) {
        // Показываем уведомление ТОЛЬКО если затронута наша страна или наш союзник!
        let relevant = self.is_player_or_ally(actor)
            || target.map(|t| self.is_player_or_ally(t)).unwrap_or(false);
        if !relevant {
            return;
        }
        let id = self.next_notice_id;
        self.next_notice_id += 1;
        let date_str = format!("{:04}-{:02}-{:02}", self.year, self.month, self.day);
        self.diplo_notices.push(DiploNotice {
            id,
            kind,
            actor,
            target,
            title,
            body,
            time_left: 16.0,
            max_time: 16.0,
            date_str,
        });
        while self.diplo_notices.len() > 4 {
            self.diplo_notices.remove(0);
        }
    }

    pub fn update_diplo_notices(&mut self, dt: f32) {
        for n in &mut self.diplo_notices {
            n.time_left -= dt;
        }
        self.diplo_notices.retain(|n| n.time_left > 0.0);
    }

    pub fn dismiss_diplo_notice(&mut self, id: u32) {
        self.diplo_notices.retain(|n| n.id != id);
    }

    pub fn get_war_score(&self, earner: usize, enemy: usize) -> f32 {
        self.war_scores
            .iter()
            .find(|&&(e, en, _)| e == earner && en == enemy)
            .map(|&(_, _, pts)| pts)
            .unwrap_or(0.0)
    }

    pub fn add_war_score(&mut self, earner: usize, enemy: usize, pts: f32) {
        if pts <= 0.0 || earner == enemy {
            return;
        }
        if let Some(entry) = self
            .war_scores
            .iter_mut()
            .find(|(e, en, _)| *e == earner && *en == enemy)
        {
            entry.2 = (entry.2 + pts).min(9999.0);
        } else {
            self.war_scores.push((earner, enemy, pts.min(9999.0)));
        }
    }

    pub fn total_side_war_score(&self, leader: usize, enemy: usize) -> f32 {
        let mut total = self.get_war_score(leader, enemy);
        if let Some(ia) = self.country_alliance(leader) {
            for &m in &self.alliances[ia].members {
                if m != leader && self.is_at_war(m, enemy) {
                    total += self.get_war_score(m, enemy);
                }
            }
        }
        total
    }

    pub fn province_war_cost(&self, pid: usize, demander: usize) -> f32 {
        let p = &self.provinces[pid];
        let mut cost = 10.0
            + p.total_slots() as f32 * 4.0
            + (p.civ_factories + p.mil_factories + p.dockyards) as f32 * 2.0;
        let occupied_by_side = self.war_occupations.iter().any(|&(opid, _, occ)| {
            opid == pid && (occ == demander || self.are_allies(demander, occ))
        });
        if occupied_by_side {
            cost *= 0.70;
        }
        if p.is_core(demander) {
            cost *= 0.75;
        }
        cost.round().max(5.0)
    }

    pub fn peace_candidates(&self, pc: &PeaceConference) -> Vec<(usize, bool)> {
        let mut res: Vec<(usize, bool)> = Vec::new();
        for &(opid, orig, occ) in &self.war_occupations {
            let allowed_occ = occ == pc.winner || (pc.auto_capitulated && pc.allies.contains(&occ));
            if orig == pc.loser && allowed_occ {
                if !res.iter().any(|&(id, _)| id == opid) {
                    res.push((opid, true));
                }
            }
        }
        if pc.auto_capitulated {
            for (pid, p) in self.provinces.iter().enumerate() {
                if p.owner == pc.loser && !res.iter().any(|&(id, _)| id == pid) {
                    res.push((pid, false));
                }
            }
        }
        res.sort_by(|&(a, ao), &(b, bo)| {
            bo.cmp(&ao)
                .then_with(|| {
                    let ca = self.province_war_cost(a, pc.winner) as i32;
                    let cb = self.province_war_cost(b, pc.winner) as i32;
                    ca.cmp(&cb)
                })
                .then_with(|| self.provinces[a].name.cmp(self.provinces[b].name))
        });
        res
    }

    pub fn peace_spent_points(&self, pc: &PeaceConference) -> f32 {
        pc.claims
            .iter()
            .map(|&(pid, recip)| self.province_war_cost(pid, recip))
            .sum()
    }

    pub fn open_peace_conference(&mut self, winner: usize, loser: usize, auto_capitulated: bool) -> bool {
        if winner == loser {
            return false;
        }
        if !auto_capitulated && !self.is_at_war(winner, loser) {
            return false;
        }
        let mut allies = Vec::new();
        if auto_capitulated {
            if let Some(ia) = self.country_alliance(winner) {
                for &m in &self.alliances[ia].members {
                    if m != winner && m != loser && self.is_at_war(m, loser) {
                        allies.push(m);
                    }
                }
            }
        }
        let owned_now = self.provinces.iter().filter(|p| p.owner == loser).count();
        let occ_from_loser = self
            .war_occupations
            .iter()
            .filter(|&&(_, orig, _)| orig == loser)
            .count();
        let prewar = owned_now + occ_from_loser;

        let mut points_total = if auto_capitulated {
            self.total_side_war_score(winner, loser).round()
        } else {
            self.get_war_score(winner, loser).round()
        };
        if auto_capitulated {
            let bonus = 40.0 + (prewar as f32) * 12.0;
            points_total = (points_total + bonus).round();
        }

        // При капитуляции предварительно выделяем только лично захваченные победителем регионы в пределах очков
        let mut claims = Vec::new();
        if auto_capitulated {
            let mut rem = points_total;
            let occ_list: Vec<usize> = self
                .war_occupations
                .iter()
                .filter(|&&(_, orig, occ)| orig == loser && occ == winner)
                .map(|&(pid, _, _)| pid)
                .collect();
            for pid in occ_list {
                let cost = self.province_war_cost(pid, winner);
                if cost <= rem {
                    claims.push((pid, winner));
                    rem -= cost;
                }
            }
        }

        self.peace_conf = Some(PeaceConference {
            winner,
            loser,
            points_total,
            claims,
            recipient: winner,
            allies,
            auto_capitulated,
            scroll: 0,
        });
        if auto_capitulated {
            let body = format!(
                "{} капитулировал{}! Открыта мирная конференция ({:.0} очк. завоевания).",
                self.c_nom(loser),
                self.c_sfx(loser),
                points_total
            );
            self.push_log(body.clone());
            self.push_diplo_notice(
                DiploNoticeKind::PeaceConference,
                winner,
                Some(loser),
                "КАПИТУЛЯЦИЯ",
                body,
            );
        }
        true
    }

    pub fn peace_toggle_claim(&mut self, pid: usize) -> bool {
        let Some(pc_snap) = self.peace_conf.clone() else {
            return false;
        };
        let winner = pc_snap.winner;
        let loser = pc_snap.loser;
        let recipient = pc_snap.recipient;
        let total = pc_snap.points_total;

        let is_occ = self.war_occupations.iter().any(|&(opid, orig, occ)| {
            opid == pid
                && orig == loser
                && (occ == winner || (pc_snap.auto_capitulated && pc_snap.allies.contains(&occ)))
        });
        let is_valid = if pc_snap.auto_capitulated {
            is_occ || self.provinces[pid].owner == loser
        } else {
            is_occ
        };
        if !is_valid {
            if !pc_snap.auto_capitulated && self.provinces[pid].owner == loser {
                self.push_log("При частичном мире можно забрать только захваченные регионы!".to_string());
            }
            return false;
        }

        if let Some(pos) = pc_snap.claims.iter().position(|&(cp, _)| cp == pid) {
            if let Some(pc) = self.peace_conf.as_mut() {
                pc.claims.remove(pos);
            }
            return true;
        }

        let spent = self.peace_spent_points(&pc_snap);
        let cost = self.province_war_cost(pid, recipient);
        if spent + cost > total + 0.01 {
            self.push_log(format!(
                "Не хватает очков завоевания! Нужно {:.0}, осталось {:.0}.",
                cost,
                (total - spent).max(0.0)
            ));
            return false;
        }

        if let Some(pc) = self.peace_conf.as_mut() {
            pc.claims.push((pid, recipient));
        }
        true
    }

    pub fn peace_claim_all_occupied(&mut self) {
        let Some(pc_snap) = self.peace_conf.clone() else {
            return;
        };
        let mut rem = pc_snap.points_total - self.peace_spent_points(&pc_snap);
        let cands = self.peace_candidates(&pc_snap);
        let mut new_claims = pc_snap.claims.clone();
        for (pid, is_occ) in cands {
            if !is_occ || new_claims.iter().any(|&(cp, _)| cp == pid) {
                continue;
            }
            let recip = self
                .war_occupations
                .iter()
                .find(|&&(opid, orig, occ)| {
                    opid == pid
                        && orig == pc_snap.loser
                        && (occ == pc_snap.winner || (pc_snap.auto_capitulated && pc_snap.allies.contains(&occ)))
                })
                .map(|&(_, _, occ)| occ)
                .unwrap_or(pc_snap.winner);
            let cost = self.province_war_cost(pid, recip);
            if cost <= rem + 0.01 {
                new_claims.push((pid, recip));
                rem -= cost;
            }
        }
        if let Some(pc) = self.peace_conf.as_mut() {
            pc.claims = new_claims;
        }
    }

    pub fn peace_clear_claims(&mut self) {
        if let Some(pc) = self.peace_conf.as_mut() {
            pc.claims.clear();
        }
    }

    pub fn peace_set_recipient(&mut self, recip: usize) {
        if let Some(pc) = self.peace_conf.as_mut() {
            if recip == pc.winner || pc.allies.contains(&recip) {
                pc.recipient = recip;
            }
        }
    }

    fn nearest_owned_province(&self, owner: usize, from_pid: usize) -> Option<usize> {
        let (flon, flat) = if from_pid < self.provinces.len() {
            (self.provinces[from_pid].lon, self.provinces[from_pid].lat)
        } else {
            (0.0, 0.0)
        };
        self.provinces
            .iter()
            .enumerate()
            .filter(|(_, p)| p.owner == owner)
            .min_by(|(_, a), (_, b)| {
                let da = Self::geo_dist_sq(a.lon, a.lat, flon, flat);
                let db = Self::geo_dist_sq(b.lon, b.lat, flon, flat);
                da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|(i, _)| i)
    }

    fn clean_province_loss_assets(&mut self, pid: usize, old_owner: usize) {
        self.countries[old_owner].build_queue.retain(|b| b.province != pid);
        self.countries[old_owner].train_queue.retain(|t| t.deploy_province != pid);
        self.air_wings.retain(|w| w.province != pid);
        let fallback_port = self
            .provinces
            .iter()
            .enumerate()
            .find(|&(i, p)| i != pid && p.owner == old_owner && p.coastal)
            .map(|(i, _)| i);
        for f in &mut self.fleets {
            if f.owner == old_owner && f.port_province == pid {
                if let Some(fp) = fallback_port {
                    f.port_province = fp;
                } else {
                    f.destroyers = 0;
                    f.cruisers = 0;
                    f.battleships = 0;
                }
            }
        }
        self.fleets.retain(|f| f.total_ships() > 0);
        self.clamp_prod_lines(old_owner);
    }

    fn bounce_foreign_divisions(&mut self, pid: usize, allowed_owner: usize) {
        let mut moves: Vec<(usize, Option<usize>)> = Vec::new();
        for (i, d) in self.divisions.iter().enumerate() {
            if d.province == pid && d.owner != allowed_owner && !self.are_allies(d.owner, allowed_owner) && !self.are_same_imperial_bloc(d.owner, allowed_owner) {
                moves.push((i, self.nearest_owned_province(d.owner, pid)));
            }
        }
        for (di, target_opt) in moves {
            if let Some(tp) = target_opt {
                self.divisions[di].province = tp;
                self.divisions[di].moving_to = None;
                self.divisions[di].move_path.clear();
                self.divisions[di].move_progress = 0.0;
                self.divisions[di].entrench = 0.0;
            } else {
                self.divisions[di].hp = 0.0;
            }
        }
        self.divisions.retain(|d| d.hp > 1.0);
    }

    fn erase_annexed_country(&mut self, cid: usize) {
        self.divisions.retain(|d| d.owner != cid);
        self.armies.retain(|a| a.owner != cid);
        self.marshals.retain(|m| m.owner != cid);
        self.fleets.retain(|f| f.owner != cid);
        self.air_wings.retain(|w| w.owner != cid);
        self.countries[cid].build_queue.clear();
        self.countries[cid].train_queue.clear();
        self.countries[cid].naval_queue.clear();
        self.wars.retain(|&(a, b)| a != cid && b != cid);
        self.war_scores.retain(|&(e, en, _)| e != cid && en != cid);
        self.non_aggression.retain(|&(a, b)| a != cid && b != cid);
        self.guarantees.retain(|&(g, t)| g != cid && t != cid);
        self.relations.retain(|&(a, b, _)| a != cid && b != cid);
        self.improving_relations.retain(|&(a, b)| a != cid && b != cid);
        self.justifications.retain(|j| j.actor != cid && j.target != cid);
        self.war_goals.retain(|&(a, t, _)| a != cid && t != cid);
        self.war_occupations.retain(|&(_, orig, occ)| orig != cid && occ != cid);
        for al in &mut self.alliances {
            al.members.retain(|&m| m != cid);
            if al.leader == cid && !al.members.is_empty() {
                al.leader = al.members[0];
            }
        }
        self.alliances.retain(|al| al.members.len() >= 2);
        self.map_dirty = true;
        self.rebuild_war_masks();
        self.rebuild_econ_cache();
        self.supply_dirty = true;
    }

    fn stop_plans_against(&mut self, a: usize, b: usize) {
        for army in &mut self.armies {
            if (army.owner == a && army.frontline_enemy == Some(b))
                || (army.owner == b && army.frontline_enemy == Some(a))
            {
                army.execute_plan = false;
            }
        }
        for fm in &mut self.marshals {
            if (fm.owner == a && fm.frontline_enemy == Some(b))
                || (fm.owner == b && fm.frontline_enemy == Some(a))
            {
                fm.execute_plan = false;
            }
        }
        for d in &mut self.divisions {
            if let Some(mt) = d.moving_to {
                let to_own = self.provinces[mt].owner;
                if (d.owner == a && to_own == b) || (d.owner == b && to_own == a) {
                    d.moving_to = None;
                    d.move_path.clear();
                    d.move_progress = 0.0;
                }
            }
        }
    }

    pub fn confirm_peace_conference(&mut self) -> bool {
        let Some(pc) = self.peace_conf.take() else {
            return false;
        };
        let mut winning_side = vec![pc.winner];
        for &a in &pc.allies {
            if !winning_side.contains(&a) {
                winning_side.push(a);
            }
        }
        let cands = self.peace_candidates(&pc);
        let mut flipped_pids: Vec<(usize, usize)> = Vec::new();
        let mut annexed_count = 0usize;

        // 1. Сначала применяем все переходы территорий (claimed -> recipient, unclaimed occupied -> loser)
        for (pid, _) in cands {
            let old_owner = self.provinces[pid].owner;
            if let Some(&(_, recip)) = pc.claims.iter().find(|&&(cp, _)| cp == pid) {
                annexed_count += 1;
                if old_owner != recip {
                    self.provinces[pid].owner = recip;
                    if self.provinces[pid].is_core(recip) {
                        self.provinces[pid].resistance = 0.0;
                        self.provinces[pid].compliance = 100.0;
                        self.provinces[pid].garrison_fill = 1.0;
                    } else {
                        self.provinces[pid].resistance = 18.0;
                        self.provinces[pid].compliance = 10.0;
                        self.provinces[pid].garrison_fill = 0.0;
                    }
                    self.clean_province_loss_assets(pid, old_owner);
                    flipped_pids.push((pid, recip));
                }
            } else if old_owner != pc.loser {
                self.provinces[pid].owner = pc.loser;
                if self.provinces[pid].is_core(pc.loser) {
                    self.provinces[pid].resistance = 0.0;
                    self.provinces[pid].compliance = 100.0;
                    self.provinces[pid].garrison_fill = 1.0;
                }
                self.clean_province_loss_assets(pid, old_owner);
                flipped_pids.push((pid, pc.loser));
            }
            self.war_occupations.retain(|&(opid, _, _)| opid != pid);
        }

        // Возвращаем также провинции, захваченные проигравшей стороной у победителей
        let loser_occ: Vec<(usize, usize)> = self
            .war_occupations
            .iter()
            .filter(|&&(_, orig, occ)| occ == pc.loser && winning_side.contains(&orig))
            .map(|&(pid, orig, _)| (pid, orig))
            .collect();
        for (pid, orig) in loser_occ {
            let cur_o = self.provinces[pid].owner;
            if cur_o != orig {
                self.provinces[pid].owner = orig;
                if self.provinces[pid].is_core(orig) {
                    self.provinces[pid].resistance = 0.0;
                    self.provinces[pid].compliance = 100.0;
                    self.provinces[pid].garrison_fill = 1.0;
                }
                self.clean_province_loss_assets(pid, cur_o);
                flipped_pids.push((pid, orig));
            }
            self.war_occupations.retain(|&(opid, _, _)| opid != pid);
        }

        // 2. Переносим войска сменивших владельца провинций к ближайшим своим землям
        for (pid, allowed_owner) in flipped_pids {
            self.bounce_foreign_divisions(pid, allowed_owner);
        }

        // 3. Проверяем полную аннексию проигравшей страны
        let loser_left = self.provinces.iter().filter(|p| p.owner == pc.loser).count();
        if loser_left == 0 {
            self.erase_annexed_country(pc.loser);
        }

        // 4. Завершаем войну для всей победившей стороны против проигравшего
        for &w in &winning_side {
            self.wars.retain(|&(x, y)| !((x == w && y == pc.loser) || (x == pc.loser && y == w)));
            self.war_scores.retain(|&(e, en, _)| !((e == w && en == pc.loser) || (e == pc.loser && en == w)));
            self.stop_plans_against(w, pc.loser);
            if self.get_relation(w, pc.loser) < -25 { self.set_relation(w, pc.loser, -25); }
        }

        self.map_dirty = true;
        self.rebuild_war_masks();
        self.rebuild_econ_cache();
        self.recompute_supply();
        self.run_frontlines();

        if annexed_count == 0 {
            let body = format!(
                "{} заключил{} белый мир с {} без аннексий территорий.",
                self.c_nom(pc.winner),
                self.c_sfx(pc.winner),
                self.c_ins(pc.loser)
            );
            self.push_log(body.clone());
            self.push_diplo_notice(DiploNoticeKind::WhitePeace, pc.winner, Some(pc.loser), "БЕЛЫЙ МИР", body);
        } else if loser_left == 0 {
            let body = format!(
                "{} полностью присоединил{} {} по итогам конференции ({} рег.).",
                self.c_nom(pc.winner),
                self.c_sfx(pc.winner),
                self.c_acc(pc.loser),
                annexed_count
            );
            self.push_log(body.clone());
            self.push_diplo_notice(
                DiploNoticeKind::PeaceConference,
                pc.winner,
                Some(pc.loser),
                "КАПИТУЛЯЦИЯ",
                body,
            );
        } else {
            let body = format!(
                "Мирный договор: {} и {} ({} рег. аннексировано).",
                self.c_nom(pc.winner),
                self.c_nom(pc.loser),
                annexed_count
            );
            self.push_log(body.clone());
            self.push_diplo_notice(
                DiploNoticeKind::PeaceConference,
                pc.winner,
                Some(pc.loser),
                "МИРНАЯ КОНФЕРЕНЦИЯ",
                body,
            );
        }
        true
    }

    pub fn peace_conf_white_peace(&mut self) -> bool {
        if let Some(pc) = self.peace_conf.as_mut() {
            pc.claims.clear();
        }
        self.confirm_peace_conference()
    }

    fn auto_resolve_ai_peace(&mut self, winner: usize, loser: usize) {
        let mut winning_side = vec![winner];
        if let Some(ia) = self.country_alliance(winner) {
            for &m in &self.alliances[ia].members {
                if m != winner && m != loser && self.is_at_war(m, loser) {
                    winning_side.push(m);
                }
            }
        }
        let owned_now = self.provinces.iter().filter(|p| p.owner == loser).count();
        let occ_list: Vec<(usize, usize)> = self
            .war_occupations
            .iter()
            .filter(|&&(_, orig, occ)| orig == loser && winning_side.contains(&occ))
            .map(|&(pid, _, occ)| (pid, occ))
            .collect();
        let prewar = owned_now + occ_list.len();
        let total_budget = (self.total_side_war_score(winner, loser) + 25.0 + prewar as f32 * 6.0).round();
        let mut rem_budget = total_budget;
        let mut claims = Vec::new();
        for (pid, occ) in occ_list {
            let cost = self.province_war_cost(pid, occ);
            if cost <= rem_budget {
                claims.push((pid, occ));
                rem_budget -= cost;
            }
        }
        let prev_conf = self.peace_conf.take();
        self.peace_conf = Some(PeaceConference {
            winner,
            loser,
            points_total: total_budget,
            claims,
            recipient: winner,
            allies: winning_side.into_iter().filter(|&x| x != winner).collect(),
            auto_capitulated: true,
            scroll: 0,
        });
        self.confirm_peace_conference();
        self.peace_conf = prev_conf;
    }

    pub fn country_enemies(&self, cid: usize) -> Vec<usize> {
        let mut res = Vec::new();
        for &(a, b) in &self.wars {
            if a == cid && !res.contains(&b) {
                res.push(b);
            } else if b == cid && !res.contains(&a) {
                res.push(a);
            }
        }
        res
    }

    pub fn toggle_nap(&mut self, actor: usize, target: usize) -> bool {
        if actor == target {
            return false;
        }
        let pair = (actor.min(target), actor.max(target));
        if self.non_aggression.contains(&pair) {
            self.non_aggression.retain(|&x| x != pair);
            self.adjust_relation(actor, target, -30);
            let body = format!(
                "{} {} пакт о ненападении с {}.",
                self.c_nom(actor),
                self.c_past(actor, "расторг", "расторгла", "расторгли"),
                self.c_ins(target)
            );
            self.push_log(body.clone());
            self.push_diplo_notice(DiploNoticeKind::NapBroken, actor, Some(target), "РАЗРЫВ ПАКТА", body);
            return true;
        }
        if self.is_at_war(actor, target) {
            self.push_log("Нельзя заключить пакт во время войны!".to_string());
            return false;
        }
        let rel = self.get_relation(actor, target);
        if rel < -25 {
            self.push_log(format!("Нужны отношения от -25 для пакта (сейчас {:+}).", rel));
            return false;
        }
        if self.countries[actor].pp < 15.0 {
            self.push_log("Нужно 15 ПВ для пакта о ненападении!".to_string());
            return false;
        }
        self.countries[actor].pp -= 15.0;
        self.non_aggression.push(pair);
        self.justifications.retain(|j| !(j.actor == actor && j.target == target));
        self.war_goals.retain(|&(a, t, _)| !(a == actor && t == target));
        self.adjust_relation(actor, target, 25);
        let body = format!(
            "{} подписал{} пакт о ненападении с {}.",
            self.c_nom(actor),
            self.c_sfx(actor),
            self.c_ins(target)
        );
        self.push_log(body.clone());
        self.push_diplo_notice(DiploNoticeKind::Nap, actor, Some(target), "ПАКТ О НЕНАПАДЕНИИ", body);
        true
    }

    pub fn toggle_guarantee(&mut self, actor: usize, target: usize) -> bool {
        if actor == target {
            return false;
        }
        if self.is_guaranteeing(actor, target) {
            self.guarantees.retain(|&x| x != (actor, target));
            self.adjust_relation(actor, target, -20);
            let body = format!(
                "{} отозвал{} гарантию независимости {}.",
                self.c_nom(actor),
                self.c_sfx(actor),
                self.c_gen(target)
            );
            self.push_log(body.clone());
            self.push_diplo_notice(
                DiploNoticeKind::GuaranteeRevoked,
                actor,
                Some(target),
                "ОТЗЫВ ГАРАНТИИ",
                body,
            );
            return true;
        }
        if self.is_at_war(actor, target) {
            self.push_log("Нельзя гарантировать независимость врага!".to_string());
            return false;
        }
        if self.countries[actor].pp < 25.0 {
            self.push_log("Нужно 25 ПВ для гарантии независимости!".to_string());
            return false;
        }
        self.countries[actor].pp -= 25.0;
        self.guarantees.push((actor, target));
        self.adjust_relation(actor, target, 30);
        let body = format!(
            "{} гарантирует независимость {}.",
            self.c_nom(actor),
            self.c_gen(target)
        );
        self.push_log(body.clone());
        self.push_diplo_notice(
            DiploNoticeKind::Guarantee,
            actor,
            Some(target),
            "ГАРАНТИЯ НЕЗАВИСИМОСТИ",
            body,
        );
        true
    }

    pub fn form_or_join_alliance(&mut self, actor: usize, target: usize) -> bool {
        if actor == target {
            return false;
        }
        if self.is_at_war(actor, target) {
            self.push_log("Нельзя заключить военный союз с врагом!".to_string());
            return false;
        }
        let al_a = self.country_alliance(actor);
        let al_b = self.country_alliance(target);
        if al_a.is_some() && al_a == al_b {
            return false;
        }
        if al_a.is_some() && al_b.is_some() {
            self.push_log("Обе страны уже в разных альянсах! Сначала выйдите из своего.".to_string());
            return false;
        }
        let rel = self.get_relation(actor, target);
        if rel < 20 {
            self.push_log(format!(
                "Для военного союза нужны отношения +20 (сейчас {:+}). Улучшите отношения!",
                rel
            ));
            return false;
        }
        if self.countries[actor].pp < 25.0 {
            self.push_log("Нужно 25 ПВ для заключения военного союза!".to_string());
            return false;
        }
        self.countries[actor].pp -= 25.0;
        self.adjust_relation(actor, target, 50);
        self.justifications.retain(|j| !(j.actor == actor && j.target == target) && !(j.actor == target && j.target == actor));
        self.war_goals.retain(|&(a, t, _)| !(a == actor && t == target) && !(a == target && t == actor));
        match (al_a, al_b) {
            (Some(ia), None) => {
                self.alliances[ia].members.push(target);
                let aname = self.alliances[ia].name.clone();
                let body = format!(
                    "{} вступил{} в альянс «{}».",
                    self.c_nom(target),
                    self.c_sfx(target),
                    aname
                );
                self.push_log(body.clone());
                self.push_diplo_notice(DiploNoticeKind::Alliance, actor, Some(target), "ВОЕННЫЙ СОЮЗ", body);
            }
            (None, Some(ib)) => {
                self.alliances[ib].members.push(actor);
                let aname = self.alliances[ib].name.clone();
                let body = format!(
                    "{} вступил{} в альянс «{}».",
                    self.c_nom(actor),
                    self.c_sfx(actor),
                    aname
                );
                self.push_log(body.clone());
                self.push_diplo_notice(DiploNoticeKind::Alliance, actor, Some(target), "ВОЕННЫЙ СОЮЗ", body);
            }
            (None, None) => {
                let aname = format!("Союз {}-{}", self.countries[actor].tag, self.countries[target].tag);
                let col = self.countries[actor].color;
                self.alliances.push(Alliance {
                    name: aname.clone(),
                    leader: actor,
                    color: col,
                    members: vec![actor, target],
                });
                let body = format!(
                    "{} и {} создали альянс «{}».",
                    self.c_nom(actor),
                    self.c_nom(target),
                    aname
                );
                self.push_log(body.clone());
                self.push_diplo_notice(DiploNoticeKind::Alliance, actor, Some(target), "ВОЕННЫЙ СОЮЗ", body);
            }
            _ => {}
        }
        self.map_dirty = true;
        true
    }

    pub fn leave_alliance(&mut self, actor: usize) -> bool {
        let Some(ia) = self.country_alliance(actor) else {
            return false;
        };
        let aname = self.alliances[ia].name.clone();
        let former_allies: Vec<usize> = self.alliances[ia].members.iter().copied().filter(|&m| m != actor).collect();
        let former_ally = former_allies.first().copied();
        for m in former_allies { self.adjust_relation(actor, m, -40); }
        self.alliances[ia].members.retain(|&m| m != actor);
        let body = if self.alliances[ia].members.len() < 2 {
            self.alliances.remove(ia);
            format!("Альянс «{}» распался.", aname)
        } else {
            if self.alliances[ia].leader == actor {
                self.alliances[ia].leader = self.alliances[ia].members[0];
            }
            format!(
                "{} {} из альянса «{}».",
                self.c_nom(actor),
                self.c_past(actor, "вышел", "вышла", "вышли"),
                aname
            )
        };
        self.map_dirty = true;
        self.push_log(body.clone());
        self.push_diplo_notice(DiploNoticeKind::AllianceLeave, actor, former_ally, "ВЫХОД ИЗ СОЮЗА", body);
        true
    }

    pub fn call_ally_to_war(&mut self, actor: usize, ally: usize) -> bool {
        if !self.are_allies(actor, ally) {
            return false;
        }
        let enemies = self.country_enemies(actor);
        if enemies.is_empty() {
            self.push_log("Вы сейчас ни с кем не воюете!".to_string());
            return false;
        }
        let mut joined = 0usize;
        let mut last_en = None;
        for en in enemies {
            if en != ally && !self.are_allies(ally, en) && !self.is_at_war(ally, en) {
                self.non_aggression.retain(|&p| p != (ally.min(en), ally.max(en)));
                self.push_war_pair(ally, en);
                last_en = Some(en);
                joined += 1;
            }
        }
        if joined > 0 {
            let body = if let Some(en) = last_en {
                format!(
                    "{} вступил{} в войну на стороне {} против {}.",
                    self.c_nom(ally),
                    self.c_sfx(ally),
                    self.c_gen(actor),
                    self.c_gen(en)
                )
            } else {
                format!(
                    "{} вступил{} в войну союзника ({} враг.).",
                    self.c_nom(ally),
                    self.c_sfx(ally),
                    joined
                )
            };
            self.push_log(body.clone());
            self.push_diplo_notice(DiploNoticeKind::CallToWar, ally, Some(actor), "ВСТУПЛЕНИЕ В ВОЙНУ", body);
            true
        } else {
            self.push_log(format!("{} уже воюет со всеми вашими врагами.", self.countries[ally].tag));
            false
        }
    }

    pub fn join_ally_war(&mut self, actor: usize, ally: usize) -> bool {
        if !self.are_allies(actor, ally) {
            return false;
        }
        let enemies = self.country_enemies(ally);
        if enemies.is_empty() {
            self.push_log(format!("{} сейчас ни с кем не воюет.", self.countries[ally].tag));
            return false;
        }
        let mut joined = 0usize;
        let mut last_en = None;
        for en in enemies {
            if en != actor && !self.are_allies(actor, en) && !self.is_at_war(actor, en) {
                self.non_aggression.retain(|&p| p != (actor.min(en), actor.max(en)));
                self.push_war_pair(actor, en);
                last_en = Some(en);
                joined += 1;
            }
        }
        if joined > 0 {
            let body = if let Some(en) = last_en {
                format!(
                    "{} вступил{} в войну союзника {} против {}.",
                    self.c_nom(actor),
                    self.c_sfx(actor),
                    self.c_gen(ally),
                    self.c_gen(en)
                )
            } else {
                format!(
                    "{} вступил{} в войну на стороне {}.",
                    self.c_nom(actor),
                    self.c_sfx(actor),
                    self.c_gen(ally)
                )
            };
            self.push_log(body.clone());
            self.push_diplo_notice(DiploNoticeKind::CallToWar, actor, Some(ally), "ВСТУПЛЕНИЕ В ВОЙНУ", body);
            true
        } else {
            self.push_log("Вы уже участвуете во всех войнах этого союзника.".to_string());
            false
        }
    }

    pub fn lower_autonomy(&mut self, overlord: usize, subject: usize) -> bool {
        if !self.is_subject_of(subject, overlord) {
            self.push_log("Эта страна не является вашим субъектом!".to_string());
            return false;
        }
        let Some(next) = self.countries[subject].autonomy.lower() else {
            self.push_log("Автономия уже на минимуме — можно аннексировать!".to_string());
            return false;
        };
        if self.countries[overlord].pp < 60.0 {
            self.push_log("Нужно 60 ПВ для понижения автономии субъекта!".to_string());
            return false;
        }
        self.countries[overlord].pp -= 60.0;
        self.countries[subject].autonomy = next;
        self.countries[subject].autonomy_pts = (self.countries[subject].autonomy_pts - 250.0).max(0.0);
        self.adjust_relation(overlord, subject, -15);
        self.rebuild_econ_cache();
        self.clamp_prod_lines(subject);
        let msg = format!(
            "{}: автономия {} понижена до статуса «{}».",
            self.c_nom(overlord),
            self.c_gen(subject),
            next.label()
        );
        self.push_log(msg.clone());
        self.push_diplo_notice(DiploNoticeKind::Alliance, overlord, Some(subject), "АВТОНОМИЯ ПОНИЖЕНА", msg);
        true
    }

    pub fn annex_subject(&mut self, overlord: usize, subject: usize) -> bool {
        if !self.is_subject_of(subject, overlord) {
            self.push_log("Эта страна не является вашим субъектом!".to_string());
            return false;
        }
        if self.countries[subject].autonomy != AutonomyLevel::Puppet {
            self.push_log("Аннексировать можно только марионетку! Сначала понизьте автономию.".to_string());
            return false;
        }
        if self.countries[overlord].pp < 150.0 {
            self.push_log("Нужно 150 ПВ для аннексии марионетки!".to_string());
            return false;
        }
        self.countries[overlord].pp -= 150.0;
        self.integrate_country_into(overlord, subject, true);
        let msg = format!(
            "{} полностью интегрировал{} {}.",
            self.c_nom(overlord),
            self.c_sfx(overlord),
            self.c_acc(subject)
        );
        self.push_log(msg.clone());
        self.push_diplo_notice(DiploNoticeKind::Alliance, overlord, Some(subject), "ИНТЕГРАЦИЯ СУБЪЕКТА", msg);
        true
    }

    pub fn request_autonomy_up(&mut self, subject: usize) -> bool {
        let Some(ov) = self.countries.get(subject).and_then(|c| c.overlord) else {
            return false;
        };
        if self.countries[subject].pp < 80.0 {
            self.push_log("Нужно 80 ПВ для повышения автономии!".to_string());
            return false;
        }
        self.countries[subject].pp -= 80.0;
        self.adjust_relation(subject, ov, -10);
        if let Some(next) = self.countries[subject].autonomy.raise() {
            self.countries[subject].autonomy = next;
            self.countries[subject].autonomy_pts = (self.countries[subject].autonomy_pts + 200.0).min(1000.0);
            self.rebuild_econ_cache();
            self.clamp_prod_lines(ov);
            let verb_got = match self.c_sfx(subject) {
                "о" => "добилось",
                "и" => "добились",
                "а" => "добилась",
                _ => "добился",
            };
            let msg = format!(
                "{} {} статуса «{}» от {}.",
                self.c_nom(subject),
                verb_got,
                next.label(),
                self.c_gen(ov)
            );
            self.push_log(msg.clone());
            self.push_diplo_notice(DiploNoticeKind::Alliance, subject, Some(ov), "АВТОНОМИЯ ПОВЫШЕНА", msg);
        } else {
            self.countries[subject].overlord = None;
            self.countries[subject].autonomy_pts = 0.0;
            self.rebuild_econ_cache();
            self.supply_dirty = true;
            self.clamp_prod_lines(ov);
            let msg = format!(
                "{} провозгласил{} полную независимость от {}!",
                self.c_nom(subject),
                self.c_sfx(subject),
                self.c_gen(ov)
            );
            self.push_log(msg.clone());
            self.push_diplo_notice(DiploNoticeKind::AllianceLeave, subject, Some(ov), "НЕЗАВИСИМОСТЬ", msg);
        }
        true
    }

    pub fn integrate_country_into(&mut self, target: usize, absorbed: usize, add_cores: bool) {
        if target == absorbed || target >= self.countries.len() || absorbed >= self.countries.len() {
            return;
        }
        for p in &mut self.provinces {
            if p.owner == absorbed {
                p.owner = target;
                if add_cores && !p.cores.contains(&target) {
                    p.cores.push(target);
                }
                if p.cores.contains(&target) {
                    p.resistance = 0.0;
                    p.compliance = 100.0;
                    p.garrison_fill = 1.0;
                } else {
                    p.resistance = p.resistance.min(18.0);
                    p.compliance = p.compliance.max(55.0);
                    p.garrison_fill = p.garrison_fill.max(0.75);
                }
            }
        }
        for d in &mut self.divisions {
            if d.owner == absorbed {
                d.owner = target;
                d.army_id = None;
                d.moving_to = None;
                d.move_path.clear();
            }
        }
        for f in &mut self.fleets {
            if f.owner == absorbed {
                f.owner = target;
            }
        }
        for w in &mut self.air_wings {
            if w.owner == absorbed {
                w.owner = target;
            }
        }
        let mp_share = if add_cores { 0.50 } else { 0.15 };
        let mp_gain = self.countries[absorbed].manpower * mp_share;
        let rifles = self.countries[absorbed].rifles;
        let art = self.countries[absorbed].artillery;
        let sup = self.countries[absorbed].support;
        let planes = self.countries[absorbed].planes;
        self.countries[target].manpower += mp_gain;
        self.countries[target].rifles += rifles;
        self.countries[target].artillery += art;
        self.countries[target].support += sup;
        self.countries[target].planes += planes;
        self.countries[absorbed].manpower = 0.0;
        self.countries[absorbed].rifles = 0.0;
        self.countries[absorbed].artillery = 0.0;
        self.countries[absorbed].support = 0.0;
        self.countries[absorbed].planes = 0.0;
        self.countries[absorbed].build_queue.clear();
        self.countries[absorbed].train_queue.clear();
        self.countries[absorbed].naval_queue.clear();
        self.countries[absorbed].line_rifles = 0;
        self.countries[absorbed].line_artillery = 0;
        self.countries[absorbed].line_support = 0;
        self.countries[absorbed].line_planes = 0;
        self.countries[absorbed].overlord = None;
        for i in 0..self.countries.len() {
            if self.countries[i].overlord == Some(absorbed) {
                self.countries[i].overlord = Some(target);
            }
        }
        self.armies.retain(|a| a.owner != absorbed);
        self.marshals.retain(|m| m.owner != absorbed);
        for al in &mut self.alliances {
            al.members.retain(|&m| m != absorbed);
            if al.leader == absorbed && !al.members.is_empty() {
                al.leader = al.members[0];
            }
        }
        self.alliances.retain(|al| al.members.len() >= 2);
        self.wars.retain(|&(x, y)| x != absorbed && y != absorbed);
        self.war_scores.retain(|&(e, en, _)| e != absorbed && en != absorbed);
        self.non_aggression.retain(|&(x, y)| x != absorbed && y != absorbed);
        self.guarantees.retain(|&(x, y)| x != absorbed && y != absorbed);
        self.relations.retain(|&(x, y, _)| x != absorbed && y != absorbed);
        self.improving_relations.retain(|&(x, y)| x != absorbed && y != absorbed);
        self.justifications.retain(|j| j.actor != absorbed && j.target != absorbed);
        self.war_goals.retain(|&(x, y, _)| x != absorbed && y != absorbed);
        self.war_occupations.retain(|&(_, o, c)| o != absorbed && c != absorbed);
        self.rebuild_war_masks();
        self.rebuild_econ_cache();
        self.clamp_prod_lines(target);
        self.map_dirty = true;
        self.recompute_supply();
    }

    pub fn declare_war_paid(&mut self, a: usize, b: usize) -> bool {
        if a == b || self.is_at_war(a, b) {
            return false;
        }
        if self.are_same_imperial_bloc(a, b) {
            self.push_log("Нельзя объявить войну своему сюзерену или субъекту!".to_string());
            return false;
        }
        if self.are_allies(a, b) {
            self.push_log("Нельзя объявить войну союзнику по альянсу!".to_string());
            return false;
        }
        if self.has_nap(a, b) {
            self.push_log("Действует пакт о ненападении! Сначала расторгните его.".to_string());
            return false;
        }
        if !self.has_war_goal(a, b) {
            if let Some(j) = self.get_justification(a, b) {
                self.push_log(format!(
                    "Цель войны ещё оправдывается ({}/{} дн.)!",
                    j.days_done, j.days_total
                ));
            } else {
                self.push_log("Сначала оправдайте цель войны (30 ПВ)!".to_string());
            }
            return false;
        }
        self.declare_war(a, b);
        true
    }

    pub fn make_peace_paid(&mut self, a: usize, b: usize) -> bool {
        if !self.is_at_war(a, b) {
            return false;
        }
        // Белый мир доступен всегда — окончание войны без аннексий территорий
        self.make_peace(a, b);
        true
    }

    pub fn declare_war(&mut self, a: usize, b: usize) {
        if a == b || self.is_at_war(a, b) {
            return;
        }
        if self.are_same_imperial_bloc(a, b) {
            return;
        }
        if self.are_allies(a, b) {
            return;
        }
        self.non_aggression.retain(|&p| p != (a.min(b), a.max(b)));
        self.improving_relations.retain(|&p| p != (a, b) && p != (b, a));
        self.justifications.retain(|j| !(j.actor == a && j.target == b));
        self.war_goals.retain(|&(x, y, _)| !(x == a && y == b));
        self.set_relation(a, b, -100);
        self.push_war_pair(a, b);
        let is_major = a <= 9 || b <= 9;
        self.world_tension = (self.world_tension + if is_major { 12.0 } else { 6.0 }).clamp(0.0, 100.0);
        let body = format!(
            "{} объявил{} войну {}.",
            self.c_nom(a),
            self.c_sfx(a),
            self.c_dat(b)
        );
        self.push_log(format!("{:04}-{:02}-{:02}: {}", self.year, self.month, self.day, body));
        self.push_diplo_notice(DiploNoticeKind::War, a, Some(b), "ОБЪЯВЛЕНИЕ ВОЙНЫ", body);

        // Вступление союзников защищающейся стороны (альянс)
        if let Some(ib) = self.country_alliance(b) {
            let allies: Vec<usize> = self.alliances[ib]
                .members
                .iter()
                .copied()
                .filter(|&m| m != b && m != a && !self.are_allies(a, m) && !self.is_at_war(m, a))
                .collect();
            for m in allies {
                self.non_aggression.retain(|&p| p != (m.min(a), m.max(a)));
                self.improving_relations.retain(|&p| p != (m, a) && p != (a, m));
                self.set_relation(m, a, -100);
                self.push_war_pair(m, a);
                let abody = format!(
                    "{} вступил{} в войну за союзника {} против {}.",
                    self.c_nom(m),
                    self.c_sfx(m),
                    self.c_dat(b),
                    self.c_gen(a)
                );
                self.push_log(abody.clone());
                self.push_diplo_notice(DiploNoticeKind::CallToWar, m, Some(a), "ПРИЗЫВ СОЮЗНИКА", abody);
            }
        }

        // Вступление гарантов независимости защищающейся стороны
        let guarantors = self.guarantors_of(b);
        for g in guarantors {
            if g != a && g != b && !self.are_allies(a, g) && !self.is_at_war(g, a) {
                self.non_aggression.retain(|&p| p != (g.min(a), g.max(a)));
                self.improving_relations.retain(|&p| p != (g, a) && p != (a, g));
                self.set_relation(g, a, -100);
                self.push_war_pair(g, a);
                let gbody = format!(
                    "{} вступил{} в войну по гарантии {} против {}.",
                    self.c_nom(g),
                    self.c_sfx(g),
                    self.c_gen(b),
                    self.c_gen(a)
                );
                self.push_log(gbody.clone());
                self.push_diplo_notice(DiploNoticeKind::CallToWar, g, Some(a), "ГАРАНТИЯ СРАБОТАЛА", gbody);
            }
        }

        // Автоматическое вступление сюзеренов и субъектов обеих сторон в войну
        let mut pull_pairs: Vec<(usize, usize)> = Vec::new();
        let side_b_ov = self.countries.get(b).and_then(|c| c.overlord);
        let side_a_ov = self.countries.get(a).and_then(|c| c.overlord);
        let mut side_b_bloc: Vec<usize> = self.subjects_of(b);
        if let Some(ov_b) = side_b_ov {
            side_b_bloc.push(ov_b);
            for sb in self.subjects_of(ov_b) {
                if sb != b { side_b_bloc.push(sb); }
            }
        }
        let mut side_a_bloc: Vec<usize> = self.subjects_of(a);
        if let Some(ov_a) = side_a_ov {
            side_a_bloc.push(ov_a);
            for sa in self.subjects_of(ov_a) {
                if sa != a { side_a_bloc.push(sa); }
            }
        }
        for sb in side_b_bloc {
            pull_pairs.push((sb, a));
        }
        for sa in side_a_bloc {
            pull_pairs.push((sa, b));
        }
        // Если атакуют субъект, защищающийся сюзерен также поднимает свой альянс и гарантов
        if let Some(ov_b) = side_b_ov {
            if let Some(i_ov) = self.country_alliance(ov_b) {
                let ov_allies: Vec<usize> = self.alliances[i_ov]
                    .members
                    .iter()
                    .copied()
                    .filter(|&m| m != ov_b && m != a && m != b)
                    .collect();
                for m in ov_allies {
                    pull_pairs.push((m, a));
                }
            }
            for g in self.guarantors_of(ov_b) {
                if g != ov_b && g != a && g != b {
                    pull_pairs.push((g, a));
                }
            }
        }
        for (x, y) in pull_pairs {
            if x != y && !self.are_same_imperial_bloc(x, y) && !self.are_allies(x, y) && !self.is_at_war(x, y) {
                self.non_aggression.retain(|&p| p != (x.min(y), x.max(y)));
                self.improving_relations.retain(|&p| p != (x, y) && p != (y, x));
                self.set_relation(x, y, -100);
                self.push_war_pair(x, y);
                let sbody = format!(
                    "{} вступил{} в войну на стороне империи против {}.",
                    self.c_nom(x),
                    self.c_sfx(x),
                    self.c_gen(y)
                );
                self.push_log(sbody.clone());
                self.push_diplo_notice(DiploNoticeKind::CallToWar, x, Some(y), "ПРИЗЫВ ИМПЕРИИ", sbody);
            }
        }
    }

    pub fn make_peace(&mut self, a: usize, b: usize) {
        if !self.is_at_war(a, b) {
            return;
        }
        // Белый мир: возвращаем ВСЕ захваченные в этой войне провинции прежним владельцам (без аннексий!)
        let to_restore: Vec<(usize, usize, usize)> = self
            .war_occupations
            .iter()
            .copied()
            .filter(|&(_, orig, occ)| (orig == a && occ == b) || (orig == b && occ == a))
            .collect();
        let mut flipped = Vec::new();
        for (pid, orig, _occ) in to_restore {
            let cur_o = self.provinces[pid].owner;
            if cur_o != orig {
                self.provinces[pid].owner = orig;
                if self.provinces[pid].is_core(orig) {
                    self.provinces[pid].resistance = 0.0;
                    self.provinces[pid].compliance = 100.0;
                    self.provinces[pid].garrison_fill = 1.0;
                }
                self.clean_province_loss_assets(pid, cur_o);
                flipped.push((pid, orig));
            }
            self.war_occupations.retain(|&(opid, _, _)| opid != pid);
        }
        for (pid, allowed_owner) in flipped {
            self.bounce_foreign_divisions(pid, allowed_owner);
        }
        self.wars.retain(|&(x, y)| !((x == a && y == b) || (x == b && y == a)));
        self.war_scores.retain(|&(e, en, _)| !((e == a && en == b) || (e == b && en == a)));
        if self.get_relation(a, b) < -25 { self.set_relation(a, b, -25); }
        self.stop_plans_against(a, b);
        self.map_dirty = true;
        self.rebuild_war_masks();
        self.rebuild_econ_cache();
        self.recompute_supply();
        self.run_frontlines();

        let body = format!(
            "{} заключил{} белый мир с {} (без аннексий).",
            self.c_nom(a),
            self.c_sfx(a),
            self.c_ins(b)
        );
        self.push_log(format!("{:04}-{:02}-{:02}: {}", self.year, self.month, self.day, body));
        self.push_diplo_notice(DiploNoticeKind::WhitePeace, a, Some(b), "БЕЛЫЙ МИР", body);
    }

    pub fn push_log(&mut self, msg: String) {
        self.logs.push(msg);
        if self.logs.len() > 5 {
            self.logs.remove(0);
        }
    }

    pub fn commander_combat_bonus(&self, army_id: Option<u32>) -> (f32, f32) {
        let Some(aid) = army_id else {
            return (0.0, 0.0);
        };
        let Some(army) = self.armies.iter().find(|a| a.id == aid) else {
            return (0.0, 0.0);
        };
        let mut att = army.attack_bonus;
        let mut def = army.defense_bonus;
        if let Some(mid) = army.marshal_id {
            if let Some(fm) = self.marshals.iter().find(|m| m.id == mid) {
                att += fm.attack_bonus * 0.5;
                def += fm.defense_bonus * 0.5;
            }
        }
        (att, def)
    }

    pub fn army_division_count(&self, army_id: u32) -> usize {
        self.divisions.iter().filter(|d| d.army_id == Some(army_id)).count()
    }

    pub fn marshal_army_count(&self, marshal_id: u32) -> usize {
        self.armies.iter().filter(|a| a.marshal_id == Some(marshal_id)).count()
    }

    pub fn army_color_by_id(&self, army_id: u32) -> Option<[u8; 3]> {
        self.armies.iter().find(|a| a.id == army_id).map(|a| a.color)
    }

    pub fn create_army(&mut self, cid: usize) -> u32 {
        let existing = self.armies.iter().filter(|a| a.owner == cid).count();
        let id = self.next_cmd_id;
        self.next_cmd_id += 1;
        let tag = self.countries[cid].tag;
        let name = historical_general_name(tag, existing);
        let skill = (2 + (existing % 3) as u8).min(5);
        let color = army_palette_color(existing);
        self.armies.push(Army {
            id,
            owner: cid,
            general_name: name.clone(),
            color,
            skill,
            attack_bonus: skill as f32 * 0.035,
            defense_bonus: skill as f32 * 0.035,
            marshal_id: None,
            frontline_enemy: None,
            frontline_provinces: Vec::new(),
            frontline_anchor: None,
            execute_plan: false,
        });
        self.push_log(format!("Назначен генерал: {} (навык {})", name, skill));
        id
    }

    pub fn create_marshal(&mut self, cid: usize) -> u32 {
        let existing = self.marshals.iter().filter(|m| m.owner == cid).count();
        let id = self.next_cmd_id;
        self.next_cmd_id += 1;
        let tag = self.countries[cid].tag;
        let name = historical_marshal_name(tag, existing);
        let skill = (3 + (existing % 3) as u8).min(5);
        let color = army_palette_color(existing + 4);
        self.marshals.push(FieldMarshal {
            id,
            owner: cid,
            name: name.clone(),
            color,
            skill,
            attack_bonus: skill as f32 * 0.03,
            defense_bonus: skill as f32 * 0.03,
            frontline_enemy: None,
            frontline_provinces: Vec::new(),
            frontline_anchor: None,
            execute_plan: false,
            collapsed: false,
        });
        self.push_log(format!("Назначен фельдмаршал: {} (навык {})", name, skill));
        id
    }

    pub fn delete_army(&mut self, cid: usize, army_id: u32) {
        if let Some(pos) = self.armies.iter().position(|a| a.id == army_id && a.owner == cid) {
            let name = self.armies[pos].general_name.clone();
            self.armies.remove(pos);
            for d in &mut self.divisions {
                if d.army_id == Some(army_id) {
                    d.army_id = None;
                }
            }
            self.push_log(format!("Армия генерала {} расформирована.", name));
        }
    }

    pub fn delete_marshal(&mut self, cid: usize, marshal_id: u32) {
        if let Some(pos) = self.marshals.iter().position(|m| m.id == marshal_id && m.owner == cid) {
            let name = self.marshals[pos].name.clone();
            self.marshals.remove(pos);
            for a in &mut self.armies {
                if a.marshal_id == Some(marshal_id) {
                    a.marshal_id = None;
                }
            }
            self.push_log(format!("Группа армий фельдмаршала {} расформирована.", name));
        }
    }

    pub fn assign_province_divs_to_army(&mut self, cid: usize, pid: usize, army_id: u32) -> usize {
        let gname = match self.armies.iter().find(|a| a.id == army_id && a.owner == cid) {
            Some(a) => a.general_name.clone(),
            None => return 0,
        };
        let mut current = self.army_division_count(army_id);
        let mut added = 0usize;
        for d in &mut self.divisions {
            if current >= MAX_ARMY_DIVISIONS {
                break;
            }
            if d.owner == cid && d.province == pid && d.army_id != Some(army_id) {
                d.army_id = Some(army_id);
                current += 1;
                added += 1;
            }
        }
        if added > 0 {
            let pname = self.provinces[pid].name;
            self.push_log(format!(
                "+{} див. ({}) -> ген. {} ({}/{})",
                added, pname, gname, current, MAX_ARMY_DIVISIONS
            ));
            self.run_frontlines();
        }
        added
    }

    pub fn assign_unassigned_to_army(&mut self, cid: usize, army_id: u32) -> usize {
        let gname = match self.armies.iter().find(|a| a.id == army_id && a.owner == cid) {
            Some(a) => a.general_name.clone(),
            None => return 0,
        };
        let mut current = self.army_division_count(army_id);
        let mut added = 0usize;
        for d in &mut self.divisions {
            if current >= MAX_ARMY_DIVISIONS {
                break;
            }
            if d.owner == cid && d.army_id.is_none() {
                d.army_id = Some(army_id);
                current += 1;
                added += 1;
            }
        }
        if added > 0 {
            self.push_log(format!(
                "+{} своб. див. -> ген. {} ({}/{})",
                added, gname, current, MAX_ARMY_DIVISIONS
            ));
            self.run_frontlines();
        } else {
            self.push_log("Нет свободных дивизий или армия уже полна (24/24).".to_string());
        }
        added
    }

    pub fn attach_army_to_marshal(&mut self, cid: usize, army_id: u32, marshal_id: Option<u32>) -> bool {
        if let Some(mid) = marshal_id {
            if !self.marshals.iter().any(|m| m.id == mid && m.owner == cid) {
                return false;
            }
            if self.marshal_army_count(mid) >= MAX_MARSHAL_ARMIES {
                self.push_log("У фельдмаршала максимум 5 армий!".to_string());
                return false;
            }
        }
        let fm_front = marshal_id
            .and_then(|mid| self.marshals.iter().find(|m| m.id == mid))
            .map(|m| (m.name.clone(), m.frontline_enemy, m.frontline_provinces.clone(), m.frontline_anchor, m.execute_plan));

        let mut gname_opt = None;
        if let Some(a) = self.armies.iter_mut().find(|a| a.id == army_id && a.owner == cid) {
            a.marshal_id = marshal_id;
            if let Some((_, mfront, mprovs, manchor, mplan)) = &fm_front {
                if mfront.is_some() && a.frontline_enemy.is_none() {
                    a.frontline_enemy = *mfront;
                    a.frontline_provinces = mprovs.clone();
                    a.frontline_anchor = *manchor;
                    a.execute_plan = *mplan;
                }
            }
            gname_opt = Some(a.general_name.clone());
        }
        if let Some(gname) = gname_opt {
            if let Some((mname, _, _, _, _)) = fm_front {
                self.push_log(format!("Ген. {} включён в группу фельдмаршала {}.", gname, mname));
            } else {
                self.push_log(format!("Ген. {} выведен из группы армий.", gname));
            }
            self.run_frontlines();
            true
        } else {
            false
        }
    }

    pub fn auto_organize_armies(&mut self, cid: usize) -> Option<u32> {
        let unassigned_count = self
            .divisions
            .iter()
            .filter(|d| d.owner == cid && d.army_id.is_none())
            .count();
        if unassigned_count == 0 {
            self.push_log("Все ваши дивизии уже распределены по армиям.".to_string());
            return self.marshals.iter().find(|m| m.owner == cid).map(|m| m.id);
        }
        let existing_fm = self
            .marshals
            .iter()
            .find(|m| m.owner == cid && self.marshal_army_count(m.id) < MAX_MARSHAL_ARMIES)
            .map(|m| m.id);
        let fm_id = match existing_fm {
            Some(id) => id,
            None => self.create_marshal(cid),
        };

        let mut created = 0usize;
        loop {
            let rem = self
                .divisions
                .iter()
                .filter(|d| d.owner == cid && d.army_id.is_none())
                .count();
            if rem == 0 {
                break;
            }
            let aid = self.create_army(cid);
            self.assign_unassigned_to_army(cid, aid);
            if self.marshal_army_count(fm_id) < MAX_MARSHAL_ARMIES {
                self.attach_army_to_marshal(cid, aid, Some(fm_id));
            }
            created += 1;
            if created >= 5 {
                break;
            }
        }
        self.push_log(format!(
            "Сформировано {} арм. под командованием фельдмаршала!",
            created
        ));
        Some(fm_id)
    }

    pub fn border_provinces_against(&self, owner: usize, enemy: usize) -> Vec<usize> {
        let mut res = Vec::new();
        for (pid, p) in self.provinces.iter().enumerate() {
            if p.owner != owner {
                continue;
            }
            if p.neighbors.iter().any(|&nb| self.provinces[nb].owner == enemy) {
                res.push(pid);
            }
        }
        res
    }

    fn geo_dist_sq(lon1: f32, lat1: f32, lon2: f32, lat2: f32) -> f32 {
        let mut dl = (lon2 - lon1).abs();
        if dl > 180.0 {
            dl = 360.0 - dl;
        }
        let dy = lat2 - lat1;
        dl * dl + dy * dy
    }

    fn border_components(&self, owner: usize, enemy: usize) -> Vec<Vec<usize>> {
        let all_border = self.border_provinces_against(owner, enemy);
        if all_border.is_empty() {
            return Vec::new();
        }
        let n = all_border.len();
        let mut visited = vec![false; n];
        let mut comps = Vec::new();

        for i in 0..n {
            if visited[i] {
                continue;
            }
            let mut comp = Vec::new();
            let mut q = std::collections::VecDeque::new();
            visited[i] = true;
            q.push_back(i);

            while let Some(ci) = q.pop_front() {
                let u = all_border[ci];
                comp.push(u);
                for j in 0..n {
                    if visited[j] {
                        continue;
                    }
                    let v = all_border[j];
                    let direct = self.provinces[u].neighbors.contains(&v);
                    let shared_enemy = !direct
                        && self.provinces[u].neighbors.iter().any(|&eu| {
                            self.provinces[eu].owner == enemy
                                && (self.provinces[v].neighbors.contains(&eu)
                                    || self.provinces[eu].neighbors.iter().any(|&ev| {
                                        self.provinces[ev].owner == enemy
                                            && self.provinces[v].neighbors.contains(&ev)
                                    }))
                        });
                    if direct || shared_enemy {
                        visited[j] = true;
                        q.push_back(j);
                    }
                }
            }
            comps.push(comp);
        }
        comps
    }

    fn cluster_centroid(&self, provs: &[usize]) -> Option<(f32, f32)> {
        if provs.is_empty() {
            return None;
        }
        let mut sx = 0.0f32;
        let mut sy = 0.0f32;
        for &pid in provs {
            sx += self.provinces[pid].lon;
            sy += self.provinces[pid].lat;
        }
        let f = provs.len() as f32;
        Some((sx / f, sy / f))
    }

    pub fn border_cluster_near(
        &self,
        owner: usize,
        enemy: usize,
        target_pid: Option<usize>,
        prev_provs: &[usize],
        anchor: Option<(f32, f32)>,
    ) -> Vec<usize> {
        let comps = self.border_components(owner, enemy);
        if comps.is_empty() {
            return Vec::new();
        }
        if let Some(tpid) = target_pid {
            // 1. Компонента, непосредственно примыкающая к выбранной провинции
            if let Some(c) = comps.iter().find(|comp| {
                comp.iter()
                    .any(|&bp| bp == tpid || self.provinces[bp].neighbors.contains(&tpid))
            }) {
                return c.clone();
            }
            // 2. Иначе — ближайшая к клику компонента границы
            let (tlon, tlat) = (self.provinces[tpid].lon, self.provinces[tpid].lat);
            let best = comps
                .into_iter()
                .min_by(|a, b| {
                    let da = a
                        .iter()
                        .map(|&p| Self::geo_dist_sq(self.provinces[p].lon, self.provinces[p].lat, tlon, tlat))
                        .fold(f32::INFINITY, f32::min);
                    let db = b
                        .iter()
                        .map(|&p| Self::geo_dist_sq(self.provinces[p].lon, self.provinces[p].lat, tlon, tlat))
                        .fold(f32::INFINITY, f32::min);
                    da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
                })
                .unwrap_or_default();
            return best;
        }

        // Динамическое обновление существующей линии фронта (не перепрыгиваем на другой театр!)
        if !prev_provs.is_empty() {
            let mut merged = Vec::new();
            for comp in &comps {
                let touches = comp.iter().any(|&bp| {
                    prev_provs.contains(&bp)
                        || self.provinces[bp].neighbors.iter().any(|nb| prev_provs.contains(nb))
                });
                if touches {
                    merged.extend(comp.iter().copied());
                }
            }
            if !merged.is_empty() {
                return merged;
            }
        }
        if let Some((alon, alat)) = anchor {
            let mut best_comp: Option<(f32, Vec<usize>)> = None;
            for comp in comps {
                let d = comp
                    .iter()
                    .map(|&p| Self::geo_dist_sq(self.provinces[p].lon, self.provinces[p].lat, alon, alat))
                    .fold(f32::INFINITY, f32::min);
                if d <= 18.0 * 18.0 {
                    if best_comp.as_ref().map(|(bd, _)| d < *bd).unwrap_or(true) {
                        best_comp = Some((d, comp));
                    }
                }
            }
            if let Some((_, c)) = best_comp {
                return c;
            }
        }
        Vec::new()
    }

    pub fn refresh_frontlines(&mut self) {
        let m_len = self.marshals.len();
        for i in 0..m_len {
            let Some(enemy) = self.marshals[i].frontline_enemy else {
                continue;
            };
            let owner = self.marshals[i].owner;
            let prev = self.marshals[i].frontline_provinces.clone();
            let anc = self.marshals[i].frontline_anchor;
            let next_p = self.border_cluster_near(owner, enemy, None, &prev, anc);
            let next_a = self.cluster_centroid(&next_p).or(anc);
            self.marshals[i].frontline_provinces = next_p;
            self.marshals[i].frontline_anchor = next_a;
        }

        let a_len = self.armies.len();
        for i in 0..a_len {
            let Some(enemy) = self.armies[i].frontline_enemy else {
                continue;
            };
            let owner = self.armies[i].owner;
            let prev = self.armies[i].frontline_provinces.clone();
            let anc = self.armies[i].frontline_anchor;
            let next_p = self.border_cluster_near(owner, enemy, None, &prev, anc);
            let next_a = self.cluster_centroid(&next_p).or(anc);
            self.armies[i].frontline_provinces = next_p;
            self.armies[i].frontline_anchor = next_a;
        }
    }

    pub fn set_army_frontline(
        &mut self,
        cid: usize,
        army_id: u32,
        enemy_cid: Option<usize>,
        target_pid: Option<usize>,
    ) {
        let mut cluster = Vec::new();
        let mut anchor = None;
        if let Some(ec) = enemy_cid {
            if ec == cid {
                self.push_log("Нельзя поставить линию фронта против собственной страны!".to_string());
                return;
            }
            cluster = self.border_cluster_near(cid, ec, target_pid, &[], None);
            if cluster.is_empty() {
                let cname = self.countries[ec].name;
                self.push_log(format!("Нет общей сухопутной границы с {} для линии фронта!", cname));
                return;
            }
            anchor = self.cluster_centroid(&cluster);
        }
        let mut gname_opt = None;
        if let Some(a) = self.armies.iter_mut().find(|a| a.id == army_id && a.owner == cid) {
            a.frontline_enemy = enemy_cid;
            a.frontline_provinces = cluster;
            a.frontline_anchor = anchor;
            if enemy_cid.is_none() {
                a.execute_plan = false;
            }
            gname_opt = Some(a.general_name.clone());
        }
        if let Some(gname) = gname_opt {
            if let Some(ec) = enemy_cid {
                let cname = self.countries[ec].name;
                self.push_log(format!("Фронт ген. {} выставлен на участке с {}!", gname, cname));
            } else {
                self.push_log(format!("Линия фронта ген. {} снята.", gname));
            }
            self.run_frontlines();
        }
    }

    pub fn set_marshal_frontline(
        &mut self,
        cid: usize,
        marshal_id: u32,
        enemy_cid: Option<usize>,
        target_pid: Option<usize>,
    ) {
        let mut cluster = Vec::new();
        let mut anchor = None;
        if let Some(ec) = enemy_cid {
            if ec == cid {
                self.push_log("Нельзя поставить линию фронта против собственной страны!".to_string());
                return;
            }
            cluster = self.border_cluster_near(cid, ec, target_pid, &[], None);
            if cluster.is_empty() {
                let cname = self.countries[ec].name;
                self.push_log(format!("Нет общей сухопутной границы с {} для линии фронта!", cname));
                return;
            }
            anchor = self.cluster_centroid(&cluster);
        }
        let mut mname = String::new();
        if let Some(m) = self.marshals.iter_mut().find(|m| m.id == marshal_id && m.owner == cid) {
            m.frontline_enemy = enemy_cid;
            m.frontline_provinces = cluster.clone();
            m.frontline_anchor = anchor;
            if enemy_cid.is_none() {
                m.execute_plan = false;
            }
            mname = m.name.clone();
        }
        let mut synced = 0usize;
        for a in &mut self.armies {
            if a.owner == cid && a.marshal_id == Some(marshal_id) {
                a.frontline_enemy = enemy_cid;
                a.frontline_provinces = cluster.clone();
                a.frontline_anchor = anchor;
                if enemy_cid.is_none() {
                    a.execute_plan = false;
                }
                synced += 1;
            }
        }
        if let Some(ec) = enemy_cid {
            let cname = self.countries[ec].name;
            self.push_log(format!(
                "Фронт фельдмаршала {} ({} арм.) -> участок с {}!",
                mname, synced, cname
            ));
        } else {
            self.push_log(format!("Фронт группы армий фельдмаршала {} снят.", mname));
        }
        self.run_frontlines();
    }

    pub fn toggle_army_plan(&mut self, cid: usize, army_id: u32) {
        let mut log_msg = None;
        if let Some(a) = self.armies.iter_mut().find(|a| a.id == army_id && a.owner == cid) {
            if a.frontline_enemy.is_none() {
                log_msg = Some("Сначала поставьте линию фронта для этого генерала!".to_string());
            } else {
                a.execute_plan = !a.execute_plan;
                log_msg = Some(if a.execute_plan {
                    format!("Ген. {}: ПЛАН НАСТУПЛЕНИЯ ЗАПУЩЕН!", a.general_name)
                } else {
                    format!("Ген. {}: наступление остановлено (оборона фронта).", a.general_name)
                });
            }
        }
        if let Some(m) = log_msg {
            self.push_log(m);
        }
        self.run_frontlines();
    }

    pub fn toggle_marshal_plan(&mut self, cid: usize, marshal_id: u32) {
        let any_army_front = self
            .armies
            .iter()
            .any(|a| a.owner == cid && a.marshal_id == Some(marshal_id) && a.frontline_enemy.is_some());
        let mut new_state = false;
        let mut mname = String::new();
        let mut has_front = false;
        if let Some(m) = self.marshals.iter_mut().find(|m| m.id == marshal_id && m.owner == cid) {
            has_front = m.frontline_enemy.is_some() || any_army_front;
            if has_front {
                m.execute_plan = !m.execute_plan;
                new_state = m.execute_plan;
                mname = m.name.clone();
            }
        }
        if !has_front {
            self.push_log("Сначала поставьте линию фронта для фельдмаршала!".to_string());
            return;
        }
        for a in &mut self.armies {
            if a.owner == cid && a.marshal_id == Some(marshal_id) && a.frontline_enemy.is_some() {
                a.execute_plan = new_state;
            }
        }
        self.push_log(if new_state {
            format!("Фельдмаршал {}: ОБЩЕЕ НАСТУПЛЕНИЕ ГРУППЫ АРМИЙ!", mname)
        } else {
            format!("Фельдмаршал {}: наступление группы остановлено.", mname)
        });
        self.run_frontlines();
    }

    fn next_friendly_step_scratch(
        provinces: &[Province],
        owner: usize,
        start: usize,
        targets: &[usize],
        sc: &mut SimScratch,
    ) -> Option<usize> {
        if targets.is_empty() || targets.contains(&start) {
            return None;
        }
        let n = provinces.len();
        sc.bfs_target.clear();
        sc.bfs_target.resize(n, false);
        for &t in targets {
            if t < n {
                sc.bfs_target[t] = true;
            }
        }
        sc.bfs_first_step.clear();
        sc.bfs_first_step.resize(n, None);
        sc.bfs_visited.clear();
        sc.bfs_visited.resize(n, false);
        sc.bfs_deque.clear();
        sc.bfs_visited[start] = true;

        for &nb in &provinces[start].neighbors {
            if provinces[nb].owner == owner {
                sc.bfs_visited[nb] = true;
                sc.bfs_first_step[nb] = Some(nb);
                if sc.bfs_target[nb] {
                    return Some(nb);
                }
                sc.bfs_deque.push_back(nb);
            }
        }

        while let Some(cur) = sc.bfs_deque.pop_front() {
            let fs = sc.bfs_first_step[cur];
            for &nb in &provinces[cur].neighbors {
                if !sc.bfs_visited[nb] && provinces[nb].owner == owner {
                    sc.bfs_visited[nb] = true;
                    sc.bfs_first_step[nb] = fs;
                    if sc.bfs_target[nb] {
                        return fs;
                    }
                    sc.bfs_deque.push_back(nb);
                }
            }
        }
        None
    }

    pub fn run_frontlines(&mut self) {
        self.refresh_frontlines();
        let num_p = self.provinces.len();
        let mut active_armies: Vec<(usize, u32, usize, usize, bool)> = Vec::new();
        for (ai, a) in self.armies.iter().enumerate() {
            if let Some(enemy) = a.frontline_enemy {
                if !a.frontline_provinces.is_empty() {
                    active_armies.push((ai, a.id, a.owner, enemy, a.execute_plan));
                }
            }
        }
        if active_armies.is_empty() {
            return;
        }
        let mut sc = std::mem::take(&mut self.scratch);
        let mut need_targets: Vec<usize> = Vec::new();
        for (ai, army_id, owner, enemy, execute_plan) in active_armies {
            let border = std::mem::take(&mut self.armies[ai].frontline_provinces);
            let at_war = self.is_at_war(owner, enemy);

            sc.fl_is_border.clear();
            sc.fl_is_border.resize(num_p, false);
            for &bp in &border {
                if bp < num_p {
                    sc.fl_is_border[bp] = true;
                }
            }

            sc.fl_border_load.clear();
            sc.fl_border_load.resize(num_p, 0);
            sc.fl_enemy_divs.clear();
            sc.fl_enemy_divs.resize(num_p, 0);
            for d in &self.divisions {
                if d.owner == owner && d.army_id == Some(army_id) {
                    if let Some(mt) = d.moving_to {
                        if mt < num_p && sc.fl_is_border[mt] {
                            sc.fl_border_load[mt] += 1;
                        }
                    } else if d.province < num_p && sc.fl_is_border[d.province] {
                        sc.fl_border_load[d.province] += 1;
                    }
                } else if self.is_at_war(owner, d.owner) && d.province < num_p {
                    sc.fl_enemy_divs[d.province] += 1;
                }
            }

            for di in 0..self.divisions.len() {
                if self.divisions[di].owner != owner
                    || self.divisions[di].army_id != Some(army_id)
                    || self.divisions[di].moving_to.is_some()
                {
                    continue;
                }
                if self.divisions[di].org <= 5.5 {
                    continue;
                }
                let cur_p = self.divisions[di].province;

                if !sc.fl_is_border[cur_p] {
                    let min_load = border.iter().map(|&bp| sc.fl_border_load[bp]).min().unwrap_or(0);
                    need_targets.clear();
                    for &bp in &border {
                        if sc.fl_border_load[bp] <= min_load + 1 {
                            need_targets.push(bp);
                        }
                    }
                    if let Some(step) = Self::next_friendly_step_scratch(&self.provinces, owner, cur_p, &need_targets, &mut sc) {
                        self.divisions[di].moving_to = Some(step);
                        self.divisions[di].move_progress = 0.0;
                        if sc.fl_is_border[step] {
                            sc.fl_border_load[step] += 1;
                        }
                    }
                    continue;
                }

                if execute_plan && at_war && self.divisions[di].org >= 16.0 {
                    let mut best_target: Option<(usize, usize)> = None;
                    for &nb in &self.provinces[cur_p].neighbors {
                        if !self.is_at_war(owner, self.provinces[nb].owner) {
                            continue;
                        }
                        let enemy_divs = sc.fl_enemy_divs[nb];
                        if best_target.map(|(_, c)| enemy_divs < c).unwrap_or(true) {
                            best_target = Some((nb, enemy_divs));
                        }
                    }
                    if let Some((target, _)) = best_target {
                        self.divisions[di].moving_to = Some(target);
                        self.divisions[di].move_progress = 0.0;
                        continue;
                    }
                }

                let balancing_ok = !(execute_plan && at_war) && self.divisions[di].org >= 16.0;
                if balancing_ok && sc.fl_border_load[cur_p] >= 2 {
                    let mut best_nb: Option<(usize, u32)> = None;
                    for &nb in &self.provinces[cur_p].neighbors {
                        if sc.fl_is_border[nb] && sc.fl_border_load[nb] + 1 < sc.fl_border_load[cur_p] {
                            if best_nb.map(|(_, l)| sc.fl_border_load[nb] < l).unwrap_or(true) {
                                best_nb = Some((nb, sc.fl_border_load[nb]));
                            }
                        }
                    }
                    if let Some((nb, _)) = best_nb {
                        self.divisions[di].moving_to = Some(nb);
                        self.divisions[di].move_progress = 0.0;
                        sc.fl_border_load[cur_p] = sc.fl_border_load[cur_p].saturating_sub(1);
                        sc.fl_border_load[nb] += 1;
                    }
                }
            }
            self.armies[ai].frontline_provinces = border;
        }
        self.scratch = sc;
    }

    pub fn find_division_path(&self, owner: usize, start: usize, goal: usize) -> Option<Vec<usize>> {
        use std::cmp::Reverse;
        use std::collections::BinaryHeap;
        if start == goal || start >= self.provinces.len() || goal >= self.provinces.len() {
            return None;
        }
        let n = self.provinces.len();
        let goal_own = self.provinces[goal].owner;
        let goal_friendly = self.is_friendly_territory(owner, goal);
        let goal_war = self.is_at_war(owner, goal_own);
        if !goal_friendly && !goal_war {
            return None;
        }
        let goal_is_coastal_enemy = self.provinces[goal].coastal && goal_war;

        // Список дружественных прибрежных точек посадки/высадки для морских конвойных переходов
        let friendly_ports: Vec<usize> = (0..n)
            .filter(|&pid| self.provinces[pid].coastal && self.is_friendly_territory(owner, pid))
            .collect();

        let mut dist = vec![u32::MAX; n];
        let mut parent = vec![None; n];
        let mut heap: BinaryHeap<Reverse<(u32, usize)>> = BinaryHeap::new();
        dist[start] = 0;
        heap.push(Reverse((0, start)));

        let mut found = false;
        while let Some(Reverse((d, u))) = heap.pop() {
            if d != dist[u] {
                continue;
            }
            if u == goal {
                found = true;
                break;
            }
            // 1. Сухопутные и смежные проливные переходы
            for &v in &self.provinces[u].neighbors {
                let v_friendly = self.is_friendly_territory(owner, v);
                if !v_friendly && !self.is_at_war(owner, self.provinces[v].owner) {
                    continue;
                }
                let w = if self.is_sea_crossing(u, v) {
                    24
                } else if v_friendly {
                    10
                } else {
                    16
                };
                let nd = d.saturating_add(w);
                if nd < dist[v] {
                    dist[v] = nd;
                    parent[v] = Some(u);
                    heap.push(Reverse((nd, v)));
                }
            }
            // 2. Виртуальные морские конвойные рейсы между прибрежными регионами (HoI4)
            if self.provinces[u].coastal && self.is_friendly_territory(owner, u) {
                let u_dock_bonus = if self.provinces[u].dockyards > 0 { 4 } else { 0 };
                if goal_is_coastal_enemy && goal != u {
                    let deg = self.sea_distance_deg(u, goal);
                    if deg <= 72.0 {
                        let w = (28 + (deg * 0.70) as u32).saturating_sub(u_dock_bonus).max(16);
                        let nd = d.saturating_add(w);
                        if nd < dist[goal] {
                            dist[goal] = nd;
                            parent[goal] = Some(u);
                            heap.push(Reverse((nd, goal)));
                        }
                    }
                }
                for &v in &friendly_ports {
                    if v == u || self.provinces[u].neighbors.contains(&v) {
                        continue;
                    }
                    let deg = self.sea_distance_deg(u, v);
                    if deg > 165.0 {
                        continue;
                    }
                    let v_dock_bonus = if self.provinces[v].dockyards > 0 { 4 } else { 0 };
                    let w = (26 + (deg * 0.65) as u32)
                        .saturating_sub(u_dock_bonus + v_dock_bonus)
                        .max(15);
                    let nd = d.saturating_add(w);
                    if nd < dist[v] {
                        dist[v] = nd;
                        parent[v] = Some(u);
                        heap.push(Reverse((nd, v)));
                    }
                }
            }
        }
        if !found {
            return None;
        }
        let mut path = Vec::new();
        let mut cur = goal;
        while cur != start {
            path.push(cur);
            cur = parent[cur]?;
        }
        path.reverse();
        Some(path)
    }

    pub fn issue_move_order(&mut self, player: usize, from_prov: usize, to_prov: usize) {
        if from_prov == to_prov {
            return;
        }
        let target_owner = self.provinces[to_prov].owner;
        if !self.is_friendly_territory(player, to_prov) && !self.is_at_war(player, target_owner) {
            self.push_log(format!(
                "Объявите войну {}, чтобы войти в {}!",
                self.countries[target_owner].tag, self.provinces[to_prov].name
            ));
            return;
        }
        let Some(path) = self.find_division_path(player, from_prov, to_prov) else {
            self.push_log(format!(
                "Нет доступного пути от {} до {}!",
                self.provinces[from_prov].name, self.provinces[to_prov].name
            ));
            return;
        };

        let first_step = path[0];
        let n_divs = self.divisions.iter().filter(|d| d.owner == player && d.province == from_prov).count() as u32;
        if n_divs == 0 {
            return;
        }
        let mut has_sea = false;
        let mut hostile_sea_zone: Option<(u8, usize)> = None;
        let mut prev_p = from_prov;
        for &step_p in &path {
            if self.is_sea_crossing(prev_p, step_p) {
                has_sea = true;
                let s_owner = self.provinces[step_p].owner;
                if self.is_at_war(player, s_owner) && hostile_sea_zone.is_none() {
                    let z = province_sea_zone(self.provinces[step_p].lon, self.provinces[step_p].lat);
                    hostile_sea_zone = Some((z, step_p));
                }
            }
            prev_p = step_p;
        }
        if has_sea {
            let busy = self.convoys_in_use(player);
            let total_c = self.countries[player].convoys;
            let free_c = total_c.saturating_sub(busy);
            if free_c < n_divs {
                self.push_log(format!(
                    "Не хватает свободных конвоев! Нужно {}, свободно {}/{}. Стройте конвои в «ЗАВОДЫ -> ВМФ».",
                    n_divs, free_c, total_c
                ));
                return;
            }
            if let Some((z, landing_pid)) = hostile_sea_zone {
                let pct = self.sea_zone_supremacy_pct(player, z);
                if pct < 50 {
                    self.push_log(format!(
                        "Десант в {} заблокирован! Нужно >=50% господства в «{}» (сейчас {}%). Назначьте туда флот!",
                        self.provinces[landing_pid].name,
                        sea_zone_short(z),
                        pct
                    ));
                    return;
                }
                // Боевая морская высадка тратит 1 конвой на высадочные средства
                self.countries[player].convoys = self.countries[player].convoys.saturating_sub(1);
            }
        }

        let rest_path: Vec<usize> = path[1..].to_vec();
        let steps_cnt = path.len();
        let mut ordered = 0;
        for d in &mut self.divisions {
            if d.owner == player && d.province == from_prov {
                d.moving_to = Some(first_step);
                d.move_path = rest_path.clone();
                d.move_progress = 0.0;
                ordered += 1;
            }
        }
        if ordered > 0 {
            if has_sea && hostile_sea_zone.is_some() {
                self.push_log(format!(
                    "Морской десант ({} див.): {} -> {}",
                    ordered, self.provinces[from_prov].name, self.provinces[to_prov].name
                ));
            } else if has_sea {
                self.push_log(format!(
                    "Морская переброска ({} див., конвои): {} -> {}",
                    ordered, self.provinces[from_prov].name, self.provinces[to_prov].name
                ));
            } else if steps_cnt > 1 {
                self.push_log(format!(
                    "Марш ({} див., {} пров.): {} -> {}",
                    ordered, steps_cnt, self.provinces[from_prov].name, self.provinces[to_prov].name
                ));
            } else {
                self.push_log(format!(
                    "Приказ ({} див.): {} -> {}",
                    ordered, self.provinces[from_prov].name, self.provinces[to_prov].name
                ));
            }
        }
    }

    pub fn tick_hour(&mut self, player: usize) {
        self.hour += 1;
        let mut new_day = false;
        if self.hour >= 24 {
            self.hour = 0;
            self.day += 1;
            new_day = true;
            if self.day > days_in_month(self.year, self.month) {
                self.day = 1;
                self.month += 1;
                if self.month > 12 {
                    self.month = 1;
                    self.year += 1;
                }
            }
        }

        let n = self.divisions.len();
        let num_p = self.provinces.len();
        let num_c = self.countries.len();
        let mut sc = std::mem::take(&mut self.scratch);
        sc.org_dmg.clear();
        sc.org_dmg.resize(n, 0.0);
        sc.hp_dmg.clear();
        sc.hp_dmg.resize(n, 0.0);
        sc.xp_gain.clear();
        sc.xp_gain.resize(num_c, 0.0);
        sc.ws_gain.clear();

        if sc.divs_by_prov.len() < num_p {
            sc.divs_by_prov.resize_with(num_p, Vec::new);
        }
        for v in &mut sc.divs_by_prov[..num_p] {
            v.clear();
        }
        if sc.attackers_by_target.len() < num_p {
            sc.attackers_by_target.resize_with(num_p, Vec::new);
        }
        for v in &mut sc.attackers_by_target[..num_p] {
            v.clear();
        }
        for i in 0..n {
            let cur_p = self.divisions[i].province;
            if cur_p < num_p {
                sc.divs_by_prov[cur_p].push(i);
            }
            let att_owner = self.divisions[i].owner;
            let Some(target) = self.divisions[i].moving_to else {
                self.divisions[i].entrench = (self.divisions[i].entrench + 0.08).min(10.0);
                continue;
            };
            let target_owner = self.provinces[target].owner;
            if target_owner != att_owner && !self.is_at_war(att_owner, target_owner) {
                self.divisions[i].moving_to = None;
                self.divisions[i].move_progress = 0.0;
                continue;
            }
            sc.attackers_by_target[target].push(i);
        }

        for target in 0..num_p {
            if sc.attackers_by_target[target].is_empty() {
                continue;
            }
            let first_att_owner = self.divisions[sc.attackers_by_target[target][0]].owner;
            let target_owner = self.provinces[target].owner;

            sc.defenders.clear();
            for &j in &sc.divs_by_prov[target] {
                if self.is_at_war(first_att_owner, self.divisions[j].owner) {
                    sc.defenders.push(j);
                }
            }

            if sc.defenders.is_empty() {
                let infra_mult = 0.8 + self.provinces[target].infrastructure as f32 * 0.15;
                for &i in &sc.attackers_by_target[target] {
                    let att_owner = self.divisions[i].owner;
                    let from_p = self.divisions[i].province;
                    let (att_spd, sup_save) = {
                        let t = &self.countries[att_owner].templates[self.divisions[i].template_idx];
                        (t.speed, t.supply_save)
                    };
                    let sup_mult = if self.divisions[i].supplied {
                        1.0
                    } else {
                        (0.65 + sup_save * 0.35).min(1.0)
                    };
                    if self.is_sea_crossing(from_p, target) {
                        let deg = self.sea_distance_deg(from_p, target);
                        let sea_spd = (22.0 / deg.clamp(5.5, 95.0)).clamp(0.32, 2.8) * sup_mult;
                        self.divisions[i].move_progress += sea_spd;
                    } else {
                        let base_spd = (att_spd / 5.0) * (if target_owner == att_owner { 6.5 } else { 4.2 });
                        self.divisions[i].move_progress += base_spd * infra_mult * sup_mult;
                    }
                }
            } else {
                sc.from_provs.clear();
                for &i in &sc.attackers_by_target[target] {
                    let fp = self.divisions[i].province;
                    if !sc.from_provs.contains(&fp) {
                        sc.from_provs.push(fp);
                    }
                }
                let max_width = BASE_COMBAT_WIDTH + (sc.from_provs.len().saturating_sub(1) as u32) * FLANK_COMBAT_WIDTH;

                sc.active_att.clear();
                let mut used_att_w = 0u32;
                for &i in &sc.attackers_by_target[target] {
                    let w = self.countries[self.divisions[i].owner].templates[self.divisions[i].template_idx].combat_width;
                    if used_att_w < max_width {
                        sc.active_att.push(i);
                        used_att_w += w;
                    }
                }
                let att_overwidth_pen = if used_att_w > max_width {
                    (1.0 - ((used_att_w - max_width) as f32 / max_width as f32) * 1.5).max(0.67)
                } else {
                    1.0
                };

                sc.active_def.clear();
                let mut used_def_w = 0u32;
                for &j in &sc.defenders {
                    let w = self.countries[self.divisions[j].owner].templates[self.divisions[j].template_idx].combat_width;
                    if used_def_w < max_width {
                        sc.active_def.push(j);
                        used_def_w += w;
                    }
                }
                let def_overwidth_pen = if used_def_w > max_width {
                    (1.0 - ((used_def_w - max_width) as f32 / max_width as f32) * 1.5).max(0.67)
                } else {
                    1.0
                };

                let terrain_mult = terrain_defense_bonus(self.provinces[target].terrain);
                let fort_mult = 1.0 + self.provinces[target].forts as f32 * 0.12;

                for (k, &i) in sc.active_att.iter().enumerate() {
                    let def_id = sc.active_def[k % sc.active_def.len()];
                    let att_owner = self.divisions[i].owner;
                    let def_owner = self.divisions[def_id].owner;

                    let (att_soft, att_brk, att_sup_save, att_hp_save, att_tm_atk, att_tm_brk, att_loss_m) = {
                        let c = &self.countries[att_owner];
                        let t = &c.templates[self.divisions[i].template_idx];
                        let (atk_m, _def_m, brk_m, sup_b, loss_m) = c.research.div_combat_mults(t);
                        (t.soft_attack, t.breakthrough, (t.supply_save + sup_b).min(0.85), t.hp_save, atk_m, brk_m, loss_m)
                    };
                    let (def_soft, def_def, def_sup_save, def_hp_save, def_tm_atk, def_tm_def, def_loss_m) = {
                        let c = &self.countries[def_owner];
                        let t = &c.templates[self.divisions[def_id].template_idx];
                        let (atk_m, def_m, _brk_m, sup_b, loss_m) = c.research.div_combat_mults(t);
                        (t.soft_attack, t.defense, (t.supply_save + sup_b).min(0.85), t.hp_save, atk_m, def_m, loss_m)
                    };

                    let entrench_mult = 1.0 + self.divisions[def_id].entrench * 0.05;
                    let att_sup_mult = if self.divisions[i].supplied {
                        1.0
                    } else {
                        (0.65 + att_sup_save * 0.35).min(1.0)
                    };
                    let def_sup_mult = if self.divisions[def_id].supplied {
                        1.0
                    } else {
                        (0.65 + def_sup_save * 0.35).min(1.0)
                    };

                    let (att_cas, att_air) = self.air_support_for_province(att_owner, target);
                    let (def_cas, def_air) = self.air_support_for_province(def_owner, target);
                    let (att_cmd_a, _) = self.commander_combat_bonus(self.divisions[i].army_id);
                    let (_, def_cmd_d) = self.commander_combat_bonus(self.divisions[def_id].army_id);

                    let is_amphib = self.is_sea_crossing(self.divisions[i].province, target);
                    let amphib_mult = if is_amphib {
                        let z = province_sea_zone(self.provinces[target].lon, self.provinces[target].lat);
                        let shore_bombard: f32 = self
                            .fleets
                            .iter()
                            .filter(|f| {
                                f.sea_zone == z
                                    && f.mission != NavalMission::HoldInPort
                                    && (f.owner == att_owner
                                        || self.are_allies(att_owner, f.owner)
                                        || self.are_same_imperial_bloc(att_owner, f.owner))
                            })
                            .map(|f| f.battleships as f32 * 0.04 + f.cruisers as f32 * 0.015)
                            .sum::<f32>()
                            .min(0.25);
                        0.72 + shore_bombard
                    } else {
                        1.0
                    };

                    let att_eff = (att_soft * att_tm_atk * 0.7 + att_brk * att_tm_brk * 0.3)
                        * (self.divisions[i].hp / 100.0)
                        * att_sup_mult
                        * att_overwidth_pen
                        * amphib_mult
                        * (1.0 + att_cas + att_air + att_cmd_a);
                    let def_eff = (def_soft * def_tm_atk * 0.55 + def_def * def_tm_def * 0.45)
                        * terrain_mult
                        * fort_mult
                        * entrench_mult
                        * (self.divisions[def_id].hp / 100.0)
                        * def_sup_mult
                        * def_overwidth_pen
                        * (1.0 + def_cas + def_air + def_cmd_d);

                    let dmg_to_def = (att_eff / 16.0).clamp(0.8, 7.2) * (1.0 - def_hp_save) * def_loss_m;
                    let dmg_to_att = (def_eff / 22.0).clamp(0.4, 5.2) * (1.0 - att_hp_save) * att_loss_m;
                    if self.divisions[i].org > 10.0 {
                        let ratio = att_eff / def_eff.max(1.0);
                        let adv = (ratio * 2.2).clamp(0.5, 4.2);
                        self.divisions[i].move_progress += adv;
                    }

                    sc.org_dmg[def_id] += dmg_to_def;
                    sc.hp_dmg[def_id] += dmg_to_def * 0.25;
                    sc.org_dmg[i] += dmg_to_att;
                    sc.hp_dmg[i] += dmg_to_att * 0.22;

                    sc.xp_gain[att_owner] += 0.03;
                    sc.xp_gain[def_owner] += 0.03;
                    sc.ws_gain.push((att_owner, def_owner, dmg_to_def * 0.35));
                    sc.ws_gain.push((def_owner, att_owner, dmg_to_att * 0.25));
                }
            }
        }

        for (cid, &xp) in sc.xp_gain.iter().enumerate() {
            if xp > 0.0 {
                self.countries[cid].army_xp = (self.countries[cid].army_xp + xp).min(500.0);
            }
        }
        for i in 0..sc.ws_gain.len() {
            let (e, en, pts) = sc.ws_gain[i];
            self.add_war_score(e, en, pts);
        }

        sc.captured.clear();
        for i in 0..n {
            self.divisions[i].org = (self.divisions[i].org - sc.org_dmg[i]).max(0.0);
            self.divisions[i].hp = (self.divisions[i].hp - sc.hp_dmg[i]).max(0.0);

            if self.divisions[i].org <= 5.0 {
                if self.divisions[i].moving_to.is_some() {
                    self.divisions[i].moving_to = None;
                    self.divisions[i].move_path.clear();
                    self.divisions[i].move_progress = 0.0;
                } else if sc.org_dmg[i] > 0.0 {
                    let cur = self.divisions[i].province;
                    let own = self.divisions[i].owner;
                    let friendly: Vec<usize> = self.provinces[cur]
                        .neighbors
                        .iter()
                        .copied()
                        .filter(|&nb| self.provinces[nb].owner == own)
                        .collect();
                    let retreat = friendly
                        .iter()
                        .copied()
                        .find(|&nb| {
                            !self.provinces[nb]
                                .neighbors
                                .iter()
                                .any(|&x| self.is_at_war(own, self.provinces[x].owner))
                        })
                        .or_else(|| friendly.first().copied());
                    if let Some(rp) = retreat {
                        self.divisions[i].province = rp;
                        self.divisions[i].entrench = 0.0;
                    } else {
                        self.divisions[i].hp = 0.0;
                    }
                }
            }

            if self.divisions[i].move_progress >= 100.0 {
                if let Some(target) = self.divisions[i].moving_to {
                    let owner = self.divisions[i].owner;
                    self.divisions[i].province = target;
                    self.divisions[i].move_progress = 0.0;
                    self.divisions[i].entrench = 0.0;
                    self.divisions[i].supplied = self.provinces[target].supplied;
                    if self.is_at_war(owner, self.provinces[target].owner) {
                        sc.captured.push((target, owner));
                    }
                    if !self.divisions[i].move_path.is_empty() {
                        let next_p = self.divisions[i].move_path.remove(0);
                        let can_enter = self.can_step_between(owner, target, next_p);
                        if can_enter {
                            self.divisions[i].moving_to = Some(next_p);
                        } else {
                            self.divisions[i].moving_to = None;
                            self.divisions[i].move_path.clear();
                        }
                    } else {
                        self.divisions[i].moving_to = None;
                    }
                }
            }
        }

        self.divisions.retain(|d| d.hp > 1.0);

        let mut need_supply_update = false;
        sc.touched_losers.clear();
        for ci in 0..sc.captured.len() {
            let (pid, new_owner) = sc.captured[ci];
            let old_owner = self.provinces[pid].owner;
            if old_owner != new_owner {
                if let Some(pos) = self.war_occupations.iter().position(|&(opid, _, _)| opid == pid) {
                    let orig = self.war_occupations[pos].1;
                    if new_owner == orig {
                        self.war_occupations.remove(pos);
                    } else {
                        self.war_occupations[pos].2 = new_owner;
                    }
                } else {
                    self.war_occupations.push((pid, old_owner, new_owner));
                }

                let cap_pts = 18.0 + self.provinces[pid].total_slots() as f32 * 5.0;
                self.add_war_score(new_owner, old_owner, cap_pts);

                self.provinces[pid].owner = new_owner;
                if self.provinces[pid].is_core(new_owner) {
                    self.provinces[pid].resistance = 0.0;
                    self.provinces[pid].compliance = 100.0;
                    self.provinces[pid].garrison_fill = 1.0;
                } else {
                    self.provinces[pid].resistance = 22.0;
                    self.provinces[pid].compliance = 0.0;
                    self.provinces[pid].garrison_fill = 0.0;
                }
                self.clean_province_loss_assets(pid, old_owner);
                self.map_dirty = true;
                need_supply_update = true;
                let msg = format!(
                    "{:04}-{:02}-{:02}: {} захватила регион {} (+{:.0} очк.)!",
                    self.year, self.month, self.day, self.countries[new_owner].tag, self.provinces[pid].name, cap_pts
                );
                self.push_log(msg);
                if !sc.touched_losers.iter().any(|&(l, _)| l == old_owner) {
                    sc.touched_losers.push((old_owner, new_owner));
                }
            }
        }
        let touched_losers = std::mem::take(&mut sc.touched_losers);
        self.scratch = sc;

        if need_supply_update {
            self.rebuild_econ_cache();
            self.recompute_supply();
        }
        // Проверяем капитуляцию стран, потерявших все или >=65% провинций
        for (loser, capturer) in touched_losers {
            if !self.is_country_at_war(loser) {
                continue;
            }
            let owned_now = self.country_prov_count(loser);
            let occ_from_loser = self
                .war_occupations
                .iter()
                .filter(|&&(_, orig, _)| orig == loser)
                .count();
            let prewar = owned_now + occ_from_loser;
            let capitulated = owned_now == 0 || (prewar >= 3 && occ_from_loser * 100 >= prewar * 65);
            if capitulated {
                let player_wins = loser != self.player_id
                    && (capturer == self.player_id
                        || self.are_allies(self.player_id, capturer)
                        || self.is_at_war(self.player_id, loser));
                if player_wins {
                    if self.peace_conf.is_none() {
                        self.open_peace_conference(self.player_id, loser, true);
                    }
                } else {
                    self.auto_resolve_ai_peace(capturer, loser);
                }
            }
        }
        if need_supply_update || self.hour % 4 == 0 {
            self.run_frontlines();
        }

        if new_day {
            self.tick_day(player);
        }
    }

    fn tick_day(&mut self, player: usize) {
        if self.supply_dirty {
            self.recompute_supply();
        } else {
            let num_p = self.provinces.len();
            for d in &mut self.divisions {
                if d.province < num_p {
                    d.supplied = self.provinces[d.province].supplied;
                }
            }
        }
        let num_c = self.countries.len();
        let mut completed_logs: Vec<String> = Vec::new();
        let mut built_econ = false;
        let mut focus_res_added = false;

        for cid in 0..num_c {
            if self.country_prov_count(cid) == 0 {
                continue;
            }
            if let Some(_ov) = self.countries[cid].overlord {
                let gain = match self.countries[cid].autonomy {
                    AutonomyLevel::Dominion => 0.35,
                    AutonomyLevel::Protectorate => 0.25,
                    AutonomyLevel::Colony => 0.12,
                    AutonomyLevel::Puppet => 0.05,
                };
                self.countries[cid].autonomy_pts = (self.countries[cid].autonomy_pts + gain).min(1000.0);
            }
            self.clamp_prod_lines(cid);
            let (_civ, _mil) = self.country_factories(cid);
            let docks = self.country_dockyards(cid);
            let daily_mp = self.daily_manpower_gain(cid);
            let at_war = self.is_country_at_war(cid);
            {
                let c = &mut self.countries[cid];
                // Постройка конвоев на военных верфях (как в HoI4)
                if c.convoy_prod_on && docks > 0 {
                    c.convoy_progress += docks as f32 * 0.55;
                    while c.convoy_progress >= 1.0 {
                        c.convoy_progress -= 1.0;
                        c.convoys = c.convoys.saturating_add(1);
                    }
                }
                let (adv_pp, adv_prod, adv_xp, adv_stab, adv_ws) = c.advisor_totals();
                let tr_m = c.trade_law.prod_mult();
                c.manpower += daily_mp;
                c.pp = (c.pp + 0.65 + adv_pp).clamp(0.0, 9999.0);
                c.army_xp = (c.army_xp + adv_xp).min(500.0);
                if at_war {
                    c.army_xp = (c.army_xp + 0.15).min(500.0);
                    c.war_support = (c.war_support + 0.06 + adv_ws).clamp(15.0, 100.0);
                    c.stability = (c.stability - 0.015 + adv_stab).clamp(15.0, 100.0);
                } else {
                    c.stability = (c.stability + 0.025 + adv_stab).clamp(15.0, 95.0);
                    c.war_support = (c.war_support - 0.01 + adv_ws).clamp(15.0, 100.0);
                }

                let out_m = c.research.factory_output_mult() * c.econ_prod_mult() * (1.0 + adv_prod).max(0.50);
                let eff_g = c.research.factory_eff_gain_mult();
                if c.line_rifles > 0 {
                    c.eff_rifles = (c.eff_rifles + 0.0022 * eff_g).min(1.0);
                    c.rifles += c.line_rifles as f32 * 4.5 * c.eff_rifles * tr_m * out_m;
                }
                if c.line_artillery > 0 {
                    c.eff_artillery = (c.eff_artillery + 0.0020 * eff_g).min(1.0);
                    c.artillery += c.line_artillery as f32 * 0.85 * c.eff_artillery * tr_m * out_m;
                }
                if c.line_support > 0 {
                    c.eff_support = (c.eff_support + 0.0020 * eff_g).min(1.0);
                    c.support += c.line_support as f32 * 1.4 * c.eff_support * tr_m * out_m;
                }
                if c.line_planes > 0 {
                    c.eff_planes = (c.eff_planes + 0.0018 * eff_g).min(1.0);
                    c.planes += c.line_planes as f32 * 0.45 * c.eff_planes * tr_m * out_m;
                }
            }

            let mut free_civ = self.available_civ(cid);
            let mut q = std::mem::take(&mut self.countries[cid].build_queue);
            for order in &mut q {
                if free_civ == 0 {
                    break;
                }
                if self.provinces[order.province].owner != cid || order.count == 0 {
                    continue;
                }
                let used = free_civ.min(15);
                free_civ -= used;
                let rate = self.daily_build_rate(order.province, used);
                order.progress += rate;

                while order.count > 0 && order.progress >= order.cost {
                    order.progress -= order.cost;
                    order.count -= 1;

                    let p = &mut self.provinces[order.province];
                    let built = match order.kind {
                        BuildKind::CivFactory => {
                            if p.used_slots() < p.total_slots() {
                                p.civ_factories += 1;
                                true
                            } else {
                                order.count = 0;
                                false
                            }
                        }
                        BuildKind::MilFactory => {
                            if p.used_slots() < p.total_slots() {
                                p.mil_factories += 1;
                                true
                            } else {
                                order.count = 0;
                                false
                            }
                        }
                        BuildKind::Dockyard => {
                            if p.coastal && p.used_slots() < p.total_slots() {
                                p.dockyards += 1;
                                true
                            } else {
                                order.count = 0;
                                false
                            }
                        }
                        BuildKind::Infrastructure => {
                            if p.infrastructure < 5 {
                                p.infrastructure += 1;
                                if p.infrastructure >= 5 {
                                    order.count = 0;
                                }
                                true
                            } else {
                                order.count = 0;
                                false
                            }
                        }
                        BuildKind::Fort => {
                            if p.forts < 5 {
                                p.forts += 1;
                                if p.forts >= 5 {
                                    order.count = 0;
                                } else {
                                    order.cost = order.kind.base_cost() + p.forts as f32 * 600.0;
                                }
                                true
                            } else {
                                order.count = 0;
                                false
                            }
                        }
                        BuildKind::Airbase => {
                            if p.airbase < 5 {
                                p.airbase += 1;
                                if p.airbase >= 5 {
                                    order.count = 0;
                                }
                                true
                            } else {
                                order.count = 0;
                                false
                            }
                        }
                    };

                    if built && order.kind.uses_factory_slot() {
                        built_econ = true;
                    }
                    if built && matches!(order.kind, BuildKind::Infrastructure) {
                        self.supply_dirty = true;
                    }
                    if built && cid == player {
                        completed_logs.push(format!(
                            "{:04}-{:02}-{:02}: Построено — {} ({})",
                            self.year, self.month, self.day, order.kind.label(), p.name
                        ));
                    }
                    if order.kind.uses_factory_slot() && p.used_slots() >= p.total_slots() {
                        order.count = 0;
                    }
                }
            }
            q.retain(|o| o.count > 0 && self.provinces[o.province].owner == cid);
            self.countries[cid].build_queue = q;

            let mut tq = std::mem::take(&mut self.countries[cid].train_queue);
            for ord in &mut tq {
                if ord.count == 0 || self.provinces[ord.deploy_province].owner != cid {
                    ord.count = 0;
                    continue;
                }
                let t = self.countries[cid].templates[ord.template_idx].clone();
                if !ord.equipped {
                    let c = &mut self.countries[cid];
                    if c.manpower >= t.req_manpower
                        && c.rifles >= t.req_rifles
                        && c.artillery >= t.req_artillery
                        && c.support >= t.req_support
                    {
                        c.manpower -= t.req_manpower;
                        c.rifles -= t.req_rifles;
                        c.artillery -= t.req_artillery;
                        c.support -= t.req_support;
                        ord.equipped = true;
                    }
                }
                if ord.equipped {
                    ord.progress += 1.0;
                    if ord.progress >= t.train_days {
                        ord.progress = 0.0;
                        ord.equipped = false;
                        ord.count -= 1;
                        self.divisions.push(Division {
                            owner: cid,
                            template_idx: ord.template_idx,
                            province: ord.deploy_province,
                            hp: 100.0,
                            org: t.max_org * 0.85,
                            entrench: 0.0,
                            supplied: self.provinces[ord.deploy_province].supplied,
                            moving_to: None,
                            move_path: Vec::new(),
                            move_progress: 0.0,
                            army_id: None,
                        });
                        if cid == player {
                            completed_logs.push(format!(
                                "{:04}-{:02}-{:02}: Развёрнута дивизия ({}) — {}",
                                self.year, self.month, self.day, t.name, self.provinces[ord.deploy_province].name
                            ));
                        }
                    }
                }
            }
            tq.retain(|o| o.count > 0);
            self.countries[cid].train_queue = tq;

            if docks > 0 {
                let mut nq = std::mem::take(&mut self.countries[cid].naval_queue);
                if let Some(first) = nq.first_mut() {
                    let used_d = docks.min(10);
                    first.progress += used_d as f32 * 22.0;
                    while first.count > 0 && first.progress >= first.cost {
                        let mp = first.kind.manpower();
                        if self.countries[cid].manpower < mp {
                            first.progress = first.cost;
                            break;
                        }
                        self.countries[cid].manpower -= mp;
                        first.progress -= first.cost;
                        first.count -= 1;
                        let kind = first.kind;

                        if let Some(fl) = self.fleets.iter_mut().find(|f| f.owner == cid) {
                            match kind {
                                ShipKind::Destroyer => fl.destroyers += 1,
                                ShipKind::Cruiser => fl.cruisers += 1,
                                ShipKind::Battleship => fl.battleships += 1,
                            }
                        } else if let Some(port) = self
                            .provinces
                            .iter()
                            .enumerate()
                            .filter(|(_, p)| p.owner == cid && p.coastal)
                            .max_by_key(|(_, p)| p.dockyards * 10 + p.used_slots())
                            .map(|(i, _)| i)
                        {
                            let z = province_sea_zone(self.provinces[port].lon, self.provinces[port].lat);
                            self.fleets.push(Fleet {
                                owner: cid,
                                name: "Главная эскадра".to_string(),
                                port_province: port,
                                sea_zone: z,
                                mission: NavalMission::Patrol,
                                destroyers: u32::from(kind == ShipKind::Destroyer),
                                cruisers: u32::from(kind == ShipKind::Cruiser),
                                battleships: u32::from(kind == ShipKind::Battleship),
                                damage: 0.0,
                            });
                        }

                        if cid == player {
                            completed_logs.push(format!(
                                "{:04}-{:02}-{:02}: Спущен на воду — {} ({})",
                                self.year, self.month, self.day, kind.label(), self.countries[cid].tag
                            ));
                        }
                    }
                }
                nq.retain(|o| o.count > 0);
                self.countries[cid].naval_queue = nq;
            }

            for cd in &mut self.countries[cid].decision_cd {
                if *cd > 0 {
                    *cd -= 1;
                }
            }
            if let Some(fi) = self.countries[cid].active_focus {
                let f = focuses_for_country(cid)[fi as usize];
                self.countries[cid].focus_progress += 1.0;
                if self.countries[cid].focus_progress >= f.days as f32 {
                    self.countries[cid].active_focus = None;
                    self.countries[cid].focus_progress = 0.0;
                    self.countries[cid].focus_done |= 1u128 << f.idx;
                    for &rw in f.rewards {
                        match rw {
                            FocusReward::Pp(v) => self.countries[cid].pp += v,
                            FocusReward::Stab(v) => self.countries[cid].stability = (self.countries[cid].stability + v).clamp(0.0, 100.0),
                            FocusReward::WarSup(v) => self.countries[cid].war_support = (self.countries[cid].war_support + v).clamp(0.0, 100.0),
                            FocusReward::ArmyXp(v) => self.countries[cid].army_xp += v,
                            FocusReward::Rifles(v) => self.countries[cid].rifles += v,
                            FocusReward::Artillery(v) => self.countries[cid].artillery += v,
                            FocusReward::ResearchSlot => { self.countries[cid].research.grant_slot(); }
                            FocusReward::ImproveEconSpirit => {
                                self.countries[cid].econ_spirit_lvl = (self.countries[cid].econ_spirit_lvl + 1).clamp(-1, 2);
                            }
                            FocusReward::ImproveArmySpirit => {
                                self.countries[cid].army_spirit_lvl = (self.countries[cid].army_spirit_lvl + 1).clamp(-1, 2);
                            }
                            FocusReward::PartyPop { ideo, delta } => {
                                let target = match ideo {
                                    0 => Ideology::Monarchist,
                                    1 => Ideology::Democratic,
                                    2 => Ideology::Communist,
                                    _ => Ideology::Nationalist,
                                };
                                self.countries[cid].shift_party_pop(target, delta);
                            }
                            FocusReward::Resource { kind, amount } => {
                                if let Some(pid) = self.provinces.iter().enumerate().filter(|(_, p)| p.owner == cid).max_by_key(|(_, p)| p.civ_factories).map(|(i, _)| i) {
                                    match kind {
                                        0 => self.provinces[pid].coal = self.provinces[pid].coal.saturating_add(amount),
                                        1 => self.provinces[pid].oil = self.provinces[pid].oil.saturating_add(amount),
                                        2 => self.provinces[pid].iron = self.provinces[pid].iron.saturating_add(amount),
                                        3 => self.provinces[pid].rubber = self.provinces[pid].rubber.saturating_add(amount),
                                        4 => self.provinces[pid].tungsten = self.provinces[pid].tungsten.saturating_add(amount),
                                        _ => self.provinces[pid].aluminum = self.provinces[pid].aluminum.saturating_add(amount),
                                    }
                                    focus_res_added = true;
                                }
                            }
                        }
                    }
                    self.push_log(format!("{}: завершён фокус «{}»!", self.countries[cid].name, f.title));
                }
            }
            let done_techs = self.countries[cid].research.tick_day();
            for tid in done_techs {
                let bonus_add = industry_bonus_slots_gain(tid);
                if bonus_add > 0 {
                    for p in &mut self.provinces {
                        if p.owner == cid && p.is_core(cid) && p.max_slots >= 3 {
                            p.bonus_slots += bonus_add;
                        }
                    }
                }
                if cid == player {
                    let tname = tech_def(tid).name;
                    self.tech_alert_count = self.tech_alert_count.saturating_add(1);
                    self.tech_alert_title = format!("{} ({})", tname, tech_def(tid).year);
                    completed_logs.push(format!(
                        "{:04}-{:02}-{:02}: Изучено — {} ({})",
                        self.year, self.month, self.day, tname, tech_def(tid).year
                    ));
                }
            }
        }

        if built_econ || focus_res_added {
            self.rebuild_econ_cache();
        }

        // Ежедневный расчёт гарнизонов, сопротивления и подчинения на ненациональных территориях (HoI4)
        let num_p = self.provinces.len();
        let mut any_occ_changed = false;
        for pid in 0..num_p {
            let cid = self.provinces[pid].owner;
            if self.provinces[pid].is_core(cid) {
                self.provinces[pid].resistance = 0.0;
                self.provinces[pid].compliance = 100.0;
                self.provinces[pid].garrison_fill = 1.0;
                continue;
            }
            let law = self.countries[cid].occupation_law;
            let slots_f = self.provinces[pid].total_slots().max(1) as f32;
            let cur_res = self.provinces[pid].resistance;
            let cur_comp = self.provinces[pid].compliance;
            let cur_fill = self.provinces[pid].garrison_fill;

            let war_with_core = self.provinces[pid]
                .cores
                .iter()
                .any(|&core_c| core_c != cid && self.is_at_war(cid, core_c));

            let req_mp = (0.18 + slots_f * 0.06) * law.garrison_mult() * (1.0 + cur_res * 0.008);
            let req_rif = req_mp * 12.0;

            // Пополнение гарнизона + небольшие ежедневные потери от партизан
            let refill_gap = (1.0 - cur_fill).max(0.0);
            let part_attr = if cur_res > 12.0 { (cur_res / 100.0) * 0.035 } else { 0.004 };
            let need_mp = req_mp * (refill_gap * 0.35 + part_attr);
            let need_rif = req_rif * (refill_gap * 0.35 + part_attr);

            let new_fill = if self.countries[cid].manpower >= need_mp && self.countries[cid].rifles >= need_rif {
                self.countries[cid].manpower -= need_mp;
                self.countries[cid].rifles -= need_rif;
                (cur_fill + 0.25).min(1.0)
            } else {
                let mp_r = if need_mp > 0.001 { (self.countries[cid].manpower / need_mp).clamp(0.0, 1.0) } else { 1.0 };
                let rif_r = if need_rif > 0.001 { (self.countries[cid].rifles / need_rif).clamp(0.0, 1.0) } else { 1.0 };
                let ratio = mp_r.min(rif_r);
                self.countries[cid].manpower = (self.countries[cid].manpower - need_mp * ratio).max(0.0);
                self.countries[cid].rifles = (self.countries[cid].rifles - need_rif * ratio).max(0.0);
                (cur_fill * 0.88 + ratio * 0.12).clamp(0.0, 1.0)
            };

            let base_res: f32 = if war_with_core { 48.0 } else { 28.0 };
            let shortage_pen: f32 = if new_fill < 0.85 { (0.85 - new_fill) * 45.0 } else { 0.0 };
            let target_res = (base_res + shortage_pen - law.resistance_reduction() * new_fill - cur_comp * 0.40)
                .clamp(0.0, 100.0);
            let next_res = (cur_res + (target_res - cur_res) * 0.06).clamp(0.0, 100.0);
            let comp_step = law.compliance_gain()
                * (0.35 + 0.65 * new_fill)
                * (1.0 - next_res / 140.0).max(0.15);
            let next_comp = (cur_comp + comp_step).clamp(0.0, 100.0);

            if (next_comp - cur_comp).abs() > 1e-4
                || (next_res - cur_res).abs() > 1e-4
                || (new_fill - cur_fill).abs() > 1e-4
            {
                any_occ_changed = true;
            }
            self.provinces[pid].garrison_fill = new_fill;
            self.provinces[pid].resistance = next_res;
            self.provinces[pid].compliance = next_comp;

            if cid == player && next_res >= 75.0 && self.day % 12 == 0 {
                completed_logs.push(format!(
                    "ПАРТИЗАНЫ! В регионе {} сопротивление {:.0}% — усильте закон оккупации!",
                    self.provinces[pid].name, next_res
                ));
            }
        }
        if any_occ_changed {
            self.rebuild_econ_cache();
        }

        for l in completed_logs {
            self.push_log(l);
        }

        for d in &mut self.divisions {
            let (max_org, sup_save, sig_org, log_save) = {
                let c = &self.countries[d.owner];
                let t = &c.templates[d.template_idx];
                (
                    t.max_org + c.research.max_org_bonus(),
                    t.supply_save,
                    c.research.signal_org_regen_mult(),
                    c.research.support_log_bonus() + c.research.cargo_air_supply_save(),
                )
            };
            let tot_sup_save = (sup_save + log_save).min(0.85);
            if !d.supplied {
                d.org = (d.org - 2.2 * (1.0 - tot_sup_save)).max(10.0);
                d.hp = (d.hp - 0.6 * (1.0 - tot_sup_save)).max(15.0);
            } else if d.moving_to.is_none() {
                d.org = (d.org + 5.0 * sig_org).min(max_org);
                if d.hp < 100.0 && self.countries[d.owner].manpower >= 0.5 && self.countries[d.owner].rifles >= 2.0 {
                    d.hp = (d.hp + 2.0).min(100.0);
                    self.countries[d.owner].manpower -= 0.2;
                    self.countries[d.owner].rifles -= 2.0;
                }
            }
        }

        // Ежедневный ремонт повреждённых эскадр в портах и автоотход при критических повреждениях
        let mut repair_logs: Vec<String> = Vec::new();
        for f in &mut self.fleets {
            if f.mission == NavalMission::HoldInPort && f.damage > 0.0 {
                let rate = if self.provinces[f.port_province].dockyards > 0 { 9.0 } else { 4.0 };
                f.damage = (f.damage - rate).max(0.0);
            } else if f.damage >= 82.0 {
                f.mission = NavalMission::HoldInPort;
                if f.owner == player {
                    repair_logs.push(format!(
                        "{:04}-{:02}-{:02}: «{}» отошла в порт {} на ремонт.",
                        self.year, self.month, self.day, f.name, self.provinces[f.port_province].name
                    ));
                }
            }
        }
        for l in repair_logs {
            self.push_log(l);
        }

        // Тактические морские сражения HoI4 и перехват конвоев каждые 2 дня по каждой морской зоне
        if self.day % 2 == 0 {
            let f_len = self.fleets.len();
            let mut dd_loss = vec![0u32; f_len];
            let mut ca_loss = vec![0u32; f_len];
            let mut bb_loss = vec![0u32; f_len];
            let mut dmg_add = vec![0.0f32; f_len];
            let mut nav_ws: Vec<(usize, usize, f32)> = Vec::new();
            let mut nav_logs: Vec<String> = Vec::new();
            let mut latest_report: Option<NavalBattleReport> = None;
            let date_s = format!("{:04}-{:02}-{:02}", self.year, self.month, self.day);

            for zone in 0..(SEA_ZONE_COUNT as u8) {
                // Фаза А: Эскадренный бой (Охранение DD/CA, ГК BB/CA, торпедный прорыв против неприкрытых BB)
                let mut fought_in_zone = false;
                for i in 0..f_len {
                    if self.fleets[i].sea_zone != zone
                        || self.fleets[i].mission == NavalMission::HoldInPort
                        || self.fleets[i].total_ships() == 0
                    {
                        continue;
                    }
                    for j in (i + 1)..f_len {
                        if self.fleets[j].sea_zone != zone
                            || self.fleets[j].mission == NavalMission::HoldInPort
                            || self.fleets[j].total_ships() == 0
                        {
                            continue;
                        }
                        let a = self.fleets[i].owner;
                        let b = self.fleets[j].owner;
                        if !self.is_at_war(a, b) {
                            continue;
                        }
                        // Рейдерство без поддержки пытается уйти от ударной эскадры, если нет патруля
                        let fa = &self.fleets[i];
                        let fb = &self.fleets[j];
                        let scr_a = fa.screening_pct() as f32 / 100.0;
                        let scr_b = fb.screening_pct() as f32 / 100.0;
                        let tech_a = self.countries[a].research.naval_power_mult();
                        let tech_b = self.countries[b].research.naval_power_mult();

                        let light_a = (fa.destroyers as f32 * 1.2 + fa.cruisers as f32 * 2.4) * tech_a;
                        let heavy_a = (fa.battleships as f32 * 6.5 + fa.cruisers as f32 * 1.8) * tech_a;
                        let torp_a = (fa.destroyers as f32 * 2.2) * tech_a * (0.20 + 0.80 * (1.0 - scr_b));

                        let light_b = (fb.destroyers as f32 * 1.2 + fb.cruisers as f32 * 2.4) * tech_b;
                        let heavy_b = (fb.battleships as f32 * 6.5 + fb.cruisers as f32 * 1.8) * tech_b;
                        let torp_b = (fb.destroyers as f32 * 2.2) * tech_b * (0.20 + 0.80 * (1.0 - scr_a));

                        let pow_a = (light_a + heavy_a + torp_a) * (1.0 - fa.damage.clamp(0.0, 90.0) * 0.005);
                        let pow_b = (light_b + heavy_b + torp_b) * (1.0 - fb.damage.clamp(0.0, 90.0) * 0.005);

                        let ratio_ab = pow_a / pow_b.max(1.0);
                        let ratio_ba = pow_b / pow_a.max(1.0);
                        dmg_add[i] += (12.0 + ratio_ba * 11.0).clamp(10.0, 34.0);
                        dmg_add[j] += (12.0 + ratio_ab * 11.0).clamp(10.0, 34.0);

                        let (win_idx, lose_idx, win_c, lose_c, win_ratio, lose_scr, torp_hit) =
                            if pow_a >= pow_b {
                                (i, j, a, b, ratio_ab, scr_b, torp_a)
                            } else {
                                (j, i, b, a, ratio_ba, scr_a, torp_b)
                            };
                        let loser = &self.fleets[lose_idx];
                        let mut s_dd = 0u32;
                        let mut s_ca = 0u32;
                        let mut s_bb = 0u32;
                        if win_ratio > 1.08 && loser.destroyers > dd_loss[lose_idx] {
                            s_dd = if win_ratio > 1.85 && loser.destroyers > 2 { 2 } else { 1 };
                            dd_loss[lose_idx] += s_dd;
                        }
                        if win_ratio > 1.40 && loser.cruisers > ca_loss[lose_idx] {
                            s_ca = 1;
                            ca_loss[lose_idx] += 1;
                        }
                        if (lose_scr < 0.75 && torp_hit > 6.0 && loser.battleships > bb_loss[lose_idx])
                            || (win_ratio > 1.95 && loser.damage + dmg_add[lose_idx] >= 65.0 && loser.battleships > bb_loss[lose_idx])
                        {
                            s_bb = 1;
                            bb_loss[lose_idx] += 1;
                        }
                        let ws_pts = s_dd as f32 * 12.0 + s_ca as f32 * 28.0 + s_bb as f32 * 60.0 + 8.0;
                        nav_ws.push((win_c, lose_c, ws_pts));
                        self.countries[win_c].army_xp = (self.countries[win_c].army_xp + 1.5).min(500.0);
                        self.countries[lose_c].army_xp = (self.countries[lose_c].army_xp + 0.8).min(500.0);

                        let wt = self.countries[win_c].tag;
                        let lt = self.countries[lose_c].tag;
                        let sum = format!(
                            "{}: {} разбил {} (-{} ЭСМ, -{} КР, -{} ЛК)",
                            sea_zone_short(zone), wt, lt, s_dd, s_ca, s_bb
                        );
                        if win_c == player || lose_c == player || s_bb > 0 || s_ca > 0 {
                            nav_logs.push(format!("{} [ВМФ]: {}", date_s, sum));
                        }
                        latest_report = Some(NavalBattleReport {
                            date: date_s.clone(),
                            sea_zone: zone,
                            winner_tag: wt,
                            loser_tag: lt,
                            sunk_dd: s_dd,
                            sunk_ca: s_ca,
                            sunk_bb: s_bb,
                            convoys_sunk: 0,
                            summary: sum,
                        });
                        let _ = win_idx;
                        fought_in_zone = true;
                        break;
                    }
                    if fought_in_zone {
                        break;
                    }
                }

                // Фаза Б: Рейдерство конвоев (ConvoyRaiding) против эскорта (ConvoyEscort / Patrol)
                for ri in 0..f_len {
                    if self.fleets[ri].sea_zone != zone || self.fleets[ri].mission != NavalMission::ConvoyRaiding {
                        continue;
                    }
                    let raider = self.fleets[ri].owner;
                    let mut target_opt: Option<usize> = None;
                    for d in &self.divisions {
                        if self.is_at_war(raider, d.owner) {
                            if let Some(t) = d.moving_to {
                                if self.is_sea_crossing(d.province, t)
                                    && province_sea_zone(self.provinces[t].lon, self.provinces[t].lat) == zone
                                {
                                    target_opt = Some(d.owner);
                                    break;
                                }
                            }
                        }
                    }
                    if target_opt.is_none() {
                        target_opt = self
                            .provinces
                            .iter()
                            .find(|p| {
                                p.coastal
                                    && self.is_at_war(raider, p.owner)
                                    && province_sea_zone(p.lon, p.lat) == zone
                                    && self.countries[p.owner].convoys > 0
                            })
                            .map(|p| p.owner);
                    }
                    let Some(victim) = target_opt else { continue; };
                    let escort_pwr: f32 = self
                        .fleets
                        .iter()
                        .filter(|f| {
                            f.sea_zone == zone
                                && (f.mission == NavalMission::ConvoyEscort || f.mission == NavalMission::Patrol)
                                && (f.owner == victim
                                    || self.are_allies(victim, f.owner)
                                    || self.are_same_imperial_bloc(victim, f.owner))
                        })
                        .map(|f| f.naval_power_with(&self.countries[f.owner].ship_templates))
                        .sum();
                    let raider_pwr = self.fleets[ri].naval_power_with(&self.countries[raider].ship_templates);
                    if escort_pwr > raider_pwr * 1.1 {
                        dmg_add[ri] += 8.0;
                        continue;
                    }
                    let sunk_c = (1 + (self.fleets[ri].destroyers / 5)).min(3).min(self.countries[victim].convoys);
                    if sunk_c > 0 {
                        self.countries[victim].convoys = self.countries[victim].convoys.saturating_sub(sunk_c);
                        let mut hit_troops = false;
                        for d in &mut self.divisions {
                            if d.owner == victim {
                                if let Some(t) = d.moving_to {
                                    let cross = !self.provinces[d.province].neighbors.contains(&t)
                                        || d.province == 182
                                        || t == 182;
                                    if cross && province_sea_zone(self.provinces[t].lon, self.provinces[t].lat) == zone {
                                        d.hp = (d.hp - 14.0).max(5.0);
                                        d.org = (d.org - 18.0).max(5.0);
                                        hit_troops = true;
                                    }
                                }
                            }
                        }
                        let rt = self.countries[raider].tag;
                        let vt = self.countries[victim].tag;
                        let sum = if hit_troops {
                            format!("{}: рейд {} потопил {} конв. {} (удар по десанту!)", sea_zone_short(zone), rt, sunk_c, vt)
                        } else {
                            format!("{}: рейд {} потопил {} конв. {}", sea_zone_short(zone), rt, sunk_c, vt)
                        };
                        if raider == player || victim == player {
                            nav_logs.push(format!("{} [РЕЙД]: {}", date_s, sum));
                        }
                        latest_report = Some(NavalBattleReport {
                            date: date_s.clone(),
                            sea_zone: zone,
                            winner_tag: rt,
                            loser_tag: vt,
                            sunk_dd: 0,
                            sunk_ca: 0,
                            sunk_bb: 0,
                            convoys_sunk: sunk_c,
                            summary: sum,
                        });
                    }
                }
            }

            for i in 0..f_len {
                self.fleets[i].destroyers = self.fleets[i].destroyers.saturating_sub(dd_loss[i]);
                self.fleets[i].cruisers = self.fleets[i].cruisers.saturating_sub(ca_loss[i]);
                self.fleets[i].battleships = self.fleets[i].battleships.saturating_sub(bb_loss[i]);
                self.fleets[i].damage = (self.fleets[i].damage + dmg_add[i]).clamp(0.0, 98.0);
            }
            self.fleets.retain(|f| f.total_ships() > 0);
            for (e, en, pts) in nav_ws {
                self.add_war_score(e, en, pts);
            }
            if let Some(rep) = latest_report {
                self.last_naval_battle = Some(rep);
            }
            for l in nav_logs {
                self.push_log(l);
            }
        }

        let mut pending_wars = Vec::new();
        let mut pending_logs = Vec::new();
        for (ev, fired) in &mut self.events {
            if !*fired
                && self.year >= ev.year
                && (self.year > ev.year
                    || self.month > ev.month
                    || (self.month == ev.month && self.day >= ev.day))
            {
                *fired = true;
                pending_logs.push(format!(
                    "{:04}-{:02}-{:02} [СОБЫТИЕ]: {}",
                    self.year, self.month, self.day, ev.title
                ));
                if let Some(w) = ev.war {
                    pending_wars.push(w);
                }
            }
        }
        let korea_annex = pending_logs.iter().any(|l| l.contains("аннексировала Корею"));
        for l in pending_logs {
            self.push_log(l);
        }
        if korea_annex && self.is_subject_of(60, 8) && player != 60 {
            self.integrate_country_into(8, 60, false);
            self.push_log("Корейская империя присоединена к Японской империи!".to_string());
        }
        for (a, b) in pending_wars {
            self.declare_war(a, b);
        }

        let occ_ws_snap: Vec<(usize, usize)> = self
            .war_occupations
            .iter()
            .filter(|&&(_, orig, occ)| self.is_at_war(occ, orig))
            .map(|&(_, orig, occ)| (occ, orig))
            .collect();
        for (occ, orig) in occ_ws_snap {
            self.add_war_score(occ, orig, 0.4);
        }

        // Ежедневное улучшение отношений (+2/д до +100)
        let mut active_imp = std::mem::take(&mut self.improving_relations);
        let mut finished_imp_logs = Vec::new();
        active_imp.retain(|&(actor, target)| {
            if self.is_at_war(actor, target) {
                return false;
            }
            let cur = self.get_relation(actor, target);
            if cur >= 100 {
                return false;
            }
            let next = (cur + 2).min(100);
            self.set_relation(actor, target, next);
            if next >= 100 {
                if actor == player {
                    finished_imp_logs.push(format!(
                        "Отношения с {} достигли максимума (+100)!",
                        self.c_ins(target)
                    ));
                }
                return false;
            }
            true
        });
        self.improving_relations = active_imp;
        for msg in finished_imp_logs {
            self.push_log(msg);
        }

        // Прогресс оправдания целей войны
        let mut done_goals: Vec<(usize, usize)> = Vec::new();
        let mut active_just = std::mem::take(&mut self.justifications);
        active_just.retain_mut(|j| {
            if self.is_at_war(j.actor, j.target)
                || self.are_allies(j.actor, j.target)
                || self.has_nap(j.actor, j.target)
            {
                return false;
            }
            j.days_done += 1;
            if j.days_done >= j.days_total {
                done_goals.push((j.actor, j.target));
                false
            } else {
                true
            }
        });
        self.justifications = active_just;
        for (actor, target) in done_goals {
            if !self.has_war_goal(actor, target) {
                self.war_goals.push((actor, target, 365));
            }
            let body = format!(
                "Цель войны {} против {} готова (действует 1 год)!",
                self.c_gen(actor),
                self.c_gen(target)
            );
            self.push_log(body.clone());
            self.push_diplo_notice(
                DiploNoticeKind::WarGoal,
                actor,
                Some(target),
                "ЦЕЛЬ ВОЙНЫ ГОТОВА",
                body,
            );
        }

        // Срок действия готовых целей войны
        let mut expired_logs = Vec::new();
        let mut wg_list = std::mem::take(&mut self.war_goals);
        wg_list.retain_mut(|(actor, target, days_left)| {
            if self.is_at_war(*actor, *target) || self.are_allies(*actor, *target) {
                return false;
            }
            if *days_left <= 1 {
                if *actor == player {
                    expired_logs.push(format!(
                        "Срок цели войны против {} истёк.",
                        self.c_gen(*target)
                    ));
                }
                false
            } else {
                *days_left -= 1;
                true
            }
        });
        self.war_goals = wg_list;
        for msg in expired_logs {
            self.push_log(msg);
        }

        if self.day % 3 == 0 {
            self.run_ai(player);
        }
    }

    fn run_ai(&mut self, player: usize) {
        let num_c = self.countries.len();
        let mut sc = std::mem::take(&mut self.scratch);
        sc.ai_div_counts.clear();
        sc.ai_div_counts.resize(num_c, 0);
        for d in &self.divisions {
            if d.owner < num_c {
                sc.ai_div_counts[d.owner] += 1;
            }
        }
        sc.ai_first_prov.clear();
        sc.ai_first_prov.resize(num_c, None);
        for (pid, p) in self.provinces.iter().enumerate() {
            if p.owner < num_c && sc.ai_first_prov[p.owner].is_none() {
                sc.ai_first_prov[p.owner] = Some(pid);
            }
        }
        for cid in 0..num_c {
            if cid == player || self.country_prov_count(cid) == 0 {
                continue;
            }
            let free_m = self.free_mil(cid);
            if free_m > 0 {
                let c = &mut self.countries[cid];
                if c.line_rifles <= c.line_artillery * 3 {
                    c.line_rifles += free_m;
                } else {
                    c.line_artillery += free_m;
                }
            }
            if self.countries[cid].build_queue.is_empty() {
                let build_prov = self
                    .provinces
                    .iter()
                    .enumerate()
                    .filter(|&(pid, p)| p.owner == cid && self.free_building_slots(cid, pid) > 0)
                    .max_by_key(|(_, p)| (p.infrastructure as u32) * 10 + p.total_slots())
                    .map(|(pid, _)| pid);

                if let Some(pid) = build_prov {
                    let kind = if self.is_country_at_war(cid) {
                        BuildKind::MilFactory
                    } else if self.day % 2 == 0 {
                        BuildKind::CivFactory
                    } else {
                        BuildKind::MilFactory
                    };
                    self.countries[cid].build_queue.push(BuildOrder {
                        province: pid,
                        kind,
                        count: 1,
                        progress: 0.0,
                        cost: kind.base_cost(),
                    });
                } else if let Some(pid) = self
                    .provinces
                    .iter()
                    .position(|p| p.owner == cid && p.infrastructure < 5)
                {
                    let kind = BuildKind::Infrastructure;
                    self.countries[cid].build_queue.push(BuildOrder {
                        province: pid,
                        kind,
                        count: 1,
                        progress: 0.0,
                        cost: kind.base_cost(),
                    });
                }
            }
            if self.countries[cid].train_queue.is_empty()
                && sc.ai_div_counts[cid] < MAX_AI_DIVISIONS
                && self.countries[cid].rifles >= 160.0
                && self.countries[cid].artillery >= 20.0
                && self.countries[cid].manpower >= 15.0
            {
                if let Some(pid) = sc.ai_first_prov[cid] {
                    self.countries[cid].train_queue.push(TrainingOrder {
                        template_idx: 0,
                        deploy_province: pid,
                        count: 1,
                        progress: 0.0,
                        equipped: false,
                    });
                }
            }
            if self.country_dockyards(cid) > 0 && self.countries[cid].naval_queue.is_empty() {
                let kind = if self.day % 6 == 0 {
                    ShipKind::Cruiser
                } else {
                    ShipKind::Destroyer
                };
                let tidx = if kind == ShipKind::Cruiser { 1 } else { 0 };
                let cost = self.countries[cid]
                    .ship_templates
                    .get(tidx)
                    .map(|t| t.cost)
                    .unwrap_or_else(|| kind.cost());
                self.countries[cid].naval_queue.push(NavalOrder {
                    kind,
                    template_idx: tidx,
                    count: 1,
                    progress: 0.0,
                    cost,
                });
            }
        }
        self.scratch = sc;

        for i in 0..self.divisions.len() {
            let own = self.divisions[i].owner;
            if own == player || self.divisions[i].moving_to.is_some() || self.divisions[i].org < 45.0 {
                continue;
            }
            let cur = self.divisions[i].province;
            let enemy_nb = self.provinces[cur]
                .neighbors
                .iter()
                .copied()
                .find(|&nb| self.is_at_war(own, self.provinces[nb].owner));

            if let Some(target) = enemy_nb {
                self.divisions[i].moving_to = Some(target);
                self.divisions[i].move_progress = 0.0;
            } else {
                let front_nb = self.provinces[cur].neighbors.iter().copied().find(|&nb| {
                    self.provinces[nb].owner == own
                        && self.provinces[nb]
                            .neighbors
                            .iter()
                            .any(|&n2| self.is_at_war(own, self.provinces[n2].owner))
                });
                if let Some(fp) = front_nb {
                    self.divisions[i].moving_to = Some(fp);
                    self.divisions[i].move_progress = 0.0;
                }
            }
        }
    }
}


// =====================================================================
// СИСТЕМА СОХРАНЕНИЙ (IFS2) И НАСТРОЕК ПОД ANDROID / DESKTOP
// (без внешних зависимостей — только стандартная библиотека Rust)
// =====================================================================

pub const SAVE_SLOTS: [(&str, &str); 4] = [
    ("autosave", "Автосохранение"),
    ("slot1", "Слот 1"),
    ("slot2", "Слот 2"),
    ("slot3", "Слот 3"),
];

#[derive(Clone, Copy)]
pub struct GameSettings {
    pub autosave_mode: u8, // 0 = Выкл, 1 = Каждый месяц, 2 = Раз в 3 мес., 3 = Раз в год
    pub daynight_enabled: bool,
    pub eco_fps: bool,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            autosave_mode: 1, // Как в HoI4 — раз в месяц
            daynight_enabled: true,
            eco_fps: false,
        }
    }
}

impl GameSettings {
    pub fn autosave_label(self) -> &'static str {
        match self.autosave_mode {
            1 => "Каждый месяц",
            2 => "Раз в 3 мес.",
            3 => "Раз в год",
            _ => "Выключено",
        }
    }
}

#[derive(Clone)]
pub struct SaveSlotInfo {
    pub slot_id: &'static str,
    pub label: &'static str,
    pub exists: bool,
    pub tag: String,
    pub country_name: String,
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub player_id: usize,
    pub prov_count: usize,
    pub div_count: usize,
    pub owner_provs: usize,
    pub owner_divs: usize,
    pub saved_ts: u64,
    pub mtime_secs: u64,
}

impl SaveSlotInfo {
    pub fn empty(slot_id: &'static str, label: &'static str) -> Self {
        Self {
            slot_id,
            label,
            exists: false,
            tag: String::new(),
            country_name: String::new(),
            year: 1910,
            month: 1,
            day: 1,
            hour: 0,
            player_id: 0,
            prov_count: 0,
            div_count: 0,
            owner_provs: 0,
            owner_divs: 0,
            saved_ts: 0,
            mtime_secs: 0,
        }
    }
}

fn ifs_now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn ifs_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '|' => out.push_str("\\p"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            _ => out.push(ch),
        }
    }
    out
}

fn ifs_unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('\\') => out.push('\\'),
                Some('p') => out.push('|'),
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(ch);
        }
    }
    out
}

#[inline]
fn ifs_f32(v: f32) -> f32 {
    if v.is_finite() { v } else { 0.0 }
}

fn ifs_parse_f32(s: &str, default: f32) -> f32 {
    s.parse::<f32>().ok().filter(|v| v.is_finite()).unwrap_or(default)
}

fn ifs_parse_usize(s: &str, default: usize) -> usize {
    s.parse::<usize>().unwrap_or(default)
}

fn ifs_parse_u32(s: &str, default: u32) -> u32 {
    s.parse::<u32>().unwrap_or(default)
}

fn ifs_parse_i32(s: &str, default: i32) -> i32 {
    s.parse::<i32>().unwrap_or(default)
}

fn ifs_parse_u8(s: &str, default: u8) -> u8 {
    s.parse::<u8>().unwrap_or(default)
}

fn ifs_parse_bool(s: &str) -> bool {
    s == "1" || s == "true"
}

fn ifs_join_usize(list: &[usize]) -> String {
    if list.is_empty() {
        return "-".to_string();
    }
    list.iter()
        .map(|v| v.to_string())
        .collect::<Vec<_>>()
        .join(",")
}

fn ifs_parse_usize_list(s: &str) -> Vec<usize> {
    if s.is_empty() || s == "-" {
        return Vec::new();
    }
    s.split(',')
        .filter_map(|t| t.parse::<usize>().ok())
        .collect()
}

fn ifs_dir_writable(dir: &std::path::Path) -> bool {
    if std::fs::create_dir_all(dir).is_err() {
        return false;
    }
    let probe = dir.join(".ifs_probe");
    if std::fs::write(&probe, b"ok").is_ok() {
        let _ = std::fs::remove_file(&probe);
        true
    } else {
        false
    }
}

#[cfg(target_os = "android")]
pub fn save_dir_candidates() -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    if let Ok(raw) = std::fs::read("/proc/self/cmdline") {
        let end = raw.iter().position(|&b| b == 0).unwrap_or(raw.len());
        let pkg = String::from_utf8_lossy(&raw[..end]).trim().to_string();
        if pkg.contains('.')
            && pkg
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'_')
        {
            let user_id = std::fs::read_to_string("/proc/self/status")
                .ok()
                .and_then(|st| {
                    st.lines()
                        .find(|l| l.starts_with("Uid:"))
                        .and_then(|l| l.split_whitespace().nth(1))
                        .and_then(|v| v.parse::<u32>().ok())
                        .map(|uid| uid / 100_000)
                })
                .unwrap_or(0);
            out.push(std::path::PathBuf::from(format!("/data/user/{user_id}/{pkg}/files/saves")));
            out.push(std::path::PathBuf::from(format!("/data/data/{pkg}/files/saves")));
            out.push(std::path::PathBuf::from(format!("/sdcard/Android/data/{pkg}/files/saves")));
            out.push(std::path::PathBuf::from(format!("/data/data/{pkg}/saves")));
        }
    }
    out.push(std::path::PathBuf::from("./saves"));
    out
}

#[cfg(not(target_os = "android"))]
pub fn save_dir_candidates() -> Vec<std::path::PathBuf> {
    let mut out = vec![std::path::PathBuf::from("./saves")];
    if let Ok(home) = std::env::var("HOME") {
        if !home.is_empty() {
            out.push(std::path::PathBuf::from(home).join(".local/share/iron_front_1910/saves"));
        }
    }
    out.push(std::env::temp_dir().join("iron_front_1910_saves"));
    out
}

pub fn resolve_save_dir() -> Option<std::path::PathBuf> {
    for cand in save_dir_candidates() {
        if ifs_dir_writable(&cand) {
            return Some(cand);
        }
    }
    None
}

pub fn save_dir_display() -> String {
    if let Some(p) = resolve_save_dir() {
        p.to_string_lossy().to_string()
    } else {
        "не найдена".to_string()
    }
}

fn find_existing_file(filename: &str) -> Option<std::path::PathBuf> {
    for cand in save_dir_candidates() {
        let p = cand.join(filename);
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

fn atomic_write_text(path: &std::path::Path, content: &str) -> Result<(), String> {
    use std::io::Write;
    let tmp = path.with_extension("tmp");
    {
        let mut f = std::fs::File::create(&tmp)
            .map_err(|e| format!("create tmp: {e}"))?;
        f.write_all(content.as_bytes())
            .map_err(|e| format!("write tmp: {e}"))?;
        let _ = f.sync_all();
    }
    if std::fs::rename(&tmp, path).is_err() {
        // Fallback для некоторых Android FUSE/sdcard разделов
        std::fs::write(path, content.as_bytes())
            .map_err(|e| format!("write direct: {e}"))?;
        let _ = std::fs::remove_file(&tmp);
    }
    Ok(())
}

pub fn load_settings() -> GameSettings {
    let mut cfg = GameSettings::default();
    let Some(path) = find_existing_file("settings.cfg") else {
        return cfg;
    };
    let Ok(txt) = std::fs::read_to_string(&path) else {
        return cfg;
    };
    for line in txt.lines() {
        if let Some(val) = line.strip_prefix("autosave_mode=") {
            cfg.autosave_mode = ifs_parse_u8(val.trim(), 1).min(3);
        } else if let Some(val) = line.strip_prefix("daynight_enabled=") {
            cfg.daynight_enabled = ifs_parse_bool(val.trim());
        } else if let Some(val) = line.strip_prefix("eco_fps=") {
            cfg.eco_fps = ifs_parse_bool(val.trim());
        }
    }
    cfg
}

pub fn save_settings(cfg: &GameSettings) -> Result<(), String> {
    let dir = resolve_save_dir().ok_or_else(|| "Нет доступной папки".to_string())?;
    let path = dir.join("settings.cfg");
    let body = format!(
        "IFS_CFG|1\nautosave_mode={}\ndaynight_enabled={}\neco_fps={}\n",
        cfg.autosave_mode.min(3),
        if cfg.daynight_enabled { 1 } else { 0 },
        if cfg.eco_fps { 1 } else { 0 },
    );
    atomic_write_text(&path, &body)
}

fn read_slot_info(slot_id: &'static str, label: &'static str) -> SaveSlotInfo {
    use std::io::{BufRead, BufReader};
    let filename = format!("{slot_id}.ifs");
    let Some(path) = find_existing_file(&filename) else {
        return SaveSlotInfo::empty(slot_id, label);
    };
    let mtime_secs = std::fs::metadata(&path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let Ok(file) = std::fs::File::open(&path) else {
        return SaveSlotInfo::empty(slot_id, label);
    };
    let mut reader = BufReader::new(file);
    let mut l1 = String::new();
    let mut l2 = String::new();
    if reader.read_line(&mut l1).is_err() || l1.trim() != "IFS2" {
        return SaveSlotInfo::empty(slot_id, label);
    }
    if reader.read_line(&mut l2).is_err() {
        return SaveSlotInfo::empty(slot_id, label);
    }
    let parts: Vec<&str> = l2.trim_end().split('|').collect();
    if parts.len() < 12 || parts[0] != "META" {
        return SaveSlotInfo::empty(slot_id, label);
    }
    SaveSlotInfo {
        slot_id,
        label,
        exists: true,
        tag: ifs_unescape(parts[1]),
        country_name: ifs_unescape(parts[2]),
        year: ifs_parse_i32(parts[3], 1910),
        month: ifs_parse_u32(parts[4], 1).clamp(1, 12),
        day: ifs_parse_u32(parts[5], 1).clamp(1, 31),
        hour: ifs_parse_u32(parts[6], 0).min(23),
        player_id: ifs_parse_usize(parts[7], 0),
        prov_count: ifs_parse_usize(parts[8], 0),
        div_count: ifs_parse_usize(parts[9], 0),
        owner_provs: ifs_parse_usize(parts[10], 0),
        owner_divs: ifs_parse_usize(parts[11], 0),
        saved_ts: parts.get(12).and_then(|v| v.parse::<u64>().ok()).unwrap_or(0),
        mtime_secs,
    }
}

pub fn list_save_slots() -> Vec<SaveSlotInfo> {
    SAVE_SLOTS
        .iter()
        .map(|&(id, label)| read_slot_info(id, label))
        .collect()
}

pub fn find_latest_save_slot() -> Option<&'static str> {
    list_save_slots()
        .into_iter()
        .filter(|s| s.exists)
        .max_by_key(|s| (s.saved_ts, s.mtime_secs, s.year, s.month, s.day, s.hour))
        .map(|s| s.slot_id)
}

pub fn delete_save_slot(slot_id: &str) -> Result<(), String> {
    let filename = format!("{slot_id}.ifs");
    let mut removed = false;
    for cand in save_dir_candidates() {
        let p = cand.join(&filename);
        if p.exists() {
            std::fs::remove_file(&p).map_err(|e| format!("remove: {e}"))?;
            removed = true;
        }
    }
    if removed {
        Ok(())
    } else {
        Err("Файл не найден".to_string())
    }
}

fn bk_to_u8(v: BuildKind) -> u8 {
    match v {
        BuildKind::CivFactory => 0,
        BuildKind::MilFactory => 1,
        BuildKind::Infrastructure => 2,
        BuildKind::Fort => 3,
        BuildKind::Dockyard => 4,
        BuildKind::Airbase => 5,
    }
}
fn bk_from_u8(v: u8) -> BuildKind {
    match v {
        1 => BuildKind::MilFactory,
        2 => BuildKind::Infrastructure,
        3 => BuildKind::Fort,
        4 => BuildKind::Dockyard,
        5 => BuildKind::Airbase,
        _ => BuildKind::CivFactory,
    }
}
fn bat_to_u8(v: BattalionKind) -> u8 {
    match v {
        BattalionKind::Infantry => 0,
        BattalionKind::Cavalry => 1,
        BattalionKind::Artillery => 2,
        BattalionKind::ArmoredCar => 3,
    }
}
fn bat_from_u8(v: u8) -> BattalionKind {
    match v {
        1 => BattalionKind::Cavalry,
        2 => BattalionKind::Artillery,
        3 => BattalionKind::ArmoredCar,
        _ => BattalionKind::Infantry,
    }
}
fn sup_to_u8(v: SupportKind) -> u8 {
    match v {
        SupportKind::Engineers => 0,
        SupportKind::Recon => 1,
        SupportKind::FieldHospital => 2,
        SupportKind::Logistics => 3,
    }
}
fn sup_from_u8(v: u8) -> SupportKind {
    match v {
        1 => SupportKind::Recon,
        2 => SupportKind::FieldHospital,
        3 => SupportKind::Logistics,
        _ => SupportKind::Engineers,
    }
}
fn sk_to_u8(v: ShipKind) -> u8 {
    match v {
        ShipKind::Destroyer => 0,
        ShipKind::Cruiser => 1,
        ShipKind::Battleship => 2,
    }
}
fn sk_from_u8(v: u8) -> ShipKind {
    match v {
        1 => ShipKind::Cruiser,
        2 => ShipKind::Battleship,
        _ => ShipKind::Destroyer,
    }
}
fn sg_to_u8(v: ShipGun) -> u8 {
    match v {
        ShipGun::Light102 => 0,
        ShipGun::Medium152 => 1,
        ShipGun::Heavy305 => 2,
    }
}
fn sg_from_u8(v: u8) -> ShipGun {
    match v {
        1 => ShipGun::Medium152,
        2 => ShipGun::Heavy305,
        _ => ShipGun::Light102,
    }
}
fn sa_to_u8(v: ShipAux) -> u8 {
    match v {
        ShipAux::None => 0,
        ShipAux::Torpedoes => 1,
        ShipAux::AntiAir => 2,
        ShipAux::DepthCharges => 3,
    }
}
fn sa_from_u8(v: u8) -> ShipAux {
    match v {
        1 => ShipAux::Torpedoes,
        2 => ShipAux::AntiAir,
        3 => ShipAux::DepthCharges,
        _ => ShipAux::None,
    }
}
fn sar_to_u8(v: ShipArmor) -> u8 {
    match v {
        ShipArmor::Unarmored => 0,
        ShipArmor::CruiserBelt => 1,
        ShipArmor::DreadnoughtBelt => 2,
    }
}
fn sar_from_u8(v: u8) -> ShipArmor {
    match v {
        1 => ShipArmor::CruiserBelt,
        2 => ShipArmor::DreadnoughtBelt,
        _ => ShipArmor::Unarmored,
    }
}
fn se_to_u8(v: ShipEngine) -> u8 {
    match v {
        ShipEngine::SteamI => 0,
        ShipEngine::TurbineII => 1,
        ShipEngine::SuperTurbineIII => 2,
    }
}
fn se_from_u8(v: u8) -> ShipEngine {
    match v {
        1 => ShipEngine::TurbineII,
        2 => ShipEngine::SuperTurbineIII,
        _ => ShipEngine::SteamI,
    }
}
fn ssp_to_u8(v: ShipSpec) -> u8 {
    match v {
        ShipSpec::None => 0,
        ShipSpec::FireControl => 1,
        ShipSpec::CoalBunkers => 2,
        ShipSpec::MineRails => 3,
    }
}
fn ssp_from_u8(v: u8) -> ShipSpec {
    match v {
        1 => ShipSpec::FireControl,
        2 => ShipSpec::CoalBunkers,
        3 => ShipSpec::MineRails,
        _ => ShipSpec::None,
    }
}
fn af_to_u8(v: AirframeKind) -> u8 {
    match v {
        AirframeKind::Biplane => 0,
        AirframeKind::HeavyPlane => 1,
        AirframeKind::Zeppelin => 2,
    }
}
fn af_from_u8(v: u8) -> AirframeKind {
    match v {
        1 => AirframeKind::HeavyPlane,
        2 => AirframeKind::Zeppelin,
        _ => AirframeKind::Biplane,
    }
}
fn aw_to_u8(v: AirWeapon) -> u8 {
    match v {
        AirWeapon::SingleMg => 0,
        AirWeapon::TwinMg => 1,
        AirWeapon::LightBombs => 2,
        AirWeapon::HeavyBombs => 3,
    }
}
fn aw_from_u8(v: u8) -> AirWeapon {
    match v {
        1 => AirWeapon::TwinMg,
        2 => AirWeapon::LightBombs,
        3 => AirWeapon::HeavyBombs,
        _ => AirWeapon::SingleMg,
    }
}
fn ae_to_u8(v: AirEngine) -> u8 {
    match v {
        AirEngine::Rotary80 => 0,
        AirEngine::Inline150 => 1,
        AirEngine::Twin260 => 2,
    }
}
fn ae_from_u8(v: u8) -> AirEngine {
    match v {
        1 => AirEngine::Inline150,
        2 => AirEngine::Twin260,
        _ => AirEngine::Rotary80,
    }
}
fn ad_to_u8(v: AirDefense) -> u8 {
    match v {
        AirDefense::Canvas => 0,
        AirDefense::ArmorPlate => 1,
        AirDefense::ExtraTanks => 2,
        AirDefense::ReconCamera => 3,
    }
}
fn ad_from_u8(v: u8) -> AirDefense {
    match v {
        1 => AirDefense::ArmorPlate,
        2 => AirDefense::ExtraTanks,
        3 => AirDefense::ReconCamera,
        _ => AirDefense::Canvas,
    }
}
fn am_to_u8(v: AirMission) -> u8 {
    match v {
        AirMission::Standby => 0,
        AirMission::AirSuperiority => 1,
        AirMission::CloseAirSupport => 2,
    }
}
fn am_from_u8(v: u8) -> AirMission {
    match v {
        1 => AirMission::AirSuperiority,
        2 => AirMission::CloseAirSupport,
        _ => AirMission::Standby,
    }
}
fn occ_to_u8(v: OccupationLaw) -> u8 {
    match v {
        OccupationLaw::CivilianOversight => 0,
        OccupationLaw::LocalPolice => 1,
        OccupationLaw::MilitaryGovernor => 2,
        OccupationLaw::MartialLaw => 3,
        OccupationLaw::BrutalOppression => 4,
    }
}
fn occ_from_u8(v: u8) -> OccupationLaw {
    match v {
        0 => OccupationLaw::CivilianOversight,
        2 => OccupationLaw::MilitaryGovernor,
        3 => OccupationLaw::MartialLaw,
        4 => OccupationLaw::BrutalOppression,
        _ => OccupationLaw::LocalPolice,
    }
}
fn con_to_u8(v: ConscriptionLaw) -> u8 {
    match v {
        ConscriptionLaw::Volunteer => 0,
        ConscriptionLaw::Limited => 1,
        ConscriptionLaw::Extensive => 2,
        ConscriptionLaw::ServiceByReq => 3,
    }
}
fn con_from_u8(v: u8) -> ConscriptionLaw {
    match v {
        0 => ConscriptionLaw::Volunteer,
        2 => ConscriptionLaw::Extensive,
        3 => ConscriptionLaw::ServiceByReq,
        _ => ConscriptionLaw::Limited,
    }
}
fn eco_to_u8(v: EconomyLaw) -> u8 {
    match v {
        EconomyLaw::Civilian => 0,
        EconomyLaw::EarlyMob => 1,
        EconomyLaw::PartialMob => 2,
        EconomyLaw::WarEconomy => 3,
    }
}
fn eco_from_u8(v: u8) -> EconomyLaw {
    match v {
        1 => EconomyLaw::EarlyMob,
        2 => EconomyLaw::PartialMob,
        3 => EconomyLaw::WarEconomy,
        _ => EconomyLaw::Civilian,
    }
}
fn trd_to_u8(v: TradeLaw) -> u8 {
    match v {
        TradeLaw::FreeTrade => 0,
        TradeLaw::ExportFocus => 1,
        TradeLaw::LimitedExports => 2,
        TradeLaw::ClosedEconomy => 3,
    }
}
fn trd_from_u8(v: u8) -> TradeLaw {
    match v {
        0 => TradeLaw::FreeTrade,
        2 => TradeLaw::LimitedExports,
        3 => TradeLaw::ClosedEconomy,
        _ => TradeLaw::ExportFocus,
    }
}
fn aut_to_u8(v: AutonomyLevel) -> u8 {
    match v {
        AutonomyLevel::Dominion => 0,
        AutonomyLevel::Protectorate => 1,
        AutonomyLevel::Colony => 2,
        AutonomyLevel::Puppet => 3,
    }
}
fn aut_from_u8(v: u8) -> AutonomyLevel {
    match v {
        0 => AutonomyLevel::Dominion,
        1 => AutonomyLevel::Protectorate,
        2 => AutonomyLevel::Colony,
        _ => AutonomyLevel::Puppet,
    }
}

impl Sim {
    /// Обновляет только флаги `coastal`, не перезаписывая загруженные верфи и флоты.
    pub fn apply_coastal_flags_only(&mut self, grid: &[Option<usize>]) {
        let flags = compute_coastal_provinces(&self.provinces, grid);
        for (i, is_c) in flags.into_iter().enumerate() {
            if i < self.provinces.len() {
                self.provinces[i].coastal = is_c;
            }
        }
    }

    pub fn save_to_slot(&self, slot_id: &str) -> Result<std::path::PathBuf, String> {
        use std::fmt::Write;
        let dir = resolve_save_dir().ok_or_else(|| "Нет доступной папки для сохранений".to_string())?;
        let path = dir.join(format!("{slot_id}.ifs"));

        let pid = self.player_id.min(self.countries.len().saturating_sub(1));
        let tag = self.countries.get(pid).map(|c| c.tag).unwrap_or("???");
        let cname = self.countries.get(pid).map(|c| c.name).unwrap_or("Неизвестно");
        let owner_provs = self.provinces.iter().filter(|p| p.owner == pid).count();
        let owner_divs = self.divisions.iter().filter(|d| d.owner == pid).count();
        let ts = ifs_now_secs();

        let mut s = String::with_capacity(260_000);
        let _ = writeln!(s, "IFS2");
        let _ = writeln!(
            s,
            "META|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
            ifs_escape(tag),
            ifs_escape(cname),
            self.year,
            self.month,
            self.day,
            self.hour,
            pid,
            self.provinces.len(),
            self.divisions.len(),
            owner_provs,
            owner_divs,
            ts,
            self.countries.len()
        );
        let _ = writeln!(
            s,
            "TIME|{}|{}|{}|{}|{}|{}|{}",
            self.year,
            self.month,
            self.day,
            self.hour,
            pid,
            self.next_cmd_id,
            self.next_notice_id
        );

        for (cid, c) in self.countries.iter().enumerate() {
            let _ = writeln!(
                s,
                "C|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
                cid,
                ifs_f32(c.manpower),
                ifs_f32(c.pp),
                ifs_f32(c.stability),
                ifs_f32(c.war_support),
                ifs_f32(c.army_xp),
                ifs_f32(c.rifles),
                ifs_f32(c.artillery),
                ifs_f32(c.support),
                ifs_f32(c.planes),
                c.line_rifles,
                c.line_artillery,
                c.line_support,
                c.line_planes,
                ifs_f32(c.eff_rifles),
                ifs_f32(c.eff_artillery),
                ifs_f32(c.eff_support),
                ifs_f32(c.eff_planes),
                occ_to_u8(c.occupation_law),
                con_to_u8(c.conscription_law),
                eco_to_u8(c.economy_law),
                trd_to_u8(c.trade_law),
                c.overlord.map(|o| o as i32).unwrap_or(-1),
                aut_to_u8(c.autonomy),
                ifs_f32(c.autonomy_pts),
            );
            let _ = writeln!(s, "RES|{cid}|{}", c.research.serialize_res_fields());
            for b in &c.build_queue {
                let _ = writeln!(
                    s,
                    "BQ|{}|{}|{}|{}|{}|{}",
                    cid,
                    b.province,
                    bk_to_u8(b.kind),
                    b.count,
                    ifs_f32(b.progress),
                    ifs_f32(b.cost),
                );
            }
            let _ = writeln!(s, "DTC|{cid}");
            for t in &c.templates {
                let g = t
                    .grid
                    .iter()
                    .map(|o| match o {
                        Some(b) => bat_to_u8(*b).to_string(),
                        None => "-".to_string(),
                    })
                    .collect::<Vec<_>>()
                    .join(",");
                let sp = t
                    .support
                    .iter()
                    .map(|o| match o {
                        Some(k) => sup_to_u8(*k).to_string(),
                        None => "-".to_string(),
                    })
                    .collect::<Vec<_>>()
                    .join(",");
                let _ = writeln!(s, "DT|{}|{}|{}|{}", cid, ifs_escape(&t.name), g, sp);
            }
            let _ = writeln!(s, "STC|{cid}");
            for st in &c.ship_templates {
                let _ = writeln!(
                    s,
                    "ST|{}|{}|{}|{}|{}|{}|{}|{}",
                    cid,
                    ifs_escape(&st.name),
                    sk_to_u8(st.hull),
                    sg_to_u8(st.gun),
                    sa_to_u8(st.aux),
                    sar_to_u8(st.armor),
                    se_to_u8(st.engine),
                    ssp_to_u8(st.spec),
                );
            }
            let _ = writeln!(s, "ATC|{cid}");
            for at in &c.air_templates {
                let _ = writeln!(
                    s,
                    "AT|{}|{}|{}|{}|{}|{}",
                    cid,
                    ifs_escape(&at.name),
                    af_to_u8(at.frame),
                    aw_to_u8(at.weapon),
                    ae_to_u8(at.engine),
                    ad_to_u8(at.defense),
                );
            }
            for tq in &c.train_queue {
                let _ = writeln!(
                    s,
                    "TQ|{}|{}|{}|{}|{}|{}",
                    cid,
                    tq.template_idx,
                    tq.deploy_province,
                    tq.count,
                    ifs_f32(tq.progress),
                    if tq.equipped { 1 } else { 0 },
                );
            }
            for nq in &c.naval_queue {
                let _ = writeln!(
                    s,
                    "NQ|{}|{}|{}|{}|{}|{}",
                    cid,
                    sk_to_u8(nq.kind),
                    nq.template_idx,
                    nq.count,
                    ifs_f32(nq.progress),
                    ifs_f32(nq.cost),
                );
            }
        }

        for (id, p) in self.provinces.iter().enumerate() {
            let _ = writeln!(
                s,
                "P|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
                id,
                p.owner,
                p.civ_factories,
                p.mil_factories,
                p.dockyards,
                p.airbase,
                p.max_slots,
                p.bonus_slots,
                p.infrastructure,
                p.forts,
                if p.supplied { 1 } else { 0 },
                ifs_f32(p.resistance),
                ifs_f32(p.compliance),
                ifs_f32(p.garrison_fill),
                ifs_join_usize(&p.cores),
            );
        }

        for d in &self.divisions {
            let mt = d.moving_to.map(|v| v as isize).unwrap_or(-1);
            let aid = d.army_id.map(|v| v as isize).unwrap_or(-1);
            let _ = writeln!(
                s,
                "D|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
                d.owner,
                d.template_idx,
                d.province,
                ifs_f32(d.hp),
                ifs_f32(d.org),
                ifs_f32(d.entrench),
                if d.supplied { 1 } else { 0 },
                mt,
                ifs_f32(d.move_progress),
                aid,
                ifs_join_usize(&d.move_path),
            );
        }

        for fm in &self.marshals {
            let en = fm.frontline_enemy.map(|v| v as isize).unwrap_or(-1);
            let anc = match fm.frontline_anchor {
                Some((ax, ay)) => format!("{},{}", ifs_f32(ax), ifs_f32(ay)),
                None => "-".to_string(),
            };
            let _ = writeln!(
                s,
                "FM|{}|{}|{}|{},{},{}|{}|{}|{}|{}|{}|{}|{}|{}",
                fm.id,
                fm.owner,
                ifs_escape(&fm.name),
                fm.color[0],
                fm.color[1],
                fm.color[2],
                fm.skill,
                ifs_f32(fm.attack_bonus),
                ifs_f32(fm.defense_bonus),
                en,
                anc,
                if fm.execute_plan { 1 } else { 0 },
                if fm.collapsed { 1 } else { 0 },
                ifs_join_usize(&fm.frontline_provinces),
            );
        }

        for ar in &self.armies {
            let mid = ar.marshal_id.map(|v| v as isize).unwrap_or(-1);
            let en = ar.frontline_enemy.map(|v| v as isize).unwrap_or(-1);
            let anc = match ar.frontline_anchor {
                Some((ax, ay)) => format!("{},{}", ifs_f32(ax), ifs_f32(ay)),
                None => "-".to_string(),
            };
            let _ = writeln!(
                s,
                "AR|{}|{}|{}|{},{},{}|{}|{}|{}|{}|{}|{}|{}|{}",
                ar.id,
                ar.owner,
                ifs_escape(&ar.general_name),
                ar.color[0],
                ar.color[1],
                ar.color[2],
                ar.skill,
                ifs_f32(ar.attack_bonus),
                ifs_f32(ar.defense_bonus),
                mid,
                en,
                anc,
                if ar.execute_plan { 1 } else { 0 },
                ifs_join_usize(&ar.frontline_provinces),
            );
        }

        for fl in &self.fleets {
            let _ = writeln!(
                s,
                "FL|{}|{}|{}|{}|{}|{}|{}|{}|{}",
                fl.owner,
                fl.port_province,
                fl.destroyers,
                fl.cruisers,
                fl.battleships,
                fl.mission.to_u8(),
                fl.sea_zone,
                ifs_f32(fl.damage),
                ifs_escape(&fl.name),
            );
        }

        for aw in &self.air_wings {
            let _ = writeln!(
                s,
                "AW|{}|{}|{}|{}",
                aw.owner,
                aw.province,
                am_to_u8(aw.mission),
                aw.template_idx,
            );
        }

        let _ = writeln!(s, "CLEAR_DIPLO");
        for &(a, b) in &self.wars {
            let _ = writeln!(s, "WAR|{a}|{b}");
        }
        for al in &self.alliances {
            let _ = writeln!(
                s,
                "AL|{}|{}|{},{},{}|{}",
                ifs_escape(&al.name),
                al.leader,
                al.color[0],
                al.color[1],
                al.color[2],
                ifs_join_usize(&al.members),
            );
        }
        for &(a, b) in &self.non_aggression {
            let _ = writeln!(s, "NAP|{a}|{b}");
        }
        for &(a, b) in &self.guarantees {
            let _ = writeln!(s, "GUA|{a}|{b}");
        }
        for &(a, b, r) in &self.relations {
            let _ = writeln!(s, "REL|{a}|{b}|{r}");
        }
        for &(a, b) in &self.improving_relations {
            let _ = writeln!(s, "IMP|{a}|{b}");
        }
        for j in &self.justifications {
            let _ = writeln!(s, "JUS|{}|{}|{}|{}", j.actor, j.target, j.days_done, j.days_total);
        }
        for &(a, t, dl) in &self.war_goals {
            let _ = writeln!(s, "WG|{a}|{t}|{dl}");
        }
        for &(a, b, sc) in &self.war_scores {
            let _ = writeln!(s, "WS|{a}|{b}|{}", ifs_f32(sc));
        }
        for &(op, orig, occ) in &self.war_occupations {
            let _ = writeln!(s, "WO|{op}|{orig}|{occ}");
        }

        if let Some(ref pc) = self.peace_conf {
            let claims = if pc.claims.is_empty() {
                "-".to_string()
            } else {
                pc.claims
                    .iter()
                    .map(|(p, r)| format!("{p}:{r}"))
                    .collect::<Vec<_>>()
                    .join(",")
            };
            let _ = writeln!(
                s,
                "PC|{}|{}|{}|{}|{}|{}|{}|{}",
                pc.winner,
                pc.loser,
                ifs_f32(pc.points_total),
                pc.recipient,
                if pc.auto_capitulated { 1 } else { 0 },
                pc.scroll,
                ifs_join_usize(&pc.allies),
                claims,
            );
        }

        let ev_bits: String = self
            .events
            .iter()
            .map(|(_, fired)| if *fired { '1' } else { '0' })
            .collect();
        let _ = writeln!(s, "EV|{ev_bits}");

        let _ = writeln!(s, "CLEAR_LOGS");
        let start_log = self.logs.len().saturating_sub(40);
        for lg in &self.logs[start_log..] {
            let _ = writeln!(s, "LOG|{}", ifs_escape(lg));
        }

        let _ = writeln!(s, "END");
        atomic_write_text(&path, &s)?;
        Ok(path)
    }

    pub fn load_from_slot(slot_id: &str, prov_grid: &[Option<usize>]) -> Result<Sim, String> {
        let filename = format!("{slot_id}.ifs");
        let path = find_existing_file(&filename)
            .ok_or_else(|| "Файл сохранения не найден".to_string())?;
        let text = std::fs::read_to_string(&path)
            .map_err(|e| format!("Ошибка чтения сохранения: {e}"))?;

        let mut lines = text.lines();
        let magic = lines.next().unwrap_or("").trim();
        if magic != "IFS2" {
            return Err("Сохранение старого формата (нужен IFS2 v1.3+)".to_string());
        }

        let mut sim = Sim::new();
        let num_c = sim.countries.len();
        let num_p = sim.provinces.len();
        sim.divisions.clear();
        sim.armies.clear();
        sim.marshals.clear();
        sim.fleets.clear();
        sim.air_wings.clear();
        sim.diplo_notices.clear();
        sim.peace_conf = None;
        for c in &mut sim.countries {
            c.build_queue.clear();
            c.train_queue.clear();
            c.naval_queue.clear();
        }

        let mut saw_end = false;
        let parse_rgb = |s: &str| -> [u8; 3] {
            let mut it = s.split(',');
            [
                it.next().map(|v| ifs_parse_u8(v, 180)).unwrap_or(180),
                it.next().map(|v| ifs_parse_u8(v, 180)).unwrap_or(180),
                it.next().map(|v| ifs_parse_u8(v, 180)).unwrap_or(180),
            ]
        };
        let parse_anchor = |s: &str| -> Option<(f32, f32)> {
            if s.is_empty() || s == "-" {
                return None;
            }
            let mut it = s.split(',');
            let ax = it.next()?.parse::<f32>().ok()?;
            let ay = it.next()?.parse::<f32>().ok()?;
            if ax.is_finite() && ay.is_finite() {
                Some((ax, ay))
            } else {
                None
            }
        };

        for raw in lines {
            let line = raw.trim_end_matches('\r');
            if line.is_empty() {
                continue;
            }
            let p: Vec<&str> = line.split('|').collect();
            match p[0] {
                "META" => {
                    if p.len() >= 9 {
                        let pc = ifs_parse_usize(p[8], 0);
                        if pc > 0 && pc != num_p {
                            return Err(format!("Сохранение от другой версии карты ({pc} vs {num_p} пров.)"));
                        }
                    }
                    if p.len() >= 14 {
                        let cc = ifs_parse_usize(p[13], 0);
                        if cc > 0 && cc != num_c {
                            return Err(format!("Сохранение от другой версии ({cc} vs {num_c} стран)"));
                        }
                    }
                }
                "TIME" => {
                    if p.len() >= 8 {
                        sim.year = ifs_parse_i32(p[1], 1910);
                        sim.month = ifs_parse_u32(p[2], 1).clamp(1, 12);
                        sim.day = ifs_parse_u32(p[3], 1).clamp(1, 31);
                        sim.hour = ifs_parse_u32(p[4], 0).min(23);
                        sim.player_id = ifs_parse_usize(p[5], 0).min(num_c.saturating_sub(1));
                        sim.next_cmd_id = ifs_parse_u32(p[6], 1).max(1);
                        sim.next_notice_id = ifs_parse_u32(p[7], 1).max(1);
                    }
                }
                "C" => {
                    if p.len() >= 23 {
                        let cid = ifs_parse_usize(p[1], num_c);
                        if cid < num_c {
                            let c = &mut sim.countries[cid];
                            c.manpower = ifs_parse_f32(p[2], c.manpower);
                            c.pp = ifs_parse_f32(p[3], c.pp);
                            c.stability = ifs_parse_f32(p[4], c.stability).clamp(0.0, 100.0);
                            c.war_support = ifs_parse_f32(p[5], c.war_support).clamp(0.0, 100.0);
                            c.army_xp = ifs_parse_f32(p[6], c.army_xp).clamp(0.0, 500.0);
                            c.rifles = ifs_parse_f32(p[7], c.rifles);
                            c.artillery = ifs_parse_f32(p[8], c.artillery);
                            c.support = ifs_parse_f32(p[9], c.support);
                            c.planes = ifs_parse_f32(p[10], c.planes);
                            c.line_rifles = ifs_parse_u32(p[11], 0);
                            c.line_artillery = ifs_parse_u32(p[12], 0);
                            c.line_support = ifs_parse_u32(p[13], 0);
                            c.line_planes = ifs_parse_u32(p[14], 0);
                            c.eff_rifles = ifs_parse_f32(p[15], 0.5).clamp(0.0, 1.0);
                            c.eff_artillery = ifs_parse_f32(p[16], 0.5).clamp(0.0, 1.0);
                            c.eff_support = ifs_parse_f32(p[17], 0.5).clamp(0.0, 1.0);
                            c.eff_planes = ifs_parse_f32(p[18], 0.5).clamp(0.0, 1.0);
                            c.occupation_law = occ_from_u8(ifs_parse_u8(p[19], 1));
                            c.conscription_law = con_from_u8(ifs_parse_u8(p[20], 1));
                            c.economy_law = eco_from_u8(ifs_parse_u8(p[21], 0));
                            c.trade_law = trd_from_u8(ifs_parse_u8(p[22], 1));
                            if p.len() >= 26 {
                                let ov_raw = ifs_parse_i32(p[23], -1);
                                c.overlord = if ov_raw >= 0 && (ov_raw as usize) < num_c && ov_raw as usize != cid {
                                    Some(ov_raw as usize)
                                } else {
                                    None
                                };
                                c.autonomy = aut_from_u8(ifs_parse_u8(p[24], 0));
                                c.autonomy_pts = ifs_parse_f32(p[25], 0.0).clamp(0.0, 1000.0);
                            }
                        }
                    }
                }
                "RES" => {
                    if p.len() >= 6 {
                        let cid = ifs_parse_usize(p[1], num_c);
                        if cid < num_c {
                            sim.countries[cid].research.apply_res_fields(&p);
                        }
                    }
                }
                "BQ" => {
                    if p.len() >= 7 {
                        let cid = ifs_parse_usize(p[1], num_c);
                        let prov = ifs_parse_usize(p[2], num_p);
                        if cid < num_c && prov < num_p {
                            sim.countries[cid].build_queue.push(BuildOrder {
                                province: prov,
                                kind: bk_from_u8(ifs_parse_u8(p[3], 0)),
                                count: ifs_parse_u32(p[4], 1),
                                progress: ifs_parse_f32(p[5], 0.0),
                                cost: ifs_parse_f32(p[6], 100.0).max(1.0),
                            });
                        }
                    }
                }
                "DTC" => {
                    if p.len() >= 2 {
                        let cid = ifs_parse_usize(p[1], num_c);
                        if cid < num_c {
                            sim.countries[cid].templates.clear();
                        }
                    }
                }
                "DT" => {
                    if p.len() >= 5 {
                        let cid = ifs_parse_usize(p[1], num_c);
                        if cid < num_c {
                            let name = ifs_unescape(p[2]);
                            let mut grid = [None; 16];
                            for (gi, tok) in p[3].split(',').take(16).enumerate() {
                                if tok != "-" && !tok.is_empty() {
                                    if let Ok(v) = tok.parse::<u8>() {
                                        grid[gi] = Some(bat_from_u8(v));
                                    }
                                }
                            }
                            let mut support = [None; 4];
                            for (si, tok) in p[4].split(',').take(4).enumerate() {
                                if tok != "-" && !tok.is_empty() {
                                    if let Ok(v) = tok.parse::<u8>() {
                                        support[si] = Some(sup_from_u8(v));
                                    }
                                }
                            }
                            sim.countries[cid]
                                .templates
                                .push(DivisionTemplate::new_with_layout(&name, grid, support));
                        }
                    }
                }
                "STC" => {
                    if p.len() >= 2 {
                        let cid = ifs_parse_usize(p[1], num_c);
                        if cid < num_c {
                            sim.countries[cid].ship_templates.clear();
                        }
                    }
                }
                "ST" => {
                    if p.len() >= 9 {
                        let cid = ifs_parse_usize(p[1], num_c);
                        if cid < num_c {
                            sim.countries[cid].ship_templates.push(ShipTemplate::new(
                                &ifs_unescape(p[2]),
                                sk_from_u8(ifs_parse_u8(p[3], 0)),
                                sg_from_u8(ifs_parse_u8(p[4], 0)),
                                sa_from_u8(ifs_parse_u8(p[5], 0)),
                                sar_from_u8(ifs_parse_u8(p[6], 0)),
                                se_from_u8(ifs_parse_u8(p[7], 0)),
                                ssp_from_u8(ifs_parse_u8(p[8], 0)),
                            ));
                        }
                    }
                }
                "ATC" => {
                    if p.len() >= 2 {
                        let cid = ifs_parse_usize(p[1], num_c);
                        if cid < num_c {
                            sim.countries[cid].air_templates.clear();
                        }
                    }
                }
                "AT" => {
                    if p.len() >= 7 {
                        let cid = ifs_parse_usize(p[1], num_c);
                        if cid < num_c {
                            sim.countries[cid].air_templates.push(AirTemplate::new(
                                &ifs_unescape(p[2]),
                                af_from_u8(ifs_parse_u8(p[3], 0)),
                                aw_from_u8(ifs_parse_u8(p[4], 0)),
                                ae_from_u8(ifs_parse_u8(p[5], 0)),
                                ad_from_u8(ifs_parse_u8(p[6], 0)),
                            ));
                        }
                    }
                }
                "TQ" => {
                    if p.len() >= 7 {
                        let cid = ifs_parse_usize(p[1], num_c);
                        let dp = ifs_parse_usize(p[3], num_p);
                        if cid < num_c && dp < num_p {
                            sim.countries[cid].train_queue.push(TrainingOrder {
                                template_idx: ifs_parse_usize(p[2], 0),
                                deploy_province: dp,
                                count: ifs_parse_u32(p[4], 1),
                                progress: ifs_parse_f32(p[5], 0.0),
                                equipped: ifs_parse_bool(p[6]),
                            });
                        }
                    }
                }
                "NQ" => {
                    if p.len() >= 7 {
                        let cid = ifs_parse_usize(p[1], num_c);
                        if cid < num_c {
                            sim.countries[cid].naval_queue.push(NavalOrder {
                                kind: sk_from_u8(ifs_parse_u8(p[2], 0)),
                                template_idx: ifs_parse_usize(p[3], 0),
                                count: ifs_parse_u32(p[4], 1),
                                progress: ifs_parse_f32(p[5], 0.0),
                                cost: ifs_parse_f32(p[6], 1000.0).max(1.0),
                            });
                        }
                    }
                }
                "P" => {
                    if p.len() >= 16 {
                        let pid = ifs_parse_usize(p[1], num_p);
                        if pid < num_p {
                            let own = ifs_parse_usize(p[2], 0).min(num_c.saturating_sub(1));
                            let pr = &mut sim.provinces[pid];
                            pr.owner = own;
                            pr.civ_factories = ifs_parse_u32(p[3], 0);
                            pr.mil_factories = ifs_parse_u32(p[4], 0);
                            pr.dockyards = ifs_parse_u32(p[5], 0);
                            pr.airbase = ifs_parse_u8(p[6], 0).min(5);
                            pr.max_slots = ifs_parse_u32(p[7], 2);
                            pr.bonus_slots = ifs_parse_u32(p[8], 0);
                            pr.infrastructure = ifs_parse_u8(p[9], 1).clamp(1, 5);
                            pr.forts = ifs_parse_u8(p[10], 0).min(5);
                            pr.supplied = ifs_parse_bool(p[11]);
                            pr.resistance = ifs_parse_f32(p[12], 0.0).clamp(0.0, 100.0);
                            pr.compliance = ifs_parse_f32(p[13], 100.0).clamp(0.0, 100.0);
                            pr.garrison_fill = ifs_parse_f32(p[14], 1.0).clamp(0.0, 1.0);
                            let cores: Vec<usize> = ifs_parse_usize_list(p[15])
                                .into_iter()
                                .filter(|&c| c < num_c)
                                .collect();
                            pr.cores = if cores.is_empty() { vec![own] } else { cores };
                        }
                    }
                }
                "D" => {
                    if p.len() >= 12 {
                        let own = ifs_parse_usize(p[1], num_c);
                        let prov = ifs_parse_usize(p[3], num_p);
                        if own < num_c && prov < num_p {
                            let mt_raw = p[8].parse::<isize>().unwrap_or(-1);
                            let mt = if mt_raw >= 0 && (mt_raw as usize) < num_p {
                                Some(mt_raw as usize)
                            } else {
                                None
                            };
                            let aid_raw = p[10].parse::<isize>().unwrap_or(-1);
                            let aid = if aid_raw >= 0 { Some(aid_raw as u32) } else { None };
                            let mpath: Vec<usize> = ifs_parse_usize_list(p[11])
                                .into_iter()
                                .filter(|&x| x < num_p)
                                .collect();
                            sim.divisions.push(Division {
                                owner: own,
                                template_idx: ifs_parse_usize(p[2], 0),
                                province: prov,
                                hp: ifs_parse_f32(p[4], 100.0).clamp(1.0, 100.0),
                                org: ifs_parse_f32(p[5], 30.0).max(0.0),
                                entrench: ifs_parse_f32(p[6], 0.0).clamp(0.0, 10.0),
                                supplied: ifs_parse_bool(p[7]),
                                moving_to: mt,
                                move_progress: ifs_parse_f32(p[9], 0.0).max(0.0),
                                army_id: aid,
                                move_path: mpath,
                            });
                        }
                    }
                }
                "FM" => {
                    if p.len() >= 13 {
                        let own = ifs_parse_usize(p[2], num_c);
                        if own < num_c {
                            let en_raw = p[8].parse::<isize>().unwrap_or(-1);
                            let en = if en_raw >= 0 && (en_raw as usize) < num_c {
                                Some(en_raw as usize)
                            } else {
                                None
                            };
                            let fprovs = ifs_parse_usize_list(p[12])
                                .into_iter()
                                .filter(|&x| x < num_p)
                                .collect();
                            sim.marshals.push(FieldMarshal {
                                id: ifs_parse_u32(p[1], 1),
                                owner: own,
                                name: ifs_unescape(p[3]),
                                color: parse_rgb(p[4]),
                                skill: ifs_parse_u8(p[5], 1),
                                attack_bonus: ifs_parse_f32(p[6], 0.0),
                                defense_bonus: ifs_parse_f32(p[7], 0.0),
                                frontline_enemy: en,
                                frontline_anchor: parse_anchor(p[9]),
                                execute_plan: ifs_parse_bool(p[10]),
                                collapsed: ifs_parse_bool(p[11]),
                                frontline_provinces: fprovs,
                            });
                        }
                    }
                }
                "AR" => {
                    if p.len() >= 13 {
                        let own = ifs_parse_usize(p[2], num_c);
                        if own < num_c {
                            let mid_raw = p[8].parse::<isize>().unwrap_or(-1);
                            let mid = if mid_raw >= 0 { Some(mid_raw as u32) } else { None };
                            let en_raw = p[9].parse::<isize>().unwrap_or(-1);
                            let en = if en_raw >= 0 && (en_raw as usize) < num_c {
                                Some(en_raw as usize)
                            } else {
                                None
                            };
                            let fprovs = ifs_parse_usize_list(p[12])
                                .into_iter()
                                .filter(|&x| x < num_p)
                                .collect();
                            sim.armies.push(Army {
                                id: ifs_parse_u32(p[1], 1),
                                owner: own,
                                general_name: ifs_unescape(p[3]),
                                color: parse_rgb(p[4]),
                                skill: ifs_parse_u8(p[5], 1),
                                attack_bonus: ifs_parse_f32(p[6], 0.0),
                                defense_bonus: ifs_parse_f32(p[7], 0.0),
                                marshal_id: mid,
                                frontline_enemy: en,
                                frontline_anchor: parse_anchor(p[10]),
                                execute_plan: ifs_parse_bool(p[11]),
                                frontline_provinces: fprovs,
                            });
                        }
                    }
                }
                "FL" => {
                    if p.len() >= 7 {
                        let own = ifs_parse_usize(p[1], num_c);
                        let port = ifs_parse_usize(p[2], num_p);
                        if own < num_c && port < num_p {
                            let mission = if p.len() >= 10 {
                                NavalMission::from_u8(ifs_parse_u8(p[6], 1))
                            } else if ifs_parse_bool(p[6]) {
                                NavalMission::Patrol
                            } else {
                                NavalMission::HoldInPort
                            };
                            let sea_zone = if p.len() >= 8 {
                                ifs_parse_u8(p[7], 0).min((SEA_ZONE_COUNT - 1) as u8)
                            } else {
                                province_sea_zone(sim.provinces[port].lon, sim.provinces[port].lat)
                            };
                            let damage = if p.len() >= 9 {
                                ifs_parse_f32(p[8], 0.0).clamp(0.0, 98.0)
                            } else {
                                0.0
                            };
                            let name = if p.len() >= 10 {
                                ifs_unescape(p[9])
                            } else {
                                "Главная эскадра".to_string()
                            };
                            sim.fleets.push(Fleet {
                                owner: own,
                                name,
                                port_province: port,
                                sea_zone,
                                mission,
                                destroyers: ifs_parse_u32(p[3], 0),
                                cruisers: ifs_parse_u32(p[4], 0),
                                battleships: ifs_parse_u32(p[5], 0),
                                damage,
                            });
                        }
                    }
                }
                "AW" => {
                    if p.len() >= 5 {
                        let own = ifs_parse_usize(p[1], num_c);
                        let prov = ifs_parse_usize(p[2], num_p);
                        if own < num_c && prov < num_p {
                            sim.air_wings.push(AirWing {
                                owner: own,
                                province: prov,
                                mission: am_from_u8(ifs_parse_u8(p[3], 1)),
                                template_idx: ifs_parse_usize(p[4], 0),
                            });
                        }
                    }
                }
                "CLEAR_DIPLO" => {
                    sim.wars.clear();
                    sim.alliances.clear();
                    sim.non_aggression.clear();
                    sim.guarantees.clear();
                    sim.relations.clear();
                    sim.improving_relations.clear();
                    sim.justifications.clear();
                    sim.war_goals.clear();
                    sim.war_scores.clear();
                    sim.war_occupations.clear();
                }
                "WAR" => {
                    if p.len() >= 3 {
                        let a = ifs_parse_usize(p[1], num_c);
                        let b = ifs_parse_usize(p[2], num_c);
                        if a < num_c && b < num_c && a != b {
                            sim.wars.push((a, b));
                        }
                    }
                }
                "AL" => {
                    if p.len() >= 5 {
                        let leader = ifs_parse_usize(p[2], num_c);
                        let members: Vec<usize> = ifs_parse_usize_list(p[4])
                            .into_iter()
                            .filter(|&x| x < num_c)
                            .collect();
                        if leader < num_c && !members.is_empty() {
                            sim.alliances.push(Alliance {
                                name: ifs_unescape(p[1]),
                                leader,
                                color: parse_rgb(p[3]),
                                members,
                            });
                        }
                    }
                }
                "NAP" => {
                    if p.len() >= 3 {
                        let a = ifs_parse_usize(p[1], num_c);
                        let b = ifs_parse_usize(p[2], num_c);
                        if a < num_c && b < num_c && a != b {
                            sim.non_aggression.push((a, b));
                        }
                    }
                }
                "GUA" => {
                    if p.len() >= 3 {
                        let a = ifs_parse_usize(p[1], num_c);
                        let b = ifs_parse_usize(p[2], num_c);
                        if a < num_c && b < num_c && a != b {
                            sim.guarantees.push((a, b));
                        }
                    }
                }
                "REL" => {
                    if p.len() >= 4 {
                        let a = ifs_parse_usize(p[1], num_c);
                        let b = ifs_parse_usize(p[2], num_c);
                        if a < num_c && b < num_c && a != b {
                            sim.relations.push((a, b, ifs_parse_i32(p[3], 0).clamp(-100, 100)));
                        }
                    }
                }
                "IMP" => {
                    if p.len() >= 3 {
                        let a = ifs_parse_usize(p[1], num_c);
                        let b = ifs_parse_usize(p[2], num_c);
                        if a < num_c && b < num_c && a != b {
                            sim.improving_relations.push((a, b));
                        }
                    }
                }
                "JUS" => {
                    if p.len() >= 5 {
                        let a = ifs_parse_usize(p[1], num_c);
                        let b = ifs_parse_usize(p[2], num_c);
                        if a < num_c && b < num_c && a != b {
                            sim.justifications.push(WarGoalJustification {
                                actor: a,
                                target: b,
                                days_done: ifs_parse_u32(p[3], 0),
                                days_total: ifs_parse_u32(p[4], 60).max(1),
                            });
                        }
                    }
                }
                "WG" => {
                    if p.len() >= 4 {
                        let a = ifs_parse_usize(p[1], num_c);
                        let b = ifs_parse_usize(p[2], num_c);
                        if a < num_c && b < num_c && a != b {
                            sim.war_goals.push((a, b, ifs_parse_u32(p[3], 30)));
                        }
                    }
                }
                "WS" => {
                    if p.len() >= 4 {
                        let a = ifs_parse_usize(p[1], num_c);
                        let b = ifs_parse_usize(p[2], num_c);
                        if a < num_c && b < num_c && a != b {
                            sim.war_scores.push((a, b, ifs_parse_f32(p[3], 0.0)));
                        }
                    }
                }
                "WO" => {
                    if p.len() >= 4 {
                        let op = ifs_parse_usize(p[1], num_p);
                        let orig = ifs_parse_usize(p[2], num_c);
                        let occ = ifs_parse_usize(p[3], num_c);
                        if op < num_p && orig < num_c && occ < num_c {
                            sim.war_occupations.push((op, orig, occ));
                        }
                    }
                }
                "PC" => {
                    if p.len() >= 9 {
                        let w = ifs_parse_usize(p[1], num_c);
                        let l = ifs_parse_usize(p[2], num_c);
                        let rec = ifs_parse_usize(p[4], w);
                        if w < num_c && l < num_c {
                            let allies = ifs_parse_usize_list(p[7])
                                .into_iter()
                                .filter(|&x| x < num_c)
                                .collect();
                            let mut claims = Vec::new();
                            if p[8] != "-" && !p[8].is_empty() {
                                for pair in p[8].split(',') {
                                    let mut it = pair.split(':');
                                    if let (Some(ps), Some(rs)) = (it.next(), it.next()) {
                                        if let (Ok(pv), Ok(rv)) = (ps.parse::<usize>(), rs.parse::<usize>()) {
                                            if pv < num_p && rv < num_c {
                                                claims.push((pv, rv));
                                            }
                                        }
                                    }
                                }
                            }
                            sim.peace_conf = Some(PeaceConference {
                                winner: w,
                                loser: l,
                                points_total: ifs_parse_f32(p[3], 0.0),
                                recipient: if rec < num_c { rec } else { w },
                                auto_capitulated: ifs_parse_bool(p[5]),
                                scroll: ifs_parse_usize(p[6], 0),
                                allies,
                                claims,
                            });
                        }
                    }
                }
                "EV" => {
                    if p.len() >= 2 {
                        for (i, ch) in p[1].chars().enumerate() {
                            if i < sim.events.len() {
                                sim.events[i].1 = ch == '1';
                            }
                        }
                    }
                }
                "CLEAR_LOGS" => {
                    sim.logs.clear();
                }
                "LOG" => {
                    if p.len() >= 2 {
                        sim.logs.push(ifs_unescape(p[1]));
                    }
                }
                "END" => {
                    saw_end = true;
                }
                _ => {}
            }
        }

        if !saw_end {
            return Err("Файл сохранения повреждён или обрезан".to_string());
        }

        for c in &mut sim.countries {
            if c.templates.is_empty() {
                c.templates = default_templates();
            }
            if c.ship_templates.is_empty() {
                c.ship_templates = default_ship_templates();
            }
            if c.air_templates.is_empty() {
                c.air_templates = default_air_templates();
            }
        }
        for d in &mut sim.divisions {
            let max_t = sim.countries[d.owner].templates.len();
            if d.template_idx >= max_t {
                d.template_idx = 0;
            }
        }
        for aw in &mut sim.air_wings {
            let max_t = sim.countries[aw.owner].air_templates.len();
            if aw.template_idx >= max_t {
                aw.template_idx = 0;
            }
        }
        for c in &mut sim.countries {
            let max_t = c.templates.len();
            for tq in &mut c.train_queue {
                if tq.template_idx >= max_t {
                    tq.template_idx = 0;
                }
            }
        }

        sim.apply_coastal_flags_only(prov_grid);
        sim.rebuild_war_masks();
        sim.rebuild_econ_cache();
        sim.recompute_supply();
        sim.map_dirty = true;
        Ok(sim)
    }
}
