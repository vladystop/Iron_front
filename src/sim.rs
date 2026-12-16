use crate::world_1910::*;

pub const MAX_BUILD_QUEUE: usize = 64;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuildKind {
    CivFactory,
    MilFactory,
    Infrastructure,
    Fort,
}

impl BuildKind {
    pub fn label(self) -> &'static str {
        match self {
            BuildKind::CivFactory => "Гражд. фабрика",
            BuildKind::MilFactory => "Воен. завод",
            BuildKind::Infrastructure => "Инфраструктура",
            BuildKind::Fort => "Укрепления (Дот)",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            BuildKind::CivFactory => "Гр. фаб.",
            BuildKind::MilFactory => "Воен. зав.",
            BuildKind::Infrastructure => "Инфр.",
            BuildKind::Fort => "Дот",
        }
    }

    pub fn base_cost(self) -> f32 {
        match self {
            BuildKind::CivFactory => 10800.0,
            BuildKind::MilFactory => 7200.0,
            BuildKind::Infrastructure => 4500.0,
            BuildKind::Fort => 1500.0,
        }
    }

    pub fn uses_factory_slot(self) -> bool {
        matches!(self, BuildKind::CivFactory | BuildKind::MilFactory)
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

pub struct Country {
    pub tag: &'static str,
    pub name: &'static str,
    pub color: [u8; 3],
    pub manpower: f32,
    pub pp: f32,

    // Склад снаряжения
    pub rifles: f32,
    pub artillery: f32,
    pub support: f32,

    // Производственные линии (число назначенных военных заводов и их эффективность 0.2..1.0)
    pub line_rifles: u32,
    pub line_artillery: u32,
    pub line_support: u32,
    pub eff_rifles: f32,
    pub eff_artillery: f32,
    pub eff_support: f32,

    // Очередь строительства (до 64 позиций)
    pub build_queue: Vec<BuildOrder>,
}

pub struct Province {
    pub name: &'static str,
    pub owner: usize,
    pub lon: f32,
    pub lat: f32,
    pub region: u8,
    pub civ_factories: u32,
    pub mil_factories: u32,
    pub max_slots: u32,
    pub bonus_slots: u32, // Задел под будущую индустриализацию и фокусы
    pub infrastructure: u8,
    pub forts: u8,
    pub terrain: u8,
    pub neighbors: Vec<usize>,
}

impl Province {
    pub fn total_slots(&self) -> u32 {
        self.max_slots + self.bonus_slots
    }

    pub fn used_slots(&self) -> u32 {
        self.civ_factories + self.mil_factories
    }
}

pub struct Division {
    pub owner: usize,
    pub province: usize,
    pub hp: f32,
    pub org: f32,
    pub entrench: f32,
    pub moving_to: Option<usize>,
    pub move_progress: f32,
}

pub struct Sim {
    pub countries: Vec<Country>,
    pub provinces: Vec<Province>,
    pub divisions: Vec<Division>,
    pub wars: Vec<(usize, usize)>,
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

fn initial_max_slots(owner: usize, lon: f32, lat: f32, region: u8, fac: u32, terrain: u8, start_used: u32) -> u32 {
    let slots = match region {
        // Европа и Британские острова — развитая промышленная база
        2 | 3 => match fac {
            7.. => 12,
            6 => 10,
            5 => 8,
            4 => 7,
            3 => 6,
            _ => if terrain <= 1 { 4 } else { 3 },
        },
        // Северная Америка и Карибы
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
        // Япония
        7 => match fac {
            6.. => 10,
            4..=5 => 8,
            3 => 6,
            _ => 4,
        },
        // Азия (развитые центры Китая/Индии/Кавказа vs слаборазвитые Сибирь/Средняя Азия/Тибет/пустыни)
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
        // Африка и Мадагаскар (колонии с малым числом ячеек)
        4 | 5 => match fac {
            4.. => 5,
            3 => 4,
            2 => if terrain <= 2 { 3 } else { 2 },
            _ => if terrain == 3 { 1 } else { 2 },
        },
        // Южная Америка
        1 => match fac {
            5.. => 8,
            3..=4 => 5,
            2 => 3,
            _ => 2,
        },
        // Австралия и Новая Зеландия
        9 | 10 => match fac {
            4.. => 7,
            3 => 6,
            2 => if terrain == 3 { 3 } else { 4 },
            _ => 2,
        },
        // Острова Океании и Ост-Индия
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
                rifles: (c.treasury * 1.4).max(160.0),
                artillery: (c.treasury * 0.25).max(30.0),
                support: (c.treasury * 0.3).max(40.0),
                line_rifles: 0,
                line_artillery: 0,
                line_support: 0,
                eff_rifles: 0.55,
                eff_artillery: 0.50,
                eff_support: 0.50,
                build_queue: Vec::new(),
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
                    max_slots,
                    bonus_slots: 0,
                    infrastructure: infra,
                    forts: 0,
                    terrain: p.terrain,
                    neighbors: Vec::new(),
                }
            })
            .collect();

        // У каждой державы в её крупнейшем регионе гарантированно есть хотя бы 1 свободная ячейка для развития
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

        // Распределяем стартовые военные заводы по линиям производства
        let mut mil_totals = vec![0u32; countries.len()];
        for p in &provinces {
            mil_totals[p.owner] += p.mil_factories;
        }
        for (cid, &m) in mil_totals.iter().enumerate() {
            let r = (m * 60 / 100).max(if m > 0 { 1 } else { 0 });
            let a = (m.saturating_sub(r)) * 65 / 100;
            let s = m.saturating_sub(r + a);
            countries[cid].line_rifles = r;
            countries[cid].line_artillery = a;
            countries[cid].line_support = s;
        }

        let mut divisions = Vec::new();
        for (pid, p) in provinces.iter().enumerate() {
            let total_fac = p.civ_factories + p.mil_factories;
            let count = (total_fac / 3).max(1);
            for _ in 0..count {
                divisions.push(Division {
                    owner: p.owner,
                    province: pid,
                    hp: 100.0,
                    org: 100.0,
                    entrench: 4.0,
                    moving_to: None,
                    move_progress: 0.0,
                });
            }
        }

        let events = historical_events().into_iter().map(|e| (e, false)).collect();

        Self {
            countries,
            provinces,
            divisions,
            wars: Vec::new(),
            events,
            logs: vec!["1910-01-01: Мир замер в ожидании грядущей бури.".to_string()],
            year: 1910,
            month: 1,
            day: 1,
            hour: 0,
            map_dirty: false,
        }
    }

    pub fn country_factories(&self, cid: usize) -> (u32, u32) {
        let mut civ = 0u32;
        let mut mil = 0u32;
        for p in &self.provinces {
            if p.owner == cid {
                civ += p.civ_factories;
                mil += p.mil_factories;
            }
        }
        (civ, mil)
    }

    pub fn is_country_at_war(&self, cid: usize) -> bool {
        self.wars.iter().any(|&(a, b)| a == cid || b == cid)
    }

    pub fn consumer_goods_civ(&self, cid: usize) -> u32 {
        let (civ, mil) = self.country_factories(cid);
        let rate = if self.is_country_at_war(cid) { 0.15 } else { 0.28 };
        (((civ + mil) as f32 * rate).floor() as u32).min(civ.saturating_sub(1))
    }

    pub fn available_civ(&self, cid: usize) -> u32 {
        let (civ, _) = self.country_factories(cid);
        civ.saturating_sub(self.consumer_goods_civ(cid))
    }

    pub fn assigned_mil(&self, cid: usize) -> u32 {
        let c = &self.countries[cid];
        c.line_rifles + c.line_artillery + c.line_support
    }

    pub fn free_mil(&self, cid: usize) -> u32 {
        let (_, mil) = self.country_factories(cid);
        mil.saturating_sub(self.assigned_mil(cid))
    }

    pub fn clamp_prod_lines(&mut self, cid: usize) {
        let (_, mil) = self.country_factories(cid);
        let c = &mut self.countries[cid];
        while c.line_rifles + c.line_artillery + c.line_support > mil {
            if c.line_support > 0 {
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
                _ => (&mut c.line_support, &mut c.eff_support),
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
                _ => c.line_support = c.line_support.saturating_sub(want_sub),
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
        let infra_bonus = 1.0 + self.provinces[province].infrastructure as f32 * 0.15;
        used_civ as f32 * 5.0 * infra_bonus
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

        if kind.uses_factory_slot() && self.free_building_slots(cid, pid) == 0 {
            let p = &self.provinces[pid];
            let cap = p.total_slots();
            let used = p.used_slots() + self.queued_factory_slots(cid, pid);
            self.push_log(format!(
                "{}: нет свободных ячеек стройки ({}/{})!",
                p.name, used, cap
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
            _ => {}
        }

        // Как в HoI4: если в этом регионе уже строится такой же тип — увеличиваем счётчик в той же строке!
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

    pub fn deploy_division(&mut self, cid: usize, pid: usize) -> bool {
        if self.provinces[pid].owner != cid {
            return false;
        }
        let c = &mut self.countries[cid];
        if c.manpower >= 10.0 && c.rifles >= 100.0 && c.artillery >= 15.0 {
            c.manpower -= 10.0;
            c.rifles -= 100.0;
            c.artillery -= 15.0;
            self.divisions.push(Division {
                owner: cid,
                province: pid,
                hp: 100.0,
                org: 80.0,
                entrench: 0.0,
                moving_to: None,
                move_progress: 0.0,
            });
            self.push_log(format!("Сформирована 1 див.: {}.", self.provinces[pid].name));
            true
        } else {
            self.push_log("Нужно: 10к люд., 100 винт., 15 арт.".to_string());
            false
        }
    }

    pub fn is_at_war(&self, a: usize, b: usize) -> bool {
        a != b && self.wars.iter().any(|&(x, y)| (x == a && y == b) || (x == b && y == a))
    }

    pub fn declare_war(&mut self, a: usize, b: usize) {
        if a == b || self.is_at_war(a, b) {
            return;
        }
        self.wars.push((a, b));
        let msg = format!(
            "{:04}-{:02}-{:02}: {} объявила ВОЙНУ державе {}!",
            self.year, self.month, self.day, self.countries[a].tag, self.countries[b].tag
        );
        self.push_log(msg);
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

    pub fn issue_move_order(&mut self, player: usize, from_prov: usize, to_prov: usize) {
        if !self.provinces[from_prov].neighbors.contains(&to_prov) {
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
        let mut ordered = 0;
        for d in &mut self.divisions {
            if d.owner == player && d.province == from_prov && d.moving_to.is_none() {
                d.moving_to = Some(to_prov);
                d.move_progress = 0.0;
                ordered += 1;
            }
        }
        if ordered > 0 {
            self.push_log(format!(
                "Приказ ({} див.): {} -> {}",
                ordered, self.provinces[from_prov].name, self.provinces[to_prov].name
            ));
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
        let mut org_dmg = vec![0.0f32; n];
        let mut hp_dmg = vec![0.0f32; n];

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

            let defenders: Vec<usize> = (0..n)
                .filter(|&j| {
                    self.divisions[j].province == target
                        && self.is_at_war(att_owner, self.divisions[j].owner)
                })
                .collect();

            if !defenders.is_empty() {
                let def_id = defenders[i % defenders.len()];
                let terrain_mult = terrain_defense_bonus(self.provinces[target].terrain);
                let fort_mult = 1.0 + self.provinces[target].forts as f32 * 0.12;
                let entrench_mult = 1.0 + self.divisions[def_id].entrench * 0.05;
                let att_power = 2.4 * (self.divisions[i].hp / 100.0);
                let def_power = 2.2 * terrain_mult * fort_mult * entrench_mult * (self.divisions[def_id].hp / 100.0);

                org_dmg[def_id] += att_power;
                hp_dmg[def_id] += att_power * 0.28;
                org_dmg[i] += def_power;
                hp_dmg[i] += def_power * 0.24;
            } else {
                let infra_mult = 0.8 + self.provinces[target].infrastructure as f32 * 0.15;
                let speed = (if target_owner == att_owner { 6.5 } else { 4.2 }) * infra_mult;
                self.divisions[i].move_progress += speed;
            }
        }

        let mut captured: Vec<(usize, usize)> = Vec::new();
        for i in 0..n {
            self.divisions[i].org = (self.divisions[i].org - org_dmg[i]).max(0.0);
            self.divisions[i].hp = (self.divisions[i].hp - hp_dmg[i]).max(0.0);

            if self.divisions[i].org <= 5.0 {
                if self.divisions[i].moving_to.is_some() {
                    self.divisions[i].moving_to = None;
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
                    self.divisions[i].moving_to = None;
                    self.divisions[i].move_progress = 0.0;
                    self.divisions[i].entrench = 0.0;
                    if self.is_at_war(owner, self.provinces[target].owner) {
                        captured.push((target, owner));
                    }
                }
            }
        }

        self.divisions.retain(|d| d.hp > 1.0);

        for (pid, new_owner) in captured {
            let old_owner = self.provinces[pid].owner;
            if old_owner != new_owner {
                self.provinces[pid].owner = new_owner;
                self.countries[old_owner].build_queue.retain(|b| b.province != pid);
                self.clamp_prod_lines(old_owner);
                self.map_dirty = true;
                let msg = format!(
                    "{:04}-{:02}-{:02}: {} захватила регион {}!",
                    self.year, self.month, self.day, self.countries[new_owner].tag, self.provinces[pid].name
                );
                self.push_log(msg);
            }
        }

        if new_day {
            self.tick_day(player);
        }
    }

    fn tick_day(&mut self, player: usize) {
        let num_c = self.countries.len();
        let mut completed_logs: Vec<String> = Vec::new();

        for cid in 0..num_c {
            self.clamp_prod_lines(cid);
            let (civ, mil) = self.country_factories(cid);
            let total_fac = (civ + mil) as f32;

            {
                let c = &mut self.countries[cid];
                c.manpower += total_fac * 0.16;
                c.pp = (c.pp + 0.65).min(500.0);

                if c.line_rifles > 0 {
                    c.eff_rifles = (c.eff_rifles + 0.0022).min(1.0);
                    c.rifles += c.line_rifles as f32 * 4.5 * c.eff_rifles;
                }
                if c.line_artillery > 0 {
                    c.eff_artillery = (c.eff_artillery + 0.0020).min(1.0);
                    c.artillery += c.line_artillery as f32 * 0.85 * c.eff_artillery;
                }
                if c.line_support > 0 {
                    c.eff_support = (c.eff_support + 0.0020).min(1.0);
                    c.support += c.line_support as f32 * 1.4 * c.eff_support;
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
        }

        for l in completed_logs {
            self.push_log(l);
        }

        for d in &mut self.divisions {
            if d.moving_to.is_none() {
                d.org = (d.org + 3.5).min(100.0);
                if d.hp < 100.0 && self.countries[d.owner].manpower >= 0.5 && self.countries[d.owner].rifles >= 2.0 {
                    d.hp = (d.hp + 2.0).min(100.0);
                    self.countries[d.owner].manpower -= 0.2;
                    self.countries[d.owner].rifles -= 2.0;
                }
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
            if self.countries[cid].rifles >= 140.0
                && self.countries[cid].artillery >= 20.0
                && self.countries[cid].manpower >= 15.0
            {
                if let Some(pid) = self.provinces.iter().position(|p| p.owner == cid) {
                    self.countries[cid].rifles -= 100.0;
                    self.countries[cid].artillery -= 15.0;
                    self.countries[cid].manpower -= 10.0;
                    self.divisions.push(Division {
                        owner: cid,
                        province: pid,
                        hp: 100.0,
                        org: 85.0,
                        entrench: 0.0,
                        moving_to: None,
                        move_progress: 0.0,
                    });
                }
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
