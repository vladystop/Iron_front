mod geo_shapes;
mod sim;
mod world_1910;

use crate::geo_shapes::*;
use crate::sim::*;
use macroquad::prelude::*;

struct GameState {
    started: bool,
    player: usize,
    sim: Sim,
    font: Option<Font>,

    // Реальное время
    paused: bool,
    speed: u8,
    hour_accum: f32,

    // Камера и ввод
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
    last_lod_bucket: i32,
}

fn ui_scale() -> f32 {
    let sw = screen_width();
    let sh = screen_height();
    (sh / 460.0).min(sw / 840.0).clamp(0.75, 3.0)
}

fn shortest_dx(x1: f32, x2: f32) -> f32 {
    let w = MAP_W as f32;
    let mut dx = x2 - x1;
    if dx > w * 0.5 {
        dx -= w;
    }
    if dx < -w * 0.5 {
        dx += w;
    }
    dx
}

fn draw_txt(text: &str, x: f32, y: f32, size: f32, color: Color, font: Option<&Font>) {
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

impl GameState {
    fn new(font: Option<Font>) -> Self {
        let sim = Sim::new();
        let prov_grid = build_province_grid(&sim.provinces);
        let mut map_image = Image::gen_image_color(MAP_W as u16, MAP_H as u16, BLACK);
        let map_texture = Texture2D::from_image(&map_image);
        map_texture.set_filter(FilterMode::Nearest);
        repaint_map_lod(&sim.provinces, &sim.countries, &prov_grid, 2.3, &mut map_image, &map_texture);

        Self {
            started: false,
            player: 0,
            sim,
            font,
            paused: true,
            speed: 2,
            hour_accum: 0.0,
            cam_x: MAP_W as f32 * 0.58,
            cam_y: MAP_H as f32 * 0.22,
            zoom: 2.3,
            selected_prov: Some(226), // Москва и Подмосковье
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
            last_lod_bucket: 23,
        }
    }

    fn is_over_ui(&self, p: Vec2) -> bool {
        let sw = screen_width();
        let sh = screen_height();
        let s = ui_scale();
        if p.y <= 46.0 * s {
            return true;
        }
        if p.x >= sw - 54.0 * s && p.y >= 54.0 * s && p.y <= 146.0 * s {
            return true;
        }
        if self.selected_prov.is_some() && p.x <= 360.0 * s && p.y >= sh - 178.0 * s {
            return true;
        }
        if p.x >= sw - 398.0 * s && p.y >= sh - 134.0 * s {
            return true;
        }
        false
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
        if w.y < 0.0 || w.y >= MAP_H as f32 {
            return None;
        }
        let wx = (w.x.rem_euclid(MAP_W as f32) as usize).min(MAP_W - 1);
        let wy = (w.y as usize).min(MAP_H - 1);
        self.prov_grid[wy * MAP_W + wx]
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
            self.sim.tick_hour(self.player);
            steps += 1;
        }
    }

    fn zoom_bounds(&self) -> (f32, f32) {
        let sw = screen_width();
        let sh = screen_height();
        let min_zoom = (sh / MAP_H as f32).max(sw / MAP_W as f32).max(0.55);
        (min_zoom, min_zoom * 8.5)
    }

    fn handle_input(&mut self, dt: f32) {
        let s = ui_scale();
        let (min_zoom, max_zoom) = self.zoom_bounds();
        self.tap_pos = None;
        self.right_click_pos = None;

        let pan_speed = 320.0 / self.zoom;
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) { self.cam_y -= pan_speed * dt; }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) { self.cam_y += pan_speed * dt; }
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) { self.cam_x -= pan_speed * dt; }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) { self.cam_x += pan_speed * dt; }

        let (_, wy) = mouse_wheel();
        if wy != 0.0 {
            self.zoom = (self.zoom * if wy > 0.0 { 1.15 } else { 0.87 }).clamp(min_zoom, max_zoom);
        }
        if is_key_pressed(KeyCode::Equal) { self.zoom = (self.zoom * 1.2).clamp(min_zoom, max_zoom); }
        if is_key_pressed(KeyCode::Minus) { self.zoom = (self.zoom * 0.83).clamp(min_zoom, max_zoom); }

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
        self.cam_x = self.cam_x.rem_euclid(MAP_W as f32);
        let half_h = (screen_height() * 0.5) / self.zoom;
        if half_h >= MAP_H as f32 * 0.5 {
            self.cam_y = MAP_H as f32 * 0.5;
        } else {
            self.cam_y = self.cam_y.clamp(half_h, MAP_H as f32 - half_h);
        }
    }

    fn draw_map(&self) {
        let s = ui_scale();
        let sw = screen_width();
        let size = vec2(MAP_W as f32 * self.zoom, MAP_H as f32 * self.zoom);
        let font = self.font.as_ref();

        for wrap in -1..=1 {
            let offset_x = wrap as f32 * MAP_W as f32;
            let tl = self.world_to_screen(offset_x, 0.0);
            if tl.x + size.x < 0.0 || tl.x > sw {
                continue;
            }
            draw_texture_ex(
                &self.map_texture,
                tl.x,
                tl.y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(size),
                    ..Default::default()
                },
            );
        }

        if let Some(sel) = self.selected_prov {
            let (px, py) = lonlat_to_pixel(self.sim.provinces[sel].lon, self.sim.provinces[sel].lat);
            for wrap in -1..=1 {
                let ox = wrap as f32 * MAP_W as f32;
                let p1 = self.world_to_screen(px + ox, py);
                for &nb in &self.sim.provinces[sel].neighbors {
                    let (nx, ny) = lonlat_to_pixel(self.sim.provinces[nb].lon, self.sim.provinces[nb].lat);
                    let nx_short = px + shortest_dx(px, nx);
                    let p2 = self.world_to_screen(nx_short + ox, ny);
                    if (p1.x < -80.0 && p2.x < -80.0) || (p1.x > sw + 80.0 && p2.x > sw + 80.0) {
                        continue;
                    }
                    let is_enemy = self.sim.is_at_war(self.sim.provinces[sel].owner, self.sim.provinces[nb].owner);
                    let col = if is_enemy {
                        Color::from_rgba(245, 75, 75, 220)
                    } else if self.order_mode {
                        Color::from_rgba(110, 245, 140, 220)
                    } else {
                        Color::from_rgba(240, 220, 120, 140)
                    };
                    draw_line(p1.x, p1.y, p2.x, p2.y, 2.0 * s, col);
                    if self.order_mode {
                        draw_circle_lines(p2.x, p2.y, 11.0 * s, 2.0 * s, col);
                    }
                }
                if p1.x >= -40.0 && p1.x <= sw + 40.0 {
                    draw_circle_lines(p1.x, p1.y, 13.0 * s, 2.4 * s, GOLD);
                }
            }
        }

        for d in &self.sim.divisions {
            if let Some(target) = d.moving_to {
                let (x1, y1) = lonlat_to_pixel(self.sim.provinces[d.province].lon, self.sim.provinces[d.province].lat);
                let (x2, y2) = lonlat_to_pixel(self.sim.provinces[target].lon, self.sim.provinces[target].lat);
                let x2_short = x1 + shortest_dx(x1, x2);
                let hostile = self.sim.is_at_war(d.owner, self.sim.provinces[target].owner);
                let col = if hostile { RED } else { Color::from_rgba(120, 235, 140, 220) };
                for wrap in -1..=1 {
                    let ox = wrap as f32 * MAP_W as f32;
                    let s1 = self.world_to_screen(x1 + ox, y1);
                    let s2 = self.world_to_screen(x2_short + ox, y2);
                    if (s1.x < -80.0 && s2.x < -80.0) || (s1.x > sw + 80.0 && s2.x > sw + 80.0) {
                        continue;
                    }
                    draw_line(s1.x, s1.y, s2.x, s2.y, 2.6 * s, col);
                    let mid = s1.lerp(s2, (d.move_progress / 100.0).clamp(0.1, 0.9));
                    draw_circle(mid.x, mid.y, if hostile { 6.0 * s } else { 3.8 * s }, col);
                }
            }
        }

        let show_all_badges = self.zoom >= 2.05;
        let show_major_badges = self.zoom >= 1.35;
        let bs = s * (self.zoom / 2.4).clamp(0.55, 1.05);
        for (pid, p) in self.sim.provinces.iter().enumerate() {
            let is_sel = self.selected_prov == Some(pid);
            let is_major = p.factories >= 3 || p.neighbors.len() >= 6;
            if !show_major_badges && !is_sel {
                continue;
            }
            if !show_all_badges && !is_major && !is_sel {
                continue;
            }
            let (px, py) = lonlat_to_pixel(p.lon, p.lat);
            let mut count = 0u32;
            let mut avg_org = 0.0f32;
            let mut owner_tag = self.sim.countries[p.owner].tag;
            let mut owner_col = self.sim.countries[p.owner].color;
            for d in &self.sim.divisions {
                if d.province == pid {
                    count += 1;
                    avg_org += d.org;
                    owner_tag = self.sim.countries[d.owner].tag;
                    owner_col = self.sim.countries[d.owner].color;
                }
            }

            for wrap in -1..=1 {
                let pos = self.world_to_screen(px + wrap as f32 * MAP_W as f32, py);
                if pos.x < -45.0 || pos.x > sw + 45.0 {
                    continue;
                }
                if count > 0 {
                    let org = avg_org / count as f32;
                    let bw = 44.0 * bs;
                    let bh = 16.5 * bs;
                    draw_rectangle(pos.x - bw * 0.5, pos.y - bh * 0.5, bw, bh, Color::from_rgba(20, 24, 30, 235));
                    draw_rectangle(
                        pos.x - bw * 0.5 + 1.0 * bs,
                        pos.y - bh * 0.5 + 1.0 * bs,
                        4.5 * bs,
                        bh - 2.0 * bs,
                        Color::from_rgba(owner_col[0], owner_col[1], owner_col[2], 255),
                    );
                    draw_rectangle(
                        pos.x - bw * 0.5 + 6.5 * bs,
                        pos.y + bh * 0.5 - 3.2 * bs,
                        (bw - 8.0 * bs) * (org / 100.0),
                        2.2 * bs,
                        Color::from_rgba(90, 220, 110, 255),
                    );
                    draw_rectangle_lines(pos.x - bw * 0.5, pos.y - bh * 0.5, bw, bh, 1.0 * bs, LIGHTGRAY);
                    draw_txt(&format!("{} {}", owner_tag, count), pos.x - 14.5 * bs, pos.y + 3.0 * bs, 11.5 * bs, WHITE, font);
                } else if self.zoom >= 1.9 {
                    draw_circle(pos.x, pos.y, 1.8 * bs, Color::from_rgba(255, 255, 255, 130));
                }
            }
        }
    }

    fn draw_hud_and_actions(&mut self) {
        let sw = screen_width();
        let sh = screen_height();
        let s = ui_scale();
        let tap = self.tap_pos;
        let font = self.font.as_ref();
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

        let pc = &self.sim.countries[self.player];
        draw_rectangle(8.0 * s, 9.0 * s, 26.0 * s, 26.0 * s, Color::from_rgba(pc.color[0], pc.color[1], pc.color[2], 255));
        draw_rectangle_lines(8.0 * s, 9.0 * s, 26.0 * s, 26.0 * s, 1.5 * s, GOLD);

        let total_fac: u32 = self.sim.provinces.iter().filter(|p| p.owner == self.player).map(|p| p.factories).sum();
        let total_div = self.sim.divisions.iter().filter(|d| d.owner == self.player).count();
        draw_txt(
            &format!(
                "{} | ЛЮД:{:.0}к  ПРОМ:{:.0}(+{})  ПВ:{:.0}  ДИВ:{}",
                pc.tag, pc.manpower, pc.treasury, total_fac, pc.pp, total_div
            ),
            40.0 * s,
            28.0 * s,
            16.0 * s,
            WHITE,
            font,
        );

        let date_str = format!("{:04}-{:02}-{:02} {:02}ч", self.sim.year, self.sim.month, self.sim.day, self.sim.hour);
        draw_txt(&date_str, sw - 336.0 * s, 28.0 * s, 17.0 * s, GOLD, font);

        if self.started {
            if ui_button(sw - 198.0 * s, 7.0 * s, 70.0 * s, 30.0 * s, if self.paused { "ПУСК" } else { "ПАУЗА" }, !self.paused, s, tap, font) {
                self.paused = !self.paused;
                ui_hit = true;
            }
            for sp in 1..=5u8 {
                let bx = sw - 122.0 * s + (sp as f32 - 1.0) * 23.0 * s;
                if ui_button(bx, 7.0 * s, 21.0 * s, 30.0 * s, &format!("{}", sp), self.speed == sp, s, tap, font) {
                    self.speed = sp;
                    ui_hit = true;
                }
            }
        } else {
            if ui_button(sw - 160.0 * s, 7.0 * s, 150.0 * s, 30.0 * s, "СТАРТ 1910", true, s, tap, font) {
                self.started = true;
                self.paused = false;
                ui_hit = true;
            }
            draw_rectangle(sw * 0.5 - 245.0 * s, 52.0 * s, 490.0 * s, 30.0 * s, Color::from_rgba(18, 22, 28, 225));
            draw_txt("Нажмите на ЛЮБУЮ страну на карте, затем СТАРТ 1910", sw * 0.5 - 232.0 * s, 72.0 * s, 15.5 * s, GOLD, font);
        }

        if self.started && self.order_mode {
            draw_rectangle(sw * 0.5 - 210.0 * s, 52.0 * s, 420.0 * s, 28.0 * s, Color::from_rgba(24, 58, 32, 235));
            draw_rectangle_lines(sw * 0.5 - 210.0 * s, 52.0 * s, 420.0 * s, 28.0 * s, 1.5 * s, GREEN);
            draw_txt("ВЫБЕРИТЕ ПОДСВЕЧЕННЫЙ СОСЕДНИЙ РЕГИОН", sw * 0.5 - 192.0 * s, 71.0 * s, 15.0 * s, WHITE, font);
        }

        let (min_zoom, max_zoom) = self.zoom_bounds();
        if ui_button(sw - 46.0 * s, 58.0 * s, 38.0 * s, 38.0 * s, " +", false, s, tap, font) {
            self.zoom = (self.zoom * 1.28).clamp(min_zoom, max_zoom);
            ui_hit = true;
        }
        if ui_button(sw - 46.0 * s, 102.0 * s, 38.0 * s, 38.0 * s, " -", false, s, tap, font) {
            self.zoom = (self.zoom * 0.78).clamp(min_zoom, max_zoom);
            ui_hit = true;
        }

        // Нижняя левая панель выбранного региона
        if let Some(pid) = self.selected_prov {
            let px = 10.0 * s;
            let py = sh - 170.0 * s;
            draw_rectangle(px, py, 344.0 * s, 160.0 * s, Color::from_rgba(18, 22, 28, 238));
            draw_rectangle_lines(px, py, 344.0 * s, 160.0 * s, 1.5 * s, Color::from_rgba(140, 130, 100, 220));

            let p_name = self.sim.provinces[pid].name;
            let owner = self.sim.provinces[pid].owner;
            let p_terrain = self.sim.provinces[pid].terrain;
            let p_fac = self.sim.provinces[pid].factories;
            let divs_here = self.sim.divisions.iter().filter(|d| d.province == pid && d.owner == owner).count();

            draw_txt(p_name, px + 10.0 * s, py + 23.0 * s, 18.0 * s, GOLD, font);
            draw_txt(
                &format!("{} [{}] | {}", self.sim.countries[owner].name, self.sim.countries[owner].tag, terrain_name(p_terrain)),
                px + 10.0 * s,
                py + 44.0 * s,
                14.0 * s,
                WHITE,
                font,
            );
            draw_txt(&format!("Заводы: {}  |  Дивизии: {}", p_fac, divs_here), px + 10.0 * s, py + 64.0 * s, 14.0 * s, LIGHTGRAY, font);

            if self.started {
                if owner == self.player {
                    if ui_button(px + 10.0 * s, py + 76.0 * s, 158.0 * s, 34.0 * s, "+ Див. (50 Пром)", false, s, tap, font) {
                        ui_hit = true;
                        if self.sim.countries[self.player].treasury >= 50.0 && self.sim.countries[self.player].manpower >= 10.0 {
                            self.sim.countries[self.player].treasury -= 50.0;
                            self.sim.countries[self.player].manpower -= 10.0;
                            self.sim.divisions.push(Division {
                                owner: self.player,
                                province: pid,
                                hp: 100.0,
                                org: 80.0,
                                entrench: 0.0,
                                moving_to: None,
                                move_progress: 0.0,
                            });
                            self.sim.push_log(format!("Сформирована 1 див.: {}.", p_name));
                        }
                    }
                    if ui_button(px + 174.0 * s, py + 76.0 * s, 160.0 * s, 34.0 * s, "+ Завод (120 Пром)", false, s, tap, font) {
                        ui_hit = true;
                        if self.sim.countries[self.player].treasury >= 120.0 {
                            self.sim.countries[self.player].treasury -= 120.0;
                            self.sim.provinces[pid].factories += 1;
                            self.sim.push_log(format!("Построен завод: {}.", p_name));
                        }
                    }
                    if ui_button(
                        px + 10.0 * s,
                        py + 116.0 * s,
                        324.0 * s,
                        34.0 * s,
                        if self.order_mode { "ОТМЕНА ПРИКАЗА" } else { "ДВИЖЕНИЕ / АТАКА СОСЕДА" },
                        self.order_mode,
                        s,
                        tap,
                        font,
                    ) {
                        self.order_mode = !self.order_mode;
                        ui_hit = true;
                    }
                } else {
                    let at_war = self.sim.is_at_war(self.player, owner);
                    if !at_war {
                        if ui_button(px + 10.0 * s, py + 92.0 * s, 324.0 * s, 40.0 * s, "ОБЪЯВИТЬ ВОЙНУ (25 ПВ)", false, s, tap, font) {
                            ui_hit = true;
                            if self.sim.countries[self.player].pp >= 25.0 {
                                self.sim.countries[self.player].pp -= 25.0;
                                self.sim.declare_war(self.player, owner);
                            }
                        }
                    } else if ui_button(px + 10.0 * s, py + 92.0 * s, 324.0 * s, 40.0 * s, "БЕЛЫЙ МИР (50 ПВ)", true, s, tap, font) {
                        ui_hit = true;
                        if self.sim.countries[self.player].pp >= 50.0 {
                            self.sim.countries[self.player].pp -= 50.0;
                            self.sim.make_peace(self.player, owner);
                        }
                    }
                }
            }
        }

        // Нижняя правая панель хроники
        let lx = sw - 392.0 * s;
        let ly = sh - 128.0 * s;
        draw_rectangle(lx, ly, 382.0 * s, 118.0 * s, Color::from_rgba(18, 22, 28, 225));
        draw_rectangle_lines(lx, ly, 382.0 * s, 118.0 * s, 1.0 * s, DARKGRAY);
        draw_txt("МИРОВАЯ ХРОНИКА (Железный фронт: 1910)", lx + 8.0 * s, ly + 17.0 * s, 13.5 * s, GOLD, font);
        for (i, line) in self.sim.logs.iter().enumerate() {
            draw_txt(line, lx + 8.0 * s, ly + 36.0 * s + i as f32 * 17.0 * s, 13.0 * s, LIGHTGRAY, font);
        }

        if !ui_hit {
            if let Some(pos) = tap {
                if !self.is_over_ui(pos) {
                    if let Some(pid) = self.province_at_screen(pos.x, pos.y) {
                        if !self.started {
                            self.player = self.sim.provinces[pid].owner;
                            self.selected_prov = Some(pid);
                        } else if self.order_mode {
                            if let Some(from) = self.selected_prov {
                                self.sim.issue_move_order(self.player, from, pid);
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
                            self.sim.issue_move_order(self.player, from, to);
                        }
                    }
                }
            }
        }
    }
}

fn ui_button(x: f32, y: f32, w: f32, h: f32, label: &str, active: bool, s: f32, tap: Option<Vec2>, font: Option<&Font>) -> bool {
    let clicked = tap.map(|p| p.x >= x && p.x <= x + w && p.y >= y && p.y <= y + h).unwrap_or(false);
    let bg = if active { Color::from_rgba(165, 128, 48, 245) } else { Color::from_rgba(40, 48, 60, 245) };
    draw_rectangle(x, y, w, h, bg);
    draw_rectangle_lines(x, y, w, h, 1.2 * s, if active { GOLD } else { GRAY });
    draw_txt(label, x + 7.0 * s, y + h * 0.66, 14.5 * s, WHITE, font);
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
    let font = load_ttf_font_from_bytes(include_bytes!("font.ttf")).ok();
    let mut game = GameState::new(font);

    loop {
        let dt = get_frame_time();
        game.handle_input(dt);
        game.update_simulation(dt);

        let bucket = (game.zoom * 10.0).round() as i32;
        if game.sim.map_dirty || (bucket - game.last_lod_bucket).abs() >= 1 {
            repaint_map_lod(
                &game.sim.provinces,
                &game.sim.countries,
                &game.prov_grid,
                game.zoom,
                &mut game.map_image,
                &game.map_texture,
            );
            game.sim.map_dirty = false;
            game.last_lod_bucket = bucket;
        }

        clear_background(Color::from_rgba(14, 28, 44, 255));
        game.draw_map();
        game.draw_hud_and_actions();

        next_frame().await;
    }
}
