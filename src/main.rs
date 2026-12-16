mod world_1910;

use macroquad::prelude::*;
use world_1910::*;

const MAP_W: usize = 540;
const MAP_H: usize = 270;

struct Country {
    tag: &'static str,
    name: &'static str,
    color: [u8; 3],
    manpower: f32,
    treasury: f32,
    pp: f32,
}

struct Province {
    name: &'static str,
    owner: usize,
    lon: f32,
    lat: f32,
    region: u8,
    factories: u32,
    terrain: u8,
    neighbors: Vec<usize>,
}

struct Division {
    owner: usize,
    province: usize,
    hp: f32,
    org: f32,
    entrench: f32,
    moving_to: Option<usize>,
    move_progress: f32,
}

struct GameState {
    started: bool,
    player: usize,
    countries: Vec<Country>,
    provinces: Vec<Province>,
    divisions: Vec<Division>,
    wars: Vec<(usize, usize)>,
    events: Vec<(HistEventDef, bool)>,
    logs: Vec<String>,

    // Реальное время
    year: i32,
    month: u32,
    day: u32,
    hour: u32,
    paused: bool,
    speed: u8,
    hour_accum: f32,

    // Камера и сенсорный/мышиный ввод
    cam_x: f32,
    cam_y: f32,
    zoom: f32,
    selected_prov: Option<usize>,
    order_mode: bool,

    used_touch: bool,
    drag_start: Vec2,
    drag_last: Vec2,
    drag_started_on_ui: bool,
    is_panning: bool,
    mouse_down: bool,
    pinch_dist: Option<f32>,
    pinch_mid: Option<Vec2>,
    tap_pos: Option<Vec2>,
    right_click_pos: Option<Vec2>,

    // Карта
    prov_grid: Vec<Option<usize>>,
    map_image: Image,
    map_texture: Texture2D,
    map_dirty: bool,
}

fn lonlat_to_pixel(lon: f32, lat: f32) -> (f32, f32) {
    let px = (lon + 180.0) / 360.0 * MAP_W as f32;
    let py = (90.0 - lat) / 180.0 * MAP_H as f32;
    (px, py)
}

fn point_in_poly(x: f32, y: f32, poly: &[(f32, f32)]) -> bool {
    let mut inside = false;
    let n = poly.len();
    let mut j = n - 1;
    for i in 0..n {
        let (xi, yi) = poly[i];
        let (xj, yj) = poly[j];
        let intersect = ((yi > y) != (yj > y))
            && (x < (xj - xi) * (y - yi) / (yj - yi + 1e-6) + xi);
        if intersect {
            inside = !inside;
        }
        j = i;
    }
    inside
}

fn build_province_grid(provinces: &[Province]) -> Vec<Option<usize>> {
    let lands = landmasses();
    let mut grid = vec![None; MAP_W * MAP_H];

    for py in 0..MAP_H {
        let lat = 90.0 - (py as f32 + 0.5) / MAP_H as f32 * 180.0;
        for px in 0..MAP_W {
            let lon = (px as f32 + 0.5) / MAP_W as f32 * 360.0 - 180.0;
            let mut region_found = None;
            for lm in &lands {
                if point_in_poly(lon, lat, lm.poly) {
                    region_found = Some(lm.region);
                    break;
                }
            }
            if let Some(reg) = region_found {
                let mut best_id = None;
                let mut best_dist = f32::MAX;
                for (idx, p) in provinces.iter().enumerate() {
                    if p.region != reg {
                        continue;
                    }
                    let dlon = p.lon - lon;
                    let dlat = (p.lat - lat) * 1.15;
                    let d2 = dlon * dlon + dlat * dlat;
                    if d2 < best_dist {
                        best_dist = d2;
                        best_id = Some(idx);
                    }
                }
                grid[py * MAP_W + px] = best_id;
            }
        }
    }
    grid
}

fn repaint_map(
    provinces: &[Province],
    countries: &[Country],
    grid: &[Option<usize>],
    image: &mut Image,
    texture: &Texture2D,
) {
    for py in 0..MAP_H {
        for px in 0..MAP_W {
            let idx = py * MAP_W + px;
            let color = match grid[idx] {
                None => {
                    let is_grid = py % 30 == 0 || px % 30 == 0;
                    if is_grid {
                        Color::from_rgba(24, 48, 72, 255)
                    } else {
                        Color::from_rgba(18, 39, 60, 255)
                    }
                }
                Some(pid) => {
                    let owner = provinces[pid].owner;
                    let mut rgb = countries[owner].color;

                    let mut is_country_border = false;
                    let mut is_prov_border = false;
                    for (dx, dy) in [(-1i32, 0), (1, 0), (0, -1), (0, 1)] {
                        let nx = px as i32 + dx;
                        let ny = py as i32 + dy;
                        if nx >= 0 && nx < MAP_W as i32 && ny >= 0 && ny < MAP_H as i32 {
                            match grid[ny as usize * MAP_W + nx as usize] {
                                None => is_country_border = true,
                                Some(npid) if npid != pid => {
                                    if provinces[npid].owner != owner {
                                        is_country_border = true;
                                    } else {
                                        is_prov_border = true;
                                    }
                                }
                                _ => {}
                            }
                        }
                    }

                    if is_country_border {
                        rgb = [
                            (rgb[0] as f32 * 0.45) as u8,
                            (rgb[1] as f32 * 0.45) as u8,
                            (rgb[2] as f32 * 0.45) as u8,
                        ];
                    } else if is_prov_border {
                        rgb = [
                            (rgb[0] as f32 * 0.78) as u8,
                            (rgb[1] as f32 * 0.78) as u8,
                            (rgb[2] as f32 * 0.78) as u8,
                        ];
                    }
                    Color::from_rgba(rgb[0], rgb[1], rgb[2], 255)
                }
            };
            image.set_pixel(px as u32, py as u32, color);
        }
    }
    texture.update(image);
}

fn days_in_month(year: i32, month: u32) -> u32 {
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

fn terrain_name(t: u8) -> &'static str {
    match t {
        0 => "Plains",
        1 => "Forest",
        2 => "Mountains",
        3 => "Desert",
        4 => "Jungle",
        _ => "Plains",
    }
}

fn terrain_defense_bonus(t: u8) -> f32 {
    match t {
        2 => 1.45,
        4 => 1.30,
        1 => 1.15,
        3 => 1.10,
        _ => 1.0,
    }
}

fn ui_scale() -> f32 {
    let sw = screen_width();
    let sh = screen_height();
    (sh / 460.0).min(sw / 840.0).clamp(0.75, 3.0)
}

impl GameState {
    fn new() -> Self {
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

        let prov_grid = build_province_grid(&provinces);
        let mut map_image = Image::gen_image_color(MAP_W as u16, MAP_H as u16, BLACK);
        let map_texture = Texture2D::from_image(&map_image);
        map_texture.set_filter(FilterMode::Nearest);
        repaint_map(&provinces, &countries, &prov_grid, &mut map_image, &map_texture);

        let events = historical_events().into_iter().map(|e| (e, false)).collect();

        Self {
            started: false,
            player: 0,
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
            paused: true,
            speed: 2,
            hour_accum: 0.0,
            cam_x: MAP_W as f32 * 0.53,
            cam_y: MAP_H as f32 * 0.36,
            zoom: 3.0,
            selected_prov: Some(31),
            order_mode: false,
            used_touch: false,
            drag_start: Vec2::ZERO,
            drag_last: Vec2::ZERO,
            drag_started_on_ui: false,
            is_panning: false,
            mouse_down: false,
            pinch_dist: None,
            pinch_mid: None,
            tap_pos: None,
            right_click_pos: None,
            prov_grid,
            map_image,
            map_texture,
            map_dirty: false,
        }
    }

    fn is_over_ui(&self, p: Vec2) -> bool {
        let sw = screen_width();
        let sh = screen_height();
        let s = ui_scale();

        // Верхняя панель
        if p.y <= 46.0 * s {
            return true;
        }
        // Кнопки зума справа
        if p.x >= sw - 54.0 * s && p.y >= 54.0 * s && p.y <= 146.0 * s {
            return true;
        }
        // Нижняя левая панель выбранной провинции
        if self.selected_prov.is_some() && p.x <= 336.0 * s && p.y >= sh - 176.0 * s {
            return true;
        }
        // Нижняя правая панель хроники
        if p.x >= sw - 366.0 * s && p.y >= sh - 134.0 * s {
            return true;
        }
        false
    }

    fn is_at_war(&self, a: usize, b: usize) -> bool {
        a != b && self.wars.iter().any(|&(x, y)| (x == a && y == b) || (x == b && y == a))
    }

    fn declare_war(&mut self, a: usize, b: usize) {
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

    fn make_peace(&mut self, a: usize, b: usize) {
        self.wars.retain(|&(x, y)| !((x == a && y == b) || (x == b && y == a)));
        let msg = format!(
            "{:04}-{:02}-{:02}: Peace signed between {} and {}.",
            self.year, self.month, self.day, self.countries[a].tag, self.countries[b].tag
        );
        self.push_log(msg);
    }

    fn push_log(&mut self, msg: String) {
        self.logs.push(msg);
        if self.logs.len() > 5 {
            self.logs.remove(0);
        }
    }

    fn world_to_screen(&self, wx: f32, wy: f32) -> Vec2 {
        let sx = (wx - self.cam_x) * self.zoom + screen_width() * 0.5;
        let sy = (wy - self.cam_y) * self.zoom + screen_height() * 0.5;
        vec2(sx, sy)
    }

    fn screen_to_world(&self, sx: f32, sy: f32) -> Vec2 {
        let wx = (sx - screen_width() * 0.5) / self.zoom + self.cam_x;
        let wy = (sy - screen_height() * 0.5) / self.zoom + self.cam_y;
        vec2(wx, wy)
    }

    fn province_at_screen(&self, sx: f32, sy: f32) -> Option<usize> {
        let w = self.screen_to_world(sx, sy);
        if w.x < 0.0 || w.y < 0.0 || w.x >= MAP_W as f32 || w.y >= MAP_H as f32 {
            return None;
        }
        self.prov_grid[w.y as usize * MAP_W + w.x as usize]
    }

    fn update_simulation(&mut self, dt: f32) {
        if !self.started || self.paused {
            return;
        }
        let hours_per_sec = match self.speed {
            1 => 2.0,
            2 => 6.0,
            3 => 16.0,
            4 => 40.0,
            _ => 96.0,
        };
        self.hour_accum += dt * hours_per_sec;
        let mut steps = 0;
        while self.hour_accum >= 1.0 && steps < 12 {
            self.hour_accum -= 1.0;
            self.tick_hour();
            steps += 1;
        }
    }

    fn tick_hour(&mut self) {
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
            self.tick_day();
        }
    }

    fn tick_day(&mut self) {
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
            self.run_ai();
        }
    }

    fn run_ai(&mut self) {
        let player = self.player;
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
    
