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
    active_tab: u8, // 0 = нет, 1 = Стройка, 2 = Заводы
    build_brush: Option<BuildKind>,
    queue_scroll: usize,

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
    atlas: MapAtlas,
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
        let atlas = MapAtlas::build(&sim.provinces, &sim.countries, &prov_grid);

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
            selected_prov: None,
            order_mode: false,
            active_tab: 0,
            build_brush: None,
            queue_scroll: 0,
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
            atlas,
        }
    }

    fn is_over_ui(&self, p: Vec2) -> bool {
        let sw = screen_width();
        let sh = screen_height();
        let s = ui_scale();
        if p.y <= 46.0 * s {
            return true;
        }
        if self.started && p.x <= 220.0 * s && p.y <= 82.0 * s {
            return true;
        }
        if self.started && self.active_tab == 1 && p.x <= 426.0 * s && p.y >= 82.0 * s && p.y <= 452.0 * s {
            return true;
        }
        if self.started && self.active_tab == 2 && p.x <= 434.0 * s && p.y >= 82.0 * s && p.y <= 416.0 * s {
            return true;
        }
        if p.x >= sw - 54.0 * s && p.y >= 54.0 * s && p.y <= 146.0 * s {
            return true;
        }
        if self.active_tab == 0 && self.selected_prov.is_some() && p.x <= 368.0 * s && p.y >= sh - 196.0 * s {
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

        let detail_alpha = ((self.zoom - 1.25) / 0.85).clamp(0.0, 1.0);
        for wrap in -1..=1 {
            let offset_x = wrap as f32 * MAP_W as f32;
            let tl = self.world_to_screen(offset_x, 0.0);
            if tl.x + size.x < 0.0 || tl.x > sw {
                continue;
            }
            draw_texture_ex(
                &self.atlas.country_tex,
                tl.x,
                tl.y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(size),
                    ..Default::default()
                },
            );
            if detail_alpha > 0.01 {
                let a = (detail_alpha * 255.0).round() as u8;
                draw_texture_ex(
                    &self.atlas.prov_tex,
                    tl.x,
                    tl.y,
                    Color::from_rgba(255, 255, 255, a),
                    DrawTextureParams {
                        dest_size: Some(size),
                        ..Default::default()
                    },
                );
            }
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

        let (civ_f, mil_f) = self.sim.country_factories(self.player);
        let free_mil_top = self.sim.free_mil(self.player);
        let total_div = self.sim.divisions.iter().filter(|d| d.owner == self.player).count();
        let pc = &self.sim.countries[self.player];
        draw_rectangle(8.0 * s, 9.0 * s, 26.0 * s, 26.0 * s, Color::from_rgba(pc.color[0], pc.color[1], pc.color[2], 255));
        draw_rectangle_lines(8.0 * s, 9.0 * s, 26.0 * s, 26.0 * s, 1.5 * s, GOLD);

        draw_txt(
            &format!(
                "{} | ЛЮД:{:.0}к  ФАБ:{}/{}  ВИНТ:{:.0}  АРТ:{:.0}  ПВ:{:.0}  ДИВ:{}",
                pc.tag, pc.manpower, civ_f, mil_f, pc.rifles, pc.artillery, pc.pp, total_div
            ),
            40.0 * s,
            28.0 * s,
            15.0 * s,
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

            // Вкладки HoI4: СТРОЙКА и ЗАВОДЫ
            if ui_button(10.0 * s, 50.0 * s, 98.0 * s, 28.0 * s, "СТРОЙКА", self.active_tab == 1, s, tap, font) {
                if self.active_tab == 1 {
                    self.active_tab = 0;
                    self.build_brush = None;
                } else {
                    self.active_tab = 1;
                }
                ui_hit = true;
            }
            let prod_lbl = if free_mil_top > 0 {
                format!("ЗАВОДЫ (+{})", free_mil_top)
            } else {
                "ЗАВОДЫ".to_string()
            };
            if ui_button(114.0 * s, 50.0 * s, 102.0 * s, 28.0 * s, &prod_lbl, self.active_tab == 2, s, tap, font) {
                self.active_tab = if self.active_tab == 2 { 0 } else { 2 };
                self.build_brush = None;
                ui_hit = true;
            }

            // ===== ВКЛАДКА 1: СТРОИТЕЛЬСТВО (HoI4) =====
            if self.active_tab == 1 {
                let dx = 10.0 * s;
                let dy = 84.0 * s;
                let dw = 412.0 * s;
                let dh = 364.0 * s;
                draw_rectangle(dx, dy, dw, dh, Color::from_rgba(18, 22, 28, 245));
                draw_rectangle_lines(dx, dy, dw, dh, 1.5 * s, GOLD);

                let cg = self.sim.consumer_goods_civ(self.player);
                let avail = self.sim.available_civ(self.player);
                draw_txt("СТРОИТЕЛЬСТВО", dx + 10.0 * s, dy + 20.0 * s, 15.5 * s, GOLD, font);
                if ui_button(dx + dw - 34.0 * s, dy + 5.0 * s, 28.0 * s, 22.0 * s, " X", false, s, tap, font) {
                    self.active_tab = 0;
                    self.build_brush = None;
                    ui_hit = true;
                }

                draw_txt(
                    &format!("Всего гражд.: {}  |  Ширпотреб: {}  |  На стройку: {}", civ_f, cg, avail),
                    dx + 10.0 * s,
                    dy + 38.0 * s,
                    12.5 * s,
                    LIGHTGRAY,
                    font,
                );

                // Панель выбора постройки (кисть как в HoI4)
                let kinds = [
                    (BuildKind::CivFactory, "Гр. фаб.", "10800"),
                    (BuildKind::MilFactory, "Воен. зав.", "7200"),
                    (BuildKind::Infrastructure, "Инфр.", "4500"),
                    (BuildKind::Fort, "Дот", "1500+"),
                ];
                for (k_i, (kind, name, cost_s)) in kinds.iter().enumerate() {
                    let bx = dx + 8.0 * s + k_i as f32 * 99.0 * s;
                    let by = dy + 46.0 * s;
                    let is_act = self.build_brush == Some(*kind);
                    if ui_button(bx, by, 95.0 * s, 34.0 * s, &format!("{} ({})", name, cost_s), is_act, s, tap, font) {
                        self.build_brush = if is_act { None } else { Some(*kind) };
                        ui_hit = true;
                    }
                }

                if let Some(bk) = self.build_brush {
                    draw_rectangle(dx + 8.0 * s, dy + 84.0 * s, dw - 16.0 * s, 22.0 * s, Color::from_rgba(26, 62, 34, 240));
                    draw_txt(
                        &format!("РЕЖИМ СТРОЙКИ [{}]: кликайте по своим регионам на карте", bk.short_label()),
                        dx + 14.0 * s,
                        dy + 99.0 * s,
                        11.8 * s,
                        Color::from_rgba(145, 250, 165, 255),
                        font,
                    );
                } else {
                    draw_txt(
                        "Выберите тип постройки выше — и кликайте по карте для стройки",
                        dx + 10.0 * s,
                        dy + 99.0 * s,
                        11.8 * s,
                        GRAY,
                        font,
                    );
                }

                // Очередь строительства с перестановкой (выше/ниже) и 15 слотами фабрик как в HoI4
                let q_len = self.sim.countries[self.player].build_queue.len();
                let visible = 4usize;
                if self.queue_scroll > q_len.saturating_sub(visible) {
                    self.queue_scroll = q_len.saturating_sub(visible);
                }

                draw_line(dx + 8.0 * s, dy + 111.0 * s, dx + dw - 8.0 * s, dy + 111.0 * s, 1.0 * s, DARKGRAY);
                draw_txt(&format!("ОЧЕРЕДЬ ({}/18)", q_len), dx + 10.0 * s, dy + 125.0 * s, 12.5 * s, GOLD, font);
                if q_len > visible {
                    if ui_button(dx + dw - 74.0 * s, dy + 113.0 * s, 30.0 * s, 18.0 * s, " ^", false, s, tap, font) {
                        self.queue_scroll = self.queue_scroll.saturating_sub(1);
                        ui_hit = true;
                    }
                    if ui_button(dx + dw - 40.0 * s, dy + 113.0 * s, 30.0 * s, 18.0 * s, " v", false, s, tap, font) {
                        if self.queue_scroll + visible < q_len {
                            self.queue_scroll += 1;
                        }
                        ui_hit = true;
                    }
                }

                if q_len == 0 {
                    draw_txt("Очередь пуста — фабрики простаивают.", dx + 10.0 * s, dy + 154.0 * s, 13.0 * s, GRAY, font);
                } else {
                    // Предрасчёт занятых фабрик по порядку очереди
                    let mut used_vec = Vec::with_capacity(q_len);
                    let mut rem_civ = avail;
                    for _ in 0..q_len {
                        let u = rem_civ.min(15);
                        rem_civ = rem_civ.saturating_sub(u);
                        used_vec.push(u);
                    }

                    let mut move_cmd: Option<(usize, i32)> = None;
                    let mut cancel_idx: Option<usize> = None;

                    let end = (self.queue_scroll + visible).min(q_len);
                    for (row_i, idx) in (self.queue_scroll..end).enumerate() {
                        let order = &self.sim.countries[self.player].build_queue[idx];
                        let used = used_vec[idx];
                        let pct = (order.progress / order.cost * 100.0).clamp(0.0, 100.0);
                        let days_txt = match self.sim.estimate_build_days(order, used) {
                            Some(d) => format!("~{} дн.", d),
                            None => "Ждёт фаб.".to_string(),
                        };
                        let pname = self.sim.provinces[order.province].name;
                        let ry = dy + 134.0 * s + row_i as f32 * 56.0 * s;

                        draw_rectangle(dx + 8.0 * s, ry, dw - 16.0 * s, 52.0 * s, Color::from_rgba(26, 32, 42, 235));
                        draw_rectangle_lines(dx + 8.0 * s, ry, dw - 16.0 * s, 52.0 * s, 1.0 * s, Color::from_rgba(70, 78, 92, 255));

                        // Строка 1: Название + оставшиеся дни
                        draw_txt(
                            &format!("{}. {} — {}", idx + 1, order.kind.short_label(), pname),
                            dx + 14.0 * s,
                            ry + 14.0 * s,
                            12.0 * s,
                            WHITE,
                            font,
                        );
                        draw_txt(
                            &days_txt,
                            dx + 252.0 * s,
                            ry + 14.0 * s,
                            11.5 * s,
                            if used > 0 { Color::from_rgba(145, 240, 155, 255) } else { ORANGE },
                            font,
                        );

                        // Строка 2: 15 слотов фабрик как в HoI4
                        for slot in 0..15u32 {
                            let sx = dx + 14.0 * s + slot as f32 * 13.0 * s;
                            let sy = ry + 20.0 * s;
                            let col = if slot < used {
                                Color::from_rgba(225, 178, 62, 255)
                            } else {
                                Color::from_rgba(45, 52, 64, 255)
                            };
                            draw_rectangle(sx, sy, 10.5 * s, 10.5 * s, col);
                        }
                        draw_txt(&format!("{}/15", used), dx + 214.0 * s, ry + 29.5 * s, 11.5 * s, GOLD, font);

                        // Строка 3: Прогресс-бар
                        draw_rectangle(dx + 14.0 * s, ry + 35.0 * s, 286.0 * s, 11.0 * s, Color::from_rgba(38, 44, 54, 255));
                        draw_rectangle(dx + 14.0 * s, ry + 35.0 * s, 286.0 * s * (pct / 100.0), 11.0 * s, Color::from_rgba(78, 175, 96, 255));
                        draw_txt(&format!("{:.0}%", pct), dx + 270.0 * s, ry + 44.5 * s, 10.5 * s, WHITE, font);

                        // Кнопки перестановки приоритета (выще / ниже) и отмены
                        if ui_button(dx + 312.0 * s, ry + 6.0 * s, 26.0 * s, 38.0 * s, "^", false, s, tap, font) {
                            move_cmd = Some((idx, -1));
                            ui_hit = true;
                        }
                        if ui_button(dx + 341.0 * s, ry + 6.0 * s, 26.0 * s, 38.0 * s, "v", false, s, tap, font) {
                            move_cmd = Some((idx, 1));
                            ui_hit = true;
                        }
                        if ui_button(dx + 370.0 * s, ry + 6.0 * s, 26.0 * s, 38.0 * s, "X", false, s, tap, font) {
                            cancel_idx = Some(idx);
                            ui_hit = true;
                        }
                    }

                    if let Some((mi, dlt)) = move_cmd {
                        self.sim.move_building(self.player, mi, dlt);
                    }
                    if let Some(ci) = cancel_idx {
                        self.sim.cancel_building(self.player, ci);
                    }
                }
            }
            // ===== ВКЛАДКА 2: ПРОИЗВОДСТВО / ЗАВОДЫ (HoI4) =====
            else if self.active_tab == 2 {
                let dx = 10.0 * s;
                let dy = 84.0 * s;
                let dw = 420.0 * s;
                let dh = 326.0 * s;
                draw_rectangle(dx, dy, dw, dh, Color::from_rgba(18, 22, 28, 245));
                draw_rectangle_lines(dx, dy, dw, dh, 1.5 * s, GOLD);

                let free_m = self.sim.free_mil(self.player);
                let assigned_m = self.sim.assigned_mil(self.player);
                let c = &self.sim.countries[self.player];
                let lr = c.line_rifles;
                let la = c.line_artillery;
                let ls = c.line_support;
                let er = c.eff_rifles;
                let ea = c.eff_artillery;
                let es = c.eff_support;
                let sr = c.rifles;
                let sa = c.artillery;
                let ss = c.support;

                draw_txt("ВОЕННОЕ ПРОИЗВОДСТВО", dx + 10.0 * s, dy + 20.0 * s, 15.5 * s, GOLD, font);
                if ui_button(dx + dw - 34.0 * s, dy + 5.0 * s, 28.0 * s, 22.0 * s, " X", false, s, tap, font) {
                    self.active_tab = 0;
                    ui_hit = true;
                }

                let free_col = if free_m > 0 { Color::from_rgba(110, 245, 130, 255) } else { LIGHTGRAY };
                draw_txt(
                    &format!("Воен. заводы: работает {} из {}  |  Свободно: {}", assigned_m, mil_f, free_m),
                    dx + 10.0 * s,
                    dy + 39.0 * s,
                    12.8 * s,
                    free_col,
                    font,
                );
                draw_txt(
                    "Назначайте заводы на выпуск оружия для дивизий (-/+ или -5/+5)",
                    dx + 10.0 * s,
                    dy + 56.0 * s,
                    11.5 * s,
                    GRAY,
                    font,
                );

                let rows: [(u8, &str, &str, u32, f32, f32, f32); 3] = [
                    (0, "Винтовки", "пехота и пополнение", lr, er, lr as f32 * 4.5 * er, sr),
                    (1, "Артиллерия", "огневая мощь дивизий", la, ea, la as f32 * 0.85 * ea, sa),
                    (2, "Поддержка", "инженеры и снабжение", ls, es, ls as f32 * 1.4 * es, ss),
                ];

                let mut adj_cmd: Option<(u8, i32)> = None;
                for (idx, (line_id, name, desc, assigned, eff, daily, stock)) in rows.iter().enumerate() {
                    let ry = dy + 66.0 * s + idx as f32 * 83.0 * s;
                    draw_rectangle(dx + 8.0 * s, ry, dw - 16.0 * s, 76.0 * s, Color::from_rgba(26, 32, 42, 240));
                    draw_rectangle_lines(dx + 8.0 * s, ry, dw - 16.0 * s, 76.0 * s, 1.0 * s, Color::from_rgba(74, 84, 100, 255));

                    // Заголовок линии + выпуск + склад
                    draw_txt(&format!("{} ({})", name, desc), dx + 14.0 * s, ry + 16.0 * s, 13.0 * s, WHITE, font);
                    draw_txt(
                        &format!("+{:.1}/д  |  Склад: {:.0}", daily, stock),
                        dx + 258.0 * s,
                        ry + 16.0 * s,
                        12.0 * s,
                        if *stock >= 100.0 { Color::from_rgba(140, 240, 150, 255) } else { ORANGE },
                        font,
                    );

                    // Индивидуальная полоса эффективности производства (HoI4)
                    draw_txt(&format!("Эфф: {:.0}%", eff * 100.0), dx + 14.0 * s, ry + 34.0 * s, 11.2 * s, LIGHTGRAY, font);
                    draw_rectangle(dx + 80.0 * s, ry + 25.0 * s, 170.0 * s, 10.0 * s, Color::from_rgba(38, 44, 54, 255));
                    let eff_col = if *eff >= 0.75 {
                        Color::from_rgba(85, 205, 105, 255)
                    } else {
                        Color::from_rgba(215, 175, 55, 255)
                    };
                    draw_rectangle(dx + 80.0 * s, ry + 25.0 * s, 170.0 * s * eff.clamp(0.0, 1.0), 10.0 * s, eff_col);

                    // 15 визуальных квадратов военных заводов (как в HoI4!)
                    let shown_slots = (*assigned).min(15);
                    for slot in 0..15u32 {
                        let sx = dx + 14.0 * s + slot as f32 * 13.5 * s;
                        let sy = ry + 45.0 * s;
                        let col = if slot < shown_slots {
                            Color::from_rgba(92, 198, 106, 255)
                        } else {
                            Color::from_rgba(45, 52, 64, 255)
                        };
                        draw_rectangle(sx, sy, 11.0 * s, 18.0 * s, col);
                    }
                    if *assigned > 15 {
                        draw_txt(&format!("+{}", assigned - 15), dx + 220.0 * s, ry + 59.0 * s, 12.0 * s, GOLD, font);
                    } else {
                        draw_txt(&format!("{} зав.", assigned), dx + 220.0 * s, ry + 59.0 * s, 11.8 * s, GOLD, font);
                    }

                    // Кнопки управления -5 / - / + / +5
                    if ui_button(dx + 272.0 * s, ry + 41.0 * s, 30.0 * s, 26.0 * s, "-5", false, s, tap, font) {
                        adj_cmd = Some((*line_id, -5));
                        ui_hit = true;
                    }
                    if ui_button(dx + 305.0 * s, ry + 41.0 * s, 30.0 * s, 26.0 * s, " -", false, s, tap, font) {
                        adj_cmd = Some((*line_id, -1));
                        ui_hit = true;
                    }
                    if ui_button(dx + 338.0 * s, ry + 41.0 * s, 30.0 * s, 26.0 * s, " +", false, s, tap, font) {
                        adj_cmd = Some((*line_id, 1));
                        ui_hit = true;
                    }
                    if ui_button(dx + 371.0 * s, ry + 41.0 * s, 32.0 * s, 26.0 * s, "+5", false, s, tap, font) {
                        adj_cmd = Some((*line_id, 5));
                        ui_hit = true;
                    }
                }
                if let Some((lid, dlt)) = adj_cmd {
                    self.sim.adjust_prod_line(self.player, lid, dlt);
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

        // Нижняя левая панель выбранного региона (только когда не открыта левая вкладка и выбран регион)
        if self.active_tab == 0 {
            if let Some(pid) = self.selected_prov {
                let px = 10.0 * s;
                let py = sh - 188.0 * s;
                draw_rectangle(px, py, 352.0 * s, 178.0 * s, Color::from_rgba(18, 22, 28, 238));
                draw_rectangle_lines(px, py, 352.0 * s, 178.0 * s, 1.5 * s, Color::from_rgba(140, 130, 100, 220));

                let p = &self.sim.provinces[pid];
                let p_name = p.name;
                let owner = p.owner;
                let p_terrain = p.terrain;
                let p_civ = p.civ_factories;
                let p_mil = p.mil_factories;
                let p_inf = p.infrastructure;
                let p_fort = p.forts;
                let divs_here = self.sim.divisions.iter().filter(|d| d.province == pid && d.owner == owner).count();

                draw_txt(p_name, px + 10.0 * s, py + 21.0 * s, 17.0 * s, GOLD, font);
                draw_txt(
                    &format!("{} [{}] | {}", self.sim.countries[owner].name, self.sim.countries[owner].tag, terrain_name(p_terrain)),
                    px + 10.0 * s,
                    py + 40.0 * s,
                    13.5 * s,
                    WHITE,
                    font,
                );
                draw_txt(
                    &format!("Гр:{}  Воен:{}  Инфр:{}/5  Доты:{}/5  Див:{}", p_civ, p_mil, p_inf, p_fort, divs_here),
                    px + 10.0 * s,
                    py + 59.0 * s,
                    13.0 * s,
                    LIGHTGRAY,
                    font,
                );

                if self.started {
                    if owner == self.player {
                        if ui_button(px + 10.0 * s, py + 70.0 * s, 80.0 * s, 30.0 * s, "+Гр.Ф", false, s, tap, font) {
                            self.sim.queue_building(self.player, pid, BuildKind::CivFactory);
                            ui_hit = true;
                        }
                        if ui_button(px + 94.0 * s, py + 70.0 * s, 80.0 * s, 30.0 * s, "+Воен", false, s, tap, font) {
                            self.sim.queue_building(self.player, pid, BuildKind::MilFactory);
                            ui_hit = true;
                        }
                        if ui_button(px + 178.0 * s, py + 70.0 * s, 80.0 * s, 30.0 * s, "+Инфр", false, s, tap, font) {
                            self.sim.queue_building(self.player, pid, BuildKind::Infrastructure);
                            ui_hit = true;
                        }
                        if ui_button(px + 262.0 * s, py + 70.0 * s, 80.0 * s, 30.0 * s, "+Дот", false, s, tap, font) {
                            self.sim.queue_building(self.player, pid, BuildKind::Fort);
                            ui_hit = true;
                        }

                        if ui_button(px + 10.0 * s, py + 105.0 * s, 332.0 * s, 30.0 * s, "+ Дивизия (10к люд., 100 винт., 15 арт.)", false, s, tap, font) {
                            self.sim.deploy_division(self.player, pid);
                            ui_hit = true;
                        }
                        if ui_button(
                            px + 10.0 * s,
                            py + 140.0 * s,
                            332.0 * s,
                            30.0 * s,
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
                            if ui_button(px + 10.0 * s, py + 96.0 * s, 332.0 * s, 40.0 * s, "ОБЪЯВИТЬ ВОЙНУ (25 ПВ)", false, s, tap, font) {
                                ui_hit = true;
                                if self.sim.countries[self.player].pp >= 25.0 {
                                    self.sim.countries[self.player].pp -= 25.0;
                                    self.sim.declare_war(self.player, owner);
                                }
                            }
                        } else if ui_button(px + 10.0 * s, py + 96.0 * s, 332.0 * s, 40.0 * s, "БЕЛЫЙ МИР (50 ПВ)", true, s, tap, font) {
                            ui_hit = true;
                            if self.sim.countries[self.player].pp >= 50.0 {
                                self.sim.countries[self.player].pp -= 50.0;
                                self.sim.make_peace(self.player, owner);
                            }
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
                        } else if self.active_tab == 1 && self.build_brush.is_some() {
                            // Режим кисти стройки как в HoI4: клик по своему региону сразу добавляет стройку
                            if let Some(kind) = self.build_brush {
                                if self.sim.provinces[pid].owner == self.player {
                                    self.sim.queue_building(self.player, pid, kind);
                                } else {
                                    self.sim.push_log("Строить можно только в своих регионах!".to_string());
                                }
                            }
                        } else if self.order_mode {
                            if let Some(from) = self.selected_prov {
                                self.sim.issue_move_order(self.player, from, pid);
                            }
                            self.order_mode = false;
                        } else if self.selected_prov == Some(pid) {
                            self.selected_prov = None;
                        } else {
                            self.selected_prov = Some(pid);
                        }
                    } else {
                        self.selected_prov = None;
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
    draw_txt(label, x + 6.0 * s, y + h * 0.66, 13.0 * s, WHITE, font);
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

        if game.sim.map_dirty {
            game.atlas.refresh(&game.sim.provinces, &game.sim.countries, &game.prov_grid);
            game.sim.map_dirty = false;
        }

        clear_background(Color::from_rgba(14, 28, 44, 255));
        game.draw_map();
        game.draw_hud_and_actions();

        next_frame().await;
    }
}
