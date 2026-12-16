use crate::world_1910::*;

pub struct Country {
    pub tag: &'static str,
    pub name: &'static str,
    pub color: [u8; 3],
    pub manpower: f32,
    pub treasury: f32,
    pub pp: f32,
}

pub struct Province {
    pub name: &'static str,
    pub owner: usize,
    pub lon: f32,
    pub lat: f32,
    pub region: u8,
    pub factories: u32,
    pub terrain: u8,
    pub neighbors: Vec<usize>,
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
        0 => "Plains",
        1 => "Forest",
        2 => "Mountains",
        3 => "Desert",
        4 => "Jungle",
        _ => "Plains",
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

impl Sim {
    pub fn new() -> Self {
        let countries: Vec<Country> = countries_1910()
            .into_iter()
            .map(|c| Country {
                tag: c.tag,
                name: c.name,
                color: c.color,
                manpower: c.manpower,
                treasury: c.treasury,
                pp: 60.0,
            })
            .collect();

        let mut provinces: Vec<Province> = provinces_1910()
            .into_iter()
            .map(|p| Province {
                name: p.name,
                owner: p.owner,
                lon: p.lon,
                lat: p.lat,
                region: p.region,
                factories: p.factories,
                terrain: p.terrain,
                neighbors: Vec::new(),
            })
            .collect();

        let mut links = province_links();
        // Переправа через Берингов пролив (Аляска <-> Дальний Восток)
        links.push((0, 52));

        for (a, b) in links {
            if a < provinces.len() && b < provinces.len() {
                if !provinces[a].neighbors.contains(&b) {
                    provinces[a].neighbors.push(b);
                }
                if !provinces[b].neighbors.contains(&a) {
                    provinces[b].neighbors.push(a);
                }
            }
        }

        let mut divisions = Vec::new();
        for (pid, p) in provinces.iter().enumerate() {
            let count = (p.factories / 3).max(1);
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
            logs: vec!["1910-01-01: World awaits the coming storm.".to_string()],
            year: 1910,
            month: 1,
            day: 1,
            hour: 0,
            map_dirty: false,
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
            "{:04}-{:02}-{:02}: {} declared WAR on {}!",
            self.year, self.month, self.day, self.countries[a].tag, self.countries[b].tag
        );
        self.push_log(msg);
    }

    pub fn make_peace(&mut self, a: usize, b: usize) {
        self.wars.retain(|&(x, y)| !((x == a && y == b) || (x == b && y == a)));
        let msg = format!(
            "{:04}-{:02}-{:02}: Peace signed between {} and {}.",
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
                "Declare war on {} to enter {}!",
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
                "Ordered {} div(s): {} -> {}",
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
                let entrench_mult = 1.0 + self.divisions[def_id].entrench * 0.05;
                let att_power = 2.4 * (self.divisions[i].hp / 100.0);
                let def_power = 2.2 * terrain_mult * entrench_mult * (self.divisions[def_id].hp / 100.0);

                org_dmg[def_id] += att_power;
                hp_dmg[def_id] += att_power * 0.28;
                org_dmg[i] += def_power;
                hp_dmg[i] += def_power * 0.24;
            } else {
                let speed = if target_owner == att_owner { 6.5 } else { 4.2 };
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
                self.map_dirty = true;
                let msg = format!(
                    "{:04}-{:02}-{:02}: {} captured {}!",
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
        let mut factories_by_country = vec![0u32; self.countries.len()];
        for p in &self.provinces {
            factories_by_country[p.owner] += p.factories;
        }
        for (cid, c) in self.countries.iter_mut().enumerate() {
            let fac = factories_by_country[cid] as f32;
            c.treasury += fac * 0.45;
            c.manpower += fac * 0.18;
            c.pp = (c.pp + 0.6).min(500.0);
        }

        for d in &mut self.divisions {
            if d.moving_to.is_none() {
                d.org = (d.org + 3.5).min(100.0);
                if d.hp < 100.0 && self.countries[d.owner].manpower >= 0.5 {
                    d.hp = (d.hp + 2.0).min(100.0);
                    self.countries[d.owner].manpower -= 0.2;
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
                    "{:04}-{:02}-{:02} [EVENT]: {}",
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
        for cid in 0..self.countries.len() {
            if cid == player {
                continue;
            }
            if self.countries[cid].treasury >= 90.0 && self.countries[cid].manpower >= 15.0 {
                if let Some(pid) = self.provinces.iter().position(|p| p.owner == cid) {
                    self.countries[cid].treasury -= 60.0;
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
