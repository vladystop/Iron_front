use crate::geo_shapes::compute_coastal_provinces;
use crate::world_1910::*;

pub const MAX_BUILD_QUEUE: usize = 64;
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

pub struct Fleet {
    pub owner: usize,
    pub port_province: usize,
    pub destroyers: u32,
    pub cruisers: u32,
    pub battleships: u32,
    pub patrol_active: bool,
}

impl Fleet {
    pub fn total_ships(&self) -> u32 {
        self.destroyers + self.cruisers + self.battleships
    }

    pub fn naval_power(&self) -> f32 {
        self.destroyers as f32 * ShipKind::Destroyer.power()
            + self.cruisers as f32 * ShipKind::Cruiser.power()
            + self.battleships as f32 * ShipKind::Battleship.power()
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
        self.destroyers as f32 * dd_p + self.cruisers as f32 * ca_p + self.battleships as f32 * bb_p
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

pub fn country_leader_info(tag: &str, cname: &str) -> (&'static str, &'static str, &'static str) {
    match tag {
        "РУС" | "RUS" => ("Николай II", "Самодержавная монархия", "Бесконечная ширь"),
        "ГЕР" | "GER" => ("Вильгельм II", "Кайзеровская империя", "Прусский генштаб"),
        "АВВ" | "АВГ" | "AUH" => ("Франц Иосиф I", "Дуалист. монархия", "Лоскутная империя"),
        "ФРА" | "FRA" => ("Арман Фальер", "Третья республика", "Реванш за Эльзас"),
        "ВБР" | "GBR" => ("Георг V", "Конст. монархия", "Владычица морей"),
        "ОСМ" | "OTT" => ("Мехмед V", "Конст. султанат", "Больной человек Европы"),
        "ИТА" | "ITA" => ("Виктор Эммануил III", "Конст. монархия", "Мечта о Средиземном"),
        "США" | "USA" => ("Уильям Говард Тафт", "Федерат. республика", "Промышленный гигант"),
        "ЯПО" | "JAP" => ("Император Мэйдзи", "Императорская власть", "Восходящее солнце"),
        "КИТ" | "CHI" => ("Император Пу И", "Империя Цин", "Спящий дракон"),
        "ИСП" | "SPA" => ("Альфонсо XIII", "Конст. монархия", "Потерянные колонии"),
        "ПОР" | "POR" => ("Мануэл II", "Конст. монархия", "Заморские владения"),
        "СЕР" | "SER" => ("Пётр I Карагеоргиевич", "Конст. монархия", "Балканский щит"),
        "БОЛ" | "BUL" => ("Фердинанд I", "Царство Болгария", "Пруссия Балкан"),
        "РУМ" | "ROM" => ("Кароль I", "Конст. монархия", "Нефть Плоешти"),
        "ГРЕ" | "GRE" => ("Георг I", "Конст. монархия", "Великая идея"),
        "БРА" | "BRA" => ("Нилу Песанья", "Республика", "Кофейная республика"),
        "АРГ" | "ARG" => ("Хосе Фигероа Алькорта", "Республика", "Житница Юга"),
        "МЕК" | "MEX" => ("Порфирио Диас", "Президентская дикт.", "Порфириат"),
        "ШВЕ" | "SWE" => ("Густав V", "Конст. монархия", "Северный нейтралитет"),
        "НИД" | "HOL" => ("Вильгельмина", "Конст. монархия", "Ост-Индская торговля"),
        "БЕЛ" | "BEL" => ("Альберт I", "Конст. монархия", "Нейтральный барьер"),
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
        "ВБР" | "GBR" => &[
            "Д. Хейг",
            "Г. Плюмер",
            "Э. Алленби",
            "Г. Роулинсон",
            "Дж. Френч",
            "Я. Гамильтон",
        ],
        "АВГ" | "AUH" => &[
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
        "ВБР" | "GBR" => &["Г. Китченер", "У. Робертсон", "Дж. Френч"],
        "АВГ" | "AUH" => &["Ф. Конрад фон Гётцендорф", "Эрцг. Фридрих"],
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

pub struct Sim {
    pub countries: Vec<Country>,
    pub provinces: Vec<Province>,
    pub divisions: Vec<Division>,
    pub armies: Vec<Army>,
    pub marshals: Vec<FieldMarshal>,
    pub next_cmd_id: u32,
    pub fleets: Vec<Fleet>,
    pub air_wings: Vec<AirWing>,
    pub wars: Vec<(usize, usize)>,
    pub alliances: Vec<Alliance>,
    pub non_aggression: Vec<(usize, usize)>,
    pub guarantees: Vec<(usize, usize)>,
    pub events: Vec<(HistEventDef, bool)>,
    pub logs: Vec<String>,
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub map_dirty: bool,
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
            7.. => 12,
            6 => 10,
            5 => 8,
            4 => 7,
            3 => 6,
            _ => if terrain <= 1 { 4 } else { 3 },
        },
        0 => {
            if owner == 7 && lat > 24.0 && lat < 55.0 {
                match fac {
                    8.. => 12,
                    6..=7 => 10,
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

impl Sim {
    pub fn new() -> Self {
        let mut countries: Vec<Country> = countries_1910()
            .into_iter()
            .map(|c| Country {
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
            })
            .collect();

        let mut provinces: Vec<Province> = provinces_1910()
            .into_iter()
            .map(|p| {
                let total = p.factories.max(1);
                let mil = (total * 2 / 5).max(if total >= 3 { 1 } else { 0 });
                let civ = total.saturating_sub(mil).max(1);
                let infra = match total {
                    0..=1 => 1,
                    2..=4 => 2,
                    _ => 3,
                };
                let airbase = if total >= 6 { 2 } else if total >= 4 { 1 } else { 0 };
                let max_slots = initial_max_slots(
                    p.owner,
                    p.lon,
                    p.lat,
                    p.region,
                    p.factories,
                    p.terrain,
                    civ + mil,
                );
                Province {
                    name: p.name,
                    owner: p.owner,
                    lon: p.lon,
                    lat: p.lat,
                    region: p.region,
                    civ_factories: civ,
                    mil_factories: mil,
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
                }
            })
            .collect();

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

        let mut mil_totals = vec![0u32; countries.len()];
        for p in &provinces {
            mil_totals[p.owner] += p.mil_factories;
        }
        for (cid, &m) in mil_totals.iter().enumerate() {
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

        let mut divisions = Vec::new();
        for (pid, p) in provinces.iter().enumerate() {
            let total_fac = p.civ_factories + p.mil_factories;
            let count = (total_fac / 3).max(1);
            let tpl = if p.terrain == 3 || (p.terrain == 0 && total_fac <= 2) { 1 } else { 0 };
            let max_org = countries[p.owner].templates[tpl].max_org;
            for _ in 0..count {
                divisions.push(Division {
                    owner: p.owner,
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
        for group in [&["ВБР", "GBR"][..], &["ФРА", "FRA"][..], &["РУС", "RUS"][..]] {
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
        if let Some(gbr) = find_tag(&["ВБР", "GBR"]) {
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

        Self {
            countries,
            provinces,
            divisions,
            armies: Vec::new(),
            marshals: Vec::new(),
            next_cmd_id: 1,
            fleets: Vec::new(),
            air_wings,
            wars: Vec::new(),
            alliances,
            non_aggression: Vec::new(),
            guarantees,
            events,
            logs: vec!["1910-01-01: Мир замер в ожидании грядущей бури.".to_string()],
            year: 1910,
            month: 1,
            day: 1,
            hour: 0,
            map_dirty: false,
        }
    }

    pub fn apply_coastal_map(&mut self, grid: &[Option<usize>]) {
        let flags = compute_coastal_provinces(&self.provinces, grid);
        for (i, is_c) in flags.into_iter().enumerate() {
            self.provinces[i].coastal = is_c;
        }

        self.fleets.clear();
        for cid in 0..self.countries.len() {
            let best_port = self
                .provinces
                .iter()
                .enumerate()
                .filter(|(_, p)| p.owner == cid && p.coastal)
                .max_by_key(|(_, p)| p.used_slots() * 10 + p.infrastructure as u32)
                .map(|(i, _)| i);

            let Some(pid) = best_port else { continue; };

            let (start_docks, dd, ca, bb) = match cid {
                4 => (4, 16, 10, 6),       // Британия (Гранд-Флит)
                1 => (3, 10, 6, 4),        // Германия (Флот Открытого моря)
                7 => (3, 8, 5, 3),         // США
                3 | 8 => (2, 7, 4, 2),     // Франция и Япония
                0 | 6 | 2 => (2, 5, 3, 2), // Россия, Италия, Австро-Венгрия (Хорватия/Истрия)
                5 | 10 | 11 | 13 | 14 | 19 | 20 | 23 | 26 | 35 | 39 => (1, 3, 1, 0),
                _ => (0, 0, 0, 0),
            };

            if start_docks > 0 {
                self.provinces[pid].dockyards = start_docks;
                let min_cap = self.provinces[pid].used_slots() + 1;
                if self.provinces[pid].max_slots < min_cap {
                    self.provinces[pid].max_slots = min_cap;
                }
            }
            if dd + ca + bb > 0 {
                self.fleets.push(Fleet {
                    owner: cid,
                    port_province: pid,
                    destroyers: dd,
                    cruisers: ca,
                    battleships: bb,
                    patrol_active: true,
                });
            }
        }

        self.recompute_supply();
    }

    pub fn country_factories(&self, cid: usize) -> (u32, u32) {
        let mut civ_f = 0.0f32;
        let mut mil_f = 0.0f32;
        let mut raw_civ = 0u32;
        let mut raw_mil = 0u32;
        for p in &self.provinces {
            if p.owner == cid {
                let mult = p.effective_factory_mult();
                civ_f += p.civ_factories as f32 * mult;
                mil_f += p.mil_factories as f32 * mult;
                raw_civ += p.civ_factories;
                raw_mil += p.mil_factories;
            }
        }
        let civ = (civ_f.round() as u32).max(if raw_civ > 0 { 1 } else { 0 });
        let mil = (mil_f.round() as u32).max(if raw_mil > 0 { 1 } else { 0 });
        (civ, mil)
    }

    pub fn country_dockyards(&self, cid: usize) -> u32 {
        let mut dock_f = 0.0f32;
        let mut raw_d = 0u32;
        for p in &self.provinces {
            if p.owner == cid {
                dock_f += p.dockyards as f32 * p.effective_factory_mult();
                raw_d += p.dockyards;
            }
        }
        (dock_f.round() as u32).max(if raw_d > 0 { 1 } else { 0 })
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
        self.push_log(format!("Регион {} стал национальной территорией!", pname));
        true
    }

    pub fn country_occupation_stats(&self, cid: usize) -> (usize, f32, f32, f32) {
        let mut cnt = 0usize;
        let mut res_sum = 0.0f32;
        let mut comp_sum = 0.0f32;
        let mut gar_sum = 0.0f32;
        for p in &self.provinces {
            if p.owner == cid && !p.is_core(cid) {
                cnt += 1;
                res_sum += p.resistance;
                comp_sum += p.compliance;
                gar_sum += p.garrison_fill;
            }
        }
        if cnt == 0 {
            (0, 0.0, 0.0, 1.0)
        } else {
            let f = cnt as f32;
            (cnt, res_sum / f, comp_sum / f, gar_sum / f)
        }
    }

    pub fn is_country_at_war(&self, cid: usize) -> bool {
        self.wars.iter().any(|&(a, b)| a == cid || b == cid)
    }

    pub fn consumer_goods_civ(&self, cid: usize) -> u32 {
        let (civ, mil) = self.country_factories(cid);
        let rate = self.countries[cid].economy_law.consumer_goods_rate();
        (((civ + mil) as f32 * rate).floor() as u32).min(civ.saturating_sub(1))
    }

    pub fn available_civ(&self, cid: usize) -> u32 {
        let (civ, _) = self.country_factories(cid);
        civ.saturating_sub(self.consumer_goods_civ(cid))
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

    pub fn daily_build_rate(&self, province: usize, used_civ: u32) -> f32 {
        let owner = self.provinces[province].owner;
        let infra_bonus = 1.0 + self.provinces[province].infrastructure as f32 * 0.15;
        let eco_m = self.countries[owner].economy_law.build_speed_mult();
        let tr_m = self.countries[owner].trade_law.prod_mult();
        used_civ as f32 * 5.0 * infra_bonus * eco_m * tr_m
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
        for p in &mut self.provinces {
            p.supplied = false;
        }

        let mut capitals = vec![None; num_c];
        for (pid, p) in self.provinces.iter().enumerate() {
            let score = p.used_slots() * 10 + p.infrastructure as u32;
            match capitals[p.owner] {
                None => capitals[p.owner] = Some((pid, score)),
                Some((_, best_s)) if score > best_s => capitals[p.owner] = Some((pid, score)),
                _ => {}
            }
        }

        let mut q = Vec::new();
        for cid in 0..num_c {
            if let Some((cap, _)) = capitals[cid] {
                self.provinces[cap].supplied = true;
                q.push(cap);
            }
        }

        let mut head = 0;
        while head < q.len() {
            let u = q[head];
            head += 1;
            let own = self.provinces[u].owner;
            for idx in 0..self.provinces[u].neighbors.len() {
                let v = self.provinces[u].neighbors[idx];
                if self.provinces[v].owner == own && !self.provinces[v].supplied {
                    self.provinces[v].supplied = true;
                    q.push(v);
                }
            }
        }

        for cid in 0..num_c {
            let has_sea_supply = self
                .provinces
                .iter()
                .any(|p| p.owner == cid && p.coastal && p.supplied);
            if has_sea_supply {
                let mut sea_q = Vec::new();
                for (pid, p) in self.provinces.iter_mut().enumerate() {
                    if p.owner == cid && p.coastal && !p.supplied {
                        p.supplied = true;
                        sea_q.push(pid);
                    }
                }
                let mut sh = 0;
                while sh < sea_q.len() {
                    let u = sea_q[sh];
                    sh += 1;
                    for idx in 0..self.provinces[u].neighbors.len() {
                        let v = self.provinces[u].neighbors[idx];
                        if self.provinces[v].owner == cid && !self.provinces[v].supplied {
                            self.provinces[v].supplied = true;
                            sea_q.push(v);
                        }
                    }
                }
            }
        }

        for d in &mut self.divisions {
            if d.province < num_p {
                d.supplied = self.provinces[d.province].supplied;
            }
        }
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
        let c = &mut self.countries[cid];
        c.army_xp -= 5.0;
        let t = &mut c.ship_templates[tpl_idx];
        match slot {
            0 => {
                t.hull = match t.hull {
                    ShipKind::Destroyer => ShipKind::Cruiser,
                    ShipKind::Cruiser => ShipKind::Battleship,
                    ShipKind::Battleship => ShipKind::Destroyer,
                };
            }
            1 => t.gun = t.gun.next(),
            2 => t.aux = t.aux.next(),
            3 => t.armor = t.armor.next(),
            4 => t.engine = t.engine.next(),
            _ => t.spec = t.spec.next(),
        }
        t.recompute();
        true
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

    pub fn queue_ship(&mut self, cid: usize, kind: ShipKind) -> bool {
        let tpl_idx = self.countries[cid]
            .ship_templates
            .iter()
            .position(|t| t.hull == kind)
            .unwrap_or(0);
        self.queue_ship_template(cid, tpl_idx)
    }

    pub fn cancel_ship(&mut self, cid: usize, idx: usize) {
        if idx < self.countries[cid].naval_queue.len() {
            self.countries[cid].naval_queue.remove(idx);
        }
    }

    pub fn toggle_fleet_patrol(&mut self, cid: usize, fleet_idx: usize) {
        if let Some(f) = self.fleets.iter_mut().filter(|f| f.owner == cid).nth(fleet_idx) {
            f.patrol_active = !f.patrol_active;
        }
    }

    pub fn country_naval_supremacy(&self, cid: usize) -> f32 {
        let tpls = &self.countries[cid].ship_templates;
        self.fleets
            .iter()
            .filter(|f| f.owner == cid && f.patrol_active)
            .map(|f| f.naval_power_with(tpls))
            .sum()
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
        let c = &mut self.countries[cid];
        c.army_xp -= 5.0;
        let t = &mut c.air_templates[tpl_idx];
        match slot {
            0 => t.frame = t.frame.next(),
            1 => t.weapon = t.weapon.next(),
            2 => t.engine = t.engine.next(),
            _ => t.defense = t.defense.next(),
        }
        t.recompute();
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

    pub fn deploy_air_wing(&mut self, cid: usize, pid: usize) -> bool {
        self.deploy_air_wing_template(cid, pid, 0)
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
        (cas.min(0.50), sup.min(0.36))
    }

    pub fn is_at_war(&self, a: usize, b: usize) -> bool {
        a != b && self.wars.iter().any(|&(x, y)| (x == a && y == b) || (x == b && y == a))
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
            self.push_log(format!(
                "Пакт о ненападении между {} и {} расторгнут.",
                self.countries[actor].tag, self.countries[target].tag
            ));
            return true;
        }
        if self.is_at_war(actor, target) {
            self.push_log("Нельзя заключить пакт во время войны!".to_string());
            return false;
        }
        if self.countries[actor].pp < 15.0 {
            self.push_log("Нужно 15 ПВ для пакта о ненападении!".to_string());
            return false;
        }
        self.countries[actor].pp -= 15.0;
        self.non_aggression.push(pair);
        self.push_log(format!(
            "Заключён пакт о ненападении: {} и {}!",
            self.countries[actor].tag, self.countries[target].tag
        ));
        true
    }

    pub fn toggle_guarantee(&mut self, actor: usize, target: usize) -> bool {
        if actor == target {
            return false;
        }
        if self.is_guaranteeing(actor, target) {
            self.guarantees.retain(|&x| x != (actor, target));
            self.push_log(format!(
                "{} отозвала гарантию независимости {}.",
                self.countries[actor].tag, self.countries[target].tag
            ));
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
        self.push_log(format!(
            "{} гарантирует независимость державы {}!",
            self.countries[actor].tag, self.countries[target].tag
        ));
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
        if self.countries[actor].pp < 25.0 {
            self.push_log("Нужно 25 ПВ для заключения военного союза!".to_string());
            return false;
        }
        self.countries[actor].pp -= 25.0;
        match (al_a, al_b) {
            (Some(ia), None) => {
                self.alliances[ia].members.push(target);
                let aname = self.alliances[ia].name.clone();
                self.push_log(format!("{} вступила в альянс «{}»!", self.countries[target].name, aname));
            }
            (None, Some(ib)) => {
                self.alliances[ib].members.push(actor);
                let aname = self.alliances[ib].name.clone();
                self.push_log(format!("{} вступила в альянс «{}»!", self.countries[actor].name, aname));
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
                self.push_log(format!("Создан военный альянс: {}!", aname));
            }
            _ => {}
        }
        true
    }

    pub fn leave_alliance(&mut self, actor: usize) -> bool {
        let Some(ia) = self.country_alliance(actor) else {
            return false;
        };
        let aname = self.alliances[ia].name.clone();
        self.alliances[ia].members.retain(|&m| m != actor);
        if self.alliances[ia].members.len() < 2 {
            self.alliances.remove(ia);
            self.push_log(format!("Альянс «{}» распался.", aname));
        } else {
            if self.alliances[ia].leader == actor {
                self.alliances[ia].leader = self.alliances[ia].members[0];
            }
            self.push_log(format!("{} вышла из альянса «{}».", self.countries[actor].tag, aname));
        }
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
        for en in enemies {
            if en != ally && !self.are_allies(ally, en) && !self.is_at_war(ally, en) {
                self.non_aggression.retain(|&p| p != (ally.min(en), ally.max(en)));
                self.wars.push((ally, en));
                joined += 1;
            }
        }
        if joined > 0 {
            self.push_log(format!(
                "Союзник {} вступил в вашу войну ({} враг.)!",
                self.countries[ally].tag, joined
            ));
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
        for en in enemies {
            if en != actor && !self.are_allies(actor, en) && !self.is_at_war(actor, en) {
                self.non_aggression.retain(|&p| p != (actor.min(en), actor.max(en)));
                self.wars.push((actor, en));
                joined += 1;
            }
        }
        if joined > 0 {
            self.push_log(format!(
                "{} вступила в войну на стороне союзника {}!",
                self.countries[actor].tag, self.countries[ally].tag
            ));
            true
        } else {
            self.push_log("Вы уже участвуете во всех войнах этого союзника.".to_string());
            false
        }
    }

    pub fn declare_war_paid(&mut self, a: usize, b: usize) -> bool {
        if a == b || self.is_at_war(a, b) {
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
        if self.countries[a].pp < 25.0 {
            self.push_log("Нужно 25 ПВ для объявления войны!".to_string());
            return false;
        }
        self.countries[a].pp -= 25.0;
        self.declare_war(a, b);
        true
    }

    pub fn make_peace_paid(&mut self, a: usize, b: usize) -> bool {
        if !self.is_at_war(a, b) {
            return false;
        }
        if self.countries[a].pp < 50.0 {
            self.push_log("Нужно 50 ПВ для подписания белого мира!".to_string());
            return false;
        }
        self.countries[a].pp -= 50.0;
        self.make_peace(a, b);
        true
    }

    pub fn declare_war(&mut self, a: usize, b: usize) {
        if a == b || self.is_at_war(a, b) {
            return;
        }
        if self.are_allies(a, b) {
            return;
        }
        self.non_aggression.retain(|&p| p != (a.min(b), a.max(b)));
        self.wars.push((a, b));
        let msg = format!(
            "{:04}-{:02}-{:02}: {} объявила ВОЙНУ державе {}!",
            self.year, self.month, self.day, self.countries[a].tag, self.countries[b].tag
        );
        self.push_log(msg);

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
                self.wars.push((m, a));
                self.push_log(format!(
                    "{} вступила в войну за союзника {} против {}!",
                    self.countries[m].tag, self.countries[b].tag, self.countries[a].tag
                ));
            }
        }

        // Вступление гарантов независимости защищающейся стороны
        let guarantors = self.guarantors_of(b);
        for g in guarantors {
            if g != a && g != b && !self.are_allies(a, g) && !self.is_at_war(g, a) {
                self.non_aggression.retain(|&p| p != (g.min(a), g.max(a)));
                self.wars.push((g, a));
                self.push_log(format!(
                    "{} вступила в войну по гарантии {} против {}!",
                    self.countries[g].tag, self.countries[b].tag, self.countries[a].tag
                ));
            }
        }
    }

    pub fn make_peace(&mut self, a: usize, b: usize) {
        self.wars.retain(|&(x, y)| !((x == a && y == b) || (x == b && y == a)));
        let msg = format!(
            "{:04}-{:02}-{:02}: Подписан мир: {} и {}.",
            self.year, self.month, self.day, self.countries[a].tag, self.countries[b].tag
        );
        self.push_log(msg);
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

    fn next_friendly_step(&self, owner: usize, start: usize, targets: &[usize]) -> Option<usize> {
        if targets.is_empty() || targets.contains(&start) {
            return None;
        }
        let n = self.provinces.len();
        let mut is_target = vec![false; n];
        for &t in targets {
            is_target[t] = true;
        }
        let mut first_step = vec![None; n];
        let mut visited = vec![false; n];
        let mut queue = std::collections::VecDeque::new();
        visited[start] = true;

        for &nb in &self.provinces[start].neighbors {
            if self.provinces[nb].owner == owner {
                visited[nb] = true;
                first_step[nb] = Some(nb);
                if is_target[nb] {
                    return Some(nb);
                }
                queue.push_back(nb);
            }
        }

        while let Some(cur) = queue.pop_front() {
            let fs = first_step[cur];
            for &nb in &self.provinces[cur].neighbors {
                if !visited[nb] && self.provinces[nb].owner == owner {
                    visited[nb] = true;
                    first_step[nb] = fs;
                    if is_target[nb] {
                        return fs;
                    }
                    queue.push_back(nb);
                }
            }
        }
        None
    }

    pub fn run_frontlines(&mut self) {
        self.refresh_frontlines();
        let armies_snap = self.armies.clone();
        let num_p = self.provinces.len();
        for army in armies_snap {
            let Some(enemy) = army.frontline_enemy else {
                continue;
            };
            let owner = army.owner;
            let border = &army.frontline_provinces;
            if border.is_empty() {
                continue;
            }
            let at_war = self.is_at_war(owner, enemy);

            let mut is_border = vec![false; num_p];
            for &bp in border {
                is_border[bp] = true;
            }

            let mut border_load = vec![0u32; num_p];
            for d in &self.divisions {
                if d.owner == owner && d.army_id == Some(army.id) {
                    if let Some(mt) = d.moving_to {
                        if is_border[mt] {
                            border_load[mt] += 1;
                        }
                    } else if is_border[d.province] {
                        border_load[d.province] += 1;
                    }
                }
            }

            for di in 0..self.divisions.len() {
                if self.divisions[di].owner != owner
                    || self.divisions[di].army_id != Some(army.id)
                    || self.divisions[di].moving_to.is_some()
                {
                    continue;
                }
                let cur_p = self.divisions[di].province;

                if !is_border[cur_p] {
                    let min_load = border.iter().map(|&bp| border_load[bp]).min().unwrap_or(0);
                    let need_targets: Vec<usize> = border
                        .iter()
                        .copied()
                        .filter(|&bp| border_load[bp] <= min_load + 1)
                        .collect();
                    if let Some(step) = self.next_friendly_step(owner, cur_p, &need_targets) {
                        self.divisions[di].moving_to = Some(step);
                        self.divisions[di].move_progress = 0.0;
                        if is_border[step] {
                            border_load[step] += 1;
                        }
                    }
                    continue;
                }

                if army.execute_plan && at_war && self.divisions[di].org >= 22.0 {
                    let mut best_target: Option<(usize, usize)> = None;
                    for &nb in &self.provinces[cur_p].neighbors {
                        if self.provinces[nb].owner != enemy {
                            continue;
                        }
                        let enemy_divs = self
                            .divisions
                            .iter()
                            .filter(|ed| ed.province == nb && self.is_at_war(owner, ed.owner))
                            .count();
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

                if border_load[cur_p] >= 2 {
                    let mut best_nb: Option<(usize, u32)> = None;
                    for &nb in &self.provinces[cur_p].neighbors {
                        if is_border[nb] && border_load[nb] + 1 < border_load[cur_p] {
                            if best_nb.map(|(_, l)| border_load[nb] < l).unwrap_or(true) {
                                best_nb = Some((nb, border_load[nb]));
                            }
                        }
                    }
                    if let Some((nb, _)) = best_nb {
                        self.divisions[di].moving_to = Some(nb);
                        self.divisions[di].move_progress = 0.0;
                        border_load[cur_p] = border_load[cur_p].saturating_sub(1);
                        border_load[nb] += 1;
                    }
                }
            }
        }
    }

    pub fn find_division_path(&self, owner: usize, start: usize, goal: usize) -> Option<Vec<usize>> {
        if start == goal {
            return None;
        }
        let n = self.provinces.len();
        let mut parent = vec![None; n];
        let mut visited = vec![false; n];
        let mut q = std::collections::VecDeque::new();
        visited[start] = true;
        q.push_back(start);

        let mut found = false;
        while let Some(u) = q.pop_front() {
            for &v in &self.provinces[u].neighbors {
                if visited[v] {
                    continue;
                }
                let v_own = self.provinces[v].owner;
                if v_own != owner && !self.is_at_war(owner, v_own) {
                    continue;
                }
                visited[v] = true;
                parent[v] = Some(u);
                if v == goal {
                    found = true;
                    break;
                }
                q.push_back(v);
            }
            if found {
                break;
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
        if target_owner != player && !self.is_at_war(player, target_owner) {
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
        let first_owner = self.provinces[first_step].owner;
        let is_sea_crossing = self.provinces[from_prov].region != self.provinces[first_step].region
            || (self.provinces[from_prov].lon - self.provinces[first_step].lon).abs() > 12.0
            || (self.provinces[from_prov].lat - self.provinces[first_step].lat).abs() > 10.0;
        if is_sea_crossing && first_owner != player {
            let my_nav = self.country_naval_supremacy(player);
            let en_nav = self.country_naval_supremacy(first_owner);
            if en_nav > my_nav * 1.25 {
                self.push_log(format!(
                    "Флот {} ({:.0}) блокирует высадку! Нужно превосходство на море (ваш флот: {:.0}).",
                    self.countries[first_owner].tag, en_nav, my_nav
                ));
                return;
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
            if steps_cnt > 1 {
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
        let mut org_dmg = vec![0.0f32; n];
        let mut hp_dmg = vec![0.0f32; n];
        let mut xp_gain = vec![0.0f32; self.countries.len()];

        // Группируем атакующие дивизии по целевой провинции для расчёта ширины фронта (80 + 40 за фланг)
        let mut attackers_by_target: Vec<Vec<usize>> = vec![Vec::new(); num_p];
        for i in 0..n {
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
            attackers_by_target[target].push(i);
        }

        for target in 0..num_p {
            if attackers_by_target[target].is_empty() {
                continue;
            }
            let att_list = &attackers_by_target[target];
            let first_att_owner = self.divisions[att_list[0]].owner;
            let target_owner = self.provinces[target].owner;

            let defenders: Vec<usize> = (0..n)
                .filter(|&j| {
                    self.divisions[j].province == target
                        && self.is_at_war(first_att_owner, self.divisions[j].owner)
                })
                .collect();

            if defenders.is_empty() {
                let infra_mult = 0.8 + self.provinces[target].infrastructure as f32 * 0.15;
                for &i in att_list {
                    let att_owner = self.divisions[i].owner;
                    let (att_spd, sup_save) = {
                        let t = &self.countries[att_owner].templates[self.divisions[i].template_idx];
                        (t.speed, t.supply_save)
                    };
                    let sup_mult = if self.divisions[i].supplied {
                        1.0
                    } else {
                        (0.65 + sup_save * 0.35).min(1.0)
                    };
                    let base_spd = (att_spd / 5.0) * (if target_owner == att_owner { 6.5 } else { 4.2 });
                    self.divisions[i].move_progress += base_spd * infra_mult * sup_mult;
                }
            } else {
                let mut from_provs: Vec<usize> = Vec::new();
                for &i in att_list {
                    let fp = self.divisions[i].province;
                    if !from_provs.contains(&fp) {
                        from_provs.push(fp);
                    }
                }
                let max_width = BASE_COMBAT_WIDTH + (from_provs.len().saturating_sub(1) as u32) * FLANK_COMBAT_WIDTH;

                let mut active_att: Vec<usize> = Vec::new();
                let mut used_att_w = 0u32;
                for &i in att_list {
                    let w = self.countries[self.divisions[i].owner].templates[self.divisions[i].template_idx].combat_width;
                    if used_att_w < max_width {
                        active_att.push(i);
                        used_att_w += w;
                    }
                }
                let att_overwidth_pen = if used_att_w > max_width {
                    (1.0 - ((used_att_w - max_width) as f32 / max_width as f32) * 1.5).max(0.67)
                } else {
                    1.0
                };

                let mut active_def: Vec<usize> = Vec::new();
                let mut used_def_w = 0u32;
                for &j in &defenders {
                    let w = self.countries[self.divisions[j].owner].templates[self.divisions[j].template_idx].combat_width;
                    if used_def_w < max_width {
                        active_def.push(j);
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

                for (k, &i) in active_att.iter().enumerate() {
                    let def_id = active_def[k % active_def.len()];
                    let att_owner = self.divisions[i].owner;
                    let def_owner = self.divisions[def_id].owner;

                    let (att_soft, att_brk, att_sup_save, att_hp_save) = {
                        let t = &self.countries[att_owner].templates[self.divisions[i].template_idx];
                        (t.soft_attack, t.breakthrough, t.supply_save, t.hp_save)
                    };
                    let (def_soft, def_def, def_sup_save, def_hp_save) = {
                        let t = &self.countries[def_owner].templates[self.divisions[def_id].template_idx];
                        (t.soft_attack, t.defense, t.supply_save, t.hp_save)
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

                    let att_eff = (att_soft * 0.7 + att_brk * 0.3)
                        * (self.divisions[i].hp / 100.0)
                        * att_sup_mult
                        * att_overwidth_pen
                        * (1.0 + att_cas + att_air + att_cmd_a);
                    let def_eff = (def_soft * 0.55 + def_def * 0.45)
                        * terrain_mult
                        * fort_mult
                        * entrench_mult
                        * (self.divisions[def_id].hp / 100.0)
                        * def_sup_mult
                        * def_overwidth_pen
                        * (1.0 + def_cas + def_air + def_cmd_d);

                    let dmg_to_def = (att_eff / 18.0).clamp(0.6, 6.5) * (1.0 - def_hp_save);
                    let dmg_to_att = (def_eff / 20.0).clamp(0.5, 6.0) * (1.0 - att_hp_save);

                    org_dmg[def_id] += dmg_to_def;
                    hp_dmg[def_id] += dmg_to_def * 0.25;
                    org_dmg[i] += dmg_to_att;
                    hp_dmg[i] += dmg_to_att * 0.22;

                    xp_gain[att_owner] += 0.03;
                    xp_gain[def_owner] += 0.03;
                }
            }
        }

        for (cid, xp) in xp_gain.into_iter().enumerate() {
            if xp > 0.0 {
                self.countries[cid].army_xp = (self.countries[cid].army_xp + xp).min(500.0);
            }
        }

        let mut captured: Vec<(usize, usize)> = Vec::new();
        for i in 0..n {
            self.divisions[i].org = (self.divisions[i].org - org_dmg[i]).max(0.0);
            self.divisions[i].hp = (self.divisions[i].hp - hp_dmg[i]).max(0.0);

            if self.divisions[i].org <= 5.0 {
                if self.divisions[i].moving_to.is_some() {
                    self.divisions[i].moving_to = None;
                    self.divisions[i].move_path.clear();
                    self.divisions[i].move_progress = 0.0;
                } else if org_dmg[i] > 0.0 {
                    let cur = self.divisions[i].province;
                    let own = self.divisions[i].owner;
                    let retreat = self.provinces[cur]
                        .neighbors
                        .iter()
                        .copied()
                        .find(|&nb| self.provinces[nb].owner == own);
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
                    if self.is_at_war(owner, self.provinces[target].owner) {
                        captured.push((target, owner));
                    }
                    if !self.divisions[i].move_path.is_empty() {
                        let next_p = self.divisions[i].move_path.remove(0);
                        let next_own = self.provinces[next_p].owner;
                        let can_enter = self.provinces[target].neighbors.contains(&next_p)
                            && (next_own == owner || self.is_at_war(owner, next_own));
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
        for (pid, new_owner) in captured {
            let old_owner = self.provinces[pid].owner;
            if old_owner != new_owner {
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
                self.map_dirty = true;
                need_supply_update = true;
                let msg = format!(
                    "{:04}-{:02}-{:02}: {} захватила регион {}!",
                    self.year, self.month, self.day, self.countries[new_owner].tag, self.provinces[pid].name
                );
                self.push_log(msg);
            }
        }

        if need_supply_update {
            self.recompute_supply();
        }
        if need_supply_update || self.hour % 4 == 0 {
            self.run_frontlines();
        }

        if new_day {
            self.tick_day(player);
        }
    }

    fn tick_day(&mut self, player: usize) {
        self.recompute_supply();
        let num_c = self.countries.len();
        let mut completed_logs: Vec<String> = Vec::new();

        for cid in 0..num_c {
            self.clamp_prod_lines(cid);
            let (_civ, _mil) = self.country_factories(cid);
            let docks = self.country_dockyards(cid);
            let eff_mp_base: f32 = self
                .provinces
                .iter()
                .filter(|p| p.owner == cid)
                .map(|p| (p.used_slots().max(1) as f32) * p.effective_manpower_mult())
                .sum();

            let at_war = self.is_country_at_war(cid);
            {
                let c = &mut self.countries[cid];
                let mp_m = c.conscription_law.manpower_mult();
                let tr_m = c.trade_law.prod_mult();
                c.manpower += eff_mp_base * 0.16 * mp_m;
                c.pp = (c.pp + 0.65).min(9999.0);
                if at_war {
                    c.army_xp = (c.army_xp + 0.15).min(500.0);
                    c.war_support = (c.war_support + 0.06).min(100.0);
                    c.stability = (c.stability - 0.015).max(35.0);
                } else {
                    c.stability = (c.stability + 0.025).min(95.0);
                    c.war_support = (c.war_support - 0.01).max(30.0);
                }

                if c.line_rifles > 0 {
                    c.eff_rifles = (c.eff_rifles + 0.0022).min(1.0);
                    c.rifles += c.line_rifles as f32 * 4.5 * c.eff_rifles * tr_m;
                }
                if c.line_artillery > 0 {
                    c.eff_artillery = (c.eff_artillery + 0.0020).min(1.0);
                    c.artillery += c.line_artillery as f32 * 0.85 * c.eff_artillery * tr_m;
                }
                if c.line_support > 0 {
                    c.eff_support = (c.eff_support + 0.0020).min(1.0);
                    c.support += c.line_support as f32 * 1.4 * c.eff_support * tr_m;
                }
                if c.line_planes > 0 {
                    c.eff_planes = (c.eff_planes + 0.0018).min(1.0);
                    c.planes += c.line_planes as f32 * 0.45 * c.eff_planes * tr_m;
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
                            self.fleets.push(Fleet {
                                owner: cid,
                                port_province: port,
                                destroyers: u32::from(kind == ShipKind::Destroyer),
                                cruisers: u32::from(kind == ShipKind::Cruiser),
                                battleships: u32::from(kind == ShipKind::Battleship),
                                patrol_active: true,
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
        }

        // Ежедневный расчёт гарнизонов, сопротивления и подчинения на ненациональных территориях (HoI4)
        let num_p = self.provinces.len();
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

        for l in completed_logs {
            self.push_log(l);
        }

        for d in &mut self.divisions {
            let (max_org, sup_save) = {
                let t = &self.countries[d.owner].templates[d.template_idx];
                (t.max_org, t.supply_save)
            };
            if !d.supplied {
                d.org = (d.org - 2.2 * (1.0 - sup_save)).max(10.0);
                d.hp = (d.hp - 0.6 * (1.0 - sup_save)).max(15.0);
            } else if d.moving_to.is_none() {
                d.org = (d.org + 3.5).min(max_org);
                if d.hp < 100.0 && self.countries[d.owner].manpower >= 0.5 && self.countries[d.owner].rifles >= 2.0 {
                    d.hp = (d.hp + 2.0).min(100.0);
                    self.countries[d.owner].manpower -= 0.2;
                    self.countries[d.owner].rifles -= 2.0;
                }
            }
        }

        if self.day % 3 == 0 {
            let f_len = self.fleets.len();
            let mut dd_loss = vec![0u32; f_len];
            let mut ca_loss = vec![0u32; f_len];
            for i in 0..f_len {
                if !self.fleets[i].patrol_active {
                    continue;
                }
                for j in (i + 1)..f_len {
                    if !self.fleets[j].patrol_active {
                        continue;
                    }
                    let a = self.fleets[i].owner;
                    let b = self.fleets[j].owner;
                    if !self.is_at_war(a, b) {
                        continue;
                    }
                    let pa = self.fleets[i].naval_power_with(&self.countries[a].ship_templates);
                    let pb = self.fleets[j].naval_power_with(&self.countries[b].ship_templates);
                    if pa > pb * 1.15 && self.fleets[j].destroyers > 0 {
                        dd_loss[j] = 1;
                    } else if pb > pa * 1.15 && self.fleets[i].destroyers > 0 {
                        dd_loss[i] = 1;
                    } else if pa > pb * 1.6 && self.fleets[j].cruisers > 0 {
                        ca_loss[j] = 1;
                    } else if pb > pa * 1.6 && self.fleets[i].cruisers > 0 {
                        ca_loss[i] = 1;
                    }
                    break;
                }
            }
            for i in 0..f_len {
                self.fleets[i].destroyers = self.fleets[i].destroyers.saturating_sub(dd_loss[i]);
                self.fleets[i].cruisers = self.fleets[i].cruisers.saturating_sub(ca_loss[i]);
            }
            self.fleets.retain(|f| f.total_ships() > 0);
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
        for l in pending_logs {
            self.push_log(l);
        }
        for (a, b) in pending_wars {
            self.declare_war(a, b);
        }

        if self.day % 3 == 0 {
            self.run_ai(player);
        }
    }

    fn run_ai(&mut self, player: usize) {
        let num_c = self.countries.len();
        for cid in 0..num_c {
            if cid == player {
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
                && self.countries[cid].rifles >= 160.0
                && self.countries[cid].artillery >= 20.0
                && self.countries[cid].manpower >= 15.0
            {
                if let Some(pid) = self.provinces.iter().position(|p| p.owner == cid) {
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
