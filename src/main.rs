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

    fn issue_move_order(&mut self, from_prov: usize, to_prov: usize) {
        if !self.provinces[from_prov].neighbors.contains(&to_prov) {
            return;
        }
        let target_owner = self.provinces[to_prov].owner;
        if target_owner != self.player && !self.is_at_war(self.player, target_owner) {
            self.push_log(format!(
                "Declare war on {} to enter {}!",
                self.countries[target_owner].tag, self.provinces[to_prov].name
            ));
            return;
        }
        let mut ordered = 0;
        for d in &mut self.divisions {
            if d.owner == self.player && d.province == from_prov && d.moving_to.is_none() {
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

    fn handle_input(&mut self, dt: f32) {
        let s = ui_scale();
        let min_zoom = (screen_width() / MAP_W as f32).max(1.2);
        let max_zoom = min_zoom * 8.0;
        self.tap_pos = None;
        self.right_click_pos = None;

        // Клавиатура (для ПК)
        let pan_speed = 240.0 / self.zoom;
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
            self.cam_y -= pan_speed * dt;
        }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
            self.cam_y += pan_speed * dt;
        }
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
            self.cam_x -= pan_speed * dt;
        }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
            self.cam_x += pan_speed * dt;
        }

        let (_, wy) = mouse_wheel();
        if wy != 0.0 {
            self.zoom = (self.zoom * if wy > 0.0 { 1.15 } else { 0.87 }).clamp(min_zoom, max_zoom);
        }
        if is_key_pressed(KeyCode::Equal) {
            self.zoom = (self.zoom * 1.2).clamp(min_zoom, max_zoom);
        }
        if is_key_pressed(KeyCode::Minus) {
            self.zoom = (self.zoom * 0.83).clamp(min_zoom, max_zoom);
        }

        // Сенсорное управление (1 палец — панорамирование/тап, 2 пальца — pinch-to-zoom)
        let all_touches = touches();
        if !all_touches.is_empty() {
            self.used_touch = true;

            let active: Vec<&Touch> = all_touches
                .iter()
                .filter(|t| !matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled))
                .collect();

            if active.len() >= 2 {
                let p0 = active[0].position;
                let p1 = active[1].position;
                let dist = p0.distance(p1).max(1.0);
                let mid = (p0 + p1) * 0.5;

                if let (Some(prev_dist), Some(prev_mid)) = (self.pinch_dist, self.pinch_mid) {
                    let factor = (dist / prev_dist).clamp(0.75, 1.35);
                    self.zoom = (self.zoom * factor).clamp(min_zoom, max_zoom);
                    let delta = mid - prev_mid;
                    self.cam_x -= delta.x / self.zoom;
                    self.cam_y -= delta.y / self.zoom;
                }
                self.pinch_dist = Some(dist);
                self.pinch_mid = Some(mid);
                self.is_panning = true;
            } else if active.len() == 1 {
                let t = active[0];
                if self.pinch_dist.is_some() {
                    self.pinch_dist = None;
                    self.pinch_mid = None;
                    self.drag_last = t.position;
                } else if t.phase == TouchPhase::Started {
                    self.drag_start = t.position;
                    self.drag_last = t.position;
                    self.drag_started_on_ui = self.is_over_ui(t.position);
                    self.is_panning = false;
                } else {
                    let delta = t.position - self.drag_last;
                    if !self.drag_started_on_ui
                        && !self.is_panning
                        && t.position.distance(self.drag_start) > 12.0 * s
                    {
                        self.is_panning = true;
                    }
                    if self.is_panning {
                        self.cam_x -= delta.x / self.zoom;
                        self.cam_y -= delta.y / self.zoom;
                    }
                    self.drag_last = t.position;
                }
            } else {
                if !self.is_panning {
                    if let Some(ended) = all_touches.iter().find(|t| t.phase == TouchPhase::Ended) {
                        self.tap_pos = Some(ended.position);
                    }
                }
                self.pinch_dist = None;
                self.pinch_mid = None;
                self.is_panning = false;
                self.drag_started_on_ui = false;
            }
        } else if !self.used_touch {
            let m = vec2(mouse_position().0, mouse_position().1);
            if is_mouse_button_pressed(MouseButton::Left) {
                self.mouse_down = true;
                self.drag_start = m;
                self.drag_last = m;
                self.drag_started_on_ui = self.is_over_ui(m);
                self.is_panning = false;
            }
            if self.mouse_down && is_mouse_button_down(MouseButton::Left) {
                let delta = m - self.drag_last;
                if !self.drag_started_on_ui && !self.is_panning && m.distance(self.drag_start) > 8.0 {
                    self.is_panning = true;
                }
                if self.is_panning {
                    self.cam_x -= delta.x / self.zoom;
                    self.cam_y -= delta.y / self.zoom;
                }
                self.drag_last = m;
            }
            if is_mouse_button_released(MouseButton::Left) {
                if self.mouse_down && !self.is_panning {
                    self.tap_pos = Some(m);
                }
                self.mouse_down = false;
                self.is_panning = false;
            }
            if is_mouse_button_pressed(MouseButton::Right) {
                self.right_click_pos = Some(m);
            }
        }

        self.zoom = self.zoom.clamp(min_zoom, max_zoom);
        self.cam_x = self.cam_x.clamp(20.0, MAP_W as f32 - 20.0);
        self.cam_y = self.cam_y.clamp(20.0, MAP_H as f32 - 20.0);
    }

    fn draw_map(&self) {
        let s = ui_scale();
        let top_left = self.world_to_screen(0.0, 0.0);
        let size = vec2(MAP_W as f32 * self.zoom, MAP_H as f32 * self.zoom);
        draw_texture_ex(
            &self.map_texture,
            top_left.x,
            top_left.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(size),
                ..Default::default()
            },
        );

        // Линии связей выбранной провинции
        if let Some(sel) = self.selected_prov {
            let (px, py) = lonlat_to_pixel(self.provinces[sel].lon, self.provinces[sel].lat);
            let p1 = self.world_to_screen(px, py);
            for &nb in &self.provinces[sel].neighbors {
                let (nx, ny) = lonlat_to_pixel(self.provinces[nb].lon, self.provinces[nb].lat);
                let p2 = self.world_to_screen(nx, ny);
                let is_enemy = self.is_at_war(self.provinces[sel].owner, self.provinces[nb].owner);
                let col = if is_enemy {
                    Color::from_rgba(245, 75, 75, 220)
                } else if self.order_mode {
                    Color::from_rgba(110, 245, 140, 220)
                } else {
                    Color::from_rgba(240, 220, 120, 140)
                };
                draw_line(p1.x, p1.y, p2.x, p2.y, 2.2 * s, col);
                if self.order_mode {
                    draw_circle_lines(p2.x, p2.y, 12.0 * s, 2.2 * s, col);
                }
            }
            draw_circle_lines(p1.x, p1.y, 14.0 * s, 2.5 * s, GOLD);
        }

        // Стрелки марша и боёв
        for d in &self.divisions {
            if let Some(target) = d.moving_to {
                let (x1, y1) = lonlat_to_pixel(self.provinces[d.province].lon, self.provinces[d.province].lat);
                let (x2, y2) = lonlat_to_pixel(self.provinces[target].lon, self.provinces[target].lat);
                let s1 = self.world_to_screen(x1, y1);
                let s2 = self.world_to_screen(x2, y2);
                let hostile = self.is_at_war(d.owner, self.provinces[target].owner);
                let col = if hostile { RED } else { Color::from_rgba(120, 235, 140, 220) };
                draw_line(s1.x, s1.y, s2.x, s2.y, 2.8 * s, col);
                let mid = s1.lerp(s2, (d.move_progress / 100.0).clamp(0.1, 0.9));
                draw_circle(mid.x, mid.y, if hostile { 6.5 * s } else { 4.0 * s }, col);
            }
        }

        // Счётчики дивизий
        for (pid, p) in self.provinces.iter().enumerate() {
            let (px, py) = lonlat_to_pixel(p.lon, p.lat);
            let pos = self.world_to_screen(px, py);

            let mut count = 0u32;
            let mut avg_org = 0.0f32;
            let mut owner_tag = self.countries[p.owner].tag;
            let mut owner_col = self.countries[p.owner].color;
            for d in &self.divisions {
                if d.province == pid {
                    count += 1;
                    avg_org += d.org;
                    owner_tag = self.countries[d.owner].tag;
                    owner_col = self.countries[d.owner].color;
                }
            }
            if count > 0 {
                avg_org /= count as f32;
                let bw = 38.0 * s;
                let bh = 17.0 * s;
                draw_rectangle(pos.x - bw * 0.5, pos.y - bh * 0.5, bw, bh, Color::from_rgba(20, 24, 30, 235));
                draw_rectangle(
                    pos.x - bw * 0.5 + 1.0 * s,
                    pos.y - bh * 0.5 + 1.0 * s,
                    5.0 * s,
                    bh - 2.0 * s,
                    Color::from_rgba(owner_col[0], owner_col[1], owner_col[2], 255),
                );
                draw_rectangle(
                    pos.x - bw * 0.5 + 7.0 * s,
                    pos.y + bh * 0.5 - 3.5 * s,
                    (bw - 8.5 * s) * (avg_org / 100.0),
                    2.5 * s,
                    Color::from_rgba(90, 220, 110, 255),
                );
                draw_rectangle_lines(pos.x - bw * 0.5, pos.y - bh * 0.5, bw, bh, 1.0 * s, LIGHTGRAY);
                draw_text(
                    &format!("{} {}", owner_tag, count),
                    pos.x - 11.0 * s,
                    pos.y + 3.0 * s,
                    12.5 * s,
                    WHITE,
                );
            } else {
                draw_circle(pos.x, pos.y, 2.5 * s, Color::from_rgba(255, 255, 255, 160));
            }
        }
    }

    fn draw_hud_and_actions(&mut self) {
        let sw = screen_width();
        let sh = screen_height();
        let s = ui_scale();
        let tap = self.tap_pos;
        let mut ui_hit = false;

        if self.started {
            if is_key_pressed(KeyCode::Space) { self.paused = !self.paused; }
            if is_key_pressed(KeyCode::Key1) { self.speed = 1; }
            if is_key_pressed(KeyCode::Key2) { self.speed = 2; }
            if is_key_pressed(KeyCode::Key3) { self.speed = 3; }
            if is_key_pressed(KeyCode::Key4) { self.speed = 4; }
            if is_key_pressed(KeyCode::Key5) { self.speed = 5; }
        }

        // Верхняя панель
        draw_rectangle(0.0, 0.0, sw, 44.0 * s, Color::from_rgba(18, 22, 28, 240));
        draw_line(0.0, 44.0 * s, sw, 44.0 * s, 2.0 * s, Color::from_rgba(180, 150, 80, 220));

        let pc = &self.countries[self.player];
        draw_rectangle(8.0 * s, 9.0 * s, 26.0 * s, 26.0 * s, Color::from_rgba(pc.color[0], pc.color[1], pc.color[2], 255));
        draw_rectangle_lines(8.0 * s, 9.0 * s, 26.0 * s, 26.0 * s, 1.5 * s, GOLD);

        let total_fac: u32 = self.provinces.iter().filter(|p| p.owner == self.player).map(|p| p.factories).sum();
        let total_div = self.divisions.iter().filter(|d| d.owner == self.player).count();
        draw_text(
            &format!(
                "{} | MP:{:.0}k  IC:{:.0}(+{})  PP:{:.0}  DIV:{}",
                pc.tag, pc.manpower, pc.treasury, total_fac, pc.pp, total_div
            ),
            40.0 * s,
            28.0 * s,
            17.0 * s,
            WHITE,
        );

        // Время и кнопки скорости
        let date_str = format!("{:04}-{:02}-{:02} {:02}h", self.year, self.month, self.day, self.hour);
        draw_text(&date_str, sw - 332.0 * s, 28.0 * s, 18.0 * s, GOLD);

        if self.started {
            if ui_button(sw - 196.0 * s, 7.0 * s, 68.0 * s, 30.0 * s, if self.paused { "PLAY" } else { "PAUSE" }, !self.paused, s, tap) {
                self.paused = !self.paused;
                ui_hit = true;
            }
            for sp in 1..=5u8 {
                let bx = sw - 122.0 * s + (sp as f32 - 1.0) * 23.0 * s;
                if ui_button(bx, 7.0 * s, 21.0 * s, 30.0 * s, &format!("{}", sp), self.speed == sp, s, tap) {
                    self.speed = sp;
                    ui_hit = true;
                }
            }
        } else {
            if ui_button(sw - 160.0 * s, 7.0 * s, 150.0 * s, 30.0 * s, "START 1910", true, s, tap) {
                self.started = true;
                self.paused = false;
                ui_hit = true;
            }
            draw_rectangle(sw * 0.5 - 220.0 * s, 52.0 * s, 440.0 * s, 30.0 * s, Color::from_rgba(18, 22, 28, 225));
            draw_text(
                "Tap ANY country on the map, then press START 1910",
                sw * 0.5 - 208.0 * s,
                72.0 * s,
                16.0 * s,
                GOLD,
            );
        }

        // Подсказка в режиме приказа на движение/атаку
        if self.started && self.order_mode {
            draw_rectangle(sw * 0.5 - 190.0 * s, 52.0 * s, 380.0 * s, 28.0 * s, Color::from_rgba(24, 58, 32, 235));
            draw_rectangle_lines(sw * 0.5 - 190.0 * s, 52.0 * s, 380.0 * s, 28.0 * s, 1.5 * s, GREEN);
            draw_text(
                "TAP A HIGHLIGHTED NEIGHBOR PROVINCE",
                sw * 0.5 - 165.0 * s,
                71.0 * s,
                16.0 * s,
                WHITE,
            );
        }

        // Кнопки зума справа
        let min_zoom = (sw / MAP_W as f32).max(1.2);
        let max_zoom = min_zoom * 8.0;
        if ui_button(sw - 46.0 * s, 58.0 * s, 38.0 * s, 38.0 * s, " +", false, s, tap) {
            self.zoom = (self.zoom * 1.28).clamp(min_zoom, max_zoom);
            ui_hit = true;
        }
        if ui_button(sw - 46.0 * s, 102.0 * s, 38.0 * s, 38.0 * s, " -", false, s, tap) {
            self.zoom = (self.zoom * 0.78).clamp(min_zoom, max_zoom);
            ui_hit = true;
        }

        // Нижняя левая панель выбранной провинции
        if let Some(pid) = self.selected_prov {
            let px = 10.0 * s;
            let py = sh - 170.0 * s;
            draw_rectangle(px, py, 322.0 * s, 160.0 * s, Color::from_rgba(18, 22, 28, 238));
            draw_rectangle_lines(px, py, 322.0 * s, 160.0 * s, 1.5 * s, Color::from_rgba(140, 130, 100, 220));

            let p = &self.provinces[pid];
            let owner = p.owner;
            let divs_here = self.divisions.iter().filter(|d| d.province == pid && d.owner == owner).count();
            draw_text(p.name, px + 10.0 * s, py + 23.0 * s, 19.0 * s, GOLD);
            draw_text(
                &format!("{} [{}] | {}", self.countries[owner].name, self.countries[owner].tag, terrain_name(p.terrain)),
                px + 10.0 * s,
                py + 44.0 * s,
                14.5 * s,
                WHITE,
            );
            draw_text(
                &format!("Factories: {}  |  Divisions: {}", p.factories, divs_here),
                px + 10.0 * s,
                py + 64.0 * s,
                14.5 * s,
                LIGHTGRAY,
            );

            if self.started {
                if owner == self.player {
                    if ui_button(px + 10.0 * s, py + 76.0 * s, 148.0 * s, 34.0 * s, "+ Div (50 IC)", false, s, tap) {
                        ui_hit = true;
                        if self.countries[self.player].treasury >= 50.0 && self.countries[self.player].manpower >= 10.0 {
                            self.countries[self.player].treasury -= 50.0;
                            self.countries[self.player].manpower -= 10.0;
                            self.divisions.push(Division {
                                owner: self.player,
                                province: pid,
                                hp: 100.0,
                                org: 80.0,
                                entrench: 0.0,
                                moving_to: None,
                                move_progress: 0.0,
                            });
                            self.push_log(format!("Recruited 1 division in {}.", self.provinces[pid].name));
                        }
                    }
                    if ui_button(px + 164.0 * s, py + 76.0 * s, 148.0 * s, 34.0 * s, "+ Fac (120 IC)", false, s, tap) {
                        ui_hit = true;
                        if self.countries[self.player].treasury >= 120.0 {
                            self.countries[self.player].treasury -= 120.0;
                            self.provinces[pid].factories += 1;
                            self.push_log(format!("Built factory in {}.", self.provinces[pid].name));
                        }
                    }
                    if ui_button(
                        px + 10.0 * s,
                        py + 116.0 * s,
                        302.0 * s,
                        34.0 * s,
                        if self.order_mode { "CANCEL ORDER" } else { "MOVE / ATTACK NEIGHBOR" },
                        self.order_mode,
                        s,
                        tap,
                    ) {
                        self.order_mode = !self.order_mode;
                        ui_hit = true;
                    }
                } else {
                    let at_war = self.is_at_war(self.player, owner);
                    if !at_war {
                        if ui_button(px + 10.0 * s, py + 92.0 * s, 302.0 * s, 40.0 * s, "DECLARE WAR (25 PP)", false, s, tap) {
                            ui_hit = true;
                             if self.countries[self.player].pp >= 25.0 {
                                self.countries[self.player].pp -= 25.0;
                                self.declare_war(self.player, owner);
                            }
                        }
                    } else if ui_button(px + 10.0 * s, py + 92.0 * s, 302.0 * s, 40.0 * s, "SIGN WHITE PEACE (50 PP)", true, s, tap) {
                        ui_hit = true;
                        if self.countries[self.player].pp >= 50.0 {
                            self.countries[self.player].pp -= 50.0;
                            self.make_peace(self.player, owner);
                        }
                    }
                }
            }
        }

        // Нижняя правая панель журнала событий
        let lx = sw - 360.0 * s;
        let ly = sh - 128.0 * s;
        draw_rectangle(lx, ly, 350.0 * s, 118.0 * s, Color::from_rgba(18, 22, 28, 225));
        draw_rectangle_lines(lx, ly, 350.0 * s, 118.0 * s, 1.0 * s, DARKGRAY);
        draw_text("WORLD CHRONICLE (Iron Front: 1910)", lx + 8.0 * s, ly + 17.0 * s, 14.0 * s, GOLD);
        for (i, line) in self.logs.iter().enumerate() {
            draw_text(line, lx + 8.0 * s, ly + 36.0 * s + i as f32 * 17.0 * s, 13.5 * s, LIGHTGRAY);
        }

        // Обработка тапов/кликов по карте
        if !ui_hit {
            if let Some(pos) = tap {
                if !self.is_over_ui(pos) {
                    if let Some(pid) = self.province_at_screen(pos.x, pos.y) {
                        if !self.started {
                            self.player = self.provinces[pid].owner;
                            self.selected_prov = Some(pid);
                        } else if self.order_mode {
                            if let Some(from) = self.selected_prov {
                                self.issue_move_order(from, pid);
                            }
                            self.order_mode = false;
                        } else {
                            self.selected_prov = Some(pid);
                        }
                    }
                }
            }
            if self.started {
                if let Some(rpos) = self.right_click_pos {
                    if !self.is_over_ui(rpos) {
                        if let (Some(from), Some(to)) = (self.selected_prov, self.province_at_screen(rpos.x, rpos.y)) {
                            self.issue_move_order(from, to);
                        }
                    }
                }
            }
        }
    }
}

fn ui_button(x: f32, y: f32, w: f32, h: f32, label: &str, active: bool, s: f32, tap: Option<Vec2>) -> bool {
    let clicked = tap
        .map(|p| p.x >= x && p.x <= x + w && p.y >= y && p.y <= y + h)
        .unwrap_or(false);
    let bg = if active {
        Color::from_rgba(165, 128, 48, 245)
    } else {
        Color::from_rgba(40, 48, 60, 245)
    };
    draw_rectangle(x, y, w, h, bg);
    draw_rectangle_lines(x, y, w, h, 1.2 * s, if active { GOLD } else { GRAY });
    draw_text(label, x + 7.0 * s, y + h * 0.66, 15.0 * s, WHITE);
    clicked
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Iron Front: 1910".to_owned(),
        window_width: 1280,
        window_height: 720,
        high_dpi: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = GameState::new();

    loop {
        let dt = get_frame_time();
        game.handle_input(dt);
        game.update_simulation(dt);

        if game.map_dirty {
            repaint_map(
                &game.provinces,
                &game.countries,
                &game.prov_grid,
                &mut game.map_image,
                &game.map_texture,
            );
            game.map_dirty = false;
        }

        clear_background(Color::from_rgba(14, 28, 44, 255));
        game.draw_map();
        game.draw_hud_and_actions();

        next_frame().await;
    }
}
       
